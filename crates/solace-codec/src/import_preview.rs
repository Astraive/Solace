//! Bounded read-only assessment of the actual portable decoder. No model,
//! editable carrier, migration route, candidate or host authority is returned.
use crate::{
    decode::{DecodedEnvelope, decode_snapshot_observed},
    decode_error::{DecodeError, DecodeFault},
    encode::{ENCODING, FORMAT, FORMAT_VERSION, SEGMENTATION_PROFILE},
    strict_json::{Kind, Span, lex},
};
use solace_core::block_schema::CORE_VALIDATION_PROFILE;
use std::{fmt, ops::Range};

pub const REPORT_PAGE_RECORDS: usize = 128;
pub const REPORT_MAX_RECORDS: usize = 10_000;
pub const REPORT_MAX_BYTES: usize = 8 * 1024 * 1024;
pub const NAME_MAX_BYTES: usize = 256;
// Conservative fixed logical artifact accounting, independent of native
// layout: finite tags, static reason identity, four optional coordinates,
// two range endpoints and framing. No caller strings in retained findings.
// The record cap binds first for this representation.
const REPORT_HEADER_CHARGE: usize = 256;
const REPORT_FINDING_CHARGE: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreviewOutcome {
    ValidatedCompatible,
    InspectionOnlyPreserved,
    RejectedUnsupported,
    RejectedInvalid,
    RejectedReportLimit,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Coverage {
    Complete,
    Partial,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreviewReportLimit {
    Records,
    Bytes,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FindingKind {
    Unsupported,
    PreservedOpaque,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Subject {
    Format,
    FormatVersion,
    Encoding,
    Schema,
    ValidationProfile,
    SegmentationProfile,
    RequiredFeature,
    OptionalFeature,
    StructuralField,
    BlockType,
    Mark,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenRole {
    Key,
    StringValue,
    Number,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FindingDisposition {
    NoTarget,
    RetainedInertInspectionOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NameResolutionError {
    UnknownFinding,
    Unavailable,
    TooLong,
    NotName,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Position {
    pub(crate) block_row: Option<usize>,
    pub(crate) declaration_ordinal: Option<usize>,
    pub(crate) mark_run_ordinal: Option<usize>,
}

impl Position {
    pub(crate) fn block(row: usize) -> Self {
        Self {
            block_row: Some(row),
            ..Self::default()
        }
    }
    pub(crate) fn declaration(ordinal: usize) -> Self {
        Self {
            declaration_ordinal: Some(ordinal),
            ..Self::default()
        }
    }
    pub(crate) fn mark(row: usize, run: usize) -> Self {
        Self {
            block_row: Some(row),
            mark_run_ordinal: Some(run),
            ..Self::default()
        }
    }
}

/// A finite local compatibility record. Locators are only original-source
/// token extents, never excerpts or copied unknown names.
pub struct Finding {
    kind: FindingKind,
    subject: Subject,
    reason: &'static str,
    token_role: Option<TokenRole>,
    token_range: Option<Range<usize>>,
    position: Position,
}
impl Finding {
    pub fn kind(&self) -> FindingKind {
        self.kind
    }
    pub fn subject(&self) -> Subject {
        self.subject
    }
    pub fn reason(&self) -> &'static str {
        self.reason
    }
    pub fn disposition(&self) -> FindingDisposition {
        match self.kind {
            FindingKind::Unsupported => FindingDisposition::NoTarget,
            FindingKind::PreservedOpaque => FindingDisposition::RetainedInertInspectionOnly,
        }
    }
    pub fn token_role(&self) -> Option<TokenRole> {
        self.token_role
    }
    pub fn token_range(&self) -> Option<Range<usize>> {
        self.token_range.clone()
    }
    pub fn block_row(&self) -> Option<usize> {
        self.position.block_row
    }
    pub fn declaration_ordinal(&self) -> Option<usize> {
        self.position.declaration_ordinal
    }
    pub fn mark_run_ordinal(&self) -> Option<usize> {
        self.position.mark_run_ordinal
    }
}
impl fmt::Debug for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Finding")
            .field("kind", &self.kind)
            .field("subject", &self.subject)
            .field("reason", &self.reason)
            .field("disposition", &self.disposition())
            .finish()
    }
}

/// Complete current known format identity, with actual feature declaration
/// count. Exact optional names remain the report's separate local locators.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidatedCurrentIdentity {
    pub format: &'static str,
    pub format_version: u32,
    pub encoding: &'static str,
    pub schema_id: &'static str,
    pub schema_version: u32,
    pub validation_profile: &'static str,
    pub segmentation_profile: &'static str,
    pub required_features: usize,
    pub optional_features: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceDigestStatus {
    /// This ordinary local assessment binds to the exact immutable borrow.
    /// No runtime SHA-256 is computed or asserted.
    NotComputed,
}

/// Holds an exact immutable source borrow for caller-local name resolution.
/// No public snapshot, target bytes, accepted import, or modifying API.
/// ```compile_fail
/// use solace_codec::import_preview::preview_import;
/// let preview = preview_import(b"{}");
/// let _ = preview.into_snapshot();
/// ```
pub struct ImportPreview<'a> {
    source: &'a [u8],
    outcome: PreviewOutcome,
    coverage: Coverage,
    diagnostic: Option<DecodeError>,
    report_limit: Option<PreviewReportLimit>,
    identity: Option<ValidatedCurrentIdentity>,
    findings: Vec<Finding>,
}

impl fmt::Debug for ImportPreview<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImportPreview")
            .field("outcome", &self.outcome)
            .field("coverage", &self.coverage)
            .field("diagnostic", &self.diagnostic)
            .field("report_limit", &self.report_limit)
            .field("finding_count", &self.findings.len())
            .finish()
    }
}

impl ImportPreview<'_> {
    pub fn outcome(&self) -> PreviewOutcome {
        self.outcome
    }
    pub fn coverage(&self) -> Coverage {
        self.coverage
    }
    pub fn diagnostic(&self) -> Option<DecodeError> {
        self.diagnostic
    }
    pub fn report_limit(&self) -> Option<PreviewReportLimit> {
        self.report_limit
    }
    pub fn source_byte_length(&self) -> usize {
        self.source.len()
    }
    pub fn source_digest_status(&self) -> SourceDigestStatus {
        SourceDigestStatus::NotComputed
    }
    pub fn validated_current_identity(&self) -> Option<ValidatedCurrentIdentity> {
        self.identity
    }
    /// Number of retained report rows, not all encountered source records.
    /// Partial or report-limited assessments are not a complete scan.
    pub fn finding_count(&self) -> usize {
        self.findings.len()
    }
    pub fn finding(&self, index: usize) -> Option<&Finding> {
        self.findings.get(index)
    }
    pub fn finding_page(&self, index: usize) -> Option<&[Finding]> {
        let start = index.checked_mul(REPORT_PAGE_RECORDS)?;
        if start >= self.findings.len() {
            return (start == 0 && self.findings.is_empty()).then_some(&[]);
        }
        let end = start
            .saturating_add(REPORT_PAGE_RECORDS)
            .min(self.findings.len());
        self.findings.get(start..end)
    }

    /// Resolve only an existing report-owned name locator against this
    /// exact source borrow, never an arbitrary caller-supplied byte range.
    /// The raw token is bounded before decoding; caller must render inertly.
    pub fn resolve_name(&self, index: usize) -> Result<String, NameResolutionError> {
        let item = self
            .finding(index)
            .ok_or(NameResolutionError::UnknownFinding)?;
        match item.token_role {
            Some(TokenRole::Key | TokenRole::StringValue) => {}
            Some(TokenRole::Number) => return Err(NameResolutionError::NotName),
            None => return Err(NameResolutionError::Unavailable),
        }
        let raw = self
            .source
            .get(
                item.token_range
                    .clone()
                    .ok_or(NameResolutionError::Unavailable)?,
            )
            .ok_or(NameResolutionError::Unavailable)?;
        // Each decoded UTF-8 byte can require at most six raw JSON bytes,
        // plus two delimiters. A longer token cannot fit the decoded bound.
        if raw.len() > 6 * NAME_MAX_BYTES + 2 {
            return Err(NameResolutionError::TooLong);
        }
        let token = lex(raw).map_err(|_| NameResolutionError::Unavailable)?;
        if token.kind() != Kind::String {
            return Err(NameResolutionError::NotName);
        }
        token
            .string(NAME_MAX_BYTES, DecodeError::field())
            .map_err(|error| match error {
                DecodeError::Rejected(_) => NameResolutionError::TooLong,
                DecodeError::Internal(_) => NameResolutionError::Unavailable,
            })
    }
}

struct Declaration {
    name: String,
    required: bool,
    used: bool,
    locator: Option<Range<usize>>,
    ordinal: usize,
}

/// Optional private observation sink inside the actual decoder; normal
/// decode passes None. Temporary declaration names are bounded by existing
/// decoder identity/feature limits and never retained in ImportPreview.
pub(crate) struct Observer<'a> {
    source: &'a [u8],
    findings: Vec<Finding>,
    declarations: Vec<Declaration>,
    logical_charge: usize,
    limit: Option<PreviewReportLimit>,
}

fn next_report_charge(current: usize) -> Option<usize> {
    current
        .checked_add(REPORT_FINDING_CHARGE)
        .filter(|n| *n <= REPORT_MAX_BYTES)
}

fn unavailable() -> DecodeError {
    DecodeError::Internal(DecodeFault::Unavailable)
}
impl<'a> Observer<'a> {
    fn new(source: &'a [u8]) -> Self {
        Self {
            source,
            findings: Vec::new(),
            declarations: Vec::new(),
            logical_charge: REPORT_HEADER_CHARGE,
            limit: None,
        }
    }
    fn push(&mut self, finding: Finding) -> Result<(), DecodeError> {
        if self.findings.len() >= REPORT_MAX_RECORDS {
            self.limit = Some(PreviewReportLimit::Records);
            // Internal control abort in observed decode only; preview maps
            // this exact recorded budget to its separate report refusal.
            return Err(unavailable());
        }
        let Some(next) = next_report_charge(self.logical_charge) else {
            self.limit = Some(PreviewReportLimit::Bytes);
            return Err(unavailable());
        };
        self.findings.try_reserve(1).map_err(|_| unavailable())?;
        self.findings.push(finding);
        self.logical_charge = next;
        Ok(())
    }
    pub(crate) fn unsupported(
        &mut self,
        span: Span<'a>,
        subject: Subject,
        role: TokenRole,
        position: Position,
        reason: &'static str,
    ) -> Result<(), DecodeError> {
        let range = span.source_range(self.source);
        self.push(Finding {
            kind: FindingKind::Unsupported,
            subject,
            reason,
            token_role: range.as_ref().map(|_| role),
            token_range: range,
            position,
        })
    }
    pub(crate) fn declaration(
        &mut self,
        span: Span<'a>,
        name: &str,
        required: bool,
        ordinal: usize,
    ) -> Result<(), DecodeError> {
        self.declarations
            .try_reserve(1)
            .map_err(|_| unavailable())?;
        let mut owned = String::new();
        owned
            .try_reserve_exact(name.len())
            .map_err(|_| unavailable())?;
        owned.push_str(name);
        self.declarations.push(Declaration {
            name: owned,
            required,
            used: false,
            locator: span.source_range(self.source),
            ordinal,
        });
        Ok(())
    }
    pub(crate) fn required_refusal(&mut self) -> Result<(), DecodeError> {
        for index in 0..self.declarations.len() {
            let declaration = &self.declarations[index];
            if !declaration.required {
                continue;
            }
            self.push(Finding {
                kind: FindingKind::Unsupported,
                subject: Subject::RequiredFeature,
                reason: "unsupported-required-feature",
                token_role: declaration.locator.as_ref().map(|_| TokenRole::StringValue),
                token_range: declaration.locator.clone(),
                position: Position::declaration(declaration.ordinal),
            })?;
        }
        Ok(())
    }
    pub(crate) fn opaque_entry(
        &mut self,
        span: Span<'a>,
        token: &str,
        block_row: Option<usize>,
    ) -> Result<(), DecodeError> {
        let declaration = self
            .declarations
            .iter_mut()
            .find(|d| !d.required && d.name == token)
            .ok_or(unavailable())?;
        declaration.used = true;
        let range = span.source_range(self.source);
        self.push(Finding {
            kind: FindingKind::PreservedOpaque,
            subject: Subject::OptionalFeature,
            reason: "opaque-preserved",
            token_role: range.as_ref().map(|_| TokenRole::Key),
            token_range: range,
            position: Position {
                block_row,
                ..Position::default()
            },
        })
    }
    fn finish_optional(&mut self) -> Result<(), DecodeError> {
        for index in 0..self.declarations.len() {
            let declaration = &self.declarations[index];
            if declaration.required || declaration.used {
                continue;
            }
            self.push(Finding {
                kind: FindingKind::PreservedOpaque,
                subject: Subject::OptionalFeature,
                reason: "opaque-preserved",
                token_role: declaration.locator.as_ref().map(|_| TokenRole::StringValue),
                token_range: declaration.locator.clone(),
                position: Position::declaration(declaration.ordinal),
            })?;
        }
        Ok(())
    }
}

fn identity(optional_features: usize) -> ValidatedCurrentIdentity {
    ValidatedCurrentIdentity {
        format: FORMAT,
        format_version: FORMAT_VERSION,
        encoding: ENCODING,
        schema_id: "solace.review-core",
        schema_version: 1,
        validation_profile: CORE_VALIDATION_PROFILE,
        segmentation_profile: SEGMENTATION_PROFILE,
        required_features: 0,
        optional_features,
    }
}

/// Assess the same bounded v1 decoder exactly once. Fully admitted ordinary
/// values are dropped, never adopted. Rejected/partial reports cannot imply
/// that any previous opaque findings were successfully retained.
pub fn preview_import(source: &[u8]) -> ImportPreview<'_> {
    let mut observer = Observer::new(source);
    let decoded = decode_snapshot_observed(source, Some(&mut observer));
    let (mut outcome, mut diagnostic, mut identity) = match decoded {
        Ok(DecodedEnvelope::Editable(_)) => {
            (PreviewOutcome::ValidatedCompatible, None, Some(identity(0)))
        }
        Ok(DecodedEnvelope::InspectionOnly(value)) => match observer.finish_optional() {
            Ok(()) => (
                PreviewOutcome::InspectionOnlyPreserved,
                None,
                Some(identity(value.optional_features().len())),
            ),
            Err(error) => (PreviewOutcome::Unavailable, Some(error), None),
        },
        Err(error) => {
            let outcome = match error {
                DecodeError::Rejected(d) if d.is_unsupported_meaning() => {
                    PreviewOutcome::RejectedUnsupported
                }
                DecodeError::Rejected(_) => PreviewOutcome::RejectedInvalid,
                DecodeError::Internal(_) => PreviewOutcome::Unavailable,
            };
            (outcome, Some(error), None)
        }
    };
    if observer.limit.is_some() {
        outcome = PreviewOutcome::RejectedReportLimit;
        diagnostic = None;
        identity = None;
    }
    let coverage = match outcome {
        PreviewOutcome::ValidatedCompatible | PreviewOutcome::InspectionOnlyPreserved => {
            Coverage::Complete
        }
        _ => Coverage::Partial,
    };
    if coverage == Coverage::Partial {
        // Previously observed opaque entries are not successful retention
        // when any later validation or report budget failed.
        observer
            .findings
            .retain(|item| item.kind == FindingKind::Unsupported);
    }
    observer
        .findings
        .sort_by_key(|item| item.token_range.as_ref().map_or(usize::MAX, |r| r.start));
    ImportPreview {
        source,
        outcome,
        coverage,
        diagnostic,
        report_limit: observer.limit,
        identity,
        findings: observer.findings,
    }
}

#[cfg(test)]
mod synthetic_tests;

#[cfg(test)]
mod synthetic;

#[cfg(test)]
mod report_charge_tests {
    use super::*;
    #[test]
    fn fixed_report_accounting_has_checked_byte_bound_and_smaller_record_maximum() {
        // Arithmetic calibration only: real 10k/+1 fixture separately
        // verifies the actual record boundary. No fabricated 8MiB input.
        assert_eq!(
            REPORT_HEADER_CHARGE + REPORT_MAX_RECORDS * REPORT_FINDING_CHARGE,
            1_280_256
        );
        const {
            assert!(
                REPORT_HEADER_CHARGE + REPORT_MAX_RECORDS * REPORT_FINDING_CHARGE
                    < REPORT_MAX_BYTES
            );
        }
        assert_eq!(
            next_report_charge(REPORT_MAX_BYTES - REPORT_FINDING_CHARGE),
            Some(REPORT_MAX_BYTES)
        );
        assert_eq!(
            next_report_charge(REPORT_MAX_BYTES - REPORT_FINDING_CHARGE + 1),
            None
        );
        assert_eq!(next_report_charge(usize::MAX), None);
    }
}
