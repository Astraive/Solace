//! Narrow WASM-003 known-document bootstrap. Actual core and codec admission
//! are authoritative; this is not the full WASM-001 dispatch/snapshot/close
//! contract, a durable document, or an opaque-extension editing route.
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::{DecodeDiagnostic, DecodeError},
};
use solace_core::{
    Revision,
    model::{Block, BlockId, BlockProperties, BlockType},
    rich_text::Mark,
    transactions::TransactionSession,
};

/// Initial single owned chunk subset, intentionally narrower than the
/// complete bridge's 128 MiB bulk transfer limit.
pub const BOOTSTRAP_CHUNK_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootstrapError {
    TransferLimit,
    PortableRejected(DecodeDiagnostic),
    InspectionOnly,
    Internal,
    InvalidIdentity,
    MissingBlock,
    InvalidIndex,
    WrongKind,
}

impl BootstrapError {
    /// Finite bootstrap diagnostic code. No raw codec payload or arbitrary
    /// error display crosses this provisional boundary.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TransferLimit => "transfer-limit",
            Self::PortableRejected(_) => "portable-rejected",
            Self::InspectionOnly => "inspection-only",
            Self::Internal => "internal-bootstrap",
            Self::InvalidIdentity => "invalid-identity",
            Self::MissingBlock => "missing-block",
            Self::InvalidIndex => "invalid-index",
            Self::WrongKind => "wrong-kind",
        }
    }
}

/// Small honest known-mark observation (not a mutable mark representation).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BootstrapMarkRun {
    pub start_byte: u32,
    pub end_byte: u32,
    pub bold: bool,
    pub emphasis: bool,
}

/// One owned, known-compatible actual local session. There is no editing
/// method or portable-ID-as-handle in the bootstrap API. Dropping this
/// owner releases its session; multi-handle lifecycle belongs to WASM-004.
pub struct BootstrapDocument {
    session: TransactionSession,
}

impl BootstrapDocument {
    pub fn open_known_portable(source: &[u8]) -> Result<Self, BootstrapError> {
        if source.len() > BOOTSTRAP_CHUNK_BYTES {
            return Err(BootstrapError::TransferLimit);
        }
        match decode_snapshot(source) {
            Ok(DecodedEnvelope::Editable(document)) => {
                let session = TransactionSession::new(document.into_snapshot());
                // Actual decoder assigns the fresh core initial revision.
                if session.context().base_revision != Revision::initial() {
                    return Err(BootstrapError::Internal);
                }
                Ok(Self { session })
            }
            // Unknown optional data is not discarded to manufacture an
            // editable document. The actual decoded object is not retained.
            Ok(DecodedEnvelope::InspectionOnly(_)) => Err(BootstrapError::InspectionOnly),
            Err(DecodeError::Rejected(diagnostic)) => {
                Err(BootstrapError::PortableRejected(diagnostic))
            }
            Err(DecodeError::Internal(_)) => Err(BootstrapError::Internal),
        }
    }

    pub(crate) fn context(&self) -> solace_core::transactions::TransactionContext {
        self.session.context()
    }

    pub fn document_id(&self) -> String {
        let view = self.session.revisioned_snapshot();
        view.context().document_id.as_str().to_owned()
    }

    pub fn is_initial_revision(&self) -> bool {
        self.session.revisioned_snapshot().revision() == Revision::initial()
    }

    pub fn root_count(&self) -> u32 {
        // The admitted CORE-003 model caps all blocks at 100,000, so this
        // actual root count is always an exact u32, not an unbounded cast.
        self.session
            .revisioned_snapshot()
            .view()
            .root_child_ids()
            .len() as u32
    }

    pub fn root_id(&self, index: u32) -> Result<String, BootstrapError> {
        self.session
            .revisioned_snapshot()
            .view()
            .root_child_ids()
            .get(index as usize)
            .map(|id| id.as_str().to_owned())
            .ok_or(BootstrapError::InvalidIndex)
    }

    fn with_block<T>(
        &self,
        id: &str,
        read: impl FnOnce(&Block) -> Result<T, BootstrapError>,
    ) -> Result<T, BootstrapError> {
        let id = BlockId::new(id).map_err(|_| BootstrapError::InvalidIdentity)?;
        let view = self.session.revisioned_snapshot();
        let block = view
            .view()
            .model()
            .lookup(&id)
            .map_err(|_| BootstrapError::MissingBlock)?;
        read(block)
    }

    pub fn block_type(&self, id: &str) -> Result<&'static str, BootstrapError> {
        self.with_block(id, |block| {
            Ok(match block.block_type() {
                BlockType::Group => "group",
                BlockType::Paragraph => "paragraph",
                BlockType::Heading => "heading",
            })
        })
    }

    pub fn child_count(&self, id: &str) -> Result<u32, BootstrapError> {
        self.with_block(id, |block| {
            u32::try_from(block.child_ids().len()).map_err(|_| BootstrapError::Internal)
        })
    }

    pub fn child_id(&self, id: &str, index: u32) -> Result<String, BootstrapError> {
        self.with_block(id, |block| {
            block
                .child_ids()
                .get(index as usize)
                .map(|child| child.as_str().to_owned())
                .ok_or(BootstrapError::InvalidIndex)
        })
    }

    pub fn text(&self, id: &str) -> Result<String, BootstrapError> {
        self.with_block(id, |block| {
            let text = block.text().ok_or(BootstrapError::WrongKind)?;
            if text.len() > BOOTSTRAP_CHUNK_BYTES {
                return Err(BootstrapError::TransferLimit);
            }
            Ok(text.to_owned())
        })
    }

    pub fn heading_level(&self, id: &str) -> Result<u8, BootstrapError> {
        self.with_block(id, |block| match block.properties() {
            BlockProperties::Heading { level } => Ok(level.get()),
            BlockProperties::Empty => Err(BootstrapError::WrongKind),
        })
    }

    pub fn mark_run_count(&self, id: &str) -> Result<u32, BootstrapError> {
        self.with_block(id, |block| {
            let rich = block.rich_text().ok_or(BootstrapError::WrongKind)?;
            u32::try_from(rich.runs().len()).map_err(|_| BootstrapError::Internal)
        })
    }

    pub fn mark_run(&self, id: &str, index: u32) -> Result<BootstrapMarkRun, BootstrapError> {
        self.with_block(id, |block| {
            let rich = block.rich_text().ok_or(BootstrapError::WrongKind)?;
            let run = rich
                .runs()
                .get(index as usize)
                .ok_or(BootstrapError::InvalidIndex)?;
            Ok(BootstrapMarkRun {
                start_byte: u32::try_from(run.start_byte())
                    .map_err(|_| BootstrapError::Internal)?,
                end_byte: u32::try_from(run.end_byte()).map_err(|_| BootstrapError::Internal)?,
                bold: run.marks().contains(Mark::Bold),
                emphasis: run.marks().contains(Mark::Emphasis),
            })
        })
    }
}
