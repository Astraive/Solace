//! Explicit in-process preparation of one reviewed alternate data mapping.
//!
//! Descriptors and trusted host function pointers are separate from source
//! bytes. A custom source's properties are genuinely validated by its
//! registered bound schema, but that does not admit a custom live model.
//! Conversion can only prepare a checked ordinary canonical candidate.
//! Explicit consumption of that candidate controls access to its output bytes;
//! no host authorization, publication, owner adoption, or default codec route
//! is implied. Callback allocation/panic containment is not provided here.
use crate::{
    decode::{DecodedEnvelope, decode_snapshot},
    encode::{
        ENCODING, EncodeTarget, FORMAT, FORMAT_VERSION, SEGMENTATION_PROFILE, encode_snapshot,
    },
};
use solace_core::{
    Revision,
    block_schema::{
        BoundSchema, CORE_VALIDATION_PROFILE, PropertyRecord, PropertyValue, SchemaBlockInput,
        SchemaBoundSnapshot, SchemaIdentity, SchemaRegistry,
    },
    model::{BlockId, BlockProperties, BlockType, DocumentId},
};
use std::sync::Arc;

const MAX_ENTRIES: usize = 8;
const MAX_FORMAT_ID_BYTES: usize = 64;
const MAX_INPUT_BYTES: usize = 4096;
const MAX_SOURCE_BODY_BYTES: usize = 256;
const MAX_DRAFT_ROWS: usize = 8;
const MAX_DRAFT_TEXT_BYTES: usize = 4096;
const MAX_CANONICAL_BYTES: usize = 4096;

const NOTICE_OWNER: &str = "qa.notice";
const NOTICE_FORMAT: &str = "qa.notice.data";
const NOTICE_ENCODING: &str = "utf8-notice-record-v1";
const NOTICE_SCHEMA: &str = "qa.notice-schema";
const NOTICE_TYPE: &str = "qa.notice";
const REVIEW_SCHEMA: &str = "solace.review-core";

/// Owned, exact selection key; no version negotiation or fallback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodecKey {
    pub format_id: String,
    pub format_version: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupportState {
    Enabled,
    Disabled,
}

/// A finite reviewed conversion, not a dynamically supplied program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewedMapping {
    QaNoticeToParagraphV1,
}

/// Exact declared semantic loss categories; the original raw source remains
/// available separately, without being interpreted as a live block.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LossCode {
    CustomKindNormalized,
    LayoutHintOmitted,
}

/// Explicit known-only canonical target identity. No required/optional
/// portable feature or opaque-sidecar transport is admitted by this mapping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodecTarget {
    pub format: String,
    pub format_version: u32,
    pub encoding: String,
    pub schema: SchemaIdentity,
    pub validation_profile: String,
    pub segmentation_profile: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodecDescriptor {
    pub owner: String,
    pub key: CodecKey,
    pub encoding: String,
    pub source_schema: SchemaIdentity,
    pub source_block_type: String,
    pub target: CodecTarget,
    pub support: SupportState,
    pub mapping: ReviewedMapping,
    pub declared_losses: Vec<LossCode>,
}

/// Host-parser result. These are decoded, typed candidate fields, not an
/// admitted live source document. No executable parser is stored in the data.
pub struct SourceRecord {
    pub doc_id: DocumentId,
    pub block_id: BlockId,
    pub block_type: String,
    pub properties: PropertyRecord,
}

/// Host-converter result that must be independently admitted by the known
/// target schema and checked against the exact semantic mapping.
pub struct TargetDraft {
    pub document_id: DocumentId,
    pub root_child_ids: Vec<BlockId>,
    pub blocks: Vec<SchemaBlockInput>,
}

pub struct CodecEntry {
    pub descriptor: CodecDescriptor,
    pub parser: fn(&[u8]) -> Result<SourceRecord, CodecRegistryError>,
    pub converter: fn(&SourceRecord) -> Result<TargetDraft, CodecRegistryError>,
}

/// Bounded closed stage dispositions. No input text, candidate output bytes,
/// or arbitrary callback-provided errors are propagated.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodecRegistryError {
    RegistryLimit,
    DuplicateDescriptor,
    InvalidDescriptor,
    UnknownSourceSchema,
    UnsupportedTarget,
    UnknownFormat,
    UnsupportedVersion,
    Disabled,
    EncodingMismatch,
    InputLimit,
    MalformedPayload,
    SourceSchemaRefused,
    UnsupportedSourceShape,
    UndeclaredLoss,
    ConversionFailed,
    OutputLimit,
    TargetSchemaRefused,
    MappingMismatch,
    CanonicalEncodingRefused,
    RoundTripMismatch,
    Cancelled,
    InvalidApproval,
}

struct RegisteredCodec {
    entry: CodecEntry,
    source: BoundSchema,
    target: BoundSchema,
}

/// Immutable finite exact registry, constructed only from explicit trusted
/// host registrations and bound source/target schemas. No discovered plugin,
/// loader, generic format conversion, or change to default decoding.
pub struct CodecRegistry {
    entries: Vec<RegisteredCodec>,
}

fn valid_format_id(id: &str) -> bool {
    id.len() <= MAX_FORMAT_ID_BYTES
        && id.contains('.')
        && id.split('.').all(|segment| {
            let mut bytes = segment.bytes();
            bytes.next().is_some_and(|b| b.is_ascii_lowercase())
                && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}
fn exact_identity(identity: &SchemaIdentity, id: &str, version: u32) -> bool {
    identity.id() == id && identity.version() == version
}
fn exact_target(target: &CodecTarget) -> bool {
    target.format == FORMAT
        && target.format_version == FORMAT_VERSION
        && target.encoding == ENCODING
        && exact_identity(&target.schema, REVIEW_SCHEMA, 1)
        && target.validation_profile == CORE_VALIDATION_PROFILE
        && target.segmentation_profile == SEGMENTATION_PROFILE
}
fn descriptor_shape(descriptor: &CodecDescriptor) -> bool {
    // This qualification admits one reviewed enabled source format/version.
    // Disabled exact version descriptors may be registered for deterministic
    // refusal; a caller cannot label an unreviewed alias/version as enabled.
    valid_format_id(&descriptor.key.format_id)
        && descriptor.key.format_id == NOTICE_FORMAT
        && descriptor.key.format_version != 0
        && (descriptor.support == SupportState::Disabled || descriptor.key.format_version == 1)
        && descriptor.owner == NOTICE_OWNER
        && descriptor.encoding == NOTICE_ENCODING
        && descriptor.source_block_type == NOTICE_TYPE
        && descriptor.mapping == ReviewedMapping::QaNoticeToParagraphV1
        && descriptor.declared_losses.len() <= 2
        && !descriptor
            .declared_losses
            .iter()
            .enumerate()
            .any(|(i, loss)| descriptor.declared_losses[..i].contains(loss))
}
impl CodecRegistry {
    /// Validate every descriptor before storing the immutable registry. No
    /// callback is invoked during registration, including duplicate conflicts.
    pub fn new(
        entries: Vec<CodecEntry>,
        schemas: &SchemaRegistry,
    ) -> Result<Self, CodecRegistryError> {
        use CodecRegistryError::*;
        if entries.len() > MAX_ENTRIES {
            return Err(RegistryLimit);
        }
        let mut registered: Vec<RegisteredCodec> = Vec::with_capacity(entries.len());
        for entry in entries {
            let descriptor = &entry.descriptor;
            if !descriptor_shape(descriptor) {
                return Err(InvalidDescriptor);
            }
            if registered
                .iter()
                .any(|existing| existing.entry.descriptor.key == descriptor.key)
            {
                return Err(DuplicateDescriptor);
            }
            let source = schemas
                .bind(&descriptor.source_schema, CORE_VALIDATION_PROFILE)
                .map_err(|_| UnknownSourceSchema)?;
            // Binding a same-looking arbitrary rule is not a general
            // conversion permission; the fixed mapping shape is checked
            // separately on every returned typed record as well.
            if !exact_identity(source.identity(), NOTICE_SCHEMA, 1) {
                return Err(InvalidDescriptor);
            }
            if !exact_target(&descriptor.target) {
                return Err(UnsupportedTarget);
            }
            let target = schemas
                .bind(
                    &descriptor.target.schema,
                    &descriptor.target.validation_profile,
                )
                .map_err(|_| UnsupportedTarget)?;
            registered.push(RegisteredCodec {
                entry,
                source,
                target,
            });
        }
        Ok(Self {
            entries: registered,
        })
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Prepare one private finite candidate. Exact selection and input bound
    /// precede parsing; the real source schema and declared mapping/loss gates
    /// precede conversion. Callback errors are normalized to their own stage.
    /// No partial candidate, canonical bytes, or live owner is returned.
    pub fn prepare<'a>(
        &self,
        key: &CodecKey,
        encoding: &str,
        raw: &'a [u8],
    ) -> Result<PreparedConversion<'a>, CodecRegistryError> {
        use CodecRegistryError::*;
        if !self
            .entries
            .iter()
            .any(|entry| entry.entry.descriptor.key.format_id == key.format_id)
        {
            return Err(UnknownFormat);
        }
        let registered = self
            .entries
            .iter()
            .find(|entry| &entry.entry.descriptor.key == key)
            .ok_or(UnsupportedVersion)?;
        let descriptor = &registered.entry.descriptor;
        if descriptor.support != SupportState::Enabled {
            return Err(Disabled);
        }
        if descriptor.encoding != encoding {
            return Err(EncodingMismatch);
        }
        if raw.len() > MAX_INPUT_BYTES {
            return Err(InputLimit);
        }
        let source = (registered.entry.parser)(raw).map_err(|_| MalformedPayload)?;

        // These are the actual registered native property validation and
        // logical accounting results, not a callback's claim of validity.
        let validated = registered
            .source
            .validate_properties(&source.block_type, &source.properties)
            .map_err(|_| SourceSchemaRefused)?;
        let charge = validated.accounted_bytes();
        if source.block_type != descriptor.source_block_type {
            return Err(SourceSchemaRefused);
        }

        let expected = reviewed_notice(&source, descriptor)?;
        let draft = (registered.entry.converter)(&source).map_err(|_| ConversionFailed)?;
        check_draft_extent(&draft)?;
        let admitted = registered
            .target
            .admit_document(
                draft.document_id,
                Revision::initial(),
                draft.root_child_ids,
                draft.blocks,
            )
            .map_err(|_| TargetSchemaRefused)?;
        let snapshot = admitted.snapshot();
        if !matches_target(&snapshot, &source, &expected.text) {
            return Err(MappingMismatch);
        }

        let canonical =
            encode_snapshot(&snapshot, EncodeTarget::v1()).map_err(|_| CanonicalEncodingRefused)?;
        if canonical.len() > MAX_CANONICAL_BYTES {
            return Err(OutputLimit);
        }
        let DecodedEnvelope::Editable(decoded) =
            decode_snapshot(&canonical).map_err(|_| RoundTripMismatch)?
        else {
            return Err(RoundTripMismatch);
        };
        if decoded.source_bytes() != canonical
            || !matches_target(decoded.snapshot(), &source, &expected.text)
            || encode_snapshot(decoded.snapshot(), EncodeTarget::v1())
                .map_err(|_| RoundTripMismatch)?
                != canonical
        {
            return Err(RoundTripMismatch);
        }

        // Only the actual round-tripped known target supplies these preview
        // identities/text. Candidate output remains private until consumption.
        let checked = decoded.snapshot();
        let [block] = checked.blocks() else {
            return Err(RoundTripMismatch);
        };
        let preview = ConversionPreview {
            document_id: checked.model().document_id().clone(),
            root_child_ids: checked.root_child_ids().to_vec(),
            block_id: block.id().clone(),
            block_type: block.block_type(),
            text: block.text().ok_or(RoundTripMismatch)?.to_owned(),
            source_property_charge: charge,
            losses: expected.losses,
        };
        Ok(PreparedConversion {
            raw,
            descriptor: descriptor.clone(),
            preview,
            canonical,
            identity: Arc::new(()),
        })
    }
}

struct ReviewedNotice {
    text: String,
    losses: Vec<LossCode>,
}

/// This additional fixed shape/mapping gate is deliberately independent of
/// the caller's supplied descriptor or callback. A differently defined custom
/// schema using the same ID cannot broaden this reviewed mapping.
fn reviewed_notice(
    source: &SourceRecord,
    descriptor: &CodecDescriptor,
) -> Result<ReviewedNotice, CodecRegistryError> {
    use CodecRegistryError::*;
    let mut kind = None;
    let mut body = None;
    let mut layout = None;
    for (key, value) in &source.properties {
        let PropertyValue::Text(value) = value else {
            return Err(SourceSchemaRefused);
        };
        let slot = match key.as_str() {
            "kind" => &mut kind,
            "body" => &mut body,
            "layoutHint" => &mut layout,
            _ => return Err(SourceSchemaRefused),
        };
        if slot.replace(value.as_str()).is_some() {
            return Err(SourceSchemaRefused);
        }
    }
    let prefix = match kind {
        Some("warning") => "Warning: ",
        Some("note") => "Note: ",
        _ => return Err(SourceSchemaRefused),
    };
    let body = body.ok_or(SourceSchemaRefused)?;
    if body.len() > MAX_SOURCE_BODY_BYTES
        || layout.is_some_and(|value| !matches!(value, "compact" | "wide"))
    {
        return Err(SourceSchemaRefused);
    }
    if body.is_empty() {
        return Err(UnsupportedSourceShape);
    }
    let mut losses = vec![LossCode::CustomKindNormalized];
    if layout.is_some() {
        losses.push(LossCode::LayoutHintOmitted);
    }
    if losses
        .iter()
        .any(|loss| !descriptor.declared_losses.contains(loss))
    {
        return Err(UndeclaredLoss);
    }
    Ok(ReviewedNotice {
        text: format!("{prefix}{body}"),
        losses,
    })
}

fn check_draft_extent(draft: &TargetDraft) -> Result<(), CodecRegistryError> {
    use CodecRegistryError::OutputLimit;
    if draft.blocks.len() > MAX_DRAFT_ROWS || draft.root_child_ids.len() > MAX_DRAFT_ROWS {
        return Err(OutputLimit);
    }
    let mut supplied_text = 0usize;
    let mut supplied_children = 0usize;
    for block in &draft.blocks {
        supplied_text = supplied_text
            .checked_add(block.text.as_ref().map_or(0, |rich| rich.text().len()))
            .ok_or(OutputLimit)?;
        supplied_children = supplied_children
            .checked_add(block.child_ids.len())
            .ok_or(OutputLimit)?;
        if supplied_text > MAX_DRAFT_TEXT_BYTES || supplied_children > MAX_DRAFT_ROWS {
            return Err(OutputLimit);
        }
    }
    Ok(())
}

fn matches_target(snapshot: &SchemaBoundSnapshot, source: &SourceRecord, text: &str) -> bool {
    let [block] = snapshot.blocks() else {
        return false;
    };
    exact_identity(snapshot.schema_identity(), REVIEW_SCHEMA, 1)
        && snapshot.validation_profile() == CORE_VALIDATION_PROFILE
        && snapshot.revision() == Revision::initial()
        && snapshot.model().document_id() == &source.doc_id
        && snapshot.root_child_ids() == std::slice::from_ref(&source.block_id)
        && block.id() == &source.block_id
        && block.block_type() == BlockType::Paragraph
        && block.properties() == BlockProperties::Empty
        && block.child_ids().is_empty()
        && block.text() == Some(text)
        && block.rich_text().is_some_and(|rich| rich.runs().is_empty())
}

/// Read-only typed preview of the exact admitted target and declared actual
/// loss. It provides no canonical wire output or live snapshot/owner.
pub struct ConversionPreview {
    document_id: DocumentId,
    root_child_ids: Vec<BlockId>,
    block_id: BlockId,
    block_type: BlockType,
    text: String,
    source_property_charge: usize,
    losses: Vec<LossCode>,
}
impl ConversionPreview {
    pub fn document_id(&self) -> &DocumentId {
        &self.document_id
    }
    pub fn root_child_ids(&self) -> &[BlockId] {
        &self.root_child_ids
    }
    pub fn block_id(&self) -> &BlockId {
        &self.block_id
    }
    pub fn block_type(&self) -> BlockType {
        self.block_type
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn source_property_charge(&self) -> usize {
        self.source_property_charge
    }
    pub fn losses(&self) -> &[LossCode] {
        &self.losses
    }
}

/// Private in-process identity of one prepared candidate, not an access token
/// or authorization service. No public construction or wire representation.
pub struct ApprovalKey(Arc<()>);
pub enum Approval {
    Accept(ApprovalKey),
    Cancel,
}

/// A privately prepared canonical candidate, not a live owner or publication.
/// No Clone or output accessor. A caller may inspect source/typed preview and
/// consume only this value with its matching local candidate identity.
pub struct PreparedConversion<'a> {
    raw: &'a [u8],
    descriptor: CodecDescriptor,
    preview: ConversionPreview,
    canonical: Vec<u8>,
    identity: Arc<()>,
}
impl<'a> PreparedConversion<'a> {
    pub fn source_bytes(&self) -> &'a [u8] {
        self.raw
    }
    pub fn descriptor(&self) -> &CodecDescriptor {
        &self.descriptor
    }
    pub fn preview(&self) -> &ConversionPreview {
        &self.preview
    }
    pub fn approval_key(&self) -> ApprovalKey {
        ApprovalKey(Arc::clone(&self.identity))
    }
    pub fn approve(self, approval: Approval) -> Result<ApprovedConversion<'a>, CodecRegistryError> {
        match approval {
            Approval::Cancel => Err(CodecRegistryError::Cancelled),
            Approval::Accept(key) if Arc::ptr_eq(&self.identity, &key.0) => {
                Ok(ApprovedConversion {
                    raw: self.raw,
                    canonical: self.canonical,
                })
            }
            Approval::Accept(_) => Err(CodecRegistryError::InvalidApproval),
        }
    }
}

/// The privately accepted output contains bytes, not an admitted live owner.
/// Any future adoption requires a separate real host decision and boundary.
pub struct ApprovedConversion<'a> {
    raw: &'a [u8],
    canonical: Vec<u8>,
}
impl<'a> ApprovedConversion<'a> {
    pub fn source_bytes(&self) -> &'a [u8] {
        self.raw
    }
    pub fn target_bytes(&self) -> &[u8] {
        &self.canonical
    }
}
