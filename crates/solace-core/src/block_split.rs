//! Checked split of exact rich text, followed by a structural stage operation.
//!
//! A split preserves the original scalar sequence across two new local values.
//! It clips existing normalized marks at an admitted Unicode-17 grapheme
//! boundary and shifts the second part's byte coordinates. It is not typing
//! an unmarked new string, rendering markup, or changing the source value.

use crate::{
    rich_text::{MarkSpan, RichText, RichTextError},
    text_offsets::{OffsetError, OffsetUnit, TextOffset, TextOffsets},
};

/// Bounded internal split refusal: no caller content or partial block is
/// retained. The eventual portable diagnostic implementation owns its ABI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SplitError {
    Offset(OffsetError),
    ComputedOffsetInvalid,
    Formatting(RichTextError),
}

// This checked boundary borrows the precise source value, and cannot be used
// as a reusable position or mutation token for a different string/snapshot.
struct CheckedSplit<'a> {
    original: &'a RichText,
    byte: usize,
}

impl<'a> CheckedSplit<'a> {
    fn new(original: &'a RichText, offset: i64) -> Result<Self, SplitError> {
        let table = TextOffsets::try_new(original.text()).map_err(SplitError::Offset)?;
        let at = table
            .resolve(TextOffset::new(OffsetUnit::Utf8Byte, offset))
            .map_err(SplitError::Offset)?;
        let byte =
            usize::try_from(at.utf8_byte()).map_err(|_| SplitError::ComputedOffsetInvalid)?;
        Ok(Self { original, byte })
    }

    fn into_parts(self) -> Result<(RichText, RichText), SplitError> {
        let text = self.original.text();
        let left = text
            .get(..self.byte)
            .ok_or(SplitError::ComputedOffsetInvalid)?;
        let right = text
            .get(self.byte..)
            .ok_or(SplitError::ComputedOffsetInvalid)?;

        let mut left_spans = Vec::new();
        let mut right_spans = Vec::new();
        for run in self.original.runs() {
            let left_end = run.end_byte().min(self.byte);
            if run.start_byte() < left_end {
                left_spans.extend(
                    run.marks()
                        .iter()
                        .map(|mark| MarkSpan::new(run.start_byte(), left_end, mark)),
                );
            }
            let right_start = run.start_byte().max(self.byte);
            if right_start < run.end_byte() {
                let from = right_start
                    .checked_sub(self.byte)
                    .ok_or(SplitError::ComputedOffsetInvalid)?;
                let to = run
                    .end_byte()
                    .checked_sub(self.byte)
                    .ok_or(SplitError::ComputedOffsetInvalid)?;
                right_spans.extend(run.marks().iter().map(|mark| MarkSpan::new(from, to, mark)));
            }
        }

        // Both substrings are bounded by the admitted original. Revalidate
        // every clipped span against its exact resulting standalone text;
        // do not normalize invalid coordinates or drop formatting.
        let first = RichText::try_new(left.into(), left_spans).map_err(SplitError::Formatting)?;
        let second =
            RichText::try_new(right.into(), right_spans).map_err(SplitError::Formatting)?;
        Ok((first, second))
    }
}

/// Return two complete immutable rich-text candidates. The split byte is a
/// logical UTF-8 offset on this specific source (not a host/layout offset).
/// Exactly zero and the terminal byte are permitted, yielding an empty part;
/// invalid offsets never round. Source bounds and result mark invariants
/// are checked; neither source nor any live document is modified.
pub fn split_rich_text(
    original: &RichText,
    split_byte: i64,
) -> Result<(RichText, RichText), SplitError> {
    CheckedSplit::new(original, split_byte)?.into_parts()
}
