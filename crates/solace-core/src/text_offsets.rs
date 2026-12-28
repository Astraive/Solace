//! Checked logical coordinates in one exact immutable block text.
//!
//! The core coordinate is a UTF-8 byte boundary, never a visual caret or
//! a renderer's node offset. Explicit tagged UTF-8, UTF-16 and extended
//! grapheme ordinal inputs resolve only if they identify the same exact
//! Unicode-17 boundary. This module does not decode malformed host data,
//! resolve document/revision/block identities, remap stale selections,
//! traverse different blocks or apply edits. Later host/anchor contracts
//! must bind each conversion to the correct immutable text and lineage.

use crate::model::MAX_BLOCK_TEXT_BYTES;
use unicode_segmentation::{UNICODE_VERSION, UnicodeSegmentation};

const _: () = {
    let (major, minor, patch) = UNICODE_VERSION;
    assert!(major == 17 && minor == 0 && patch == 0);
};

/// Explicit logical unit. The typed Rust API cannot guess an untagged or
/// unknown unit; a later decoder must reject those inputs before conversion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OffsetUnit {
    Utf8Byte,
    Utf16CodeUnit,
    GraphemeOrdinal,
}

/// A raw tagged logical coordinate. The signed integer permits explicit
/// rejection of negative values. No floating-point, string, surrogate,
/// conversion rounding or public wire format is admitted by this API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextOffset {
    unit: OffsetUnit,
    value: i64,
}

impl TextOffset {
    pub const fn new(unit: OffsetUnit, value: i64) -> Self {
        Self { unit, value }
    }
    pub const fn unit(self) -> OffsetUnit {
        self.unit
    }
    pub const fn value(self) -> i64 {
        self.value
    }
}

/// The three equivalent coordinates at one validated boundary. Uses an
/// internal checked u32 representation common to native and wasm32; the
/// existing block byte budget fits this range. These are values, not a
/// portable ABI, document identity, or proof about any other snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Boundary {
    utf8_byte: u32,
    utf16_code_unit: u32,
    grapheme_ordinal: u32,
}

impl Boundary {
    const ZERO: Self = Self {
        utf8_byte: 0,
        utf16_code_unit: 0,
        grapheme_ordinal: 0,
    };

    pub const fn utf8_byte(self) -> u32 {
        self.utf8_byte
    }
    pub const fn utf16_code_unit(self) -> u32 {
        self.utf16_code_unit
    }
    pub const fn grapheme_ordinal(self) -> u32 {
        self.grapheme_ordinal
    }
    pub const fn in_unit(self, unit: OffsetUnit) -> u32 {
        match unit {
            OffsetUnit::Utf8Byte => self.utf8_byte,
            OffsetUnit::Utf16CodeUnit => self.utf16_code_unit,
            OffsetUnit::GraphemeOrdinal => self.grapheme_ordinal,
        }
    }
}

/// Bounded internal semantic failures. No caller text/coordinate, encoded
/// diagnostic schema, clamping, silent normalization or mutation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OffsetError {
    BlockTextBytesExceeded,
    OffsetOutsideText,
    OffsetOverflow,
    NotScalarBoundary,
    NotGraphemeBoundary,
    ConflictingAffinity,
}

/// The logical affinity of an endpoint. This is not a direction, traversal
/// choice, or a policy to round invalid positions toward adjacent clusters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Affinity {
    Before,
    After,
}

/// Logical anchor/focus ordering in one admitted text, independent of bidi
/// rendering, screen coordinates and endpoint affinity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogicalDirection {
    Forward,
    Backward,
    Collapsed,
}

/// A checked same-text endpoint with its deliberately separate affinity.
/// Not a stable document/block anchor or a mutable host selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolvedEndpoint {
    boundary: Boundary,
    affinity: Affinity,
}

impl ResolvedEndpoint {
    pub const fn boundary(self) -> Boundary {
        self.boundary
    }
    pub const fn affinity(self) -> Affinity {
        self.affinity
    }
}

/// Normalized same-block half-open logical interval without swapping the
/// original anchor/focus roles. No cross-block traversal or stale mapping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolvedTextRange {
    anchor: ResolvedEndpoint,
    focus: ResolvedEndpoint,
    direction: LogicalDirection,
}

impl ResolvedTextRange {
    pub const fn anchor(self) -> ResolvedEndpoint {
        self.anchor
    }
    pub const fn focus(self) -> ResolvedEndpoint {
        self.focus
    }
    pub const fn direction(self) -> LogicalDirection {
        self.direction
    }
    pub fn start_byte(self) -> u32 {
        self.anchor
            .boundary
            .utf8_byte
            .min(self.focus.boundary.utf8_byte)
    }
    pub fn end_byte(self) -> u32 {
        self.anchor
            .boundary
            .utf8_byte
            .max(self.focus.boundary.utf8_byte)
    }
}

/// Read-only coordinate table for one exact scalar string. The borrowed
/// input cannot be mutated while this table is used. Valid EGC boundaries
/// are strictly ascending in both byte/unit coordinates; a separate
/// bounded UTF-16 scalar-boundary table distinguishes surrogate interiors
/// from scalar positions that are inside a grapheme. Existing block byte
/// limit bounds allocations, independently of the number of queries.
/// This deliberately carries no document/revision/permission authority.
pub struct TextOffsets<'a> {
    text: &'a str,
    boundaries: Vec<Boundary>,
    utf16_scalar_boundaries: Vec<bool>,
    end: Boundary,
}

impl<'a> TextOffsets<'a> {
    /// Build exact boundary triplets under the pinned Unicode-17 profile.
    /// Every offset/count is checked before narrowing or addition; an
    /// empty string has exactly one zero triplet. No text transformation.
    pub fn try_new(text: &'a str) -> Result<Self, OffsetError> {
        if text.len() > MAX_BLOCK_TEXT_BYTES {
            return Err(OffsetError::BlockTextBytesExceeded);
        }
        let mut boundaries = vec![Boundary::ZERO];
        let mut utf16_scalar_boundaries = vec![true];
        let mut end = Boundary::ZERO;
        for (start, cluster) in text.grapheme_indices(true) {
            let byte = start
                .checked_add(cluster.len())
                .ok_or(OffsetError::OffsetOverflow)?;
            let utf8_byte = u32::try_from(byte).map_err(|_| OffsetError::OffsetOverflow)?;
            let mut utf16_code_unit = end.utf16_code_unit;
            for scalar in cluster.chars() {
                let width =
                    u32::try_from(scalar.len_utf16()).map_err(|_| OffsetError::OffsetOverflow)?;
                utf16_code_unit = utf16_code_unit
                    .checked_add(width)
                    .ok_or(OffsetError::OffsetOverflow)?;
                if width == 2 {
                    utf16_scalar_boundaries.push(false);
                }
                utf16_scalar_boundaries.push(true);
            }
            let grapheme_ordinal = end
                .grapheme_ordinal
                .checked_add(1)
                .ok_or(OffsetError::OffsetOverflow)?;
            end = Boundary {
                utf8_byte,
                utf16_code_unit,
                grapheme_ordinal,
            };
            boundaries.push(end);
        }
        Ok(Self {
            text,
            boundaries,
            utf16_scalar_boundaries,
            end,
        })
    }

    pub fn text(&self) -> &str {
        self.text
    }
    /// Count valid boundary triplets, including the zero and terminal
    /// boundary (one triplet in empty text).
    pub fn boundary_count(&self) -> usize {
        self.boundaries.len()
    }
    pub const fn start(&self) -> Boundary {
        Boundary::ZERO
    }
    pub const fn end(&self) -> Boundary {
        self.end
    }

    /// Resolve only exact logical boundaries. The internal u32 coordinate
    /// range is chosen within the actual accepted block budget and is
    /// identical on 32- and 64-bit targets. Negative/smaller logical range
    /// violations and representation overflow have distinct typed reasons.
    pub fn resolve(&self, input: TextOffset) -> Result<Boundary, OffsetError> {
        if input.value < 0 {
            return Err(OffsetError::OffsetOutsideText);
        }
        let value = u32::try_from(input.value).map_err(|_| OffsetError::OffsetOverflow)?;
        if value > self.end.in_unit(input.unit) {
            return Err(OffsetError::OffsetOutsideText);
        }
        let index = usize::try_from(value).map_err(|_| OffsetError::OffsetOverflow)?;
        let boundary_index = match input.unit {
            OffsetUnit::Utf8Byte => {
                if !self.text.is_char_boundary(index) {
                    return Err(OffsetError::NotScalarBoundary);
                }
                self.boundaries
                    .binary_search_by_key(&value, |b| b.utf8_byte)
                    .map_err(|_| OffsetError::NotGraphemeBoundary)?
            }
            OffsetUnit::Utf16CodeUnit => {
                if !self
                    .utf16_scalar_boundaries
                    .get(index)
                    .copied()
                    .ok_or(OffsetError::OffsetOutsideText)?
                {
                    return Err(OffsetError::NotScalarBoundary);
                }
                self.boundaries
                    .binary_search_by_key(&value, |b| b.utf16_code_unit)
                    .map_err(|_| OffsetError::NotGraphemeBoundary)?
            }
            OffsetUnit::GraphemeOrdinal => index,
        };
        self.boundaries
            .get(boundary_index)
            .copied()
            .ok_or(OffsetError::OffsetOutsideText)
    }

    /// Internal remapping of an already validated position through an
    /// actual accepted staged edit. Only a new EGC interior may adjust;
    /// malformed/scalar-interior/outside coordinates still fail. Do not
    /// expose this path as ordinary caller-offset resolution.
    pub(crate) fn adjust_mapped_byte(
        &self,
        candidate: u32,
        affinity: Affinity,
    ) -> Result<(Boundary, bool), OffsetError> {
        match self.resolve(TextOffset::new(OffsetUnit::Utf8Byte, i64::from(candidate))) {
            Ok(boundary) => Ok((boundary, false)),
            Err(OffsetError::NotGraphemeBoundary) => {
                let Err(insertion) = self
                    .boundaries
                    .binary_search_by_key(&candidate, |boundary| boundary.utf8_byte)
                else {
                    return Err(OffsetError::NotGraphemeBoundary);
                };
                let index = match affinity {
                    Affinity::Before => insertion
                        .checked_sub(1)
                        .ok_or(OffsetError::OffsetOutsideText)?,
                    Affinity::After => insertion,
                };
                self.boundaries
                    .get(index)
                    .copied()
                    .map(|boundary| (boundary, true))
                    .ok_or(OffsetError::OffsetOutsideText)
            }
            Err(error) => Err(error),
        }
    }

    /// Checked explicit conversion; the target unit cannot affect input
    /// validity. No nearest valid boundary or affinity-based adjustment.
    pub fn convert(&self, input: TextOffset, target: OffsetUnit) -> Result<u32, OffsetError> {
        self.resolve(input).map(|boundary| boundary.in_unit(target))
    }

    /// Validate two same-text coordinates and preserve their roles and
    /// independent affinity. A collapsed interval must agree on affinity.
    /// This is local arithmetic only, not an admitted document selection.
    pub fn resolve_range(
        &self,
        anchor: TextOffset,
        anchor_affinity: Affinity,
        focus: TextOffset,
        focus_affinity: Affinity,
    ) -> Result<ResolvedTextRange, OffsetError> {
        let anchor = ResolvedEndpoint {
            boundary: self.resolve(anchor)?,
            affinity: anchor_affinity,
        };
        let focus = ResolvedEndpoint {
            boundary: self.resolve(focus)?,
            affinity: focus_affinity,
        };
        let direction = match anchor.boundary.utf8_byte.cmp(&focus.boundary.utf8_byte) {
            std::cmp::Ordering::Less => LogicalDirection::Forward,
            std::cmp::Ordering::Greater => LogicalDirection::Backward,
            std::cmp::Ordering::Equal => {
                if anchor.affinity != focus.affinity {
                    return Err(OffsetError::ConflictingAffinity);
                }
                LogicalDirection::Collapsed
            }
        };
        Ok(ResolvedTextRange {
            anchor,
            focus,
            direction,
        })
    }
}
