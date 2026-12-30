//! Test-only preview of the exact owner-approved synthetic migration.
//! Uses actual #115 preparation and separate approved output, never a
//! production historical route or host session adoption.
use super::Coverage;
use super::synthetic::{SyntheticOutcome, SyntheticPreviewResult, prepare_synthetic_preview};
use crate::decode::{DecodedEnvelope, decode_snapshot};
use crate::decode_error::{DecodeError, PortableReason};
use crate::migration::fixture::{
    Approval, ApprovalFailure, LayoutHint, MigrationFailure, SourceRange, TransformationKind,
};
#[path = "../../tests/fixtures/preview_prior_session.rs"]
mod prior_session;

const A: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/import-preview-v1/accepted-v1.json");
const SOURCE: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/migration-v1/source-synthetic-v0.json");
const TARGET: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/migration-v1/target-v1.json");
const COMPACT: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/migration-v1/hint-compact.json");
const SPACIOUS: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/migration-v1/hint-spacious.json");
const UNKNOWN_HINT: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/migration-v1/hint-unrecognized.json");
const UNKNOWN_FIELD: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/migration-v1/unknown-structural-field.json");

fn prior_snapshot() -> std::sync::Arc<solace_core::block_schema::SchemaBoundSnapshot> {
    let DecodedEnvelope::Editable(value) = decode_snapshot(A).unwrap() else {
        panic!("known existing session")
    };
    value.into_snapshot()
}

#[test]
fn lossless_preview_names_actual_reviewed_transformations_without_loss() {
    let SyntheticPreviewResult::Prepared(preview) = prepare_synthetic_preview(SOURCE) else {
        panic!("actual fixture-only lossless preview")
    };
    assert_eq!(
        preview.outcome(),
        SyntheticOutcome::MigrationPreviewLossless
    );
    assert_eq!(preview.coverage(), Coverage::Complete);
    assert_eq!(
        preview.transformations().map(|t| (t.kind, t.count)),
        [
            (TransformationKind::FormatLabel, 1),
            (TransformationKind::FormatVersion, 1),
            (TransformationKind::LegacyTextField, 2),
            (TransformationKind::LegacyMarkRunsField, 2),
        ]
    );
    assert!(preview.loss_warning().is_none());
    let binding = *preview.binding();
    assert_eq!(binding.source_bytes, 852);
    assert_eq!(binding.target_bytes, 693);
    assert_eq!(binding.route.id, "fixture-legacy-v0-to-v1");
    assert_eq!(binding.route.revision, 1);
    let original = SOURCE.to_vec();
    prior_session::with_existing_session_unchanged(prior_snapshot(), || {
        let actual = preview
            .approve(Approval::Granted {
                binding: &binding,
                acknowledged_loss: None,
            })
            .unwrap();
        assert_eq!(actual.into_bytes(), TARGET);
    });
    assert_eq!(SOURCE, original);
}

#[test]
fn known_hint_loss_warning_is_itemized_and_explicit_cancel_does_not_emit() {
    for (source, value, end) in [
        (COMPACT, LayoutHint::Compact, 378),
        (SPACIOUS, LayoutHint::Spacious, 379),
    ] {
        let original = source.to_vec();
        let SyntheticPreviewResult::Prepared(preview) = prepare_synthetic_preview(source) else {
            panic!("actual known synthetic loss")
        };
        assert_eq!(preview.outcome(), SyntheticOutcome::MigrationPreviewLossy);
        assert_eq!(preview.coverage(), Coverage::Complete);
        let warning = preview.loss_warning().expect("one exact warning");
        assert_eq!(warning.item().value, value);
        assert_eq!(warning.item().source_value, SourceRange { start: 369, end });
        assert_eq!(warning.item().field(), "legacyLayoutHint");
        assert_eq!(warning.item().reason(), "legacy-layout-hint-discarded");
        assert!(warning.original_required_for_recovery());
        assert_eq!(
            warning.message(),
            "The known synthetic layout preference is omitted from the separate v1 candidate; recovering it requires the unchanged original."
        );
        assert!(warning.exact_loss_acknowledgement_required());
        prior_session::with_existing_session_unchanged(prior_snapshot(), || {
            let Err(error) = preview.approve(Approval::Cancelled) else {
                panic!("cancel must never expose a candidate")
            };
            assert_eq!(error, ApprovalFailure::Cancelled);
        });
        assert_eq!(source, original);
    }
}

#[test]
fn exact_loss_acknowledgement_and_candidate_binding_cannot_be_reused() {
    let SyntheticPreviewResult::Prepared(compact) = prepare_synthetic_preview(COMPACT) else {
        panic!("compact fixture")
    };
    let binding_compact = *compact.binding();
    let loss_compact = compact.loss_warning().unwrap().item();
    let SyntheticPreviewResult::Prepared(spacious) = prepare_synthetic_preview(SPACIOUS) else {
        panic!("spacious fixture")
    };
    let binding_spacious = *spacious.binding();
    let loss_spacious = spacious.loss_warning().unwrap().item();
    assert_eq!(
        binding_compact.target_sha256,
        binding_spacious.target_sha256
    );
    assert_ne!(
        binding_compact.source_sha256,
        binding_spacious.source_sha256
    );
    assert_ne!(
        binding_compact.report_sha256,
        binding_spacious.report_sha256
    );
    prior_session::with_existing_session_unchanged(prior_snapshot(), || {
        let Err(e) = compact.approve(Approval::Granted {
            binding: &binding_compact,
            acknowledged_loss: None,
        }) else {
            panic!("explicit known loss approval required")
        };
        assert_eq!(e, ApprovalFailure::LossAcknowledgementMismatch);
        let Err(e) = spacious.approve(Approval::Granted {
            binding: &binding_compact,
            acknowledged_loss: Some(loss_compact),
        }) else {
            panic!("approval not transferable")
        };
        assert_eq!(e, ApprovalFailure::BindingMismatch);
    });
    let SyntheticPreviewResult::Prepared(exact) = prepare_synthetic_preview(SPACIOUS) else {
        panic!("spacious fixture")
    };
    // This is explicitly approved separate synthetic bytes, never adoption.
    prior_session::with_existing_session_unchanged(prior_snapshot(), || {
        let approved = exact
            .approve(Approval::Granted {
                binding: &binding_spacious,
                acknowledged_loss: Some(loss_spacious),
            })
            .unwrap();
        assert_eq!(approved.into_bytes(), TARGET);
    });
}

#[test]
fn failed_synthetic_preview_is_partial_and_cannot_emit_target() {
    for (source, outcome, expected) in [
        (
            UNKNOWN_HINT,
            SyntheticOutcome::Held,
            MigrationFailure::UnsupportedLayoutHint,
        ),
        (
            UNKNOWN_FIELD,
            SyntheticOutcome::RejectedUnsupported,
            MigrationFailure::Decode(DecodeError::portable(
                PortableReason::UnsupportedFormatField,
            )),
        ),
    ] {
        let original = source.to_vec();
        prior_session::with_existing_session_unchanged(prior_snapshot(), || {
            let SyntheticPreviewResult::Rejected(report) = prepare_synthetic_preview(source) else {
                panic!("failed actual preview must not offer pending candidate")
            };
            assert_eq!(report.outcome(), outcome);
            assert_eq!(report.coverage(), Coverage::Partial);
            assert_eq!(report.failure(), expected);
        });
        assert_eq!(source, original);
    }
}

#[test]
fn known_invalid_synthetic_value_and_pending_or_denied_do_not_adopt() {
    let source = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(source.matches("\"level\": 2").count(), 1);
    let invalid = source.replace("\"level\": 2", "\"level\": 7");
    let original = invalid.clone();
    prior_session::with_existing_session_unchanged(prior_snapshot(), || {
        let SyntheticPreviewResult::Rejected(report) =
            prepare_synthetic_preview(invalid.as_bytes())
        else {
            panic!("invalid known property cannot give a candidate")
        };
        assert_eq!(report.outcome(), SyntheticOutcome::RejectedInvalid);
        assert_eq!(report.coverage(), Coverage::Partial);
        let MigrationFailure::Decode(DecodeError::Rejected(diagnostic)) = report.failure() else {
            panic!("actual known property refusal")
        };
        assert_eq!(diagnostic.reason(), "invalid-property");
    });
    assert_eq!(invalid, original);
    for (decision, expected) in [
        (Approval::Pending, ApprovalFailure::NotGranted),
        (Approval::Denied, ApprovalFailure::Denied),
    ] {
        let SyntheticPreviewResult::Prepared(preview) = prepare_synthetic_preview(COMPACT) else {
            panic!("reviewed fixture")
        };
        prior_session::with_existing_session_unchanged(prior_snapshot(), || {
            let Err(error) = preview.approve(decision) else {
                panic!("pending or denial cannot expose target bytes")
            };
            assert_eq!(error, expected);
        });
    }
}
