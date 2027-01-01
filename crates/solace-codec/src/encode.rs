//! Explicit canonical portable v1 export of the currently admitted review-core
//! schema, not an engine struct serialization, snapshot revision or authority.
//! CODEC001 permits inert optional sidecars only when the caller can preserve
//! them exactly. The ordinary public encoder remains known-core-only and
//! rejects such targets; only the separate guarded carrier uses the private
//! shared opaque emission path, never silently discarding retained data.
use crate::{
    canonical_writer::CanonicalWriter, decode::OpaqueEntry, opaque_extensions::OpaqueBags,
};
use solace_core::{
    block_schema::{CORE_VALIDATION_PROFILE, SchemaBoundSnapshot, SchemaIdentity},
    content_constraints::{ConstrainedSnapshotView, NativeCalloutSchema},
    guarded_session::GuardedSnapshotView,
    model::{Block, BlockId, BlockProperties, BlockType, DocumentSnapshot},
    rich_text::Mark,
};

pub const PORTABLE_PROFILE: &str = "portable-format-v1";
pub const FORMAT: &str = "solace.document";
pub const FORMAT_VERSION: u32 = 1;
pub const ENCODING: &str = "utf8-json";
pub const SEGMENTATION_PROFILE: &str = "uax29-17.0.0-default-egc";

#[derive(Clone, Copy)]
pub struct EncodeTarget<'a> {
    pub format: &'a str,
    pub format_version: u32,
    pub encoding: &'a str,
    pub required_features: &'a [&'a str],
    pub optional_features: &'a [&'a str],
}

impl EncodeTarget<'static> {
    pub const fn v1() -> Self {
        Self {
            format: FORMAT,
            format_version: FORMAT_VERSION,
            encoding: ENCODING,
            required_features: &[],
            optional_features: &[],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortableLimit {
    EnvelopeBytes,
    IdentityBytes,
    Features,
    MarkRuns,
    JsonDepth,
    ExtensionBagBytes,
    ExtensionTotalBytes,
}
impl PortableLimit {
    pub const fn id(self) -> &'static str {
        match self {
            Self::EnvelopeBytes => "portable-envelope-bytes",
            Self::IdentityBytes => "portable-identity-bytes",
            Self::Features => "portable-features",
            Self::MarkRuns => "portable-mark-runs",
            Self::JsonDepth => "portable-json-depth",
            Self::ExtensionBagBytes => "portable-extension-bag-bytes",
            Self::ExtensionTotalBytes => "portable-extension-total-bytes",
        }
    }
    pub const fn maximum(self) -> usize {
        match self {
            Self::EnvelopeBytes => 134_217_728,
            Self::IdentityBytes => 256,
            Self::Features => 256,
            Self::MarkRuns => 262_144,
            Self::JsonDepth => 48,
            Self::ExtensionBagBytes => 65_536,
            Self::ExtensionTotalBytes => 8_388_608,
        }
    }
}

/// Finite native failures retain no caller strings, partial output or model
/// payload. OutputUnavailable is an internal availability fault, not a
/// known input validation reason or wire diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EncodeError {
    UnsupportedFormat,
    UnsupportedFormatVersion,
    UnsupportedEncoding,
    UnsupportedSchema,
    UnsupportedValidationProfile,
    UnsupportedRequiredFeature,
    OpaqueExtensionPreservationRequired,
    Limit(PortableLimit),
    OutputUnavailable,
}
impl EncodeError {
    pub const fn class(self) -> &'static str {
        match self {
            Self::Limit(_) => "quota-rejected",
            Self::OutputUnavailable => "internal-fault",
            _ => "schema-mismatch",
        }
    }
    pub const fn reason(self) -> &'static str {
        match self {
            Self::UnsupportedFormat => "unsupported-format",
            Self::UnsupportedFormatVersion => "unsupported-format-version",
            Self::UnsupportedEncoding => "unsupported-format-encoding",
            Self::UnsupportedSchema => "unsupported-schema",
            Self::UnsupportedValidationProfile => "unsupported-validation-profile",
            Self::UnsupportedRequiredFeature => "unsupported-required-feature",
            Self::OpaqueExtensionPreservationRequired => "opaque-extension-preservation-required",
            Self::Limit(_) => "limit-exceeded",
            Self::OutputUnavailable => "output-unavailable",
        }
    }
    pub const fn profile(self) -> &'static str {
        PORTABLE_PROFILE
    }
    pub const fn limit(self) -> Option<PortableLimit> {
        match self {
            Self::Limit(limit) => Some(limit),
            _ => None,
        }
    }
}

fn checked_add(current: usize, amount: usize, limit: PortableLimit) -> Result<usize, EncodeError> {
    current
        .checked_add(amount)
        .filter(|&n| n <= limit.maximum())
        .ok_or(EncodeError::Limit(limit))
}
fn identity(value: &str) -> Result<(), EncodeError> {
    checked_add(0, value.len(), PortableLimit::IdentityBytes).map(|_| ())
}
fn check_schema(schema: &SchemaIdentity, profile: &str) -> Result<(), EncodeError> {
    if schema.id() != "solace.review-core" || schema.version() != 1 {
        return Err(EncodeError::UnsupportedSchema);
    }
    if profile != CORE_VALIDATION_PROFILE {
        return Err(EncodeError::UnsupportedValidationProfile);
    }
    identity(schema.id())
}
fn check_target(target: EncodeTarget<'_>) -> Result<(), EncodeError> {
    if target.format != FORMAT {
        return Err(EncodeError::UnsupportedFormat);
    }
    if target.format_version != FORMAT_VERSION {
        return Err(EncodeError::UnsupportedFormatVersion);
    }
    if target.encoding != ENCODING {
        return Err(EncodeError::UnsupportedEncoding);
    }
    checked_add(
        target.required_features.len(),
        target.optional_features.len(),
        PortableLimit::Features,
    )?;
    for token in target
        .required_features
        .iter()
        .chain(target.optional_features)
    {
        identity(token)?;
    }
    if !target.required_features.is_empty() {
        return Err(EncodeError::UnsupportedRequiredFeature);
    }
    if !target.optional_features.is_empty() {
        return Err(EncodeError::OpaqueExtensionPreservationRequired);
    }
    Ok(())
}
#[derive(Clone, Copy)]
struct KnownView<'a> {
    schema: &'a SchemaIdentity,
    profile: &'static str,
    model: &'a DocumentSnapshot,
}
impl<'a> KnownView<'a> {
    fn known(snapshot: &'a SchemaBoundSnapshot) -> Self {
        Self {
            schema: snapshot.schema_identity(),
            profile: snapshot.validation_profile(),
            model: snapshot.model(),
        }
    }
    fn guarded(snapshot: &'a GuardedSnapshotView) -> Self {
        Self {
            schema: snapshot.schema_identity(),
            profile: snapshot.validation_profile(),
            model: snapshot.model(),
        }
    }
}
fn preflight(view: KnownView<'_>) -> Result<(), EncodeError> {
    check_schema(view.schema, view.profile)?;
    preflight_known_rows(view)
}
fn preflight_known_rows(view: KnownView<'_>) -> Result<(), EncodeError> {
    identity(view.model.document_id().as_str())?;
    for id in view.model.root_child_ids() {
        identity(id.as_str())?;
    }
    let mut run_count = 0;
    for block in view.model.blocks() {
        identity(block.id().as_str())?;
        for id in block.child_ids() {
            identity(id.as_str())?;
        }
        if let Some(text) = block.rich_text() {
            run_count = checked_add(run_count, text.runs().len(), PortableLimit::MarkRuns)?;
        }
    }
    Ok(())
}

fn ids(writer: &mut CanonicalWriter, values: &[BlockId]) -> Result<(), EncodeError> {
    writer.raw(b"[")?;
    for (index, id) in values.iter().enumerate() {
        if index != 0 {
            writer.raw(b",")?;
        }
        writer.string(id.as_str())?;
    }
    writer.raw(b"]")
}
fn write_bag(writer: &mut CanonicalWriter, entries: &[OpaqueEntry]) -> Result<(), EncodeError> {
    if entries.is_empty() {
        return Ok(());
    }
    writer.raw(br#","extensionData":{"#)?;
    for (index, entry) in entries.iter().enumerate() {
        if index != 0 {
            writer.raw(b",")?;
        }
        writer.string(entry.feature_token())?;
        writer.raw(b":")?;
        // Only immutable canonical values retained by actual bounded decode.
        writer.raw(entry.canonical_value_bytes())?;
    }
    writer.raw(b"}")
}
fn write_block(
    writer: &mut CanonicalWriter,
    block: &Block,
    entries: &[OpaqueEntry],
) -> Result<(), EncodeError> {
    // All known field names are ASCII, so literal UTF-16 lexical key order
    // is identical to ASCII lexical order. The core already guarantees
    // semantic root/children/preorder, canonical coalesced runs and exact
    // scalar/EGC coordinates. No arbitrary maps or Rust struct fields.
    writer.raw(br#"{"blockId":"#)?;
    writer.string(block.id().as_str())?;
    writer.raw(br#","childIds":"#)?;
    ids(writer, block.child_ids())?;
    write_bag(writer, entries)?;
    if let Some(text) = block.rich_text() {
        writer.raw(br#","markRuns":["#)?;
        for (index, run) in text.runs().iter().enumerate() {
            if index != 0 {
                writer.raw(b",")?;
            }
            writer.raw(br#"{"endByte":"#)?;
            writer.unsigned(run.end_byte())?;
            writer.raw(br#","marks":["#)?;
            for (mark_index, mark) in run.marks().iter().enumerate() {
                if mark_index != 0 {
                    writer.raw(b",")?;
                }
                let token = match mark {
                    Mark::Bold => "bold",
                    Mark::Emphasis => "emphasis",
                };
                writer.string(token)?;
            }
            writer.raw(br#"],"startByte":"#)?;
            writer.unsigned(run.start_byte())?;
            writer.raw(b"}")?;
        }
        writer.raw(b"]")?;
    }
    writer.raw(br#","properties":{"#)?;
    if let BlockProperties::Heading { level } = block.properties() {
        writer.raw(br#""level":"#)?;
        writer.unsigned(level.get() as usize)?;
    }
    writer.raw(b"}")?;
    if let Some(text) = block.text() {
        writer.raw(br#","text":"#)?;
        writer.string(text)?;
    }
    writer.raw(br#","type":"#)?;
    writer.string(match block.block_type() {
        BlockType::Group => "group",
        BlockType::Paragraph => "paragraph",
        BlockType::Heading => "heading",
    })?;
    writer.raw(b"}")
}
fn write_snapshot(
    writer: &mut CanonicalWriter,
    view: KnownView<'_>,
    optional: &[String],
    bags: Option<&OpaqueBags>,
) -> Result<(), EncodeError> {
    writer.raw(br#"{"blocks":["#)?;
    for (index, block) in view.model.blocks().iter().enumerate() {
        if index != 0 {
            writer.raw(b",")?;
        }
        write_block(
            writer,
            block,
            bags.map_or(&[], |bags| bags.for_block(block.id())),
        )?;
    }
    writer.raw(br#"],"documentId":"#)?;
    writer.string(view.model.document_id().as_str())?;
    writer.raw(br#","encoding":"#)?;
    writer.string(ENCODING)?;
    if let Some(bags) = bags {
        write_bag(writer, bags.document())?;
    }
    writer.raw(br#","format":"#)?;
    writer.string(FORMAT)?;
    writer.raw(br#","formatVersion":"#)?;
    writer.unsigned(FORMAT_VERSION as usize)?;
    writer.raw(br#","optionalFeatures":["#)?;
    for (index, feature) in optional.iter().enumerate() {
        if index != 0 {
            writer.raw(b",")?;
        }
        writer.string(feature)?;
    }
    writer.raw(br#"],"requiredFeatures":[],"rootChildIds":"#)?;
    ids(writer, view.model.root_child_ids())?;
    writer.raw(br#","schema":{"id":"#)?;
    writer.string(view.schema.id())?;
    writer.raw(br#","version":"#)?;
    writer.unsigned(view.schema.version() as usize)?;
    writer.raw(br#"},"segmentationProfile":"#)?;
    writer.string(SEGMENTATION_PROFILE)?;
    writer.raw(br#","validationProfile":"#)?;
    writer.string(view.profile)?;
    writer.raw(b"}")
}

/// Serialize one immutable admitted known-core snapshot. First measure the
/// exact UTF-8 escaped output against the inclusive framing bound without
/// allocating an output buffer. Reserve only the checked size and write the
/// same fields from the same immutable model. No partial Vec is observable
/// on failure; the original snapshot remains usable.
pub fn encode_snapshot(
    snapshot: &SchemaBoundSnapshot,
    target: EncodeTarget<'_>,
) -> Result<Vec<u8>, EncodeError> {
    check_target(target)?;
    let view = KnownView::known(snapshot);
    preflight(view)?;
    write_checked(view, &[], None)
}
/// Explicit native fixed-schema opt-in export. A real constrained view
/// retains its minted schema identity and actual immutable semantic model;
/// Stage B ordinary local views cannot impersonate this fixed schema. The
/// caller supplies the exact fixed factory, not arbitrary schema text or
/// raw bound Arc. The ordinary encoder's review-only guard remains unchanged.
pub fn encode_native_callout_snapshot(
    snapshot: &ConstrainedSnapshotView,
    factory: &NativeCalloutSchema,
    target: EncodeTarget<'_>,
) -> Result<Vec<u8>, EncodeError> {
    check_target(target)?;
    let view = KnownView {
        schema: snapshot.schema_identity(),
        profile: snapshot.validation_profile(),
        model: snapshot.model(),
    };
    if view.schema != factory.schema_identity() {
        return Err(EncodeError::UnsupportedSchema);
    }
    if view.profile != factory.validation_profile() {
        return Err(EncodeError::UnsupportedValidationProfile);
    }
    identity(view.schema.id())?;
    preflight_known_rows(view)?;
    write_checked(view, &[], None)
}
/// Only the actual codec carrier can supply the checked immutable opaque
/// bag set alongside a restricted guard view; no public plain target flag.
pub(crate) fn encode_opaque_view(
    snapshot: &GuardedSnapshotView,
    optional: &[String],
    bags: &OpaqueBags,
) -> Result<Vec<u8>, EncodeError> {
    checked_add(0, optional.len(), PortableLimit::Features)?;
    for feature in optional {
        identity(feature)?;
    }
    if !bags.valid_for(snapshot, optional) || optional.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(EncodeError::OpaqueExtensionPreservationRequired);
    }
    let view = KnownView::guarded(snapshot);
    preflight(view)?;
    write_checked(view, optional, Some(bags))
}
fn write_checked(
    view: KnownView<'_>,
    optional: &[String],
    bags: Option<&OpaqueBags>,
) -> Result<Vec<u8>, EncodeError> {
    let maximum = PortableLimit::EnvelopeBytes.maximum();
    let mut measure = CanonicalWriter::measure(maximum);
    write_snapshot(&mut measure, view, optional, bags)?;
    let mut writer = CanonicalWriter::output(measure.len(), maximum)?;
    write_snapshot(&mut writer, view, optional, bags)?;
    writer.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_unknown_schema_and_profile_guards_do_not_guess() {
        // Actual bound core snapshots can only be minted for supported
        // review-core; exercise the independent finite export guard without
        // forging an impossible admitted model.
        assert_eq!(
            check_schema(
                &SchemaIdentity::new("unsupported.schema", 1).unwrap(),
                CORE_VALIDATION_PROFILE
            ),
            Err(EncodeError::UnsupportedSchema)
        );
        assert_eq!(
            check_schema(
                &SchemaIdentity::new("solace.review-core", 2).unwrap(),
                CORE_VALIDATION_PROFILE
            ),
            Err(EncodeError::UnsupportedSchema)
        );
        assert_eq!(
            check_schema(
                &SchemaIdentity::new("solace.review-core", 1).unwrap(),
                "unknown-profile"
            ),
            Err(EncodeError::UnsupportedValidationProfile)
        );
    }
}
