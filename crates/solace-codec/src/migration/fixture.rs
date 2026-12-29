//! Actual owner-approved fixture-only migration qualification. This module
//! is compiled only in codec unit tests, never the production registry.
//! A prepared candidate is not an accepted import or live session change.
use super::{CURRENT_IDENTITY, MigrationIdentity, MigrationRoute};
pub(crate) use crate::decode::fixture_migration::{LayoutHint, SourceRange};
use crate::{
    decode::{
        DecodedEnvelope, decode_snapshot,
        fixture_migration::{FIXTURE_FORMAT, FixtureSourceError, decode_fixture_v0},
    },
    decode_error::DecodeError,
    encode::{EncodeError, EncodeTarget, encode_snapshot},
};
use sha2::{Digest, Sha256};
use solace_core::{block_schema::SchemaBoundSnapshot, model::DocumentId};

pub(crate) const FIXTURE_ROUTE: MigrationRoute = MigrationRoute {
    id: "fixture-legacy-v0-to-v1",
    revision: 1,
    source: MigrationIdentity {
        format: FIXTURE_FORMAT,
        format_version: 0,
        ..CURRENT_IDENTITY
    },
    target: CURRENT_IDENTITY,
    permitted_loss_fields: &["legacyLayoutHint"],
};
const FIXTURE_ROUTES: &[MigrationRoute] = &[FIXTURE_ROUTE];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FailureDisposition {
    Unsupported,
    Hold,
    Invalid,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MigrationFailure {
    MissingRoute,
    AmbiguousLegacyField,
    UnsupportedLegacyField,
    OpaqueExtensionPreservationRequired,
    UnsupportedLayoutHint,
    Decode(DecodeError),
    Encode(EncodeError),
    InconsistentTarget,
}
impl MigrationFailure {
    pub(crate) fn disposition(self) -> FailureDisposition {
        match self {
            Self::MissingRoute | Self::UnsupportedLegacyField => FailureDisposition::Unsupported,
            // Unsupported identity/meaning is distinct from an invalid
            // value of a known property (both may share SchemaMismatch).
            Self::Decode(DecodeError::Rejected(diagnostic))
                if matches!(
                    diagnostic.reason(),
                    "unsupported-format"
                        | "unsupported-format-version"
                        | "unsupported-format-encoding"
                        | "unsupported-schema"
                        | "unsupported-validation-profile"
                        | "unsupported-segmentation-profile"
                        | "unsupported-required-feature"
                        | "unsupported-format-field"
                        | "unknown-block-type"
                        | "unknown-mark"
                ) =>
            {
                FailureDisposition::Unsupported
            }
            Self::Decode(DecodeError::Rejected(_)) => FailureDisposition::Invalid,
            Self::AmbiguousLegacyField
            | Self::OpaqueExtensionPreservationRequired
            | Self::UnsupportedLayoutHint
            | Self::Decode(DecodeError::Internal(_))
            | Self::Encode(_)
            | Self::InconsistentTarget => FailureDisposition::Hold,
        }
    }
}
impl From<FixtureSourceError> for MigrationFailure {
    fn from(value: FixtureSourceError) -> Self {
        match value {
            FixtureSourceError::MissingRoute => Self::MissingRoute,
            FixtureSourceError::AmbiguousLegacyField => Self::AmbiguousLegacyField,
            FixtureSourceError::UnsupportedLegacyField => Self::UnsupportedLegacyField,
            FixtureSourceError::OpaqueExtensionPreservationRequired => {
                Self::OpaqueExtensionPreservationRequired
            }
            FixtureSourceError::UnsupportedLayoutHint => Self::UnsupportedLayoutHint,
            FixtureSourceError::Decode(error) => Self::Decode(error),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TransformationKind {
    FormatLabel,
    FormatVersion,
    LegacyTextField,
    LegacyMarkRunsField,
}
impl TransformationKind {
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::FormatLabel => "format",
            Self::FormatVersion => "formatVersion",
            Self::LegacyTextField => "legacyText-to-text",
            Self::LegacyMarkRunsField => "legacyMarkRuns-to-markRuns",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Transformation {
    pub kind: TransformationKind,
    pub count: usize,
}

/// One understood envelope display preference omitted by this exact route.
/// The actual source value token extent is bound to the immutable source
/// digest. This is local report material, not arbitrary diagnostic text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LossItem {
    pub value: LayoutHint,
    pub source_value: SourceRange,
}
impl LossItem {
    pub(crate) const fn field(self) -> &'static str {
        "legacyLayoutHint"
    }
    pub(crate) const fn reason(self) -> &'static str {
        "legacy-layout-hint-discarded"
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CandidateBinding {
    pub route: MigrationRoute,
    pub source_bytes: usize,
    pub target_bytes: usize,
    pub source_sha256: [u8; 32],
    pub target_sha256: [u8; 32],
    pub report_sha256: [u8; 32],
}
/// Only constructed after complete source admission, canonical target
/// creation, full independent target admission and semantic comparison.
/// Constant bounded findings (four named counts and at most one exact
/// known loss); document ID is private local report data, not Debug text.
pub(crate) struct MigrationReport {
    pub binding: CandidateBinding,
    pub document_id: DocumentId,
    pub transformations: [Transformation; 4],
    pub loss: Option<LossItem>,
}

pub(crate) struct PreparedMigration<'a> {
    source: &'a [u8],
    target: Vec<u8>,
    report: MigrationReport,
}

#[derive(Clone, Copy)]
pub(crate) enum Approval<'a> {
    Pending,
    Denied,
    Cancelled,
    Granted {
        binding: &'a CandidateBinding,
        acknowledged_loss: Option<LossItem>,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ApprovalFailure {
    NotGranted,
    Denied,
    Cancelled,
    BindingMismatch,
    LossAcknowledgementMismatch,
}
/// Separate copied bytes, not a document session/adoption operation.
pub(crate) struct ApprovedMigration(Vec<u8>);
impl ApprovedMigration {
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl<'a> PreparedMigration<'a> {
    pub(crate) fn source_bytes(&self) -> &'a [u8] {
        self.source
    }
    pub(crate) fn report(&self) -> &MigrationReport {
        &self.report
    }
    /// Default preparation is pending. Consuming any denial/cancellation or
    /// mismatched exact candidate drops the separate target without exposing
    /// bytes. A lossy candidate also needs affirmative item-specific consent.
    pub(crate) fn approve(
        self,
        decision: Approval<'_>,
    ) -> Result<ApprovedMigration, ApprovalFailure> {
        let (binding, acknowledged_loss) = match decision {
            Approval::Pending => return Err(ApprovalFailure::NotGranted),
            Approval::Denied => return Err(ApprovalFailure::Denied),
            Approval::Cancelled => return Err(ApprovalFailure::Cancelled),
            Approval::Granted {
                binding,
                acknowledged_loss,
            } => (binding, acknowledged_loss),
        };
        if *binding != self.report.binding
            || sha256(self.source) != binding.source_sha256
            || sha256(&self.target) != binding.target_sha256
            || report_digest(&self.report) != binding.report_sha256
        {
            return Err(ApprovalFailure::BindingMismatch);
        }
        if acknowledged_loss != self.report.loss {
            return Err(ApprovalFailure::LossAcknowledgementMismatch);
        }
        Ok(ApprovedMigration(self.target))
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut result = [0; 32];
    result.copy_from_slice(&digest);
    result
}
fn hash_extent(hash: &mut Sha256, extent: usize) {
    // All extents are bounded by the actual portable and core limits.
    hash.update((extent as u64).to_le_bytes());
}
fn hash_string(hash: &mut Sha256, value: &str) {
    hash_extent(hash, value.len());
    hash.update(value.as_bytes());
}
fn hash_tokens(hash: &mut Sha256, tokens: &[&str]) {
    hash_extent(hash, tokens.len());
    for token in tokens {
        hash_string(hash, token);
    }
}
fn hash_identity(hash: &mut Sha256, identity: MigrationIdentity<'_>) {
    hash_string(hash, identity.format);
    hash.update(identity.format_version.to_le_bytes());
    hash_string(hash, identity.encoding);
    hash_string(hash, identity.schema_id);
    hash.update(identity.schema_version.to_le_bytes());
    hash_string(hash, identity.validation_profile);
    hash_string(hash, identity.segmentation_profile);
    hash_tokens(hash, identity.required_features);
    hash_tokens(hash, identity.optional_features);
}
fn report_digest(report: &MigrationReport) -> [u8; 32] {
    // Explicit versioned, length-framed local digest input (not a new
    // portable representation). All public report fields except this
    // digest itself, plus complete validated semantic-preservation status.
    let mut hash = Sha256::new();
    hash_string(&mut hash, "solace.synthetic-migration-report.v1");
    hash_string(
        &mut hash,
        "complete-source-and-target-admission-known-semantics-verified",
    );
    let binding = report.binding;
    hash_string(&mut hash, binding.route.id);
    hash.update(binding.route.revision.to_le_bytes());
    hash_identity(&mut hash, binding.route.source);
    hash_identity(&mut hash, binding.route.target);
    hash_tokens(&mut hash, binding.route.permitted_loss_fields);
    hash_extent(&mut hash, binding.source_bytes);
    hash_extent(&mut hash, binding.target_bytes);
    hash.update(binding.source_sha256);
    hash.update(binding.target_sha256);
    hash_string(&mut hash, report.document_id.as_str());
    hash_extent(&mut hash, report.transformations.len());
    for transformation in report.transformations {
        hash_string(&mut hash, transformation.kind.id());
        hash_extent(&mut hash, transformation.count);
    }
    match report.loss {
        None => hash.update([0u8]),
        Some(loss) => {
            hash.update([1u8]);
            hash_string(&mut hash, loss.field());
            hash_string(&mut hash, loss.reason());
            hash_string(
                &mut hash,
                match loss.value {
                    LayoutHint::Compact => "compact",
                    LayoutHint::Spacious => "spacious",
                },
            );
            hash_extent(&mut hash, loss.source_value.start);
            hash_extent(&mut hash, loss.source_value.end);
        }
    }
    let digest = hash.finalize();
    let mut result = [0; 32];
    result.copy_from_slice(&digest);
    result
}

fn same_semantics(source: &SchemaBoundSnapshot, target: &SchemaBoundSnapshot) -> bool {
    source.schema_identity() == target.schema_identity()
        && source.validation_profile() == target.validation_profile()
        && source.model().document_id() == target.model().document_id()
        && source.root_child_ids() == target.root_child_ids()
        && source.blocks().len() == target.blocks().len()
        && source.blocks().iter().zip(target.blocks()).all(|(a, b)| {
            a.id() == b.id()
                && a.block_type() == b.block_type()
                && a.properties() == b.properties()
                && a.child_ids() == b.child_ids()
                && a.rich_text() == b.rich_text()
        })
}

pub(crate) fn prepare(source: &[u8]) -> Result<PreparedMigration<'_>, MigrationFailure> {
    prepare_to(source, &CURRENT_IDENTITY)
}
pub(crate) fn prepare_to<'a>(
    source: &'a [u8],
    target: &MigrationIdentity<'_>,
) -> Result<PreparedMigration<'a>, MigrationFailure> {
    // Actual bounded source grammar and whole source semantic admission;
    // its complete exact identity is established before route selection.
    let decoded = decode_fixture_v0(source)?;
    let route = FIXTURE_ROUTES
        .iter()
        .find(|route| route.source == decoded.identity && route.target == *target)
        .copied()
        .ok_or(MigrationFailure::MissingRoute)?;
    let target =
        encode_snapshot(&decoded.snapshot, EncodeTarget::v1()).map_err(MigrationFailure::Encode)?;
    // Independently decode the complete generated real v1 bytes with the
    // production decoder. Never use the synthetic source model as proof
    // that its written target is admitted or preserves exact semantics.
    let DecodedEnvelope::Editable(verified) =
        decode_snapshot(&target).map_err(MigrationFailure::Decode)?
    else {
        return Err(MigrationFailure::InconsistentTarget);
    };
    if !same_semantics(&decoded.snapshot, verified.snapshot()) {
        return Err(MigrationFailure::InconsistentTarget);
    }
    let loss = decoded.hint.map(|hint| LossItem {
        value: hint.value,
        source_value: hint.source_value,
    });
    if loss.is_some_and(|item| !route.permitted_loss_fields.contains(&item.field())) {
        return Err(MigrationFailure::UnsupportedLayoutHint);
    }
    let mut report = MigrationReport {
        binding: CandidateBinding {
            route,
            source_bytes: source.len(),
            target_bytes: target.len(),
            source_sha256: sha256(source),
            target_sha256: sha256(&target),
            report_sha256: [0; 32],
        },
        document_id: decoded.snapshot.model().document_id().clone(),
        transformations: [
            Transformation {
                kind: TransformationKind::FormatLabel,
                count: 1,
            },
            Transformation {
                kind: TransformationKind::FormatVersion,
                count: 1,
            },
            Transformation {
                kind: TransformationKind::LegacyTextField,
                count: decoded.text_blocks,
            },
            Transformation {
                kind: TransformationKind::LegacyMarkRunsField,
                count: decoded.text_blocks,
            },
        ],
        loss,
    };
    report.binding.report_sha256 = report_digest(&report);
    Ok(PreparedMigration {
        source,
        target,
        report,
    })
}
