//! Staged formatting of one exact, immutable rich-text value (CORE-013).
//!
//! Mark edits only apply to a nonempty half-open interval on one text
//! block. Offsets are canonical UTF-8 bytes at the pinned Unicode-17
//! extended grapheme boundaries. No text normalization, cursor/typing
//! formatting, identity or host input conversion, transaction admission,
//! revision, history, or portable wire encoding is implemented here.

use crate::{
    rich_text::{Mark, MarkSpan, RichText, RichTextError},
    text_offsets::{OffsetError, OffsetUnit, TextOffset, TextOffsets},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkEditAction {
    Apply,
    Remove,
}

/// Bounded internal reasons, not a public diagnostic wire schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkEditError {
    UnknownMark,
    EmptyRange,
    ReversedRange,
    Offset(OffsetError),
    Formatting(RichTextError),
}

fn resolve_byte(offsets: &TextOffsets<'_>, value: i64) -> Result<usize, MarkEditError> {
    let boundary = offsets
        .resolve(TextOffset::new(OffsetUnit::Utf8Byte, value))
        .map_err(MarkEditError::Offset)?;
    usize::try_from(boundary.utf8_byte())
        .map_err(|_| MarkEditError::Offset(OffsetError::OffsetOverflow))
}

/// Return a fully checked staged candidate without changing the original.
/// Apply unions the chosen mark into the requested interval; remove
/// subtracts that interval only from the chosen mark. Other mark kinds,
/// unselected coverage and exact text survive. Reapplying an existing mark
/// or removing an absent one has the same semantic value, but the range is
/// still validated, never silently clamped or accepted as a no-op.
pub fn edit_mark(
    original: &RichText,
    start_byte: i64,
    end_byte: i64,
    mark: Mark,
    action: MarkEditAction,
) -> Result<RichText, MarkEditError> {
    if start_byte > end_byte {
        return Err(MarkEditError::ReversedRange);
    }
    if start_byte == end_byte {
        return Err(MarkEditError::EmptyRange);
    }
    let text = original.text();
    let (start, end) = {
        let offsets = TextOffsets::try_new(text).map_err(MarkEditError::Offset)?;
        // Validate both exact boundaries and the block budget before
        // materializing any text or per-mark candidate spans.
        (
            resolve_byte(&offsets, start_byte)?,
            resolve_byte(&offsets, end_byte)?,
        )
    };

    // Expand existing *canonical* runs only, into at most two known mark
    // spans per run plus bounded clipping/one application. Never create
    // per-byte formatting state, silently alter another kind, or invent
    // ordering from host style wrappers. CORE-010 admits and normalizes the
    // resulting complete set, including splitting/coalescing equal sets.
    let mut spans = Vec::new();
    for run in original.runs() {
        for kind in run.marks().iter() {
            let left = run.start_byte();
            let right = run.end_byte();
            if action == MarkEditAction::Remove && kind == mark && left < end && right > start {
                if left < start {
                    spans.push(MarkSpan::new(left, start, kind));
                }
                if right > end {
                    spans.push(MarkSpan::new(end, right, kind));
                }
            } else {
                spans.push(MarkSpan::new(left, right, kind));
            }
        }
    }
    if action == MarkEditAction::Apply {
        spans.push(MarkSpan::new(start, end, mark));
    }
    RichText::try_new(text.to_owned(), spans).map_err(MarkEditError::Formatting)
}

/// Narrow adapter for the reviewed attribute-free mark discriminators.
/// Unknown spelling (including aliases and case variations) is refused
/// before stage construction. This is not a host/portable JSON decoder.
pub fn edit_mark_by_discriminator(
    original: &RichText,
    start_byte: i64,
    end_byte: i64,
    discriminator: &str,
    action: MarkEditAction,
) -> Result<RichText, MarkEditError> {
    edit_mark(
        original,
        start_byte,
        end_byte,
        checked_mark(discriminator)?,
        action,
    )
}

pub(crate) fn checked_mark(discriminator: &str) -> Result<Mark, MarkEditError> {
    match discriminator {
        "bold" => Ok(Mark::Bold),
        "emphasis" => Ok(Mark::Emphasis),
        _ => Err(MarkEditError::UnknownMark),
    }
}
