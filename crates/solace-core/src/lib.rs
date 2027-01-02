//! Native core revision primitives and typed document model.
//!
//! The model is not a full editor, transaction engine, rich-text codec,
//! persistence service, or platform binding.

#![forbid(unsafe_code)]

pub mod block_deletion;
pub mod block_insertion;
pub mod block_join;
pub mod block_moves;
pub mod block_schema;
pub mod block_split;
pub mod block_store;
pub mod change_sets;
pub mod content_constraints;
pub mod document_queries;
#[cfg(feature = "native-extension-metadata")]
pub mod extension_metadata;
pub mod guarded_session;
pub mod mark_edits;
pub mod mark_schema;
pub mod model;
pub mod projection_budget;
pub mod property_edits;
pub mod public_errors;
pub mod redo;
pub mod rich_text;
pub mod selection_mapping;
pub mod snapshot;
pub mod text_edits;
pub mod text_offsets;
mod transaction_error;
mod transaction_handoff;
pub mod transaction_input;
pub mod transaction_metadata;
pub mod transactions;
mod tree_validation;
pub mod undo;
pub mod wrap_lift;

/// An opaque in-memory revision for one document lineage.
///
/// Compare revisions only within the same lineage. This primitive alone
/// neither identifies a document nor authorizes a state transition. Its
/// internal representation is not a portable, wire, or storage format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Revision(u64);

impl Revision {
    /// Begin an independently managed document lineage.
    pub const fn initial() -> Self {
        Self(0)
    }

    /// Exact little-endian counter representation for the reviewed v1
    /// bridge context. These bytes identify no lineage or authority.
    pub const fn bridge_v1_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }

    /// Decode only the declared expected revision; the actual transaction
    /// still validates its independently bound document/lineage context.
    pub const fn from_bridge_v1_bytes(bytes: [u8; 8]) -> Self {
        Self(u64::from_le_bytes(bytes))
    }

    /// Obtain the next revision, or refuse if the internal range is exhausted.
    ///
    /// The previous value remains unchanged. Callers must still validate the
    /// transaction and lineage before publishing any accepted revision.
    pub const fn checked_next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(next) => Some(Self(next)),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Revision;

    #[test]
    fn successor_advances_without_changing_previous_revision() {
        let initial = Revision::initial();
        let next = initial
            .checked_next()
            .expect("initial revision has a successor");
        let later = next.checked_next().expect("next revision has a successor");

        assert_ne!(initial, next);
        assert_ne!(next, later);
        assert_ne!(initial, later);
        assert_eq!(initial, Revision::initial());
        assert_eq!(next.0, 1);
        assert_eq!(later.0, 2);
    }

    #[test]
    fn exhausted_revision_refuses_to_wrap() {
        let last = Revision(u64::MAX);
        let previous = Revision(u64::MAX - 1);

        assert_eq!(last.checked_next(), None);
        assert_eq!(previous.checked_next(), Some(last));
    }
}
