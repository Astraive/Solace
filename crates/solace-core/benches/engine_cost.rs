//! CORE028 release-profile native process benchmark. One reset sample per
//! invocation. Fixture admission/correctness and explicit snapshot capture
//! are outside the native transaction timer.
extern crate solace_core as engine;
#[path = "engine_cost/fixture.rs"]
mod fixture;
use engine::{
    transactions::{TransactionOutcome, TransactionSession},
    undo::HistoryIntent,
};
use fixture::{Arm, Fixture, FullCopy, Scenario};
use std::{hint::black_box, time::Instant};

fn kib(field: &str) -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let mut parts = status
        .lines()
        .find(|line| line.starts_with(field))?
        .split_whitespace();
    parts.next()?;
    let value = parts.next()?.parse().ok()?;
    (parts.next()? == "kB").then_some(value)
}
fn optional(v: Option<u64>) -> String {
    v.map_or_else(|| "NA".into(), |n| n.to_string())
}
struct Sample {
    tx_ns: u128,
    copy_ns: u128,
    snapshot_ns: u128,
    rss_before: Option<u64>,
    rss_after: Option<u64>,
    hwm: Option<u64>,
    records: usize,
    affected: usize,
    changed_blocks: usize,
    supplied: usize,
    adjustments: usize,
    handoff_charge: usize,
    history_charge: usize,
    extra_blocks: usize,
    extra_text: usize,
    extra_root_refs: usize,
}
fn trial(fixture: &Fixture, scenario: Scenario, arm: Arm, measure: bool) -> Sample {
    let initial = fixture.admit();
    fixture.verify(&initial, initial.revision());
    let expected = fixture.expected_after(scenario);
    let mut s = TransactionSession::new(initial.clone());
    let base = s.context();
    let (batch, selection) = fixture.make_batch(&s, scenario);
    let rss_before = if measure { kib("VmRSS:") } else { None };
    let started = Instant::now();
    let output = s
        .apply_with_history(batch, selection, HistoryIntent::Command)
        .expect("actual transaction");
    let tx_ns = started.elapsed().as_nanos();
    let TransactionOutcome::Changed(event) = output.transaction() else {
        panic!("expected exact actual Changed");
    };
    // Separate explicit extra full-copy control; never incorporate it in
    // the actual driver timer and never count it as compact emitted bytes.
    let copy_started = Instant::now();
    let extra = if arm == Arm::FullCopy {
        Some(FullCopy::take(&s.snapshot()))
    } else {
        None
    };
    black_box(&extra);
    let copy_ns = if extra.is_some() {
        copy_started.elapsed().as_nanos()
    } else {
        0
    };
    let rss_after = if measure { kib("VmRSS:") } else { None };
    let hwm = if measure { kib("VmHWM:") } else { None };
    // Actual explicit CORE025 snapshot read on its own timer. Full model
    // verification below is intentionally untimed.
    let snapshot_started = Instant::now();
    let read = s.revisioned_snapshot();
    black_box(&read);
    let snapshot_ns = snapshot_started.elapsed().as_nanos();
    assert_eq!(read.revision(), base.base_revision.checked_next().unwrap());
    assert!(read.context().same_lineage(&base));
    assert!(std::sync::Arc::ptr_eq(read.view(), &s.snapshot()));
    expected.verify(read.view(), event.revision());
    fixture.verify(&initial, base.base_revision);
    if let Some(extra) = &extra {
        expected.verify_blocks(&extra.roots, &extra.blocks);
    }
    assert_eq!(output.selection().context().base_revision, event.revision());
    assert!(output.selection().context().same_lineage(&base));
    fixture.verify_selection(scenario, output.selection().mapping());
    let (records, affected, supplied, adjustments) = fixture.verify_changes(scenario, event, &base);
    let changed_blocks = fixture::observed_changed_blocks(&initial, read.view());
    assert_eq!(
        changed_blocks, affected,
        "actual changed model rows vs compact affected IDs for these traces"
    );
    let history = s.history_summary();
    assert_eq!((history.undo_groups, history.redo_groups), (1, 0));
    assert_eq!(history.barrier, None);
    assert!(history.logical_bytes > 0);
    let handoff_charge = event
        .handoff_charge()
        .expect("actual bounded metadata charge");
    assert_eq!(s.history_handoffs().byte_charge(), handoff_charge);
    assert_eq!(s.outbound_handoffs().byte_charge(), handoff_charge);
    assert!(std::sync::Arc::ptr_eq(
        s.history_handoffs().entries().front().unwrap(),
        event
    ));
    assert!(std::sync::Arc::ptr_eq(
        s.outbound_handoffs().entries().front().unwrap(),
        event
    ));
    assert_eq!(s.outbound_handoffs().gap(), None);
    let (extra_blocks, extra_text, extra_root_refs) =
        extra.as_ref().map(FullCopy::payload).unwrap_or((0, 0, 0));
    Sample {
        tx_ns,
        copy_ns,
        snapshot_ns,
        rss_before,
        rss_after,
        hwm,
        records,
        affected,
        changed_blocks,
        supplied,
        adjustments,
        handoff_charge,
        history_charge: history.logical_bytes,
        extra_blocks,
        extra_text,
        extra_root_refs,
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    // Cargo's ordinary all-target checks may supply just --bench; this
    // harness performs declared trials only, never implicit benchmark runs.
    if args.is_empty() || args == ["--bench"] {
        println!("engine_cost: specify SIZE SCENARIO ARM cold|warm");
        return;
    }
    assert_eq!(args.len(), 4, "SIZE SCENARIO ARM cold|warm");
    let n: usize = args[0].parse().unwrap();
    let scenario = Scenario::parse(&args[1]).expect("declared scenario");
    let arm = Arm::parse(&args[2]).expect("declared arm");
    assert!(matches!(args[3].as_str(), "cold" | "warm"));
    let f = Fixture::new(n);
    if args[3] == "warm" {
        black_box(trial(&f, scenario, arm, false));
    } // one identical disposable reset
    let a = trial(&f, scenario, arm, true);
    // Only a verified sample emits Pass. A failure/nonzero child remains
    // in the outer driver's raw scheduled record, excluded from percentiles.
    println!(
        "{n}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tPass",
        scenario.label(),
        arm.label(),
        args[3],
        a.tx_ns,
        a.copy_ns,
        a.snapshot_ns,
        optional(a.rss_before),
        optional(a.rss_after),
        optional(a.hwm),
        a.records,
        a.affected,
        a.changed_blocks,
        a.supplied,
        a.adjustments,
        a.handoff_charge,
        a.history_charge,
        a.extra_blocks,
        a.extra_text,
        a.extra_root_refs
    );
}
