//! Explicit recovery from one committed local engine boundary.
//!
//! A capture couples exact lineage/schema/profile/revision context to the
//! already-admitted immutable model. It is neither an ordinary compact
//! change set nor a renderer projection, portable representation, durable
//! receipt, or subscription acknowledgement.
use crate::{
    Revision,
    block_schema::SchemaBoundSnapshot,
    transactions::{TransactionContext, TransactionSession},
};
use std::sync::Arc;

/// Read-only authority-minted pair. Callers cannot construct a capture by
/// combining a context and another model, even when lexical IDs match.
pub struct RevisionedSnapshot {
    context: TransactionContext,
    view: Arc<SchemaBoundSnapshot>,
}

impl RevisionedSnapshot {
    /// Exact source document, opaque local lineage, schema, profile and revision.
    pub fn context(&self) -> &TransactionContext {
        &self.context
    }

    pub fn revision(&self) -> Revision {
        self.context.base_revision
    }

    /// One immutable admitted view with deterministic semantic preorder.
    /// The same allocation may remain readable across later accepted edits.
    pub fn view(&self) -> &Arc<SchemaBoundSnapshot> {
        &self.view
    }
}

impl TransactionSession {
    /// Explicitly obtain the complete current committed view for recovery.
    /// Both values are captured through the same immutable session borrow;
    /// no staged model can be observed and no deep model copy is performed.
    /// Does not drain a handoff, acknowledge delivery, alter history or
    /// establish a selection. Callers adopt this capture separately.
    pub fn revisioned_snapshot(&self) -> RevisionedSnapshot {
        #[cfg(test)]
        crate::change_sets::fixture_trace::recovery_snapshot_read();
        RevisionedSnapshot {
            context: self.context(),
            view: self.snapshot(),
        }
    }
}
