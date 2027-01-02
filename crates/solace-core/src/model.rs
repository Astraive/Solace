//! Typed document model and immutable snapshot admission.
//!
//! This first model slice represents the known group, paragraph and heading
//! shapes. It deliberately does not define a public serialization format,
//! live session identity, ID allocation, editing transactions, host offset
//! conversions or extension schemas. Hosts must not treat an admitted model as persistence,
//! permission, or a compatible imported live session.

use crate::{
    Revision,
    block_store::{BlockStore, LookupError, Parent},
    rich_text::RichText,
    text_edits::{TextEditError, replace_rich_text},
    tree_validation::validated_order,
};
use std::sync::Arc;

// Match the admitted portable/bridge candidate identifier byte bound without
// choosing an external Rust representation or ID generation strategy.
const MAX_IDENTIFIER_BYTES: usize = 256;
pub(crate) const MAX_BLOCK_TEXT_BYTES: usize = 1_048_576;
pub(crate) const MAX_DOCUMENT_TEXT_BYTES: usize = 67_108_864;

/// A bounded model-construction refusal; never carries caller-supplied text,
/// identifiers or a partially initialized document.
///
/// These are Rust-side reasons, not the encoded public diagnostic schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelError {
    EmptyIdentifier,
    IdentifierTooLong,
    InvalidHeadingLevel,
    DuplicateBlockId,
    MissingBlock,
    InvalidParent,
    Cycle,
    UnreachableBlock,
    TreeDepthExceeded,
    BlockCountExceeded,
    BlockTextBytesExceeded,
    DocumentTextBytesExceeded,
}

fn checked_identity(value: &str) -> Result<String, ModelError> {
    if value.is_empty() {
        return Err(ModelError::EmptyIdentifier);
    }
    if value.len() > MAX_IDENTIFIER_BYTES {
        return Err(ModelError::IdentifierTooLong);
    }
    Ok(value.to_owned())
}

/// Opaque logical document identity. This is not a live session or host ID.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DocumentId(String);

impl DocumentId {
    /// Accept an exact nonempty scalar string within the model's byte bound.
    pub fn new(value: &str) -> Result<Self, ModelError> {
        checked_identity(value).map(Self)
    }

    /// Borrow the logical identity, not its Rust memory layout.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable block identity scoped to its document, independent of position.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BlockId(String);

impl BlockId {
    /// Accept an exact nonempty scalar string within the model's byte bound.
    pub fn new(value: &str) -> Result<Self, ModelError> {
        checked_identity(value).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A known heading level (1 through 6) in the initial review schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeadingLevel(u8);

impl HeadingLevel {
    pub fn new(value: u8) -> Result<Self, ModelError> {
        if (1..=6).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ModelError::InvalidHeadingLevel)
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Known block discriminator; not a serialized discriminant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlockType {
    Group,
    Paragraph,
    Heading,
}

/// Typed property projection of the known schema. No arbitrary host payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlockProperties {
    Empty,
    Heading { level: HeadingLevel },
}

// Keeping the payload shape typed makes text containers and children on text
// blocks impossible through the public constructors. Each known property
// record is fixed and fits the selected property's byte/depth budgets; an
// extensible property/schema validator is a separate slice.
#[derive(Clone)]
enum BlockData {
    Group { child_ids: Vec<BlockId> },
    Paragraph { text: RichText },
    Heading { level: HeadingLevel, text: RichText },
}

/// A complete typed block record. A record is not a live document until all
/// records and ordered parent references are admitted together.
#[cfg_attr(not(test), derive(Clone))]
pub struct Block {
    id: BlockId,
    data: BlockData,
    #[cfg(feature = "native-extension-metadata")]
    extension_metadata: Vec<crate::extension_metadata::ExtensionBooleanValue>,
}

// Test-only exact clone observation includes every actual Block clone in the
// current thread/transaction, categorized by its real stage/emitter seam.
#[cfg(test)]
impl Clone for Block {
    fn clone(&self) -> Self {
        crate::change_sets::fixture_trace::block_cloned(self);
        Self {
            id: self.id.clone(),
            data: self.data.clone(),
            #[cfg(feature = "native-extension-metadata")]
            extension_metadata: self.extension_metadata.clone(),
        }
    }
}

impl Block {
    pub fn group(id: BlockId, child_ids: Vec<BlockId>) -> Self {
        Self {
            id,
            data: BlockData::Group { child_ids },
            #[cfg(feature = "native-extension-metadata")]
            extension_metadata: Vec::new(),
        }
    }

    pub fn paragraph(id: BlockId, text: String) -> Self {
        Self::paragraph_with_marks(id, RichText::plain_for_model(text))
    }

    /// Store admitted canonical rich text in a paragraph.
    pub fn paragraph_with_marks(id: BlockId, text: RichText) -> Self {
        Self {
            id,
            data: BlockData::Paragraph { text },
            #[cfg(feature = "native-extension-metadata")]
            extension_metadata: Vec::new(),
        }
    }

    pub fn heading(id: BlockId, level: HeadingLevel, text: String) -> Self {
        Self::heading_with_marks(id, level, RichText::plain_for_model(text))
    }

    /// Store admitted canonical rich text with a heading's typed level.
    pub fn heading_with_marks(id: BlockId, level: HeadingLevel, text: RichText) -> Self {
        Self {
            id,
            data: BlockData::Heading { level, text },
            #[cfg(feature = "native-extension-metadata")]
            extension_metadata: Vec::new(),
        }
    }

    /// Borrow the admitted native typed Boolean metadata (empty for ordinary
    /// known rows). No sidecar, mutation, host permission or wire implication.
    #[cfg(feature = "native-extension-metadata")]
    pub fn extension_metadata(&self) -> &[crate::extension_metadata::ExtensionBooleanValue] {
        &self.extension_metadata
    }

    /// Only exact admitted native bound rules can construct this complete
    /// canonical paragraph metadata before native owner admission/patch.
    #[cfg(feature = "native-extension-metadata")]
    pub(crate) fn paragraph_with_extension_metadata(
        id: BlockId,
        text: RichText,
        extension_metadata: Vec<crate::extension_metadata::ExtensionBooleanValue>,
    ) -> Self {
        Self {
            id,
            data: BlockData::Paragraph { text },
            extension_metadata,
        }
    }

    pub fn id(&self) -> &BlockId {
        &self.id
    }

    pub fn block_type(&self) -> BlockType {
        match &self.data {
            BlockData::Group { .. } => BlockType::Group,
            BlockData::Paragraph { .. } => BlockType::Paragraph,
            BlockData::Heading { .. } => BlockType::Heading,
        }
    }

    pub fn properties(&self) -> BlockProperties {
        match &self.data {
            BlockData::Heading { level, .. } => BlockProperties::Heading { level: *level },
            BlockData::Group { .. } | BlockData::Paragraph { .. } => BlockProperties::Empty,
        }
    }

    /// Exact ordered immediate children. Text blocks have no children.
    pub fn child_ids(&self) -> &[BlockId] {
        match &self.data {
            BlockData::Group { child_ids } => child_ids,
            BlockData::Paragraph { .. } | BlockData::Heading { .. } => &[],
        }
    }

    // Only construction-store internals may modify a group child list.
    // Immutable snapshots expose no mutable block or store access.
    pub(crate) fn group_child_ids_mut(&mut self) -> Option<&mut Vec<BlockId>> {
        match &mut self.data {
            BlockData::Group { child_ids } => Some(child_ids),
            BlockData::Paragraph { .. } | BlockData::Heading { .. } => None,
        }
    }

    /// Exact scalar text for a text block; containers have no text payload.
    pub fn text(&self) -> Option<&str> {
        self.rich_text().map(RichText::text)
    }

    /// Immutable scalar text and canonical mark runs. A group has no rich
    /// text payload, whereas an unformatted or empty text block has one.
    pub fn rich_text(&self) -> Option<&RichText> {
        match &self.data {
            BlockData::Paragraph { text } | BlockData::Heading { text, .. } => Some(text),
            BlockData::Group { .. } => None,
        }
    }

    /// Produce a staged text replacement of this single block, preserving
    /// its exact ID, block type and typed properties. Refuse a nontext
    /// target before interpreting offsets. Never modify the original block,
    /// an adjacent block or the admitted document/revision; document-wide
    /// resource accounting and commit publication belong to transactions.
    pub fn with_replaced_text(
        &self,
        start_byte: i64,
        end_byte: i64,
        replacement: &str,
    ) -> Result<Self, TextEditError> {
        let original = self.rich_text().ok_or(TextEditError::NonTextTarget)?;
        let text = replace_rich_text(original, start_byte, end_byte, replacement)?;
        self.with_rich_text_candidate(text)
    }

    /// Rebuild a known text leaf from already checked canonical rich text
    /// while retaining its exact typed properties and identity.
    pub(crate) fn with_rich_text_candidate(&self, text: RichText) -> Result<Self, TextEditError> {
        let data = match &self.data {
            BlockData::Paragraph { .. } => BlockData::Paragraph { text },
            BlockData::Heading { level, .. } => BlockData::Heading {
                level: *level,
                text,
            },
            BlockData::Group { .. } => return Err(TextEditError::NonTextTarget),
        };
        Ok(Self {
            id: self.id.clone(),
            data,
            #[cfg(feature = "native-extension-metadata")]
            extension_metadata: self.extension_metadata.clone(),
        })
    }
}

/// A complete immutable model view, independent of Rust memory or wire layout.
/// The virtual root is represented only by its child list, never a live block.
pub struct DocumentSnapshot {
    document_id: DocumentId,
    revision: Revision,
    store: BlockStore,
}

impl DocumentSnapshot {
    /// Look up a live block by its exact identity without scanning the tree.
    pub fn lookup(&self, id: &BlockId) -> Result<&Block, LookupError> {
        self.store.lookup(id)
    }

    /// Return the exact typed parent within this immutable snapshot.
    pub fn parent_of(&self, id: &BlockId) -> Result<&Parent, LookupError> {
        self.store.parent_of(id)
    }

    /// Borrow an exact ordered child list from this snapshot.
    pub fn ordered_children(&self, parent: &Parent) -> Result<&[BlockId], LookupError> {
        self.store.ordered_children(parent)
    }

    pub fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    pub fn root_child_ids(&self) -> &[BlockId] {
        self.store.root_child_ids()
    }

    /// Semantic depth-first preorder, independent of the input table order.
    pub fn blocks(&self) -> &[Block] {
        self.store.preordered_snapshot_blocks()
    }
}

/// An admitted document at a starting revision within its own lineage.
///
/// The caller explicitly provides the logical ID and starting revision for the
/// constructor. This does not import a live revision or define how a session
/// allocates lineage identities. There is no editing API in this slice.
pub struct Document {
    snapshot: Arc<DocumentSnapshot>,
}

impl Document {
    /// Admit a complete typed tree atomically, independent of record order.
    ///
    /// No half-built document is observable. Input block records are consumed
    /// only into an immutable model after uniqueness, reachability, parentage
    /// and structural/text resource guards succeed. General schema rules
    /// and transaction staging remain separate planned slices.
    pub fn try_new(
        document_id: DocumentId,
        revision: Revision,
        root_child_ids: Vec<BlockId>,
        blocks: Vec<Block>,
    ) -> Result<Self, ModelError> {
        let order = validated_order(&root_child_ids, &blocks)?;
        validate_text_budget(&blocks)?;

        // Move each validated record exactly once into semantic order; no
        // second mutable copy of text or partially observable live state.
        let mut records: Vec<_> = blocks.into_iter().map(Some).collect();
        let mut ordered = Vec::with_capacity(records.len());
        for index in order {
            let block = records
                .get_mut(index)
                .and_then(Option::take)
                .ok_or(ModelError::InvalidParent)?;
            ordered.push(block);
        }
        let store = BlockStore::from_validated_order(root_child_ids, ordered)?;
        Ok(Self {
            snapshot: Arc::new(DocumentSnapshot {
                document_id,
                revision,
                store,
            }),
        })
    }

    /// Capture the current immutable view. The returned owned view remains
    /// valid even after this document is dropped.
    pub fn snapshot(&self) -> Arc<DocumentSnapshot> {
        Arc::clone(&self.snapshot)
    }
}

fn validate_text_budget(blocks: &[Block]) -> Result<(), ModelError> {
    let mut total = 0usize;
    for block in blocks {
        if let Some(text) = block.text() {
            let len = text.len();
            if len > MAX_BLOCK_TEXT_BYTES {
                return Err(ModelError::BlockTextBytesExceeded);
            }
            total = total
                .checked_add(len)
                .ok_or(ModelError::DocumentTextBytesExceeded)?;
            if total > MAX_DOCUMENT_TEXT_BYTES {
                return Err(ModelError::DocumentTextBytesExceeded);
            }
        }
    }
    Ok(())
}
