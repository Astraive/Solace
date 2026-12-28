//! Forward replay of the newest retained local redo group.
//!
//! This is the same private bounded authority and outcome as undo. A redo
//! accepts no arbitrary historical payload or selector; the current context
//! gates the next available immutable group. A successful replay installs
//! one fresh revision and moves that same group to undo without a new charge.
use crate::{
    transactions::{TransactionContext, TransactionError, TransactionSession},
    undo::HistoryDirection,
};

/// Both local replay directions return the same selection/transition or
/// empty-history result. No original revision stamp or editable cursor is
/// restored; a successful transition resolves its own new current context.
pub use crate::undo::UndoOutcome as RedoOutcome;

impl TransactionSession {
    /// Replay the current top of redo atomically in forward record order.
    ///
    /// Rejection (including stale/wrong-lineage context) leaves the document,
    /// both history stacks and the transition handoffs unchanged. An exhausted
    /// redo returns explicit empty history without a new revision.
    pub fn redo(&mut self, context: TransactionContext) -> Result<RedoOutcome, TransactionError> {
        self.replay_history(context, HistoryDirection::Redo)
    }
}
