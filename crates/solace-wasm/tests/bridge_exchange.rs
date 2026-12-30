use solace_codec::encode::{EncodeError, EncodeTarget};
use solace_wasm::{
    bridge_exchange::{ExchangeError, TransferKind},
    handles::{DispatchHandleError, HandleRegistry},
};

const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/a.json");
const MIX: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/mixed-command.bin");
const NESTED: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/round-trip-v1/known/nested-canonical.json");

#[test]
fn actual_snapshot_transfer_is_sequential_owned_bounded_and_busy_only_on_origin() {
    let mut r = HandleRegistry::new();
    let a = r.open_dispatch_known_portable(A).unwrap();
    let b = r.open_dispatch_known_portable(A).unwrap();
    let mut other = HandleRegistry::new();
    let foreign = other.open_dispatch_known_portable(A).unwrap();
    let foreign_token = other.begin_snapshot(&foreign).unwrap();
    let capture = r.begin_snapshot(&a).unwrap();
    let info = r.transfer_info(&capture).unwrap();
    assert_eq!(info.kind, TransferKind::Snapshot);
    assert_eq!(info.total, 252);
    assert_eq!(info.stamp, Some(1));
    assert_eq!(
        info.context.unwrap().base_revision.bridge_v1_bytes(),
        [0; 8]
    );
    assert!(matches!(r.begin_snapshot(&b), Err(ExchangeError::Busy)));
    assert_eq!(
        r.transfer_chunk(&foreign_token, 0),
        Err(ExchangeError::InvalidTransfer)
    );
    assert_eq!(r.transfer_chunk(&capture, 1), Err(ExchangeError::Sequence));
    assert!(matches!(
        r.dispatch(&a, &a, MIX),
        Err(DispatchHandleError::TransferBusy)
    ));
    let mut other_command = MIX.to_vec();
    other_command[12..20].copy_from_slice(&2u64.to_le_bytes());
    assert!(r.dispatch(&b, &b, &other_command).is_ok());
    assert_eq!(
        r.context(&b).unwrap().base_revision.bridge_v1_bytes(),
        1u64.to_le_bytes()
    );
    let chunk = r.transfer_chunk(&capture, 0).unwrap();
    assert_eq!(chunk.len(), 252);
    assert_eq!(&chunk[..4], b"SPS1");
    assert_eq!(r.transfer_chunk(&capture, 1), Err(ExchangeError::Sequence));
    r.finish_output(&capture).unwrap();
    assert_eq!(
        r.transfer_chunk(&capture, 0),
        Err(ExchangeError::InvalidTransfer)
    );
    assert_eq!(
        &r.adopt_snapshot(&a, &capture).unwrap()[..6],
        b"SDA1\x01\x02"
    );
    assert_eq!(
        r.adopt_snapshot(&a, &capture),
        Err(ExchangeError::InvalidTransfer)
    );
    let stale = r.begin_snapshot(&a).unwrap();
    let old = r.transfer_chunk(&stale, 0).unwrap();
    r.finish_output(&stale).unwrap();
    r.dispatch(&a, &a, MIX).unwrap();
    assert_eq!(
        r.adopt_snapshot(&a, &stale),
        Err(ExchangeError::StaleCapture)
    );
    assert_eq!(old, chunk);
    let close_capture = r.begin_snapshot(&a).unwrap();
    r.close(&a).unwrap();
    assert_eq!(
        r.transfer_chunk(&close_capture, 0),
        Err(ExchangeError::InvalidTransfer)
    );
    assert_eq!(chunk.len(), 252);
    assert_eq!(r.live_count(), 1);
    r.close(&b).unwrap();
    other.close(&foreign).unwrap();
}

#[test]
fn actual_canonical_export_is_not_a_projection_or_implicit_target() {
    let mut r = HandleRegistry::new();
    let key = r.open_dispatch_known_portable(NESTED).unwrap();
    assert!(matches!(
        r.begin_export(&key, None),
        Err(ExchangeError::MissingTarget)
    ));
    let wrong = EncodeTarget {
        format_version: 2,
        ..EncodeTarget::v1()
    };
    assert!(matches!(
        r.begin_export(&key, Some(wrong)),
        Err(ExchangeError::Encode(EncodeError::UnsupportedFormatVersion))
    ));
    let incomplete = r.begin_export(&key, Some(EncodeTarget::v1())).unwrap();
    assert_eq!(r.finish_output(&incomplete), Err(ExchangeError::Incomplete));
    assert_eq!(
        r.transfer_chunk(&incomplete, 0),
        Err(ExchangeError::InvalidTransfer)
    );
    let token = r.begin_export(&key, Some(EncodeTarget::v1())).unwrap();
    let info = r.transfer_info(&token).unwrap();
    assert_eq!(info.kind, TransferKind::PortableExport);
    assert_eq!(info.total as usize, NESTED.len());
    let bytes = r.transfer_chunk(&token, 0).unwrap();
    r.finish_output(&token).unwrap();
    assert_eq!(bytes, NESTED);
    assert_eq!(
        r.adopt_snapshot(&key, &token),
        Err(ExchangeError::InvalidTransfer)
    );
    assert_eq!(
        r.context(&key).unwrap().base_revision.bridge_v1_bytes(),
        [0; 8]
    );
    let abort = r.begin_snapshot(&key).unwrap();
    r.cancel_transfer(&abort).unwrap();
    assert_eq!(
        r.transfer_chunk(&abort, 0),
        Err(ExchangeError::InvalidTransfer)
    );
    r.teardown().unwrap();
    assert_eq!(r.live_count(), 0);
}
