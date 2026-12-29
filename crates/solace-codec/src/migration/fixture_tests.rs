//! Original synthetic tests only. Actual decoder, core admission, canonical
//! writer and separate candidate consent; no historical production route.
use super::{CURRENT_IDENTITY, fixture::*};
use crate::decode::{DecodedEnvelope, decode_snapshot};

macro_rules! input {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../../tests/fixtures/codec/migration-v1/",
            $name
        ))
    };
}
const SOURCE: &[u8] = input!("source-synthetic-v0.json");
const TARGET: &[u8] = input!("target-v1.json");
const COMPACT: &[u8] = input!("hint-compact.json");
const SPACIOUS: &[u8] = input!("hint-spacious.json");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn failure(bytes: &[u8]) -> MigrationFailure {
    let original = bytes.to_vec();
    let Err(error) = prepare(bytes) else {
        panic!("expected no candidate")
    };
    assert_eq!(bytes, original);
    error
}
fn approve_exact(candidate: PreparedMigration<'_>) -> Vec<u8> {
    let binding = candidate.report().binding;
    let acknowledged_loss = candidate.report().loss;
    candidate
        .approve(Approval::Granted {
            binding: &binding,
            acknowledged_loss,
        })
        .expect("exact local approval")
        .into_bytes()
}
fn assert_refused(
    candidate: PreparedMigration<'_>,
    decision: Approval<'_>,
    expected: ApprovalFailure,
) {
    let Err(actual) = candidate.approve(decision) else {
        panic!("unexpected approved candidate")
    };
    assert_eq!(actual, expected);
}

#[test]
fn actual_lossless_synthetic_source_admits_and_migrates_exact_canonical_target() {
    let original = SOURCE.to_vec();
    let candidate = prepare(SOURCE).expect("reviewed complete synthetic source");
    let report = candidate.report();
    assert_eq!(candidate.source_bytes(), SOURCE);
    assert_eq!(report.binding.route, FIXTURE_ROUTE);
    assert_eq!(report.binding.route.target, CURRENT_IDENTITY);
    assert_eq!(report.document_id.as_str(), "doc-migration-test");
    assert_eq!(report.binding.source_bytes, 852);
    assert_eq!(report.binding.target_bytes, 693);
    assert_eq!(
        hex(&report.binding.source_sha256),
        "15e2ce96c23cda7f1a4f206e00c03e628385e18a1d439822a2ff0332a396bb41"
    );
    assert_eq!(
        hex(&report.binding.target_sha256),
        "6bbb5f17f8a875fbfdff539934f30691d8a33e90a8a0eb717756ab853f204410"
    );
    assert_eq!(
        report.transformations,
        [
            Transformation {
                kind: TransformationKind::FormatLabel,
                count: 1
            },
            Transformation {
                kind: TransformationKind::FormatVersion,
                count: 1
            },
            Transformation {
                kind: TransformationKind::LegacyTextField,
                count: 2
            },
            Transformation {
                kind: TransformationKind::LegacyMarkRunsField,
                count: 2
            },
        ]
    );
    assert!(report.loss.is_none());
    // Independent desk encoding of the complete length-framed report.
    assert_eq!(
        hex(&report.binding.report_sha256),
        "cc6c61c2aae54a650d01330703bd5598d9016c22e82b0c5a0bd063de42ab7a1d"
    );
    assert_eq!(report.binding, prepare(SOURCE).unwrap().report().binding);
    let output = approve_exact(candidate);
    assert_eq!(output, TARGET);
    let DecodedEnvelope::Editable(decoded) = decode_snapshot(&output).unwrap() else {
        panic!("actual canonical candidate did not admit")
    };
    assert_eq!(
        decoded.snapshot().model().document_id().as_str(),
        "doc-migration-test"
    );
    assert_eq!(
        decoded
            .snapshot()
            .blocks()
            .iter()
            .map(|block| block.id().as_str())
            .collect::<Vec<_>>(),
        ["G", "P", "H"]
    );
    assert_eq!(decoded.snapshot().blocks()[1].text(), Some("Ae\u{301}👩‍💻Z"));
    assert_eq!(SOURCE, original);
}

#[test]
fn understood_hint_loss_is_complete_and_requires_exact_separate_acknowledgement() {
    let mut prior: Option<CandidateBinding> = None;
    for (source, value, start, end, sha) in [
        (
            COMPACT,
            LayoutHint::Compact,
            369,
            378,
            "ed04111c427a30519a3759bf2704d75086887d077b77ed2ec847b3e7ece9f93d",
        ),
        (
            SPACIOUS,
            LayoutHint::Spacious,
            369,
            379,
            "944d4febd965306b3949b02004092c344e4d43e607ae2a70632fa5389ddf195e",
        ),
    ] {
        let original = source.to_vec();
        let candidate = prepare(source).unwrap();
        let report = candidate.report();
        let loss = report.loss.expect("one understood layout preference loss");
        assert_eq!(loss.value, value);
        assert_eq!(loss.source_value, SourceRange { start, end });
        assert_eq!(loss.field(), "legacyLayoutHint");
        assert_eq!(loss.reason(), "legacy-layout-hint-discarded");
        assert_eq!(
            &source[start..end],
            if value == LayoutHint::Compact {
                b"\"compact\"".as_slice()
            } else {
                b"\"spacious\"".as_slice()
            }
        );
        assert_eq!(hex(&report.binding.source_sha256), sha);
        assert_eq!(
            hex(&report.binding.target_sha256),
            "6bbb5f17f8a875fbfdff539934f30691d8a33e90a8a0eb717756ab853f204410"
        );
        let binding = report.binding;
        assert_eq!(
            hex(&binding.report_sha256),
            match value {
                LayoutHint::Compact =>
                    "b53885651954be31414f826fb1282ff9042185971b56114e89c15df5408d894f",
                LayoutHint::Spacious =>
                    "b53fd926901f13d278b95ed544c577f5459120e9a68ec2f78ec2b491d64340f7",
            }
        );
        assert_refused(
            candidate,
            Approval::Granted {
                binding: &binding,
                acknowledged_loss: None,
            },
            ApprovalFailure::LossAcknowledgementMismatch,
        );
        if let Some(previous) = prior {
            assert_ne!(binding.source_sha256, previous.source_sha256);
            assert_ne!(binding.report_sha256, previous.report_sha256);
            assert_eq!(binding.target_sha256, previous.target_sha256);
            assert_refused(
                prepare(source).unwrap(),
                Approval::Granted {
                    binding: &previous,
                    acknowledged_loss: Some(loss),
                },
                ApprovalFailure::BindingMismatch,
            );
        }
        assert_eq!(approve_exact(prepare(source).unwrap()), TARGET);
        assert_eq!(source, original);
        prior = Some(binding);
    }
}

#[test]
fn exact_unsupported_and_hold_routes_never_offer_candidate() {
    for source in [
        input!("real-version-0.json").as_slice(),
        input!("real-version-2.json").as_slice(),
        input!("fixture-unregistered-source-version.json").as_slice(),
    ] {
        assert_eq!(failure(source), MigrationFailure::MissingRoute);
    }
    for source in [
        input!("ambiguous-text-field.json").as_slice(),
        input!("ambiguous-mark-field.json").as_slice(),
    ] {
        assert_eq!(failure(source), MigrationFailure::AmbiguousLegacyField);
    }
    assert_eq!(
        failure(input!("optional-unpreservable.json")),
        MigrationFailure::OpaqueExtensionPreservationRequired
    );
    for source in [
        input!("unknown-structural-field.json").as_slice(),
        input!("required-unknown.json").as_slice(),
    ] {
        assert_eq!(
            failure(source).disposition(),
            FailureDisposition::Unsupported
        );
    }
    for source in [
        input!("missing-legacy-mark-runs.json").as_slice(),
        input!("unsafe-legacy-mark-number.json").as_slice(),
        input!("duplicate-legacy-key.json").as_slice(),
        input!("hint-duplicate.json").as_slice(),
    ] {
        assert_eq!(failure(source).disposition(), FailureDisposition::Invalid);
    }
    for source in [
        input!("hint-unrecognized.json").as_slice(),
        input!("hint-string-case.json").as_slice(),
        input!("hint-number.json").as_slice(),
        input!("hint-null.json").as_slice(),
        input!("hint-object.json").as_slice(),
    ] {
        assert_eq!(failure(source), MigrationFailure::UnsupportedLayoutHint);
    }
    let target = super::MigrationIdentity {
        format_version: 2,
        ..CURRENT_IDENTITY
    };
    let Err(error) = prepare_to(SOURCE, &target) else {
        panic!("unregistered target must refuse")
    };
    assert_eq!(error, MigrationFailure::MissingRoute);
}

#[test]
fn pending_denied_cancelled_and_changed_binding_offer_no_approved_bytes() {
    let original = SOURCE.to_vec();
    for (decision, error) in [
        (Approval::Pending, ApprovalFailure::NotGranted),
        (Approval::Denied, ApprovalFailure::Denied),
        (Approval::Cancelled, ApprovalFailure::Cancelled),
    ] {
        assert_refused(prepare(SOURCE).unwrap(), decision, error);
    }
    let exact = prepare(SOURCE).unwrap().report().binding;
    for changed in [
        CandidateBinding {
            source_sha256: [0; 32],
            ..exact
        },
        CandidateBinding {
            source_bytes: 853,
            ..exact
        },
        CandidateBinding {
            target_sha256: [0; 32],
            ..exact
        },
        CandidateBinding {
            target_bytes: 694,
            ..exact
        },
        CandidateBinding {
            report_sha256: [0; 32],
            ..exact
        },
        CandidateBinding {
            route: super::MigrationRoute {
                revision: 2,
                ..exact.route
            },
            ..exact
        },
        CandidateBinding {
            route: super::MigrationRoute {
                id: "unregistered-fixture",
                ..exact.route
            },
            ..exact
        },
        CandidateBinding {
            route: super::MigrationRoute {
                target: super::MigrationIdentity {
                    format_version: 2,
                    ..exact.route.target
                },
                ..exact.route
            },
            ..exact
        },
    ] {
        assert_refused(
            prepare(SOURCE).unwrap(),
            Approval::Granted {
                binding: &changed,
                acknowledged_loss: None,
            },
            ApprovalFailure::BindingMismatch,
        );
    }
    assert_eq!(SOURCE, original);
}

#[test]
fn understood_invalid_property_is_not_an_unsupported_meaning() {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("\"level\": 2").count(), 1);
    let invalid = original.replace("\"level\": 2", "\"level\": 7");
    let actual = failure(invalid.as_bytes());
    let MigrationFailure::Decode(crate::decode_error::DecodeError::Rejected(diagnostic)) = actual
    else {
        panic!("expected actual core property refusal");
    };
    assert_eq!(diagnostic.reason(), "invalid-property");
    assert_eq!(actual.disposition(), FailureDisposition::Invalid);
}
