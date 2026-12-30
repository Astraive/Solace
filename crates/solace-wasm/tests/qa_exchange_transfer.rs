// Original independent literal transfer witness. Uses owner registry and exact
// accepted #117 portable inputs. No alternative snapshot writer or mock engine.
use solace_codec::encode::EncodeTarget;
use solace_core::{
    public_errors::PublicError,
    transactions::{TransactionContext, TransactionOutcome},
};
use solace_wasm::{
    bridge_exchange::{ExchangeError, TransferKind},
    dispatch::DispatchError,
    handles::{DispatchHandleError, HandleError, HandleKey, HandleRegistry, TransferKey},
};
const S0: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/round-trip-v1/known/sparse-canonical.json");
const S1: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/round-trip-v1/known/sparse-edited-canonical.json"
);
const N1: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/round-trip-v1/known/nested-edited-canonical.json"
);
const A0: &[u8] = include_bytes!(
    "../../../tests/fixtures/wasm/exchange-v1/qa-independent/sparse-r0-stamp1.sps1.bin"
);
const A1: &[u8] = include_bytes!(
    "../../../tests/fixtures/wasm/exchange-v1/qa-independent/sparse-edited-r1-stamp1.sps1.bin"
);
const B0: &[u8] = include_bytes!(
    "../../../tests/fixtures/wasm/exchange-v1/qa-independent/nested-edited-r0-stamp2.sps1.bin"
);
const C0: &[u8] = include_bytes!(
    "../../../tests/fixtures/wasm/exchange-v1/qa-independent/sparse-fresh-r0-stamp3.sps1.bin"
);
const EDIT: &[u8] = include_bytes!(
    "../../../tests/fixtures/wasm/exchange-v1/qa-independent/sparse-insert-heading-x.sdp1.bin"
);
const MISSING: &[u8] = include_bytes!(
    "../../../tests/fixtures/wasm/exchange-v1/qa-independent/sparse-missing-target.sdp1.bin"
);

fn same_context(actual: &TransactionContext, expected: &TransactionContext) {
    assert!(actual.same_lineage(expected));
    assert_eq!(actual.base_revision, expected.base_revision);
    assert_eq!(actual.document_id, expected.document_id);
    assert_eq!(actual.schema_identity, expected.schema_identity);
    assert_eq!(actual.validation_profile, expected.validation_profile);
}
fn info(
    reg: &HandleRegistry,
    key: &HandleKey,
    token: &TransferKey,
    kind: TransferKind,
    stamp: u64,
    revision: u64,
    bytes: usize,
) {
    let got = reg.transfer_info(token).unwrap();
    assert_eq!(got.kind, kind);
    assert_eq!(got.total as usize, bytes);
    assert_eq!(got.stamp, Some(stamp));
    let context = got.context.unwrap();
    assert_eq!(
        context.base_revision.bridge_v1_bytes(),
        revision.to_le_bytes()
    );
    same_context(&context, &reg.context(key).unwrap());
}
fn capture(
    reg: &mut HandleRegistry,
    key: &HandleKey,
    stamp: u64,
    revision: u64,
    expected: &[u8],
) -> (TransferKey, Vec<u8>) {
    let token = reg.begin_snapshot(key).unwrap();
    info(
        reg,
        key,
        &token,
        TransferKind::Snapshot,
        stamp,
        revision,
        expected.len(),
    );
    let owned = reg.transfer_chunk(&token, 0).unwrap();
    assert_eq!(owned, expected);
    assert_eq!(reg.transfer_chunk(&token, 1), Err(ExchangeError::Sequence));
    reg.finish_output(&token).unwrap();
    assert_eq!(
        reg.transfer_chunk(&token, 0),
        Err(ExchangeError::InvalidTransfer)
    );
    (token, owned)
}
fn export(
    reg: &mut HandleRegistry,
    key: &HandleKey,
    stamp: u64,
    revision: u64,
    expected: &[u8],
) -> Vec<u8> {
    let before = reg.context(key).unwrap();
    let token = reg.begin_export(key, Some(EncodeTarget::v1())).unwrap();
    info(
        reg,
        key,
        &token,
        TransferKind::PortableExport,
        stamp,
        revision,
        expected.len(),
    );
    let bytes = reg.transfer_chunk(&token, 0).unwrap();
    assert_eq!(bytes, expected);
    reg.finish_output(&token).unwrap();
    same_context(&reg.context(key).unwrap(), &before);
    bytes
}
fn valid_current_context_bytes(bytes: &[u8], stamp: u64, revision: u64) {
    assert_eq!(&bytes[..6], b"SDA1\x01\x02");
    assert_eq!(
        u16::from_le_bytes(bytes[6..8].try_into().unwrap()) as usize,
        bytes.len()
    );
    assert_eq!(&bytes[8..16], &stamp.to_le_bytes());
    assert_eq!(
        &bytes[bytes.len() - 16..bytes.len() - 8],
        &revision.to_le_bytes()
    );
    assert_eq!(&bytes[bytes.len() - 8..], &revision.to_le_bytes());
}

#[test]
fn independent_owner_sequence_stale_complete_capture_and_portable_exchange() {
    let mut reg = HandleRegistry::new();
    let a = reg.open_dispatch_known_portable(S0).unwrap();
    let b = reg.open_dispatch_known_portable(N1).unwrap();
    assert_eq!(reg.live_count(), 2);
    let a_before = reg.context(&a).unwrap();
    let b_before = reg.context(&b).unwrap();
    let initial_portable = export(&mut reg, &a, 1, 0, S0);
    let (a_old, a_old_bytes) = capture(&mut reg, &a, 1, 0, A0);

    let active_b = reg.begin_snapshot(&b).unwrap();
    info(&reg, &b, &active_b, TransferKind::Snapshot, 2, 0, B0.len());
    assert_eq!(
        reg.transfer_chunk(&a_old, 0),
        Err(ExchangeError::InvalidTransfer)
    );
    assert_eq!(
        reg.transfer_chunk(&active_b, 1),
        Err(ExchangeError::Sequence)
    );
    // Real independent A mutation while B's frozen capture remains active.
    let changed = reg.dispatch(&a, &a, EDIT).unwrap();
    let TransactionOutcome::Changed(tx) = changed.outcome().transaction() else {
        panic!("actual accepted change")
    };
    assert_eq!(tx.revision().bridge_v1_bytes(), 1u64.to_le_bytes());
    assert_eq!(tx.effects().len(), 1);
    assert_eq!(&changed.into_compact_bytes().unwrap()[..4], b"SCP1");
    let a_after = reg.context(&a).unwrap();
    assert!(a_after.same_lineage(&a_before));
    assert_eq!(a_after.base_revision.bridge_v1_bytes(), 1u64.to_le_bytes());
    assert_eq!(reg.document(&a).unwrap().text("A").unwrap(), "x");
    same_context(&reg.context(&b).unwrap(), &b_before);
    let b_old_bytes = reg.transfer_chunk(&active_b, 0).unwrap();
    assert_eq!(b_old_bytes, B0);
    reg.finish_output(&active_b).unwrap();

    // Completion of a historical A0 is not permission to adopt r0 as r1.
    assert_eq!(
        reg.adopt_snapshot(&a, &a_old),
        Err(ExchangeError::StaleCapture)
    );
    same_context(&reg.context(&a).unwrap(), &a_after);
    let (a_now, a_now_bytes) = capture(&mut reg, &a, 1, 1, A1);
    assert_eq!(
        reg.adopt_snapshot(&b, &a_now),
        Err(ExchangeError::InvalidTransfer)
    );

    // Fresh same lexical document cannot adopt another actual lineage's capture.
    let c = reg.open_dispatch_known_portable(S0).unwrap();
    assert_eq!(reg.live_count(), 3);
    let c_before = reg.context(&c).unwrap();
    assert_eq!(c_before.document_id, a_after.document_id);
    assert!(!c_before.same_lineage(&a_after));
    assert_eq!(
        reg.adopt_snapshot(&c, &a_now),
        Err(ExchangeError::InvalidTransfer)
    );
    let (c_capture, c_old_bytes) = capture(&mut reg, &c, 3, 0, C0);
    assert_eq!(
        reg.adopt_snapshot(&a, &c_capture),
        Err(ExchangeError::InvalidTransfer)
    );
    let adopted = reg.adopt_snapshot(&a, &a_now).unwrap();
    valid_current_context_bytes(&adopted, 1, 1);
    assert_eq!(
        reg.adopt_snapshot(&a, &a_now),
        Err(ExchangeError::InvalidTransfer)
    );
    same_context(&reg.context(&a).unwrap(), &a_after);
    valid_current_context_bytes(&reg.adopt_snapshot(&c, &c_capture).unwrap(), 3, 0);
    same_context(&reg.context(&c).unwrap(), &c_before);
    valid_current_context_bytes(&reg.adopt_snapshot(&b, &active_b).unwrap(), 2, 0);
    same_context(&reg.context(&b).unwrap(), &b_before);

    // Missing explicit export target, missing actual block, closed key: no
    // new transition, revision, lineage or model. Previous owned copies persist.
    assert!(matches!(
        reg.begin_export(&a, None),
        Err(ExchangeError::MissingTarget)
    ));
    let Err(DispatchHandleError::Dispatch(DispatchError::Core(PublicError::Rejected(d)))) =
        reg.dispatch(&a, &a, MISSING)
    else {
        panic!("actual missing target refusal")
    };
    assert_eq!(
        (d.class(), d.reason(), d.profile(), d.operation_index()),
        (
            "invalid-target",
            "missing-block",
            "core-validation-v1",
            Some(0)
        )
    );
    reg.close(&c).unwrap();
    assert!(matches!(
        reg.begin_snapshot(&c),
        Err(ExchangeError::Handle(HandleError::InvalidHandle))
    ));
    assert!(matches!(
        reg.begin_export(&c, Some(EncodeTarget::v1())),
        Err(ExchangeError::Handle(HandleError::InvalidHandle))
    ));
    let after_portable = export(&mut reg, &a, 1, 1, S1);
    let b_portable = export(&mut reg, &b, 2, 0, N1);
    same_context(&reg.context(&a).unwrap(), &a_after);
    same_context(&reg.context(&b).unwrap(), &b_before);
    assert_eq!(reg.live_count(), 2);
    reg.teardown().unwrap();
    assert_eq!(reg.live_count(), 0);
    assert_eq!(a_old_bytes, A0);
    assert_eq!(a_now_bytes, A1);
    assert_eq!(b_old_bytes, B0);
    assert_eq!(c_old_bytes, C0);
    assert_eq!(initial_portable, S0);
    assert_eq!(after_portable, S1);
    assert_eq!(b_portable, N1);
    println!(
        "actual native independent SPS1 exact A0=218 A1=219 B0=370 C0=218; stale, foreign, replay, sequence, missing target, closed handle typed; codec exact S0=637 S1=638 N1=1190; historical owned data survives teardown"
    );
}
