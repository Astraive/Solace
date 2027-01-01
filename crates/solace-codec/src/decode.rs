//! Bounded portable v1 admission. Unknown optional data remains inert and
//! inspection-only, not silently stripped into a known editable snapshot.
use crate::{
    canonical_writer::CanonicalWriter,
    decode_error::{DecodeError, DecodeFault, PortableReason},
    decode_limits::{
        Budget, Meter, add, claim_reference, core_limit, measure_text, portable_limit,
    },
    encode::{ENCODING, EncodeError, FORMAT, FORMAT_VERSION, PortableLimit, SEGMENTATION_PROFILE},
    import_preview::{Observer, Position, Subject, TokenRole},
    strict_json::{Kind, Span, lex},
};
use solace_core::{
    Revision,
    block_schema::{
        BoundSchema, CORE_VALIDATION_PROFILE, DocumentAdmissionError, PropertyRecord,
        PropertyValue, SchemaBlockInput, SchemaBoundSnapshot, SchemaDefinition, SchemaError,
        SchemaIdentity, SchemaRegistry,
    },
    content_constraints::{
        ConstrainedTransactionSession, Diagnostic as ConstraintDiagnostic, NativeCalloutSchema,
        NativeConstraintAdmissionError,
    },
    model::{Block, BlockId, DocumentId, DocumentSnapshot, ModelError},
    public_errors::{PublicLimit, PublicReason},
    rich_text::{Mark, MarkSpan, RichText, RichTextError},
};
use std::{collections::BTreeMap, fmt, sync::Arc};
type Result<T> = std::result::Result<T, DecodeError>;

/// Separate opt-in native fixed-schema decode error. Ordinary codec and
/// bridge error enums remain unchanged; a content diagnostic is the same
/// bounded native diagnostic returned by the actual retained compiler.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeCalloutDecodeError {
    Decode(DecodeError),
    Constraint(ConstraintDiagnostic),
    UnsupportedOptional,
}
impl From<DecodeError> for NativeCalloutDecodeError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

/// Completely admitted explicit native fixed-schema owner. This is not the
/// default EditableDocument, nor a means to extract a raw bound Arc.
pub struct NativeCalloutDocument<'a> {
    source: &'a [u8],
    session: ConstrainedTransactionSession,
}
impl<'a> NativeCalloutDocument<'a> {
    pub fn source_bytes(&self) -> &'a [u8] {
        self.source
    }
    pub fn into_session(self) -> ConstrainedTransactionSession {
        self.session
    }
}

pub enum DecodedEnvelope<'a> {
    Editable(EditableDocument<'a>),
    InspectionOnly(InspectedDocument<'a>),
}
impl fmt::Debug for DecodedEnvelope<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Editable(_) => "EditableDocument",
            Self::InspectionOnly(_) => "InspectedDocument",
        })
    }
}
/// Completely admitted known-only semantic model; host opens separately.
pub struct EditableDocument<'a> {
    source: &'a [u8],
    snapshot: Arc<SchemaBoundSnapshot>,
}
impl<'a> EditableDocument<'a> {
    pub fn source_bytes(&self) -> &'a [u8] {
        self.source
    }
    pub fn snapshot(&self) -> &SchemaBoundSnapshot {
        &self.snapshot
    }
    pub fn into_snapshot(self) -> Arc<SchemaBoundSnapshot> {
        self.snapshot
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpaqueAssociation {
    Document,
    Block(BlockId),
}
pub struct OpaqueEntry {
    association: OpaqueAssociation,
    feature: String,
    canonical: Vec<u8>,
}
impl OpaqueEntry {
    pub fn association(&self) -> &OpaqueAssociation {
        &self.association
    }
    pub fn feature_token(&self) -> &str {
        &self.feature
    }
    pub fn canonical_value_bytes(&self) -> &[u8] {
        &self.canonical
    }
}
/// Retains complete admitted neutral optional values and exact original
/// source; no consuming known-only model or ordinary encoder path.
///
/// Failing extraction and ordinary known-only encoder use are intentional.
///
/// ```compile_fail
/// use solace_codec::decode::InspectedDocument;
/// fn lose(value: InspectedDocument<'_>) { let _ = value.into_snapshot(); }
/// ```
///
/// ```compile_fail
/// use solace_codec::{decode::InspectedDocument, encode::{encode_snapshot, EncodeTarget}};
/// fn lose(value: InspectedDocument<'_>) { let _ = encode_snapshot(value.snapshot(), EncodeTarget::v1()); }
/// ```
pub struct InspectedDocument<'a> {
    source: &'a [u8],
    snapshot: Arc<SchemaBoundSnapshot>,
    optional: Vec<String>,
    opaque: Vec<OpaqueEntry>,
}
impl<'a> InspectedDocument<'a> {
    pub fn source_bytes(&self) -> &'a [u8] {
        self.source
    }
    pub fn optional_features(&self) -> &[String] {
        &self.optional
    }
    pub fn opaque_entries(&self) -> &[OpaqueEntry] {
        &self.opaque
    }
    pub fn snapshot(&self) -> InspectionView<'_> {
        InspectionView(&self.snapshot)
    }
    // Only the codec-owned guarded carrier consumes opaque admitted parts.
    // This never exposes the schema-bound Arc through the public inspection API.
    pub(crate) fn into_carrier_parts(
        self,
    ) -> (
        &'a [u8],
        Arc<SchemaBoundSnapshot>,
        Vec<String>,
        Vec<OpaqueEntry>,
    ) {
        (self.source, self.snapshot, self.optional, self.opaque)
    }
}
/// Read-only inspection, not a raw schema-bound snapshot or Arc extraction.
pub struct InspectionView<'a>(&'a SchemaBoundSnapshot);
impl InspectionView<'_> {
    pub fn model(&self) -> &DocumentSnapshot {
        self.0.model()
    }
    pub fn schema_identity(&self) -> &SchemaIdentity {
        self.0.schema_identity()
    }
    pub fn validation_profile(&self) -> &'static str {
        self.0.validation_profile()
    }
    pub fn revision(&self) -> Revision {
        self.0.revision()
    }
    pub fn root_child_ids(&self) -> &[BlockId] {
        self.0.root_child_ids()
    }
    pub fn blocks(&self) -> &[Block] {
        self.0.blocks()
    }
}
fn required<T: Copy>(value: Option<T>) -> Result<T> {
    value.ok_or_else(DecodeError::field)
}
fn unsupported_field() -> DecodeError {
    DecodeError::portable(PortableReason::UnsupportedFormatField)
}
fn observe_unsupported<'a>(
    observer: &mut Option<&mut Observer<'a>>,
    span: Span<'a>,
    subject: Subject,
    role: TokenRole,
    position: Position,
    error: DecodeError,
) -> Result<()> {
    if let DecodeError::Rejected(diagnostic) = error
        && diagnostic.is_unsupported_meaning()
        && let Some(observer) = observer.as_deref_mut()
    {
        observer.unsupported(span, subject, role, position, diagnostic.reason())?;
    }
    Ok(())
}

// The same actual field parser selects bounded known names, with an optional
// source observation only at the exact unsupported token/refusal point.
#[cfg(test)]
fn fields<'a, const N: usize>(span: Span<'a>, keys: [&str; N]) -> Result<[Option<Span<'a>>; N]> {
    fields_observed(span, keys, &mut None, Position::default())
}
fn fields_observed<'a, const N: usize>(
    span: Span<'a>,
    keys: [&str; N],
    observer: &mut Option<&mut Observer<'a>>,
    position: Position,
) -> Result<[Option<Span<'a>>; N]> {
    let mut slots = [None; N];
    let maximum = keys.iter().map(|s| s.len()).max().unwrap_or(0);
    span.object(|key, value| {
        let decoded = match key.string(maximum, unsupported_field()) {
            Ok(decoded) => decoded,
            Err(error) => {
                observe_unsupported(
                    observer,
                    key,
                    Subject::StructuralField,
                    TokenRole::Key,
                    position,
                    error,
                )?;
                return Err(error);
            }
        };
        let Some(index) = keys.iter().position(|name| *name == decoded) else {
            let error = unsupported_field();
            observe_unsupported(
                observer,
                key,
                Subject::StructuralField,
                TokenRole::Key,
                position,
                error,
            )?;
            return Err(error);
        };
        if slots[index].replace(value).is_some() {
            return Err(DecodeError::duplicate());
        }
        Ok(())
    })?;
    Ok(slots)
}
fn literal(span: Span<'_>, expected: &str, reason: PortableReason) -> Result<()> {
    let overflow = DecodeError::portable(reason);
    if span.string(expected.len(), overflow)? != expected {
        return Err(overflow);
    }
    Ok(())
}
fn literal_observed<'a>(
    span: Span<'a>,
    expected: &str,
    reason: PortableReason,
    subject: Subject,
    observer: &mut Option<&mut Observer<'a>>,
) -> Result<()> {
    let result = literal(span, expected, reason);
    if let Err(error) = result {
        observe_unsupported(
            observer,
            span,
            subject,
            TokenRole::StringValue,
            Position::default(),
            error,
        )?;
    }
    result
}
fn identity(span: Span<'_>) -> Result<String> {
    let value = span.string(
        PortableLimit::IdentityBytes.maximum(),
        DecodeError::portable_limit(PortableLimit::IdentityBytes),
    )?;
    if value.is_empty() {
        return Err(DecodeError::field());
    }
    Ok(value)
}
fn feature_token(token: &str) -> bool {
    let Some((path, revision)) = token.split_once('@') else {
        return false;
    };
    if revision.is_empty()
        || revision.starts_with('0')
        || !revision.bytes().all(|b| b.is_ascii_digit())
        || revision
            .parse::<u64>()
            .ok()
            .is_none_or(|n| n == 0 || n > 9_007_199_254_740_991)
    {
        return false;
    }
    let mut count = 0;
    for component in path.split('.') {
        count += 1;
        let bytes = component.as_bytes();
        if !bytes.first().is_some_and(u8::is_ascii_lowercase)
            || bytes.last() == Some(&b'-')
            || bytes.windows(2).any(|part| part == b"--")
            || !bytes
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        {
            return false;
        }
    }
    count >= 2
}
#[cfg(test)]
fn features(span: Span<'_>, count: &mut usize) -> Result<Vec<String>> {
    features_observed(span, count, &mut None, false)
}
fn features_observed<'a>(
    span: Span<'a>,
    count: &mut usize,
    observer: &mut Option<&mut Observer<'a>>,
    required: bool,
) -> Result<Vec<String>> {
    let mut output = Vec::new();
    span.array_guarded(
        count,
        |count| add(count, 1, portable_limit(PortableLimit::Features)),
        |_, entry| {
            let token = identity(entry)?;
            if !feature_token(&token) || output.contains(&token) {
                return Err(DecodeError::field());
            }
            if let Some(observer) = observer.as_deref_mut() {
                observer.declaration(entry, &token, required, output.len())?;
            }
            output.push(token);
            Ok(())
        },
    )?;
    output.sort();
    Ok(output)
}
fn id_list(span: Span<'_>, references: &mut usize) -> Result<Vec<BlockId>> {
    let mut output = Vec::new();
    span.array_guarded(references, claim_reference, |_, entry| {
        output.push(BlockId::new(&identity(entry)?).map_err(model_error)?);
        Ok(())
    })?;
    Ok(output)
}
fn value(
    span: Span<'_>,
    meter: &mut Meter<'_>,
    depth: usize,
    property: bool,
) -> Result<PropertyValue> {
    match span.kind() {
        Kind::Null => {
            meter.charge(1)?;
            Ok(PropertyValue::Null)
        }
        Kind::Boolean => {
            meter.charge(1)?;
            Ok(PropertyValue::Boolean(span.boolean()?))
        }
        Kind::Integer => {
            meter.charge(9)?;
            Ok(PropertyValue::Integer(span.integer()?))
        }
        Kind::String => Ok(PropertyValue::Text(meter.scalar_string(span)?)),
        Kind::Array | Kind::Record => {
            let depth = depth + 1;
            if property && depth > PublicLimit::PropertyDepth.maximum() as usize {
                return Err(DecodeError::core_limit(PublicLimit::PropertyDepth));
            }
            meter.charge(1)?;
            if span.kind() == Kind::Array {
                let mut items = Vec::new();
                span.array_guarded(
                    meter,
                    |meter| meter.minimum(1),
                    |meter, entry| {
                        items.push(value(entry, meter, depth, property)?);
                        Ok(())
                    },
                )?;
                Ok(PropertyValue::Array(items))
            } else {
                let mut record = BTreeMap::new();
                span.object_guarded(
                    meter,
                    |meter| meter.minimum(2),
                    |meter, key, entry| {
                        let key = meter.scalar_string(key)?;
                        if record.contains_key(&key) {
                            return Err(DecodeError::duplicate());
                        }
                        record.insert(key, value(entry, meter, depth, property)?);
                        Ok(())
                    },
                )?;
                Ok(PropertyValue::Record(record.into_iter().collect()))
            }
        }
    }
}
fn properties(span: Span<'_>, total: &mut usize) -> Result<PropertyRecord> {
    if span.kind() != Kind::Record {
        return Err(DecodeError::field());
    }
    let mut meter = Meter::new(
        core_limit(PublicLimit::BlockPropertyBytes),
        total,
        core_limit(PublicLimit::DocumentPropertyBytes),
    );
    match value(span, &mut meter, 0, true)? {
        PropertyValue::Record(record) => Ok(record),
        _ => Err(DecodeError::Internal(DecodeFault::InconsistentAdmission)),
    }
}
fn writer_error(error: EncodeError) -> DecodeError {
    match error {
        EncodeError::Limit(limit) => DecodeError::portable_limit(limit),
        _ => DecodeError::Internal(DecodeFault::Unavailable),
    }
}
fn emit_integer(writer: &mut CanonicalWriter, number: i64) -> std::result::Result<(), EncodeError> {
    if number < 0 {
        writer.raw(b"-")?;
    }
    // Safe integers can exceed wasm32 usize. Signed bounded u64 arithmetic.
    let mut n = number.unsigned_abs();
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    writer.raw(&digits[at..])
}
fn emit_value(
    writer: &mut CanonicalWriter,
    node: &PropertyValue,
) -> std::result::Result<(), EncodeError> {
    match node {
        PropertyValue::Null => writer.raw(b"null"),
        PropertyValue::Boolean(flag) => writer.raw(if *flag { b"true" } else { b"false" }),
        PropertyValue::Integer(n) => emit_integer(writer, *n),
        PropertyValue::Text(text) => writer.string(text),
        PropertyValue::Array(items) => {
            writer.raw(b"[")?;
            for (index, item) in items.iter().enumerate() {
                if index != 0 {
                    writer.raw(b",")?;
                }
                emit_value(writer, item)?;
            }
            writer.raw(b"]")
        }
        PropertyValue::Record(record) => {
            let mut entries: Vec<_> = record.iter().collect();
            entries.sort_unstable_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            writer.raw(b"{")?;
            for (index, (key, item)) in entries.into_iter().enumerate() {
                if index != 0 {
                    writer.raw(b",")?;
                }
                writer.string(key)?;
                writer.raw(b":")?;
                emit_value(writer, item)?;
            }
            writer.raw(b"}")
        }
    }
}
fn canonical_value(node: &PropertyValue) -> Result<Vec<u8>> {
    // Encoded whitespace/escapes are distinct from logical opaque charge.
    let max = PortableLimit::EnvelopeBytes.maximum();
    let mut measure = CanonicalWriter::measure(max);
    emit_value(&mut measure, node).map_err(writer_error)?;
    let mut writer = CanonicalWriter::output(measure.len(), max).map_err(writer_error)?;
    emit_value(&mut writer, node).map_err(writer_error)?;
    writer.finish().map_err(writer_error)
}
fn opaque_bag<'a>(
    span: Span<'a>,
    optional: &[String],
    association: OpaqueAssociation,
    total: &mut usize,
    output: &mut Vec<OpaqueEntry>,
    observer: &mut Option<&mut Observer<'a>>,
    block_row: Option<usize>,
) -> Result<()> {
    let mut meter = Meter::new(
        portable_limit(PortableLimit::ExtensionBagBytes),
        total,
        portable_limit(PortableLimit::ExtensionTotalBytes),
    );
    meter.charge(1)?;
    let mut entries = BTreeMap::new();
    span.object_guarded(
        &mut meter,
        |meter| meter.minimum(2),
        |meter, key, entry| {
            key.string_len_bounded(
                PortableLimit::IdentityBytes.maximum(),
                DecodeError::portable_limit(PortableLimit::IdentityBytes),
            )?;
            let key_span = key;
            let key = meter.scalar_string(key)?;
            if entries.contains_key(&key) {
                return Err(DecodeError::duplicate());
            }
            if optional.binary_search(&key).is_err() {
                return Err(DecodeError::field());
            }
            let node = value(entry, meter, 1, false)?;
            let canonical = canonical_value(&node)?;
            if let Some(observer) = observer.as_deref_mut() {
                observer.opaque_entry(key_span, &key, block_row)?;
            }
            entries.insert(key, canonical);
            Ok(())
        },
    )?;
    output.extend(entries.into_iter().map(|(feature, canonical)| OpaqueEntry {
        association: association.clone(),
        feature,
        canonical,
    }));
    Ok(())
}
fn schema_error(error: SchemaError) -> DecodeError {
    let reason = match error {
        SchemaError::UnsupportedSchema | SchemaError::InvalidSchemaRule => {
            PublicReason::UnsupportedSchema
        }
        SchemaError::UnsupportedValidationProfile => PublicReason::UnsupportedValidationProfile,
        SchemaError::UnknownBlockType => PublicReason::UnknownBlockType,
        SchemaError::InvalidProperty => PublicReason::InvalidProperty,
        SchemaError::DuplicatePropertyKey => PublicReason::DuplicatePropertyKey,
        SchemaError::InvalidFieldShape => PublicReason::InvalidFieldShape,
        SchemaError::LimitExceeded(limit) => {
            return DecodeError::core_limit(match limit {
                solace_core::block_schema::PropertyLimit::BlockPropertyBytes => {
                    PublicLimit::BlockPropertyBytes
                }
                solace_core::block_schema::PropertyLimit::DocumentPropertyBytes => {
                    PublicLimit::DocumentPropertyBytes
                }
                solace_core::block_schema::PropertyLimit::PropertyDepth => {
                    PublicLimit::PropertyDepth
                }
            });
        }
    };
    DecodeError::core(reason)
}
fn model_error(error: ModelError) -> DecodeError {
    let reason = match error {
        ModelError::EmptyIdentifier => return DecodeError::field(),
        ModelError::IdentifierTooLong => {
            return DecodeError::portable_limit(PortableLimit::IdentityBytes);
        }
        ModelError::InvalidHeadingLevel => PublicReason::InvalidProperty,
        ModelError::DuplicateBlockId => PublicReason::DuplicateBlockId,
        ModelError::MissingBlock => PublicReason::MissingBlock,
        ModelError::InvalidParent | ModelError::UnreachableBlock => PublicReason::InvalidParent,
        ModelError::Cycle => PublicReason::Cycle,
        ModelError::TreeDepthExceeded => return DecodeError::core_limit(PublicLimit::TreeDepth),
        ModelError::BlockCountExceeded => return DecodeError::core_limit(PublicLimit::BlockCount),
        ModelError::BlockTextBytesExceeded => {
            return DecodeError::core_limit(PublicLimit::BlockTextBytes);
        }
        ModelError::DocumentTextBytesExceeded => {
            return DecodeError::core_limit(PublicLimit::DocumentTextBytes);
        }
    };
    DecodeError::core(reason)
}
fn rich_error(error: RichTextError) -> DecodeError {
    let reason = match error {
        RichTextError::BlockTextBytesExceeded => {
            return DecodeError::core_limit(PublicLimit::BlockTextBytes);
        }
        RichTextError::InvalidInterval => PublicReason::InvalidInterval,
        RichTextError::OffsetOutsideText => PublicReason::OffsetOutsideText,
        RichTextError::NotScalarBoundary => PublicReason::NotScalarBoundary,
        RichTextError::NotGraphemeBoundary => PublicReason::NotGraphemeBoundary,
    };
    DecodeError::core(reason)
}
#[cfg(test)]
fn bind(schema: Span<'_>) -> Result<BoundSchema> {
    bind_observed(schema, &mut None)
}
fn bind_observed<'a>(
    schema: Span<'a>,
    observer: &mut Option<&mut Observer<'a>>,
) -> Result<BoundSchema> {
    let [id, version] = fields_observed(schema, ["id", "version"], observer, Position::default())?;
    let id_span = required(id)?;
    let id = identity(id_span)?;
    if id != "solace.review-core" {
        let error = DecodeError::portable(PortableReason::UnsupportedSchema);
        observe_unsupported(
            observer,
            id_span,
            Subject::Schema,
            TokenRole::StringValue,
            Position::default(),
            error,
        )?;
        return Err(error);
    }
    let version = required(version)?;
    if version.integer()? != 1 {
        let error = DecodeError::portable(PortableReason::UnsupportedSchema);
        observe_unsupported(
            observer,
            version,
            Subject::Schema,
            TokenRole::Number,
            Position::default(),
            error,
        )?;
        return Err(error);
    }
    let identity = SchemaIdentity::new(&id, 1).map_err(schema_error)?;
    let registry = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .map_err(|_| DecodeError::Internal(DecodeFault::InconsistentAdmission))?;
    registry
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .map_err(schema_error)
}
#[derive(Clone, Copy)]
struct Run {
    start: usize,
    end: usize,
    marks: u8,
}
fn mark_bits<'a>(
    span: Span<'a>,
    observer: &mut Option<&mut Observer<'a>>,
    position: Position,
) -> Result<u8> {
    let mut bits = 0;
    span.array(|mark| {
        let bit = match identity(mark)?.as_str() {
            "bold" => 1,
            "emphasis" => 2,
            _ => {
                let error = DecodeError::core(PublicReason::UnknownMark);
                observe_unsupported(
                    observer,
                    mark,
                    Subject::Mark,
                    TokenRole::StringValue,
                    position,
                    error,
                )?;
                return Err(error);
            }
        };
        if bits & bit != 0 {
            return Err(DecodeError::field());
        }
        bits |= bit;
        Ok(())
    })?;
    if bits == 0 {
        return Err(DecodeError::field());
    }
    Ok(bits)
}
fn rich_text<'a>(
    text: Span<'a>,
    runs: Span<'a>,
    budget: &mut Budget,
    observer: &mut Option<&mut Observer<'a>>,
    row: usize,
) -> Result<RichText> {
    let size = measure_text(text, &mut budget.text)?;
    let text = text.string(size, DecodeError::core_limit(PublicLimit::BlockTextBytes))?;
    let mut decoded = Vec::new();
    let mut run = 0usize;
    runs.array_guarded(
        &mut budget.runs,
        |count| add(count, 1, portable_limit(PortableLimit::MarkRuns)),
        |_, entry| {
            let position = Position::mark(row, run);
            run += 1;
            let [start, end, marks] =
                fields_observed(entry, ["startByte", "endByte", "marks"], observer, position)?;
            let start = required(start)?.integer()?;
            let end = required(end)?.integer()?;
            let marks = mark_bits(required(marks)?, observer, position)?;
            if start >= end {
                return Err(DecodeError::core(PublicReason::InvalidInterval));
            }
            if start < 0 || end > size as i64 {
                return Err(DecodeError::core(PublicReason::OffsetOutsideText));
            }
            // Text bound makes these conversions architecture-independent.
            decoded.push(Run {
                start: start as usize,
                end: end as usize,
                marks,
            });
            Ok(())
        },
    )?;
    decoded.sort_unstable_by_key(|run| run.start);
    if decoded.windows(2).any(|pair| pair[0].end > pair[1].start) {
        return Err(DecodeError::core(PublicReason::InvalidInterval));
    }
    let mut spans = Vec::with_capacity(decoded.len() * 2);
    for run in decoded {
        for (bit, mark) in [(1, Mark::Bold), (2, Mark::Emphasis)] {
            if run.marks & bit != 0 {
                spans.push(MarkSpan::new(run.start, run.end, mark));
            }
        }
    }
    RichText::try_new(text, spans).map_err(rich_error)
}
fn block<'a>(
    span: Span<'a>,
    optional: &[String],
    budget: &mut Budget,
    opaque: &mut Vec<OpaqueEntry>,
    observer: &mut Option<&mut Observer<'a>>,
    row: usize,
) -> Result<SchemaBlockInput> {
    let parts = fields_observed(
        span,
        [
            "blockId",
            "type",
            "properties",
            "childIds",
            "text",
            "markRuns",
            "extensionData",
        ],
        observer,
        Position::block(row),
    )?;
    block_parts_observed(parts, optional, budget, opaque, observer, row)
}

// Source grammars select exact named fields before using the same bounded
// typed block materialization and actual semantic admission.
#[cfg(test)]
fn block_parts(
    parts: [Option<Span<'_>>; 7],
    optional: &[String],
    budget: &mut Budget,
    opaque: &mut Vec<OpaqueEntry>,
) -> Result<SchemaBlockInput> {
    block_parts_observed(parts, optional, budget, opaque, &mut None, 0)
}
fn block_parts_observed<'a>(
    [id, kind, props, children, text, runs, extension]: [Option<Span<'a>>; 7],
    optional: &[String],
    budget: &mut Budget,
    opaque: &mut Vec<OpaqueEntry>,
    observer: &mut Option<&mut Observer<'a>>,
    row: usize,
) -> Result<SchemaBlockInput> {
    let id = BlockId::new(&identity(required(id)?)?).map_err(model_error)?;
    let kind = required(kind)?;
    let block_type = identity(kind)?;
    let is_text = match block_type.as_str() {
        "group" => false,
        "paragraph" | "heading" => true,
        _ => {
            let error = DecodeError::core(PublicReason::UnknownBlockType);
            observe_unsupported(
                observer,
                kind,
                Subject::BlockType,
                TokenRole::StringValue,
                Position::block(row),
                error,
            )?;
            return Err(error);
        }
    };
    let properties = properties(required(props)?, &mut budget.properties)?;
    let child_ids = id_list(required(children)?, &mut budget.references)?;
    let text = if is_text {
        Some(rich_text(
            required(text)?,
            required(runs)?,
            budget,
            observer,
            row,
        )?)
    } else {
        if text.is_some() || runs.is_some() {
            return Err(DecodeError::field());
        }
        None
    };
    if let Some(bag) = extension {
        opaque_bag(
            bag,
            optional,
            OpaqueAssociation::Block(id.clone()),
            &mut budget.opaque,
            opaque,
            observer,
            Some(row),
        )?;
    }
    Ok(SchemaBlockInput {
        id,
        block_type,
        properties,
        child_ids,
        text,
    })
}
/// Full validated decode, no host mutation or migration. Optional material
/// is inspection-only until explicitly consumed by the guarded carrier.
pub fn decode_snapshot(source: &[u8]) -> Result<DecodedEnvelope<'_>> {
    decode_snapshot_observed(source, None)
}
pub(crate) fn decode_snapshot_observed<'a>(
    source: &'a [u8],
    observer: Option<&mut Observer<'a>>,
) -> Result<DecodedEnvelope<'a>> {
    let ParsedSnapshot {
        schema,
        id,
        roots,
        inputs,
        optional,
        opaque,
    } = parse_snapshot_inputs(source, observer, None)?;
    let ParsedSchema::Review(schema) = schema else {
        return Err(DecodeError::Internal(DecodeFault::InconsistentAdmission));
    };
    let snapshot = admit_snapshot(schema, id, roots, inputs)?;
    if optional.is_empty() {
        if !opaque.is_empty() {
            return Err(DecodeError::Internal(DecodeFault::InconsistentAdmission));
        }
        Ok(DecodedEnvelope::Editable(EditableDocument {
            source,
            snapshot,
        }))
    } else {
        Ok(DecodedEnvelope::InspectionOnly(InspectedDocument {
            source,
            snapshot,
            optional,
            opaque,
        }))
    }
}

/// Explicit native fixed-schema opt-in only. Perform the same full bounded
/// field/value/optional bag parse first; this owner cannot preserve opaque
/// optional meaning, so any valid optional declaration is refused. Only the
/// actual injected fixed factory can mint the typed native session.
pub fn decode_native_callout_snapshot<'a>(
    source: &'a [u8],
    factory: &NativeCalloutSchema,
) -> std::result::Result<NativeCalloutDocument<'a>, NativeCalloutDecodeError> {
    let ParsedSnapshot {
        schema,
        id,
        roots,
        inputs,
        optional,
        opaque,
    } = parse_snapshot_inputs(source, None, Some(factory))?;
    let ParsedSchema::NativeCallout(factory) = schema else {
        return Err(DecodeError::Internal(DecodeFault::InconsistentAdmission).into());
    };
    if !optional.is_empty() || !opaque.is_empty() {
        return Err(NativeCalloutDecodeError::UnsupportedOptional);
    }
    let session = factory
        .admit_session(id, Revision::initial(), roots, inputs)
        .map_err(|error| match error {
            NativeConstraintAdmissionError::Ordinary(error) => {
                NativeCalloutDecodeError::Decode(document_admission_error(error))
            }
            NativeConstraintAdmissionError::Constraint(diagnostic) => {
                NativeCalloutDecodeError::Constraint(diagnostic)
            }
        })?;
    Ok(NativeCalloutDocument { source, session })
}

// Finite internal parser route only. Default review admission continues to
// use the exact existing binder and observer behavior. The native route
// checks the injected fixed schema header, never falls back to review.
enum ParsedSchema<'s> {
    Review(BoundSchema),
    NativeCallout(&'s NativeCalloutSchema),
}
struct ParsedSnapshot<'s> {
    schema: ParsedSchema<'s>,
    id: DocumentId,
    roots: Vec<BlockId>,
    inputs: Vec<SchemaBlockInput>,
    optional: Vec<String>,
    opaque: Vec<OpaqueEntry>,
}
fn check_native_callout_header(schema: Span<'_>, expected: &NativeCalloutSchema) -> Result<()> {
    let [id, version] = fields_observed(schema, ["id", "version"], &mut None, Position::default())?;
    let id = identity(required(id)?)?;
    if id != expected.schema_identity().id() {
        return Err(DecodeError::portable(PortableReason::UnsupportedSchema));
    }
    if required(version)?.integer()? != i64::from(expected.schema_identity().version()) {
        return Err(DecodeError::portable(PortableReason::UnsupportedSchema));
    }
    Ok(())
}
fn parse_snapshot_inputs<'a, 's>(
    source: &'a [u8],
    mut observer: Option<&mut Observer<'a>>,
    native: Option<&'s NativeCalloutSchema>,
) -> Result<ParsedSnapshot<'s>> {
    let [
        format,
        version,
        encoding,
        schema,
        profile,
        segmentation,
        id,
        required_features,
        optional,
        roots,
        blocks,
        extension,
    ] = fields_observed(
        lex(source)?,
        [
            "format",
            "formatVersion",
            "encoding",
            "schema",
            "validationProfile",
            "segmentationProfile",
            "documentId",
            "requiredFeatures",
            "optionalFeatures",
            "rootChildIds",
            "blocks",
            "extensionData",
        ],
        &mut observer,
        Position::default(),
    )?;
    literal_observed(
        required(format)?,
        FORMAT,
        PortableReason::UnsupportedFormat,
        Subject::Format,
        &mut observer,
    )?;
    let version = required(version)?;
    if version.integer()? != i64::from(FORMAT_VERSION) {
        let error = DecodeError::portable(PortableReason::UnsupportedFormatVersion);
        observe_unsupported(
            &mut observer,
            version,
            Subject::FormatVersion,
            TokenRole::Number,
            Position::default(),
            error,
        )?;
        return Err(error);
    }
    literal_observed(
        required(encoding)?,
        ENCODING,
        PortableReason::UnsupportedEncoding,
        Subject::Encoding,
        &mut observer,
    )?;
    literal_observed(
        required(profile)?,
        CORE_VALIDATION_PROFILE,
        PortableReason::UnsupportedValidationProfile,
        Subject::ValidationProfile,
        &mut observer,
    )?;
    literal_observed(
        required(segmentation)?,
        SEGMENTATION_PROFILE,
        PortableReason::UnsupportedSegmentationProfile,
        Subject::SegmentationProfile,
        &mut observer,
    )?;
    let schema = match native {
        Some(factory) => {
            check_native_callout_header(required(schema)?, factory)?;
            ParsedSchema::NativeCallout(factory)
        }
        None => ParsedSchema::Review(bind_observed(required(schema)?, &mut observer)?),
    };
    let id = DocumentId::new(&identity(required(id)?)?).map_err(model_error)?;
    let mut feature_count = 0;
    let required_tokens = features_observed(
        required(required_features)?,
        &mut feature_count,
        &mut observer,
        true,
    )?;
    let optional = features_observed(
        required(optional)?,
        &mut feature_count,
        &mut observer,
        false,
    )?;
    if required_tokens
        .iter()
        .any(|token| optional.binary_search(token).is_ok())
    {
        return Err(DecodeError::field());
    }
    if !required_tokens.is_empty() {
        if let Some(observer) = observer.as_deref_mut() {
            observer.required_refusal()?;
        }
        return Err(DecodeError::portable(
            PortableReason::UnsupportedRequiredFeature,
        ));
    }
    let blocks = required(blocks)?;
    // Count actual rows without retaining spans or constructing models.
    let mut count = 0;
    blocks.array_guarded(
        &mut count,
        |count| add(count, 1, core_limit(PublicLimit::BlockCount)),
        |_, _| Ok(()),
    )?;
    let mut budget = Budget::default();
    let roots = id_list(required(roots)?, &mut budget.references)?;
    let mut opaque = Vec::new();
    if let Some(bag) = extension {
        opaque_bag(
            bag,
            &optional,
            OpaqueAssociation::Document,
            &mut budget.opaque,
            &mut opaque,
            &mut observer,
            None,
        )?;
    }
    let mut inputs = Vec::with_capacity(count);
    blocks.array(|span| {
        let row = inputs.len();
        inputs.push(block(
            span,
            &optional,
            &mut budget,
            &mut opaque,
            &mut observer,
            row,
        )?);
        Ok(())
    })?;
    Ok(ParsedSnapshot {
        schema,
        id,
        roots,
        inputs,
        optional,
        opaque,
    })
}

fn document_admission_error(error: DocumentAdmissionError) -> DecodeError {
    match error {
        DocumentAdmissionError::Schema(error) => schema_error(error),
        DocumentAdmissionError::Model(error) => model_error(error),
    }
}

// The actual core schema admission remains common to both the normal v1
// reader and separately qualified fixture-only source grammar.
fn admit_snapshot(
    schema: BoundSchema,
    id: DocumentId,
    roots: Vec<BlockId>,
    inputs: Vec<SchemaBlockInput>,
) -> Result<Arc<SchemaBoundSnapshot>> {
    Ok(schema
        .admit_document(id, Revision::initial(), roots, inputs)
        .map_err(document_admission_error)?
        .snapshot())
}

#[cfg(test)]
pub(crate) mod fixture_migration;
