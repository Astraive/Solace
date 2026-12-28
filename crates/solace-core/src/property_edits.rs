//! Checked, scoped property edit staging for the exact admitted schema.
//!
//! A patch produces an immutable proposed replacement over its source
//! snapshot. It cannot publish a new snapshot, advance the revision, grant
//! host access, execute extensions or stand in for transaction authority.

use crate::{
    block_schema::{
        DocumentAdmissionError, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot, SchemaError,
        construct_block, known_block_properties,
    },
    block_store::LookupError,
    model::{Block, BlockId, ModelError},
};
use std::collections::BTreeSet;

/// Missing entries leave their old properties untouched. Setting a value
/// (including Null) is distinct from explicitly unsetting a named property.
/// Patch keys are exact, with no coercion, case folding or path interpretation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PropertyChange {
    Set { key: String, value: PropertyValue },
    Unset { key: String },
}

impl PropertyChange {
    fn key(&self) -> &str {
        match self {
            Self::Set { key, .. } | Self::Unset { key } => key,
        }
    }
}

/// Bounded typed refusal with no input key, value or identifier echoed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PropertyEditError {
    Lookup(LookupError),
    Schema(SchemaError),
    Model(ModelError),
}

impl From<SchemaError> for PropertyEditError {
    fn from(error: SchemaError) -> Self {
        Self::Schema(error)
    }
}

impl From<DocumentAdmissionError> for PropertyEditError {
    fn from(error: DocumentAdmissionError) -> Self {
        match error {
            DocumentAdmissionError::Schema(error) => Self::Schema(error),
            DocumentAdmissionError::Model(error) => Self::Model(error),
        }
    }
}

/// A proposed one-block change borrowing its exact immutable source. No
/// revision or lineage has been assigned to the proposal. All other records
/// and all ordered edges are borrowed from the source, not copied or changed.
pub struct StagedPropertyEdit<'a> {
    source: &'a SchemaBoundSnapshot,
    original: &'a Block,
    replacement: Option<Block>,
    changed_keys: Vec<String>,
}

impl<'a> StagedPropertyEdit<'a> {
    pub fn source(&self) -> &'a SchemaBoundSnapshot {
        self.source
    }

    pub fn original(&self) -> &'a Block {
        self.original
    }

    /// The original record for no-change, otherwise only the checked
    /// replacement with the same identity, kind, text/marks and children.
    pub fn proposed_block(&self) -> &Block {
        self.replacement.as_ref().unwrap_or(self.original)
    }

    /// Actual changed names, in exact lexicographical order, not all
    /// submitted keys or arbitrary input paths. Empty indicates no change.
    pub fn changed_keys(&self) -> &[String] {
        &self.changed_keys
    }

    /// Read the candidate target or the unchanged indexed source block.
    pub fn lookup(&self, id: &BlockId) -> Result<&Block, LookupError> {
        if id == self.original.id() {
            Ok(self.proposed_block())
        } else {
            self.source.model().lookup(id)
        }
    }

    /// Read the proposal in the source's exact semantic preorder; the
    /// borrowed parent/root child lists remain the source's original lists.
    /// This is a lazy view, not a newly admitted or published snapshot.
    pub fn blocks(&self) -> impl ExactSizeIterator<Item = &Block> {
        self.source.blocks().iter().map(|block| {
            if block.id() == self.original.id() {
                self.proposed_block()
            } else {
                block
            }
        })
    }
}

/// Validate the complete resulting property record under the exact rules
/// retained by the source snapshot, then form a checked typed proposal.
/// Duplicate patch keys are refused before applying entries; an explicit
/// unset of an absent key is refused in the current closed review schema
/// (there are no optional admitted properties). Unsetting a required key is
/// rejected by schema validation. No failure mutates any existing record.
///
/// Only review-core v1's known fixed-size property representation is
/// admitted today. A supported update cannot change property-accounting
/// bytes, text budgets, block count, depth or topology. Recheck the exact
/// accounting invariant rather than widening the model with future fields.
pub fn stage_property_edit<'a>(
    source: &'a SchemaBoundSnapshot,
    id: &BlockId,
    patch: Vec<PropertyChange>,
) -> Result<StagedPropertyEdit<'a>, PropertyEditError> {
    let original = source
        .model()
        .lookup(id)
        .map_err(PropertyEditError::Lookup)?;
    let schema = source.bound_schema();
    let old_charge = schema.validate_known_block(original)?;

    // Keep duplicate detection separate from candidate editing, including
    // set/unset pairs and equal repeated values. Never collapse input keys.
    let mut seen = BTreeSet::new();
    for entry in &patch {
        if !seen.insert(entry.key()) {
            return Err(SchemaError::DuplicatePropertyKey.into());
        }
    }

    let (block_type, mut properties) = known_block_properties(original)?;
    let mut changed_keys = Vec::new();
    for entry in patch {
        match entry {
            PropertyChange::Set { key, value } => {
                if let Some((_, current)) = properties.iter_mut().find(|(name, _)| name == &key) {
                    if *current != value {
                        *current = value;
                        changed_keys.push(key);
                    }
                } else {
                    changed_keys.push(key.clone());
                    properties.push((key, value));
                }
            }
            PropertyChange::Unset { key } => {
                let index = properties
                    .iter()
                    .position(|(name, _)| name == &key)
                    .ok_or(SchemaError::InvalidProperty)?;
                properties.remove(index);
                changed_keys.push(key);
            }
        }
    }

    // Validation accounts decoded shape/quota before strict field matching.
    // The complete record prevents required removals or unknown sets from
    // becoming partially observable or falling back to the original value.
    let candidate_charge = schema
        .validate_properties(block_type, &properties)?
        .accounted_bytes();
    if candidate_charge != old_charge {
        // All currently admitted property shapes have fixed charge. Future
        // variable-sized live fields must provide checked document-total
        // staging, not silently extend this fixed-size implementation.
        return Err(SchemaError::InvalidProperty.into());
    }

    let replacement = if changed_keys.is_empty() {
        None
    } else {
        let candidate = construct_block(SchemaBlockInput {
            id: original.id().clone(),
            block_type: block_type.into(),
            properties,
            child_ids: original.child_ids().to_vec(),
            text: original.rich_text().cloned(),
        })?;
        if schema.validate_known_block(&candidate)? != candidate_charge {
            return Err(SchemaError::InvalidProperty.into());
        }
        Some(candidate)
    };

    changed_keys.sort_unstable();
    Ok(StagedPropertyEdit {
        source,
        original,
        replacement,
        changed_keys,
    })
}
