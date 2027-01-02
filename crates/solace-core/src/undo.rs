//! Local bounded reversible records captured from the real transaction stage.
//! History is neither the metadata-only transition intake nor a durable,
//! remote or browser-history protocol. No full snapshot is retained here.
use crate::{
    Revision,
    block_deletion::DeletionTarget,
    block_insertion::StructuralStage,
    block_moves::MoveTarget,
    block_schema::SchemaBoundSnapshot,
    block_store::{LookupError, Parent},
    content_constraints::{Diagnostic as ConstraintDiagnostic, NativeConstraintAdmissionError},
    model::{Block, BlockId, BlockProperties},
    selection_mapping::{MappedEndpoint, SelectionMapping, SelectionTransactionOutcome},
    text_offsets::{Affinity, LogicalDirection},
    transactions::{AppliedOperation, Operation, OperationEffect, TransactionContext},
};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::Arc,
};

pub const MAX_UNDO_GROUPS: usize = 100;
pub const MAX_UNDO_BYTES: usize = 8_388_608;

/// Host intent, not authorization to bypass core validation. The host ends
/// a typing run at its accepted monotonic boundary (including >=1,000 ms,
/// explicit focus/selection change and composition start).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryIntent {
    Command,
    Typing { run: u64 },
    CompositionCommit,
    External,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryDirection {
    Undo,
    Redo,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryBarrierReason {
    OverBudget,
    ExternalChange,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryBarrier {
    pub revision: Revision,
    pub reason: HistoryBarrierReason,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistorySummary {
    pub undo_groups: usize,
    pub redo_groups: usize,
    pub logical_bytes: usize,
    pub barrier: Option<HistoryBarrier>,
    pub evicted_through: Option<Revision>,
    pub typing_active: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryGroupInfo {
    pub first_revision: Revision,
    pub last_revision: Revision,
    pub transactions: usize,
    pub logical_bytes: usize,
}
/// Original synthetic verification only: immutable scalar observations of
/// the actual retained local history. No replay rows or pointer identity.
#[cfg(feature = "parity-verification")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerificationHistory {
    pub summary: HistorySummary,
    pub undo: Vec<HistoryGroupInfo>,
    pub redo: Vec<HistoryGroupInfo>,
    pub active_run: Option<u64>,
}

pub enum UndoOutcome {
    Restored(SelectionTransactionOutcome),
    EmptyHistory {
        context: TransactionContext,
        barrier: Option<HistoryBarrier>,
    },
}

/// Actual replay metadata only; the already-charged inverse/forward group
/// remains solely in its local history stack. No row payload or group Arc
/// crosses into the independently bounded metadata intake/outbound queue.
pub struct HistoryReplayEffect {
    direction: HistoryDirection,
    transaction_count: usize,
    record_count: usize,
    affected_ids: Vec<BlockId>,
    root_touched: bool,
}
impl HistoryReplayEffect {
    pub const fn direction(&self) -> HistoryDirection {
        self.direction
    }
    pub const fn transaction_count(&self) -> usize {
        self.transaction_count
    }
    pub const fn record_count(&self) -> usize {
        self.record_count
    }
    pub fn affected_ids(&self) -> &[BlockId] {
        &self.affected_ids
    }
    pub const fn root_touched(&self) -> bool {
        self.root_touched
    }
}

// Internal logical accounting v1, not memory size/wire. All retained
// vector counts, option/discriminator tags, duplicated IDs, block fields,
// exact text bytes/mark runs, revisions, selection roles and diagnostics,
// run token, cached count/charge and stack slot are included. Each retained
// per-operation reversible image is needed as both expected and replacement
// material in each direction; charge two complete logical directional
// records even though one physical image pair represents them. Sharing via
// Arc never discounts a logical field. Checked before each payload clone.
#[derive(Clone, Copy)]
struct Charge {
    bytes: usize,
    maximum: usize,
}
impl Charge {
    fn new(maximum: usize) -> Self {
        Self { bytes: 0, maximum }
    }
    fn add(&mut self, n: usize) -> Option<()> {
        self.bytes = self.bytes.checked_add(n).filter(|n| *n <= self.maximum)?;
        Some(())
    }
    fn string(&mut self, s: &str) -> Option<()> {
        self.add(4)?;
        self.add(s.len())
    }
    fn id(&mut self, id: &BlockId) -> Option<()> {
        self.string(id.as_str())
    }
    fn ids(&mut self, ids: &[BlockId]) -> Option<()> {
        self.add(4)?;
        for id in ids {
            self.id(id)?;
        }
        Some(())
    }
    fn block(&mut self, b: &Block) -> Option<()> {
        self.id(b.id())?;
        self.add(1 + 1)?; // block and property discriminators
        if matches!(b.properties(), BlockProperties::Heading { .. }) {
            self.add(1)?;
        }
        #[cfg(feature = "native-extension-metadata")]
        if !b.extension_metadata().is_empty() {
            // Nonempty native table: marker, count, exact key length/body
            // and Boolean tag/value. Both replay directions are charged by
            // the existing reversible-row accounting; ordinary rows keep
            // their exact prior charge even with this feature compiled in.
            self.add(1 + 4)?;
            for entry in b.extension_metadata() {
                self.string(entry.key())?;
                self.add(1)?;
            }
        }
        self.ids(b.child_ids())?;
        self.add(1)?; // optional rich text
        if let Some(r) = b.rich_text() {
            self.string(r.text())?;
            self.add(4)?;
            for run in r.runs() {
                self.add(8 + 8 + 1)?;
                self.add(run.marks().iter().count())?;
            }
        }
        Some(())
    }
    fn optional_block(&mut self, b: Option<&Block>) -> Option<()> {
        self.add(1)?;
        if let Some(b) = b {
            self.block(b)?;
        }
        Some(())
    }
    fn endpoint(&mut self, e: &MappedEndpoint) -> Option<()> {
        self.id(e.block_id())?;
        self.add(3 * 4 + 1 + 1 + 4)
    }
    fn selection(&mut self, selection: &SelectionMapping) -> Option<()> {
        self.add(1)?;
        match selection {
            SelectionMapping::Unrequested => {}
            SelectionMapping::MappedCaret(e) => self.endpoint(e)?,
            SelectionMapping::MappedRange(r) => {
                self.endpoint(r.anchor())?;
                self.endpoint(r.focus())?;
                self.add(1)?;
            }
            SelectionMapping::Unresolved(r) => {
                self.add(4)?;
                for _ in r.affected() {
                    self.add(2)?;
                }
                self.add(1)?;
                if let Some((_, e)) = r.surviving() {
                    self.add(1)?;
                    self.endpoint(e)?;
                }
            }
        }
        Some(())
    }
}

struct RowPatch {
    id: BlockId,
    before: Option<Block>,
    after: Option<Block>,
}
struct ReplayRecord {
    rows: Vec<RowPatch>,
    roots: Option<(Vec<BlockId>, Vec<BlockId>)>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CaptureFailure {
    OverBudget,
    Inconsistent,
}

pub(crate) struct Before {
    rows: Vec<(BlockId, Option<Block>)>,
    roots: Option<Vec<BlockId>>,
    charge: Charge,
    seen: HashSet<BlockId>,
}
impl Before {
    fn new(maximum: usize) -> Result<Self, CaptureFailure> {
        let mut charge = Charge::new(maximum);
        charge.add(4 + 1).ok_or(CaptureFailure::OverBudget)?; // row count, root pair option
        Ok(Self {
            rows: vec![],
            roots: None,
            charge,
            seen: HashSet::new(),
        })
    }
    fn row(&mut self, stage: &StructuralStage, id: &BlockId) -> Result<(), CaptureFailure> {
        if self.seen.contains(id) {
            return Ok(());
        }
        let block = match stage.lookup(id) {
            Ok(b) => Some(b),
            Err(LookupError::UnknownBlock) => None,
            Err(_) => return Err(CaptureFailure::Inconsistent),
        };
        self.charge.id(id).ok_or(CaptureFailure::OverBudget)?;
        self.charge
            .optional_block(block)
            .ok_or(CaptureFailure::OverBudget)?;
        self.seen.insert(id.clone());
        self.rows.push((id.clone(), block.cloned()));
        Ok(())
    }
    fn parent(&mut self, stage: &StructuralStage, parent: &Parent) -> Result<(), CaptureFailure> {
        match parent {
            Parent::Root => {
                if self.roots.is_none() {
                    let roots = stage.root_child_ids();
                    self.charge.ids(roots).ok_or(CaptureFailure::OverBudget)?;
                    self.roots = Some(roots.to_vec());
                }
                Ok(())
            }
            Parent::Block(id) => self.row(stage, id),
        }
    }
    fn subtree(&mut self, stage: &StructuralStage, root: &BlockId) -> Result<(), CaptureFailure> {
        // IDs are borrowed from checked stage topology; bound cloned row
        // payload before retaining each. An invalid caller command still
        // receives the ordinary driver's refusal, not a capture error.
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            let block = stage.lookup(id).map_err(|_| CaptureFailure::Inconsistent)?;
            self.row(stage, id)?;
            stack.extend(block.child_ids().iter().rev());
        }
        Ok(())
    }
    fn for_operation(
        stage: &StructuralStage,
        op: &Operation,
        maximum: usize,
    ) -> Result<Self, CaptureFailure> {
        let mut before = Self::new(maximum)?;
        match op {
            Operation::Insert { parent, block, .. } => {
                before.parent(stage, parent)?;
                before.row(stage, block.id())?;
            }
            Operation::Delete {
                target: DeletionTarget::Block(id),
            } => {
                before.parent(
                    stage,
                    stage
                        .parent_of(id)
                        .map_err(|_| CaptureFailure::Inconsistent)?,
                )?;
                before.subtree(stage, id)?;
            }
            Operation::Move {
                target: MoveTarget::Block(id),
                parent,
                ..
            } => {
                before.row(stage, id)?;
                before.parent(
                    stage,
                    stage
                        .parent_of(id)
                        .map_err(|_| CaptureFailure::Inconsistent)?,
                )?;
                before.parent(stage, parent)?;
            }
            Operation::ReplaceText { target, .. }
            | Operation::EditMark { target, .. }
            | Operation::UpdateProperties { target, .. } => before.row(stage, target)?,
            Operation::Split { target, new_id, .. } => {
                before.row(stage, target)?;
                before.row(stage, new_id)?;
                before.parent(
                    stage,
                    stage
                        .parent_of(target)
                        .map_err(|_| CaptureFailure::Inconsistent)?,
                )?;
            }
            Operation::Join { left, right, .. } => {
                before.row(stage, left)?;
                before.row(stage, right)?;
                before.parent(
                    stage,
                    stage
                        .parent_of(left)
                        .map_err(|_| CaptureFailure::Inconsistent)?,
                )?;
            }
            Operation::Delete {
                target: DeletionTarget::Root,
            }
            | Operation::Move {
                target: MoveTarget::Root,
                ..
            } => return Err(CaptureFailure::Inconsistent),
        }
        Ok(before)
    }
    /// Independently compare capture membership to real accepted effect
    /// identity/parent facts before collecting current staged after-images.
    fn effect_matches(&self, effect: &OperationEffect) -> bool {
        let mut ids = HashSet::<&BlockId>::new();
        let mut root = false;
        fn add_parent<'a>(p: &'a Parent, ids: &mut HashSet<&'a BlockId>, root: &mut bool) {
            match p {
                Parent::Root => *root = true,
                Parent::Block(id) => {
                    ids.insert(id);
                }
            }
        }
        match effect {
            OperationEffect::Insert { id, parent, .. } => {
                ids.insert(id);
                add_parent(parent, &mut ids, &mut root);
            }
            OperationEffect::Delete {
                parent, removed, ..
            } => {
                ids.extend(removed);
                add_parent(parent, &mut ids, &mut root);
            }
            OperationEffect::Move {
                id,
                source_parent,
                destination_parent,
                ..
            } => {
                ids.insert(id);
                add_parent(source_parent, &mut ids, &mut root);
                add_parent(destination_parent, &mut ids, &mut root);
            }
            OperationEffect::TextSplice { id, .. }
            | OperationEffect::Mark { id, .. }
            | OperationEffect::Properties { id, .. } => {
                ids.insert(id);
            }
            OperationEffect::Split {
                first_id,
                second_id,
                parent,
                ..
            } => {
                ids.insert(first_id);
                ids.insert(second_id);
                add_parent(parent, &mut ids, &mut root);
            }
            OperationEffect::Join {
                left,
                right,
                parent,
                ..
            } => {
                ids.insert(left);
                ids.insert(right);
                add_parent(parent, &mut ids, &mut root);
            }
        }
        root == self.roots.is_some()
            && ids.len() == self.rows.len()
            && ids.iter().all(|id| self.seen.contains(*id))
    }
    fn finish(
        mut self,
        stage: &StructuralStage,
        effect: &OperationEffect,
    ) -> Result<(ReplayRecord, usize), CaptureFailure> {
        if !self.effect_matches(effect) {
            return Err(CaptureFailure::Inconsistent);
        }
        let roots = if let Some(before) = self.roots.take() {
            let after = stage.root_child_ids();
            self.charge.ids(after).ok_or(CaptureFailure::OverBudget)?;
            Some((before, after.to_vec()))
        } else {
            None
        };
        let mut rows = Vec::with_capacity(self.rows.len());
        for (id, before) in self.rows {
            let after = match stage.lookup(&id) {
                Ok(b) => Some(b),
                Err(LookupError::UnknownBlock) => None,
                Err(_) => return Err(CaptureFailure::Inconsistent),
            };
            self.charge
                .optional_block(after)
                .ok_or(CaptureFailure::OverBudget)?;
            rows.push(RowPatch {
                id,
                before,
                after: after.cloned(),
            });
        }
        Ok((
            ReplayRecord { rows, roots },
            self.charge
                .bytes
                .checked_mul(2)
                .ok_or(CaptureFailure::OverBudget)?,
        ))
    }
}
pub(crate) struct PendingHistory {
    intent: HistoryIntent,
    operation_count: usize,
    source: SelectionMapping,
    records: Option<Vec<ReplayRecord>>,
    record_bytes: usize,
}
impl PendingHistory {
    pub(crate) fn new(
        intent: HistoryIntent,
        operation_count: usize,
        source: &SelectionMapping,
    ) -> Self {
        Self {
            intent,
            operation_count,
            source: source.clone(),
            records: (intent != HistoryIntent::External).then(Vec::new),
            record_bytes: 0,
        }
    }
    pub(crate) fn capture_before(
        &self,
        stage: &StructuralStage,
        op: &Operation,
    ) -> Result<Option<Before>, CaptureFailure> {
        if self.records.is_none() {
            return Ok(None);
        }
        Before::for_operation(
            stage,
            op,
            MAX_UNDO_BYTES
                .checked_sub(self.record_bytes)
                .ok_or(CaptureFailure::OverBudget)?
                / 2,
        )
        .map(Some)
    }
    pub(crate) fn observe(
        &mut self,
        before: Result<Option<Before>, CaptureFailure>,
        stage: &StructuralStage,
        effect: &OperationEffect,
    ) -> Result<(), CaptureFailure> {
        let Some(records) = &mut self.records else {
            return Ok(());
        };
        // Only a checked logical budget refusal may establish a proposed
        // over-budget barrier. Impossible stage/effect disagreement is
        // an internal transaction fault. Raw caller errors are still
        // classified by the ordinary operation owner before observe.
        let captured = before
            .and_then(|b| b.ok_or(CaptureFailure::Inconsistent))
            .and_then(|b| b.finish(stage, effect));
        match captured {
            Err(CaptureFailure::Inconsistent) => return Err(CaptureFailure::Inconsistent),
            Err(CaptureFailure::OverBudget) => {
                self.records = None;
                self.record_bytes = 0;
            }
            Ok((record, charge)) => {
                if let Some(sum) = self
                    .record_bytes
                    .checked_add(charge)
                    .filter(|&n| n <= MAX_UNDO_BYTES)
                {
                    self.record_bytes = sum;
                    records.push(record);
                } else {
                    self.records = None;
                    self.record_bytes = 0;
                }
            }
        }
        Ok(())
    }
    pub(crate) fn finish(
        self,
        base: Revision,
        revision: Revision,
        after: &SelectionMapping,
        effects: &[AppliedOperation],
    ) -> Result<HistoryProposal, CaptureFailure> {
        if self.intent == HistoryIntent::External {
            return Ok(HistoryProposal::Barrier(
                HistoryBarrierReason::ExternalChange,
            ));
        }
        let typing = self.typing_run(after, effects);
        let Some(records) = self.records else {
            return Ok(HistoryProposal::Barrier(HistoryBarrierReason::OverBudget));
        };
        if records.is_empty() || records.len() != effects.len() {
            return Err(CaptureFailure::Inconsistent);
        }
        let Some(charge) = self.record_bytes.checked_add(16 + 4 + 8) else {
            return Ok(HistoryProposal::Barrier(HistoryBarrierReason::OverBudget));
        };
        let tx = Arc::new(ReplayTransaction {
            base,
            revision,
            records,
            charge,
        });
        let Some(group) = UndoGroup::new(tx, self.source, after.clone(), typing) else {
            return Ok(HistoryProposal::Barrier(HistoryBarrierReason::OverBudget));
        };
        Ok(HistoryProposal::Group(Arc::new(group)))
    }
    fn typing_run(&self, after: &SelectionMapping, effects: &[AppliedOperation]) -> Option<u64> {
        let HistoryIntent::Typing { run } = self.intent else {
            return None;
        };
        if self.operation_count != 1 || effects.len() != 1 {
            return None;
        }
        let OperationEffect::TextSplice {
            id,
            start_byte,
            end_byte,
            inserted_text,
        } = &effects[0].effect
        else {
            return None;
        };
        if start_byte != end_byte || inserted_text.is_empty() {
            return None;
        }
        let before = collapsed(&self.source)?;
        let after = collapsed(after)?;
        let trailing = start_byte.checked_add(i64::try_from(inserted_text.len()).ok()?)?;
        (before.block_id() == id
            && after.block_id() == id
            && i64::from(before.byte_offset()) == *start_byte
            && i64::from(after.byte_offset()) == trailing
            && after.affinity() == Affinity::After)
            .then_some(run)
    }
}
fn collapsed(mapping: &SelectionMapping) -> Option<&MappedEndpoint> {
    match mapping {
        SelectionMapping::MappedCaret(e) => Some(e),
        SelectionMapping::MappedRange(r) if r.direction() == LogicalDirection::Collapsed => {
            Some(r.focus())
        }
        _ => None,
    }
}
fn adjacent(a: &SelectionMapping, b: &SelectionMapping) -> bool {
    match (collapsed(a), collapsed(b)) {
        (Some(a), Some(b)) => {
            a.block_id() == b.block_id()
                && a.byte_offset() == b.byte_offset()
                && a.affinity() == b.affinity()
        }
        _ => false,
    }
}
struct ReplayTransaction {
    base: Revision,
    revision: Revision,
    records: Vec<ReplayRecord>,
    charge: usize,
}
pub(crate) struct UndoGroup {
    transactions: Vec<Arc<ReplayTransaction>>,
    before: SelectionMapping,
    after: SelectionMapping,
    run: Option<u64>,
    charge: usize,
}
impl UndoGroup {
    // Guarded history originates in the actual guarded operation loop.
    // Verify both recorded directions for each protected row before any
    // replay changes state; never adopt an absent/reidentified/retyped row.
    pub(crate) fn preserves_guard(&self, guard: &crate::guarded_session::ProtectionGuard) -> bool {
        self.transactions.iter().all(|tx| {
            tx.records.iter().all(|record| {
                record.rows.iter().all(|row| {
                    guard.preserves_row(&row.id, row.before.as_ref())
                        && guard.preserves_row(&row.id, row.after.as_ref())
                })
            })
        })
    }
    fn measure(
        transactions: &[Arc<ReplayTransaction>],
        before: &SelectionMapping,
        after: &SelectionMapping,
        run: Option<u64>,
    ) -> Option<usize> {
        let mut c = Charge::new(MAX_UNDO_BYTES);
        c.add(1 + 4 + 8 + 1 + 1)?; // logical version, tx count, cached charge, stack slot, run option
        if run.is_some() {
            c.add(8)?;
        }
        c.selection(before)?;
        c.selection(after)?;
        for tx in transactions {
            c.add(tx.charge)?;
        }
        Some(c.bytes)
    }
    fn new(
        tx: Arc<ReplayTransaction>,
        before: SelectionMapping,
        after: SelectionMapping,
        run: Option<u64>,
    ) -> Option<Self> {
        let transactions = vec![tx];
        let charge = Self::measure(&transactions, &before, &after, run)?;
        Some(Self {
            transactions,
            before,
            after,
            run,
            charge,
        })
    }
    fn extend(&self, next: &Self) -> Option<Self> {
        if self.run.is_none() || self.run != next.run || !adjacent(&self.after, &next.before) {
            return None;
        }
        if self.transactions.last()?.revision != next.transactions.first()?.base {
            return None;
        }
        let mut transactions = self.transactions.clone();
        transactions.extend(next.transactions.iter().cloned());
        let charge = Self::measure(&transactions, &self.before, &next.after, self.run)?;
        Some(Self {
            transactions,
            before: self.before.clone(),
            after: next.after.clone(),
            run: self.run,
            charge,
        })
    }
    fn info(&self) -> HistoryGroupInfo {
        HistoryGroupInfo {
            first_revision: self.transactions.first().expect("nonempty group").revision,
            last_revision: self.transactions.last().expect("nonempty group").revision,
            transactions: self.transactions.len(),
            logical_bytes: self.charge,
        }
    }
    pub(crate) fn selection(&self, direction: HistoryDirection) -> &SelectionMapping {
        match direction {
            HistoryDirection::Undo => &self.before,
            HistoryDirection::Redo => &self.after,
        }
    }
}
pub(crate) enum HistoryProposal {
    Group(Arc<UndoGroup>),
    Barrier(HistoryBarrierReason),
}
#[derive(Default)]
pub(crate) struct UndoHistory {
    undo: VecDeque<Arc<UndoGroup>>,
    redo: Vec<Arc<UndoGroup>>,
    bytes: usize,
    barrier: Option<HistoryBarrier>,
    evicted_through: Option<Revision>,
    typing_active: bool,
}
impl UndoHistory {
    pub(crate) fn summary(&self) -> HistorySummary {
        HistorySummary {
            undo_groups: self.undo.len(),
            redo_groups: self.redo.len(),
            logical_bytes: self.bytes,
            barrier: self.barrier,
            evicted_through: self.evicted_through,
            typing_active: self.typing_active,
        }
    }
    #[cfg(feature = "parity-verification")]
    pub(crate) fn verification_history(&self) -> Option<VerificationHistory> {
        let summary = self.summary();
        if self.undo.len().checked_add(self.redo.len())? > MAX_UNDO_GROUPS {
            return None;
        }
        let undo: Vec<_> = self.undo.iter().map(|group| group.info()).collect();
        let redo: Vec<_> = self.redo.iter().map(|group| group.info()).collect();
        let total = undo
            .iter()
            .chain(&redo)
            .try_fold(0usize, |sum, group| sum.checked_add(group.logical_bytes))?;
        if total != summary.logical_bytes || total > MAX_UNDO_BYTES {
            return None;
        }
        let active_run = if self.typing_active {
            Some(self.undo.back()?.run?)
        } else {
            None
        };
        Some(VerificationHistory {
            summary,
            undo,
            redo,
            active_run,
        })
    }
    pub(crate) fn top_info(&self, direction: HistoryDirection) -> Option<HistoryGroupInfo> {
        self.top(direction).map(|g| g.info())
    }
    pub(crate) fn top(&self, direction: HistoryDirection) -> Option<Arc<UndoGroup>> {
        match direction {
            HistoryDirection::Undo => self.undo.back().cloned(),
            HistoryDirection::Redo => self.redo.last().cloned(),
        }
    }
    pub(crate) fn end_run(&mut self) {
        self.typing_active = false;
    }
    fn clear_redo(&mut self) {
        for group in self.redo.drain(..) {
            self.bytes -= group.charge;
        }
    }
    pub(crate) fn record(&mut self, proposal: HistoryProposal, revision: Revision) {
        let HistoryProposal::Group(group) = proposal else {
            let HistoryProposal::Barrier(reason) = proposal else {
                unreachable!()
            };
            if let Some(last) = self.undo.back() {
                self.evicted_through = Some(last.info().last_revision);
            }
            self.undo.clear();
            self.redo.clear();
            self.bytes = 0;
            self.typing_active = false;
            self.barrier = Some(HistoryBarrier { revision, reason });
            return;
        };
        self.clear_redo();
        let extended = self
            .typing_active
            .then(|| self.undo.back().and_then(|prior| prior.extend(&group)))
            .flatten();
        let group = if let Some(extended) = extended {
            self.bytes -= self
                .undo
                .pop_back()
                .expect("extension has prior group")
                .charge;
            Arc::new(extended)
        } else {
            group
        };
        self.typing_active = group.run.is_some();
        // Group alone is proven within cap; avoid overflowing aggregate
        // by evicting prior complete groups before adding this one.
        while self.undo.len() >= MAX_UNDO_GROUPS || self.bytes > MAX_UNDO_BYTES - group.charge {
            let oldest = self.undo.pop_front().expect("budget requires oldest");
            self.bytes -= oldest.charge;
            self.evicted_through = Some(oldest.info().last_revision);
        }
        self.bytes += group.charge;
        self.undo.push_back(group);
    }
    /// The same immutable record transfers stacks; no extra replay charge,
    /// duplicate group, or replacement group is created.
    pub(crate) fn transfer(&mut self, direction: HistoryDirection, group: &Arc<UndoGroup>) {
        match direction {
            HistoryDirection::Undo => {
                let moved = self.undo.pop_back().expect("validated undo top");
                debug_assert!(Arc::ptr_eq(&moved, group));
                self.redo.push(moved);
            }
            HistoryDirection::Redo => {
                let moved = self.redo.pop().expect("validated redo top");
                debug_assert!(Arc::ptr_eq(&moved, group));
                self.undo.push_back(moved);
            }
        }
        self.typing_active = false;
    }
}
fn same_block(a: &Block, b: &Block) -> bool {
    #[cfg(feature = "native-extension-metadata")]
    if a.extension_metadata() != b.extension_metadata() {
        return false;
    }
    a.id() == b.id()
        && a.block_type() == b.block_type()
        && a.properties() == b.properties()
        && a.child_ids() == b.child_ids()
        && a.rich_text() == b.rich_text()
}
fn same_optional(a: Option<&Block>, b: Option<&Block>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same_block(a, b),
        (None, None) => true,
        _ => false,
    }
}

pub(crate) struct ReplayCandidate {
    pub snapshot: Arc<SchemaBoundSnapshot>,
    // Only affected identities are staged here, never the entire prior
    // retired-ID ledger. Existing unrelated historical retirement stays.
    pub retirement: HashMap<BlockId, bool>,
    pub effect: HistoryReplayEffect,
}
struct ReplayStage<'a> {
    rows: HashMap<BlockId, Block>,
    roots: Vec<BlockId>,
    prior_retired: &'a HashSet<BlockId>,
    retirement: HashMap<BlockId, bool>,
    affected: Vec<BlockId>,
    seen: HashSet<BlockId>,
    root_touched: bool,
    records: usize,
}
impl ReplayStage<'_> {
    fn retired(&self, id: &BlockId) -> bool {
        self.retirement
            .get(id)
            .copied()
            .unwrap_or_else(|| self.prior_retired.contains(id))
    }
    fn apply_record(&mut self, record: &ReplayRecord, direction: HistoryDirection) -> Option<()> {
        // Match the entire expected local before-image first, not just ID
        // presence or guessed position. Exact typed row/root images were
        // captured from actual successful stages in this same lineage.
        if let Some((before, after)) = &record.roots {
            let expected = if direction == HistoryDirection::Undo {
                after
            } else {
                before
            };
            if &self.roots != expected {
                return None;
            }
        }
        for row in &record.rows {
            let (expected, replacement) = if direction == HistoryDirection::Undo {
                (&row.after, &row.before)
            } else {
                (&row.before, &row.after)
            };
            if !same_optional(self.rows.get(&row.id), expected.as_ref()) {
                return None;
            }
            // A historical restoration is allowed only for an actual
            // recorded temporarily/previously retired identity. Never
            // recycle an unrecorded or inconsistent ordinary ID.
            if expected.is_none() && replacement.is_some() && !self.retired(&row.id) {
                return None;
            }
            if expected.is_some() && self.retired(&row.id) {
                return None;
            }
        }
        for row in &record.rows {
            let (expected, replacement) = if direction == HistoryDirection::Undo {
                (&row.after, &row.before)
            } else {
                (&row.before, &row.after)
            };
            if self.seen.insert(row.id.clone()) {
                self.affected.push(row.id.clone());
            }
            if same_optional(expected.as_ref(), replacement.as_ref()) {
                continue;
            }
            match replacement {
                Some(b) => {
                    self.rows.insert(row.id.clone(), b.clone());
                    if expected.is_none() {
                        self.retirement.insert(row.id.clone(), false);
                    }
                }
                None => {
                    if expected.is_some() {
                        self.rows.remove(&row.id);
                        self.retirement.insert(row.id.clone(), true);
                    }
                }
            }
        }
        if let Some((before, after)) = &record.roots {
            self.roots = if direction == HistoryDirection::Undo {
                before.clone()
            } else {
                after.clone()
            };
            self.root_touched = true;
        }
        self.records = self.records.checked_add(1)?;
        Some(())
    }
}
pub(crate) enum ReplayCandidateError {
    Inconsistent,
    Constraint(ConstraintDiagnostic),
}
pub(crate) fn replay_candidate(
    current: &SchemaBoundSnapshot,
    prior_retired: &HashSet<BlockId>,
    group: &UndoGroup,
    direction: HistoryDirection,
    revision: Revision,
) -> Result<ReplayCandidate, ReplayCandidateError> {
    // The exclusive temporary candidate copies current admitted records
    // once, like ordinary staging. It is never retained in undo history.
    let mut replay = ReplayStage {
        rows: current
            .blocks()
            .iter()
            .map(|b| (b.id().clone(), b.clone()))
            .collect(),
        roots: current.root_child_ids().to_vec(),
        prior_retired,
        retirement: HashMap::new(),
        affected: vec![],
        seen: HashSet::new(),
        root_touched: false,
        records: 0,
    };
    match direction {
        HistoryDirection::Undo => {
            for tx in group.transactions.iter().rev() {
                for record in tx.records.iter().rev() {
                    replay
                        .apply_record(record, direction)
                        .ok_or(ReplayCandidateError::Inconsistent)?;
                }
            }
        }
        HistoryDirection::Redo => {
            for tx in &group.transactions {
                for record in &tx.records {
                    replay
                        .apply_record(record, direction)
                        .ok_or(ReplayCandidateError::Inconsistent)?;
                }
            }
        }
    }
    // Each original captured operation was validated by the same actual
    // stage owner, with exact changed row/parent/root membership. Sole
    // local lineage + LIFO + external barriers and exact expected-image
    // checks reconstruct those original valid private intermediate states
    // by induction, without invoking ordinary untrusted public commands or
    // cloning a complete model per operation. Re-admit the entire final
    // candidate under the same retained schema and actual successor.
    // No intermediate model or old revision is published.
    let ReplayStage {
        rows,
        roots,
        retirement,
        affected,
        root_touched,
        records,
        ..
    } = replay;
    let (snapshot, _) = current
        .bound_schema()
        .admit_staged_model(
            current.model().document_id().clone(),
            revision,
            roots,
            rows.into_values().collect(),
        )
        .map_err(|error| match error {
            NativeConstraintAdmissionError::Constraint(diagnostic) => {
                ReplayCandidateError::Constraint(diagnostic)
            }
            NativeConstraintAdmissionError::Ordinary(_) => ReplayCandidateError::Inconsistent,
        })?;
    // A retained valid group consists of a Changed command or adjacent
    // nonempty typing inserts. An impossible net-identical replay is not
    // a new revision or stack transfer merely because it had row records.
    if records == 0
        || (current.root_child_ids() == snapshot.root_child_ids()
            && current.blocks().len() == snapshot.blocks().len()
            && current
                .blocks()
                .iter()
                .zip(snapshot.blocks())
                .all(|(a, b)| same_block(a, b)))
    {
        return Err(ReplayCandidateError::Inconsistent);
    }
    Ok(ReplayCandidate {
        snapshot,
        retirement,
        effect: HistoryReplayEffect {
            direction,
            transaction_count: group.transactions.len(),
            record_count: records,
            affected_ids: affected,
            root_touched,
        },
    })
}

// CORE-031 test-only read observer. Never return owning replay Arcs,
// expose production API, or clone retained payload to count it.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FixtureRetainedGroup {
    pub(crate) info: HistoryGroupInfo,
    pub(crate) nonowning_identity: usize,
}

#[cfg(test)]
impl UndoHistory {
    pub(crate) fn fixture_retained_views(
        &self,
    ) -> (Vec<FixtureRetainedGroup>, Vec<FixtureRetainedGroup>) {
        fn view(group: &Arc<UndoGroup>) -> FixtureRetainedGroup {
            FixtureRetainedGroup {
                info: group.info(),
                nonowning_identity: Arc::as_ptr(group) as usize,
            }
        }
        (
            self.undo.iter().map(view).collect(),
            self.redo.iter().map(view).collect(),
        )
    }
}

#[cfg(test)]
mod capture_controls {
    use super::*;
    use crate::{
        block_schema::{CORE_VALIDATION_PROFILE, SchemaDefinition, SchemaIdentity, SchemaRegistry},
        model::DocumentId,
        transactions::TransactionSession,
    };
    // Deliberate synthetic internal mismatch calibration. This does not
    // assert that an actual accepted transaction produced a false effect.
    #[test]
    fn impossible_capture_membership_is_not_mislabeled_as_a_quota_barrier() {
        let registry = SchemaRegistry::new(vec![SchemaDefinition::review_core()]).unwrap();
        let schema = registry
            .bind(
                &SchemaIdentity::new("solace.review-core", 1).unwrap(),
                CORE_VALIDATION_PROFILE,
            )
            .unwrap();
        let id = BlockId::new("P").unwrap();
        let (snapshot, _) = schema
            .admit_staged_model(
                DocumentId::new("capture-control").unwrap(),
                Revision::initial(),
                vec![id.clone()],
                vec![Block::paragraph(id.clone(), "a".into())],
            )
            .ok()
            .unwrap();
        let session = TransactionSession::new(snapshot);
        let stage = StructuralStage::from_snapshot(session.snapshot())
            .ok()
            .unwrap();
        let mut pending =
            PendingHistory::new(HistoryIntent::Command, 1, &SelectionMapping::Unrequested);
        let op = Operation::ReplaceText {
            target: id,
            start_byte: 0,
            end_byte: 1,
            text: "b".into(),
        };
        let before = pending.capture_before(&stage, &op);
        let unrelated = OperationEffect::TextSplice {
            id: BlockId::new("absent").unwrap(),
            start_byte: 0,
            end_byte: 0,
            inserted_text: "x".into(),
        };
        assert!(pending.observe(before, &stage, &unrelated).is_err());
        assert!(pending.records.is_some());
    }
    #[test]
    fn inconsistent_net_identical_replay_cannot_publish_a_changed_revision() {
        // Synthetic private corruption contrast; not an accepted real
        // group. A valid Changed group cannot contain only identity rows.
        let registry = SchemaRegistry::new(vec![SchemaDefinition::review_core()]).unwrap();
        let schema = registry
            .bind(
                &SchemaIdentity::new("solace.review-core", 1).unwrap(),
                CORE_VALIDATION_PROFILE,
            )
            .unwrap();
        let id = BlockId::new("P").unwrap();
        let block = Block::paragraph(id.clone(), "a".into());
        let base = Revision::initial();
        let current_revision = base.checked_next().unwrap();
        let (snapshot, _) = schema
            .admit_staged_model(
                DocumentId::new("replay-control").unwrap(),
                current_revision,
                vec![id.clone()],
                vec![block.clone()],
            )
            .ok()
            .unwrap();
        let tx = Arc::new(ReplayTransaction {
            base,
            revision: current_revision,
            records: vec![ReplayRecord {
                rows: vec![RowPatch {
                    id,
                    before: Some(block.clone()),
                    after: Some(block),
                }],
                roots: None,
            }],
            charge: 128,
        });
        let group = UndoGroup::new(
            tx,
            SelectionMapping::Unrequested,
            SelectionMapping::Unrequested,
            None,
        )
        .unwrap();
        assert!(matches!(
            replay_candidate(
                &snapshot,
                &HashSet::new(),
                &group,
                HistoryDirection::Undo,
                current_revision.checked_next().unwrap()
            ),
            Err(ReplayCandidateError::Inconsistent)
        ));
    }
}
