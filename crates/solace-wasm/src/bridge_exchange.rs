//! Explicit complete known-schema semantic projection. This is a read of
//! one already committed authority-minted snapshot, not an edit, portable
//! envelope, host adoption, or ordinary compact patch.
use crate::dispatch::BULK_BYTES;
use solace_codec::{
    decode_error::DecodeError,
    encode::{
        ENCODING, EncodeError, EncodeTarget, FORMAT, FORMAT_VERSION, PortableLimit,
        SEGMENTATION_PROFILE,
    },
    import_preview::{
        Coverage, PreviewOutcome, PreviewReportLimit, SourceDigestStatus, ValidatedCurrentIdentity,
        preview_import,
    },
};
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
    PortableUpload,
    PendingImport,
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
    BulkLimit,
    ChunkLimit,
    ChunkExtent,
    MissingTarget,
    StaleCapture,
    OutputUnavailable,
    Snapshot(SnapshotEncodeError),
    Encode(EncodeError),
}

/// Only finite native assessment metadata, never source names, raw
/// findings, document text, an editable model, or a permission to import.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PreviewSummary {
    pub outcome: PreviewOutcome,
    pub coverage: Coverage,
    pub diagnostic: Option<DecodeError>,
    pub report_limit: Option<PreviewReportLimit>,
    pub identity: Option<ValidatedCurrentIdentity>,
    pub source_byte_length: usize,
    pub digest_status: SourceDigestStatus,
    pub finding_count: usize,
    pub pending_known: bool,
}

pub(crate) fn summarize_preview(source: &[u8]) -> PreviewSummary {
    let actual = preview_import(source);
    let identity = actual.validated_current_identity();
    let outcome = actual.outcome();
    let coverage = actual.coverage();
    let diagnostic = actual.diagnostic();
    let report_limit = actual.report_limit();
    // Native inspection/preservation is a distinct actual disposition,
    // not a grant for the known-only projected host to edit or discard it.
    let pending_known = outcome == PreviewOutcome::ValidatedCompatible
        && coverage == Coverage::Complete
        && diagnostic.is_none()
        && report_limit.is_none()
        && identity.is_some_and(|i| {
            i.format == FORMAT
                && i.format_version == FORMAT_VERSION
                && i.encoding == ENCODING
                && i.schema_id == "solace.review-core"
                && i.schema_version == 1
                && i.validation_profile == CORE_VALIDATION_PROFILE
                && i.segmentation_profile == SEGMENTATION_PROFILE
                && i.required_features == 0
                && i.optional_features == 0
        });
    PreviewSummary {
        outcome,
        coverage,
        diagnostic,
        report_limit,
        identity,
        source_byte_length: actual.source_byte_length(),
        digest_status: actual.source_digest_status(),
        finding_count: actual.finding_count(),
        pending_known,
    }
}

/// Explicit import destination as a current known portable identity. The
/// source itself is evaluated only by the real shared preview/decode.
pub(crate) fn known_import_target(target: Option<EncodeTarget<'_>>) -> Result<(), ExchangeError> {
    let target = target.ok_or(ExchangeError::MissingTarget)?;
    if target.format != FORMAT {
        return Err(ExchangeError::Encode(EncodeError::UnsupportedFormat));
    }
    if target.format_version != FORMAT_VERSION {
        return Err(ExchangeError::Encode(EncodeError::UnsupportedFormatVersion));
    }
    if target.encoding != ENCODING {
        return Err(ExchangeError::Encode(EncodeError::UnsupportedEncoding));
    }
    // The explicit native bridge target policy retains the shared
    // portable feature-count/identity refusal order before meaning.
    let feature_count = target
        .required_features
        .len()
        .checked_add(target.optional_features.len())
        .filter(|n| *n <= PortableLimit::Features.maximum())
        .ok_or(ExchangeError::Encode(EncodeError::Limit(
            PortableLimit::Features,
        )))?;
    debug_assert!(feature_count <= PortableLimit::Features.maximum());
    for token in target
        .required_features
        .iter()
        .chain(target.optional_features)
    {
        if token.len() > PortableLimit::IdentityBytes.maximum() {
            return Err(ExchangeError::Encode(EncodeError::Limit(
                PortableLimit::IdentityBytes,
            )));
        }
    }
    if !target.required_features.is_empty() {
        return Err(ExchangeError::Encode(
            EncodeError::UnsupportedRequiredFeature,
        ));
    }
    if !target.optional_features.is_empty() {
        return Err(ExchangeError::Encode(
            EncodeError::OpaqueExtensionPreservationRequired,
        ));
    }
    Ok(())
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
