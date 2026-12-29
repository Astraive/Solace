//! Original synthetic reference inputs from CODEC-002. Preview is read-only:
//! no portable candidate or admitted snapshot is returned to the host.
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    import_preview::{
        Coverage, FindingKind, NameResolutionError, PreviewOutcome, PreviewReportLimit,
        SourceDigestStatus, Subject, TokenRole, preview_import,
    },
};
use std::ops::Range;

#[path = "fixtures/preview_prior_session.rs"]
mod prior_session;

const A: &[u8] = include_bytes!("../../../tests/fixtures/codec/import-preview-v1/accepted-v1.json");
const B: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/import-preview-v1/unknown-structural-field.json");
const C: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/import-preview-v1/unknown-block-type.json");
const D: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/import-preview-v1/unknown-required-feature.json");
const E: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/import-preview-v1/preserved-opaque.json");
const B2: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/escaped-field-after-unicode.json"
);
const B3: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/import-preview-v1/overlong-field-locator.json");
const INVALID_HEADING: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/import-preview-v1/invalid-known-heading.json");
const UNKNOWN_MARK: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/import-preview-v1/unknown-mark.json");

struct Expected<'a> {
    source: &'a [u8],
    kind: FindingKind,
    subject: Subject,
    role: TokenRole,
    range: Range<usize>,
    name: &'static str,
    reason: &'static str,
    profile: &'static str,
    block_row: Option<usize>,
    declaration: Option<usize>,
}

fn prior_snapshot() -> std::sync::Arc<solace_core::block_schema::SchemaBoundSnapshot> {
    let DecodedEnvelope::Editable(value) = decode_snapshot(A).unwrap() else {
        panic!("known existing session")
    };
    value.into_snapshot()
}

#[test]
fn actual_current_known_only_and_opaque_dispositions_are_not_adoption() {
    let known = preview_import(A);
    assert_eq!(known.outcome(), PreviewOutcome::ValidatedCompatible);
    assert_eq!(known.coverage(), Coverage::Complete);
    assert_eq!(known.finding_count(), 0);
    assert_eq!(known.diagnostic(), None);
    assert_eq!(known.source_byte_length(), A.len());
    assert_eq!(
        known.source_digest_status(),
        SourceDigestStatus::NotComputed
    );
    let identity = known.validated_current_identity().unwrap();
    assert_eq!(
        (identity.format, identity.format_version, identity.encoding),
        ("solace.document", 1, "utf8-json")
    );
    assert_eq!(
        (identity.schema_id, identity.schema_version),
        ("solace.review-core", 1)
    );
    assert_eq!(
        (identity.required_features, identity.optional_features),
        (0, 0)
    );
    assert!(matches!(
        decode_snapshot(A),
        Ok(DecodedEnvelope::Editable(_))
    ));

    let opaque = preview_import(E);
    assert_eq!(opaque.outcome(), PreviewOutcome::InspectionOnlyPreserved);
    assert_eq!(opaque.coverage(), Coverage::Complete);
    assert_eq!(opaque.diagnostic(), None);
    assert_eq!(opaque.source_byte_length(), E.len());
    assert_eq!(
        opaque.source_digest_status(),
        SourceDigestStatus::NotComputed
    );
    assert_eq!(
        opaque
            .validated_current_identity()
            .unwrap()
            .optional_features,
        1
    );
    assert_eq!(opaque.finding_count(), 1);
    let finding = opaque.finding(0).expect("retained opaque association");
    assert_eq!(finding.kind(), FindingKind::PreservedOpaque);
    assert_eq!(finding.subject(), Subject::OptionalFeature);
    assert_eq!(finding.block_row(), Some(0));
    assert_eq!(finding.token_role(), Some(TokenRole::Key));
    assert_eq!(finding.token_range(), Some(58..82));
    assert_eq!(opaque.resolve_name(0).unwrap(), "example.fixture-note@1");
    assert!(matches!(
        decode_snapshot(E),
        Ok(DecodedEnvelope::InspectionOnly(_))
    ));
    let safe = format!("{opaque:?}");
    assert!(!safe.contains("opaque text"));
    assert!(!safe.contains("doc-c"));
}

#[test]
fn unsupported_findings_come_from_actual_original_source_tokens() {
    for expected in [
        Expected {
            source: B,
            kind: FindingKind::Unsupported,
            subject: Subject::StructuralField,
            role: TokenRole::Key,
            range: 41..58,
            name: "mandatoryLayout",
            reason: "unsupported-format-field",
            profile: "portable-format-v1",
            block_row: Some(0),
            declaration: None,
        },
        Expected {
            source: C,
            kind: FindingKind::Unsupported,
            subject: Subject::BlockType,
            role: TokenRole::StringValue,
            range: 91..106,
            name: "future-widget",
            reason: "unknown-block-type",
            profile: "core-validation-v1",
            block_row: Some(0),
            declaration: None,
        },
        Expected {
            source: D,
            kind: FindingKind::Unsupported,
            subject: Subject::RequiredFeature,
            role: TokenRole::StringValue,
            range: 236..256,
            name: "example.required@2",
            reason: "unsupported-required-feature",
            profile: "portable-format-v1",
            block_row: None,
            declaration: Some(0),
        },
        Expected {
            source: B2,
            kind: FindingKind::Unsupported,
            subject: Subject::StructuralField,
            role: TokenRole::Key,
            range: 95..117,
            name: "mandatoryLayout",
            reason: "unsupported-format-field",
            profile: "portable-format-v1",
            block_row: Some(0),
            declaration: None,
        },
    ] {
        let retained = expected.source.to_vec();
        let preview = preview_import(&retained);
        assert_eq!(preview.outcome(), PreviewOutcome::RejectedUnsupported);
        assert_eq!(preview.coverage(), Coverage::Partial);
        assert_eq!(preview.diagnostic(), decode_snapshot(&retained).err());
        let finding = preview.finding(0).expect("actual first unsupported token");
        assert_eq!(finding.kind(), expected.kind);
        assert_eq!(finding.subject(), expected.subject);
        assert_eq!(finding.token_role(), Some(expected.role));
        assert_eq!(finding.token_range(), Some(expected.range));
        assert_eq!(finding.block_row(), expected.block_row);
        assert_eq!(finding.declaration_ordinal(), expected.declaration);
        let diagnostic = match preview.diagnostic().expect("actual decoder refusal") {
            solace_codec::decode_error::DecodeError::Rejected(d) => d,
            _ => panic!("expected typed input refusal"),
        };
        assert_eq!(diagnostic.reason(), expected.reason);
        assert_eq!(diagnostic.profile(), expected.profile);
        assert_eq!(preview.resolve_name(0).unwrap(), expected.name);
        assert!(!format!("{preview:?}").contains(expected.name));
        assert!(!format!("{diagnostic}").contains(expected.name));
        assert!(format!("{diagnostic}").len() <= 1024);
        assert_eq!(retained, expected.source);
    }
}

#[test]
fn exact_locator_survives_overlong_local_name_without_truncation() {
    let p = preview_import(B3);
    assert_eq!(p.outcome(), PreviewOutcome::RejectedUnsupported);
    assert_eq!(p.coverage(), Coverage::Partial);
    assert_eq!(p.finding(0).unwrap().token_range(), Some(41..579));
    assert_eq!(p.resolve_name(0), Err(NameResolutionError::TooLong));
    assert_eq!(
        p.resolve_name(usize::MAX),
        Err(NameResolutionError::UnknownFinding)
    );
    assert!(!format!("{p:?}").contains("synthetic-preview-only-"));
}

#[test]
fn invalid_known_property_is_not_unsupported_unknown_mark() {
    let heading = preview_import(INVALID_HEADING);
    let mark = preview_import(UNKNOWN_MARK);
    assert_eq!(heading.outcome(), PreviewOutcome::RejectedInvalid);
    assert_eq!(mark.outcome(), PreviewOutcome::RejectedUnsupported);
    for (p, bytes, reason) in [
        (heading, INVALID_HEADING, "invalid-property"),
        (mark, UNKNOWN_MARK, "unknown-mark"),
    ] {
        assert_eq!(p.coverage(), Coverage::Partial);
        assert_eq!(p.diagnostic(), decode_snapshot(bytes).err());
        let solace_codec::decode_error::DecodeError::Rejected(d) = p.diagnostic().unwrap() else {
            panic!("expected actual typed rejection")
        };
        assert_eq!(d.class().id(), "schema-mismatch");
        assert_eq!(d.reason(), reason);
    }
    let mark = preview_import(UNKNOWN_MARK);
    let finding = mark.finding(0).unwrap();
    assert_eq!(finding.subject(), Subject::Mark);
    assert_eq!(finding.block_row(), Some(0));
    assert_eq!(finding.mark_run_ordinal(), Some(0));
    assert_eq!(finding.token_role(), Some(TokenRole::StringValue));
    assert_eq!(finding.token_range(), Some(75..88));
    assert_eq!(mark.resolve_name(0).unwrap(), "future-mark");
}

#[test]
fn failed_framing_does_not_invent_complete_report_or_token() {
    let bytes = b"{";
    let p = preview_import(bytes);
    assert_eq!(p.outcome(), PreviewOutcome::RejectedInvalid);
    assert_eq!(p.coverage(), Coverage::Partial);
    assert_eq!(p.diagnostic(), decode_snapshot(bytes).err());
    if let Some(finding) = p.finding(0) {
        assert_eq!(finding.token_range(), None);
    }
    assert!(p.resolve_name(usize::MAX).is_err());
}

#[test]
fn preview_failure_and_discard_leave_actual_existing_session_unchanged() {
    for input in [A, E, B, C, D, B2, B3, INVALID_HEADING, UNKNOWN_MARK] {
        prior_session::with_existing_session_unchanged(prior_snapshot(), || {
            let retained = input.to_vec();
            let preview = preview_import(&retained);
            drop(preview);
            assert_eq!(retained, input);
        });
    }
}

fn opaque_occurrences(count: usize) -> Vec<u8> {
    use std::fmt::Write;
    // Original bounded synthetic inputs: one declared optional feature, one
    // exact inert null value per distinct row. No large checked-in payload.
    let mut out = String::from(
        r#"{"format":"solace.document","formatVersion":1,"encoding":"utf8-json","schema":{"id":"solace.review-core","version":1},"validationProfile":"core-validation-v1","segmentationProfile":"uax29-17.0.0-default-egc","documentId":"doc-preview-bound","requiredFeatures":[],"optionalFeatures":["example.fixture-note@1"],"rootChildIds":["#,
    );
    for i in 0..count {
        if i > 0 {
            out.push(',');
        }
        write!(&mut out, "\"P{i}\"").unwrap();
    }
    out.push_str(r#"],"blocks":["#);
    for i in 0..count {
        if i > 0 {
            out.push(',');
        }
        write!(&mut out, r#"{{"blockId":"P{i}","type":"paragraph","properties":{{}},"childIds":[],"text":"","markRuns":[],"extensionData":{{"example.fixture-note@1":null}}}}"#).unwrap();
    }
    out.push_str("]}");
    out.into_bytes()
}

#[test]
fn report_record_bound_and_pages_do_not_redefine_decoder_admission() {
    let exact = opaque_occurrences(10_000);
    let over = opaque_occurrences(10_001);
    for (bytes, expected_len, expected_sha) in [
        (
            &exact,
            1_488_117,
            "106c20b209f2c837228def664154a894ad6994c1dba0df70e933290fc9eaab5b",
        ),
        (
            &over,
            1_488_268,
            "66070e5f7ed1c751188ae0aa0d4dca1f86d501b3136ad655afb9f88c9e229951",
        ),
    ] {
        use sha2::{Digest, Sha256};
        use std::fmt::Write;
        assert_eq!(bytes.len(), expected_len);
        let observed = Sha256::digest(bytes);
        let mut hex = String::new();
        for byte in observed {
            write!(&mut hex, "{byte:02x}").unwrap();
        }
        assert_eq!(hex, expected_sha);
    }
    assert!(matches!(
        decode_snapshot(&exact),
        Ok(DecodedEnvelope::InspectionOnly(_))
    ));
    assert!(matches!(
        decode_snapshot(&over),
        Ok(DecodedEnvelope::InspectionOnly(_))
    ));
    let p = preview_import(&exact);
    assert_eq!(p.outcome(), PreviewOutcome::InspectionOnlyPreserved);
    assert_eq!(p.coverage(), Coverage::Complete);
    assert_eq!(p.finding_count(), 10_000);
    assert_eq!(p.finding_page(0).unwrap().len(), 128);
    assert_eq!(p.finding_page(78).unwrap().len(), 16);
    assert!(p.finding_page(79).is_none());
    assert!(p.finding_page(usize::MAX).is_none());
    for i in [0, 127, 128, 9_999] {
        let f = p.finding(i).unwrap();
        assert_eq!(f.kind(), FindingKind::PreservedOpaque);
        assert_eq!(f.block_row(), Some(i));
        assert_eq!(p.resolve_name(i).unwrap(), "example.fixture-note@1");
    }
    let p = preview_import(&over);
    assert_eq!(p.outcome(), PreviewOutcome::RejectedReportLimit);
    assert_eq!(p.coverage(), Coverage::Partial);
    assert_eq!(p.report_limit(), Some(PreviewReportLimit::Records));
    assert!(p.finding_count() <= 10_000);
    assert_eq!(
        p.diagnostic(),
        None,
        "report budget is not a fabricated codec failure"
    );
}

#[test]
fn production_preview_does_not_accept_a_synthetic_or_real_noncurrent_route() {
    for (source, reason, role) in [
        (
            include_bytes!("../../../tests/fixtures/codec/migration-v1/real-version-0.json")
                .as_slice(),
            "unsupported-format-version",
            TokenRole::Number,
        ),
        (
            include_bytes!("../../../tests/fixtures/codec/migration-v1/real-version-2.json")
                .as_slice(),
            "unsupported-format-version",
            TokenRole::Number,
        ),
        (
            include_bytes!("../../../tests/fixtures/codec/migration-v1/source-synthetic-v0.json")
                .as_slice(),
            "unsupported-format",
            TokenRole::StringValue,
        ),
    ] {
        let p = preview_import(source);
        assert_eq!(p.outcome(), PreviewOutcome::RejectedUnsupported);
        assert_eq!(p.coverage(), Coverage::Partial);
        assert!(p.validated_current_identity().is_none());
        assert_eq!(p.source_digest_status(), SourceDigestStatus::NotComputed);
        assert_eq!(p.diagnostic(), decode_snapshot(source).err());
        let finding = p.finding(0).unwrap();
        assert_eq!(finding.reason(), reason);
        assert_eq!(finding.token_role(), Some(role));
        assert!(finding.token_range().is_some());
        if role == TokenRole::Number {
            assert_eq!(p.resolve_name(0), Err(NameResolutionError::NotName));
        }
    }
}
