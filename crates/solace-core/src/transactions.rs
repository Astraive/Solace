//! Revision-checked, atomic local engine transactions.
//!
//! One exact admitted view and local lineage own commit authority. A batch
//! stages against its declared current context, never publishes intermediate
//! operations, and either commits one successor plus one transition handoff or
//! leaves all engine-owned state unchanged. History-transition and pending
//! outbound intake here are bounded metadata handoffs, not undo replay,
//! storage or network authority. Compact semantic change records derive from actual staged effects. Caller selection
//! mapping is per-dispatch and separate from the shared transition handoff.
//! Local reversible undo material is independently bounded and belongs only
//! to this session; its metadata never retains replay payload through queues.

use crate::{
    Revision,
    block_deletion::DeletionTarget,
    block_insertion::{FinalStageAdmissionError, StructuralStage},
    block_moves::MoveTarget,
    block_schema::{PropertyValue, SchemaBoundSnapshot, SchemaIdentity},
    block_store::{LookupError, Parent, StoreError},
    change_sets::{
        CompactSummary, Supplement, TracePhase, capture_join, capture_split, trace_scope,
    },
    content_constraints::{CompiledConstraints, Diagnostic as ConstraintDiagnostic},
    guarded_session::{GuardedError, ProtectionGuard},
    mark_edits::{MarkEditAction, checked_mark},
    model::{Block, BlockId, BlockType, DocumentId},
    projection_budget::{ProjectionAdmissionError, ProjectionState},
    property_edits::PropertyChange,
    rich_text::Mark,
    selection_mapping::{
        PendingSelection, SelectionRequest, SelectionTransactionOutcome, restore_history_selection,
    },
    transaction_error::{StageFailure, envelope},
    transaction_input::{
        BatchInputError, BatchInputLimit, SuppliedInput, preflight_supplied_inputs,
    },
    undo::{
        HistoryDirection, HistoryGroupInfo, HistoryIntent, HistoryReplayEffect, HistorySummary,
        PendingHistory, ReplayCandidateError, UndoHistory, UndoOutcome, replay_candidate,
    },
};
use std::{collections::HashSet, sync::Arc};

pub use crate::transaction_error::{
    CompatibilityReason, InternalFault, TransactionError, ValidationDiagnostic,
};
use crate::transaction_handoff::measure_handoff;
pub use crate::transaction_handoff::{
    HistoryTransitionIntake, OutboundGap, PendingOutboundTransitions,
};

/// A request's explicit declared context. The opaque local lineage token is
/// obtainable only from an existing transaction session's context, never
/// reconstructed from portable document ID or revision. No wire representation
/// or host authority is implied by this in-process token.
#[derive(Clone)]
pub struct TransactionContext {
    pub document_id: DocumentId,
    pub base_revision: Revision,
    pub schema_identity: SchemaIdentity,
    pub validation_profile: String,
    lineage: Arc<()>,
}
impl TransactionContext {
    pub fn same_lineage(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.lineage, &other.lineage)
    }
}

/// One typed operation in the caller's declared order. All ranges are
/// canonical UTF-8 byte positions on the current staged text. Source
/// identity and destination indexes are exact, never clamped or rebased.
pub enum Operation {
    Insert {
        parent: Parent,
        index: usize,
        block: Block,
    },
    Delete {
        target: DeletionTarget,
    },
    Move {
        target: MoveTarget,
        parent: Parent,
        index: usize,
    },
    ReplaceText {
        target: BlockId,
        start_byte: i64,
        end_byte: i64,
        text: String,
    },
    EditMark {
        target: BlockId,
        start_byte: i64,
        end_byte: i64,
        mark: String,
        action: MarkEditAction,
    },
    UpdateProperties {
        target: BlockId,
        patch: Vec<PropertyChange>,
    },
    Split {
        target: BlockId,
        split_byte: i64,
        new_id: BlockId,
        second_type: BlockType,
    },
    Join {
        left: BlockId,
        right: BlockId,
        survivor: BlockId,
    },
}
impl Operation {
    fn supplied(&self) -> SuppliedInput<'_> {
        match self {
            Self::Insert { block, .. } => SuppliedInput::Insert(block),
            Self::ReplaceText { text, .. } => SuppliedInput::Text(text),
            Self::UpdateProperties { patch, .. } => SuppliedInput::Properties(patch),
            Self::Delete { .. }
            | Self::Move { .. }
            | Self::EditMark { .. }
            | Self::Split { .. }
            | Self::Join { .. } => SuppliedInput::None,
        }
    }
}
pub struct TransactionBatch {
    pub context: TransactionContext,
    pub operations: Vec<Operation>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppliedCounts {
    pub live_blocks: usize,
    pub text_bytes: usize,
    pub property_bytes: usize,
}
impl AppliedCounts {
    fn from_stage(stage: &StructuralStage) -> Self {
        Self {
            live_blocks: stage.live_block_count(),
            text_bytes: stage.total_text_bytes(),
            property_bytes: stage.total_property_bytes(),
        }
    }
}

/// Actual accepted local operation facts, sufficient to identify touched
/// content and structure. They are not independently executable commands or
/// the complete CORE-005 renderer delta. Later selection/compact/history
/// owners obtain localized before/after effect data during actual staging,
/// not by replaying caller input against a different committed view.
pub enum OperationEffect {
    Insert {
        id: BlockId,
        parent: Parent,
        index: usize,
    },
    Delete {
        parent: Parent,
        index: usize,
        removed: Vec<BlockId>,
    },
    Move {
        id: BlockId,
        source_parent: Parent,
        source_index: usize,
        destination_parent: Parent,
        destination_index: usize,
    },
    TextSplice {
        id: BlockId,
        start_byte: i64,
        end_byte: i64,
        inserted_text: String,
    },
    Mark {
        id: BlockId,
        start_byte: i64,
        end_byte: i64,
        mark: Mark,
        action: MarkEditAction,
    },
    Properties {
        id: BlockId,
        entries: Vec<(String, PropertyValue)>,
    },
    Split {
        first_id: BlockId,
        second_id: BlockId,
        parent: Parent,
        second_index: usize,
        split_byte: u32,
    },
    Join {
        left: BlockId,
        right: BlockId,
        survivor: BlockId,
        parent: Parent,
        survivor_index: usize,
        old_left_byte_extent: u32,
        removed: BlockId,
    },
}
pub struct AppliedOperation {
    pub operation_index: usize,
    pub counts: AppliedCounts,
    pub effect: OperationEffect,
    pub(crate) supplement: Supplement,
}

/// Single immutable accepted-transition handoff. No old or new full model
/// is retained by this metadata record. Older committed snapshots remain
/// independently readable by callers holding their original Arc.
pub struct CommittedTransition {
    context: TransactionContext,
    revision: Revision,
    effects: Vec<AppliedOperation>,
    compact_summary: Option<CompactSummary>,
    handoff_charge: Option<usize>,
    // Ordinary and history replay journals are disjoint. An actual replay
    // uses explicit metadata with no fabricated public operation indices.
    history_replay: Option<HistoryReplayEffect>,
}
impl CommittedTransition {
    pub fn context(&self) -> &TransactionContext {
        &self.context
    }
    pub fn document_id(&self) -> &DocumentId {
        &self.context.document_id
    }
    pub fn base_revision(&self) -> Revision {
        self.context.base_revision
    }
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Ordinary local operation facts only. For history replay, this
    /// slice is empty and callers must inspect the explicit replay journal;
    /// it is never an empty ordinary change or a complete specialized delta.
    pub fn effects(&self) -> &[AppliedOperation] {
        &self.effects
    }
    /// Complete ordinary compact projection only. An actual specialized
    /// history replay retains its metadata receipt, but must not give a
    /// consumer an empty fabricated successful delta. Require resnapshot.
    pub fn change_set(
        &self,
    ) -> Result<crate::change_sets::ChangeSetView<'_>, crate::change_sets::ChangeSetUnavailable>
    {
        match (&self.compact_summary, &self.history_replay) {
            (Some(summary), None) => Ok(crate::change_sets::ChangeSetView::new(self, summary)),
            _ => {
                Err(crate::change_sets::ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
            }
        }
    }
    pub(crate) fn compact_summary(&self) -> Option<&CompactSummary> {
        self.compact_summary.as_ref()
    }
    pub fn history_replay(&self) -> Option<&HistoryReplayEffect> {
        self.history_replay.as_ref()
    }
    /// Logical metadata handoff charge, not a portable or undo-record size.
    /// None indicates checked accounting could not represent the value.
    pub fn handoff_charge(&self) -> Option<usize> {
        self.handoff_charge
    }
}

pub enum TransactionOutcome {
    Changed(Arc<CommittedTransition>),
    NoChange {
        context: TransactionContext,
        revision: Revision,
    },
}

// Private shared driver outcome. Existing ordinary and opaque public
// error boundaries retain their exact types and semantics.
pub(crate) enum DriverError {
    Guarded(GuardedError),
    Projection(ProjectionAdmissionError),
    Constraint(ConstraintDiagnostic),
}
impl From<GuardedError> for DriverError {
    fn from(error: GuardedError) -> Self {
        Self::Guarded(error)
    }
}
impl From<TransactionError> for DriverError {
    fn from(error: TransactionError) -> Self {
        Self::Guarded(error.into())
    }
}
impl From<BatchInputError> for DriverError {
    fn from(error: BatchInputError) -> Self {
        Self::Guarded(error.into())
    }
}
impl From<ProjectionAdmissionError> for DriverError {
    fn from(error: ProjectionAdmissionError) -> Self {
        Self::Projection(error)
    }
}

/// Sole owner of the current committed semantic view for one local
/// in-process lineage. New ordinary edits cannot recycle retired IDs in
/// this lineage; history restoration and persisted identity allocation
/// remain separate decisions. No externally mutable model or queue slot.
pub struct TransactionSession {
    current: Arc<SchemaBoundSnapshot>,
    lineage: Arc<()>,
    retired_ids: Arc<HashSet<BlockId>>,
    history: HistoryTransitionIntake,
    outbound: PendingOutboundTransitions,
    undo_history: UndoHistory,
}
impl TransactionSession {
    pub fn new(current: Arc<SchemaBoundSnapshot>) -> Self {
        Self {
            current,
            lineage: Arc::new(()),
            retired_ids: Arc::new(HashSet::new()),
            history: HistoryTransitionIntake::default(),
            outbound: PendingOutboundTransitions::default(),
            undo_history: UndoHistory::default(),
        }
    }
    pub fn snapshot(&self) -> Arc<SchemaBoundSnapshot> {
        Arc::clone(&self.current)
    }
    pub fn context(&self) -> TransactionContext {
        TransactionContext {
            document_id: self.current.model().document_id().clone(),
            base_revision: self.current.revision(),
            schema_identity: self.current.schema_identity().clone(),
            validation_profile: self.current.validation_profile().into(),
            lineage: Arc::clone(&self.lineage),
        }
    }
    pub fn is_retired_id(&self, id: &BlockId) -> bool {
        self.retired_ids.contains(id)
    }
    pub fn history_handoffs(&self) -> &HistoryTransitionIntake {
        &self.history
    }
    pub fn outbound_handoffs(&self) -> &PendingOutboundTransitions {
        &self.outbound
    }

    pub(crate) fn check_context(
        &self,
        context: &TransactionContext,
    ) -> Result<(), TransactionError> {
        if &context.schema_identity != self.current.schema_identity() {
            return Err(envelope("schema-mismatch", "unsupported-schema"));
        }
        if context.validation_profile != self.current.validation_profile() {
            return Err(envelope(
                "schema-mismatch",
                "unsupported-validation-profile",
            ));
        }
        if &context.document_id != self.current.model().document_id()
            || !Arc::ptr_eq(&context.lineage, &self.lineage)
        {
            return Err(envelope("invalid-target", "wrong-document"));
        }
        if context.base_revision != self.current.revision() {
            return Err(envelope("stale-revision", "base-revision-mismatch"));
        }
        Ok(())
    }

    pub fn apply(
        &mut self,
        batch: TransactionBatch,
    ) -> Result<TransactionOutcome, TransactionError> {
        self.apply_with_selection(batch, SelectionRequest::Unrequested)
            .map(|result| result.into_parts().0)
    }

    /// One actual dispatch with explicit caller selection. Source validation
    /// precedes staging; tentative mapping never publishes on rejection or
    /// NoChange, and this session owns no global cursor/navigation state.
    pub fn apply_with_selection(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, TransactionError> {
        self.apply_with_history(batch, selection, HistoryIntent::Command)
    }

    /// Explicit caller intent only determines local grouping policy; the
    /// same actual driver validates and publishes every semantic change.
    pub fn apply_with_history(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
        intent: HistoryIntent,
    ) -> Result<SelectionTransactionOutcome, TransactionError> {
        self.apply_guarded(batch, selection, intent, None)
            .map_err(GuardedError::ordinary)
    }

    pub(crate) fn apply_guarded(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
        intent: HistoryIntent,
        guard: Option<&ProtectionGuard>,
    ) -> Result<SelectionTransactionOutcome, GuardedError> {
        self.apply_checked(batch, selection, intent, guard, None, None)
            .map_err(|error| match error {
                DriverError::Guarded(error) => error,
                DriverError::Projection(_) | DriverError::Constraint(_) => {
                    internal(InternalFault::InconsistentStage).into()
                }
            })
    }

    pub(crate) fn apply_checked(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
        intent: HistoryIntent,
        guard: Option<&ProtectionGuard>,
        projection: Option<&mut ProjectionState>,
        constraints: Option<&CompiledConstraints>,
    ) -> Result<SelectionTransactionOutcome, DriverError> {
        let TransactionBatch {
            context,
            operations,
        } = batch;
        self.check_context(&context)?;
        // Bound the actual operation count before allocating the borrowed
        // payload view; derive every supplied view from the actual operation.
        if operations.len() > BatchInputLimit::Operations.maximum() {
            return Err(BatchInputError::LimitExceeded(BatchInputLimit::Operations).into());
        }
        let supplied: Vec<_> = operations.iter().map(Operation::supplied).collect();
        preflight_supplied_inputs(&supplied)?;
        drop(supplied);
        let mut selection = PendingSelection::from_request(
            &self.current,
            &context,
            |id| self.is_retired_id(id),
            selection,
        )?;
        if operations.is_empty() {
            return Ok(SelectionTransactionOutcome::new(
                TransactionOutcome::NoChange {
                    context,
                    revision: self.current.revision(),
                },
                selection.no_change(),
            ));
        }

        let mut replay_capture =
            PendingHistory::new(intent, operations.len(), selection.source_mapping());
        let mut stage = StructuralStage::from_snapshot_with_retired(
            Arc::clone(&self.current),
            Arc::clone(&self.retired_ids),
        )
        .map_err(|_| internal(InternalFault::InconsistentStage))?;
        let mut effects = Vec::new();
        for (operation_index, operation) in operations.into_iter().enumerate() {
            let before = trace_scope(TracePhase::HistoryCapture, || {
                replay_capture.capture_before(&stage, &operation)
            });
            if let Some((effect, supplement)) =
                apply_operation(&mut stage, operation).map_err(|error| error.at(operation_index))?
            {
                if let Some(guard) = guard {
                    guard.effect(&effect, operation_index)?;
                }
                selection.observe(&stage, operation_index, &effect)?;
                trace_scope(TracePhase::HistoryCapture, || {
                    replay_capture.observe(before, &stage, &effect)
                })
                .map_err(|_| TransactionError::Internal {
                    operation_index: Some(operation_index),
                    fault: InternalFault::InconsistentStage,
                })?;
                effects.push(AppliedOperation {
                    operation_index,
                    counts: AppliedCounts::from_stage(&stage),
                    effect,
                    supplement,
                });
            }
        }
        // Check every operation first. Legal net-zero edits have no
        // published identity bookkeeping, transition, or history handoff.
        if stage
            .semantically_unchanged()
            .map_err(|_| internal(InternalFault::InconsistentStage))?
        {
            return Ok(SelectionTransactionOutcome::new(
                TransactionOutcome::NoChange {
                    context,
                    revision: self.current.revision(),
                },
                selection.no_change(),
            ));
        }
        if effects.is_empty() {
            return Err(internal(InternalFault::InconsistentStage).into());
        }
        let revision = self
            .current
            .revision()
            .checked_next()
            .ok_or_else(|| internal(InternalFault::RevisionExhausted))?;
        let (snapshot, new_retired) =
            stage
                .finish_transaction(revision)
                .map_err(|error| match error {
                    FinalStageAdmissionError::Constraint(diagnostic) => {
                        DriverError::Constraint(diagnostic)
                    }
                    FinalStageAdmissionError::Inconsistent => {
                        DriverError::from(internal(InternalFault::InconsistentStage))
                    }
                })?;
        if new_retired.iter().any(|id| self.retired_ids.contains(id)) {
            return Err(internal(InternalFault::InconsistentStage).into());
        }
        if let Some(guard) = guard {
            guard.snapshot(&snapshot)?;
        }
        // Optional concrete local content policy sees the actual immutable
        // final candidate only, before selection/history/queues/state publish.
        // Ordinary, guarded and projected owners pass None, so no traversal.
        if let Some(constraints) = constraints {
            constraints
                .validate(snapshot.model())
                .map_err(DriverError::Constraint)?;
        }
        let mut destination_context = context.clone();
        destination_context.base_revision = revision;
        let selection = selection.finish(&snapshot, destination_context)?;
        let compact_summary = CompactSummary::from_effects(&effects)
            .map_err(|_| internal(InternalFault::InconsistentStage))?;
        let proposal = replay_capture
            .finish(
                context.base_revision,
                revision,
                selection.mapping(),
                &effects,
            )
            .map_err(|_| internal(InternalFault::InconsistentStage))?;
        // Check the actual final candidate using only the native unique
        // touched IDs. A projection refusal publishes no native state,
        // retirement, history, selection handoff or cached charge.
        let next_projection = projection
            .as_deref()
            .map(|state| state.propose(&self.current, &snapshot, &compact_summary.affected))
            .transpose()?;
        let mut record = CommittedTransition {
            context,
            revision,
            effects,
            compact_summary: Some(compact_summary),
            handoff_charge: None,
            history_replay: None,
        };
        record.handoff_charge = measure_handoff(&record);
        let transition = Arc::new(record);
        // All ordinary fallible validation and finalization are complete.
        // Session's exclusive borrow prevents observers seeing a partial
        // update. Both bounded intake operations are infallible metadata
        // retention decisions; larger receipts explicitly create gaps or
        // barriers, not partial accepted edits or invented retry outcomes.
        self.current = snapshot;
        Arc::make_mut(&mut self.retired_ids).extend(new_retired);
        self.undo_history.record(proposal, revision);
        self.history.record(Arc::clone(&transition));
        self.outbound.record(Arc::clone(&transition));
        if let (Some(state), Some(next)) = (projection, next_projection) {
            *state = next;
        }
        Ok(SelectionTransactionOutcome::new(
            TransactionOutcome::Changed(transition),
            selection,
        ))
    }

    pub fn history_summary(&self) -> HistorySummary {
        self.undo_history.summary()
    }
    pub fn undo_top(&self) -> Option<HistoryGroupInfo> {
        self.undo_history.top_info(HistoryDirection::Undo)
    }
    pub fn redo_top(&self) -> Option<HistoryGroupInfo> {
        self.undo_history.top_info(HistoryDirection::Redo)
    }

    /// An explicit non-edit host boundary (navigation, focus or composition
    /// start, including monotonic >=1,000ms timing) ends typing grouping.
    /// It changes neither stack, document, revision, selection nor handoff.
    pub fn end_typing_run(&mut self, context: TransactionContext) -> Result<(), TransactionError> {
        self.check_context(&context)?;
        self.undo_history.end_run();
        Ok(())
    }

    pub fn undo(&mut self, context: TransactionContext) -> Result<UndoOutcome, TransactionError> {
        self.replay_history(context, HistoryDirection::Undo)
    }

    // Shared local undo/redo authority. Public wrappers select direction;
    // no public operation replay, original revision reuse or caller-specified
    // arbitrary historic row restore.
    pub(crate) fn replay_history(
        &mut self,
        context: TransactionContext,
        direction: HistoryDirection,
    ) -> Result<UndoOutcome, TransactionError> {
        self.replay_guarded(context, direction, None)
            .map_err(GuardedError::ordinary)
    }

    pub(crate) fn replay_guarded(
        &mut self,
        context: TransactionContext,
        direction: HistoryDirection,
        guard: Option<&ProtectionGuard>,
    ) -> Result<UndoOutcome, GuardedError> {
        self.replay_checked(context, direction, guard, None, None)
            .map_err(|error| match error {
                DriverError::Guarded(error) => error,
                DriverError::Projection(_) | DriverError::Constraint(_) => {
                    internal(InternalFault::InconsistentStage).into()
                }
            })
    }

    #[cfg(feature = "parity-verification")]
    pub(crate) fn verification_history(&self) -> Option<crate::undo::VerificationHistory> {
        self.undo_history.verification_history()
    }

    // The real native replay authority optionally checks the same trusted
    // projected-owner budget before any publication. Ordinary and opaque
    // callers retain their original unprojected/guarded behavior.
    pub(crate) fn replay_checked(
        &mut self,
        context: TransactionContext,
        direction: HistoryDirection,
        guard: Option<&ProtectionGuard>,
        projection: Option<&mut ProjectionState>,
        constraints: Option<&CompiledConstraints>,
    ) -> Result<UndoOutcome, DriverError> {
        self.check_context(&context)?;
        let Some(group) = self.undo_history.top(direction) else {
            return Ok(UndoOutcome::EmptyHistory {
                context,
                barrier: self.undo_history.summary().barrier,
            });
        };
        if let Some(guard) = guard
            && !group.preserves_guard(guard)
        {
            return Err(GuardedError::preservation(None).into());
        }
        let revision = self
            .current
            .revision()
            .checked_next()
            .ok_or_else(|| internal(InternalFault::RevisionExhausted))?;
        let candidate = trace_scope(TracePhase::HistoryReplay, || {
            replay_candidate(
                &self.current,
                &self.retired_ids,
                &group,
                direction,
                revision,
            )
        })
        .map_err(|error| match error {
            ReplayCandidateError::Constraint(diagnostic) => DriverError::Constraint(diagnostic),
            ReplayCandidateError::Inconsistent => {
                DriverError::from(internal(InternalFault::InconsistentStage))
            }
        })?;
        if let Some(guard) = guard {
            guard.snapshot(&candidate.snapshot)?;
        }
        // Same retained concrete local policy on the real replay candidate,
        // before this owner's actual state, retirement or stack moves.
        if let Some(constraints) = constraints {
            constraints
                .validate(candidate.snapshot.model())
                .map_err(DriverError::Constraint)?;
        }
        let mut destination_context = context.clone();
        destination_context.base_revision = revision;
        let selection = restore_history_selection(
            group.selection(direction),
            &candidate.snapshot,
            destination_context,
        )?;
        // History replay is an explicit, full final candidate. Measure it
        // under the owner's original exact trusted projection budget before
        // touching revision, retired IDs, stacks, queues or cached extent.
        let next_projection = projection
            .as_deref()
            .map(|state| state.remeasure_replay(&self.current, &candidate.snapshot))
            .transpose()?;
        let mut record = CommittedTransition {
            context,
            revision,
            effects: vec![],
            compact_summary: None,
            handoff_charge: None,
            history_replay: Some(candidate.effect),
        };
        record.handoff_charge = measure_handoff(&record);
        let transition = Arc::new(record);
        // All candidate validation is finished before any owned state or
        // stack moves. The same retained group and charge are transferred.
        self.current = candidate.snapshot;
        let retired = Arc::make_mut(&mut self.retired_ids);
        for (id, retire) in candidate.retirement {
            if retire {
                retired.insert(id);
            } else {
                retired.remove(&id);
            }
        }
        self.undo_history.transfer(direction, &group);
        self.history.record(Arc::clone(&transition));
        self.outbound.record(Arc::clone(&transition));
        if let (Some(state), Some(next)) = (projection, next_projection) {
            *state = next;
        }
        Ok(UndoOutcome::Restored(SelectionTransactionOutcome::new(
            TransactionOutcome::Changed(transition),
            selection,
        )))
    }
}
fn internal(fault: InternalFault) -> TransactionError {
    TransactionError::Internal {
        operation_index: None,
        fault,
    }
}

/// The operation boundary always has the current staged model, including
/// prior edits in this batch. Future localized delta/selection/history
/// observers can consume actual local before/after effects here, never an
/// independently replayed command or a whole-document diff.
fn apply_operation(
    stage: &mut StructuralStage,
    operation: Operation,
) -> Result<Option<(OperationEffect, Supplement)>, StageFailure> {
    let (effect, supplement) = match operation {
        Operation::Insert {
            parent,
            index,
            block,
        } => {
            let id = block.id().clone();
            let retired_parent = match &parent {
                Parent::Root => false,
                Parent::Block(id) => stage.is_retired_id(id),
            };
            match stage.insert(parent.clone(), index, block) {
                Ok(()) => {}
                Err(crate::block_insertion::InsertionError::Store(StoreError::Lookup(
                    LookupError::UnknownBlock,
                ))) if retired_parent => {
                    return Err(StageFailure::target("deleted-block"));
                }
                Err(error) => return Err(error.into()),
            }
            let inserted = trace_scope(TracePhase::Emitter, || stage.lookup(&id).cloned())?;
            (
                OperationEffect::Insert { id, parent, index },
                Supplement::Inserted(inserted),
            )
        }
        Operation::Delete { target } => {
            let receipt = stage.delete_subtree(target)?;
            (
                OperationEffect::Delete {
                    parent: receipt.original_parent().clone(),
                    index: receipt.original_index(),
                    removed: receipt.removed_ids().cloned().collect(),
                },
                Supplement::None,
            )
        }
        Operation::Move {
            target,
            parent,
            index,
        } => {
            let receipt = stage.move_block(target, parent, index)?;
            if !receipt.changed {
                return Ok(None);
            }
            (
                OperationEffect::Move {
                    id: receipt.block_id,
                    source_parent: receipt.source_parent,
                    source_index: receipt.source_index,
                    destination_parent: receipt.destination_parent,
                    destination_index: receipt.destination_index,
                },
                Supplement::None,
            )
        }
        Operation::ReplaceText {
            target,
            start_byte,
            end_byte,
            text,
        } => {
            let Some(supplement) =
                stage.stage_replace_text(&target, start_byte, end_byte, &text)?
            else {
                return Ok(None);
            };
            (
                OperationEffect::TextSplice {
                    id: target,
                    start_byte,
                    end_byte,
                    inserted_text: text,
                },
                supplement,
            )
        }
        Operation::EditMark {
            target,
            start_byte,
            end_byte,
            mark,
            action,
        } => {
            let Some(supplement) =
                stage.stage_edit_mark(&target, start_byte, end_byte, &mark, action)?
            else {
                return Ok(None);
            };
            let mark = checked_mark(&mark)?;
            (
                OperationEffect::Mark {
                    id: target,
                    start_byte,
                    end_byte,
                    mark,
                    action,
                },
                supplement,
            )
        }
        Operation::UpdateProperties { target, patch } => {
            let entries = stage.stage_property_patch(&target, patch)?;
            if entries.is_empty() {
                return Ok(None);
            }
            (
                OperationEffect::Properties {
                    id: target,
                    entries,
                },
                Supplement::None,
            )
        }
        Operation::Split {
            target,
            split_byte,
            new_id,
            second_type,
        } => {
            let (result, supplement) = stage.split_text_block_observed(
                &target,
                split_byte,
                new_id,
                second_type,
                |before, first, second| {
                    capture_split(before, first, second)
                        .map_err(|_| crate::block_split::SplitError::ComputedOffsetInvalid)
                },
            )?;
            (
                OperationEffect::Split {
                    first_id: result.first_id().clone(),
                    second_id: result.second_id().clone(),
                    parent: result.parent().clone(),
                    second_index: result.second_index(),
                    split_byte: result.split_byte(),
                },
                supplement,
            )
        }
        Operation::Join {
            left,
            right,
            survivor,
        } => {
            let result = stage.join_text_blocks(&left, &right, &survivor)?;
            let mut removed = result.removed().removed_ids();
            let id = removed
                .next()
                .ok_or_else(StageFailure::inconsistent)?
                .clone();
            if removed.next().is_some() {
                return Err(StageFailure::inconsistent());
            }
            let removed_block = result
                .removed()
                .removed_blocks()
                .first()
                .ok_or_else(StageFailure::inconsistent)?;
            let supplement = capture_join(
                result.prior_survivor(),
                removed_block,
                result.removed().original_index(),
                stage.lookup(result.survivor_id())?,
                result.left_id() == result.survivor_id(),
            )?;
            (
                OperationEffect::Join {
                    left: result.left_id().clone(),
                    right: result.right_id().clone(),
                    survivor: result.survivor_id().clone(),
                    parent: result.parent().clone(),
                    survivor_index: result.survivor_index(),
                    old_left_byte_extent: result.old_left_byte_extent(),
                    removed: id,
                },
                supplement,
            )
        }
    };
    Ok(Some((effect, supplement)))
}

#[cfg(test)]
mod history_stress_fixture;
