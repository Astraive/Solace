//! Test-only projection of the already prepared CODEC-007 route. Only the
//! exact complete underlying report can release a separate approved copy;
//! no new converter, hash, import/adoption authority or production route.
use super::Coverage;
use crate::migration::fixture::{
    Approval, ApprovalFailure, ApprovedMigration, CandidateBinding, FailureDisposition, LossItem,
    MigrationFailure, PreparedMigration, Transformation, prepare,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SyntheticOutcome {
    MigrationPreviewLossless,
    MigrationPreviewLossy,
    RejectedUnsupported,
    RejectedInvalid,
    Held,
}

pub(super) enum SyntheticPreviewResult<'a> {
    Prepared(Box<SyntheticImportPreview<'a>>),
    Rejected(SyntheticPreviewFailure),
}

pub(super) struct SyntheticImportPreview<'a> {
    candidate: PreparedMigration<'a>,
}

/// The approved understood semantic loss, projected directly from its
/// complete bound report. Static meaning is not arbitrary input text.
#[derive(Clone, Copy)]
pub(super) struct LossWarning(LossItem);
impl LossWarning {
    pub(super) fn item(self) -> LossItem {
        self.0
    }
    pub(super) fn original_required_for_recovery(self) -> bool {
        true
    }
    pub(super) fn exact_loss_acknowledgement_required(self) -> bool {
        true
    }
    pub(super) fn message(self) -> &'static str {
        "The known synthetic layout preference is omitted from the separate v1 candidate; recovering it requires the unchanged original."
    }
}

impl SyntheticImportPreview<'_> {
    pub(super) fn outcome(&self) -> SyntheticOutcome {
        if self.candidate.report().loss.is_some() {
            SyntheticOutcome::MigrationPreviewLossy
        } else {
            SyntheticOutcome::MigrationPreviewLossless
        }
    }
    pub(super) fn coverage(&self) -> Coverage {
        Coverage::Complete
    }
    pub(super) fn transformations(&self) -> [Transformation; 4] {
        self.candidate.report().transformations
    }
    pub(super) fn loss_warning(&self) -> Option<LossWarning> {
        self.candidate.report().loss.map(LossWarning)
    }
    pub(super) fn binding(&self) -> &CandidateBinding {
        &self.candidate.report().binding
    }
    pub(super) fn approve(
        self,
        decision: Approval<'_>,
    ) -> Result<ApprovedMigration, ApprovalFailure> {
        // Complete binding is already the hash of every actual underlying
        // transformation/loss and validated source/target identity. This
        // projection adds only fixed meanings and cannot mutate that report.
        self.candidate.approve(decision)
    }
}

pub(super) struct SyntheticPreviewFailure(MigrationFailure);
impl SyntheticPreviewFailure {
    pub(super) fn outcome(&self) -> SyntheticOutcome {
        match self.0.disposition() {
            FailureDisposition::Unsupported => SyntheticOutcome::RejectedUnsupported,
            FailureDisposition::Invalid => SyntheticOutcome::RejectedInvalid,
            FailureDisposition::Hold => SyntheticOutcome::Held,
        }
    }
    pub(super) fn coverage(&self) -> Coverage {
        Coverage::Partial
    }
    pub(super) fn failure(&self) -> MigrationFailure {
        self.0
    }
}

pub(super) fn prepare_synthetic_preview(source: &[u8]) -> SyntheticPreviewResult<'_> {
    match prepare(source) {
        Ok(candidate) => {
            SyntheticPreviewResult::Prepared(Box::new(SyntheticImportPreview { candidate }))
        }
        Err(failure) => SyntheticPreviewResult::Rejected(SyntheticPreviewFailure(failure)),
    }
}
