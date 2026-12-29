//! Bounded portable v1 admission. Unknown optional data remains inert and
//! inspection-only, not silently stripped into a known editable snapshot.
use crate::{
    canonical_writer::CanonicalWriter,
    decode_error::{DecodeError, DecodeFault, PortableReason},
    decode_limits::{
        Budget, Meter, add, claim_reference, core_limit, measure_text, portable_limit,
    },
    encode::{ENCODING, EncodeError, FORMAT, FORMAT_VERSION, PortableLimit, SEGMENTATION_PROFILE},
    strict_json::{Kind, Span, lex},
};
use solace_core::{
    Revision,
    block_schema::{
        BoundSchema, CORE_VALIDATION_PROFILE, DocumentAdmissionError, PropertyRecord,
        PropertyValue, SchemaBlockInput, SchemaBoundSnapshot, SchemaDefinition, SchemaError,
        SchemaIdentity, SchemaRegistry,
    },
    model::{Block, BlockId, DocumentId, DocumentSnapshot, ModelError},
    public_errors::{PublicLimit, PublicReason},
    rich_text::{Mark, MarkSpan, RichText, RichTextError},
};
use std::{collections::BTreeMap, fmt, sync::Arc};
type Result<T> = std::result::Result<T, DecodeError>;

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
fn fields<'a, const N: usize>(span: Span<'a>, keys: [&str; N]) -> Result<[Option<Span<'a>>; N]> {
    let mut slots = [None; N];
    let maximum = keys.iter().map(|s| s.len()).max().unwrap_or(0);
    span.object(|key, value| {
        let key = key.string(maximum, unsupported_field())?;
        let index = keys
            .iter()
            .position(|name| *name == key)
            .ok_or_else(unsupported_field)?;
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
fn features(span: Span<'_>, count: &mut usize) -> Result<Vec<String>> {
    let mut output = Vec::new();
    span.array_guarded(
        count,
        |count| add(count, 1, portable_limit(PortableLimit::Features)),
        |_, entry| {
            let token = identity(entry)?;
            if !feature_token(&token) || output.contains(&token) {
                return Err(DecodeError::field());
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
fn opaque_bag(
    span: Span<'_>,
    optional: &[String],
    association: OpaqueAssociation,
    total: &mut usize,
    output: &mut Vec<OpaqueEntry>,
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
            let key = meter.scalar_string(key)?;
            if entries.contains_key(&key) {
                return Err(DecodeError::duplicate());
            }
            if optional.binary_search(&key).is_err() {
                return Err(DecodeError::field());
            }
            let node = value(entry, meter, 1, false)?;
            entries.insert(key, canonical_value(&node)?);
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
fn bind(schema: Span<'_>) -> Result<BoundSchema> {
    let [id, version] = fields(schema, ["id", "version"])?;
    let id = identity(required(id)?)?;
    if id != "solace.review-core" || required(version)?.integer()? != 1 {
        return Err(DecodeError::portable(PortableReason::UnsupportedSchema));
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
fn mark_bits(span: Span<'_>) -> Result<u8> {
    let mut bits = 0;
    span.array(|mark| {
        let bit = match identity(mark)?.as_str() {
            "bold" => 1,
            "emphasis" => 2,
            _ => return Err(DecodeError::core(PublicReason::UnknownMark)),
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
fn rich_text(text: Span<'_>, runs: Span<'_>, budget: &mut Budget) -> Result<RichText> {
    let size = measure_text(text, &mut budget.text)?;
    let text = text.string(size, DecodeError::core_limit(PublicLimit::BlockTextBytes))?;
    let mut decoded = Vec::new();
    runs.array_guarded(
        &mut budget.runs,
        |count| add(count, 1, portable_limit(PortableLimit::MarkRuns)),
        |_, entry| {
            let [start, end, marks] = fields(entry, ["startByte", "endByte", "marks"])?;
            let start = required(start)?.integer()?;
            let end = required(end)?.integer()?;
            let marks = mark_bits(required(marks)?)?;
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
fn block(
    span: Span<'_>,
    optional: &[String],
    budget: &mut Budget,
    opaque: &mut Vec<OpaqueEntry>,
) -> Result<SchemaBlockInput> {
    let parts = fields(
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
    )?;
    block_parts(parts, optional, budget, opaque)
}

// Source grammars select their exact named fields before using the same
// bounded typed block materialization and actual semantic admission.
fn block_parts(
    [id, kind, props, children, text, runs, extension]: [Option<Span<'_>>; 7],
    optional: &[String],
    budget: &mut Budget,
    opaque: &mut Vec<OpaqueEntry>,
) -> Result<SchemaBlockInput> {
    let id = BlockId::new(&identity(required(id)?)?).map_err(model_error)?;
    let block_type = identity(required(kind)?)?;
    let is_text = match block_type.as_str() {
        "group" => false,
        "paragraph" | "heading" => true,
        _ => return Err(DecodeError::core(PublicReason::UnknownBlockType)),
    };
    let properties = properties(required(props)?, &mut budget.properties)?;
    let child_ids = id_list(required(children)?, &mut budget.references)?;
    let text = if is_text {
        Some(rich_text(required(text)?, required(runs)?, budget)?)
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
    ] = fields(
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
    )?;
    literal(required(format)?, FORMAT, PortableReason::UnsupportedFormat)?;
    if required(version)?.integer()? != i64::from(FORMAT_VERSION) {
        return Err(DecodeError::portable(
            PortableReason::UnsupportedFormatVersion,
        ));
    }
    literal(
        required(encoding)?,
        ENCODING,
        PortableReason::UnsupportedEncoding,
    )?;
    literal(
        required(profile)?,
        CORE_VALIDATION_PROFILE,
        PortableReason::UnsupportedValidationProfile,
    )?;
    literal(
        required(segmentation)?,
        SEGMENTATION_PROFILE,
        PortableReason::UnsupportedSegmentationProfile,
    )?;
    let schema = bind(required(schema)?)?;
    let id = DocumentId::new(&identity(required(id)?)?).map_err(model_error)?;
    let mut feature_count = 0;
    let required_tokens = features(required(required_features)?, &mut feature_count)?;
    let optional = features(required(optional)?, &mut feature_count)?;
    if required_tokens
        .iter()
        .any(|token| optional.binary_search(token).is_ok())
    {
        return Err(DecodeError::field());
    }
    if !required_tokens.is_empty() {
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
        )?;
    }
    let mut inputs = Vec::with_capacity(count);
    blocks.array(|span| {
        inputs.push(block(span, &optional, &mut budget, &mut opaque)?);
        Ok(())
    })?;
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
        .map_err(|error| match error {
            DocumentAdmissionError::Schema(error) => schema_error(error),
            DocumentAdmissionError::Model(error) => model_error(error),
        })?
        .snapshot())
}

#[cfg(test)]
pub(crate) mod fixture_migration;
