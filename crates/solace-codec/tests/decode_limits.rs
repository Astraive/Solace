//! Original synthetic exact max/one-above tests for portable/core admission.
//! Resource receipts are target/process observations, not support budgets.
#[path = "fixtures/decode-property-contrast-recipes.rs"]
mod properties;
#[path = "fixtures/decode-limit-recipes.rs"]
mod recipes;
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::DecodeError,
};
use std::sync::Mutex;

const MIB: usize = 1 << 20;
static SERIAL: Mutex<()> = Mutex::new(());
fn fixture(kind: &str, above: bool, bytes: usize) -> Vec<u8> {
    let mut input = Vec::with_capacity(bytes);
    recipes::write_case(&mut input, kind, above).expect("trusted synthetic recipe");
    assert_eq!(input.len(), bytes);
    input
}
fn quota(input: &[u8], profile: &str, name: &str, maximum: usize) {
    let Err(DecodeError::Rejected(error)) = decode_snapshot(input) else {
        panic!("expected typed {name} refusal; no presented model");
    };
    assert_eq!(
        (error.class().id(), error.reason(), error.profile()),
        ("quota-rejected", "limit-exceeded", profile)
    );
    let limit = error.limit().expect("exact named limit");
    assert_eq!((limit.id(), limit.maximum()), (name, maximum));
    let public = format!("{error}");
    assert!(
        public.len() <= 1024
            && !public.contains("doc-limit")
            && !public.contains("example.limit@1")
    );
}
fn known(input: &[u8], inspect: impl FnOnce(&solace_core::block_schema::SchemaBoundSnapshot)) {
    let DecodedEnvelope::Editable(value) =
        decode_snapshot(input).expect("exact known max eligible")
    else {
        panic!("known model must be editable");
    };
    assert_eq!(value.source_bytes().as_ptr(), input.as_ptr());
    assert_eq!(value.source_bytes().len(), input.len());
    inspect(value.snapshot());
}
fn opaque(input: &[u8], inspect: impl FnOnce(&solace_codec::decode::InspectedDocument<'_>)) {
    let DecodedEnvelope::InspectionOnly(value) =
        decode_snapshot(input).expect("exact opaque max eligible")
    else {
        panic!("optional payload must not be editable");
    };
    assert_eq!(value.source_bytes().as_ptr(), input.as_ptr());
    assert_eq!(value.source_bytes().len(), input.len());
    inspect(&value);
}
#[test]
fn envelope_exact_bytes_and_one_above_before_utf8() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("portable-envelope-bytes", false, 128 * MIB);
    known(&at, |view| assert!(view.blocks().is_empty()));
    drop(at);
    let mut above = fixture("portable-envelope-bytes", true, 128 * MIB + 1);
    quota(
        &above,
        "portable-format-v1",
        "portable-envelope-bytes",
        128 * MIB,
    );
    above[0] = 0xff; // Independent over-cap priority contrast.
    quota(
        &above,
        "portable-format-v1",
        "portable-envelope-bytes",
        128 * MIB,
    );
}
#[test]
fn resident_raw_input_reference() {
    let _guard = SERIAL.lock().unwrap();
    let input = fixture("portable-envelope-bytes", false, 128 * MIB);
    // Input-only process calibration. No decoder or product result from
    // this control. Touch every resident page and retain complete input.
    let checksum = input
        .chunks(4096)
        .fold(0usize, |sum, page| sum + usize::from(page[0]));
    std::hint::black_box((&input, checksum));
    assert_eq!(input.len(), 128 * MIB);
}
#[test]
fn block_count_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("block-count", false, 10_278_085);
    known(&at, |view| {
        assert_eq!(view.blocks().len(), 100_000);
        assert_eq!(view.root_child_ids().len(), 100_000);
        assert_eq!(view.blocks()[99_999].id().as_str(), "P99999");
    });
    drop(at);
    let above = fixture("block-count", true, 10_278_190);
    quota(&above, "core-validation-v1", "block-count", 100_000);
}
#[test]
fn mark_run_count_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("portable-mark-runs", false, 14_982_536);
    known(&at, |view| {
        let rich = view.blocks()[0].rich_text().unwrap();
        assert_eq!(rich.runs().len(), 262_144);
        assert_eq!(rich.text().len(), 262_144);
    });
    drop(at);
    let above = fixture("portable-mark-runs", true, 14_982_592);
    quota(&above, "portable-format-v1", "portable-mark-runs", 262_144);
}
#[test]
fn opaque_total_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("portable-extension-total-bytes", false, 8_404_070);
    opaque(&at, |view| {
        assert_eq!(view.opaque_entries().len(), 128);
        let charge: usize = view
            .opaque_entries()
            .iter()
            .map(|e| {
                // Canonical string bytes include two JSON quote bytes; all raw
                // data here is synthetic ASCII x with no escapes.
                3 + e.feature_token().len() + e.canonical_value_bytes().len() - 2
            })
            .sum();
        assert_eq!(charge, 8 * MIB);
    });
    drop(at);
    let above = fixture("portable-extension-total-bytes", true, 8_404_094);
    quota(
        &above,
        "portable-format-v1",
        "portable-extension-total-bytes",
        8 * MIB,
    );
}
#[test]
fn document_text_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("document-text-bytes", false, 67_115_357);
    known(&at, |view| {
        assert_eq!(view.blocks().len(), 64);
        assert_eq!(
            view.blocks()
                .iter()
                .map(|b| b.text().unwrap().len())
                .sum::<usize>(),
            64 * MIB
        );
        assert!(view.blocks().iter().all(|b| b.text().unwrap().len() == MIB));
    });
    drop(at);
    let above = fixture("document-text-bytes", true, 67_115_455);
    quota(
        &above,
        "core-validation-v1",
        "document-text-bytes",
        64 * MIB,
    );
}
#[test]
fn tree_depth_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("tree-depth", false, 9046);
    known(&at, |view| {
        assert_eq!(view.blocks().len(), 128);
        for (i, b) in view.blocks().iter().enumerate() {
            assert_eq!(b.id().as_str(), format!("G{i}"));
            if i == 127 {
                assert!(b.child_ids().is_empty());
            } else {
                assert_eq!(b.child_ids()[0].as_str(), format!("G{}", i + 1));
            }
        }
    });
    let above = fixture("tree-depth", true, 9116);
    quota(&above, "core-validation-v1", "tree-depth", 128);
}
#[test]
fn json_depth_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("portable-json-depth", false, 457);
    opaque(&at, |view| {
        assert_eq!(
            view.opaque_entries()[0].canonical_value_bytes().len(),
            46 * 2 + 4
        )
    });
    let above = fixture("portable-json-depth", true, 459);
    quota(&above, "portable-format-v1", "portable-json-depth", 48);
}
#[test]
fn opaque_bag_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("portable-extension-bag-bytes", false, 65_881);
    opaque(&at, |view| {
        let entry = &view.opaque_entries()[0];
        assert_eq!(
            3 + entry.feature_token().len() + entry.canonical_value_bytes().len() - 2,
            65_536
        );
    });
    let above = fixture("portable-extension-bag-bytes", true, 65_882);
    quota(
        &above,
        "portable-format-v1",
        "portable-extension-bag-bytes",
        65_536,
    );
}
#[test]
fn block_text_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("block-text-bytes", false, 1_048_976);
    known(&at, |view| {
        assert_eq!(view.blocks()[0].text().unwrap().len(), MIB)
    });
    let above = fixture("block-text-bytes", true, 1_048_977);
    quota(&above, "core-validation-v1", "block-text-bytes", MIB);
}
#[test]
fn identity_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("portable-identity-bytes", false, 554);
    known(&at, |view| {
        assert_eq!(view.model().document_id().as_str().len(), 256)
    });
    let above = fixture("portable-identity-bytes", true, 555);
    quota(&above, "portable-format-v1", "portable-identity-bytes", 256);
}
#[test]
fn declarations_exact_and_above() {
    let _guard = SERIAL.lock().unwrap();
    let at = fixture("portable-features", false, 4548);
    opaque(&at, |view| {
        assert_eq!(view.optional_features().len(), 256);
        assert!(view.opaque_entries().is_empty());
    });
    let above = fixture("portable-features", true, 4565);
    quota(&above, "portable-format-v1", "portable-features", 256);
}
#[test]
fn property_budgets_do_not_admit_unregistered_schema() {
    let _guard = SERIAL.lock().unwrap();
    for (kind, at_bytes, above_bytes, maximum) in [
        ("block-property-bytes", 65_938, 65_939, 65_536),
        ("property-depth", 475, 477, 32),
    ] {
        let mut at = Vec::with_capacity(at_bytes);
        properties::write_case(&mut at, kind, false).unwrap();
        assert_eq!(at.len(), at_bytes);
        let Err(DecodeError::Rejected(error)) = decode_snapshot(&at) else {
            panic!("unapproved property must not become editable");
        };
        assert_eq!(
            (error.class().id(), error.reason(), error.profile()),
            ("schema-mismatch", "invalid-property", "core-validation-v1")
        );
        assert!(error.limit().is_none());
        let mut above = Vec::with_capacity(above_bytes);
        properties::write_case(&mut above, kind, true).unwrap();
        assert_eq!(above.len(), above_bytes);
        quota(&above, "core-validation-v1", kind, maximum);
    }
}

#[test]
fn aggregate_decoded_property_charge_exact_and_above_without_custom_admission() {
    let _guard = SERIAL.lock().unwrap();
    let mut at = Vec::with_capacity(16_803_157);
    properties::write_aggregate_case(&mut at, false).unwrap();
    assert_eq!(at.len(), 16_803_157);
    let Err(DecodeError::Rejected(error)) = decode_snapshot(&at) else {
        panic!("unsupported properties cannot be admitted at the logical aggregate maximum");
    };
    assert_eq!(
        (error.class().id(), error.reason(), error.profile()),
        ("schema-mismatch", "invalid-property", "core-validation-v1")
    );
    drop(at);
    let mut above = Vec::with_capacity(16_803_256);
    properties::write_aggregate_case(&mut above, true).unwrap();
    assert_eq!(above.len(), 16_803_256);
    quota(
        &above,
        "core-validation-v1",
        "document-property-bytes",
        16 * MIB,
    );
}
