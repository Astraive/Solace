//! Only the approved synthetic old grammar, compiled in codec tests.
//! Reuse actual strict JSON, field decoding, quotas and core admission;
//! no separate generic parser, live decoder fallback or opaque deletion.
use super::*;
use crate::migration::{CURRENT_IDENTITY, MigrationIdentity};

pub(crate) const FIXTURE_FORMAT: &str = "solace.synthetic-migration-fixture";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LayoutHint {
    Compact,
    Spacious,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SourceRange {
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Copy)]
pub(crate) struct KnownHint {
    pub value: LayoutHint,
    pub source_value: SourceRange,
}
pub(crate) struct FixtureSource {
    pub identity: MigrationIdentity<'static>,
    pub snapshot: Arc<SchemaBoundSnapshot>,
    pub text_blocks: usize,
    pub hint: Option<KnownHint>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FixtureSourceError {
    MissingRoute,
    AmbiguousLegacyField,
    UnsupportedLegacyField,
    OpaqueExtensionPreservationRequired,
    UnsupportedLayoutHint,
    Decode(DecodeError),
}
impl From<DecodeError> for FixtureSourceError {
    fn from(value: DecodeError) -> Self {
        Self::Decode(value)
    }
}
type FixtureResult<T> = std::result::Result<T, FixtureSourceError>;

fn fixture_block(span: Span<'_>, budget: &mut Budget) -> FixtureResult<SchemaBlockInput> {
    // Recognize both old and current slots only to refuse an ambiguous
    // document explicitly. Current-only fields are not an old grammar.
    let [
        id,
        kind,
        props,
        children,
        old_text,
        old_runs,
        current_text,
        current_runs,
        extension,
    ] = fields(
        span,
        [
            "blockId",
            "type",
            "properties",
            "childIds",
            "legacyText",
            "legacyMarkRuns",
            "text",
            "markRuns",
            "extensionData",
        ],
    )?;
    if (old_text.is_some() && current_text.is_some())
        || (old_runs.is_some() && current_runs.is_some())
    {
        return Err(FixtureSourceError::AmbiguousLegacyField);
    }
    if current_text.is_some() || current_runs.is_some() {
        return Err(FixtureSourceError::UnsupportedLegacyField);
    }
    if extension.is_some() {
        return Err(FixtureSourceError::OpaqueExtensionPreservationRequired);
    }
    let mut opaque = Vec::new();
    let input = block_parts(
        [id, kind, props, children, old_text, old_runs, None],
        &[],
        budget,
        &mut opaque,
    )?;
    if !opaque.is_empty() {
        return Err(DecodeError::Internal(DecodeFault::InconsistentAdmission).into());
    }
    Ok(input)
}

fn layout_hint(span: Span<'_>, source: &[u8]) -> FixtureResult<KnownHint> {
    let name = match span.string(8, DecodeError::field()) {
        Ok(name) => name,
        Err(error @ DecodeError::Internal(_)) => return Err(error.into()),
        Err(DecodeError::Rejected(_)) => return Err(FixtureSourceError::UnsupportedLayoutHint),
    };
    let value = match name.as_str() {
        "compact" => LayoutHint::Compact,
        "spacious" => LayoutHint::Spacious,
        _ => return Err(FixtureSourceError::UnsupportedLayoutHint),
    };
    let range = span
        .source_range(source)
        .ok_or(DecodeError::Internal(DecodeFault::InconsistentAdmission))?;
    Ok(KnownHint {
        value,
        source_value: SourceRange {
            start: range.start,
            end: range.end,
        },
    })
}

/// Fully admit the exact fixture grammar in its own declared identity.
/// Calling the ordinary production decoder with these bytes still refuses.
/// Only the separately known hint may be reported as a loss; arbitrary
/// unknown or opaque fields cannot reach the candidate encoder.
pub(crate) fn decode_fixture_v0(source: &[u8]) -> FixtureResult<FixtureSource> {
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
        hint,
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
            "legacyLayoutHint",
            "extensionData",
        ],
    )?;
    if required(format)?.string(
        FIXTURE_FORMAT.len().max(FORMAT.len()),
        DecodeError::portable(PortableReason::UnsupportedFormat),
    )? != FIXTURE_FORMAT
        || required(version)?.integer()? != 0
    {
        return Err(FixtureSourceError::MissingRoute);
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
        return Err(DecodeError::field().into());
    }
    if !required_tokens.is_empty() {
        return Err(DecodeError::portable(PortableReason::UnsupportedRequiredFeature).into());
    }
    if !optional.is_empty() || extension.is_some() {
        return Err(FixtureSourceError::OpaqueExtensionPreservationRequired);
    }
    let hint = hint.map(|span| layout_hint(span, source)).transpose()?;
    let blocks = required(blocks)?;
    let mut count = 0;
    blocks.array_guarded(
        &mut count,
        |count| add(count, 1, core_limit(PublicLimit::BlockCount)),
        |_, _| Ok(()),
    )?;
    let mut budget = Budget::default();
    let roots = id_list(required(roots)?, &mut budget.references)?;
    let mut inputs = Vec::with_capacity(count);
    let mut text_blocks = 0;
    // Preserve the actual typed fixture-specific refusal instead of flattening
    // it into a generic JSON error through the ordinary Span callback.
    let mut refusal = None;
    let traversal = blocks.array(|span| match fixture_block(span, &mut budget) {
        Ok(input) => {
            if input.text.is_some() {
                text_blocks += 1;
            }
            inputs.push(input);
            Ok(())
        }
        Err(error) => {
            refusal = Some(error);
            Err(DecodeError::field())
        }
    });
    if let Some(error) = refusal {
        return Err(error);
    }
    traversal?;
    let snapshot = admit_snapshot(schema, id, roots, inputs)?;
    Ok(FixtureSource {
        identity: MigrationIdentity {
            format: FIXTURE_FORMAT,
            format_version: 0,
            ..CURRENT_IDENTITY
        },
        snapshot,
        text_blocks,
        hint,
    })
}
