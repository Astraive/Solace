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

const NESTED_INPUT: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/round-trip-v1/known/nested-input.json");
const BAD_VERSION: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json"
);
const OPAQUE: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-noncanonical-input.json"
);

#[test]
fn actual_preview_never_adopts_and_explicit_accept_uses_exact_retained_bytes() {
    use solace_codec::import_preview::{Coverage, PreviewOutcome, SourceDigestStatus};
    let mut r = HandleRegistry::new();
    let active = r.open_dispatch_known_portable(A).unwrap();
    assert!(matches!(
        r.begin_import(None, NESTED_INPUT.len() as u32),
        Err(ExchangeError::MissingTarget)
    ));
    let incomplete = r
        .begin_import(Some(EncodeTarget::v1()), NESTED_INPUT.len() as u32)
        .unwrap();
    assert_eq!(
        r.preview_import(&incomplete).err(),
        Some(ExchangeError::Incomplete)
    );
    assert_eq!(r.live_count(), 1);
    let canceled = r
        .begin_import(Some(EncodeTarget::v1()), NESTED_INPUT.len() as u32)
        .unwrap();
    assert_eq!(
        r.push_import_chunk(&canceled, 1, NESTED_INPUT),
        Err(ExchangeError::Sequence)
    );
    r.push_import_chunk(&canceled, 0, NESTED_INPUT).unwrap();
    let preview = r.preview_import(&canceled).unwrap();
    assert_eq!(preview.outcome, PreviewOutcome::ValidatedCompatible);
    assert_eq!(preview.coverage, Coverage::Complete);
    assert_eq!(preview.digest_status, SourceDigestStatus::NotComputed);
    assert!(preview.pending_known);
    assert_eq!(preview.source_byte_length, NESTED_INPUT.len());
    assert_eq!(preview.finding_count, 0);
    assert_eq!(r.live_count(), 1);
    r.cancel_transfer(&canceled).unwrap();
    assert!(matches!(
        r.accept_import(&canceled),
        Err(ExchangeError::InvalidTransfer)
    ));
    assert_eq!(
        r.document(&active).unwrap().text("P1").unwrap(),
        "Ae\u{301}🙂Z"
    );
    let chosen = r
        .begin_import(Some(EncodeTarget::v1()), NESTED_INPUT.len() as u32)
        .unwrap();
    r.push_import_chunk(&chosen, 0, NESTED_INPUT).unwrap();
    assert!(r.preview_import(&chosen).unwrap().pending_known);
    let imported = r.accept_import(&chosen).unwrap();
    assert_eq!(r.live_count(), 2);
    assert!(
        !r.context(&active)
            .unwrap()
            .same_lineage(&r.context(&imported).unwrap())
    );
    assert_eq!(
        r.context(&active).unwrap().base_revision.bridge_v1_bytes(),
        [0; 8]
    );
    assert_eq!(
        r.context(&imported)
            .unwrap()
            .base_revision
            .bridge_v1_bytes(),
        [0; 8]
    );
    assert_eq!(r.document(&imported).unwrap().root_id(0).unwrap(), "G2");
    assert_eq!(
        r.document(&imported).unwrap().text("P1").unwrap(),
        "line\n\"\\end"
    );
    let export = r.begin_export(&imported, Some(EncodeTarget::v1())).unwrap();
    assert_eq!(r.transfer_chunk(&export, 0).unwrap(), NESTED);
    r.finish_output(&export).unwrap();
    assert_eq!(
        r.document(&active).unwrap().text("P1").unwrap(),
        "Ae\u{301}🙂Z"
    );
    assert!(matches!(
        r.accept_import(&chosen),
        Err(ExchangeError::InvalidTransfer)
    ));
    r.teardown().unwrap();
}

#[test]
fn actual_unsupported_and_opaque_native_preview_stay_inert_with_distinct_disposition() {
    use solace_codec::{
        decode_error::DecodeError,
        import_preview::{Coverage, PreviewOutcome},
    };
    let mut r = HandleRegistry::new();
    let active = r.open_dispatch_known_portable(A).unwrap();
    for (source, expected) in [
        (BAD_VERSION, PreviewOutcome::RejectedUnsupported),
        (OPAQUE, PreviewOutcome::InspectionOnlyPreserved),
    ] {
        let t = r
            .begin_import(Some(EncodeTarget::v1()), source.len() as u32)
            .unwrap();
        r.push_import_chunk(&t, 0, source).unwrap();
        let p = r.preview_import(&t).unwrap();
        assert_eq!(p.outcome, expected);
        assert!(!p.pending_known);
        match expected {
            PreviewOutcome::RejectedUnsupported => {
                let Some(DecodeError::Rejected(d)) = p.diagnostic else {
                    panic!("actual codec rejection")
                };
                assert_eq!(d.reason(), "unsupported-format-version");
            }
            PreviewOutcome::InspectionOnlyPreserved => {
                assert_eq!(p.coverage, Coverage::Complete);
                assert_eq!(p.finding_count, 3);
                assert_eq!(p.diagnostic, None);
                assert_ne!(p.identity.unwrap().optional_features, 0);
            }
            _ => unreachable!(),
        }
        assert!(matches!(
            r.accept_import(&t),
            Err(ExchangeError::InvalidTransfer)
        ));
        assert_eq!(r.live_count(), 1);
        assert_eq!(
            r.context(&active).unwrap().base_revision.bridge_v1_bytes(),
            [0; 8]
        );
    }
    assert!(matches!(
        r.begin_import(Some(EncodeTarget::v1()), 134_217_729),
        Err(ExchangeError::BulkLimit)
    ));
    let malformed = r
        .begin_import(Some(EncodeTarget::v1()), NESTED.len() as u32)
        .unwrap();
    assert_eq!(
        r.push_import_chunk(&malformed, 0, &NESTED[..NESTED.len() - 1]),
        Err(ExchangeError::ChunkExtent)
    );
    assert!(matches!(
        r.preview_import(&malformed),
        Err(ExchangeError::InvalidTransfer)
    ));
    assert_eq!(
        r.document(&active).unwrap().text("P1").unwrap(),
        "Ae\u{301}🙂Z"
    );
    r.teardown().unwrap();
}

#[test]
fn actual_full_handle_capacity_refusal_releases_pending_import() {
    use solace_wasm::handles::HandleError;
    let mut r = HandleRegistry::new();
    let keys: Vec<_> = (0..16)
        .map(|_| r.open_dispatch_known_portable(A).unwrap())
        .collect();
    let t = r
        .begin_import(Some(EncodeTarget::v1()), NESTED.len() as u32)
        .unwrap();
    r.push_import_chunk(&t, 0, NESTED).unwrap();
    assert!(r.preview_import(&t).unwrap().pending_known);
    assert!(matches!(
        r.accept_import(&t),
        Err(ExchangeError::Handle(HandleError::LiveLimit))
    ));
    assert!(matches!(
        r.accept_import(&t),
        Err(ExchangeError::InvalidTransfer)
    ));
    assert_eq!(r.live_count(), 16);
    r.close(&keys[15]).unwrap();
    assert!(r.begin_snapshot(&keys[0]).is_ok());
    r.teardown().unwrap();
}

#[test]
fn explicit_native_import_target_preserves_finite_feature_limit_precedence() {
    use solace_codec::encode::PortableLimit;
    let mut r = HandleRegistry::new();
    let many = vec!["x"; 257];
    let target = EncodeTarget {
        required_features: &many,
        ..EncodeTarget::v1()
    };
    assert!(matches!(
        r.begin_import(Some(target), 1),
        Err(ExchangeError::Encode(EncodeError::Limit(
            PortableLimit::Features
        )))
    ));
    let oversized = "x".repeat(257);
    let features = [oversized.as_str()];
    let target = EncodeTarget {
        optional_features: &features,
        ..EncodeTarget::v1()
    };
    assert!(matches!(
        r.begin_import(Some(target), 1),
        Err(ExchangeError::Encode(EncodeError::Limit(
            PortableLimit::IdentityBytes
        )))
    ));
    assert_eq!(r.live_count(), 0);
}

#[test]
fn actual_over_chunk_cap_is_distinct_from_wrong_exact_extent() {
    let mut r = HandleRegistry::new();
    let t = r.begin_import(Some(EncodeTarget::v1()), 1_048_577).unwrap();
    let source = vec![b'a'; 1_048_577];
    assert_eq!(
        r.push_import_chunk(&t, 0, &source),
        Err(ExchangeError::ChunkLimit)
    );
    assert!(matches!(
        r.preview_import(&t),
        Err(ExchangeError::InvalidTransfer)
    ));
    let t = r.begin_import(Some(EncodeTarget::v1()), 2).unwrap();
    assert_eq!(
        r.push_import_chunk(&t, 0, b"a"),
        Err(ExchangeError::ChunkExtent)
    );
    assert_eq!(r.live_count(), 0);
}
