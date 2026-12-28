//! Compact ordered semantic changes from one actual accepted transition.
//!
//! A record describes already-admitted local effects, not a command replay.
//! Borrow metadata and input text from the same immutable transition, retain
//! only operation-local supplemental payload; no emitted document snapshot,
//! renderer tree, network receipt, undo step or generic subscriber cursor.
//! Caller-specific selection lives in the actual CORE021 dispatch result.
use crate::{
    Revision,
    block_schema::PropertyValue,
    block_store::Parent,
    model::{Block, BlockId, MAX_BLOCK_TEXT_BYTES},
    rich_text::{Mark, RichText},
    transaction_error::StageFailure,
    transactions::{AppliedOperation, CommittedTransition, OperationEffect, TransactionContext},
};
use std::{collections::HashSet, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
pub(crate) mod fixture_trace;

#[derive(Clone, Copy)]
pub(crate) enum TracePhase {
    Stage,
    Emitter,
    HistoryCapture,
    HistoryReplay,
}

#[inline]
pub(crate) fn trace_scope<T>(phase: TracePhase, f: impl FnOnce() -> T) -> T {
    #[cfg(test)]
    {
        fixture_trace::phase(phase, f)
    }
    #[cfg(not(test))]
    {
        let _ = phase;
        f()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkPatchRun {
    pub range: Range<usize>,
    pub marks: Vec<Mark>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkAdjustment {
    pub region: Range<usize>,
    pub runs: Vec<MarkPatchRun>,
}
/// Actual accepted CORE005 semantic records (not executable new edits).
/// Split and Join are atomic compounds of trim+insert and splice+delete,
/// respectively, with explicit reviewed identity relationship metadata.
/// Their selection consequences come only from CORE021.
pub enum ChangeRecord<'a> {
    Insert {
        block: &'a Block,
        parent: &'a Parent,
        index: usize,
    },
    Move {
        id: &'a BlockId,
        old_parent: &'a Parent,
        old_index: usize,
        new_parent: &'a Parent,
        new_index: usize,
    },
    Delete {
        root_id: &'a BlockId,
        parent: &'a Parent,
        index: usize,
        removed_preorder: &'a [BlockId],
    },
    TextSplice {
        id: &'a BlockId,
        start_byte: usize,
        end_byte: usize,
        inserted_text: &'a str,
        mark_adjustments: &'a [MarkAdjustment],
    },
    MarkRuns {
        id: &'a BlockId,
        adjustment: &'a MarkAdjustment,
    },
    Properties {
        id: &'a BlockId,
        entries: &'a [(String, PropertyValue)],
    },
    Split {
        first_id: &'a BlockId,
        second_id: &'a BlockId,
        parent: &'a Parent,
        second_index: usize,
        split_byte: usize,
        trim_end_byte: usize,
        first_adjustments: &'a [MarkAdjustment],
        second: &'a Block,
    },
    Join {
        left: &'a BlockId,
        right: &'a BlockId,
        survivor: &'a BlockId,
        parent: &'a Parent,
        survivor_index: usize,
        old_left_byte_extent: usize,
        removed: &'a BlockId,
        removed_index: usize,
        start_byte: usize,
        end_byte: usize,
        inserted_text: &'a str,
        mark_adjustments: &'a [MarkAdjustment],
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeContinuityError {
    WrongScope,
    WrongBase,
    ImpossibleSuccessor,
}

/// An accepted specialized transition may lack a reviewed compact mapping.
/// Such a consumer must resnapshot, never install an empty fake successor.
/// All ordinary CORE022 transitions below have a complete projection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeSetUnavailable {
    SpecializedMappingRequiresResnapshot,
}
#[derive(Clone, Copy)]
pub struct ChangeSetView<'a> {
    transition: &'a CommittedTransition,
    summary: &'a CompactSummary,
}
impl<'a> ChangeSetView<'a> {
    /// Only constructed from a complete ordinary journal.
    pub(crate) fn new(transition: &'a CommittedTransition, summary: &'a CompactSummary) -> Self {
        Self {
            transition,
            summary,
        }
    }
    pub fn context(&self) -> &'a TransactionContext {
        self.transition.context()
    }
    pub fn base_revision(&self) -> Revision {
        self.transition.base_revision()
    }
    pub fn revision(&self) -> Revision {
        self.transition.revision()
    }
    pub fn records(self) -> impl Iterator<Item = ChangeRecord<'a>> {
        self.transition.effects().iter().map(|effect| {
            project(effect).unwrap_or_else(|_| panic!("validated committed compact effect"))
        })
    }
    pub fn affected_block_ids(&self) -> &'a [BlockId] {
        &self.summary.affected
    }
    pub fn root_list_changed(&self) -> bool {
        self.summary.root_changed
    }
    /// Check exact held document/lineage/schema/profile/base and successor.
    /// This alone never changes a consumer view or proves all staged replay
    /// preconditions. On refusal or replay mismatch mark the held view stale;
    /// obtain a separate authoritative snapshot before any new adoption.
    pub fn check_continuity(&self, held: &TransactionContext) -> Result<(), ChangeContinuityError> {
        let source = self.context();
        if !held.same_lineage(source)
            || held.document_id != source.document_id
            || held.schema_identity != source.schema_identity
            || held.validation_profile != source.validation_profile
        {
            return Err(ChangeContinuityError::WrongScope);
        }
        if held.base_revision != self.base_revision() {
            return Err(ChangeContinuityError::WrongBase);
        }
        if self.base_revision().checked_next() != Some(self.revision()) {
            return Err(ChangeContinuityError::ImpossibleSuccessor);
        }
        Ok(())
    }
}

// Additional owned data produced immediately from exact staged effects. The
// ordinary input text, IDs and structural metadata remain owned by the
// existing OperationEffect; borrowed records below do not duplicate these.
pub(crate) enum Supplement {
    None,
    Inserted(Block),
    Text(Vec<MarkAdjustment>),
    Mark(MarkAdjustment),
    Split(SplitPatch),
    Join(JoinPatch),
}
pub(crate) struct SplitPatch {
    pub(crate) trim_end_byte: usize,
    pub(crate) first_adjustments: Vec<MarkAdjustment>,
    pub(crate) second: Block,
}
pub(crate) struct JoinPatch {
    pub(crate) removed_index: usize,
    pub(crate) at: usize,
    pub(crate) inserted_text: String,
    pub(crate) mark_adjustments: Vec<MarkAdjustment>,
}
fn byte(value: i64) -> Result<usize, StageFailure> {
    usize::try_from(value).map_err(|_| StageFailure::inconsistent())
}
fn project(applied: &AppliedOperation) -> Result<ChangeRecord<'_>, StageFailure> {
    Ok(match (&applied.effect, &applied.supplement) {
        (OperationEffect::Insert { id, parent, index }, Supplement::Inserted(block))
            if block.id() == id && block.child_ids().is_empty() =>
        {
            ChangeRecord::Insert {
                block,
                parent,
                index: *index,
            }
        }
        (
            OperationEffect::Move {
                id,
                source_parent,
                source_index,
                destination_parent,
                destination_index,
            },
            Supplement::None,
        ) => ChangeRecord::Move {
            id,
            old_parent: source_parent,
            old_index: *source_index,
            new_parent: destination_parent,
            new_index: *destination_index,
        },
        (
            OperationEffect::Delete {
                parent,
                index,
                removed,
            },
            Supplement::None,
        ) => ChangeRecord::Delete {
            root_id: removed.first().ok_or_else(StageFailure::inconsistent)?,
            parent,
            index: *index,
            removed_preorder: removed,
        },
        (
            OperationEffect::TextSplice {
                id,
                start_byte,
                end_byte,
                inserted_text,
            },
            Supplement::Text(adjustments),
        ) => ChangeRecord::TextSplice {
            id,
            start_byte: byte(*start_byte)?,
            end_byte: byte(*end_byte)?,
            inserted_text,
            mark_adjustments: adjustments,
        },
        (
            OperationEffect::Mark {
                id,
                start_byte,
                end_byte,
                ..
            },
            Supplement::Mark(adjustment),
        ) if adjustment.region == (byte(*start_byte)?..byte(*end_byte)?) => {
            ChangeRecord::MarkRuns { id, adjustment }
        }
        (OperationEffect::Properties { id, entries }, Supplement::None) => {
            ChangeRecord::Properties { id, entries }
        }
        (
            OperationEffect::Split {
                first_id,
                second_id,
                parent,
                second_index,
                split_byte,
            },
            Supplement::Split(p),
        ) if p.second.id() == second_id => ChangeRecord::Split {
            first_id,
            second_id,
            parent,
            second_index: *second_index,
            split_byte: *split_byte as usize,
            trim_end_byte: p.trim_end_byte,
            first_adjustments: &p.first_adjustments,
            second: &p.second,
        },
        (
            OperationEffect::Join {
                left,
                right,
                survivor,
                parent,
                survivor_index,
                old_left_byte_extent,
                removed,
            },
            Supplement::Join(p),
        ) if (survivor == left
            && removed == right
            && survivor_index.checked_add(1) == Some(p.removed_index)
            && p.at == *old_left_byte_extent as usize)
            || (survivor == right
                && removed == left
                && p.removed_index == *survivor_index
                && p.at == 0) =>
        {
            ChangeRecord::Join {
                left,
                right,
                survivor,
                parent,
                survivor_index: *survivor_index,
                old_left_byte_extent: *old_left_byte_extent as usize,
                removed,
                removed_index: p.removed_index,
                start_byte: p.at,
                end_byte: p.at,
                inserted_text: &p.inserted_text,
                mark_adjustments: &p.mark_adjustments,
            }
        }
        _ => return Err(StageFailure::inconsistent()),
    })
}

pub(crate) struct CompactSummary {
    pub(crate) affected: Vec<BlockId>,
    pub(crate) root_changed: bool,
}
impl CompactSummary {
    pub(crate) fn from_effects(effects: &[AppliedOperation]) -> Result<Self, StageFailure> {
        let mut result = Self {
            affected: vec![],
            root_changed: false,
        };
        let mut seen = HashSet::new();
        // HashSet is used only for membership, never iteration order.
        // Transient membership borrows actual stable IDs rather than owning
        // duplicate copies in addition to the retained ordered result.
        fn add<'a>(seen: &mut HashSet<&'a BlockId>, affected: &mut Vec<BlockId>, id: &'a BlockId) {
            if seen.insert(id) {
                affected.push(id.clone());
            }
        }
        for effect in effects {
            match project(effect)? {
                ChangeRecord::Insert { block, parent, .. } => {
                    add(&mut seen, &mut result.affected, block.id());
                    if let Parent::Block(id) = parent {
                        add(&mut seen, &mut result.affected, id)
                    } else {
                        result.root_changed = true;
                    }
                }
                ChangeRecord::Move {
                    id,
                    old_parent,
                    new_parent,
                    ..
                } => {
                    add(&mut seen, &mut result.affected, id);
                    for p in [old_parent, new_parent] {
                        if let Parent::Block(id) = p {
                            add(&mut seen, &mut result.affected, id)
                        } else {
                            result.root_changed = true;
                        }
                    }
                }
                ChangeRecord::Delete {
                    parent,
                    removed_preorder,
                    ..
                } => {
                    for id in removed_preorder {
                        add(&mut seen, &mut result.affected, id)
                    }
                    if let Parent::Block(id) = parent {
                        add(&mut seen, &mut result.affected, id)
                    } else {
                        result.root_changed = true;
                    }
                }
                ChangeRecord::TextSplice { id, .. }
                | ChangeRecord::MarkRuns { id, .. }
                | ChangeRecord::Properties { id, .. } => add(&mut seen, &mut result.affected, id),
                ChangeRecord::Split {
                    first_id,
                    second_id,
                    parent,
                    ..
                } => {
                    add(&mut seen, &mut result.affected, first_id);
                    add(&mut seen, &mut result.affected, second_id);
                    if let Parent::Block(id) = parent {
                        add(&mut seen, &mut result.affected, id)
                    } else {
                        result.root_changed = true;
                    }
                }
                ChangeRecord::Join {
                    survivor,
                    removed,
                    parent,
                    ..
                } => {
                    add(&mut seen, &mut result.affected, survivor);
                    add(&mut seen, &mut result.affected, removed);
                    if let Parent::Block(id) = parent {
                        add(&mut seen, &mut result.affected, id)
                    } else {
                        result.root_changed = true;
                    }
                }
            }
        }
        #[cfg(test)]
        fixture_trace::accepted_projection(effects, &result);
        Ok(result)
    }
}

// Mechanical surviving scalar formatting, not CORE012 edit inheritance.
// Intermediate mark endpoints may cut new EGCs; only final authoritative
// adjustments are emitted. Local source/admitted result text is borrowed.
fn push_run(runs: &mut Vec<MarkPatchRun>, range: Range<usize>, marks: &[Mark]) {
    if range.is_empty() {
        return;
    }
    if let Some(last) = runs
        .last_mut()
        .filter(|p| p.range.end == range.start && p.marks == marks)
    {
        last.range.end = range.end;
    } else {
        runs.push(MarkPatchRun {
            range,
            marks: marks.to_vec(),
        });
    }
}
fn projected_runs(value: &RichText) -> Vec<MarkPatchRun> {
    value
        .runs()
        .iter()
        .map(|r| MarkPatchRun {
            range: r.start_byte()..r.end_byte(),
            marks: r.marks().iter().collect(),
        })
        .collect()
}
fn covering(runs: &[MarkPatchRun], cursor: &mut usize, region: Range<usize>) -> Vec<MarkPatchRun> {
    let mut out = vec![];
    let mut at = region.start;
    while *cursor < runs.len() && runs[*cursor].range.end <= region.start {
        *cursor += 1;
    }
    let mut i = *cursor;
    while let Some(r) = runs.get(i).filter(|r| r.range.start < region.end) {
        let start = r.range.start.max(region.start);
        let end = r.range.end.min(region.end);
        if at < start {
            push_run(&mut out, at..start, &[]);
        }
        push_run(&mut out, start..end, &r.marks);
        at = end;
        if r.range.end <= region.end {
            i += 1;
        } else {
            break;
        }
    }
    *cursor = i;
    if at < region.end {
        push_run(&mut out, at..region.end, &[])
    }
    out
}
fn mark_at<'a>(runs: &'a [MarkPatchRun], cursor: &mut usize, at: usize) -> &'a [Mark] {
    while *cursor < runs.len() && runs[*cursor].range.end <= at {
        *cursor += 1;
    }
    runs.get(*cursor)
        .filter(|r| r.range.contains(&at))
        .map_or(&[], |r| r.marks.as_slice())
}
pub(crate) fn splice_adjustments(
    before: &RichText,
    after: &RichText,
    range: Range<usize>,
    inserted: &str,
) -> Result<Vec<MarkAdjustment>, StageFailure> {
    let a = range.start;
    let b = range.end;
    let fault = StageFailure::inconsistent;
    let remaining = before
        .text()
        .len()
        .checked_sub(b.checked_sub(a).ok_or_else(fault)?)
        .ok_or_else(fault)?;
    let len = remaining
        .checked_add(inserted.len())
        .filter(|&n| n <= MAX_BLOCK_TEXT_BYTES)
        .ok_or_else(fault)?;
    let inserted_end = a
        .checked_add(inserted.len())
        .filter(|&n| n <= len)
        .ok_or_else(fault)?;
    if after.text().len() != len
        || before.text().get(..a) != after.text().get(..a)
        || before.text().get(b..) != after.text().get(inserted_end..)
        || before.text().get(a..b).is_none()
        || after.text().get(a..inserted_end) != Some(inserted)
    {
        return Err(fault());
    }
    let mut mechanical = vec![];
    for r in before.runs() {
        let marks: Vec<_> = r.marks().iter().collect();
        push_run(&mut mechanical, r.start_byte()..r.end_byte().min(a), &marks);
        let suffix = r.start_byte().max(b);
        if suffix < r.end_byte() {
            let start = inserted_end.checked_add(suffix - b).ok_or_else(fault)?;
            let end = inserted_end
                .checked_add(r.end_byte() - b)
                .filter(|&n| n <= len)
                .ok_or_else(fault)?;
            push_run(&mut mechanical, start..end, &marks);
        }
    }
    let actual = projected_runs(after);
    let mut points = vec![0, len];
    for r in mechanical.iter().chain(&actual) {
        points.extend([r.range.start, r.range.end]);
    }
    points.sort_unstable();
    points.dedup();
    let (mut l, mut r) = (0, 0);
    let mut mismatches = vec![];
    for p in points.windows(2) {
        if mark_at(&mechanical, &mut l, p[0]) != mark_at(&actual, &mut r, p[0]) {
            mismatches.push(p[0]..p[1]);
        }
    }
    if mismatches.is_empty() {
        return Ok(vec![]);
    }
    // Expand to exact resulting EGCs only where mechanical coverage differs.
    let boundaries: Vec<_> = after
        .text()
        .grapheme_indices(true)
        .map(|(b, _)| b)
        .chain(std::iter::once(len))
        .collect();
    let mut merged: Vec<Range<usize>> = vec![];
    for mismatch in mismatches {
        let start = match boundaries.binary_search(&mismatch.start) {
            Ok(i) => boundaries[i],
            Err(i) => boundaries[i - 1],
        };
        let end = match boundaries.binary_search(&mismatch.end) {
            Ok(i) | Err(i) => boundaries[i],
        };
        if let Some(last) = merged.last_mut().filter(|last| last.end >= start) {
            last.end = last.end.max(end);
        } else {
            merged.push(start..end);
        }
    }
    let mut cursor = 0;
    Ok(merged
        .into_iter()
        .map(|region| MarkAdjustment {
            runs: covering(&actual, &mut cursor, region.clone()),
            region,
        })
        .collect())
}
pub(crate) fn actual_mark_region(
    after: &RichText,
    region: Range<usize>,
) -> Result<MarkAdjustment, StageFailure> {
    if region.is_empty() || after.text().get(region.clone()).is_none() {
        return Err(StageFailure::inconsistent());
    }
    let actual = projected_runs(after);
    Ok(MarkAdjustment {
        runs: covering(&actual, &mut 0, region.clone()),
        region,
    })
}
pub(crate) fn capture_split(
    before: &RichText,
    first: &Block,
    second: &Block,
) -> Result<Supplement, StageFailure> {
    let new = first.rich_text().ok_or_else(StageFailure::inconsistent)?;
    let end = before.text().len();
    let a = new.text().len();
    if before.text().get(a..) != second.text() || second.rich_text().is_none() {
        return Err(StageFailure::inconsistent());
    }
    let first_adjustments = splice_adjustments(before, new, a..end, "")?;
    Ok(Supplement::Split(SplitPatch {
        trim_end_byte: end,
        first_adjustments,
        second: trace_scope(TracePhase::Emitter, || second.clone()),
    }))
}
pub(crate) fn capture_join(
    prior: &Block,
    removed: &Block,
    removed_index: usize,
    after: &Block,
    survives_left: bool,
) -> Result<Supplement, StageFailure> {
    let old = prior.rich_text().ok_or_else(StageFailure::inconsistent)?;
    let new = after.rich_text().ok_or_else(StageFailure::inconsistent)?;
    let inserted_text = removed
        .text()
        .ok_or_else(StageFailure::inconsistent)?
        .to_owned();
    #[cfg(test)]
    fixture_trace::join_owned_text(inserted_text.len());
    let at = if survives_left { old.text().len() } else { 0 };
    let mark_adjustments = splice_adjustments(old, new, at..at, &inserted_text)?;
    Ok(Supplement::Join(JoinPatch {
        removed_index,
        at,
        inserted_text,
        mark_adjustments,
    }))
}

#[cfg(test)]
mod mark_oracle {
    use super::*;
    use crate::{
        rich_text::{
            Mark::{Bold, Emphasis},
            MarkSpan,
        },
        text_edits::replace_rich_text,
    };

    #[test]
    fn independent_scalar_coverage_matches_actual_local_projection() {
        let mut cases = 0usize;
        // Original ASCII and Unicode seams; enumerate independent per-cluster
        // mark masks and every legal range for smaller inputs. No mutation
        // replay policy in the oracle: actual #92 result is the authority.
        for text in ["abcd", "Aé👩‍💻אבZ", "\rX\n", "👩X\u{200d}💻", "🇮X🇳🇺🇸"]
        {
            let points: Vec<_> = text
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .chain(std::iter::once(text.len()))
                .collect();
            let gaps = points.len() - 1;
            // Limit masks in fixture build but vary first/last and disjoint
            // marks via deterministic stride across all possible masks.
            let max = 1u64 << (gaps.min(6) * 2);
            for mask in (0..max).step_by((max / 96).max(1) as usize) {
                let mut spans = vec![];
                for (i, p) in points.windows(2).enumerate() {
                    for (bit, mark) in [(0, Bold), (1, Emphasis)] {
                        if ((mask >> (i * 2 + bit)) & 1) != 0 {
                            spans.push(MarkSpan::new(p[0], p[1], mark));
                        }
                    }
                }
                let old = RichText::try_new(text.into(), spans).unwrap();
                for (i, &a) in points.iter().enumerate() {
                    for &b in &points[i..] {
                        for inserted in ["", "!", "́", "\u{200d}", "🇨"] {
                            let actual =
                                replace_rich_text(&old, a as i64, b as i64, inserted).unwrap();
                            let patch = splice_adjustments(&old, &actual, a..b, inserted)
                                .unwrap_or_else(|_| panic!("invalid compact witness"));
                            let mut baseline = vec![vec![]; actual.text().len()];
                            for run in old.runs() {
                                for ob in run.start_byte()..run.end_byte() {
                                    if ob < a {
                                        baseline[ob] = run.marks().iter().collect();
                                    } else if ob >= b {
                                        baseline[a + inserted.len() + ob - b] =
                                            run.marks().iter().collect();
                                    }
                                }
                            }
                            let mut expected = vec![vec![]; actual.text().len()];
                            for r in actual.runs() {
                                for set in &mut expected[r.start_byte()..r.end_byte()] {
                                    *set = r.marks().iter().collect();
                                }
                            }
                            for (start, g) in actual.text().grapheme_indices(true) {
                                let end = start + g.len();
                                assert_eq!(
                                    patch
                                        .iter()
                                        .any(|r| r.region.start <= start && r.region.end >= end),
                                    baseline[start..end] != expected[start..end]
                                );
                            }
                            // Apply only the emitted authoritative coverage to
                            // the mechanical baseline, explicit empty runs
                            // replace prior covered marks. Complete exact match.
                            for adjust in &patch {
                                let mut pos = adjust.region.start;
                                for run in &adjust.runs {
                                    assert_eq!(run.range.start, pos);
                                    assert!(!run.range.is_empty());
                                    for set in &mut baseline[run.range.clone()] {
                                        *set = run.marks.clone();
                                    }
                                    pos = run.range.end;
                                }
                                assert_eq!(pos, adjust.region.end);
                            }
                            assert_eq!(baseline, expected);
                            cases += 1;
                        }
                    }
                }
            }
        }
        assert!(cases > 10_000);
        eprintln!("actual localized projection independent scalar/EGC oracle: {cases} cases");
    }
}
