//! Actual core/codec bootstrap behavior before the browser glue; no fake view.
use solace_wasm::build_and_load::{BootstrapDocument, BootstrapError};
const KNOWN: &[u8] = include_bytes!("../../../tests/fixtures/codec/canonical-v1-expected.json");
#[allow(dead_code)]
#[path = "../../solace-codec/tests/fixtures/decode-frozen-cases.rs"]
mod codec_fixture;
#[test]
fn known_codec_document_initial_order_exact_text_and_marks() {
    let doc = BootstrapDocument::open_known_portable(KNOWN).unwrap();
    assert_eq!(doc.document_id(), "doc-encoder-recovery");
    assert!(doc.is_initial_revision());
    assert_eq!(doc.root_count(), 2);
    assert_eq!(doc.root_id(0).unwrap(), "H1");
    assert_eq!(doc.root_id(1).unwrap(), "G1");
    assert_eq!(doc.block_type("H1").unwrap(), "heading");
    assert_eq!(doc.text("H1").unwrap(), "Notes \"Q\" \\ line\nΔ");
    assert_eq!(doc.heading_level("H1").unwrap(), 2);
    assert_eq!(doc.mark_run_count("H1").unwrap(), 0);
    assert_eq!(doc.block_type("G1").unwrap(), "group");
    assert_eq!(doc.child_count("G1").unwrap(), 2);
    assert_eq!(doc.child_id("G1", 0).unwrap(), "P1");
    assert_eq!(doc.child_id("G1", 1).unwrap(), "G2");
    assert_eq!(doc.child_id("G2", 0).unwrap(), "P2");
    assert_eq!(doc.block_type("P1").unwrap(), "paragraph");
    assert_eq!(doc.text("P1").unwrap(), "Ae\u{301}👩‍💻אבZ");
    assert_eq!(doc.mark_run_count("P1").unwrap(), 2);
    let a = doc.mark_run("P1", 0).unwrap();
    assert_eq!(
        (a.start_byte, a.end_byte, a.bold, a.emphasis),
        (4, 15, true, false)
    );
    let b = doc.mark_run("P1", 1).unwrap();
    assert_eq!(
        (b.start_byte, b.end_byte, b.bold, b.emphasis),
        (15, 19, true, true)
    );
    assert_eq!(doc.text("P2").unwrap(), "solar");
    let c = doc.mark_run("P2", 0).unwrap();
    assert_eq!(
        (c.start_byte, c.end_byte, c.bold, c.emphasis),
        (0, 5, false, true)
    );
}
#[test]
fn invalid_inputs_and_unpreservable_opaque_admission_refuse() {
    assert!(matches!(
        BootstrapDocument::open_known_portable(b"{"),
        Err(BootstrapError::PortableRejected(_))
    ));
    assert!(matches!(
        BootstrapDocument::open_known_portable(codec_fixture::OPAQUE_CONTRACT_EXACT),
        Err(BootstrapError::InspectionOnly)
    ));
    let oversized = vec![b' '; 1_048_577];
    assert!(matches!(
        BootstrapDocument::open_known_portable(&oversized),
        Err(BootstrapError::TransferLimit)
    ));
    // Actual compatible open still works independently of rejected inputs.
    let doc = BootstrapDocument::open_known_portable(KNOWN).unwrap();
    assert_eq!(doc.root_id(0).unwrap(), "H1");
    assert_eq!(doc.root_id(2), Err(BootstrapError::InvalidIndex));
    assert_eq!(doc.text("missing"), Err(BootstrapError::MissingBlock));
    assert_eq!(doc.text(""), Err(BootstrapError::InvalidIdentity));
    assert_eq!(
        doc.text(&"x".repeat(257)),
        Err(BootstrapError::InvalidIdentity)
    );
    assert_eq!(doc.text("G1"), Err(BootstrapError::WrongKind));
    assert_eq!(doc.heading_level("P1"), Err(BootstrapError::WrongKind));
    assert!(matches!(
        doc.mark_run("P1", 2),
        Err(BootstrapError::InvalidIndex)
    ));
}

#[test]
fn actual_codec_rejection_retains_finite_original_diagnostic() {
    use solace_codec::{decode::decode_snapshot, decode_error::DecodeError};
    let Err(DecodeError::Rejected(expected)) = decode_snapshot(b"{") else {
        panic!("expected actual codec refusal");
    };
    assert_eq!(expected.class().id(), "malformed-data");
    assert_eq!(expected.reason(), "invalid-field-shape");
    assert_eq!(expected.profile(), "portable-format-v1");
    assert!(expected.limit().is_none());
    let Err(BootstrapError::PortableRejected(actual)) =
        BootstrapDocument::open_known_portable(b"{")
    else {
        panic!("expected actual retained codec diagnostic");
    };
    assert_eq!(actual, expected);
}
