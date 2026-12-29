//! Native known-model portable encoder calibration. The canonical reference
//! is independently authored, not regenerated from the implementation.
use solace_codec::encode::{EncodeError, EncodeTarget, PortableLimit, encode_snapshot};
use solace_core::{
    Revision,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    model::{BlockId, DocumentId},
    rich_text::{Mark, MarkSpan, RichText},
    transactions::{Operation, TransactionBatch, TransactionOutcome, TransactionSession},
};
use std::sync::Arc;
const EXPECTED: &[u8] = include_bytes!("../../../tests/fixtures/codec/canonical-v1-expected.json");
const MIDDLE: &[u8] = include_bytes!("../../../tests/fixtures/codec/canonical-v1-middle.json");

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn revision(n: usize) -> Revision {
    (0..n).fold(Revision::initial(), |r, _| r.checked_next().unwrap())
}
fn row(
    name: &str,
    kind: &str,
    children: &[&str],
    text: Option<RichText>,
    properties: Vec<(String, PropertyValue)>,
) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: kind.into(),
        properties,
        child_ids: children.iter().map(|name| id(name)).collect(),
        text,
    }
}
fn plain(text: String) -> RichText {
    RichText::try_new(text, vec![]).unwrap()
}
fn admit(
    name: &str,
    n: usize,
    roots: &[&str],
    blocks: Vec<SchemaBlockInput>,
) -> Arc<SchemaBoundSnapshot> {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    SchemaRegistry::new(vec![definition])
        .unwrap()
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap()
        .admit_document(
            DocumentId::new(name).unwrap(),
            revision(n),
            roots.iter().map(|name| id(name)).collect(),
            blocks,
        )
        .unwrap()
        .snapshot()
}
fn sample(n: usize, reversed: bool) -> Arc<SchemaBoundSnapshot> {
    let mut marks = vec![
        MarkSpan::new(4, 19, Mark::Bold),
        MarkSpan::new(15, 19, Mark::Emphasis),
    ];
    if reversed {
        marks.reverse();
    }
    let mut blocks = vec![
        row(
            "P2",
            "paragraph",
            &[],
            Some(
                RichText::try_new("solar".into(), vec![MarkSpan::new(0, 5, Mark::Emphasis)])
                    .unwrap(),
            ),
            vec![],
        ),
        row("G2", "group", &["P2"], None, vec![]),
        row(
            "P1",
            "paragraph",
            &[],
            Some(RichText::try_new("Ae\u{301}👩‍💻אבZ".into(), marks).unwrap()),
            vec![],
        ),
        row(
            "H1",
            "heading",
            &[],
            Some(plain("Notes \"Q\" \\ line\nΔ".into())),
            vec![("level".into(), PropertyValue::Integer(2))],
        ),
        row("G1", "group", &["P1", "G2"], None, vec![]),
    ];
    if reversed {
        blocks.reverse();
    }
    admit("doc-encoder-recovery", n, &["H1", "G1"], blocks)
}
#[test]
fn repeated_nested_known_exact_literal_and_revision_independence() {
    let first = sample(7, false);
    let second = sample(27, true);
    assert_ne!(first.revision(), second.revision());
    assert_eq!(EXPECTED.len(), 939);
    assert!(!EXPECTED.ends_with(b"\n"));
    for model in [&first, &second, &first] {
        assert_eq!(
            encode_snapshot(model, EncodeTarget::v1()).unwrap(),
            EXPECTED
        );
    }
}
#[test]
fn actual_distinct_committed_captures_with_same_semantics_have_identical_bytes() {
    let mut session = TransactionSession::new(sample(7, false));
    let initial = session.revisioned_snapshot();
    let initial_bytes = encode_snapshot(initial.view(), EncodeTarget::v1()).unwrap();
    assert_eq!(initial_bytes, EXPECTED);
    println!(
        "CODEC003 initial {}",
        std::str::from_utf8(&initial_bytes).unwrap()
    );
    for (n, text) in [(8, "lunar"), (9, "solar")] {
        let TransactionOutcome::Changed(_) = session
            .apply(TransactionBatch {
                context: session.context(),
                operations: vec![Operation::ReplaceText {
                    target: id("P2"),
                    start_byte: 0,
                    end_byte: 5,
                    text: text.into(),
                }],
            })
            .unwrap()
        else {
            panic!("actual edit expected");
        };
        let captured = session.revisioned_snapshot();
        assert_eq!(captured.revision(), revision(n));
        assert!(captured.context().same_lineage(initial.context()));
        let bytes = encode_snapshot(captured.view(), EncodeTarget::v1()).unwrap();
        assert_eq!(bytes.as_slice(), if n == 9 { EXPECTED } else { MIDDLE });
        println!(
            "CODEC003 {} {}",
            if n == 9 { "restored" } else { "middle" },
            std::str::from_utf8(&bytes).unwrap()
        );
        assert_eq!(
            captured
                .view()
                .model()
                .lookup(&id("P2"))
                .unwrap()
                .rich_text()
                .unwrap()
                .runs()[0]
                .marks()
                .iter()
                .collect::<Vec<_>>(),
            [Mark::Emphasis]
        );
    }
    assert_eq!(initial.revision(), revision(7));
    assert_eq!(
        encode_snapshot(initial.view(), EncodeTarget::v1()).unwrap(),
        EXPECTED
    );
    assert_eq!(session.history_summary().undo_groups, 2);
}
#[test]
fn known_empty_document_and_exact_string_escaping() {
    let empty = admit("empty", 0, &[], vec![]);
    assert_eq!(
        encode_snapshot(&empty,EncodeTarget::v1()).unwrap(),
        br#"{"blocks":[],"documentId":"empty","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":[],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"#
    );
    let controls: String = (0..32)
        .map(|n| char::from_u32(n).unwrap())
        .collect::<String>()
        + "\"\\/\u{2028}\u{2029}e\u{301}";
    let model = admit(
        "escape",
        0,
        &["p"],
        vec![row("p", "paragraph", &[], Some(plain(controls)), vec![])],
    );
    let bytes = encode_snapshot(&model, EncodeTarget::v1()).unwrap();
    let json = std::str::from_utf8(&bytes).unwrap();
    let expected = r#"\u0000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\b\t\n\u000b\f\r\u000e\u000f\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001a\u001b\u001c\u001d\u001e\u001f\"\\/"#;
    assert!(json.contains(&(expected.to_owned() + "\u{2028}\u{2029}e\u{301}")));
    assert!(!json.ends_with('\n'));
    assert!(!json.contains("\\u2028"));
}
#[test]
fn unsupported_targets_fail_atomically_with_bounded_codes() {
    let model = sample(7, false);
    for (target, error, reason) in [
        (
            EncodeTarget {
                format: "other",
                ..EncodeTarget::v1()
            },
            EncodeError::UnsupportedFormat,
            "unsupported-format",
        ),
        (
            EncodeTarget {
                format_version: 2,
                ..EncodeTarget::v1()
            },
            EncodeError::UnsupportedFormatVersion,
            "unsupported-format-version",
        ),
        (
            EncodeTarget {
                encoding: "binary-cbor",
                ..EncodeTarget::v1()
            },
            EncodeError::UnsupportedEncoding,
            "unsupported-format-encoding",
        ),
        (
            EncodeTarget {
                required_features: &["example.required@2"],
                ..EncodeTarget::v1()
            },
            EncodeError::UnsupportedRequiredFeature,
            "unsupported-required-feature",
        ),
        (
            EncodeTarget {
                optional_features: &["example.opaque@1"],
                ..EncodeTarget::v1()
            },
            EncodeError::OpaqueExtensionPreservationRequired,
            "opaque-extension-preservation-required",
        ),
    ] {
        let actual = encode_snapshot(&model, target).unwrap_err();
        assert_eq!(actual, error);
        assert_eq!(actual.class(), "schema-mismatch");
        assert_eq!(actual.reason(), reason);
    }
    // Unknown schema cannot be manufactured as an admitted core model.
    let unknown = SchemaIdentity::new("example.unsupported", 1).unwrap();
    let registry = SchemaRegistry::new(vec![SchemaDefinition::review_core()]).unwrap();
    assert!(registry.bind(&unknown, CORE_VALIDATION_PROFILE).is_err());
    assert_eq!(
        encode_snapshot(&model, EncodeTarget::v1()).unwrap(),
        EXPECTED
    );
}
#[test]
fn feature_count_and_token_bounds_are_checked_before_compatibility() {
    let model = sample(7, false);
    let at = vec!["example.unknown@1"; 256];
    let over = vec!["example.unknown@1"; 257];
    assert_eq!(
        encode_snapshot(
            &model,
            EncodeTarget {
                required_features: &at,
                ..EncodeTarget::v1()
            }
        ),
        Err(EncodeError::UnsupportedRequiredFeature)
    );
    assert_eq!(
        encode_snapshot(
            &model,
            EncodeTarget {
                required_features: &over,
                ..EncodeTarget::v1()
            }
        ),
        Err(EncodeError::Limit(PortableLimit::Features))
    );
    let long = "a".repeat(257);
    assert_eq!(
        encode_snapshot(
            &model,
            EncodeTarget {
                optional_features: &[&long],
                ..EncodeTarget::v1()
            }
        ),
        Err(EncodeError::Limit(PortableLimit::IdentityBytes))
    );
}
fn mark_model(count: usize) -> Arc<SchemaBoundSnapshot> {
    let text = "xa".repeat(count);
    let spans = (0..count)
        .map(|n| MarkSpan::new(n * 2, n * 2 + 1, Mark::Bold))
        .collect();
    let model = admit(
        "mark-bound",
        0,
        &["p"],
        vec![row(
            "p",
            "paragraph",
            &[],
            Some(RichText::try_new(text, spans).unwrap()),
            vec![],
        )],
    );
    assert_eq!(model.blocks()[0].rich_text().unwrap().runs().len(), count);
    model
}
#[test]
fn portable_mark_run_limit_exact_and_plus_one_actual_admitted_model() {
    let at = mark_model(262_144);
    let accepted = encode_snapshot(&at, EncodeTarget::v1()).unwrap();
    assert_eq!(
        accepted
            .windows(b"\"startByte\"".len())
            .filter(|window| *window == b"\"startByte\"")
            .count(),
        262_144
    );
    drop(accepted);
    drop(at);
    let over = mark_model(262_145);
    assert_eq!(
        encode_snapshot(&over, EncodeTarget::v1()),
        Err(EncodeError::Limit(PortableLimit::MarkRuns))
    );
    assert_eq!(over.blocks()[0].rich_text().unwrap().runs().len(), 262_145);
}
#[test]
fn valid_core_text_can_exceed_portable_encoded_envelope() {
    let names = (0..22).map(|n| format!("p{n}")).collect::<Vec<_>>();
    let roots = names.iter().map(String::as_str).collect::<Vec<_>>();
    let rows = names
        .iter()
        .map(|name| {
            row(
                name,
                "paragraph",
                &[],
                Some(plain("\0".repeat(1_048_576))),
                vec![],
            )
        })
        .collect();
    let model = admit("escaped-bound", 0, &roots, rows);
    assert_eq!(model.blocks().len(), 22);
    assert_eq!(
        encode_snapshot(&model, EncodeTarget::v1()),
        Err(EncodeError::Limit(PortableLimit::EnvelopeBytes))
    );
    assert_eq!(model.blocks()[21].text().unwrap().len(), 1_048_576);
}
