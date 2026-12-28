//! Bounded, borrowed accounting of supplied typed operation inputs.
//!
//! This is CORE-020 preparation, not transaction dispatch or publication.
//! It counts actual supplied UTF-8/property payload before staging, distinct
//! from projected document resource quotas and future bounded wire framing.
//! The caller must submit exactly one input view per ordered operation; a
//! transaction owner must derive these views from its own actual operations,
//! never accept caller-declared measured sizes or arbitrary substitute views.

use crate::{
    block_schema::{
        CORE_VALIDATION_PROFILE, SchemaError, account_supplied_properties, known_block_properties,
    },
    model::Block,
    property_edits::PropertyChange,
};

/// Borrowed projection of the payload supplied by one typed operation.
/// Structural-only and attribute-free mark operations have no supplied
/// text/property values. An insert includes its complete typed block record;
/// a text splice includes replacement input even when equal to old text.
#[derive(Clone, Copy)]
pub enum SuppliedInput<'a> {
    None,
    Insert(&'a Block),
    Text(&'a str),
    Properties(&'a [PropertyChange]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BatchInputLimit {
    Operations,
    PayloadBytes,
}

impl BatchInputLimit {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Operations => "batch-operations",
            Self::PayloadBytes => "batch-payload-bytes",
        }
    }
    pub const fn maximum(self) -> usize {
        match self {
            Self::Operations => 1_024,
            Self::PayloadBytes => 8_388_608,
        }
    }
}

/// Actual measured submitted operation count and aggregate logical payload,
/// not a proof of an admissible document, authority or staging success.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchInputMeasure {
    operations: usize,
    payload_bytes: usize,
}

impl BatchInputMeasure {
    pub const fn operations(self) -> usize {
        self.operations
    }
    pub const fn payload_bytes(self) -> usize {
        self.payload_bytes
    }

    fn charge(&mut self, bytes: usize) -> Result<(), ChargeFailure> {
        self.payload_bytes = self
            .payload_bytes
            .checked_add(bytes)
            .filter(|&total| total <= BatchInputLimit::PayloadBytes.maximum())
            .ok_or(ChargeFailure::BatchPayload)?;
        Ok(())
    }
}

/// Whole-batch count/payload quota failures have no operation index; decoded
/// property shape/depth/numeric failures identify the affected operation.
/// Bounded typed fields, no raw identifiers, property keys or values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BatchInputError {
    LimitExceeded(BatchInputLimit),
    Property {
        operation_index: usize,
        error: SchemaError,
    },
}

impl BatchInputError {
    pub const fn class(self) -> &'static str {
        match self {
            Self::LimitExceeded(_) => "quota-rejected",
            Self::Property { error, .. } => error.class(),
        }
    }
    pub const fn reason(self) -> &'static str {
        match self {
            Self::LimitExceeded(_) => "limit-exceeded",
            Self::Property { error, .. } => error.reason(),
        }
    }
    pub const fn profile(self) -> &'static str {
        CORE_VALIDATION_PROFILE
    }
    pub const fn operation_index(self) -> Option<usize> {
        match self {
            Self::LimitExceeded(_) => None,
            Self::Property {
                operation_index, ..
            } => Some(operation_index),
        }
    }
    pub fn limit(self) -> Option<(&'static str, usize)> {
        match self {
            Self::LimitExceeded(limit) => Some((limit.id(), limit.maximum())),
            Self::Property { error, .. } => error.limit().map(|(limit, max)| (limit.id(), max)),
        }
    }
}

enum ChargeFailure {
    BatchPayload,
    Property(SchemaError),
}
impl From<SchemaError> for ChargeFailure {
    fn from(error: SchemaError) -> Self {
        Self::Property(error)
    }
}

fn charge_input(
    measure: &mut BatchInputMeasure,
    input: SuppliedInput<'_>,
) -> Result<(), ChargeFailure> {
    match input {
        SuppliedInput::None => Ok(()),
        SuppliedInput::Text(text) => measure.charge(text.len()),
        SuppliedInput::Insert(block) => {
            measure.charge(block.text().map_or(0, str::len))?;
            // The known typed projection has at most one small scalar
            // property. Schema admission and projected quotas are still
            // checked against the exact current bound stage later.
            let (_, properties) = known_block_properties(block)?;
            account_supplied_properties(
                properties
                    .iter()
                    .map(|(key, value)| (key.as_str(), Some(value))),
                |amount| measure.charge(amount),
            )
        }
        SuppliedInput::Properties(entries) => {
            // Count the record, keys and supplied Set values using the
            // same decoded property grammar. Unset supplies a key but no
            // value payload; it is not Null, and field permission/required
            // removal remain separate local-stage decisions.
            account_supplied_properties(
                entries.iter().map(|entry| match entry {
                    PropertyChange::Set { key, value } => (key.as_str(), Some(value)),
                    PropertyChange::Unset { key } => (key.as_str(), None),
                }),
                |amount| measure.charge(amount),
            )
        }
    }
}

/// Preflight actual borrowed supplied inputs before any staging. The caller
/// has already allocated these typed Rust values; a wire decoder must
/// independently bound framing and input allocation as it reads data. Count
/// every actual submitted operation and operand, including later overwritten
/// content and no-op inputs. Stop when a known quota is exceeded rather
/// than inspect later malformed values. The actual transaction must validate
/// context first and derive one borrowed view per submitted operation.
pub fn preflight_supplied_inputs(
    inputs: &[SuppliedInput<'_>],
) -> Result<BatchInputMeasure, BatchInputError> {
    if inputs.len() > BatchInputLimit::Operations.maximum() {
        return Err(BatchInputError::LimitExceeded(BatchInputLimit::Operations));
    }
    let mut measure = BatchInputMeasure {
        operations: inputs.len(),
        payload_bytes: 0,
    };
    for (operation_index, input) in inputs.iter().copied().enumerate() {
        charge_input(&mut measure, input).map_err(|error| match error {
            ChargeFailure::BatchPayload => {
                BatchInputError::LimitExceeded(BatchInputLimit::PayloadBytes)
            }
            ChargeFailure::Property(error) => BatchInputError::Property {
                operation_index,
                error,
            },
        })?;
    }
    Ok(measure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_charge_refuses_arithmetic_overflow_without_changing_measure() {
        let mut measure = BatchInputMeasure {
            operations: 1,
            payload_bytes: BatchInputLimit::PayloadBytes.maximum(),
        };
        assert!(matches!(
            measure.charge(usize::MAX),
            Err(ChargeFailure::BatchPayload)
        ));
        assert_eq!(
            measure.payload_bytes(),
            BatchInputLimit::PayloadBytes.maximum()
        );
        assert!(matches!(
            measure.charge(1),
            Err(ChargeFailure::BatchPayload)
        ));
        // No wrap, truncation or partial count update on refusal.
        assert_eq!(
            measure.payload_bytes(),
            BatchInputLimit::PayloadBytes.maximum()
        );
    }
}
