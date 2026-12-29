//! Native actual projected handle/lifetime and control-response witness.
//! No generated browser artifact or compact patch/capture claim.
use solace_core::{Revision, public_errors::PublicError, transactions::TransactionOutcome};
use solace_wasm::{
    build_and_load::BootstrapError,
    dispatch::DispatchError,
    handles::{DispatchHandleError, HandleError, HandleRegistry},
};
const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/a.json");
const B: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/b.json");
const MIX: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/mixed-command.bin");
const LATE: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/late-invalid-command.bin");
const NO_CHANGE: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/no-change-command.bin");
const OPAQUE: &[u8] = include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/original.json");
fn take<'a>(source: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (a, b) = source.split_at(n);
    *source = b;
    a
}
fn token<'a>(source: &mut &'a [u8]) -> &'a str {
    let n = u16::from_le_bytes(take(source, 2).try_into().unwrap()) as usize;
    std::str::from_utf8(take(source, n)).unwrap()
}
fn control(bytes: &[u8], tag: u8, stamp: u64, base: u64, next: u64) {
    assert!(bytes.len() <= 4096);
    let mut body = bytes;
    assert_eq!(take(&mut body, 4), b"SDA1");
    assert_eq!(take(&mut body, 1), [1]);
    assert_eq!(take(&mut body, 1), [tag]);
    assert_eq!(
        u16::from_le_bytes(take(&mut body, 2).try_into().unwrap()) as usize,
        bytes.len()
    );
    assert_eq!(
        u64::from_le_bytes(take(&mut body, 8).try_into().unwrap()),
        stamp
    );
    assert_eq!(token(&mut body), "qa-wasm-dispatch-v1");
    assert_eq!(token(&mut body), "solace.review-core");
    assert_eq!(
        u32::from_le_bytes(take(&mut body, 4).try_into().unwrap()),
        1
    );
    assert_eq!(token(&mut body), "core-validation-v1");
    assert_eq!(token(&mut body), "uax29-17.0.0-default-egc");
    assert_eq!(
        u64::from_le_bytes(take(&mut body, 8).try_into().unwrap()),
        base
    );
    assert_eq!(
        u64::from_le_bytes(take(&mut body, 8).try_into().unwrap()),
        next
    );
    assert!(body.is_empty());
}
#[test]
fn projected_handles_actual_scope_commit_and_control() {
    let mut r = HandleRegistry::new();
    let a = r.open_dispatch_known_portable(A).unwrap();
    let b = r.open_dispatch_known_portable(B).unwrap();
    assert_eq!(r.live_count(), 2);
    let ca = r.dispatch_context(&a).unwrap();
    let cb = r.dispatch_context(&b).unwrap();
    assert_eq!((ca.stamp(), cb.stamp()), (1, 2));
    assert!(!ca.context().same_lineage(cb.context()));
    control(&r.context_control(&a).unwrap(), 2, 1, 0, 0);
    let mut foreign = MIX.to_vec();
    foreign[12..20].copy_from_slice(&2u64.to_le_bytes());
    let Err(DispatchHandleError::Dispatch(DispatchError::Core(PublicError::Rejected(d)))) =
        r.dispatch(&a, &b, &foreign)
    else {
        panic!("actual foreign lineage rejection")
    };
    assert_eq!(
        (d.class(), d.reason(), d.operation_index()),
        ("invalid-target", "wrong-document", None)
    );
    assert_eq!(r.context(&a).unwrap().base_revision, Revision::initial());
    let receipt = r.dispatch(&a, &a, MIX).unwrap();
    assert!(matches!(
        receipt.outcome().transaction(),
        TransactionOutcome::Changed(_)
    ));
    control(&receipt.into_control_bytes().unwrap(), 1, 1, 0, 1);
    assert_eq!(r.document(&a).unwrap().text("P1").unwrap(), "Ae\u{301}🙂!");
    assert_eq!(r.document(&b).unwrap().text("P1").unwrap(), "sun");
    assert_eq!(r.context(&b).unwrap().base_revision, Revision::initial());
    let Err(DispatchHandleError::Dispatch(DispatchError::Core(PublicError::Rejected(d)))) =
        r.dispatch(&a, &a, LATE)
    else {
        panic!("actual late rollback")
    };
    assert_eq!(
        (d.class(), d.reason(), d.operation_index()),
        ("invalid-range", "not-scalar-boundary", Some(1))
    );
    control(
        &r.dispatch(&a, &a, NO_CHANGE)
            .unwrap()
            .into_control_bytes()
            .unwrap(),
        0,
        1,
        1,
        1,
    );
    control(&r.context_control(&a).unwrap(), 2, 1, 1, 1);
    r.close(&a).unwrap();
    assert_eq!(r.live_count(), 1);
    assert!(matches!(
        r.dispatch(&a, &b, b"{"),
        Err(DispatchHandleError::Handle(HandleError::InvalidHandle))
    ));
    assert!(matches!(
        r.dispatch(&b, &a, b"{"),
        Err(DispatchHandleError::Handle(HandleError::InvalidHandle))
    ));
    let c = r.open_dispatch_known_portable(A).unwrap();
    assert_eq!(r.dispatch_context(&c).unwrap().stamp(), 3);
    assert_eq!(r.document(&b).unwrap().text("P1").unwrap(), "sun");
    r.teardown().unwrap();
    assert_eq!(r.live_count(), 0);
}
#[test]
fn failed_open_read_only_and_foreign_registry_do_not_publish_dispatch_authority() {
    let mut r = HandleRegistry::new();
    let mut other = HandleRegistry::new();
    let old = r.open_known_portable(A).unwrap();
    assert!(matches!(
        r.dispatch(&old, &old, MIX),
        Err(DispatchHandleError::Handle(HandleError::InvalidHandle))
    ));
    assert!(matches!(
        r.open_dispatch_known_portable(OPAQUE),
        Err(DispatchHandleError::Handle(HandleError::Open(
            BootstrapError::InspectionOnly
        )))
    ));
    assert!(matches!(
        r.open_dispatch_known_portable(b"{"),
        Err(DispatchHandleError::Handle(HandleError::Open(
            BootstrapError::PortableRejected(_)
        )))
    ));
    assert_eq!(r.live_count(), 1);
    let a = r.open_dispatch_known_portable(A).unwrap();
    let foreign = other.open_dispatch_known_portable(B).unwrap();
    assert_eq!(r.dispatch_context(&a).unwrap().stamp(), 1);
    assert!(matches!(
        r.dispatch(&a, &foreign, b"{"),
        Err(DispatchHandleError::Handle(HandleError::InvalidHandle))
    ));
    assert!(matches!(
        r.dispatch(&foreign, &a, b"{"),
        Err(DispatchHandleError::Handle(HandleError::InvalidHandle))
    ));
    assert_eq!(
        r.document(&old).unwrap().text("P1").unwrap(),
        "Ae\u{301}🙂Z"
    );
    assert_eq!(other.document(&foreign).unwrap().text("P1").unwrap(), "sun");
    assert_eq!(r.live_count(), 2);
    assert_eq!(other.live_count(), 1);
}
