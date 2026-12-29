//! Experimental unmarked leaf storage only. Never a production core API.
//! Scalar-safe chunks share untouched payload across immutable candidates;
//! global Unicode-17 EGC validation is deliberately charged via flattening.
use solace_core::{
    rich_text::RichText,
    text_edits::TextEditError,
    text_offsets::{Boundary, OffsetError, OffsetUnit, TextOffset, TextOffsets},
};
use std::sync::Arc;

const TARGET_CHUNK_BYTES: usize = 4096;
// Literal accepted CORE003 block-text limit; do not expose crate-private
// production internals for this experiment. Actual paired quota control
// verifies the public edit path's matching refusal.
const MAX_BLOCK_TEXT_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Admission {
    MarkedUnsupported,
    TooLarge,
}
pub struct Segmented {
    chunks: Vec<Arc<str>>,
    starts: Vec<usize>,
    len: usize,
}
impl Segmented {
    pub fn from_rich(value: &RichText) -> Result<Self, Admission> {
        if !value.runs().is_empty() {
            return Err(Admission::MarkedUnsupported);
        }
        if value.text().len() > MAX_BLOCK_TEXT_BYTES {
            return Err(Admission::TooLarge);
        }
        Self::from_chunks(chunk(value.text()))
    }
    pub fn from_chunks(mut chunks: Vec<Arc<str>>) -> Result<Self, Admission> {
        chunks.retain(|c| !c.is_empty());
        let mut starts = Vec::with_capacity(chunks.len());
        let mut len = 0usize;
        for c in &chunks {
            starts.push(len);
            len = len.checked_add(c.len()).ok_or(Admission::TooLarge)?;
            if len > MAX_BLOCK_TEXT_BYTES {
                return Err(Admission::TooLarge);
            }
        }
        Ok(Self {
            chunks,
            starts,
            len,
        })
    }
    pub fn export(&self) -> String {
        let mut text = String::with_capacity(self.len);
        for c in &self.chunks {
            text.push_str(c);
        }
        debug_assert_eq!(text.len(), self.len);
        text
    }
    fn offset_error(err: OffsetError) -> TextEditError {
        if err == OffsetError::BlockTextBytesExceeded {
            TextEditError::BlockTextBytesExceeded
        } else {
            TextEditError::Offset(err)
        }
    }
    fn resolve(table: &TextOffsets<'_>, raw: i64) -> Result<usize, TextEditError> {
        usize::try_from(
            table
                .resolve(TextOffset::new(OffsetUnit::Utf8Byte, raw))
                .map_err(Self::offset_error)?
                .utf8_byte(),
        )
        .map_err(|_| TextEditError::ComputedOffsetInvalid)
    }
    fn retained_range(
        &self,
        begin: usize,
        end: usize,
        out: &mut Vec<Arc<str>>,
    ) -> Result<(), TextEditError> {
        // The exact current table already admitted both boundaries. Share
        // full unaffected scalar-safe chunks; only copy partial edge spans.
        if begin == end {
            return Ok(());
        }
        let first = self
            .starts
            .partition_point(|&v| v <= begin)
            .checked_sub(1)
            .ok_or(TextEditError::ComputedOffsetInvalid)?;
        for i in first..self.chunks.len() {
            let start = self.starts[i];
            if start >= end {
                break;
            }
            let c = &self.chunks[i];
            let stop = start
                .checked_add(c.len())
                .ok_or(TextEditError::ComputedOffsetInvalid)?;
            let lo = begin.max(start) - start;
            let hi = end.min(stop) - start;
            if lo == hi {
                continue;
            }
            if lo == 0 && hi == c.len() {
                out.push(Arc::clone(c));
            } else {
                out.push(Arc::from(
                    c.get(lo..hi).ok_or(TextEditError::ComputedOffsetInvalid)?,
                ));
            }
        }
        Ok(())
    }
    pub fn replace(&self, a: i64, b: i64, insert: &str) -> Result<Self, TextEditError> {
        if a > b {
            return Err(TextEditError::ReversedRange);
        }
        // Deliberately flatten and build the accepted whole-string table:
        // chunk-local EGC ordinals would be wrong across combining/ZWJ seams.
        let (start, end, new_len, same) = {
            let old = self.export();
            let table = TextOffsets::try_new(&old).map_err(Self::offset_error)?;
            let start = Self::resolve(&table, a)?;
            let end = Self::resolve(&table, b)?;
            let new_len = self
                .len
                .checked_sub(
                    end.checked_sub(start)
                        .ok_or(TextEditError::ComputedOffsetInvalid)?,
                )
                .and_then(|n| n.checked_add(insert.len()))
                .filter(|n| *n <= MAX_BLOCK_TEXT_BYTES)
                .ok_or(TextEditError::BlockTextBytesExceeded)?;
            let same = old
                .get(start..end)
                .ok_or(TextEditError::ComputedOffsetInvalid)?
                == insert;
            (start, end, new_len, same)
        };
        if same {
            return Ok(Self {
                chunks: self.chunks.clone(),
                starts: self.starts.clone(),
                len: self.len,
            });
        }
        let mut chunks = Vec::with_capacity(self.chunks.len() + 2);
        self.retained_range(0, start, &mut chunks)?;
        chunks.extend(chunk(insert));
        self.retained_range(end, self.len, &mut chunks)?;
        let result =
            Self::from_chunks(chunks).map_err(|_| TextEditError::BlockTextBytesExceeded)?;
        if result.len != new_len {
            return Err(TextEditError::ComputedOffsetInvalid);
        }
        Ok(result)
    }
    pub fn index(&self, queries: &[TextOffset]) -> Result<Vec<Boundary>, OffsetError> {
        let text = self.export();
        let table = TextOffsets::try_new(&text)?;
        queries.iter().map(|q| table.resolve(*q)).collect()
    }
    /// Actual shared payload witness by Arc identity; not heap or allocation
    /// measurement. Count only distinct old/new payload views.
    pub fn sharing(&self, original: &Self) -> (usize, usize, usize) {
        let shared: Vec<_> = self
            .chunks
            .iter()
            .filter(|c| original.chunks.iter().any(|o| Arc::ptr_eq(c, o)))
            .collect();
        (
            self.chunks.len(),
            shared.len(),
            shared.iter().map(|c| c.len()).sum(),
        )
    }
}
fn chunk(mut value: &str) -> Vec<Arc<str>> {
    let mut chunks = Vec::new();
    while !value.is_empty() {
        let mut at = TARGET_CHUNK_BYTES.min(value.len());
        while !value.is_char_boundary(at) {
            at -= 1;
        }
        // Target >= max scalar size. No lossy split, replacement or EGC guess.
        assert!(at > 0);
        chunks.push(Arc::from(&value[..at]));
        value = &value[at..];
    }
    chunks
}
