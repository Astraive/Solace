//! A fresh local transaction authority with immutable protected logical
//! associations. This is a preservation boundary, not a plugin, storage or
//! host authorization system. No raw mutable session or schema-bound Arc
//! is exported; all operations and history replay use the existing driver.
use crate::{
    Revision,
    block_schema::{SchemaBoundSnapshot, SchemaIdentity},
    model::{Block, BlockId, BlockType, DocumentId, DocumentSnapshot},
    selection_mapping::{SelectionRequest, SelectionTransactionOutcome},
    transaction_input::BatchInputError,
    transactions::{
        HistoryTransitionIntake, InternalFault, OperationEffect, PendingOutboundTransitions,
        TransactionBatch, TransactionContext, TransactionError, TransactionOutcome,
        TransactionSession,
    },
    tree_validation::MAX_BLOCK_COUNT,
    undo::{HistoryDirection, HistoryGroupInfo, HistoryIntent, HistorySummary, UndoOutcome},
};
use std::{collections::HashMap, sync::Arc};

/// Distinct from core transaction validation: the codec owns the portable
/// compatibility reason. No unknown raw identity or payload is exposed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuardedError {
    Core(TransactionError),
    PreservationRequired { operation_index: Option<usize> },
}
impl From<TransactionError> for GuardedError {
    fn from(value: TransactionError) -> Self {
        Self::Core(value)
    }
}
impl From<BatchInputError> for GuardedError {
    fn from(value: BatchInputError) -> Self {
        TransactionError::from(value).into()
    }
}
impl GuardedError {
    pub(crate) const fn preservation(operation_index: Option<usize>) -> Self {
        Self::PreservationRequired { operation_index }
    }
    // The ordinary entry point supplies no guard. A preservation failure
    // there would be an impossible driver fault, not a new core reason.
    pub(crate) fn ordinary(self) -> TransactionError {
        match self {
            Self::Core(error) => error,
            Self::PreservationRequired { operation_index } => TransactionError::Internal {
                operation_index,
                fault: InternalFault::InconsistentStage,
            },
        }
    }
}
pub(crate) struct ProtectionGuard {
    document: DocumentId,
    schema: SchemaIdentity,
    validation_profile: &'static str,
    blocks: HashMap<BlockId, BlockType>,
}
impl ProtectionGuard {
    fn new(snapshot: &SchemaBoundSnapshot, ids: Vec<BlockId>) -> Result<Self, GuardedError> {
        if ids.len() > MAX_BLOCK_COUNT {
            return Err(GuardedError::preservation(None));
        }
        let mut blocks = HashMap::new();
        for id in ids {
            let block = snapshot
                .model()
                .lookup(&id)
                .map_err(|_| GuardedError::preservation(None))?;
            blocks.insert(id, block.block_type());
        }
        Ok(Self {
            document: snapshot.model().document_id().clone(),
            schema: snapshot.schema_identity().clone(),
            validation_profile: snapshot.validation_profile(),
            blocks,
        })
    }
    pub(crate) fn protected(&self, id: &BlockId) -> bool {
        self.blocks.contains_key(id)
    }
    pub(crate) fn preserves_row(&self, id: &BlockId, row: Option<&Block>) -> bool {
        match self.blocks.get(id) {
            None => true,
            Some(kind) => row.is_some_and(|block| block.id() == id && block.block_type() == *kind),
        }
    }
    pub(crate) fn effect(
        &self,
        effect: &OperationEffect,
        operation_index: usize,
    ) -> Result<(), GuardedError> {
        // Observe actual validated staged effects, including dynamic
        // ancestry and both split/join participants, not caller guesses.
        let unsafe_change = match effect {
            OperationEffect::Delete { removed, .. } => removed.iter().any(|id| self.protected(id)),
            OperationEffect::Split {
                first_id,
                second_id,
                ..
            } => self.protected(first_id) || self.protected(second_id),
            OperationEffect::Join {
                left,
                right,
                survivor,
                removed,
                ..
            } => [left, right, survivor, removed]
                .into_iter()
                .any(|id| self.protected(id)),
            OperationEffect::Insert { id, .. } => self.protected(id),
            OperationEffect::Move { .. }
            | OperationEffect::TextSplice { .. }
            | OperationEffect::Mark { .. }
            | OperationEffect::Properties { .. } => false,
        };
        if unsafe_change {
            Err(GuardedError::preservation(Some(operation_index)))
        } else {
            Ok(())
        }
    }
    pub(crate) fn snapshot(&self, snapshot: &SchemaBoundSnapshot) -> Result<(), GuardedError> {
        if snapshot.model().document_id() != &self.document
            || snapshot.schema_identity() != &self.schema
            || snapshot.validation_profile() != self.validation_profile
        {
            return Err(GuardedError::preservation(None));
        }
        // Indexed lookup per protected identity, no payload clone or whole
        // document serialization. This is not a per-keystroke latency claim.
        for id in self.blocks.keys() {
            if !self.preserves_row(id, snapshot.model().lookup(id).ok()) {
                return Err(GuardedError::preservation(None));
            }
        }
        Ok(())
    }
}
/// Fresh local guarded authority. No arbitrary prior or unguarded history
/// can be inserted, so replay records derive from earlier accepted guarded
/// operations. Ordinary known edits use the same real session implementation.
pub struct GuardedTransactionSession {
    session: TransactionSession,
    guard: ProtectionGuard,
}
impl GuardedTransactionSession {
    pub fn new(
        snapshot: Arc<SchemaBoundSnapshot>,
        protected_ids: Vec<BlockId>,
    ) -> Result<Self, GuardedError> {
        let guard = ProtectionGuard::new(&snapshot, protected_ids)?;
        Ok(Self {
            session: TransactionSession::new(snapshot),
            guard,
        })
    }
    pub fn context(&self) -> TransactionContext {
        self.session.context()
    }
    pub fn view(&self) -> GuardedSnapshotView {
        GuardedSnapshotView(self.session.snapshot())
    }
    /// Revalidate the immutable current associations for explicit export.
    /// No raw model extraction or mutation is granted.
    pub fn verify_associations(&self) -> Result<(), GuardedError> {
        self.guard.snapshot(&self.session.snapshot())
    }
    pub fn is_retired_id(&self, id: &BlockId) -> bool {
        self.session.is_retired_id(id)
    }
    pub fn history_summary(&self) -> HistorySummary {
        self.session.history_summary()
    }
    pub fn undo_top(&self) -> Option<HistoryGroupInfo> {
        self.session.undo_top()
    }
    pub fn redo_top(&self) -> Option<HistoryGroupInfo> {
        self.session.redo_top()
    }
    pub fn history_handoffs(&self) -> &HistoryTransitionIntake {
        self.session.history_handoffs()
    }
    pub fn outbound_handoffs(&self) -> &PendingOutboundTransitions {
        self.session.outbound_handoffs()
    }
    pub fn apply(&mut self, batch: TransactionBatch) -> Result<TransactionOutcome, GuardedError> {
        self.apply_with_selection(batch, SelectionRequest::Unrequested)
            .map(|result| result.into_parts().0)
    }
    pub fn apply_with_selection(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, GuardedError> {
        self.apply_with_history(batch, selection, HistoryIntent::Command)
    }
    pub fn apply_with_history(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
        intent: HistoryIntent,
    ) -> Result<SelectionTransactionOutcome, GuardedError> {
        self.session
            .apply_guarded(batch, selection, intent, Some(&self.guard))
    }
    pub fn end_typing_run(&mut self, context: TransactionContext) -> Result<(), GuardedError> {
        self.session.end_typing_run(context).map_err(Into::into)
    }
    pub fn undo(&mut self, context: TransactionContext) -> Result<UndoOutcome, GuardedError> {
        self.session
            .replay_guarded(context, HistoryDirection::Undo, Some(&self.guard))
    }
    pub fn redo(&mut self, context: TransactionContext) -> Result<UndoOutcome, GuardedError> {
        self.session
            .replay_guarded(context, HistoryDirection::Redo, Some(&self.guard))
    }
}
/// Immutable retained semantic view without a schema-bound Arc extraction.
/// It is not the ordinary RevisionedSnapshot whose view exposes that Arc.
pub struct GuardedSnapshotView(Arc<SchemaBoundSnapshot>);
impl GuardedSnapshotView {
    pub fn model(&self) -> &DocumentSnapshot {
        self.0.model()
    }
    pub fn schema_identity(&self) -> &SchemaIdentity {
        self.0.schema_identity()
    }
    pub fn validation_profile(&self) -> &'static str {
        self.0.validation_profile()
    }
    pub fn revision(&self) -> Revision {
        self.0.revision()
    }
    pub fn root_child_ids(&self) -> &[BlockId] {
        self.0.root_child_ids()
    }
    pub fn blocks(&self) -> &[Block] {
        self.0.blocks()
    }
}

// Parent is part of the known model but not a protected association: moving
// a stable block is permitted, so a guard never pins its parent or position.
