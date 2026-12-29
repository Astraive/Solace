//! Native decoder tests. Literal fixtures independently derived from accepted
//! design and exact upstream encoder exports; malformed bytes intentionally retained.
#[path = "fixtures/decode-frozen-cases.rs"]
mod frozen;

use solace_codec::{
    decode::{DecodedEnvelope, OpaqueAssociation, decode_snapshot},
    decode_error::DecodeError,
    encode::{EncodeTarget, encode_snapshot},
};
use solace_core::{Revision, model::BlockProperties};

#[test]
fn exact_known_tree_and_noncanonical_mark_runs_are_admitted() {
    let source = frozen::KNOWN_NONCANONICAL;
    let envelope = decode_snapshot(source).expect("valid known input");
    let DecodedEnvelope::Editable(value) = envelope else {
        panic!("known feature-free input must be editable");
    };
    assert_eq!(value.source_bytes(), source);
    let snapshot = value.into_snapshot();
    assert_eq!(snapshot.revision(), Revision::initial());
    assert_eq!(snapshot.schema_identity().id(), "solace.review-core");
    assert_eq!(snapshot.schema_identity().version(), 1);
    assert_eq!(snapshot.validation_profile(), "core-validation-v1");
    assert_eq!(snapshot.model().document_id().as_str(), "doc-u");
    assert_eq!(
        snapshot
            .root_child_ids()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<_>>(),
        ["H1", "G1"]
    );
    assert_eq!(
        snapshot
            .blocks()
            .iter()
            .map(|x| x.id().as_str())
            .collect::<Vec<_>>(),
        ["H1", "G1", "P1", "G2", "P2"]
    );
    let blocks = snapshot.blocks();
    assert!(
        matches!(blocks[0].properties(), BlockProperties::Heading { level } if level.get() == 2)
    );
    assert_eq!(
        blocks[1]
            .child_ids()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<_>>(),
        ["P1", "G2"]
    );
    assert_eq!(
        blocks[3]
            .child_ids()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<_>>(),
        ["P2"]
    );
    let text = blocks[2].rich_text().expect("known paragraph");
    assert_eq!(text.text().as_bytes(), "Ae\u{301}👩‍💻אבZ".as_bytes());
    let runs: Vec<_> = text
        .runs()
        .iter()
        .map(|r| {
            (
                r.start_byte(),
                r.end_byte(),
                r.marks()
                    .iter()
                    .map(|m| m.discriminator())
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(
        runs,
        [(4, 15, vec!["bold"]), (15, 19, vec!["bold", "emphasis"])]
    );
    // Compare to literal independently derived from accepted design reference;
    // never regenerate expected bytes from the actual encoder.
    assert_eq!(
        encode_snapshot(&snapshot, EncodeTarget::v1()).expect("known export"),
        frozen::KNOWN_CANONICAL_ORACLE
    );
}

#[test]
fn empty_bags_and_exact_decoded_identity_bound_do_not_force_inspection() {
    for input in [frozen::EMPTY_BAGS_KNOWN, frozen::IDENTITY_MAX] {
        assert!(matches!(
            decode_snapshot(input),
            Ok(DecodedEnvelope::Editable(_))
        ));
    }
}

#[test]
fn typed_refusals_do_not_return_any_partial_model_or_raw_data() {
    for case in frozen::REFUSALS {
        let original = case.input.to_vec();
        let Err(error) = decode_snapshot(&original) else {
            panic!("{} must not present a model", case.name);
        };
        assert_eq!(original, case.input, "{} mutated original", case.name);
        let DecodeError::Rejected(diagnostic) = error else {
            panic!(
                "{} typed input refusal must not be an internal fault",
                case.name
            );
        };
        assert_eq!(diagnostic.class().id(), case.class, "{}", case.name);
        assert_eq!(diagnostic.reason(), case.reason, "{}", case.name);
        assert_eq!(diagnostic.profile(), case.profile, "{}", case.name);
        assert_eq!(
            diagnostic.limit().map(|l| (l.id(), l.maximum())),
            case.limit,
            "{}",
            case.name
        );
        let safe = format!("{diagnostic:?}");
        for sentinel in [
            "doc-u",
            "unknown.fixture",
            "example.required@2",
            "unknown-target",
            "not-admitted",
            "Synthetic Δ",
        ] {
            assert!(!safe.contains(sentinel), "{} leaked raw payload", case.name);
        }
        let display = format!("{diagnostic}");
        assert!(display.len() <= 1024, "{} oversize diagnostic", case.name);
        assert!(
            !display.contains("doc-u"),
            "{} leaked raw payload",
            case.name
        );
    }
}

#[test]
fn optional_declaration_only_is_explicit_inspection_not_editable() {
    let DecodedEnvelope::InspectionOnly(value) =
        decode_snapshot(frozen::OPAQUE_DECLARATION_ONLY).expect("admissible declaration")
    else {
        panic!("must retain optional declaration without unsafe plain model export");
    };
    assert_eq!(value.source_bytes(), frozen::OPAQUE_DECLARATION_ONLY);
    assert_eq!(value.optional_features(), ["example.fixture-note@1"]);
    assert!(value.opaque_entries().is_empty());
}

#[test]
fn opaque_contract_and_distinct_scope_values_are_retained_inertly() {
    let DecodedEnvelope::InspectionOnly(ref_value) =
        decode_snapshot(frozen::OPAQUE_CONTRACT_EXACT).expect("opaque contract fixture")
    else {
        panic!("inspection-only; no editable sidecar carrier yet");
    };
    assert_eq!(ref_value.source_bytes(), frozen::OPAQUE_CONTRACT_EXACT);
    let entries = ref_value.opaque_entries();
    assert_eq!(entries.len(), 1);
    assert!(matches!(entries[0].association(), OpaqueAssociation::Block(id) if id.as_str()=="P1"));
    assert_eq!(entries[0].feature_token(), "example.fixture-note@1");
    assert_eq!(
        entries[0].canonical_value_bytes(),
        r#"{"note":"Synthetic Δ","values":[1,true,null]}"#.as_bytes()
    );
    let DecodedEnvelope::InspectionOnly(value) =
        decode_snapshot(frozen::OPAQUE_SCOPE_UTF16).expect("two distinct scope values")
    else {
        panic!("inspection-only");
    };
    assert_eq!(value.source_bytes(), frozen::OPAQUE_SCOPE_UTF16);
    assert_eq!(value.snapshot().model().document_id().as_str(), "doc-u");
    assert_eq!(value.snapshot().blocks().len(), 5);
    let entries = value.opaque_entries();
    assert_eq!(entries.len(), 2);
    let document = entries
        .iter()
        .find(|e| matches!(e.association(), OpaqueAssociation::Document))
        .expect("document association");
    let block = entries
        .iter()
        .find(|e| matches!(e.association(),OpaqueAssociation::Block(id) if id.as_str()=="P1"))
        .expect("P1 association");
    assert_eq!(document.feature_token(), block.feature_token());
    // Explicit literal UTF16 order: U+10000 sorts before U+E000.
    assert_eq!(document.canonical_value_bytes(), r#"{"__proto__":[true,null,"https://example.invalid/inert"],"integer":-9007199254740991,"𐀀":"nonBMP","":"BMP"}"#.as_bytes());
    assert_eq!(
        block.canonical_value_bytes(),
        r#"{"name":"é","note":"Δ","numbers":[9007199254740991,-9007199254740991,0]}"#.as_bytes()
    );
}

#[test]
fn upstream_known_exports_admit_exact_semantics_at_initial_revision() {
    for (source, second_text) in [
        (
            include_bytes!("../../../tests/fixtures/codec/canonical-v1-expected.json").as_slice(),
            "solar",
        ),
        (
            include_bytes!("../../../tests/fixtures/codec/canonical-v1-middle.json").as_slice(),
            "lunar",
        ),
    ] {
        let DecodedEnvelope::Editable(value) =
            decode_snapshot(source).expect("upstream canonical export")
        else {
            panic!("known-only export must be editable");
        };
        let snapshot = value.into_snapshot();
        assert_eq!(snapshot.revision(), Revision::initial());
        assert_eq!(
            snapshot.model().document_id().as_str(),
            "doc-encoder-recovery"
        );
        assert_eq!(
            snapshot
                .blocks()
                .iter()
                .map(|b| b.id().as_str())
                .collect::<Vec<_>>(),
            ["H1", "G1", "P1", "G2", "P2"]
        );
        assert_eq!(snapshot.blocks()[0].text(), Some("Notes \"Q\" \\ line\nΔ"));
        assert_eq!(snapshot.blocks()[2].text(), Some("Ae\u{301}👩‍💻אבZ"));
        assert_eq!(snapshot.blocks()[4].text(), Some(second_text));
        let runs = snapshot.blocks()[2].rich_text().unwrap().runs();
        assert_eq!((runs[0].start_byte(), runs[0].end_byte()), (4, 15));
        assert_eq!((runs[1].start_byte(), runs[1].end_byte()), (15, 19));
        assert_eq!(
            encode_snapshot(&snapshot, EncodeTarget::v1()).unwrap(),
            source
        );
    }
}

fn expect_limit(input: &[u8], profile: &str, limit: &str, maximum: usize) {
    let Err(DecodeError::Rejected(diagnostic)) = decode_snapshot(input) else {
        panic!("expected typed quota {limit}");
    };
    assert_eq!(diagnostic.class().id(), "quota-rejected");
    assert_eq!(diagnostic.reason(), "limit-exceeded");
    assert_eq!(diagnostic.profile(), profile);
    let value = diagnostic.limit().expect("named quota");
    assert_eq!((value.id(), value.maximum()), (limit, maximum));
}
fn empty_envelope(optional: &str, bag: &str) -> String {
    format!(
        r#"{{"format":"solace.document","formatVersion":1,"encoding":"utf8-json","schema":{{"id":"solace.review-core","version":1}},"validationProfile":"core-validation-v1","segmentationProfile":"uax29-17.0.0-default-egc","documentId":"doc-limit","requiredFeatures":[],"optionalFeatures":[{optional}],"rootChildIds":[],"blocks":[]{bag}}}"#
    )
}
#[test]
fn lexical_json_depth_and_optional_bag_limits_are_independent() {
    let token = "example.limit@1";
    let declarations = format!("\"{token}\"");
    for depth in [48, 49] {
        let nested = format!("{}null{}", "[".repeat(depth - 2), "]".repeat(depth - 2));
        let bag = format!(",\"extensionData\":{{\"{token}\":{nested}}}");
        let source = empty_envelope(&declarations, &bag);
        if depth == 48 {
            assert!(matches!(
                decode_snapshot(source.as_bytes()),
                Ok(DecodedEnvelope::InspectionOnly(_))
            ));
        } else {
            expect_limit(
                source.as_bytes(),
                "portable-format-v1",
                "portable-json-depth",
                48,
            );
        }
    }
    for charge in [65_536, 65_537] {
        let payload = "x".repeat(charge - 3 - token.len());
        let bag = format!(",\"extensionData\":{{\"{token}\":\"{payload}\"}}");
        let source = empty_envelope(&declarations, &bag);
        if charge == 65_536 {
            assert!(matches!(
                decode_snapshot(source.as_bytes()),
                Ok(DecodedEnvelope::InspectionOnly(_))
            ));
        } else {
            expect_limit(
                source.as_bytes(),
                "portable-format-v1",
                "portable-extension-bag-bytes",
                65_536,
            );
        }
    }
}
#[test]
fn feature_count_and_property_charge_checked_before_admission() {
    for count in [256, 257] {
        let features = (0..count)
            .map(|i| format!("\"example.f{i}@1\""))
            .collect::<Vec<_>>()
            .join(",");
        let source = empty_envelope(&features, "");
        if count == 256 {
            assert!(matches!(
                decode_snapshot(source.as_bytes()),
                Ok(DecodedEnvelope::InspectionOnly(_))
            ));
        } else {
            expect_limit(
                source.as_bytes(),
                "portable-format-v1",
                "portable-features",
                256,
            );
        }
    }
    // Unknown review-core property cannot become valid even at the exact
    // logical byte/depth budget. The over-limit contrast fails earlier.
    for amount in [65_536, 65_537] {
        let prop = format!(r#"{{"label":"{}"}}"#, "x".repeat(amount - 8));
        let source = single_paragraph(&prop);
        if amount == 65_536 {
            let Err(DecodeError::Rejected(error)) = decode_snapshot(source.as_bytes()) else {
                panic!("unsupported property")
            };
            assert_eq!(
                (error.class().id(), error.reason(), error.profile()),
                ("schema-mismatch", "invalid-property", "core-validation-v1")
            );
        } else {
            expect_limit(
                source.as_bytes(),
                "core-validation-v1",
                "block-property-bytes",
                65_536,
            );
        }
    }
    for depth in [32, 33] {
        let prop = format!(
            r#"{{"nested":{}null{}}}"#,
            "[".repeat(depth - 1),
            "]".repeat(depth - 1)
        );
        let source = single_paragraph(&prop);
        if depth == 32 {
            let Err(DecodeError::Rejected(error)) = decode_snapshot(source.as_bytes()) else {
                panic!("unsupported property")
            };
            assert_eq!(
                (error.class().id(), error.reason(), error.profile()),
                ("schema-mismatch", "invalid-property", "core-validation-v1")
            );
        } else {
            expect_limit(
                source.as_bytes(),
                "core-validation-v1",
                "property-depth",
                32,
            );
        }
    }
}
fn single_paragraph(properties: &str) -> String {
    format!(
        r#"{{"format":"solace.document","formatVersion":1,"encoding":"utf8-json","schema":{{"id":"solace.review-core","version":1}},"validationProfile":"core-validation-v1","segmentationProfile":"uax29-17.0.0-default-egc","documentId":"doc-limit","requiredFeatures":[],"optionalFeatures":[],"rootChildIds":["P0"],"blocks":[{{"blockId":"P0","type":"paragraph","properties":{properties},"childIds":[],"text":"","markRuns":[]}}]}}"#
    )
}
