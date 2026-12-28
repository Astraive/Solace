//! Immutable text and canonical inline-mark runs for the known review schema.
//!
//! Text is exact Unicode scalar content, not HTML or renderer state. Offsets
//! are canonical UTF-8 bytes on this exact string. This module validates mark
//! endpoints but does not convert host offset units, apply edits, serialize
//! a portable document, allocate identities, or expose a platform ABI.

use crate::model::MAX_BLOCK_TEXT_BYTES;
use std::fmt;
use unicode_segmentation::{UNICODE_VERSION, UnicodeSegmentation};

// CORE-002 fixes the semantic segmentation profile. Reject accidental
// dependency/data-profile drift at compile time, rather than accepting a
// different set of mark endpoints on another target.
const _: () = {
    let (major, minor, patch) = UNICODE_VERSION;
    assert!(major == 17 && minor == 0 && patch == 0);
};

/// The initial attribute-free semantic marks; there is no renderer markup,
/// unknown mark fallback or arbitrary payload in this typed representation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    Bold,
    Emphasis,
}

impl Mark {
    /// Exact semantic discriminator, not a tag name or a wire encoding.
    pub const fn discriminator(self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Emphasis => "emphasis",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Bold => 0,
            Self::Emphasis => 1,
        }
    }
}

/// A single candidate mark application, as distinct from an admitted
/// canonical run containing a set of marks. Overlap and duplicate mark
/// applications are semantic union on valid positions. Construction alone
/// does not admit the interval; [`RichText::try_new`] validates all inputs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarkSpan {
    start_byte: usize,
    end_byte: usize,
    mark: Mark,
}

impl MarkSpan {
    pub const fn new(start_byte: usize, end_byte: usize, mark: Mark) -> Self {
        Self {
            start_byte,
            end_byte,
            mark,
        }
    }

    pub const fn start_byte(self) -> usize {
        self.start_byte
    }
    pub const fn end_byte(self) -> usize {
        self.end_byte
    }
    pub const fn mark(self) -> Mark {
        self.mark
    }
}

/// An unordered logical set with deterministic iteration by exact mark
/// discriminator. The private representation is not a portable bit mask.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarkSet(u8);

impl MarkSet {
    pub const fn contains(self, mark: Mark) -> bool {
        self.0 & (1 << mark.index()) != 0
    }

    /// Canonical order: `bold`, then `emphasis`, regardless of input order.
    pub fn iter(self) -> impl Iterator<Item = Mark> {
        [Mark::Bold, Mark::Emphasis]
            .into_iter()
            .filter(move |mark| self.contains(*mark))
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn from_active(ends: [usize; 2], position: usize) -> Self {
        let mut bits = 0;
        for mark in [Mark::Bold, Mark::Emphasis] {
            if ends[mark.index()] > position {
                bits |= 1 << mark.index();
            }
        }
        Self(bits)
    }
}

/// A nonempty half-open interval with a nonempty canonical mark set.
/// Only validated normalization can construct runs; callers cannot mutate
/// their bounds or sets. Unmarked text is implicit between runs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarkRun {
    start_byte: usize,
    end_byte: usize,
    marks: MarkSet,
}

impl MarkRun {
    pub const fn start_byte(self) -> usize {
        self.start_byte
    }
    pub const fn end_byte(self) -> usize {
        self.end_byte
    }
    pub const fn marks(self) -> MarkSet {
        self.marks
    }
}

/// Bounded typed construction failures; no raw input text or mark indices
/// in diagnostics. These are internal semantic reasons, not wire enums.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RichTextError {
    BlockTextBytesExceeded,
    InvalidInterval,
    OffsetOutsideText,
    NotScalarBoundary,
    NotGraphemeBoundary,
}

/// One exact scalar string and its non-overlapping, coalesced canonical
/// formatting projection; no element tree or styling metadata. Equality
/// compares the exact scalar sequence and its normalized semantic runs.
#[derive(Clone, Eq, PartialEq)]
pub struct RichText {
    text: String,
    runs: Vec<MarkRun>,
}

impl fmt::Debug for RichText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Avoid returning caller text from the ordinary debug representation.
        f.debug_struct("RichText")
            .field("text_bytes", &self.text.len())
            .field("run_count", &self.runs.len())
            .finish()
    }
}

impl RichText {
    /// Atomically admit exact text and per-mark application spans. Validate
    /// every nonempty interval against the same UTF-8 string and its pinned
    /// extended grapheme boundaries before canonicalization. Reject any
    /// invalid span rather than dropping it or clamping its coordinates.
    /// Overlapping spans declare semantic mark union; they are not incoming
    /// portable `markRuns`, whose separate codec framing rules still apply.
    pub fn try_new(text: String, mut spans: Vec<MarkSpan>) -> Result<Self, RichTextError> {
        if text.len() > MAX_BLOCK_TEXT_BYTES {
            return Err(RichTextError::BlockTextBytesExceeded);
        }
        if spans.is_empty() {
            return Ok(Self::plain_for_model(text));
        }
        validate_spans(&text, &spans)?;
        // Sort consumed input in place; no second copy or amplification of
        // duplicate declarations. Deterministic results do not depend on
        // sorting tie order because equal-mark overlapping ranges union.
        spans.sort_unstable_by_key(|span| span.start_byte);
        let runs = normalize(&spans);
        Ok(Self { text, runs })
    }

    /// Preserve the existing CORE-006 plain block construction interface.
    /// A Rust `String` has valid scalar encoding and no marks. Its existing
    /// document-admission budget check still rejects oversized block text;
    /// no public unchecked rich-mark construction path exists.
    pub(crate) fn plain_for_model(text: String) -> Self {
        Self {
            text,
            runs: Vec::new(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn runs(&self) -> &[MarkRun] {
        &self.runs
    }
}

fn validate_spans(text: &str, spans: &[MarkSpan]) -> Result<(), RichTextError> {
    // Reject malformed/oversized coordinates before any segmentation work.
    for span in spans {
        if span.start_byte >= span.end_byte {
            return Err(RichTextError::InvalidInterval);
        }
        if span.end_byte > text.len() {
            return Err(RichTextError::OffsetOutsideText);
        }
        if !text.is_char_boundary(span.start_byte) || !text.is_char_boundary(span.end_byte) {
            return Err(RichTextError::NotScalarBoundary);
        }
    }
    // One bounded pass for the entire exact text, not repeated segmentation
    // per span. The block byte limit has already been checked, so len+1 is
    // bounded on both native and wasm32. Do not assume ASCII byte boundaries
    // are graphemes (CRLF is a counterexample).
    let mut boundaries = vec![false; text.len() + 1];
    boundaries[text.len()] = true;
    for (start, _) in text.grapheme_indices(true) {
        boundaries[start] = true;
    }
    for span in spans {
        if !boundaries[span.start_byte] || !boundaries[span.end_byte] {
            return Err(RichTextError::NotGraphemeBoundary);
        }
    }
    Ok(())
}

fn normalize(spans: &[MarkSpan]) -> Vec<MarkRun> {
    // One ordered sweep. For each known mark retain the furthest ending
    // boundary of applications already started; overlapping/duplicate same
    // marks cannot increment a counter or cause a duplicate active mark.
    // Emit only intervals between start/end events, then coalesce adjacent
    // identical sets. Thus output depends on text positions, not the number
    // of repeated equivalent spans, and skips unmarked gaps.
    let mut runs: Vec<MarkRun> = Vec::new();
    let mut next_span = 0;
    let mut cursor = spans[0].start_byte;
    let mut active_ends = [0usize; 2];
    loop {
        while let Some(span) = spans
            .get(next_span)
            .filter(|span| span.start_byte == cursor)
        {
            let index = span.mark.index();
            active_ends[index] = active_ends[index].max(span.end_byte);
            next_span += 1;
        }
        let marks = MarkSet::from_active(active_ends, cursor);
        let next = spans
            .get(next_span)
            .map(|span| span.start_byte)
            .into_iter()
            .chain(active_ends.iter().copied().filter(|end| *end > cursor))
            .min();
        let Some(end) = next else {
            break;
        };
        // Every event advances: starts are sorted and consumed at cursor,
        // and expired ending boundaries are excluded by the filter above.
        debug_assert!(end > cursor);
        if !marks.is_empty() {
            if let Some(previous) = runs
                .last_mut()
                .filter(|run| run.end_byte == cursor && run.marks == marks)
            {
                previous.end_byte = end;
            } else {
                runs.push(MarkRun {
                    start_byte: cursor,
                    end_byte: end,
                    marks,
                });
            }
        }
        cursor = end;
    }
    runs
}
