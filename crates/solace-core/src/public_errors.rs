//! Bounded native projection of the CORE-003 transaction diagnostics.
//!
//! A public value owns only finite, reviewed semantic identifiers and a
//! checked operation position. No input strings, private error source,
//! arbitrary description or serialized protocol is held here. A native
//! internal fault is separate from a known validation refusal; transport
//! outcome recovery and the encoded diagnostic-byte cap belong to bindings.
//! Binding-facing dispatch uses the public entrypoints below, not raw
//! lower-level core error Debug output. No transport encoding is chosen.

use crate::{
    block_schema::{CORE_VALIDATION_PROFILE, PropertyLimit},
    model::{MAX_BLOCK_TEXT_BYTES, MAX_DOCUMENT_TEXT_BYTES},
    selection_mapping::{SelectionRequest, SelectionTransactionOutcome},
    transaction_input::BatchInputLimit,
    transactions::{
        CompatibilityReason, TransactionBatch, TransactionError, TransactionOutcome,
        TransactionSession, ValidationDiagnostic,
    },
    tree_validation::{MAX_BLOCK_COUNT, MAX_TREE_DEPTH},
};
use std::fmt;

/// Public CORE-003 validation class. Faults are not a validation class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicClass {
    StaleRevision,
    MalformedData,
    SchemaMismatch,
    InvalidTarget,
    InvalidRange,
    QuotaRejected,
}
impl PublicClass {
    pub const fn id(self) -> &'static str {
        match self {
            Self::StaleRevision => "stale-revision",
            Self::MalformedData => "malformed-data",
            Self::SchemaMismatch => "schema-mismatch",
            Self::InvalidTarget => "invalid-target",
            Self::InvalidRange => "invalid-range",
            Self::QuotaRejected => "quota-rejected",
        }
    }
}

/// Exact named input quota in the bound CORE-003 profile. Diagnostic bytes
/// govern an encoder's output, not a fabricated native input rejection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicLimit {
    TreeDepth,
    BlockCount,
    BlockTextBytes,
    DocumentTextBytes,
    BlockPropertyBytes,
    DocumentPropertyBytes,
    PropertyDepth,
    BatchOperations,
    BatchPayloadBytes,
}
impl PublicLimit {
    pub const fn id(self) -> &'static str {
        match self {
            Self::TreeDepth => "tree-depth",
            Self::BlockCount => "block-count",
            Self::BlockTextBytes => "block-text-bytes",
            Self::DocumentTextBytes => "document-text-bytes",
            Self::BlockPropertyBytes => PropertyLimit::BlockPropertyBytes.id(),
            Self::DocumentPropertyBytes => PropertyLimit::DocumentPropertyBytes.id(),
            Self::PropertyDepth => PropertyLimit::PropertyDepth.id(),
            Self::BatchOperations => BatchInputLimit::Operations.id(),
            Self::BatchPayloadBytes => BatchInputLimit::PayloadBytes.id(),
        }
    }
    pub const fn maximum(self) -> u32 {
        // All exact v1 profile limits fit a portable unsigned 32-bit count.
        // Reuse the profile owners' constants, not a second quota table.
        let maximum = match self {
            Self::TreeDepth => MAX_TREE_DEPTH,
            Self::BlockCount => MAX_BLOCK_COUNT,
            Self::BlockTextBytes => MAX_BLOCK_TEXT_BYTES,
            Self::DocumentTextBytes => MAX_DOCUMENT_TEXT_BYTES,
            Self::BlockPropertyBytes => PropertyLimit::BlockPropertyBytes.maximum(),
            Self::DocumentPropertyBytes => PropertyLimit::DocumentPropertyBytes.maximum(),
            Self::PropertyDepth => PropertyLimit::PropertyDepth.maximum(),
            Self::BatchOperations => BatchInputLimit::Operations.maximum(),
            Self::BatchPayloadBytes => BatchInputLimit::PayloadBytes.maximum(),
        };
        assert!(maximum <= u32::MAX as usize);
        maximum as u32
    }
    fn from_diagnostic(id: &str, maximum: usize) -> Option<Self> {
        let limit = match id {
            "tree-depth" => Self::TreeDepth,
            "block-count" => Self::BlockCount,
            "block-text-bytes" => Self::BlockTextBytes,
            "document-text-bytes" => Self::DocumentTextBytes,
            "block-property-bytes" => Self::BlockPropertyBytes,
            "document-property-bytes" => Self::DocumentPropertyBytes,
            "property-depth" => Self::PropertyDepth,
            "batch-operations" => Self::BatchOperations,
            "batch-payload-bytes" => Self::BatchPayloadBytes,
            _ => return None,
        };
        (maximum == limit.maximum() as usize).then_some(limit)
    }
}

/// A reason determines its class. A quota reason necessarily owns its
/// exact named limit; no mismatched class/reason or optional quota maximum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicReason {
    BaseRevisionMismatch,
    InvalidScalarEncoding,
    InvalidFieldShape,
    DuplicatePropertyKey,
    UnsupportedSchema,
    UnsupportedValidationProfile,
    UnknownBlockType,
    InvalidProperty,
    UnknownMark,
    IncompatibleBlockType,
    IncompatibleBlockProperties,
    WrongDocument,
    MissingBlock,
    DeletedBlock,
    DuplicateBlockId,
    RootMisuse,
    InvalidParent,
    Cycle,
    NonTextTarget,
    SameBlock,
    InvalidSurvivor,
    DifferentParent,
    NonadjacentBlocks,
    InvalidIndex,
    InvalidOffsetUnit,
    OffsetOutsideText,
    OffsetNotInteger,
    OffsetOverflow,
    NotScalarBoundary,
    NotGraphemeBoundary,
    InvalidInterval,
    ConflictingAffinity,
    LimitExceeded(PublicLimit),
}
impl PublicReason {
    pub const fn class(self) -> PublicClass {
        match self {
            Self::BaseRevisionMismatch => PublicClass::StaleRevision,
            Self::InvalidScalarEncoding | Self::InvalidFieldShape | Self::DuplicatePropertyKey => {
                PublicClass::MalformedData
            }
            Self::UnsupportedSchema
            | Self::UnsupportedValidationProfile
            | Self::UnknownBlockType
            | Self::InvalidProperty
            | Self::UnknownMark
            | Self::IncompatibleBlockType
            | Self::IncompatibleBlockProperties => PublicClass::SchemaMismatch,
            Self::WrongDocument
            | Self::MissingBlock
            | Self::DeletedBlock
            | Self::DuplicateBlockId
            | Self::RootMisuse
            | Self::InvalidParent
            | Self::Cycle
            | Self::NonTextTarget
            | Self::SameBlock
            | Self::InvalidSurvivor
            | Self::DifferentParent
            | Self::NonadjacentBlocks => PublicClass::InvalidTarget,
            Self::InvalidIndex
            | Self::InvalidOffsetUnit
            | Self::OffsetOutsideText
            | Self::OffsetNotInteger
            | Self::OffsetOverflow
            | Self::NotScalarBoundary
            | Self::NotGraphemeBoundary
            | Self::InvalidInterval
            | Self::ConflictingAffinity => PublicClass::InvalidRange,
            Self::LimitExceeded(_) => PublicClass::QuotaRejected,
        }
    }
    pub const fn id(self) -> &'static str {
        match self {
            Self::BaseRevisionMismatch => "base-revision-mismatch",
            Self::InvalidScalarEncoding => "invalid-scalar-encoding",
            Self::InvalidFieldShape => "invalid-field-shape",
            Self::DuplicatePropertyKey => "duplicate-property-key",
            Self::UnsupportedSchema => "unsupported-schema",
            Self::UnsupportedValidationProfile => "unsupported-validation-profile",
            Self::UnknownBlockType => "unknown-block-type",
            Self::InvalidProperty => "invalid-property",
            Self::UnknownMark => "unknown-mark",
            Self::IncompatibleBlockType => "incompatible-block-type",
            Self::IncompatibleBlockProperties => "incompatible-block-properties",
            Self::WrongDocument => "wrong-document",
            Self::MissingBlock => "missing-block",
            Self::DeletedBlock => "deleted-block",
            Self::DuplicateBlockId => "duplicate-block-id",
            Self::RootMisuse => "root-misuse",
            Self::InvalidParent => "invalid-parent",
            Self::Cycle => "cycle",
            Self::NonTextTarget => "non-text-target",
            Self::SameBlock => "same-block",
            Self::InvalidSurvivor => "invalid-survivor",
            Self::DifferentParent => "different-parent",
            Self::NonadjacentBlocks => "nonadjacent-blocks",
            Self::InvalidIndex => "invalid-index",
            Self::InvalidOffsetUnit => "invalid-offset-unit",
            Self::OffsetOutsideText => "offset-outside-text",
            Self::OffsetNotInteger => "offset-not-integer",
            Self::OffsetOverflow => "offset-overflow",
            Self::NotScalarBoundary => "not-scalar-boundary",
            Self::NotGraphemeBoundary => "not-grapheme-boundary",
            Self::InvalidInterval => "invalid-interval",
            Self::ConflictingAffinity => "conflicting-affinity",
            Self::LimitExceeded(_) => "limit-exceeded",
        }
    }
    pub const fn limit(self) -> Option<PublicLimit> {
        match self {
            Self::LimitExceeded(limit) => Some(limit),
            _ => None,
        }
    }
    // The native owner currently returns bounded static class/reason pairs.
    // Project only reviewed labels, never arbitrary strings or Debug output.
    // Unknown/mismatched internal records fail closed as nonvalidation fault.
    fn from_diagnostic(diagnostic: ValidationDiagnostic) -> Option<Self> {
        let reason = match diagnostic.reason() {
            "base-revision-mismatch" => Self::BaseRevisionMismatch,
            "invalid-scalar-encoding" => Self::InvalidScalarEncoding,
            "invalid-field-shape" => Self::InvalidFieldShape,
            "duplicate-property-key" => Self::DuplicatePropertyKey,
            "unsupported-schema" => Self::UnsupportedSchema,
            "unsupported-validation-profile" => Self::UnsupportedValidationProfile,
            "unknown-block-type" => Self::UnknownBlockType,
            "invalid-property" => Self::InvalidProperty,
            "unknown-mark" => Self::UnknownMark,
            "wrong-document" => Self::WrongDocument,
            "missing-block" => Self::MissingBlock,
            "deleted-block" => Self::DeletedBlock,
            "duplicate-block-id" => Self::DuplicateBlockId,
            "root-misuse" => Self::RootMisuse,
            "invalid-parent" => Self::InvalidParent,
            "cycle" => Self::Cycle,
            "non-text-target" => Self::NonTextTarget,
            "invalid-index" => Self::InvalidIndex,
            "invalid-offset-unit" => Self::InvalidOffsetUnit,
            "offset-outside-text" => Self::OffsetOutsideText,
            "offset-not-integer" => Self::OffsetNotInteger,
            "offset-overflow" => Self::OffsetOverflow,
            "not-scalar-boundary" => Self::NotScalarBoundary,
            "not-grapheme-boundary" => Self::NotGraphemeBoundary,
            "invalid-interval" => Self::InvalidInterval,
            "conflicting-affinity" => Self::ConflictingAffinity,
            "limit-exceeded" => {
                let (id, maximum) = diagnostic.limit()?;
                Self::LimitExceeded(PublicLimit::from_diagnostic(id, maximum)?)
            }
            _ => return None,
        };
        if diagnostic.class() != reason.class().id()
            || reason.limit().is_some() != diagnostic.limit().is_some()
            || diagnostic.profile() != CORE_VALIDATION_PROFILE
        {
            return None;
        }
        Some(reason)
    }
    fn from_compatibility(reason: CompatibilityReason) -> Self {
        match reason {
            CompatibilityReason::SplitSiblingType | CompatibilityReason::JoinIncompatibleType => {
                Self::IncompatibleBlockType
            }
            CompatibilityReason::JoinIncompatibleProperties => Self::IncompatibleBlockProperties,
            CompatibilityReason::JoinSameBlock => Self::SameBlock,
            CompatibilityReason::JoinInvalidSurvivor => Self::InvalidSurvivor,
            CompatibilityReason::JoinDifferentParent => Self::DifferentParent,
            CompatibilityReason::JoinNonAdjacent => Self::NonadjacentBlocks,
        }
    }
}

// A real admitted batch has no operation position beyond 1023. Never copy
// an out-of-bounds raw index or truncate it into a different legal position.
fn bounded_index(index: Option<usize>) -> Result<Option<u16>, ()> {
    index
        .map(|i| {
            if i >= BatchInputLimit::Operations.maximum() {
                return Err(());
            }
            u16::try_from(i).map_err(|_| ())
        })
        .transpose()
}

/// Finite native validation value, read-only and independent of document
/// content. Optional observed counts are not invented: the current driver
/// reports a named limit and maximum, not an authoritative observed count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicValidationError {
    reason: PublicReason,
    operation_index: Option<u16>,
}
impl PublicValidationError {
    pub const fn kind(self) -> PublicReason {
        self.reason
    }
    pub const fn class_kind(self) -> PublicClass {
        self.reason.class()
    }
    pub const fn class(self) -> &'static str {
        self.class_kind().id()
    }
    pub const fn reason(self) -> &'static str {
        self.reason.id()
    }
    pub const fn profile(self) -> &'static str {
        CORE_VALIDATION_PROFILE
    }
    pub fn operation_index(self) -> Option<usize> {
        self.operation_index.map(usize::from)
    }
    pub const fn limit(self) -> Option<PublicLimit> {
        self.reason.limit()
    }
}

/// The synchronous native owner did not publish a commit. Internal causes
/// and diagnostic subtype are deliberately not exposed. This is NOT a
/// validation class or a claim about interrupted external handoffs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicFault {
    operation_index: Option<u16>,
}
impl PublicFault {
    pub const fn status(self) -> &'static str {
        "not-committed"
    }
    pub fn operation_index(self) -> Option<usize> {
        self.operation_index.map(usize::from)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicError {
    Rejected(PublicValidationError),
    Fault(PublicFault),
}
impl PublicError {
    fn fault(index: Option<usize>) -> Self {
        Self::Fault(PublicFault {
            operation_index: bounded_index(index).ok().flatten(),
        })
    }
    fn validation(reason: PublicReason, index: Option<usize>) -> Self {
        match bounded_index(index) {
            Ok(operation_index) => Self::Rejected(PublicValidationError {
                reason,
                operation_index,
            }),
            Err(()) => Self::fault(None),
        }
    }
}
impl From<TransactionError> for PublicError {
    fn from(error: TransactionError) -> Self {
        match error {
            TransactionError::Rejected(diagnostic) => {
                match PublicReason::from_diagnostic(diagnostic) {
                    Some(reason) => Self::validation(reason, diagnostic.operation_index()),
                    None => Self::fault(diagnostic.operation_index()),
                }
            }
            TransactionError::Compatibility {
                operation_index,
                reason,
            } => Self::validation(
                PublicReason::from_compatibility(reason),
                Some(operation_index),
            ),
            TransactionError::Internal {
                operation_index,
                fault: _,
            } => Self::fault(operation_index),
        }
    }
}
impl fmt::Display for PublicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Rejected(error) => {
                write!(
                    f,
                    "{} / {} ({})",
                    error.class(),
                    error.reason(),
                    error.profile()
                )?;
                if let Some(index) = error.operation_index() {
                    write!(f, "; operationIndex={index}")?;
                }
                if let Some(limit) = error.limit() {
                    write!(f, "; limit={}, maximum={}", limit.id(), limit.maximum())?;
                }
                Ok(())
            }
            Self::Fault(fault) => {
                write!(f, "internal fault ({})", fault.status())?;
                if let Some(index) = fault.operation_index() {
                    write!(f, "; operationIndex={index}")?;
                }
                Ok(())
            }
        }
    }
}
impl std::error::Error for PublicError {}

impl TransactionSession {
    /// Apply the same authoritative native transaction exactly once and
    /// project only its failure. Changed and NoChange are returned untouched.
    pub fn apply_public(
        &mut self,
        batch: TransactionBatch,
    ) -> Result<TransactionOutcome, PublicError> {
        self.apply(batch).map_err(PublicError::from)
    }

    /// Use the same CORE-021 selection-aware dispatch once. Valid mapped,
    /// unresolved and NoChange outcomes pass through without reconstruction;
    /// an invalid source or later operation projects only its typed refusal.
    pub fn apply_public_with_selection(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, PublicError> {
        self.apply_with_selection(batch, selection)
            .map_err(PublicError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        transaction_error::{StageFailure, envelope},
        transactions::InternalFault,
    };

    // These are projection-only calibrations of the real native mapper.
    // They intentionally do not claim that typed Rust can carry malformed
    // wire encodings or that these synthetic faults occurred in a session.
    fn validation(
        error: TransactionError,
        class: &str,
        reason: &str,
        index: Option<usize>,
    ) -> PublicValidationError {
        let public = PublicError::from(error);
        let PublicError::Rejected(value) = public else {
            panic!("known diagnostic was not projected")
        };
        assert_eq!(value.class(), class);
        assert_eq!(value.class_kind().id(), class);
        assert_eq!(value.kind().id(), reason);
        assert_eq!(value.reason(), reason);
        assert_eq!(value.profile(), "core-validation-v1");
        assert_eq!(value.operation_index(), index);
        assert!(std::error::Error::source(&public).is_none());
        assert!(public.to_string().len() <= 1024);
        value
    }

    // An independent compact ASCII reference shape, used only to bound
    // the finite native field inventory. This is NOT a wire encoder or a
    // binding diagnostic-byte qualification. A codec must test its actual
    // encoded output independently, including optional detail omission.
    fn reference_bytes(value: PublicValidationError) -> usize {
        let mut fields = format!(
            r#"{{"profile":"{}","class":"{}","reason":"{}""#,
            value.profile(),
            value.class(),
            value.reason()
        );
        if let Some(index) = value.operation_index() {
            fields.push_str(&format!(r#","operationIndex":{index}"#));
        }
        if let Some(limit) = value.limit() {
            fields.push_str(&format!(
                r#","limit":"{}","maximum":{}"#,
                limit.id(),
                limit.maximum()
            ));
        }
        fields.push('}');
        assert!(fields.is_ascii());
        fields.len()
    }

    #[test]
    fn reviewed_finite_reason_and_quota_fields_have_small_reference_bound() {
        let stable = [
            ("stale-revision", "base-revision-mismatch"),
            ("malformed-data", "invalid-scalar-encoding"),
            ("malformed-data", "invalid-field-shape"),
            ("malformed-data", "duplicate-property-key"),
            ("schema-mismatch", "unsupported-schema"),
            ("schema-mismatch", "unsupported-validation-profile"),
            ("schema-mismatch", "unknown-block-type"),
            ("schema-mismatch", "invalid-property"),
            ("schema-mismatch", "unknown-mark"),
            ("invalid-target", "wrong-document"),
            ("invalid-target", "missing-block"),
            ("invalid-target", "deleted-block"),
            ("invalid-target", "duplicate-block-id"),
            ("invalid-target", "root-misuse"),
            ("invalid-target", "invalid-parent"),
            ("invalid-target", "cycle"),
            ("invalid-target", "non-text-target"),
            ("invalid-range", "invalid-index"),
            ("invalid-range", "invalid-offset-unit"),
            ("invalid-range", "offset-outside-text"),
            ("invalid-range", "offset-not-integer"),
            ("invalid-range", "offset-overflow"),
            ("invalid-range", "not-scalar-boundary"),
            ("invalid-range", "not-grapheme-boundary"),
            ("invalid-range", "invalid-interval"),
            ("invalid-range", "conflicting-affinity"),
        ];
        let mut largest = 0usize;
        for (class, reason) in stable {
            let envelope = validation(envelope(class, reason), class, reason, None);
            assert_eq!(envelope.limit(), None);
            largest = largest.max(reference_bytes(envelope));
            let localized = validation(
                StageFailure::validation(class, reason).at(1023),
                class,
                reason,
                Some(1023),
            );
            assert_eq!(localized.limit(), None);
            largest = largest.max(reference_bytes(localized));
        }
        for (reason, class, label) in [
            (
                CompatibilityReason::SplitSiblingType,
                "schema-mismatch",
                "incompatible-block-type",
            ),
            (
                CompatibilityReason::JoinIncompatibleType,
                "schema-mismatch",
                "incompatible-block-type",
            ),
            (
                CompatibilityReason::JoinIncompatibleProperties,
                "schema-mismatch",
                "incompatible-block-properties",
            ),
            (
                CompatibilityReason::JoinSameBlock,
                "invalid-target",
                "same-block",
            ),
            (
                CompatibilityReason::JoinInvalidSurvivor,
                "invalid-target",
                "invalid-survivor",
            ),
            (
                CompatibilityReason::JoinDifferentParent,
                "invalid-target",
                "different-parent",
            ),
            (
                CompatibilityReason::JoinNonAdjacent,
                "invalid-target",
                "nonadjacent-blocks",
            ),
        ] {
            let value = validation(
                TransactionError::Compatibility {
                    operation_index: 1023,
                    reason,
                },
                class,
                label,
                Some(1023),
            );
            assert_eq!(value.limit(), None);
            largest = largest.max(reference_bytes(value));
        }
        for (id, maximum) in [
            ("tree-depth", 128),
            ("block-count", 100_000),
            ("block-text-bytes", 1_048_576),
            ("document-text-bytes", 67_108_864),
            ("block-property-bytes", 65_536),
            ("document-property-bytes", 16_777_216),
            ("property-depth", 32),
            ("batch-operations", 1024),
            ("batch-payload-bytes", 8_388_608),
        ] {
            let value = validation(
                StageFailure::quota(id, maximum).at(1023),
                "quota-rejected",
                "limit-exceeded",
                Some(1023),
            );
            let limit = value.limit().expect("required quota detail");
            assert_eq!(limit.id(), id);
            assert_eq!(limit.maximum() as usize, maximum);
            largest = largest.max(reference_bytes(value));
        }
        // The largest finite compact-reference record is quota-rejected,
        // document-property-bytes with operation 1023. It is far below the
        // required maximum; actual encoding still belongs to the binding.
        assert_eq!(largest, 158);
        assert!(largest <= 1024);
    }

    #[test]
    fn unexpected_internal_causes_and_inconsistent_diagnostics_do_not_leak() {
        let expected = PublicError::fault(Some(11));
        for fault in [
            InternalFault::InconsistentStage,
            InternalFault::ComputedFormatting,
            InternalFault::RevisionExhausted,
        ] {
            let value = PublicError::from(TransactionError::Internal {
                operation_index: Some(11),
                fault,
            });
            assert_eq!(value, expected);
            let PublicError::Fault(public) = value else {
                panic!("internal fault became validation")
            };
            assert_eq!(public.status(), "not-committed");
            assert_eq!(public.operation_index(), Some(11));
            assert!(std::error::Error::source(&value).is_none());
            assert!(!format!("{value:?}").contains(&format!("{fault:?}")));
        }
        // Deliberately injected internal-record calibration, not an actual
        // native driver failure. Never retain an unreviewed label, mismatched
        // class, wrong required limit maximum, or a diagnostic-output limit
        // disguised as an input rejection.
        for invalid in [
            StageFailure::validation("schema-mismatch", "PRIVATE_INTERNAL_SENTINEL").at(11),
            StageFailure::validation("schema-mismatch", "missing-block").at(11),
            StageFailure::validation("quota-rejected", "limit-exceeded").at(11),
            StageFailure::quota("block-text-bytes", 42).at(11),
            StageFailure::quota("diagnostic-bytes", 1024).at(11),
            StageFailure::Validation {
                class: "invalid-target",
                reason: "missing-block",
                limit: Some(("block-count", 100_000)),
            }
            .at(11),
        ] {
            let value = PublicError::from(invalid);
            assert_eq!(value, expected);
            assert!(!format!("{value:?} {value}").contains("PRIVATE_INTERNAL_SENTINEL"));
        }
    }

    #[test]
    fn impossible_operation_positions_are_not_truncated_into_public_indices() {
        for index in [1024, usize::MAX] {
            for error in [
                StageFailure::target("missing-block").at(index),
                TransactionError::Compatibility {
                    operation_index: index,
                    reason: CompatibilityReason::JoinSameBlock,
                },
                TransactionError::Internal {
                    operation_index: Some(index),
                    fault: InternalFault::InconsistentStage,
                },
            ] {
                let PublicError::Fault(value) = PublicError::from(error) else {
                    panic!("out-of-bounds operation position was propagated")
                };
                assert_eq!(value.operation_index(), None);
            }
        }
    }
}
