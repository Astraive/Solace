//! Explicit complete known-schema semantic projection. This is a read of
//! one already committed authority-minted snapshot, not an edit, portable
//! envelope, host adoption, or ordinary compact patch.
use crate::dispatch::BULK_BYTES;
use solace_codec::encode::{EncodeError, SEGMENTATION_PROFILE};
use solace_core::{
    block_schema::CORE_VALIDATION_PROFILE,
    model::{Block, BlockProperties, BlockType},
    rich_text::Mark,
    snapshot::RevisionedSnapshot,
    transactions::TransactionContext,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotEncodeError {
    InconsistentProjection,
    OutputUnavailable,
}
type EncodeResult<T> = Result<T, SnapshotEncodeError>;

pub const CHUNK_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransferKind {
    Snapshot,
    PortableExport,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExchangeError {
    Handle(crate::handles::HandleError),
    Dispatch(crate::handles::DispatchHandleError),
    Busy,
    InvalidTransfer,
    Sequence,
    Incomplete,
    TransferExhausted,
    MissingTarget,
    StaleCapture,
    OutputUnavailable,
    Snapshot(SnapshotEncodeError),
    Encode(EncodeError),
}

/// Factual metadata only. It does not own an engine or grant adoption.
pub struct TransferInfo {
    pub kind: TransferKind,
    pub total: u32,
    pub stamp: Option<u64>,
    pub context: Option<TransactionContext>,
}

/// Same bounded field walk measures first, then emits into one exactly
/// reserved vector. Projected-session accounting is an independent check;
/// it is never a caller-supplied allocation authority.
struct Writer {
    len: usize,
    max: usize,
    out: Option<Vec<u8>>,
}
impl Writer {
    fn measure() -> Self {
        Self {
            len: 0,
            max: BULK_BYTES as usize,
            out: None,
        }
    }
    fn output(size: usize) -> EncodeResult<Self> {
        let mut out = Vec::new();
        out.try_reserve_exact(size)
            .map_err(|_| SnapshotEncodeError::OutputUnavailable)?;
        Ok(Self {
            len: 0,
            max: size,
            out: Some(out),
        })
    }
    fn put(&mut self, value: &[u8]) -> EncodeResult<()> {
        let end = self
            .len
            .checked_add(value.len())
            .filter(|end| *end <= self.max)
            .ok_or(SnapshotEncodeError::InconsistentProjection)?;
        if let Some(out) = &mut self.out {
            if out.len() != self.len || end > out.capacity() {
                return Err(SnapshotEncodeError::InconsistentProjection);
            }
            out.extend_from_slice(value);
        }
        self.len = end;
        Ok(())
    }
    fn byte(&mut self, value: u8) -> EncodeResult<()> {
        self.put(&[value])
    }
    fn u16(&mut self, value: u16) -> EncodeResult<()> {
        self.put(&value.to_le_bytes())
    }
    fn u32(&mut self, value: u32) -> EncodeResult<()> {
        self.put(&value.to_le_bytes())
    }
    fn u64(&mut self, value: u64) -> EncodeResult<()> {
        self.put(&value.to_le_bytes())
    }
    fn size(&mut self, n: usize) -> EncodeResult<()> {
        self.u32(u32::try_from(n).map_err(|_| SnapshotEncodeError::InconsistentProjection)?)
    }
    fn identity(&mut self, value: &str) -> EncodeResult<()> {
        if value.is_empty() || value.len() > 256 {
            return Err(SnapshotEncodeError::InconsistentProjection);
        }
        self.u16(
            u16::try_from(value.len()).map_err(|_| SnapshotEncodeError::InconsistentProjection)?,
        )?;
        self.put(value.as_bytes())
    }
    fn text(&mut self, value: &str) -> EncodeResult<()> {
        self.size(value.len())?;
        self.put(value.as_bytes())
    }
    fn finish(self) -> EncodeResult<Vec<u8>> {
        let out = self
            .out
            .ok_or(SnapshotEncodeError::InconsistentProjection)?;
        if self.len != self.max || out.len() != self.len {
            return Err(SnapshotEncodeError::InconsistentProjection);
        }
        Ok(out)
    }
}

fn row(w: &mut Writer, block: &Block) -> EncodeResult<()> {
    w.identity(block.id().as_str())?;
    let (kind, level, text) = match (block.block_type(), block.properties(), block.rich_text()) {
        (BlockType::Group, BlockProperties::Empty, None) => (0, 0, None),
        (BlockType::Paragraph, BlockProperties::Empty, Some(text)) => (1, 0, Some(text)),
        (BlockType::Heading, BlockProperties::Heading { level }, Some(text)) => {
            (2, level.get(), Some(text))
        }
        _ => return Err(SnapshotEncodeError::InconsistentProjection),
    };
    w.byte(kind)?;
    w.byte(level)?;
    w.size(block.child_ids().len())?;
    for child in block.child_ids() {
        w.identity(child.as_str())?;
    }
    if let Some(text) = text {
        w.text(text.text())?;
        w.size(text.runs().len())?;
        for run in text.runs() {
            w.size(run.start_byte())?;
            w.size(run.end_byte())?;
            let bits = u8::from(run.marks().contains(Mark::Bold))
                | (u8::from(run.marks().contains(Mark::Emphasis)) << 1);
            if bits == 0 {
                return Err(SnapshotEncodeError::InconsistentProjection);
            }
            w.byte(bits)?;
        }
    } else {
        w.u32(0)?;
        w.u32(0)?;
    }
    Ok(())
}
fn write(
    w: &mut Writer,
    captured: &RevisionedSnapshot,
    stamp: u64,
    total: usize,
) -> EncodeResult<()> {
    let context = captured.context();
    let view = captured.view();
    if stamp == 0
        || captured.revision() != view.revision()
        || context.document_id != *view.model().document_id()
        || context.schema_identity != *view.schema_identity()
        || context.validation_profile != view.validation_profile()
        || context.schema_identity.id() != "solace.review-core"
        || context.schema_identity.version() != 1
        || context.validation_profile != CORE_VALIDATION_PROFILE
    {
        return Err(SnapshotEncodeError::InconsistentProjection);
    }
    w.put(b"SPS1")?;
    w.u16(1)?;
    w.u16(0)?;
    w.size(total)?;
    w.u64(stamp)?;
    w.identity(context.document_id.as_str())?;
    w.identity(context.schema_identity.id())?;
    w.u32(context.schema_identity.version())?;
    w.identity(&context.validation_profile)?;
    w.identity(SEGMENTATION_PROFILE)?;
    w.put(&captured.revision().bridge_v1_bytes())?;
    w.size(view.root_child_ids().len())?;
    for id in view.root_child_ids() {
        w.identity(id.as_str())?;
    }
    w.size(view.blocks().len())?;
    for block in view.blocks() {
        row(w, block)?;
    }
    Ok(())
}

/// Native read-only framing; authoritative registry code supplies stamp
/// and exact current projected-session cache from the same owner borrow.
pub fn encode_projection(
    captured: &RevisionedSnapshot,
    stamp: u64,
    cached_projection_bytes: u64,
) -> EncodeResult<Vec<u8>> {
    let mut measured = Writer::measure();
    write(&mut measured, captured, stamp, 0)?;
    let size = measured.len;
    if u64::try_from(size).ok() != Some(cached_projection_bytes) {
        return Err(SnapshotEncodeError::InconsistentProjection);
    }
    let mut output = Writer::output(size)?;
    write(&mut output, captured, stamp, size)?;
    output.finish()
}
