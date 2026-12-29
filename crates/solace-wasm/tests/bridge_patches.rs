//! Original independent literal SCP1 response oracles against actual native dispatch.
//! No browser or renderer behavior inferred from this native test.
use solace_codec::decode::{DecodedEnvelope, decode_snapshot};
use solace_core::{
    change_sets::ChangeContinuityError, projection_budget::ProjectedTransactionSession,
    transactions::TransactionOutcome,
};
use solace_wasm::{
    bridge_patches::encode_compact,
    dispatch::{execute_dispatch, projection_budget_for},
};
use std::fmt::Write;
const MIX_EXPECTED: &str = "5343503101000000bf010000010100000000000000130071612d7761736d2d64697370617463682d76311200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d65676300000000000000000100000000000000010600000002005031020048310200503302004730020050320200503401020050310900000006000000040000000100090000000800000004150000000200503108000000090000000100000021000000000519000000020050310100000004000000010000000100000004000000010618000000020048310100000005006c6576656c030400000000000000011a000000020050330102004730010000000100030000006e657700000000021200000002005032010200473002000000000200000007290000000200503302005034010200473002000000010000000300000000000000010002000000657700000000083300000002005033020050340200503301020047300100000001000000020050340200000001000000010000000200000065770000000003110000000200503200020000000100000002005032";
const SMALL_CHANGED: &str = "5343503101000000c70000000101000000000000000d00646f632d70617463682d30316b1200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763000000000000000001000000000000000001000000070070303030353030010700703030303530301b0000001b0000001b00000001001b00000001000000041a0000000700703030303530301a0000001a000000010000002100000000";
const SMALL_NOCHANGE: &str = "53435031010000009f0000000001000000000000000d00646f632d70617463682d30316b1200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763010000000000000001000000000000000000000000010700703030303530301b0000001b0000001b00000001001b00000000000000";
const LARGE_CHANGED: &str = "5343503101000000c70000000101000000000000000d00646f632d70617463682d30356b1200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763000000000000000001000000000000000001000000070070303032353030010700703030323530301b0000001b0000001b00000001001b00000001000000041a0000000700703030323530301a0000001a000000010000002100000000";
const LARGE_NOCHANGE: &str = "53435031010000009f0000000001000000000000000d00646f632d70617463682d30356b1200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763010000000000000001000000000000000000000000010700703030323530301b0000001b0000001b00000001001b00000000000000";
const LARGE_SECOND: &str = "5343503101000000c70000000101000000000000000d00646f632d70617463682d30356b1200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763010000000000000002000000000000000001000000070070303032353030010700703030323530301c0000001c0000001c00000001001c00000001000000041a0000000700703030323530301b0000001b000000010000003f00000000";
const BOM_EXPECTED: &str = "5343503101000000c30000000101000000000000000d00646f632d70617463682d626f6d1200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d6567630000000000000000010000000000000000010000000500efbbbf5031010500efbbbf503106000000020000000200000001000600000001000000041a0000000500efbbbf5031030000000300000003000000efbbbf00000000";
const GAP_SECOND: &str = "5343503101000000c70000000101000000000000000d00646f632d70617463682d30316b1200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763010000000000000002000000000000000001000000070070303030353030010700703030303530301c0000001c0000001c00000001001c00000001000000041a0000000700703030303530301b0000001b000000010000003f00000000";
fn bytes(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}
fn open(source: &[u8]) -> ProjectedTransactionSession {
    let DecodedEnvelope::Editable(d) = decode_snapshot(source).unwrap() else {
        panic!("known synthetic fixture")
    };
    let s = d.into_snapshot();
    let b = projection_budget_for(&s).unwrap();
    ProjectedTransactionSession::new(s, b).unwrap()
}
fn identity(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&u16::try_from(s.len()).unwrap().to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}
fn command(doc: &str, target: &str, revision: u64, caret: i64, insert: Option<&str>) -> Vec<u8> {
    let mut out = b"SDP1".to_vec();
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u64.to_le_bytes());
    identity(&mut out, doc);
    identity(&mut out, "solace.review-core");
    out.extend_from_slice(&1u32.to_le_bytes());
    identity(&mut out, "core-validation-v1");
    identity(&mut out, "uax29-17.0.0-default-egc");
    out.extend_from_slice(&revision.to_le_bytes());
    out.extend([0, 1]);
    identity(&mut out, target);
    out.push(0);
    out.extend_from_slice(&caret.to_le_bytes());
    out.push(1);
    if let Some(text) = insert {
        out.extend_from_slice(&1u16.to_le_bytes());
        let mut body = Vec::new();
        identity(&mut body, target);
        body.extend_from_slice(&caret.to_le_bytes());
        body.extend_from_slice(&caret.to_le_bytes());
        body.extend_from_slice(&u32::try_from(text.len()).unwrap().to_le_bytes());
        body.extend_from_slice(text.as_bytes());
        out.push(4);
        out.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
        out.extend(body);
    } else {
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    let n = u32::try_from(out.len()).unwrap();
    out[8..12].copy_from_slice(&n.to_le_bytes());
    out
}
/// Deterministic original synthetic recipe; independent of production codec encoding.
fn known_plain(n: usize, doc: &str) -> String {
    let mut rows = String::new();
    let mut roots = String::new();
    for i in 1..=n {
        if i != 1 {
            rows.push(',');
            roots.push(',');
        }
        write!(&mut rows,"{{\"blockId\":\"p{i:06}\",\"childIds\":[],\"markRuns\":[],\"properties\":{{}},\"text\":\"Entry {i:06} seed 20261228\",\"type\":\"paragraph\"}}").unwrap();
        write!(&mut roots, "\"p{i:06}\"").unwrap();
    }
    format!(
        "{{\"blocks\":[{rows}],\"documentId\":\"{doc}\",\"encoding\":\"utf8-json\",\"format\":\"solace.document\",\"formatVersion\":1,\"optionalFeatures\":[],\"requiredFeatures\":[],\"rootChildIds\":[{roots}],\"schema\":{{\"id\":\"solace.review-core\",\"version\":1}},\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"validationProfile\":\"core-validation-v1\"}}"
    )
}
#[test]
fn actual_mixed_native_outcome_exact_eight_record_literal() {
    let mut s = open(include_bytes!(
        "../../../tests/fixtures/wasm/dispatch-v1/a.json"
    ));
    let context = s.context();
    let outcome = execute_dispatch(
        &mut s,
        context,
        1,
        include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/mixed-command.bin"),
    )
    .unwrap();
    let emitted = encode_compact(&outcome, 1).unwrap();
    assert_eq!(emitted.len(), 447);
    assert_eq!(emitted, bytes(MIX_EXPECTED));
}
#[test]
fn actual_local_edits_equal_transfer_nochange_and_missed_base() {
    for (n, doc, target, changed, nochange, portable_bytes) in [
        (
            1000,
            "doc-patch-01k",
            "p000500",
            SMALL_CHANGED,
            SMALL_NOCHANGE,
            131309,
        ),
        (
            5000,
            "doc-patch-05k",
            "p002500",
            LARGE_CHANGED,
            LARGE_NOCHANGE,
            655309,
        ),
    ] {
        let source = known_plain(n, doc);
        assert_eq!(source.len(), portable_bytes);
        let mut s = open(source.as_bytes());
        let held = s.context();
        let first = execute_dispatch(
            &mut s,
            held.clone(),
            1,
            &command(doc, target, 0, 26, Some("!")),
        )
        .unwrap();
        let out = encode_compact(&first, 1).unwrap();
        assert_eq!(out.len(), 199);
        assert_eq!(out, bytes(changed));
        let context = s.context();
        let same = execute_dispatch(
            &mut s,
            context.clone(),
            1,
            &command(doc, target, 1, 27, None),
        )
        .unwrap();
        let out = encode_compact(&same, 1).unwrap();
        assert_eq!(out.len(), 159);
        assert_eq!(out, bytes(nochange));
        let second =
            execute_dispatch(&mut s, context, 1, &command(doc, target, 1, 27, Some("?"))).unwrap();
        let TransactionOutcome::Changed(t) = second.transaction() else {
            panic!("actual second changed")
        };
        assert_eq!(
            t.change_set().unwrap().check_continuity(&held),
            Err(ChangeContinuityError::WrongBase)
        );
        let out = encode_compact(&second, 1).unwrap();
        assert_eq!(out.len(), 199);
        assert_eq!(
            out,
            bytes(if n == 1000 { GAP_SECOND } else { LARGE_SECOND })
        );
    }
}

#[test]
fn actual_leading_scalar_id_text_and_mapped_endpoint_exact_literal() {
    let source = r#"{"blocks":[{"blockId":"﻿P1","childIds":[],"markRuns":[],"properties":{},"text":"﻿ink","type":"paragraph"}],"documentId":"doc-patch-bom","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["﻿P1"],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"#;
    assert_eq!(source.len(), 416);
    let mut s = open(source.as_bytes());
    let context = s.context();
    let cmd = command("doc-patch-bom", "\u{feff}P1", 0, 3, Some("\u{feff}"));
    assert_eq!(cmd.len(), 169);
    let actual = execute_dispatch(&mut s, context, 1, &cmd).unwrap();
    let emitted = encode_compact(&actual, 1).unwrap();
    assert_eq!(emitted.len(), 195);
    assert_eq!(emitted, bytes(BOM_EXPECTED));
}
