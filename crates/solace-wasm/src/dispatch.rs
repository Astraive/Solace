//! Actual narrow SDP1 command translation into one projected core
//! transaction. Complete bounded input is admitted before staging.
//! No renderer, persistent state, compact response or snapshot encoder.
use crate::handles::{RetainedSelectionError, RetainedSelectionWireError};
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{CORE_VALIDATION_PROFILE, PropertyValue, SchemaBoundSnapshot, SchemaIdentity},
    block_store::Parent,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockType, DocumentId, HeadingLevel},
    projection_budget::{
        ProjectedTransactionError, ProjectedTransactionSession, ProjectionAdmissionError,
        ProjectionBudget,
    },
    property_edits::PropertyChange,
    public_errors::PublicError,
    rich_text::{Mark, MarkSpan, RichText, RichTextError},
    selection_mapping::{AnchorRequest, SelectionRequest, SelectionTransactionOutcome},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{Operation, TransactionBatch, TransactionContext},
    undo::HistoryIntent,
};
use std::collections::BTreeSet;

pub const COMMAND_BYTES: usize = 67_108_864;
pub const BULK_BYTES: u64 = 134_217_728;
pub const BRIDGE_PROFILE: &str = "wasm-bridge-v1";
const SEGMENTATION: &str = "uax29-17.0.0-default-egc";
const IDENTITY_BYTES: usize = 256;
const OPERATIONS: usize = 1024;
const PAYLOAD_BYTES: usize = 8_388_608;
const BLOCK_TEXT_BYTES: usize = 1_048_576;
const PROPERTY_DEPTH: usize = 32;
const SAFE_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WireDiagnostic {
    class: &'static str,
    reason: &'static str,
    profile: &'static str,
    operation_index: Option<usize>,
    limit: Option<(&'static str, u64)>,
}
impl WireDiagnostic {
    const fn known(class: &'static str, reason: &'static str, profile: &'static str) -> Self {
        Self {
            class,
            reason,
            profile,
            operation_index: None,
            limit: None,
        }
    }
    const fn quota(profile: &'static str, id: &'static str, maximum: u64) -> Self {
        Self {
            limit: Some((id, maximum)),
            ..Self::known("quota-rejected", "limit-exceeded", profile)
        }
    }
    fn at(mut self, index: usize) -> Self {
        // Whole-batch supplied-input quotas are envelope-level.
        if !matches!(
            self.limit,
            Some(("batch-operations" | "batch-payload-bytes", _))
        ) {
            self.operation_index = Some(index);
        }
        self
    }
    pub const fn class(self) -> &'static str {
        self.class
    }
    pub const fn reason(self) -> &'static str {
        self.reason
    }
    pub const fn profile(self) -> &'static str {
        self.profile
    }
    pub const fn operation_index(self) -> Option<usize> {
        self.operation_index
    }
    pub const fn limit(self) -> Option<(&'static str, u64)> {
        self.limit
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DispatchError {
    Wire(WireDiagnostic),
    Core(PublicError),
    Projection(ProjectionAdmissionError),
}
impl From<WireDiagnostic> for DispatchError {
    fn from(error: WireDiagnostic) -> Self {
        Self::Wire(error)
    }
}
type ReadResult<T> = Result<T, WireDiagnostic>;
fn shape() -> WireDiagnostic {
    WireDiagnostic::known("malformed-data", "invalid-field-shape", BRIDGE_PROFILE)
}
fn scalar() -> WireDiagnostic {
    WireDiagnostic::known("malformed-data", "invalid-scalar-encoding", BRIDGE_PROFILE)
}
fn unsupported(reason: &'static str) -> WireDiagnostic {
    WireDiagnostic::known("schema-mismatch", reason, BRIDGE_PROFILE)
}
fn semantic(class: &'static str, reason: &'static str) -> WireDiagnostic {
    WireDiagnostic::known(class, reason, CORE_VALIDATION_PROFILE)
}
fn core_quota(id: &'static str, maximum: usize) -> WireDiagnostic {
    WireDiagnostic::quota(CORE_VALIDATION_PROFILE, id, maximum as u64)
}

struct Reader<'a> {
    remaining: &'a [u8],
}
impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { remaining: bytes }
    }
    fn take(&mut self, n: usize) -> ReadResult<&'a [u8]> {
        if n > self.remaining.len() {
            return Err(shape());
        }
        let (value, rest) = self.remaining.split_at(n);
        self.remaining = rest;
        Ok(value)
    }
    fn array<const N: usize>(&mut self) -> ReadResult<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| shape())
    }
    fn byte(&mut self) -> ReadResult<u8> {
        Ok(self.array::<1>()?[0])
    }
    fn u16(&mut self) -> ReadResult<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    fn u32(&mut self) -> ReadResult<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    fn u64(&mut self) -> ReadResult<u64> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    fn i64(&mut self) -> ReadResult<i64> {
        Ok(i64::from_le_bytes(self.array()?))
    }
    fn size(&mut self) -> ReadResult<usize> {
        usize::try_from(self.u32()?).map_err(|_| shape())
    }
    fn identity(&mut self) -> ReadResult<&'a str> {
        let n = usize::from(self.u16()?);
        let bytes = self.take(n)?;
        if n > IDENTITY_BYTES {
            return Err(WireDiagnostic::quota(
                BRIDGE_PROFILE,
                "bridge-identity-bytes",
                IDENTITY_BYTES as u64,
            ));
        }
        if n == 0 {
            return Err(shape());
        }
        std::str::from_utf8(bytes).map_err(|_| scalar())
    }
    fn block(&mut self) -> ReadResult<BlockId> {
        BlockId::new(self.identity()?).map_err(|_| shape())
    }
    fn text(&mut self) -> ReadResult<&'a str> {
        let n = self.size()?;
        std::str::from_utf8(self.take(n)?).map_err(|_| scalar())
    }
    fn end(self) -> ReadResult<()> {
        if self.remaining.is_empty() {
            Ok(())
        } else {
            Err(shape())
        }
    }
    fn available_entries(&self, count: usize, min_bytes: usize) -> ReadResult<()> {
        if count > self.remaining.len() / min_bytes {
            Err(shape())
        } else {
            Ok(())
        }
    }
}

#[derive(Default)]
struct Payload {
    used: usize,
}
impl Payload {
    fn charge(&mut self, n: usize) -> ReadResult<()> {
        self.used = self
            .used
            .checked_add(n)
            .filter(|v| *v <= PAYLOAD_BYTES)
            .ok_or_else(|| core_quota("batch-payload-bytes", PAYLOAD_BYTES))?;
        Ok(())
    }
    fn minimum(&self, count: usize, each: usize) -> ReadResult<()> {
        if count > (PAYLOAD_BYTES - self.used) / each {
            Err(core_quota("batch-payload-bytes", PAYLOAD_BYTES))
        } else {
            Ok(())
        }
    }
    fn key(&mut self, key: &str) -> ReadResult<()> {
        self.charge(1)?;
        self.charge(key.len())
    }
}

fn kind(reader: &mut Reader<'_>) -> ReadResult<BlockType> {
    match reader.byte()? {
        0 => Ok(BlockType::Group),
        1 => Ok(BlockType::Paragraph),
        2 => Ok(BlockType::Heading),
        _ => Err(semantic("schema-mismatch", "unknown-block-type")),
    }
}
fn parent(reader: &mut Reader<'_>) -> ReadResult<Parent> {
    match reader.byte()? {
        0 => Ok(Parent::Root),
        1 => Ok(Parent::Block(reader.block()?)),
        _ => Err(shape()),
    }
}
fn rich_error(error: RichTextError) -> WireDiagnostic {
    match error {
        RichTextError::BlockTextBytesExceeded => core_quota("block-text-bytes", BLOCK_TEXT_BYTES),
        RichTextError::InvalidInterval => semantic("invalid-range", "invalid-interval"),
        RichTextError::OffsetOutsideText => semantic("invalid-range", "offset-outside-text"),
        RichTextError::NotScalarBoundary => semantic("invalid-range", "not-scalar-boundary"),
        RichTextError::NotGraphemeBoundary => semantic("invalid-range", "not-grapheme-boundary"),
    }
}
fn mark_bits(run: &solace_core::rich_text::MarkRun) -> u8 {
    u8::from(run.marks().contains(Mark::Bold))
        | (u8::from(run.marks().contains(Mark::Emphasis)) << 1)
}
fn inserted_block(reader: &mut Reader<'_>, meter: &mut Payload) -> ReadResult<Block> {
    let id = reader.block()?;
    let kind = kind(reader)?;
    let level = reader.byte()?;
    let text = reader.text()?;
    if text.len() > BLOCK_TEXT_BYTES {
        return Err(core_quota("block-text-bytes", BLOCK_TEXT_BYTES));
    }
    meter.charge(text.len())?;
    meter.charge(if kind == BlockType::Heading { 16 } else { 1 })?;
    let count = reader.size()?;
    if count > text.len() {
        return Err(shape());
    }
    reader.available_entries(count, 9)?;
    let raw_runs = reader.take(count.checked_mul(9).ok_or_else(shape)?)?;
    if kind == BlockType::Group {
        if level != 0 || !text.is_empty() || count != 0 {
            return Err(shape());
        }
        return Ok(Block::group(id, vec![]));
    }
    let level = match kind {
        BlockType::Heading => Some(
            HeadingLevel::new(level)
                .map_err(|_| semantic("schema-mismatch", "invalid-property"))?,
        ),
        BlockType::Paragraph if level == 0 => None,
        _ => return Err(shape()),
    };
    let mut runs = Reader::new(raw_runs);
    let mut previous_end = 0;
    let mut previous_bits = 0;
    let mut spans = Vec::new();
    for _ in 0..count {
        let start = runs.size()?;
        let end = runs.size()?;
        let bits = runs.byte()?;
        if start >= end
            || end > text.len()
            || start < previous_end
            || !(1..=3).contains(&bits)
            || (start == previous_end && previous_bits == bits)
        {
            return Err(shape());
        }
        if bits & 1 != 0 {
            spans.push(MarkSpan::new(start, end, Mark::Bold));
        }
        if bits & 2 != 0 {
            spans.push(MarkSpan::new(start, end, Mark::Emphasis));
        }
        previous_end = end;
        previous_bits = bits;
    }
    let rich = RichText::try_new(text.to_owned(), spans).map_err(rich_error)?;
    // The wire's sparse runs are already canonical, not overlapping input
    // spans to be silently normalized by the bridge.
    if rich.runs().len() != count {
        return Err(shape());
    }
    let mut expected = Reader::new(raw_runs);
    for run in rich.runs() {
        if run.start_byte() != expected.size()?
            || run.end_byte() != expected.size()?
            || mark_bits(run) != expected.byte()?
        {
            return Err(shape());
        }
    }
    Ok(match level {
        Some(level) => Block::heading_with_marks(id, level, rich),
        None => Block::paragraph_with_marks(id, rich),
    })
}
fn depth(next: usize) -> ReadResult<()> {
    if next > PROPERTY_DEPTH {
        Err(core_quota("property-depth", PROPERTY_DEPTH))
    } else {
        Ok(())
    }
}
fn property_value(
    reader: &mut Reader<'_>,
    meter: &mut Payload,
    enclosing: usize,
) -> ReadResult<PropertyValue> {
    match reader.byte()? {
        0 => {
            meter.charge(1)?;
            Ok(PropertyValue::Null)
        }
        1 => {
            meter.charge(1)?;
            Ok(PropertyValue::Boolean(false))
        }
        2 => {
            meter.charge(1)?;
            Ok(PropertyValue::Boolean(true))
        }
        3 => {
            let n = reader.i64()?;
            if !(-SAFE_INTEGER..=SAFE_INTEGER).contains(&n) {
                return Err(semantic("malformed-data", "invalid-field-shape"));
            }
            meter.charge(9)?;
            Ok(PropertyValue::Integer(n))
        }
        4 => {
            let s = reader.text()?;
            meter.charge(1)?;
            meter.charge(s.len())?;
            Ok(PropertyValue::Text(s.to_owned()))
        }
        5 => {
            let next = enclosing + 1;
            depth(next)?;
            meter.charge(1)?;
            let count = reader.size()?;
            reader.available_entries(count, 1)?;
            meter.minimum(count, 1)?;
            let mut items = Vec::new();
            for _ in 0..count {
                items.push(property_value(reader, meter, next)?);
            }
            Ok(PropertyValue::Array(items))
        }
        6 => {
            let next = enclosing + 1;
            depth(next)?;
            meter.charge(1)?;
            let count = reader.size()?;
            reader.available_entries(count, 4)?;
            meter.minimum(count, 3)?;
            let mut entries = Vec::new();
            let mut keys = BTreeSet::new();
            for _ in 0..count {
                let key = reader.identity()?;
                meter.key(key)?;
                if !keys.insert(key) {
                    return Err(semantic("malformed-data", "duplicate-property-key"));
                }
                entries.push((key.to_owned(), property_value(reader, meter, next)?));
            }
            Ok(PropertyValue::Record(entries))
        }
        _ => Err(shape()),
    }
}
fn properties(reader: &mut Reader<'_>, meter: &mut Payload) -> ReadResult<Vec<PropertyChange>> {
    meter.charge(1)?;
    let count = reader.size()?;
    reader.available_entries(count, 4)?;
    meter.minimum(count, 2)?;
    let mut entries = Vec::new();
    let mut keys = BTreeSet::new();
    for _ in 0..count {
        let tag = reader.byte()?;
        let key = reader.identity()?;
        meter.key(key)?;
        if !keys.insert(key) {
            return Err(semantic("malformed-data", "duplicate-property-key"));
        }
        entries.push(match tag {
            0 => PropertyChange::Set {
                key: key.into(),
                value: property_value(reader, meter, 1)?,
            },
            1 => PropertyChange::Unset { key: key.into() },
            _ => return Err(shape()),
        });
    }
    Ok(entries)
}
fn operation(tag: u8, body: &[u8], meter: &mut Payload) -> ReadResult<Operation> {
    let mut r = Reader::new(body);
    let operation = match tag {
        1 => Operation::Insert {
            parent: parent(&mut r)?,
            index: r.size()?,
            block: inserted_block(&mut r, meter)?,
        },
        2 => Operation::Delete {
            target: match parent(&mut r)? {
                Parent::Root => DeletionTarget::Root,
                Parent::Block(id) => DeletionTarget::Block(id),
            },
        },
        3 => Operation::Move {
            target: match parent(&mut r)? {
                Parent::Root => MoveTarget::Root,
                Parent::Block(id) => MoveTarget::Block(id),
            },
            parent: parent(&mut r)?,
            index: r.size()?,
        },
        4 => {
            let target = r.block()?;
            let start_byte = r.i64()?;
            let end_byte = r.i64()?;
            let text = r.text()?;
            meter.charge(text.len())?;
            Operation::ReplaceText {
                target,
                start_byte,
                end_byte,
                text: text.to_owned(),
            }
        }
        5 => Operation::EditMark {
            target: r.block()?,
            start_byte: r.i64()?,
            end_byte: r.i64()?,
            mark: r.identity()?.to_owned(),
            action: match r.byte()? {
                0 => MarkEditAction::Apply,
                1 => MarkEditAction::Remove,
                _ => return Err(shape()),
            },
        },
        6 => Operation::UpdateProperties {
            target: r.block()?,
            patch: properties(&mut r, meter)?,
        },
        7 => Operation::Split {
            target: r.block()?,
            split_byte: r.i64()?,
            new_id: r.block()?,
            second_type: kind(&mut r)?,
        },
        8 => Operation::Join {
            left: r.block()?,
            right: r.block()?,
            survivor: r.block()?,
        },
        _ => return Err(unsupported("unsupported-bridge-command")),
    };
    r.end()?;
    Ok(operation)
}
fn anchor(reader: &mut Reader<'_>, context: &TransactionContext) -> ReadResult<AnchorRequest> {
    let block = reader.block()?;
    let unit = match reader.byte()? {
        0 => OffsetUnit::Utf8Byte,
        1 => OffsetUnit::Utf16CodeUnit,
        2 => OffsetUnit::GraphemeOrdinal,
        _ => return Err(semantic("invalid-range", "invalid-offset-unit")),
    };
    let value = reader.i64()?;
    let affinity = match reader.byte()? {
        0 => Affinity::Before,
        1 => Affinity::After,
        _ => return Err(shape()),
    };
    Ok(AnchorRequest::new(
        context.clone(),
        block,
        TextOffset::new(unit, value),
        affinity,
    ))
}
// Separate bounded native retained-selection read requests. The old SDP1
// command decoder and its validation order remain unchanged. The registry
// supplies the genuine current owner context and stamp before this body is
// inspected; serialized identities only corroborate them.
fn retained_wire_shape(_: WireDiagnostic) -> RetainedSelectionWireError {
    RetainedSelectionWireError::MalformedRequest
}

fn retained_wire_reader<'a>(
    bytes: &'a [u8],
    current: &TransactionContext,
    stamp: u64,
) -> Result<Reader<'a>, RetainedSelectionWireError> {
    use RetainedSelectionWireError as Error;
    if bytes.len() > CONTROL_BYTES {
        return Err(Error::ExtentLimit);
    }
    let mut reader = Reader::new(bytes);
    if reader.take(4).map_err(retained_wire_shape)? != b"SRQ1" {
        return Err(Error::UnsupportedContract);
    }
    if reader.u16().map_err(retained_wire_shape)? != 1 {
        return Err(Error::UnsupportedVersion);
    }
    if reader.u16().map_err(retained_wire_shape)? != 0
        || reader.size().map_err(retained_wire_shape)? != bytes.len()
    {
        return Err(Error::MalformedRequest);
    }
    let declared_stamp = reader.u64().map_err(retained_wire_shape)?;
    let document = reader.identity().map_err(retained_wire_shape)?;
    let schema = reader.identity().map_err(retained_wire_shape)?;
    let schema_version = reader.u32().map_err(retained_wire_shape)?;
    let profile = reader.identity().map_err(retained_wire_shape)?;
    let segmentation = reader.identity().map_err(retained_wire_shape)?;
    let revision = Revision::from_bridge_v1_bytes(reader.array().map_err(retained_wire_shape)?);
    if declared_stamp != stamp
        || document != current.document_id.as_str()
        || schema != current.schema_identity.id()
        || schema_version != current.schema_identity.version()
        || profile != current.validation_profile.as_str()
        || segmentation != SEGMENTATION
        || revision != current.base_revision
    {
        return Err(Error::Registry(RetainedSelectionError::StaleCurrent));
    }
    Ok(reader)
}

pub(crate) fn decode_retained_registration(
    bytes: &[u8],
    current: &TransactionContext,
    stamp: u64,
) -> Result<SelectionRequest, RetainedSelectionWireError> {
    use RetainedSelectionWireError as Error;
    let mut reader = retained_wire_reader(bytes, current, stamp)?;
    if reader.byte().map_err(retained_wire_shape)? != 0 {
        return Err(Error::UnsupportedAction);
    }
    let request = match reader.byte().map_err(retained_wire_shape)? {
        1 => SelectionRequest::Caret(anchor(&mut reader, current).map_err(retained_wire_shape)?),
        2 => SelectionRequest::Range {
            anchor: anchor(&mut reader, current).map_err(retained_wire_shape)?,
            focus: anchor(&mut reader, current).map_err(retained_wire_shape)?,
        },
        _ => return Err(Error::MalformedRequest),
    };
    reader.end().map_err(retained_wire_shape)?;
    Ok(request)
}

pub(crate) fn decode_retained_map(
    bytes: &[u8],
    current: &TransactionContext,
    stamp: u64,
) -> Result<(), RetainedSelectionWireError> {
    let mut reader = retained_wire_reader(bytes, current, stamp)?;
    if reader.byte().map_err(retained_wire_shape)? != 1 {
        return Err(RetainedSelectionWireError::UnsupportedAction);
    }
    reader.end().map_err(retained_wire_shape)
}

struct Decoded {
    batch: TransactionBatch,
    selection: SelectionRequest,
    intent: HistoryIntent,
}
fn decode(
    bytes: &[u8],
    mut context: TransactionContext,
    stamp: u64,
    session: &ProjectedTransactionSession,
) -> Result<Decoded, DispatchError> {
    if bytes.len() > COMMAND_BYTES {
        return Err(WireDiagnostic::quota(
            BRIDGE_PROFILE,
            "bridge-command-bytes",
            COMMAND_BYTES as u64,
        )
        .into());
    }
    let mut r = Reader::new(bytes);
    if r.take(4)? != b"SDP1" {
        return Err(unsupported("unsupported-bridge-contract").into());
    }
    if r.u16()? != 1 {
        return Err(unsupported("unsupported-bridge-contract").into());
    }
    if r.u16()? != 0 || r.size()? != bytes.len() {
        return Err(shape().into());
    }
    let actual_stamp = r.u64()?;
    let document = DocumentId::new(r.identity()?).map_err(|_| shape())?;
    let schema_name = r.identity()?;
    let schema = SchemaIdentity::new(schema_name, r.u32()?).map_err(|_| shape())?;
    let profile = r.identity()?;
    let segmentation = r.identity()?;
    let revision = Revision::from_bridge_v1_bytes(r.array()?);
    context.document_id = document;
    context.schema_identity = schema;
    context.validation_profile = profile.into();
    context.base_revision = revision;
    if segmentation != SEGMENTATION {
        return Err(unsupported("unsupported-bridge-contract").into());
    }
    // The asserted lineage comes from an actual owner-checked native key.
    // A serialized stamp only corroborates that context, never creates one.
    if actual_stamp != stamp {
        return Err(
            WireDiagnostic::known("invalid-target", "wrong-document", BRIDGE_PROFILE).into(),
        );
    }
    session
        .validate_context(&context)
        .map_err(|error| DispatchError::Core(PublicError::from(error)))?;
    let intent = match r.byte()? {
        0 => HistoryIntent::Command,
        1 => HistoryIntent::Typing { run: r.u64()? },
        2 => HistoryIntent::CompositionCommit,
        3 => HistoryIntent::External,
        _ => return Err(shape().into()),
    };
    let selection = match r.byte()? {
        0 => SelectionRequest::Unrequested,
        1 => SelectionRequest::Caret(anchor(&mut r, &context)?),
        2 => SelectionRequest::Range {
            anchor: anchor(&mut r, &context)?,
            focus: anchor(&mut r, &context)?,
        },
        _ => return Err(shape().into()),
    };
    let count = usize::from(r.u16()?);
    if count > OPERATIONS {
        return Err(core_quota("batch-operations", OPERATIONS).into());
    }
    let mut meter = Payload::default();
    let mut operations = Vec::new();
    for index in 0..count {
        let tag = r.byte().map_err(|e| e.at(index))?;
        let n = r.size().map_err(|e| e.at(index))?;
        let body = r.take(n).map_err(|e| e.at(index))?;
        operations.push(operation(tag, body, &mut meter).map_err(|e| e.at(index))?);
    }
    r.end()?;
    Ok(Decoded {
        batch: TransactionBatch {
            context,
            operations,
        },
        selection,
        intent,
    })
}

/// The trusted adapter fixes the exact known SPS1 representation: the
/// context/count header plus 18 bytes per row, two copies of each ID byte
/// (one row and one incoming root/child reference), raw UTF-8, nine bytes
/// per canonical mark run. Complete explicit capture remains a later
/// capability; this is its exact proposed representability proof.
pub fn projection_budget_for(
    snapshot: &SchemaBoundSnapshot,
) -> Result<ProjectionBudget, DispatchError> {
    let id_bytes = |s: &str| u64::try_from(s.len()).ok().and_then(|n| n.checked_add(2));
    let header = 12u64
        .checked_add(8)
        .and_then(|n| n.checked_add(id_bytes(snapshot.model().document_id().as_str())?))
        .and_then(|n| n.checked_add(id_bytes(snapshot.schema_identity().id())?))
        .and_then(|n| n.checked_add(4))
        .and_then(|n| n.checked_add(id_bytes(snapshot.validation_profile())?))
        .and_then(|n| n.checked_add(id_bytes(SEGMENTATION)?))
        .and_then(|n| n.checked_add(8 + 4 + 4))
        .ok_or(DispatchError::Projection(
            ProjectionAdmissionError::UnsupportedProjection,
        ))?;
    Ok(ProjectionBudget::new(BULK_BYTES, header, 18, 2, 1, 9))
}

/// One actual authoritative application. The result stays an immutable
/// native outcome until the scoped host response adapter consumes it.
pub fn execute_dispatch(
    session: &mut ProjectedTransactionSession,
    asserted_lineage: TransactionContext,
    stamp: u64,
    bytes: &[u8],
) -> Result<SelectionTransactionOutcome, DispatchError> {
    let decoded = decode(bytes, asserted_lineage, stamp, session)?;
    session
        .apply_with_history(decoded.batch, decoded.selection, decoded.intent)
        .map_err(|error| match error {
            ProjectedTransactionError::Core(error) => DispatchError::Core(PublicError::from(error)),
            ProjectedTransactionError::Projection(error) => DispatchError::Projection(error),
        })
}

pub(crate) const CONTROL_BYTES: usize = 4096;
/// Narrow SDA1 control: tag0 NoChange, 1 accepted requiring explicit
/// recovery, 2 current context read. Never an ordinary delta or capture.
/// All variable field extents are measured before writing into reserved
/// bounded space; after an actual commit a failure is uncertain, not a
/// false rejection of the committed transition.
pub(crate) fn write_control(
    out: &mut Vec<u8>,
    tag: u8,
    stamp: u64,
    context: &TransactionContext,
    next: Revision,
) -> Option<()> {
    let fields = [
        context.document_id.as_str(),
        context.schema_identity.id(),
        context.validation_profile.as_str(),
        SEGMENTATION,
    ];
    let mut total = 8usize + 8 + 4 + 8 + 8;
    for s in fields {
        if s.is_empty() || s.len() > IDENTITY_BYTES {
            return None;
        }
        total = total.checked_add(2)?.checked_add(s.len())?;
    }
    if total > CONTROL_BYTES || out.capacity() < CONTROL_BYTES || !out.is_empty() {
        return None;
    }
    out.extend_from_slice(b"SDA1");
    out.extend([1, tag]);
    out.extend_from_slice(&u16::try_from(total).ok()?.to_le_bytes());
    out.extend_from_slice(&stamp.to_le_bytes());
    let field = |out: &mut Vec<u8>, s: &str| {
        out.extend_from_slice(&(s.len() as u16).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    };
    field(out, fields[0]);
    field(out, fields[1]);
    out.extend_from_slice(&context.schema_identity.version().to_le_bytes());
    field(out, fields[2]);
    field(out, fields[3]);
    out.extend_from_slice(&context.base_revision.bridge_v1_bytes());
    out.extend_from_slice(&next.bridge_v1_bytes());
    if out.len() != total {
        return None;
    }
    Some(())
}

// Separate bounded SHQ1 admission. The established SDP1 decoder is unchanged.
#[cfg(feature = "ordinary-history-replay")]
pub(crate) fn decode_history_request(
    bytes: &[u8],
    mut context: TransactionContext,
    stamp: u64,
    session: &ProjectedTransactionSession,
) -> Result<(TransactionContext, crate::bridge_history::HistoryAction), DispatchError> {
    use crate::bridge_history::HistoryAction;
    if bytes.len() > CONTROL_BYTES {
        return Err(WireDiagnostic::quota(
            BRIDGE_PROFILE,
            "bridge-history-control-bytes",
            CONTROL_BYTES as u64,
        )
        .into());
    }
    let mut r = Reader::new(bytes);
    if r.take(4)? != b"SHQ1" || r.u16()? != 1 {
        return Err(unsupported("unsupported-bridge-contract").into());
    }
    if r.u16()? != 0 || r.size()? != bytes.len() {
        return Err(shape().into());
    }
    let actual_stamp = r.u64()?;
    context.document_id = DocumentId::new(r.identity()?).map_err(|_| shape())?;
    let schema_name = r.identity()?;
    context.schema_identity = SchemaIdentity::new(schema_name, r.u32()?).map_err(|_| shape())?;
    context.validation_profile = r.identity()?.into();
    if r.identity()? != SEGMENTATION {
        return Err(unsupported("unsupported-bridge-contract").into());
    }
    context.base_revision = Revision::from_bridge_v1_bytes(r.array()?);
    let action = match r.byte()? {
        0 => HistoryAction::Read,
        1 => HistoryAction::Undo,
        2 => HistoryAction::Redo,
        3 => HistoryAction::Boundary,
        _ => return Err(shape().into()),
    };
    r.end()?;
    if actual_stamp != stamp {
        return Err(
            WireDiagnostic::known("invalid-target", "wrong-document", BRIDGE_PROFILE).into(),
        );
    }
    session
        .validate_context(&context)
        .map_err(|error| DispatchError::Core(PublicError::from(error)))?;
    Ok((context, action))
}
