//! Optional local projected-session admission. The semantic footprint is
//! measured from actual known admitted rows; a trusted adapter supplies a
//! fixed, reviewed complete-projection cost function. This is neither an
//! encoder nor a new semantic schema/validation profile.
use crate::{
    block_schema::{CORE_VALIDATION_PROFILE, SchemaBoundSnapshot},
    block_store::LookupError,
    model::{Block, BlockId, BlockProperties, BlockType},
    selection_mapping::{
        SelectionProjection, SelectionReadView, SelectionRequest, SelectionTransactionOutcome,
        revision_maps::RevisionMapError,
    },
    snapshot::RevisionedSnapshot,
    transactions::{
        DriverError, HistoryTransitionIntake, InternalFault, PendingOutboundTransitions,
        TransactionBatch, TransactionContext, TransactionError, TransactionOutcome,
        TransactionSession,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistoryIntent, HistorySummary, UndoOutcome},
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionAdmissionError {
    UnsupportedProjection,
    LimitExceeded { maximum: u64 },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectedTransactionError {
    Core(TransactionError),
    Projection(ProjectionAdmissionError),
}

#[derive(Clone, Copy)]
pub struct ProjectionBudget {
    maximum: u64,
    fixed: u64,
    per_row: u64,
    per_identity_byte: u64,
    per_text_byte: u64,
    per_mark_run: u64,
}
impl ProjectionBudget {
    /// Trusted native adapter configuration. Not a public host-supplied
    /// quota or an independent guarantee about any unknown wire grammar.
    pub const fn new(
        maximum: u64,
        fixed: u64,
        per_row: u64,
        per_identity_byte: u64,
        per_text_byte: u64,
        per_mark_run: u64,
    ) -> Self {
        Self {
            maximum,
            fixed,
            per_row,
            per_identity_byte,
            per_text_byte,
            per_mark_run,
        }
    }
    fn measure(self, f: Footprint) -> Result<u64, ProjectionAdmissionError> {
        let bytes = f
            .rows
            .checked_mul(self.per_row)
            .and_then(|x| x.checked_add(f.identity_bytes.checked_mul(self.per_identity_byte)?))
            .and_then(|x| x.checked_add(f.text_bytes.checked_mul(self.per_text_byte)?))
            .and_then(|x| x.checked_add(f.mark_runs.checked_mul(self.per_mark_run)?))
            .and_then(|x| x.checked_add(self.fixed))
            .ok_or(ProjectionAdmissionError::UnsupportedProjection)?;
        if bytes > self.maximum {
            return Err(ProjectionAdmissionError::LimitExceeded {
                maximum: self.maximum,
            });
        }
        Ok(bytes)
    }
}
#[derive(Clone, Copy, Default)]
struct Footprint {
    rows: u64,
    identity_bytes: u64,
    text_bytes: u64,
    mark_runs: u64,
}
impl Footprint {
    fn row(block: &Block) -> Result<Self, ProjectionAdmissionError> {
        let (text_bytes, mark_runs) =
            match (block.block_type(), block.properties(), block.rich_text()) {
                (BlockType::Group, BlockProperties::Empty, None) => (0, 0),
                (BlockType::Paragraph, BlockProperties::Empty, Some(text))
                | (BlockType::Heading, BlockProperties::Heading { .. }, Some(text)) => {
                    (text.text().len(), text.runs().len())
                }
                _ => return Err(ProjectionAdmissionError::UnsupportedProjection),
            };
        let exact = |v: usize| {
            u64::try_from(v).map_err(|_| ProjectionAdmissionError::UnsupportedProjection)
        };
        Ok(Self {
            rows: 1,
            identity_bytes: exact(block.id().as_str().len())?,
            text_bytes: exact(text_bytes)?,
            mark_runs: exact(mark_runs)?,
        })
    }
    fn combine(
        self,
        other: Self,
        combine: impl Fn(u64, u64) -> Option<u64>,
    ) -> Result<Self, ProjectionAdmissionError> {
        let bad = ProjectionAdmissionError::UnsupportedProjection;
        Ok(Self {
            rows: combine(self.rows, other.rows).ok_or(bad)?,
            identity_bytes: combine(self.identity_bytes, other.identity_bytes).ok_or(bad)?,
            text_bytes: combine(self.text_bytes, other.text_bytes).ok_or(bad)?,
            mark_runs: combine(self.mark_runs, other.mark_runs).ok_or(bad)?,
        })
    }
    fn add(self, other: Self) -> Result<Self, ProjectionAdmissionError> {
        self.combine(other, u64::checked_add)
    }
    fn subtract(self, other: Self) -> Result<Self, ProjectionAdmissionError> {
        self.combine(other, u64::checked_sub)
    }
    fn lookup(
        snapshot: &SchemaBoundSnapshot,
        id: &BlockId,
    ) -> Result<Self, ProjectionAdmissionError> {
        match snapshot.model().lookup(id) {
            Ok(row) => Self::row(row),
            Err(LookupError::UnknownBlock) => Ok(Self::default()),
            Err(_) => Err(ProjectionAdmissionError::UnsupportedProjection),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ProjectionState {
    budget: ProjectionBudget,
    footprint: Footprint,
    bytes: u64,
}
impl ProjectionState {
    fn new(
        snapshot: &SchemaBoundSnapshot,
        budget: ProjectionBudget,
    ) -> Result<Self, ProjectionAdmissionError> {
        if !snapshot.schema_identity().is_review()
            || snapshot.validation_profile() != CORE_VALIDATION_PROFILE
        {
            return Err(ProjectionAdmissionError::UnsupportedProjection);
        }
        let mut footprint = Footprint::default();
        for row in snapshot.blocks() {
            footprint = footprint.add(Footprint::row(row)?)?;
        }
        let bytes = budget.measure(footprint)?;
        Ok(Self {
            budget,
            footprint,
            bytes,
        })
    }
    /// Explicit replay admits the complete historical candidate under
    /// the original trusted projection configuration. No host budget.
    pub(crate) fn remeasure_replay(
        self,
        old: &SchemaBoundSnapshot,
        new: &SchemaBoundSnapshot,
    ) -> Result<Self, ProjectionAdmissionError> {
        if old.schema_identity() != new.schema_identity()
            || old.validation_profile() != new.validation_profile()
            || old.model().document_id() != new.model().document_id()
        {
            return Err(ProjectionAdmissionError::UnsupportedProjection);
        }
        Self::new(new, self.budget)
    }
    /// Actual unique touched IDs are obtained only from the native compact
    /// summary, not from caller-provided IDs, projected counts or replays.
    /// Each incoming edge's cost can be attributed to its one live row;
    /// thus the adapter's exact shape does not require a sibling-list scan.
    pub(crate) fn propose(
        self,
        old: &SchemaBoundSnapshot,
        new: &SchemaBoundSnapshot,
        affected: &[BlockId],
    ) -> Result<Self, ProjectionAdmissionError> {
        if old.schema_identity() != new.schema_identity()
            || old.validation_profile() != new.validation_profile()
            || old.model().document_id() != new.model().document_id()
        {
            return Err(ProjectionAdmissionError::UnsupportedProjection);
        }
        let mut before = Footprint::default();
        let mut after = Footprint::default();
        for id in affected {
            before = before.add(Footprint::lookup(old, id)?)?;
            after = after.add(Footprint::lookup(new, id)?)?;
        }
        let footprint = self.footprint.subtract(before)?.add(after)?;
        let bytes = self.budget.measure(footprint)?;
        Ok(Self {
            footprint,
            bytes,
            ..self
        })
    }
}

/// Fresh projected authority. No mutable underlying session, arbitrary
/// precommit callback, or unguarded history replay is exposed.
pub struct ProjectedTransactionSession {
    session: TransactionSession,
    projection: ProjectionState,
}
impl ProjectedTransactionSession {
    pub fn new(
        snapshot: Arc<SchemaBoundSnapshot>,
        budget: ProjectionBudget,
    ) -> Result<Self, ProjectionAdmissionError> {
        let projection = ProjectionState::new(&snapshot, budget)?;
        Ok(Self {
            session: TransactionSession::new(snapshot),
            projection,
        })
    }
    pub fn projection_bytes(&self) -> u64 {
        self.projection.bytes
    }
    pub fn context(&self) -> TransactionContext {
        self.session.context()
    }
    pub fn validate_context(&self, context: &TransactionContext) -> Result<(), TransactionError> {
        self.session.check_context(context)
    }
    pub fn revisioned_snapshot(&self) -> RevisionedSnapshot {
        self.session.revisioned_snapshot()
    }
    /// Explicit immutable read view minted by this actual projected owner.
    /// The caller owns the retained historical view and may hold its original
    /// full model allocation; this wrapper owns no new map storage or quota.
    /// Holding a view does not pin evicted transitions in the inner journal.
    pub fn selection_read_view(&self) -> SelectionReadView {
        self.session.selection_read_view()
    }
    /// Delegate the native read-only retained map to the same owned checked
    /// transaction authority. No inner-session escape, arbitrary snapshot,
    /// projection mutation, new retention policy, edit or wire capability.
    pub fn map_selection_from(
        &self,
        source: &SelectionReadView,
        request: SelectionRequest,
    ) -> Result<SelectionProjection, RevisionMapError> {
        self.session.map_selection_from(source, request)
    }
    pub fn history_summary(&self) -> HistorySummary {
        self.session.history_summary()
    }
    /// Immutable metadata from the actual retained top group. No replay
    /// rows or mutable inner authority cross this owner boundary.
    pub fn undo_top(&self) -> Option<HistoryGroupInfo> {
        self.session.undo_top()
    }
    pub fn redo_top(&self) -> Option<HistoryGroupInfo> {
        self.session.redo_top()
    }
    /// Explicit grouping boundary in the exact current native context. No
    /// document, revision, cache, stack or handoff is committed.
    pub fn end_typing_run(
        &mut self,
        context: TransactionContext,
    ) -> Result<(), ProjectedTransactionError> {
        self.session
            .end_typing_run(context)
            .map_err(ProjectedTransactionError::Core)
    }
    /// Replay the newest retained local undo group through the owned
    /// projection admission gate. A restored result requires a complete
    /// snapshot; it is never an empty ordinary compact change.
    pub fn undo(
        &mut self,
        context: TransactionContext,
    ) -> Result<UndoOutcome, ProjectedTransactionError> {
        self.replay_projected(context, HistoryDirection::Undo)
    }
    /// Replay the newest retained local redo group through the same gate.
    pub fn redo(
        &mut self,
        context: TransactionContext,
    ) -> Result<UndoOutcome, ProjectedTransactionError> {
        self.replay_projected(context, HistoryDirection::Redo)
    }

    fn replay_projected(
        &mut self,
        context: TransactionContext,
        direction: HistoryDirection,
    ) -> Result<UndoOutcome, ProjectedTransactionError> {
        self.session
            .replay_checked(context, direction, None, Some(&mut self.projection), None)
            .map_err(|error| match error {
                DriverError::Guarded(error) => ProjectedTransactionError::Core(error.ordinary()),
                DriverError::Projection(error) => ProjectedTransactionError::Projection(error),
                DriverError::Constraint(_) => {
                    ProjectedTransactionError::Core(TransactionError::Internal {
                        operation_index: None,
                        fault: InternalFault::InconsistentStage,
                    })
                }
            })
    }
    pub fn history_handoffs(&self) -> &HistoryTransitionIntake {
        self.session.history_handoffs()
    }
    pub fn outbound_handoffs(&self) -> &PendingOutboundTransitions {
        self.session.outbound_handoffs()
    }
    /// Off-default synthetic verification-only view. The browser fixture
    /// runner owns the exact synthetic session and exposes no live handle.
    #[cfg(feature = "parity-verification")]
    pub fn verification_history(&self) -> Option<crate::undo::VerificationHistory> {
        self.session.verification_history()
    }

    /// Off-default core seam for the sealed synthetic verifier, never a
    /// production browser API or an unguarded inner-session escape.
    #[cfg(feature = "parity-verification")]
    pub fn verification_replay(
        &mut self,
        context: TransactionContext,
        direction: crate::undo::HistoryDirection,
    ) -> Result<crate::undo::UndoOutcome, ProjectedTransactionError> {
        self.replay_projected(context, direction)
    }
    pub fn is_retired_id(&self, id: &BlockId) -> bool {
        self.session.is_retired_id(id)
    }
    pub fn apply(
        &mut self,
        batch: TransactionBatch,
    ) -> Result<TransactionOutcome, ProjectedTransactionError> {
        self.apply_with_history(batch, SelectionRequest::Unrequested, HistoryIntent::Command)
            .map(|result| result.into_parts().0)
    }
    pub fn apply_with_history(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
        intent: HistoryIntent,
    ) -> Result<SelectionTransactionOutcome, ProjectedTransactionError> {
        self.session
            .apply_checked(
                batch,
                selection,
                intent,
                None,
                Some(&mut self.projection),
                None,
            )
            .map_err(|error| match error {
                DriverError::Guarded(error) => ProjectedTransactionError::Core(error.ordinary()),
                DriverError::Projection(error) => ProjectedTransactionError::Projection(error),
                DriverError::Constraint(_) => {
                    ProjectedTransactionError::Core(TransactionError::Internal {
                        operation_index: None,
                        fault: InternalFault::InconsistentStage,
                    })
                }
            })
    }
}

// Deliberately artificial internal lower-budget calibration, separate from
// the real sealed browser owner whose trusted budget never changes.
#[cfg(all(test, feature = "parity-verification"))]
mod verification_refusal {
    use super::*;
    use crate::{
        Revision,
        block_deletion::DeletionTarget,
        block_schema::{SchemaBlockInput, SchemaDefinition, SchemaRegistry},
        model::DocumentId,
        rich_text::RichText,
        transactions::Operation,
        undo::HistoryDirection,
    };

    #[test]
    fn actual_replay_candidate_refused_before_any_publication() {
        let definition = SchemaDefinition::review_core();
        let identity = definition.identity.clone();
        let schema = SchemaRegistry::new(vec![definition])
            .unwrap()
            .bind(&identity, CORE_VALIDATION_PROFILE)
            .unwrap();
        let id = BlockId::new("P1").unwrap();
        let snapshot = schema
            .admit_document(
                DocumentId::new("qa-projection-refusal-calibration").unwrap(),
                Revision::initial(),
                vec![id.clone()],
                vec![SchemaBlockInput {
                    id: id.clone(),
                    block_type: "paragraph".into(),
                    properties: vec![],
                    child_ids: vec![],
                    text: Some(RichText::try_new("ink".into(), vec![]).unwrap()),
                }],
            )
            .unwrap()
            .snapshot();
        let mut session = TransactionSession::new(snapshot);
        let context = session.context();
        assert!(matches!(
            session
                .apply(TransactionBatch {
                    context,
                    operations: vec![Operation::Delete {
                        target: DeletionTarget::Block(id.clone())
                    }]
                })
                .unwrap(),
            TransactionOutcome::Changed(_)
        ));
        let old = session.revisioned_snapshot();
        let context = session.context();
        let history = session.verification_history().unwrap();
        let old_history = session.history_handoffs().entries().back().unwrap().clone();
        let old_outbound = session
            .outbound_handoffs()
            .entries()
            .back()
            .unwrap()
            .clone();
        let history_charge = session.history_handoffs().byte_charge();
        let outbound_charge = session.outbound_handoffs().byte_charge();
        let mut lower =
            ProjectionState::new(old.view(), ProjectionBudget::new(0, 0, 18, 2, 1, 9)).unwrap();
        assert!(matches!(
            session.replay_checked(
                context,
                HistoryDirection::Undo,
                None,
                Some(&mut lower),
                None
            ),
            Err(DriverError::Projection(
                ProjectionAdmissionError::LimitExceeded { maximum: 0 }
            ))
        ));
        assert_eq!(lower.bytes, 0);
        assert!(Arc::ptr_eq(
            session.revisioned_snapshot().view(),
            old.view()
        ));
        assert_eq!(session.verification_history().unwrap(), history);
        assert!(session.is_retired_id(&id));
        assert_eq!(session.history_handoffs().entries().len(), 1);
        assert_eq!(session.outbound_handoffs().entries().len(), 1);
        assert!(Arc::ptr_eq(
            session.history_handoffs().entries().back().unwrap(),
            &old_history
        ));
        assert!(Arc::ptr_eq(
            session.outbound_handoffs().entries().back().unwrap(),
            &old_outbound
        ));
        assert_eq!(session.history_handoffs().byte_charge(), history_charge);
        assert_eq!(session.outbound_handoffs().byte_charge(), outbound_charge);
        assert_eq!(session.outbound_handoffs().gap(), None);
    }
}

// Test-private artificial lower-budget calibration of the actual new
// production wrapper. A reachable fixed-budget projected owner does not
// expose this constructor or replace its trusted budget between revisions.
// This deliberately starts with an earlier unprojected history and tests
// the replay admission guard itself, not a claimed ordinary user route.
#[cfg(test)]
mod ordinary_history_replay_calibration {
    use super::*;
    use crate::{
        Revision,
        block_deletion::DeletionTarget,
        block_schema::{SchemaBlockInput, SchemaDefinition, SchemaRegistry},
        model::DocumentId,
        rich_text::RichText,
        transactions::Operation,
    };

    #[test]
    fn projected_undo_wrapper_artificial_lower_budget_preserves_all_owned_state() {
        let definition = SchemaDefinition::review_core();
        let identity = definition.identity.clone();
        let schema = SchemaRegistry::new(vec![definition])
            .unwrap()
            .bind(&identity, CORE_VALIDATION_PROFILE)
            .unwrap();
        let id = BlockId::new("P1").unwrap();
        let initial = schema
            .admit_document(
                DocumentId::new("qa-projected-history-lower-budget").unwrap(),
                Revision::initial(),
                vec![id.clone()],
                vec![SchemaBlockInput {
                    id: id.clone(),
                    block_type: "paragraph".into(),
                    properties: vec![],
                    child_ids: vec![],
                    text: Some(RichText::try_new("ink".into(), vec![]).unwrap()),
                }],
            )
            .unwrap()
            .snapshot();
        let mut session = TransactionSession::new(initial);
        let context = session.context();
        assert!(matches!(
            session
                .apply(TransactionBatch {
                    context,
                    operations: vec![Operation::Delete {
                        target: DeletionTarget::Block(id.clone())
                    }]
                })
                .unwrap(),
            TransactionOutcome::Changed(_)
        ));
        // Actual old semantic state and previously accepted real history,
        // with a deliberately lower *test-only* trusted projection.
        let old = session.revisioned_snapshot();
        let projection =
            ProjectionState::new(old.view(), ProjectionBudget::new(0, 0, 18, 2, 1, 9)).unwrap();
        let mut projected = ProjectedTransactionSession {
            session,
            projection,
        };
        let context = projected.context();
        let summary = projected.history_summary();
        let undo = projected.undo_top();
        let redo = projected.redo_top();
        let history = projected
            .history_handoffs()
            .entries()
            .back()
            .unwrap()
            .clone();
        let outbound = projected
            .outbound_handoffs()
            .entries()
            .back()
            .unwrap()
            .clone();
        let history_charge = projected.history_handoffs().byte_charge();
        let outbound_charge = projected.outbound_handoffs().byte_charge();
        let gap = projected.outbound_handoffs().gap();
        assert!(projected.is_retired_id(&id));
        assert_eq!(projected.projection_bytes(), 0);
        assert!(undo.is_some() && redo.is_none());
        // If the wrapper bypassed projected admission, this would restore
        // a 25-unit row and consume the original group.
        assert!(matches!(
            projected.undo(context.clone()),
            Err(ProjectedTransactionError::Projection(
                ProjectionAdmissionError::LimitExceeded { maximum: 0 }
            ))
        ));
        assert!(projected.context().same_lineage(&context));
        assert_eq!(projected.context().base_revision, context.base_revision);
        assert!(Arc::ptr_eq(
            projected.revisioned_snapshot().view(),
            old.view()
        ));
        assert_eq!(projected.projection_bytes(), 0);
        assert!(projected.is_retired_id(&id));
        assert_eq!(projected.history_summary(), summary);
        assert_eq!(projected.undo_top(), undo);
        assert_eq!(projected.redo_top(), redo);
        assert_eq!(projected.history_handoffs().entries().len(), 1);
        assert_eq!(projected.outbound_handoffs().entries().len(), 1);
        assert!(Arc::ptr_eq(
            projected.history_handoffs().entries().back().unwrap(),
            &history
        ));
        assert!(Arc::ptr_eq(
            projected.outbound_handoffs().entries().back().unwrap(),
            &outbound
        ));
        assert_eq!(projected.history_handoffs().byte_charge(), history_charge);
        assert_eq!(projected.outbound_handoffs().byte_charge(), outbound_charge);
        assert_eq!(projected.outbound_handoffs().gap(), gap);
    }
}
