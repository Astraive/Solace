//! Bounded projection of an already-accepted native transaction outcome.
//! The response is neither another edit nor a complete snapshot. The same
//! writer measures and emits only the actual compact records and selection.
use solace_core::{
    Revision,
    block_schema::PropertyValue,
    block_store::Parent,
    change_sets::{ChangeRecord, MarkAdjustment},
    model::{Block, BlockProperties, BlockType},
    rich_text::Mark,
    selection_mapping::{
        EndpointRole, MappedEndpoint, SelectionMapping, SelectionProjection,
        SelectionTransactionOutcome, UnresolvedReason,
    },
    text_offsets::{Affinity, LogicalDirection},
    transactions::{TransactionContext, TransactionOutcome},
};

pub const DELTA_BYTES: usize = 16_777_216;
const IDENTITY_BYTES: usize = 256;
const SEGMENTATION: &str = "uax29-17.0.0-default-egc";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompactEncodeError {
    DeltaLimit,
    MappingUnavailable,
    InconsistentOutcome,
    OutputUnavailable,
}

type WriteResult<T> = Result<T, CompactEncodeError>;

/// A checked byte extent is maintained for both measurement and emission.
/// Length prefixes are backpatched in the already reserved output, so the
/// same field walk computes every body size without building scratch bodies.
struct Writer {
    len: usize,
    maximum: usize,
    bytes: Option<Vec<u8>>,
}
impl Writer {
    fn measure(maximum: usize) -> Self {
        Self {
            len: 0,
            maximum,
            bytes: None,
        }
    }
    fn output(size: usize) -> WriteResult<Self> {
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(size)
            .map_err(|_| CompactEncodeError::OutputUnavailable)?;
        Ok(Self {
            len: 0,
            maximum: size,
            bytes: Some(bytes),
        })
    }
    fn put(&mut self, value: &[u8]) -> WriteResult<()> {
        let extent_failure = if self.bytes.is_some() {
            // The prior successful count is exact. A different second
            // pass is an invariant failure, not a measured quota breach.
            CompactEncodeError::InconsistentOutcome
        } else {
            CompactEncodeError::DeltaLimit
        };
        let next = self
            .len
            .checked_add(value.len())
            .filter(|n| *n <= self.maximum)
            .ok_or(extent_failure)?;
        if let Some(bytes) = &mut self.bytes {
            if bytes.len() != self.len || next > bytes.capacity() {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            bytes.extend_from_slice(value);
        }
        self.len = next;
        Ok(())
    }
    fn byte(&mut self, value: u8) -> WriteResult<()> {
        self.put(&[value])
    }
    fn u16(&mut self, value: u16) -> WriteResult<()> {
        self.put(&value.to_le_bytes())
    }
    fn u32(&mut self, value: u32) -> WriteResult<()> {
        self.put(&value.to_le_bytes())
    }
    fn u64(&mut self, value: u64) -> WriteResult<()> {
        self.put(&value.to_le_bytes())
    }
    fn i64(&mut self, value: i64) -> WriteResult<()> {
        self.put(&value.to_le_bytes())
    }
    fn size(&mut self, value: usize) -> WriteResult<()> {
        self.u32(u32::try_from(value).map_err(|_| CompactEncodeError::InconsistentOutcome)?)
    }
    fn identity(&mut self, value: &str) -> WriteResult<()> {
        if value.is_empty() || value.len() > IDENTITY_BYTES {
            return Err(CompactEncodeError::InconsistentOutcome);
        }
        self.u16(u16::try_from(value.len()).map_err(|_| CompactEncodeError::InconsistentOutcome)?)?;
        self.put(value.as_bytes())
    }
    fn text(&mut self, value: &str) -> WriteResult<()> {
        self.size(value.len())?;
        self.put(value.as_bytes())
    }
    fn placeholder(&mut self) -> WriteResult<usize> {
        let at = self.len;
        self.u32(0)?;
        Ok(at)
    }
    fn patch_size(&mut self, at: usize, value: usize) -> WriteResult<()> {
        let end = at
            .checked_add(4)
            .filter(|end| *end <= self.len)
            .ok_or(CompactEncodeError::InconsistentOutcome)?;
        let value = u32::try_from(value).map_err(|_| CompactEncodeError::InconsistentOutcome)?;
        if let Some(bytes) = &mut self.bytes {
            bytes
                .get_mut(at..end)
                .ok_or(CompactEncodeError::InconsistentOutcome)?
                .copy_from_slice(&value.to_le_bytes());
        }
        Ok(())
    }
    fn frame(
        &mut self,
        tag: u8,
        body: impl FnOnce(&mut Self) -> WriteResult<()>,
    ) -> WriteResult<()> {
        self.byte(tag)?;
        let at = self.placeholder()?;
        let start = self.len;
        body(self)?;
        self.patch_size(
            at,
            self.len
                .checked_sub(start)
                .ok_or(CompactEncodeError::InconsistentOutcome)?,
        )
    }
    fn finish(self) -> WriteResult<Vec<u8>> {
        let bytes = self.bytes.ok_or(CompactEncodeError::InconsistentOutcome)?;
        if self.len != self.maximum || bytes.len() != self.len {
            return Err(CompactEncodeError::InconsistentOutcome);
        }
        Ok(bytes)
    }
}

fn parent(w: &mut Writer, p: &Parent) -> WriteResult<()> {
    match p {
        Parent::Root => w.byte(0),
        Parent::Block(id) => {
            w.byte(1)?;
            w.identity(id.as_str())
        }
    }
}
fn marks_bits(marks: &[Mark]) -> u8 {
    marks.iter().fold(0, |bits, mark| {
        bits | match mark {
            Mark::Bold => 1,
            Mark::Emphasis => 2,
        }
    })
}
fn adjustment(w: &mut Writer, a: &MarkAdjustment) -> WriteResult<()> {
    w.size(a.region.start)?;
    w.size(a.region.end)?;
    w.size(a.runs.len())?;
    for run in &a.runs {
        w.size(run.range.start)?;
        w.size(run.range.end)?;
        w.byte(marks_bits(&run.marks))?;
    }
    Ok(())
}
fn adjustments(w: &mut Writer, list: &[MarkAdjustment]) -> WriteResult<()> {
    w.size(list.len())?;
    for a in list {
        adjustment(w, a)?;
    }
    Ok(())
}
/// Ordinary Insert and Split only carry fresh leaf/empty group payload.
fn inserted(w: &mut Writer, block: &Block) -> WriteResult<()> {
    if !block.child_ids().is_empty() {
        return Err(CompactEncodeError::InconsistentOutcome);
    }
    let (kind, level, rich) = match (block.block_type(), block.properties(), block.rich_text()) {
        (BlockType::Group, BlockProperties::Empty, None) => (0, 0, None),
        (BlockType::Paragraph, BlockProperties::Empty, Some(text)) => (1, 0, Some(text)),
        (BlockType::Heading, BlockProperties::Heading { level }, Some(text)) => {
            (2, level.get(), Some(text))
        }
        _ => return Err(CompactEncodeError::InconsistentOutcome),
    };
    w.byte(kind)?;
    w.byte(level)?;
    if let Some(rich) = rich {
        w.text(rich.text())?;
        w.size(rich.runs().len())?;
        for run in rich.runs() {
            w.size(run.start_byte())?;
            w.size(run.end_byte())?;
            let bits = u8::from(run.marks().contains(Mark::Bold))
                | (u8::from(run.marks().contains(Mark::Emphasis)) << 1);
            if bits == 0 {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.byte(bits)?;
        }
    } else {
        w.text("")?;
        w.u32(0)?;
    }
    Ok(())
}
fn value(w: &mut Writer, value: &PropertyValue, enclosing: usize) -> WriteResult<()> {
    match value {
        PropertyValue::Null => w.byte(0),
        PropertyValue::Boolean(false) => w.byte(1),
        PropertyValue::Boolean(true) => w.byte(2),
        PropertyValue::Integer(n) => {
            if !(-9_007_199_254_740_991..=9_007_199_254_740_991).contains(n) {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.byte(3)?;
            w.i64(*n)
        }
        PropertyValue::Text(text) => {
            w.byte(4)?;
            w.text(text)
        }
        PropertyValue::Array(items) => {
            if enclosing >= 32 {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.byte(5)?;
            w.size(items.len())?;
            for item in items {
                self::value(w, item, enclosing + 1)?;
            }
            Ok(())
        }
        PropertyValue::Record(entries) => {
            if enclosing >= 32 {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.byte(6)?;
            w.size(entries.len())?;
            for (key, item) in entries {
                w.identity(key)?;
                self::value(w, item, enclosing + 1)?;
            }
            Ok(())
        }
    }
}
fn record(w: &mut Writer, record: ChangeRecord<'_>) -> WriteResult<()> {
    match record {
        ChangeRecord::Insert {
            block,
            parent: p,
            index,
        } => w.frame(1, |w| {
            w.identity(block.id().as_str())?;
            parent(w, p)?;
            w.size(index)?;
            inserted(w, block)
        }),
        ChangeRecord::Move {
            id,
            old_parent,
            old_index,
            new_parent,
            new_index,
        } => w.frame(2, |w| {
            w.identity(id.as_str())?;
            parent(w, old_parent)?;
            w.size(old_index)?;
            parent(w, new_parent)?;
            w.size(new_index)
        }),
        ChangeRecord::Delete {
            root_id,
            parent: p,
            index,
            removed_preorder,
        } => w.frame(3, |w| {
            w.identity(root_id.as_str())?;
            parent(w, p)?;
            w.size(index)?;
            w.size(removed_preorder.len())?;
            for id in removed_preorder {
                w.identity(id.as_str())?;
            }
            Ok(())
        }),
        ChangeRecord::TextSplice {
            id,
            start_byte,
            end_byte,
            inserted_text,
            mark_adjustments,
        } => w.frame(4, |w| {
            w.identity(id.as_str())?;
            w.size(start_byte)?;
            w.size(end_byte)?;
            w.text(inserted_text)?;
            adjustments(w, mark_adjustments)
        }),
        ChangeRecord::MarkRuns { id, adjustment: a } => w.frame(5, |w| {
            w.identity(id.as_str())?;
            adjustment(w, a)
        }),
        ChangeRecord::Properties { id, entries } => w.frame(6, |w| {
            w.identity(id.as_str())?;
            w.size(entries.len())?;
            for (key, item) in entries {
                w.identity(key)?;
                value(w, item, 1)?;
            }
            Ok(())
        }),
        ChangeRecord::Split {
            first_id,
            second_id,
            parent: p,
            second_index,
            split_byte,
            trim_end_byte,
            first_adjustments,
            second,
        } => w.frame(7, |w| {
            if second.id() != second_id {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.identity(first_id.as_str())?;
            w.identity(second_id.as_str())?;
            parent(w, p)?;
            w.size(second_index)?;
            w.size(split_byte)?;
            w.size(trim_end_byte)?;
            adjustments(w, first_adjustments)?;
            inserted(w, second)
        }),
        ChangeRecord::Join {
            left,
            right,
            survivor,
            parent: p,
            survivor_index,
            old_left_byte_extent,
            removed,
            removed_index,
            start_byte,
            end_byte,
            inserted_text,
            mark_adjustments,
        } => w.frame(8, |w| {
            w.identity(left.as_str())?;
            w.identity(right.as_str())?;
            w.identity(survivor.as_str())?;
            parent(w, p)?;
            w.size(survivor_index)?;
            w.size(old_left_byte_extent)?;
            w.identity(removed.as_str())?;
            w.size(removed_index)?;
            w.size(start_byte)?;
            w.size(end_byte)?;
            w.text(inserted_text)?;
            adjustments(w, mark_adjustments)
        }),
    }
}
fn endpoint(w: &mut Writer, endpoint: &MappedEndpoint) -> WriteResult<()> {
    w.identity(endpoint.block_id().as_str())?;
    w.u32(endpoint.boundary().utf8_byte())?;
    w.u32(endpoint.boundary().utf16_code_unit())?;
    w.u32(endpoint.boundary().grapheme_ordinal())?;
    w.byte(match endpoint.affinity() {
        Affinity::Before => 0,
        Affinity::After => 1,
    })?;
    w.byte(u8::from(endpoint.adjusted()))?;
    w.u32(endpoint.last_mechanical_byte())
}
fn role(role: EndpointRole) -> u8 {
    match role {
        EndpointRole::Caret => 0,
        EndpointRole::Anchor => 1,
        EndpointRole::Focus => 2,
    }
}
fn reason(reason: UnresolvedReason) -> u8 {
    match reason {
        UnresolvedReason::DeletedBlock => 0,
        UnresolvedReason::DeletedAncestor => 1,
        UnresolvedReason::SpecializedMappingUnavailable => 2,
        UnresolvedReason::HistoryRestoreUnavailable => 3,
    }
}
fn selection(w: &mut Writer, mapping: &SelectionMapping) -> WriteResult<()> {
    match mapping {
        SelectionMapping::Unrequested => w.byte(0),
        SelectionMapping::MappedCaret(caret) => {
            w.byte(1)?;
            endpoint(w, caret)
        }
        SelectionMapping::MappedRange(range) => {
            w.byte(2)?;
            endpoint(w, range.anchor())?;
            endpoint(w, range.focus())?;
            w.byte(match range.direction() {
                LogicalDirection::Forward => 0,
                LogicalDirection::Backward => 1,
                LogicalDirection::Collapsed => 2,
            })
        }
        SelectionMapping::Unresolved(unresolved) => {
            w.byte(3)?;
            let affected = unresolved.affected();
            if affected.is_empty() || affected.len() > 2 {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.byte(affected.len() as u8)?;
            for item in affected {
                w.byte(role(item.role))?;
                w.byte(reason(item.reason))?;
            }
            match unresolved.surviving() {
                Some((r, e)) => {
                    w.byte(1)?;
                    w.byte(role(r))?;
                    endpoint(w, e)
                }
                None => w.byte(0),
            }
        }
    }
}
/// Use the actual existing selection writer for a bounded verification
/// observation, including true restored selection when compact is unavailable.
#[cfg(feature = "parity-verification")]
pub(crate) fn verification_selection(
    mapping: &SelectionMapping,
) -> WriteResult<(Vec<u8>, Option<Vec<u8>>)> {
    fn bounded(write: impl Fn(&mut Writer) -> WriteResult<()>) -> WriteResult<Vec<u8>> {
        let mut measure = Writer::measure(4096);
        write(&mut measure)?;
        let mut output = Writer::output(measure.len)?;
        write(&mut output)?;
        output.finish()
    }
    let ordinary = bounded(|w| selection(w, mapping))?;
    let normalized = match mapping {
        SelectionMapping::MappedRange(r) => Some(bounded(|w| {
            endpoint(w, r.normalized_start())?;
            endpoint(w, r.normalized_end())
        })?),
        _ => None,
    };
    Ok((ordinary, normalized))
}

fn context(
    w: &mut Writer,
    stamp: u64,
    context: &TransactionContext,
    next: Revision,
) -> WriteResult<()> {
    if stamp == 0 {
        return Err(CompactEncodeError::InconsistentOutcome);
    }
    w.u64(stamp)?;
    w.identity(context.document_id.as_str())?;
    w.identity(context.schema_identity.id())?;
    w.u32(context.schema_identity.version())?;
    w.identity(&context.validation_profile)?;
    w.identity(SEGMENTATION)?;
    w.put(&context.base_revision.bridge_v1_bytes())?;
    w.put(&next.bridge_v1_bytes())
}
fn same_scope(a: &TransactionContext, b: &TransactionContext) -> bool {
    a.same_lineage(b)
        && a.document_id == b.document_id
        && a.schema_identity == b.schema_identity
        && a.validation_profile == b.validation_profile
}
fn write_response(
    w: &mut Writer,
    outcome: &SelectionTransactionOutcome,
    stamp: u64,
) -> WriteResult<()> {
    w.put(b"SCP1")?;
    w.u16(1)?;
    w.u16(0)?;
    let length = w.placeholder()?;
    let projected = outcome.selection();
    match outcome.transaction() {
        TransactionOutcome::Changed(t) => {
            let changes = t
                .change_set()
                .map_err(|_| CompactEncodeError::MappingUnavailable)?;
            if !same_scope(changes.context(), projected.context())
                || changes.base_revision().checked_next() != Some(changes.revision())
                || projected.context().base_revision != changes.revision()
                || t.effects().is_empty()
            {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.byte(1)?;
            context(w, stamp, changes.context(), changes.revision())?;
            w.byte(u8::from(changes.root_list_changed()))?;
            w.size(changes.affected_block_ids().len())?;
            for id in changes.affected_block_ids() {
                w.identity(id.as_str())?;
            }
            selection(w, projected.mapping())?;
            w.size(t.effects().len())?;
            for item in changes.records() {
                record(w, item)?;
            }
        }
        TransactionOutcome::NoChange {
            context: source,
            revision,
        } => {
            if !same_scope(source, projected.context())
                || source.base_revision != *revision
                || projected.context().base_revision != *revision
            {
                return Err(CompactEncodeError::InconsistentOutcome);
            }
            w.byte(0)?;
            context(w, stamp, source, *revision)?;
            w.byte(0)?;
            w.u32(0)?;
            selection(w, projected.mapping())?;
            w.u32(0)?;
        }
    }
    w.patch_size(length, w.len)
}
pub(crate) fn encode_with_maximum(
    outcome: &SelectionTransactionOutcome,
    stamp: u64,
    maximum: usize,
) -> WriteResult<Vec<u8>> {
    let mut measure = Writer::measure(maximum);
    write_response(&mut measure, outcome, stamp)?;
    let mut writer = Writer::output(measure.len)?;
    write_response(&mut writer, outcome, stamp)?;
    writer.finish()
}

/// Encode an actual outcome without staging or committing any operation.
/// Measurement includes all contexts, record frames and selection fields.
/// A postcommit failure is handled by the owner, never by rerunning edits.
pub fn encode_compact(outcome: &SelectionTransactionOutcome, stamp: u64) -> WriteResult<Vec<u8>> {
    encode_with_maximum(outcome, stamp, DELTA_BYTES)
}

// A distinct read-only native retained map response. Neither an actual
// transaction result nor an invented NoChange response is manufactured.
// Reuse the exact existing context/endpoint writer without changing SCP1
// or SHR1. The two revision fields are the same actual current revision.
fn write_retained_selection_response(
    w: &mut Writer,
    projected: &SelectionProjection,
    current: &TransactionContext,
    stamp: u64,
) -> WriteResult<()> {
    if !same_scope(projected.context(), current)
        || projected.context().base_revision != current.base_revision
        || !matches!(
            projected.mapping(),
            SelectionMapping::MappedCaret(_) | SelectionMapping::MappedRange(_)
        )
    {
        return Err(CompactEncodeError::InconsistentOutcome);
    }
    w.put(b"SRR1")?;
    w.u16(1)?;
    w.u16(0)?;
    let length = w.placeholder()?;
    context(
        w,
        stamp,
        projected.context(),
        projected.context().base_revision,
    )?;
    selection(w, projected.mapping())?;
    w.patch_size(length, w.len)
}

pub(crate) fn encode_retained_selection_response(
    projected: &SelectionProjection,
    current: &TransactionContext,
    stamp: u64,
) -> WriteResult<Vec<u8>> {
    let mut measure = Writer::measure(crate::dispatch::CONTROL_BYTES);
    write_retained_selection_response(&mut measure, projected, current, stamp)?;
    let mut writer = Writer::output(measure.len)?;
    write_retained_selection_response(&mut writer, projected, current, stamp)?;
    writer.finish()
}

// Separate history control response: reuse only proven context/selection
// writer fields, never change the ordinary SCP1 response or its parser.
#[cfg(feature = "ordinary-history-replay")]
pub(crate) fn encode_history(
    receipt: &crate::bridge_history::HistoryReceipt,
    stamp: u64,
    control: Vec<u8>,
    maximum: usize,
) -> WriteResult<Vec<u8>> {
    use crate::{bridge_history::HistoryResult, dispatch::CONTROL_BYTES};
    use solace_core::undo::{
        HistoryBarrierReason, HistoryDirection, HistoryGroupInfo, MAX_UNDO_BYTES, MAX_UNDO_GROUPS,
    };
    let invalid = CompactEncodeError::InconsistentOutcome;
    if !control.is_empty() || control.capacity() < CONTROL_BYTES || maximum > CONTROL_BYTES {
        return Err(invalid);
    }
    let mut w = Writer {
        len: 0,
        maximum,
        bytes: Some(control),
    };
    let (tag, source, next, restored) = match &receipt.result {
        HistoryResult::Read(source) => (0, source, source.base_revision, None),
        HistoryResult::Boundary(source) => (5, source, source.base_revision, None),
        HistoryResult::Empty {
            context: source,
            direction,
            barrier,
        } => {
            if *barrier != receipt.summary.barrier {
                return Err(invalid);
            }
            let tag = match direction {
                HistoryDirection::Undo => 3,
                HistoryDirection::Redo => 4,
            };
            (tag, source, source.base_revision, None)
        }
        HistoryResult::Restored { outcome, direction } => {
            let TransactionOutcome::Changed(t) = outcome.transaction() else {
                return Err(invalid);
            };
            let effect = t.history_replay().ok_or(invalid)?;
            let projected = outcome.selection();
            if effect.direction() != *direction
                || !t.effects().is_empty()
                || t.change_set().is_ok()
                || !same_scope(t.context(), projected.context())
                || t.base_revision().checked_next() != Some(t.revision())
                || projected.context().base_revision != t.revision()
                || effect.transaction_count() == 0
                || effect.record_count() == 0
            {
                return Err(invalid);
            }
            let tag = match direction {
                HistoryDirection::Undo => 1,
                HistoryDirection::Redo => 2,
            };
            (
                tag,
                t.context(),
                t.revision(),
                Some((effect, projected.mapping())),
            )
        }
    };
    let summary = receipt.summary;
    if summary
        .undo_groups
        .checked_add(summary.redo_groups)
        .is_none_or(|n| n > MAX_UNDO_GROUPS)
        || summary.logical_bytes > MAX_UNDO_BYTES
        || receipt.undo_top.is_some() != (summary.undo_groups > 0)
        || receipt.redo_top.is_some() != (summary.redo_groups > 0)
    {
        return Err(invalid);
    }
    w.put(b"SHR1")?;
    w.byte(1)?;
    w.byte(tag)?;
    w.u16(0)?;
    context(&mut w, stamp, source, next)?;
    w.u16(u16::try_from(summary.undo_groups).map_err(|_| invalid)?)?;
    w.u16(u16::try_from(summary.redo_groups).map_err(|_| invalid)?)?;
    w.size(summary.logical_bytes)?;
    match summary.barrier {
        None => w.byte(0)?,
        Some(barrier) => {
            w.byte(match barrier.reason {
                HistoryBarrierReason::OverBudget => 1,
                HistoryBarrierReason::ExternalChange => 2,
            })?;
            w.put(&barrier.revision.bridge_v1_bytes())?;
        }
    }
    match summary.evicted_through {
        None => w.byte(0)?,
        Some(revision) => {
            w.byte(1)?;
            w.put(&revision.bridge_v1_bytes())?;
        }
    }
    w.byte(u8::from(summary.typing_active))?;
    let top = |w: &mut Writer, top: Option<HistoryGroupInfo>| -> WriteResult<()> {
        match top {
            None => w.byte(0),
            Some(group) => {
                if group.transactions == 0
                    || group.logical_bytes == 0
                    || group.logical_bytes > summary.logical_bytes
                    || u64::from_le_bytes(group.first_revision.bridge_v1_bytes())
                        > u64::from_le_bytes(group.last_revision.bridge_v1_bytes())
                    || u64::from_le_bytes(group.last_revision.bridge_v1_bytes())
                        > u64::from_le_bytes(next.bridge_v1_bytes())
                {
                    return Err(invalid);
                }
                w.byte(1)?;
                w.put(&group.first_revision.bridge_v1_bytes())?;
                w.put(&group.last_revision.bridge_v1_bytes())?;
                w.size(group.transactions)?;
                w.size(group.logical_bytes)
            }
        }
    };
    top(&mut w, receipt.undo_top)?;
    top(&mut w, receipt.redo_top)?;
    if let Some((effect, mapping)) = restored {
        w.size(effect.transaction_count())?;
        w.size(effect.record_count())?;
        w.byte(u8::from(effect.root_touched()))?;
        selection(&mut w, mapping)?;
    }
    // The capacity was reserved before authority entry. The bounded
    // writer checked every append; actual written length, not capacity,
    // is the exact completed extent. No resize or scratch allocation.
    let extent = u16::try_from(w.len).map_err(|_| invalid)?;
    w.bytes.as_mut().ok_or(invalid)?[6..8].copy_from_slice(&extent.to_le_bytes());
    w.maximum = w.len;
    w.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dispatch::{execute_dispatch, projection_budget_for};
    use solace_codec::decode::{DecodedEnvelope, decode_snapshot};
    use solace_core::projection_budget::ProjectedTransactionSession;
    const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/a.json");
    const MIX: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/mixed-command.bin");

    #[test]
    fn checked_measure_inclusive_and_inconsistent_output_not_a_quota() {
        let DecodedEnvelope::Editable(d) = decode_snapshot(A).unwrap() else {
            panic!("known fixture")
        };
        let snapshot = d.into_snapshot();
        let mut s = ProjectedTransactionSession::new(
            snapshot.clone(),
            projection_budget_for(&snapshot).unwrap(),
        )
        .unwrap();
        let context = s.context();
        let changed = execute_dispatch(&mut s, context, 1, MIX).unwrap();
        let measured = encode_with_maximum(&changed, 1, 447).unwrap();
        assert_eq!(measured.len(), 447);
        assert_eq!(
            encode_with_maximum(&changed, 1, 446),
            Err(CompactEncodeError::DeltaLimit)
        );
        let mut output = Writer::output(1).unwrap();
        assert_eq!(
            output.put(&[0, 1]),
            Err(CompactEncodeError::InconsistentOutcome)
        );
    }
}
