//! Actual native owner-call probe verification. No emulated browser or
//! timing threshold; numeric recording calibration is separate from runtime.
#![cfg(all(feature = "boundary-cost-verification", not(target_arch = "wasm32")))]
use solace_wasm::{
    boundary_cost::{Tag, clock_ms, drain, measure},
    handles::HandleRegistry,
};

#[test]
fn actual_owner_calls_record_exact_bounded_order_and_drain_once() {
    assert_eq!(drain().unwrap(), [1.0, 0.0, 0.0]);
    let start = clock_ms();
    let registry = measure(Tag::RegistryNew, HandleRegistry::new);
    measure(Tag::CheckOpen, || registry.check_dispatch_open()).unwrap();
    assert_eq!(measure(Tag::LiveCount, || registry.live_count()), 0);
    let end = clock_ms();
    let raw = drain().unwrap();
    assert_eq!(&raw[..3], &[1.0, 0.0, 3.0]);
    let mut previous = start;
    for (row, tag) in
        raw[3..]
            .as_chunks::<3>()
            .0
            .iter()
            .zip([Tag::RegistryNew, Tag::CheckOpen, Tag::LiveCount])
    {
        assert_eq!(row[0], f64::from(tag as u8));
        assert!(row[1].is_finite() && row[2].is_finite());
        assert!(previous <= row[1] && row[1] <= row[2] && row[2] <= end);
        previous = row[2];
    }
    assert_eq!(drain().unwrap(), [1.0, 0.0, 0.0]);
}

#[test]
fn bounded_capture_reports_overflow_not_false_success() {
    let registry = HandleRegistry::new();
    for _ in 0..129 {
        assert_eq!(measure(Tag::LiveCount, || registry.live_count()), 0);
    }
    let raw = drain().unwrap();
    assert_eq!(&raw[..3], &[1.0, 1.0, 128.0]);
    assert_eq!(raw.len(), 3 + 128 * 3);
    assert_eq!(drain().unwrap(), [1.0, 0.0, 0.0]);
}
