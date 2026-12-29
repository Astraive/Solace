//! Thread-local, test-only copy/effect observation. It instruments actual
//! Block clone calls and stage root copy. No global allocator, input-derived
//! hardcoded clone count, timing claim, or release/runtime exposure.
use super::{CompactSummary, Supplement, TracePhase};
use crate::{
    model::Block,
    transactions::{AppliedOperation, OperationEffect},
};
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, Default)]
struct BlockCopies {
    records: usize,
    text_bytes: usize,
    mark_runs: usize,
}
#[derive(Default)]
struct Trace {
    stage: BlockCopies,
    emitter: BlockCopies,
    history_capture: BlockCopies,
    history_replay: BlockCopies,
    other: BlockCopies,
    stage_models: usize,
    stage_root_refs: usize,
    join_owned_text_bytes: usize,
    emitted_records: usize,
    affected_ids: usize,
    emitted_supplied_text_bytes: usize,
    emitted_adjustment_runs: usize,
    recovery_snapshot_reads: usize,
}
thread_local! {
    static ACTIVE:RefCell<Option<Trace>>=const{RefCell::new(None)};
    static PHASE:Cell<Option<TracePhase>>=const{Cell::new(None)};
}
fn observe(f: impl FnOnce(&mut Trace)) {
    ACTIVE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            f(trace)
        }
    });
}
pub(super) fn phase<T>(new: TracePhase, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<TracePhase>);
    impl Drop for Restore {
        fn drop(&mut self) {
            PHASE.with(|p| p.set(self.0));
        }
    }
    let _restore = Restore(PHASE.with(|p| p.replace(Some(new))));
    f()
}
pub(crate) fn block_cloned(block: &Block) {
    let phase = PHASE.with(Cell::get);
    observe(|trace| {
        let copies = match phase {
            Some(TracePhase::Stage) => &mut trace.stage,
            Some(TracePhase::Emitter) => &mut trace.emitter,
            Some(TracePhase::HistoryCapture) => &mut trace.history_capture,
            Some(TracePhase::HistoryReplay) => &mut trace.history_replay,
            None => &mut trace.other,
        };
        copies.records += 1;
        if let Some(text) = block.rich_text() {
            copies.text_bytes += text.text().len();
            copies.mark_runs += text.runs().len();
        }
    });
}
pub(crate) fn recovery_snapshot_read() {
    observe(|trace| trace.recovery_snapshot_reads += 1);
}
pub(crate) fn stage_model_copied(actual_root_refs: usize) {
    observe(|trace| {
        trace.stage_models += 1;
        trace.stage_root_refs += actual_root_refs;
    });
}
pub(super) fn join_owned_text(bytes: usize) {
    observe(|trace| trace.join_owned_text_bytes += bytes);
}
pub(super) fn accepted_projection(effects: &[AppliedOperation], summary: &CompactSummary) {
    observe(|trace| {
        trace.emitted_records += effects.len();
        trace.affected_ids += summary.affected.len();
        for effect in effects {
            if let OperationEffect::TextSplice { inserted_text, .. } = &effect.effect {
                trace.emitted_supplied_text_bytes += inserted_text.len();
            }
            let count = match &effect.supplement {
                Supplement::None | Supplement::Inserted(_) => 0,
                Supplement::Text(adjustments) => adjustments.iter().map(|a| a.runs.len()).sum(),
                Supplement::Mark(adjustment) => adjustment.runs.len(),
                Supplement::Split(p) => p.first_adjustments.iter().map(|a| a.runs.len()).sum(),
                Supplement::Join(p) => p.mark_adjustments.iter().map(|a| a.runs.len()).sum(),
            };
            trace.emitted_adjustment_runs += count;
        }
    });
}
fn capture<T>(f: impl FnOnce() -> T) -> (T, Trace) {
    struct Cleanup;
    impl Drop for Cleanup {
        fn drop(&mut self) {
            ACTIVE.with(|a| {
                a.borrow_mut().take();
            });
        }
    }
    ACTIVE.with(|a| {
        assert!(a.borrow().is_none());
        *a.borrow_mut() = Some(Trace::default());
    });
    let _guard = Cleanup;
    let result = f();
    let trace = ACTIVE.with(|a| a.borrow_mut().take().unwrap());
    (result, trace)
}

#[test]
fn actual_qa006_matched_one_block_compact_payload_and_copy_witness() {
    use crate::{
        Revision,
        block_schema::{
            CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaDefinition, SchemaRegistry,
        },
        block_store::Parent,
        change_sets::ChangeRecord,
        model::{BlockId, BlockProperties, BlockType, DocumentId},
        rich_text::RichText,
        selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
        text_offsets::{Affinity, OffsetUnit, TextOffset},
        transactions::{Operation, TransactionBatch, TransactionOutcome, TransactionSession},
    };
    fn fixture_id(i: usize) -> BlockId {
        BlockId::new(&format!("p{i:06}")).unwrap()
    }
    fn fixture_text(i: usize) -> String {
        format!("Entry {i:06} seed 20261228")
    }
    let mut measured = vec![];
    for n in [1_000, 50_000] {
        // Exact QA006 deterministic known plain recipe, actual native model
        // admission; no codec or full target runtime assertion.
        let definition = SchemaDefinition::review_core();
        let identity = definition.identity.clone();
        let registry = SchemaRegistry::new(vec![definition]).unwrap();
        let schema = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
        let roots: Vec<_> = (0..n).map(fixture_id).collect();
        let blocks = roots
            .iter()
            .enumerate()
            .map(|(i, id)| SchemaBlockInput {
                id: id.clone(),
                block_type: "paragraph".into(),
                properties: vec![],
                child_ids: vec![],
                text: Some(RichText::try_new(fixture_text(i), vec![]).unwrap()),
            })
            .collect();
        let snapshot = schema
            .admit_document(
                DocumentId::new(&format!("fixture-{n:05}")).unwrap(),
                Revision::initial().checked_next().unwrap(),
                roots,
                blocks,
            )
            .unwrap()
            .snapshot();
        let mut s = TransactionSession::new(snapshot);
        let old = s.snapshot();
        let base = s.context();
        let target = fixture_id(n / 2);
        let request = SelectionRequest::Caret(AnchorRequest::new(
            base.clone(),
            target.clone(),
            TextOffset::new(OffsetUnit::Utf8Byte, 26),
            Affinity::After,
        ));
        let (result, trace) = capture(|| {
            s.apply_with_selection(
                TransactionBatch {
                    context: base.clone(),
                    operations: vec![Operation::ReplaceText {
                        target: target.clone(),
                        start_byte: 26,
                        end_byte: 26,
                        text: "!".into(),
                    }],
                },
                request,
            )
            .unwrap()
        });
        let TransactionOutcome::Changed(event) = result.transaction() else {
            panic!("expected actual Changed")
        };
        let c = event.change_set().unwrap();
        let records: Vec<_> = c.records().collect();
        let [
            ChangeRecord::TextSplice {
                id,
                start_byte: 26,
                end_byte: 26,
                inserted_text: "!",
                mark_adjustments,
            },
        ] = records.as_slice()
        else {
            panic!("not one exact localized compact splice")
        };
        assert_eq!(*id, &target);
        assert!(mark_adjustments.is_empty());
        assert_eq!(c.affected_block_ids(), std::slice::from_ref(&target));
        assert!(!c.root_list_changed());
        assert_eq!(c.check_continuity(&base), Ok(()));
        let SelectionMapping::MappedCaret(caret) = result.selection().mapping() else {
            panic!("actual mapped caret missing")
        };
        assert_eq!(caret.block_id(), &target);
        assert_eq!(caret.byte_offset(), 27);
        assert_eq!(caret.affinity(), Affinity::After);
        assert_eq!(result.selection().context().base_revision, c.revision());
        let after = s.snapshot();
        assert_eq!(old.model().root_child_ids(), after.model().root_child_ids());
        assert_eq!(after.blocks().len(), n);
        for (i, (before, after_block)) in old.blocks().iter().zip(after.blocks()).enumerate() {
            assert_eq!(before.id(), &fixture_id(i));
            assert_eq!(before.id(), after_block.id());
            assert_eq!(before.block_type(), BlockType::Paragraph);
            assert_eq!(before.block_type(), after_block.block_type());
            assert_eq!(before.properties(), BlockProperties::Empty);
            assert_eq!(before.properties(), after_block.properties());
            assert!(before.child_ids().is_empty() && after_block.child_ids().is_empty());
            assert!(
                before.rich_text().unwrap().runs().is_empty()
                    && after_block.rich_text().unwrap().runs().is_empty()
            );
            assert_eq!(before.text(), Some(fixture_text(i).as_str()));
            let expected = if i == n / 2 {
                format!("{}!", fixture_text(i))
            } else {
                fixture_text(i)
            };
            assert_eq!(after_block.text(), Some(expected.as_str()));
            assert_eq!(after.model().parent_of(after_block.id()), Ok(&Parent::Root));
        }
        // Clone-hook counts reflect actual copy calls (stage grows with n),
        // not a claimed zero-copy engine. Emitter copies stay zero for
        // this local splice; actual history captures one touched before
        // image plus after image independently (26 + 27 exact bytes).
        // No hidden other copies or replay work occur on this ordinary edit.
        assert_eq!(trace.stage_models, 1);
        assert_eq!(trace.stage_root_refs, n);
        assert_eq!(trace.stage.records, n);
        assert_eq!(trace.stage.text_bytes, n * 26);
        assert_eq!(trace.stage.mark_runs, 0);
        assert_eq!(trace.emitter.records, 0);
        assert_eq!(trace.history_capture.records, 2);
        assert_eq!(trace.history_capture.text_bytes, 53);
        assert_eq!(trace.history_capture.mark_runs, 0);
        assert_eq!(trace.history_replay.records, 0);
        assert_eq!(trace.other.records, 0);
        assert_eq!(trace.join_owned_text_bytes, 0);
        assert_eq!(trace.emitted_records, 1);
        assert_eq!(trace.affected_ids, 1);
        assert_eq!(trace.emitted_supplied_text_bytes, 1);
        assert_eq!(trace.emitted_adjustment_runs, 0);
        measured.push((
            records.len(),
            id.as_str().len(),
            trace.emitted_supplied_text_bytes,
            event.handoff_charge().unwrap(),
        ));
        eprintln!(
            "actual {n}-block copy witness: staged model copies={} blocks={} root refs={} staged text bytes={} emitter blocks={} history capture blocks={} history capture text bytes={} history replay blocks={} other blocks={} emitted records={} inserted UTF-8 bytes={}",
            trace.stage_models,
            trace.stage.records,
            trace.stage_root_refs,
            trace.stage.text_bytes,
            trace.emitter.records,
            trace.history_capture.records,
            trace.history_capture.text_bytes,
            trace.history_replay.records,
            trace.other.records,
            trace.emitted_records,
            trace.emitted_supplied_text_bytes
        );
    }
    assert_eq!(measured[0], measured[1]);
    assert_eq!((measured[0].0, measured[0].1, measured[0].2), (1, 7, 1));
    eprintln!("actual matched compact shape + retained logical charge: {measured:?}");
}

#[test]
fn explicit_recovery_capture_is_distinct_from_ordinary_borrowed_delta_read() {
    use crate::{
        Revision,
        block_schema::{
            CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaDefinition, SchemaRegistry,
        },
        model::{BlockId, DocumentId},
        rich_text::RichText,
        transactions::{Operation, TransactionBatch, TransactionOutcome, TransactionSession},
    };
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let schema = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    let id = BlockId::new("p").unwrap();
    let initial = schema
        .admit_document(
            DocumentId::new("recovery-calibration").unwrap(),
            Revision::initial(),
            vec![id.clone()],
            vec![SchemaBlockInput {
                id: id.clone(),
                block_type: "paragraph".into(),
                properties: vec![],
                child_ids: vec![],
                text: Some(RichText::try_new("ink".into(), vec![]).unwrap()),
            }],
        )
        .unwrap()
        .snapshot();
    let mut s = TransactionSession::new(initial);
    let original = s.context();
    let TransactionOutcome::Changed(event) = s
        .apply(TransactionBatch {
            context: original.clone(),
            operations: vec![Operation::ReplaceText {
                target: id,
                start_byte: 3,
                end_byte: 3,
                text: "!".into(),
            }],
        })
        .unwrap()
    else {
        panic!("expected accepted edit");
    };
    let (captured, explicit) = capture(|| s.revisioned_snapshot());
    assert_eq!(captured.revision(), event.revision());
    assert_eq!(explicit.recovery_snapshot_reads, 1);
    let (records, ordinary) = capture(|| {
        let delta = event.change_set().unwrap();
        assert_eq!(delta.check_continuity(&original), Ok(()));
        delta.records().count()
    });
    assert_eq!(records, 1);
    assert_eq!(ordinary.recovery_snapshot_reads, 0);
    for trace in [explicit, ordinary] {
        assert_eq!(trace.stage_models, 0);
        assert_eq!(trace.stage.records, 0);
        assert_eq!(trace.emitter.records, 0);
        assert_eq!(trace.history_capture.records, 0);
        assert_eq!(trace.history_replay.records, 0);
        assert_eq!(trace.other.records, 0);
    }
}

// CORE028: share the exact rich benchmark fixture/command definitions
// with an independent, test-only observation of actual Block::clone sites.
// This is never part of the uninstrumented release timing binary.
use crate as engine;
#[path = "../../benches/engine_cost/fixture.rs"]
mod engine_cost_fixture;

#[test]
fn actual_core028_rich_copy_and_compact_controls() {
    use crate::{
        transactions::{TransactionOutcome, TransactionSession},
        undo::HistoryIntent,
    };
    use engine_cost_fixture::{Arm, Fixture, FullCopy, SCENARIOS, SIZES, Scenario};
    for n in SIZES {
        let fixture = Fixture::new(n);
        for scenario in SCENARIOS {
            assert_eq!(Scenario::parse(scenario.label()), Some(scenario));
            assert_eq!(Arm::parse(Arm::FullCopy.label()), Some(Arm::FullCopy));
            assert_eq!(Arm::parse(Arm::Compact.label()), Some(Arm::Compact));
            let initial = fixture.admit();
            fixture.verify(&initial, initial.revision());
            let expected = fixture.expected_after(scenario);
            let mut session = TransactionSession::new(initial.clone());
            let base = session.context();
            let (batch, request) = fixture.make_batch(&session, scenario);
            let (result, trace) = capture(|| {
                session
                    .apply_with_history(batch, request, HistoryIntent::Command)
                    .unwrap()
            });
            let TransactionOutcome::Changed(event) = result.transaction() else {
                panic!("expected actual compact Changed");
            };
            let (records, affected, supplied, adjustment_runs) =
                fixture.verify_changes(scenario, event, &base);
            fixture.verify_selection(scenario, result.selection().mapping());
            expected.verify(&session.snapshot(), event.revision());
            fixture.verify(&initial, base.base_revision);
            assert_eq!(
                engine_cost_fixture::observed_changed_blocks(&initial, &session.snapshot()),
                affected
            );
            assert_eq!(trace.stage_models, 1);
            assert_eq!(trace.stage.records, n, "actual staged full model copy");
            assert_eq!(trace.stage.text_bytes, fixture.text_bytes());
            assert_eq!(trace.stage_root_refs, 17);
            assert_eq!(
                trace.emitter.records, 0,
                "ordinary emitter must not clone full model"
            );
            assert_eq!(trace.emitted_records, records);
            assert_eq!(trace.affected_ids, affected);
            assert_eq!(trace.emitted_supplied_text_bytes, supplied);
            assert_eq!(trace.emitted_adjustment_runs, adjustment_runs);
            // Same actual successor, negative arm makes a real deliberate
            // extra full-copy of roots and block records outside engine.
            let (control, extra) = capture(|| FullCopy::take(&session.snapshot()));
            expected.verify_blocks(&control.roots, &control.blocks);
            let (blocks, bytes, root_refs) = control.payload();
            assert_eq!((blocks, bytes, root_refs), (n, expected.text_bytes(), 17));
            assert_eq!(extra.other.records, blocks);
            assert_eq!(extra.other.text_bytes, bytes);
            assert_eq!(extra.stage.records, 0);
            assert_eq!(extra.emitter.records, 0);
            assert_eq!(extra.history_capture.records, 0);
            println!(
                "core028-copy\t{n}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tPass",
                scenario.label(),
                trace.stage.records,
                trace.stage.text_bytes,
                trace.stage.mark_runs,
                trace.stage_root_refs,
                trace.emitter.records,
                trace.emitter.text_bytes,
                trace.history_capture.records,
                trace.history_capture.text_bytes,
                trace.other.records,
                trace.other.text_bytes,
                records,
                affected,
                supplied,
                adjustment_runs,
                extra.other.records,
                extra.other.text_bytes,
                extra.other.mark_runs
            );
        }
    }
}
