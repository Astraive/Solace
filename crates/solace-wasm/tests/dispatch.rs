//! Original independent SDP1 literal commands and actual core outcomes.
//! The decoder is not an encoder/oracle and no browser run is inferred.
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    encode::{EncodeTarget, encode_snapshot},
};
use solace_core::{
    Revision, model::BlockId, projection_budget::ProjectedTransactionSession,
    public_errors::PublicError, transactions::TransactionOutcome,
};
use solace_wasm::dispatch::{DispatchError, execute_dispatch, projection_budget_for};
use std::sync::Arc;
const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/a.json");
const B: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/b.json");
const AFTER: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/after.json");
const MIX: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/mixed-command.bin");
const LATE: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/late-invalid-command.bin");
const NO_CHANGE: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/no-change-command.bin");
const COUNT: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/over-count-command.bin");
fn open(bytes: &[u8]) -> ProjectedTransactionSession {
    let DecodedEnvelope::Editable(doc) = decode_snapshot(bytes).unwrap() else {
        panic!("known fixture")
    };
    let snap = doc.into_snapshot();
    let budget = projection_budget_for(&snap).unwrap();
    ProjectedTransactionSession::new(snap, budget).unwrap()
}
fn call(
    s: &mut ProjectedTransactionSession,
    frame: &[u8],
) -> Result<solace_core::selection_mapping::SelectionTransactionOutcome, DispatchError> {
    let context = s.context();
    execute_dispatch(s, context, 1, frame)
}
fn core_refusal(e: DispatchError, class: &str, reason: &str, index: Option<usize>) {
    let DispatchError::Core(PublicError::Rejected(d)) = e else {
        panic!("actual core rejection")
    };
    assert_eq!(
        (d.class(), d.reason(), d.profile(), d.operation_index()),
        (class, reason, "core-validation-v1", index)
    );
}
fn wire_refusal(
    e: DispatchError,
    class: &str,
    reason: &str,
    profile: &str,
    index: Option<usize>,
    limit: Option<(&str, u64)>,
) {
    let DispatchError::Wire(d) = e else {
        panic!("wire refusal")
    };
    assert_eq!(
        (
            d.class(),
            d.reason(),
            d.profile(),
            d.operation_index(),
            d.limit()
        ),
        (class, reason, profile, index, limit)
    );
}
#[test]
fn actual_mixed_literal_and_late_native_rollback() {
    let mut a = open(A);
    let b = open(B);
    assert_eq!((a.projection_bytes(), b.projection_bytes()), (252, 228));
    let initial = a.context();
    let before = a.revisioned_snapshot();
    let result = call(&mut a, MIX).unwrap();
    let TransactionOutcome::Changed(t) = result.transaction() else {
        panic!("actual changed")
    };
    assert_eq!(t.base_revision(), Revision::initial());
    assert_eq!(t.revision().bridge_v1_bytes(), 1u64.to_le_bytes());
    assert_eq!(t.effects().len(), 8);
    let solace_core::selection_mapping::SelectionMapping::MappedCaret(caret) =
        result.selection().mapping()
    else {
        panic!("actual mapped supplied caret")
    };
    assert_eq!(caret.block_id().as_str(), "P1");
    assert_eq!(
        (
            caret.byte_offset(),
            caret.boundary().utf16_code_unit(),
            caret.boundary().grapheme_ordinal()
        ),
        (9, 6, 4)
    );
    assert_eq!(caret.affinity(), solace_core::text_offsets::Affinity::After);
    assert_eq!(result.selection().context().base_revision, t.revision());
    assert!(result.selection().context().same_lineage(&initial));
    assert!(a.context().same_lineage(&initial));
    let after = a.revisioned_snapshot();
    assert_eq!(
        encode_snapshot(after.view(), EncodeTarget::v1()).unwrap(),
        AFTER
    );
    assert_eq!(
        encode_snapshot(before.view(), EncodeTarget::v1()).unwrap(),
        A
    );
    assert_eq!(
        encode_snapshot(b.revisioned_snapshot().view(), EncodeTarget::v1()).unwrap(),
        B
    );
    assert_eq!(a.projection_bytes(), 252);
    assert!(a.is_retired_id(&BlockId::new("P2").unwrap()));
    assert!(a.is_retired_id(&BlockId::new("P4").unwrap()));
    let summary = a.history_summary();
    let h = a.history_handoffs().entries().back().unwrap().clone();
    let o = a.outbound_handoffs().entries().back().unwrap().clone();
    core_refusal(
        call(&mut a, LATE).err().unwrap(),
        "invalid-range",
        "not-scalar-boundary",
        Some(1),
    );
    core_refusal(
        call(&mut a, MIX).err().unwrap(),
        "stale-revision",
        "base-revision-mismatch",
        None,
    );
    let mut stale_with_unsupported_intent = MIX.to_vec();
    stale_with_unsupported_intent[119] = 255;
    core_refusal(
        call(&mut a, &stale_with_unsupported_intent).err().unwrap(),
        "stale-revision",
        "base-revision-mismatch",
        None,
    );

    wire_refusal(
        call(&mut a, COUNT).err().unwrap(),
        "quota-rejected",
        "limit-exceeded",
        "core-validation-v1",
        None,
        Some(("batch-operations", 1024)),
    );
    assert!(matches!(
        call(&mut a, NO_CHANGE).unwrap().transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    assert_eq!(a.context().base_revision, after.revision());
    assert!(Arc::ptr_eq(a.revisioned_snapshot().view(), after.view()));
    assert_eq!(a.history_summary(), summary);
    assert!(Arc::ptr_eq(
        a.history_handoffs().entries().back().unwrap(),
        &h
    ));
    assert!(Arc::ptr_eq(
        a.outbound_handoffs().entries().back().unwrap(),
        &o
    ));
    assert_eq!(a.projection_bytes(), 252);
    assert_eq!(
        a.revisioned_snapshot()
            .view()
            .model()
            .lookup(&BlockId::new("P1").unwrap())
            .unwrap()
            .text(),
        Some("Ae\u{301}🙂!")
    );
}
#[test]
fn exact_lineage_and_frame_refusals() {
    let mut a = open(A);
    let b = open(B);
    let old = a.revisioned_snapshot();
    let mut foreign = MIX.to_vec();
    foreign[12..20].copy_from_slice(&2u64.to_le_bytes());
    core_refusal(
        execute_dispatch(&mut a, b.context(), 2, &foreign)
            .err()
            .unwrap(),
        "invalid-target",
        "wrong-document",
        None,
    );
    let mut malformed = MIX.to_vec();
    malformed[8..12].copy_from_slice(&67108865u32.to_le_bytes());
    wire_refusal(
        call(&mut a, &malformed).err().unwrap(),
        "malformed-data",
        "invalid-field-shape",
        "wasm-bridge-v1",
        None,
        None,
    );
    let mut version = MIX.to_vec();
    version[4] = 2;
    wire_refusal(
        call(&mut a, &version).err().unwrap(),
        "schema-mismatch",
        "unsupported-bridge-contract",
        "wasm-bridge-v1",
        None,
        None,
    );
    let mut unknown = MIX.to_vec();
    unknown[137] = 99;
    wire_refusal(
        call(&mut a, &unknown).err().unwrap(),
        "schema-mismatch",
        "unsupported-bridge-command",
        "wasm-bridge-v1",
        Some(0),
        None,
    );
    let mut invalid_scalar = MIX.to_vec();
    invalid_scalar[166] = 255;
    wire_refusal(
        call(&mut a, &invalid_scalar).err().unwrap(),
        "malformed-data",
        "invalid-scalar-encoding",
        "wasm-bridge-v1",
        Some(0),
        None,
    );
    assert!(Arc::ptr_eq(a.revisioned_snapshot().view(), old.view()));
    assert_eq!(a.history_summary().undo_groups, 0);
}
#[test]
fn exact_revision_bytes_never_round_or_wrap() {
    let v = 9_007_199_254_740_993u64.to_le_bytes();
    assert_eq!(Revision::from_bridge_v1_bytes(v).bridge_v1_bytes(), v);
    let max = Revision::from_bridge_v1_bytes(u64::MAX.to_le_bytes());
    assert_eq!(max.bridge_v1_bytes(), u64::MAX.to_le_bytes());
    assert!(max.checked_next().is_none());
}

fn command(revision: u64, frames: &[Vec<u8>]) -> Vec<u8> {
    let mut out = NO_CHANGE.to_vec();
    // Independently pinned header, unrequested selection and command intent.
    let tail = out.len();
    out[tail - 12..tail - 4].copy_from_slice(&revision.to_le_bytes());
    out[tail - 2..].copy_from_slice(&u16::try_from(frames.len()).unwrap().to_le_bytes());
    for frame in frames {
        out.extend_from_slice(frame);
    }
    let len = u32::try_from(out.len()).unwrap();
    out[8..12].copy_from_slice(&len.to_le_bytes());
    out
}
fn identity(s: &str) -> Vec<u8> {
    let mut b = u16::try_from(s.len()).unwrap().to_le_bytes().to_vec();
    b.extend_from_slice(s.as_bytes());
    b
}
fn frame(tag: u8, body: Vec<u8>) -> Vec<u8> {
    let mut r = vec![tag];
    r.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
    r.extend(body);
    r
}
fn text_frame(s: &str) -> Vec<u8> {
    let mut body = identity("P1");
    body.extend_from_slice(&0i64.to_le_bytes());
    body.extend_from_slice(&0i64.to_le_bytes());
    body.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
    body.extend_from_slice(s.as_bytes());
    frame(4, body)
}
fn insert_plain(name: &str, index: u32, bytes: usize) -> Vec<u8> {
    let mut body = vec![0];
    body.extend_from_slice(&index.to_le_bytes());
    body.extend(identity(name));
    body.extend([1, 0]);
    body.extend_from_slice(&u32::try_from(bytes).unwrap().to_le_bytes());
    body.resize(body.len() + bytes, b'x');
    body.extend_from_slice(&0u32.to_le_bytes());
    frame(1, body)
}
#[test]
fn actual_command_and_logical_batch_caps_are_independent() {
    let mut a = open(A);
    let old = a.revisioned_snapshot();
    let mut exact = command(0, &[]);
    exact.resize(67_108_864, 0);
    exact[8..12].copy_from_slice(&67_108_864u32.to_le_bytes());
    // Equality passes raw size admission, but this is not a valid frame.
    wire_refusal(
        call(&mut a, &exact).err().unwrap(),
        "malformed-data",
        "invalid-field-shape",
        "wasm-bridge-v1",
        None,
        None,
    );
    exact.push(0);
    wire_refusal(
        call(&mut a, &exact).err().unwrap(),
        "quota-rejected",
        "limit-exceeded",
        "wasm-bridge-v1",
        None,
        Some(("bridge-command-bytes", 67_108_864)),
    );
    drop(exact);
    let no_changes = command(0, &vec![text_frame(""); 1024]);
    assert!(matches!(
        call(&mut a, &no_changes).unwrap().transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    assert!(Arc::ptr_eq(a.revisioned_snapshot().view(), old.view()));
    for over in [true, false] {
        let frames: Vec<_> = (0..8)
            .map(|i| {
                insert_plain(
                    &format!("B{i}"),
                    2 + i,
                    if i == 7 {
                        1_048_568 + usize::from(over)
                    } else {
                        1_048_576
                    },
                )
            })
            .collect();
        let input = command(0, &frames);
        assert!(input.len() < 67_108_864);
        if over {
            wire_refusal(
                call(&mut a, &input).err().unwrap(),
                "quota-rejected",
                "limit-exceeded",
                "core-validation-v1",
                None,
                Some(("batch-payload-bytes", 8_388_608)),
            );
            assert!(Arc::ptr_eq(a.revisioned_snapshot().view(), old.view()));
        } else {
            let result = call(&mut a, &input).unwrap();
            let TransactionOutcome::Changed(t) = result.transaction() else {
                panic!("actual eight admitted inserts")
            };
            assert_eq!(t.effects().len(), 8);
            assert_eq!(t.revision().bridge_v1_bytes(), 1u64.to_le_bytes());
            assert_eq!(a.revisioned_snapshot().view().root_child_ids().len(), 10);
        }
    }
}
#[test]
fn actual_identity_extent_not_a_false_measured_quota() {
    let mut a = open(A);
    let old = a.revisioned_snapshot();
    let mut frame = command(0, &[]);
    frame.truncate(22);
    frame[20..22].copy_from_slice(&257u16.to_le_bytes());
    let n = u32::try_from(frame.len()).unwrap();
    frame[8..12].copy_from_slice(&n.to_le_bytes());
    wire_refusal(
        call(&mut a, &frame).err().unwrap(),
        "malformed-data",
        "invalid-field-shape",
        "wasm-bridge-v1",
        None,
        None,
    );
    frame.resize(22 + 257, b'x');
    let n = u32::try_from(frame.len()).unwrap();
    frame[8..12].copy_from_slice(&n.to_le_bytes());
    wire_refusal(
        call(&mut a, &frame).err().unwrap(),
        "quota-rejected",
        "limit-exceeded",
        "wasm-bridge-v1",
        None,
        Some(("bridge-identity-bytes", 256)),
    );
    assert!(Arc::ptr_eq(a.revisioned_snapshot().view(), old.view()));
}
fn property_frame(value: Vec<u8>) -> Vec<u8> {
    let mut body = identity("H1");
    body.extend_from_slice(&1u32.to_le_bytes());
    body.push(0);
    body.extend(identity("level"));
    body.extend(value);
    frame(6, body)
}
#[test]
fn bounded_property_inputs_distinguish_wire_admission_and_actual_schema() {
    let mut a = open(A);
    let old = a.revisioned_snapshot();
    let integer = |n: i64| {
        let mut b = vec![3];
        b.extend_from_slice(&n.to_le_bytes());
        b
    };
    wire_refusal(
        call(
            &mut a,
            &command(0, &[property_frame(integer(9_007_199_254_740_992))]),
        )
        .err()
        .unwrap(),
        "malformed-data",
        "invalid-field-shape",
        "core-validation-v1",
        Some(0),
        None,
    );
    core_refusal(
        call(&mut a, &command(0, &[property_frame(integer(7))]))
            .err()
            .unwrap(),
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    let nested = |count: usize| {
        let mut b = Vec::new();
        for _ in 0..count {
            b.push(5);
            b.extend_from_slice(&1u32.to_le_bytes());
        }
        b.push(0);
        b
    };
    core_refusal(
        call(&mut a, &command(0, &[property_frame(nested(31))]))
            .err()
            .unwrap(),
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    wire_refusal(
        call(&mut a, &command(0, &[property_frame(nested(32))]))
            .err()
            .unwrap(),
        "quota-rejected",
        "limit-exceeded",
        "core-validation-v1",
        Some(0),
        Some(("property-depth", 32)),
    );
    assert!(Arc::ptr_eq(a.revisioned_snapshot().view(), old.view()));
}

/// Independent test-only literal SPS1 writer, not the public #133 capture.
/// Explicit root/child identity references and preorder rows are emitted
/// once to compare the exact real admitted model's charge to byte extent.
fn measured_test_projection(s: &ProjectedTransactionSession, stamp: u64) -> Vec<u8> {
    use solace_core::{
        model::{BlockProperties, BlockType},
        rich_text::Mark,
    };
    let captured = s.revisioned_snapshot();
    let context = captured.context();
    let snapshot = captured.view();
    let mut out = b"SPS1".to_vec();
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&stamp.to_le_bytes());
    out.extend(identity(context.document_id.as_str()));
    out.extend(identity(context.schema_identity.id()));
    out.extend_from_slice(&context.schema_identity.version().to_le_bytes());
    out.extend(identity(&context.validation_profile));
    out.extend(identity("uax29-17.0.0-default-egc"));
    out.extend_from_slice(&context.base_revision.bridge_v1_bytes());
    let root = snapshot.root_child_ids();
    out.extend_from_slice(&u32::try_from(root.len()).unwrap().to_le_bytes());
    for id in root {
        out.extend(identity(id.as_str()));
    }
    out.extend_from_slice(
        &u32::try_from(snapshot.blocks().len())
            .unwrap()
            .to_le_bytes(),
    );
    for row in snapshot.blocks() {
        out.extend(identity(row.id().as_str()));
        out.push(match row.block_type() {
            BlockType::Group => 0,
            BlockType::Paragraph => 1,
            BlockType::Heading => 2,
        });
        out.push(match row.properties() {
            BlockProperties::Empty => 0,
            BlockProperties::Heading { level } => level.get(),
        });
        out.extend_from_slice(&u32::try_from(row.child_ids().len()).unwrap().to_le_bytes());
        for id in row.child_ids() {
            out.extend(identity(id.as_str()));
        }
        let text = row.text().unwrap_or("");
        out.extend_from_slice(&u32::try_from(text.len()).unwrap().to_le_bytes());
        out.extend_from_slice(text.as_bytes());
        let runs = row.rich_text().map(|rich| rich.runs()).unwrap_or(&[]);
        out.extend_from_slice(&u32::try_from(runs.len()).unwrap().to_le_bytes());
        for run in runs {
            out.extend_from_slice(&u32::try_from(run.start_byte()).unwrap().to_le_bytes());
            out.extend_from_slice(&u32::try_from(run.end_byte()).unwrap().to_le_bytes());
            out.push(
                u8::from(run.marks().contains(Mark::Bold))
                    | (u8::from(run.marks().contains(Mark::Emphasis)) << 1),
            );
        }
    }
    let n = u32::try_from(out.len()).unwrap();
    out[8..12].copy_from_slice(&n.to_le_bytes());
    out
}
#[test]
fn actual_known_semantic_projection_exact_footprint_not_public_capture() {
    let mut a = open(A);
    let b = open(B);
    assert_eq!(
        measured_test_projection(&a, 1).len() as u64,
        a.projection_bytes()
    );
    assert_eq!(
        measured_test_projection(&b, 2).len() as u64,
        b.projection_bytes()
    );
    assert_eq!(a.projection_bytes(), 252);
    assert_eq!(b.projection_bytes(), 228);
    call(&mut a, MIX).unwrap();
    assert_eq!(
        measured_test_projection(&a, 1).len() as u64,
        a.projection_bytes()
    );
    assert_eq!(a.projection_bytes(), 252);
    let mut bom = open(include_bytes!(
        "../../../tests/fixtures/wasm/dispatch-v1/bom-leading-doc.json"
    ));
    assert!(bom.context().document_id.as_str().starts_with('\u{feff}'));
    assert_eq!(
        measured_test_projection(&bom, 1).len() as u64,
        bom.projection_bytes()
    );
    assert_eq!(bom.projection_bytes(), 255);
    call(
        &mut bom,
        include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/bom-command.bin"),
    )
    .unwrap();
    assert_eq!(bom.projection_bytes(), 255);
    assert_eq!(
        measured_test_projection(&bom, 1).len() as u64,
        bom.projection_bytes()
    );
}
