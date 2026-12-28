//! Checked concatenation of admitted rich text and paired staged sibling join.
//!
//! Coordinates and marks remain logical UTF-8, never layout. Copy both old
//! admitted mark intervals and align to actual resulting graphemes using
//! CORE-012's reviewed seam rule; do not imitate a typed insertion which
//! would discard the right operand's explicit formatting. Only exact known
//! adjacent compatible text leaves may enter the structural-stage join.
//! No committed revision, history/anchor mapping, codec or host authority.

use crate::{
    Revision,
    block_deletion::DeletionReceipt,
    block_schema::{DocumentAdmissionError, SchemaError},
    block_store::{Parent, StoreError},
    model::{Block, BlockId, DocumentId, MAX_BLOCK_TEXT_BYTES, ModelError},
    rich_text::{MarkSpan, RichText},
    text_edits::{TextEditError, align_to_resulting_graphemes},
};

/// Bounded local refusal; no caller identifiers, text or partially removed
/// payload in the error. Portable diagnostics are separately defined.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JoinError {
    Store(StoreError),
    Schema(SchemaError),
    Model(ModelError),
    Text(TextEditError),
    DeletedBlock,
    SameBlock,
    InvalidSurvivor,
    NonTextTarget,
    IncompatibleType,
    IncompatibleProperties,
    DifferentParent,
    NonAdjacent,
    CounterInconsistent,
}
impl From<StoreError> for JoinError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}
impl From<SchemaError> for JoinError {
    fn from(error: SchemaError) -> Self {
        Self::Schema(error)
    }
}
impl From<ModelError> for JoinError {
    fn from(error: ModelError) -> Self {
        Self::Model(error)
    }
}
impl From<TextEditError> for JoinError {
    fn from(error: TextEditError) -> Self {
        Self::Text(error)
    }
}
impl From<DocumentAdmissionError> for JoinError {
    fn from(error: DocumentAdmissionError) -> Self {
        match error {
            DocumentAdmissionError::Schema(value) => Self::Schema(value),
            DocumentAdmissionError::Model(value) => Self::Model(value),
        }
    }
}

pub(crate) fn checked_join_len(left: &RichText, right: &RichText) -> Result<usize, TextEditError> {
    left.text()
        .len()
        .checked_add(right.text().len())
        .filter(|length| *length <= MAX_BLOCK_TEXT_BYTES)
        .ok_or(TextEditError::BlockTextBytesExceeded)
}

/// Join two exact scalar sequences with no separator or normalization.
/// The projected byte extent is checked before allocating candidate text
/// or spans. Old admitted left and shifted right spans express originating
/// scalar coverage. The reviewed #92 remapping unions only intervals that
/// intersect a resulting indivisible grapheme (including a changed seam).
/// Final canonical representation is admitted by CORE-010, not a second
/// formatting/segmentation implementation. Empty operands are permitted.
pub fn join_rich_text(left: &RichText, right: &RichText) -> Result<RichText, TextEditError> {
    let length = checked_join_len(left, right)?;
    let left_bytes = left.text().len();
    let mut text = String::with_capacity(length);
    text.push_str(left.text());
    text.push_str(right.text());
    let mut projected = Vec::new();
    for (source, offset) in [(left, 0), (right, left_bytes)] {
        for run in source.runs() {
            let start = offset
                .checked_add(run.start_byte())
                .ok_or(TextEditError::ComputedOffsetInvalid)?;
            let end = offset
                .checked_add(run.end_byte())
                .filter(|end| *end <= length)
                .ok_or(TextEditError::ComputedOffsetInvalid)?;
            projected.extend(
                run.marks()
                    .iter()
                    .map(|mark| MarkSpan::new(start, end, mark)),
            );
        }
    }
    let spans = align_to_resulting_graphemes(&text, projected)?;
    RichText::try_new(text, spans).map_err(TextEditError::Formatting)
}

/// Staged semantic and recovery facts only. Explicit ordered left/right IDs
/// and surviving ID remain distinct facts even when the right ID survives
/// at the vacated left sibling index. No identity-to-anchor mapping is
/// invented; the old left byte extent and exact original payloads give the
/// later history/transaction owner the material for its reviewed rules.
pub struct JoinOutcome {
    facts: JoinFacts,
    prior_survivor: Block,
    removed: DeletionReceipt,
}

/// Internal ordered relationship facts computed before paired mutation.
pub(crate) struct JoinFacts {
    pub(crate) left: BlockId,
    pub(crate) right: BlockId,
    pub(crate) survivor: BlockId,
    pub(crate) parent: Parent,
    pub(crate) survivor_index: usize,
    pub(crate) old_left_byte_extent: u32,
}
impl JoinOutcome {
    pub(crate) fn new(facts: JoinFacts, prior_survivor: Block, removed: DeletionReceipt) -> Self {
        Self {
            facts,
            prior_survivor,
            removed,
        }
    }
    pub fn left_id(&self) -> &BlockId {
        &self.facts.left
    }
    pub fn right_id(&self) -> &BlockId {
        &self.facts.right
    }
    pub fn survivor_id(&self) -> &BlockId {
        &self.facts.survivor
    }
    pub fn parent(&self) -> &Parent {
        &self.facts.parent
    }
    pub const fn survivor_index(&self) -> usize {
        self.facts.survivor_index
    }
    pub const fn old_left_byte_extent(&self) -> u32 {
        self.facts.old_left_byte_extent
    }
    pub fn prior_survivor(&self) -> &Block {
        &self.prior_survivor
    }
    pub fn removed(&self) -> &DeletionReceipt {
        &self.removed
    }
    pub fn document_id(&self) -> &DocumentId {
        self.removed.document_id()
    }
    pub const fn base_revision(&self) -> Revision {
        self.removed.base_revision()
    }
}
