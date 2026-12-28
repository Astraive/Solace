//! Checked immutable single-block UTF-8 text splices (CORE-012).
//!
//! This is the local staged text result, not document transaction admission:
//! no identity/authority/revision, cross-block changes, history or host IME.
//! Canonical range validation uses CORE-011's exact Unicode-17 boundaries.
//!
//! Surviving scalars retain marks. Nonempty replacements inherit only marks
//! continuously covering the entire removed interval. Insertions inherit marks
//! strictly spanning the insertion point (on both sides, even across otherwise
//! unequal mark sets), not one-sided marks at a formatting/block edge. An exact
//! equal-text replacement preserves the previous rich-text value. Deletions
//! retain only surviving content. Active typing formatting is a separate
//! explicit intent, not inferred by this primitive.
//!
//! After a splice, previous scalar fragments can lie inside a newly merged
//! extended grapheme. Union the surviving/inherited mark intervals over each
//! intersected indivisible resulting grapheme, not over surrounding unrelated
//! graphemes. This is explicit mapping of admitted formatting, never rounding
//! an invalid caller range. Then re-normalize the final runs through CORE-010.

use crate::{
    model::MAX_BLOCK_TEXT_BYTES,
    rich_text::{Mark, MarkRun, MarkSpan, RichText, RichTextError},
    text_offsets::{OffsetError, OffsetUnit, TextOffset, TextOffsets},
};
use unicode_segmentation::UnicodeSegmentation;

/// Bounded internal reasons (no caller text or live document state). The
/// later portable diagnostic slice maps these to the reviewed stable classes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextEditError {
    NonTextTarget,
    ReversedRange,
    Offset(OffsetError),
    BlockTextBytesExceeded,
    ComputedOffsetInvalid,
    Formatting(RichTextError),
}

fn local_offset_error(error: OffsetError) -> TextEditError {
    match error {
        OffsetError::BlockTextBytesExceeded => TextEditError::BlockTextBytesExceeded,
        other => TextEditError::Offset(other),
    }
}

fn as_byte(table: &TextOffsets<'_>, value: i64) -> Result<usize, TextEditError> {
    let boundary = table
        .resolve(TextOffset::new(OffsetUnit::Utf8Byte, value))
        .map_err(local_offset_error)?;
    usize::try_from(boundary.utf8_byte()).map_err(|_| TextEditError::ComputedOffsetInvalid)
}

/// Return a complete admitted candidate without altering the original rich
/// text. Inputs are canonical UTF-8 byte coordinates on this exact value;
/// reversed, out-of-range, scalar-interior and grapheme-interior endpoints
/// are refused, including would-be no-ops. A valid Rust string preserves exact
/// scalars without normalization. Check the projected block byte/coordinate
/// extent before allocating replacement output.
pub fn replace_rich_text(
    original: &RichText,
    start_byte: i64,
    end_byte: i64,
    replacement: &str,
) -> Result<RichText, TextEditError> {
    replace_rich_text_preflight(original, start_byte, end_byte, replacement, |_| Ok(()))
}

/// Reuse exact local offset and block quota validation, allowing only an
/// additional caller-owned prospective document byte preflight before
/// allocating the replacement. The check is not a reusable edit token.
pub(crate) fn replace_rich_text_preflight<E>(
    original: &RichText,
    start_byte: i64,
    end_byte: i64,
    replacement: &str,
    check_projected_len: impl FnOnce(usize) -> Result<(), E>,
) -> Result<RichText, E>
where
    E: From<TextEditError>,
{
    if start_byte > end_byte {
        return Err(TextEditError::ReversedRange.into());
    }
    let old = original.text();
    let (start, end) = {
        let offsets = TextOffsets::try_new(old).map_err(local_offset_error)?;
        // Release this bounded old-text table before allocating result text
        // and its resegmentation/formatting tables.
        (as_byte(&offsets, start_byte)?, as_byte(&offsets, end_byte)?)
    };
    let removed = end
        .checked_sub(start)
        .ok_or(TextEditError::ComputedOffsetInvalid)?;
    let new_len = old
        .len()
        .checked_sub(removed)
        .and_then(|size| size.checked_add(replacement.len()))
        .ok_or(TextEditError::BlockTextBytesExceeded)?;
    if new_len > MAX_BLOCK_TEXT_BYTES {
        return Err(TextEditError::BlockTextBytesExceeded.into());
    }
    let inserted_end = start
        .checked_add(replacement.len())
        .filter(|&offset| offset <= new_len)
        .ok_or(TextEditError::ComputedOffsetInvalid)?;
    let old_range = old
        .get(start..end)
        .ok_or(TextEditError::ComputedOffsetInvalid)?;
    // The transaction-level resource preflight is before candidate text
    // allocation, but after the exact source ranges and local byte quota.
    check_projected_len(new_len)?;
    if old_range == replacement {
        return Ok(original.clone());
    }

    // Both old splice endpoints and the resulting byte budget are established.
    // No partially modified block or invalid projection leaves this function.
    let mut text = String::with_capacity(new_len);
    text.push_str(&old[..start]);
    text.push_str(replacement);
    text.push_str(&old[end..]);
    let projected = project_marks(original.runs(), start, end, inserted_end, new_len)?;
    let spans = align_to_resulting_graphemes(&text, projected)?;
    RichText::try_new(text, spans)
        .map_err(TextEditError::Formatting)
        .map_err(E::from)
}

fn inherits(runs: &[MarkRun], start: usize, end: usize, mark: Mark) -> bool {
    if start == end {
        // Strict interior of one logical mark, not strict interior of one
        // normalized set: neighboring runs can share this mark.
        let left = runs
            .iter()
            .any(|r| r.marks().contains(mark) && r.start_byte() < start && r.end_byte() >= start);
        let right = runs
            .iter()
            .any(|r| r.marks().contains(mark) && r.start_byte() <= start && r.end_byte() > start);
        return left && right;
    }

    let mut covered = start;
    for run in runs {
        if run.end_byte() <= covered {
            continue;
        }
        if run.start_byte() > covered || !run.marks().contains(mark) {
            return false;
        }
        covered = run.end_byte();
        if covered >= end {
            return true;
        }
    }
    false
}

fn shift_suffix(
    position: usize,
    removed_end: usize,
    inserted_end: usize,
    new_len: usize,
) -> Result<usize, TextEditError> {
    position
        .checked_sub(removed_end)
        .and_then(|offset| inserted_end.checked_add(offset))
        .filter(|&offset| offset <= new_len)
        .ok_or(TextEditError::ComputedOffsetInvalid)
}

fn project_marks(
    runs: &[MarkRun],
    start: usize,
    end: usize,
    inserted_end: usize,
    new_len: usize,
) -> Result<Vec<MarkSpan>, TextEditError> {
    let mut projected = Vec::new();
    for run in runs {
        let left_end = run.end_byte().min(start);
        if run.start_byte() < left_end {
            projected.extend(
                run.marks()
                    .iter()
                    .map(|mark| MarkSpan::new(run.start_byte(), left_end, mark)),
            );
        }
        let right_start = run.start_byte().max(end);
        if right_start < run.end_byte() {
            let from = shift_suffix(right_start, end, inserted_end, new_len)?;
            let to = shift_suffix(run.end_byte(), end, inserted_end, new_len)?;
            projected.extend(run.marks().iter().map(|mark| MarkSpan::new(from, to, mark)));
        }
    }
    if start < inserted_end {
        for mark in [Mark::Bold, Mark::Emphasis] {
            if inherits(runs, start, end, mark) {
                projected.push(MarkSpan::new(start, inserted_end, mark));
            }
        }
    }
    Ok(projected)
}

// Internal result-span alignment shared with checked sibling join: both
// owners first bound exact resulting UTF-8 and project existing scalar
// mark coverage, then align only to actual intersecting Unicode-17 clusters.
pub(crate) fn align_to_resulting_graphemes(
    text: &str,
    projected: Vec<MarkSpan>,
) -> Result<Vec<MarkSpan>, TextEditError> {
    if projected.is_empty() {
        return Ok(projected);
    }
    // At most one boundary per byte plus end; the checked per-block quota
    // bounds this table. One segmentation pass and binary search per interval,
    // not repeated segmentation per mark. Existing normalized runs bound
    // projection size; no duplicate application expansion by scalar count.
    let boundaries: Vec<_> = text
        .grapheme_indices(true)
        .map(|(start, _)| start)
        .chain(std::iter::once(text.len()))
        .collect();
    projected
        .into_iter()
        .map(|span| {
            if span.start_byte() >= span.end_byte()
                || span.end_byte() > text.len()
                || !text.is_char_boundary(span.start_byte())
                || !text.is_char_boundary(span.end_byte())
            {
                return Err(TextEditError::ComputedOffsetInvalid);
            }
            let start = boundaries
                .partition_point(|&position| position <= span.start_byte())
                .checked_sub(1)
                .and_then(|i| boundaries.get(i).copied())
                .ok_or(TextEditError::ComputedOffsetInvalid)?;
            let end = boundaries
                .get(boundaries.partition_point(|&position| position < span.end_byte()))
                .copied()
                .ok_or(TextEditError::ComputedOffsetInvalid)?;
            Ok(MarkSpan::new(start, end, span.mark()))
        })
        .collect()
}
