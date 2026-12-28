//! Typed identifiers and known block shapes for the initial model.
//!
//! This first model slice represents the known group, paragraph and heading
//! shapes. It deliberately does not define a public serialization format,
//! live session identity, ID allocation, editing transactions, rich text or
//! extension schemas. Hosts must not treat an admitted model as persistence,
//! permission, or a compatible imported live session.

// Match the admitted portable/bridge candidate identifier byte bound without
// choosing an external Rust representation or ID generation strategy.
const MAX_IDENTIFIER_BYTES: usize = 256;

/// A bounded typed-construction refusal; never carries caller-supplied text
/// or identifiers.
///
/// These are Rust-side reasons, not the encoded public diagnostic schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelError {
    EmptyIdentifier,
    IdentifierTooLong,
    InvalidHeadingLevel,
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
    Paragraph { text: String },
    Heading { level: HeadingLevel, text: String },
}

/// A complete typed block record. A record is not a live document until all
/// records and ordered parent references are admitted together.
#[derive(Clone)]
pub struct Block {
    id: BlockId,
    data: BlockData,
}

impl Block {
    pub fn group(id: BlockId, child_ids: Vec<BlockId>) -> Self {
        Self {
            id,
            data: BlockData::Group { child_ids },
        }
    }

    pub fn paragraph(id: BlockId, text: String) -> Self {
        Self {
            id,
            data: BlockData::Paragraph { text },
        }
    }

    pub fn heading(id: BlockId, level: HeadingLevel, text: String) -> Self {
        Self {
            id,
            data: BlockData::Heading { level, text },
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

    /// Exact scalar text for a text block; containers have no text payload.
    pub fn text(&self) -> Option<&str> {
        match &self.data {
            BlockData::Paragraph { text } | BlockData::Heading { text, .. } => Some(text),
            BlockData::Group { .. } => None,
        }
    }
}
