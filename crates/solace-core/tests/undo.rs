//! CORE-023 actual native local history reference and bounded retention.
//! Synthetic mixed semantics follow the CORE-020 QA plan already accepted
//! through transactions_independent.rs. No fake history, host or wire state.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockType, DocumentId},
    property_edits::PropertyChange,
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        Operation, TransactionBatch, TransactionError, TransactionOutcome, TransactionSession,
    },
    undo::{
        HistoryBarrierReason, HistoryDirection, HistoryIntent, MAX_UNDO_BYTES, MAX_UNDO_GROUPS,
        UndoOutcome,
    },
};
use std::sync::Arc;

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn group(name: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|x| id(x)).collect(),
        text: None,
    }
}
fn para(name: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}
fn admit(roots: &[&str], blocks: Vec<SchemaBlockInput>) -> TransactionSession {
    let snapshot = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new("qa-history-doc").unwrap(),
            Revision::initial(),
            roots.iter().map(|x| id(x)).collect(),
            blocks,
        )
        .ok()
        .unwrap()
        .snapshot();
    TransactionSession::new(snapshot)
}
fn simple() -> TransactionSession {
    admit(
        &["G1", "G2"],
        vec![
            group("G2", &["P2"]),
            para("P2", "keep"),
            group("G1", &["P1"]),
            para("P1", "a"),
        ],
    )
}
fn replace(target: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte,
        end_byte,
        text: text.into(),
    }
}
fn delete(target: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(target)),
    }
}
fn move_to(target: &str, parent: &str, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(target)),
        parent: Parent::Block(id(parent)),
        index,
    }
}
fn mark(target: &str, start_byte: i64, end_byte: i64, action: MarkEditAction) -> Operation {
    Operation::EditMark {
        target: id(target),
        start_byte,
        end_byte,
        mark: "bold".into(),
        action,
    }
}
fn caret(s: &TransactionSession, target: &str, byte: i64) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        s.context(),
        id(target),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        Affinity::After,
    ))
}
fn apply(
    s: &mut TransactionSession,
    ops: Vec<Operation>,
    sel: SelectionRequest,
    intent: HistoryIntent,
) {
    let context = s.context();
    let r = s
        .apply_with_history(
            TransactionBatch {
                context,
                operations: ops,
            },
            sel,
            intent,
        )
        .unwrap();
    assert!(matches!(r.transaction(), TransactionOutcome::Changed(_)));
}
fn text(s: &TransactionSession, target: &str) -> String {
    s.snapshot()
        .model()
        .lookup(&id(target))
        .unwrap()
        .text()
        .unwrap()
        .to_owned()
}
fn assert_same(a: &SchemaBoundSnapshot, b: &SchemaBoundSnapshot) {
    assert_eq!(a.root_child_ids(), b.root_child_ids());
    assert_eq!(a.blocks().len(), b.blocks().len());
    for (x, y) in a.blocks().iter().zip(b.blocks()) {
        assert_eq!(x.id(), y.id());
        assert_eq!(x.block_type(), y.block_type());
        assert_eq!(x.properties(), y.properties());
        assert_eq!(x.child_ids(), y.child_ids());
        assert_eq!(x.rich_text(), y.rich_text());
        assert_eq!(
            a.model().parent_of(x.id()).unwrap(),
            b.model().parent_of(y.id()).unwrap()
        );
    }
}
fn undo(s: &mut TransactionSession) -> solace_core::selection_mapping::SelectionTransactionOutcome {
    let context = s.context();
    let r = s.undo(context).unwrap();
    let UndoOutcome::Restored(result) = r else {
        panic!("expected actual undo")
    };
    result
}
fn empty(s: &mut TransactionSession) {
    let before = s.snapshot();
    let prior = s.history_summary();
    let context = s.context();
    assert!(matches!(
        s.undo(context).unwrap(),
        UndoOutcome::EmptyHistory { .. }
    ));
    assert!(Arc::ptr_eq(&before, &s.snapshot()));
    assert_eq!(s.history_summary(), prior);
}
fn verify_caret(
    result: &solace_core::selection_mapping::SelectionTransactionOutcome,
    target: &str,
    byte: u32,
) {
    let SelectionMapping::MappedCaret(mapped) = result.selection().mapping() else {
        panic!("expected restored original caret")
    };
    assert_eq!(mapped.block_id(), &id(target));
    assert_eq!(mapped.byte_offset(), byte);
    assert_eq!(mapped.affinity(), Affinity::After);
}
#[test]
fn actual_typing_group_undo_moves_immutable_group_and_restores_original_selection() {
    let mut s = simple();
    let base = s.snapshot();
    empty(&mut s);
    for (byte, ch) in [(1, "b"), (2, "c")] {
        let sel = caret(&s, "P1", byte);
        apply(
            &mut s,
            vec![replace("P1", byte, byte, ch)],
            sel,
            HistoryIntent::Typing { run: 1 },
        );
    }
    assert_eq!(text(&s, "P1"), "abc");
    assert_eq!(s.history_summary().undo_groups, 1);
    let group = s.undo_top().unwrap();
    assert_eq!(group.transactions, 2);
    assert!(group.logical_bytes > 0);
    let charge = s.history_summary().logical_bytes;
    let before = s.snapshot();
    let r = undo(&mut s);
    verify_caret(&r, "P1", 1);
    assert_same(&base, &s.snapshot());
    assert_eq!(
        s.snapshot().revision(),
        before.revision().checked_next().unwrap()
    );
    assert_eq!(
        r.selection().context().base_revision,
        s.snapshot().revision()
    );
    assert_eq!(
        (
            s.history_summary().undo_groups,
            s.history_summary().redo_groups,
            s.history_summary().logical_bytes
        ),
        (0, 1, charge)
    );
    assert_eq!(s.redo_top().unwrap(), group);
    let TransactionOutcome::Changed(receipt) = r.transaction() else {
        panic!("undo must commit")
    };
    let replay = receipt.history_replay().unwrap();
    assert_eq!(replay.direction(), HistoryDirection::Undo);
    assert_eq!(replay.transaction_count(), 2);
    assert!(receipt.effects().is_empty());
    assert!(Arc::ptr_eq(
        receipt,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        receipt,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    empty(&mut s);
}
#[test]
fn actual_mixed_undo_restores_all_rows_marks_properties_original_ids_and_cross_block_selection() {
    let mut p = para("P1", "");
    p.text = Some(
        RichText::try_new(
            "Ae\u{301}👩‍💻Z".into(),
            vec![
                MarkSpan::new(1, 15, Mark::Bold),
                MarkSpan::new(4, 16, Mark::Emphasis),
            ],
        )
        .unwrap(),
    );
    let mut h = para("H1", "Notes");
    h.block_type = "heading".into();
    h.properties = vec![("level".into(), PropertyValue::Integer(2))];
    let mut s = admit(
        &["G1", "G2", "H1"],
        vec![
            para("D1", "gone"),
            group("G1", &["P1", "P2"]),
            para("P2", "keep"),
            group("D", &["D1"]),
            p,
            h,
            group("G2", &["P3", "D"]),
            para("P3", "solar"),
        ],
    );
    let base = s.snapshot();
    let ctx = s.context();
    let selection = SelectionRequest::Range {
        anchor: AnchorRequest::new(
            ctx.clone(),
            id("P2"),
            TextOffset::new(OffsetUnit::Utf8Byte, 2),
            Affinity::Before,
        ),
        focus: AnchorRequest::new(
            ctx,
            id("D1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 1),
            Affinity::After,
        ),
    };
    let ops = vec![
        replace("P3", 0, 5, "lunar"),
        Operation::Insert {
            parent: Parent::Block(id("G1")),
            index: 1,
            block: Block::paragraph(id("P4"), "X".into()),
        },
        mark("P4", 0, 1, MarkEditAction::Apply),
        Operation::Split {
            target: id("P1"),
            split_byte: 4,
            new_id: id("P1b"),
            second_type: BlockType::Paragraph,
        },
        move_to("P1b", "G2", 1),
        Operation::Join {
            left: id("P3"),
            right: id("P1b"),
            survivor: id("P3"),
        },
        Operation::UpdateProperties {
            target: id("H1"),
            patch: vec![PropertyChange::Set {
                key: "level".into(),
                value: PropertyValue::Integer(4),
            }],
        },
        delete("D"),
        mark("P4", 0, 1, MarkEditAction::Remove),
    ];
    let changed = s
        .apply_with_history(
            TransactionBatch {
                context: s.context(),
                operations: ops,
            },
            selection,
            HistoryIntent::Command,
        )
        .unwrap();
    assert!(matches!(
        changed.selection().mapping(),
        SelectionMapping::Unresolved(_)
    ));
    assert_eq!(text(&s, "P3"), "lunar👩‍💻Z");
    for gone in ["D", "D1", "P1b"] {
        assert!(s.is_retired_id(&id(gone)));
    }
    assert_eq!(s.history_summary().undo_groups, 1);
    let r = undo(&mut s);
    assert_same(&base, &s.snapshot());
    let SelectionMapping::MappedRange(range) = r.selection().mapping() else {
        panic!("expected original full range")
    };
    assert_eq!(range.anchor().block_id(), &id("P2"));
    assert_eq!(range.anchor().byte_offset(), 2);
    assert_eq!(range.anchor().affinity(), Affinity::Before);
    assert_eq!(range.focus().block_id(), &id("D1"));
    assert_eq!(range.focus().byte_offset(), 1);
    assert_eq!(range.focus().affinity(), Affinity::After);
    for restored in ["D", "D1"] {
        assert!(!s.is_retired_id(&id(restored)));
    }
    for retired in ["P4", "P1b"] {
        assert!(s.is_retired_id(&id(retired)));
    }
    let before = s.snapshot();
    assert!(
        s.apply(TransactionBatch {
            context: s.context(),
            operations: vec![Operation::Insert {
                parent: Parent::Root,
                index: 0,
                block: Block::paragraph(id("P4"), "wrong reuse".into())
            }]
        })
        .is_err()
    );
    assert!(Arc::ptr_eq(&before, &s.snapshot()));
    assert_eq!(s.history_summary().redo_groups, 1);
}
#[test]
fn nochange_rejection_and_explicit_composition_boundary_never_create_or_discard_records() {
    let mut s = simple();
    let sel = caret(&s, "P1", 1);
    apply(
        &mut s,
        vec![replace("P1", 1, 1, "b")],
        sel,
        HistoryIntent::Typing { run: 9 },
    );
    let saved = s.history_summary();
    let snapshot = s.snapshot();
    let stale = s.context();
    let sel = caret(&s, "P1", 2);
    let rejected = s.apply_with_history(
        TransactionBatch {
            context: s.context(),
            operations: vec![replace("P1", 2, 2, "c"), delete("absent")],
        },
        sel,
        HistoryIntent::Command,
    );
    assert!(matches!(rejected, Err(TransactionError::Rejected(_))));
    assert_eq!(s.history_summary(), saved);
    assert!(Arc::ptr_eq(&snapshot, &s.snapshot()));
    // Explicit host run boundary before canceled composition; no IME overlay or state mutation.
    s.end_typing_run(stale.clone()).unwrap();
    assert_eq!(s.history_summary().undo_groups, 1);
    assert_eq!(s.history_summary().logical_bytes, saved.logical_bytes);
    assert!(!s.history_summary().typing_active);
    let r = undo(&mut s);
    verify_caret(&r, "P1", 1);
    let redo = s.history_summary();
    let nochange = s
        .apply_with_history(
            TransactionBatch {
                context: s.context(),
                operations: vec![],
            },
            SelectionRequest::Unrequested,
            HistoryIntent::CompositionCommit,
        )
        .unwrap();
    assert!(matches!(
        nochange.transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    assert_eq!(s.history_summary(), redo);
    assert!(s.end_typing_run(stale).is_err());
    assert_eq!(s.history_summary(), redo);
    empty(&mut s);
}
#[test]
fn count_retention_evicts_whole_groups_without_mutating_accepted_document() {
    assert_eq!(MAX_UNDO_GROUPS, 100);
    assert_eq!(MAX_UNDO_BYTES, 8_388_608);
    let mut s = simple();
    for i in 0..101 {
        let value = if i % 2 == 0 { "b" } else { "a" };
        apply(
            &mut s,
            vec![replace("P1", 0, 1, value)],
            SelectionRequest::Unrequested,
            HistoryIntent::Command,
        );
    }
    assert_eq!(text(&s, "P1"), "b");
    let summary = s.history_summary();
    assert_eq!(summary.undo_groups, 100);
    assert!(summary.logical_bytes < MAX_UNDO_BYTES);
    assert!(summary.evicted_through.is_some());
    for _ in 0..100 {
        undo(&mut s);
    }
    // Only the first accepted b remains; retention never rewrote the document.
    assert_eq!(text(&s, "P1"), "b");
    assert_eq!(
        (
            s.history_summary().undo_groups,
            s.history_summary().redo_groups
        ),
        (0, 100)
    );
    assert_eq!(s.history_summary().logical_bytes, summary.logical_bytes);
    empty(&mut s);
}
#[test]
fn oversized_group_is_accepted_document_change_with_barrier_not_partial_history() {
    // Nine distinct near-max text images become one over-budget delete.
    let contents = "x".repeat(1_048_576);
    let names = (0..9).map(|i| format!("big{i}")).collect::<Vec<_>>();
    let mut blocks = names.iter().map(|n| para(n, &contents)).collect::<Vec<_>>();
    let child_names = names.iter().map(String::as_str).collect::<Vec<_>>();
    blocks.push(group("G", &child_names));
    blocks.push(para("P", "a"));
    let mut s = admit(&["G", "P"], blocks);
    apply(
        &mut s,
        vec![replace("P", 0, 1, "b")],
        SelectionRequest::Unrequested,
        HistoryIntent::Command,
    );
    let before = s.snapshot();
    apply(
        &mut s,
        vec![delete("G")],
        SelectionRequest::Unrequested,
        HistoryIntent::Command,
    );
    assert_eq!(
        s.snapshot().revision(),
        before.revision().checked_next().unwrap()
    );
    assert_eq!(text(&s, "P"), "b");
    let summary = s.history_summary();
    assert_eq!(
        (
            summary.undo_groups,
            summary.redo_groups,
            summary.logical_bytes
        ),
        (0, 0, 0)
    );
    assert_eq!(
        summary.barrier.unwrap().reason,
        HistoryBarrierReason::OverBudget
    );
    assert!(s.is_retired_id(&id("G")));
    empty(&mut s);
}

#[test]
fn actual_delete_record_exact_directional_logical_byte_cap_minus_exact_plus_one() {
    // Independent accounting for THIS real reversible representation v1.
    // Four marked-run-free paragraph rows of 1-byte IDs except optional
    // 2-byte selected ID, one G group, root [G,P] -> [P], each directional
    // record contains BOTH expected/replacement images. Directional fixed
    // bytes 175 (A) or 178 (AA) including row/root IDs, lengths, tags and
    // before/after optional row flags. Twice directional + tx 28 + group
    // metadata 15 + original caret (24/25) + explicit unresolved (8):
    // group fixed 425 or 432, plus twice exact retained text bytes.
    for (requested, selected, fixed) in [
        (MAX_UNDO_BYTES - 1, "A", 425),
        (MAX_UNDO_BYTES, "AA", 432),
        (MAX_UNDO_BYTES + 1, "A", 425),
    ] {
        let total = (requested - fixed) / 2;
        assert_eq!(fixed + 2 * total, requested);
        let sizes = [1_048_576, 1_048_576, 1_048_576, total - 3 * 1_048_576];
        let names = [selected, "B", "C", "D"];
        let mut blocks = names
            .iter()
            .zip(sizes)
            .map(|(n, len)| para(n, &"x".repeat(len)))
            .collect::<Vec<_>>();
        blocks.push(group("G", &names));
        blocks.push(para("P", "z"));
        let mut s = admit(&["G", "P"], blocks);
        let before = s.snapshot();
        let sel = caret(&s, selected, 1);
        apply(&mut s, vec![delete("G")], sel, HistoryIntent::Command);
        let summary = s.history_summary();
        assert_eq!(s.snapshot().root_child_ids(), &[id("P")]);
        assert_eq!(text(&s, "P"), "z");
        if requested <= MAX_UNDO_BYTES {
            assert_eq!(
                summary.logical_bytes, requested,
                "exact actual group charge"
            );
            assert_eq!(summary.undo_groups, 1);
            assert_eq!(summary.barrier, None);
            let result = undo(&mut s);
            verify_caret(&result, selected, 1);
            assert_same(&before, &s.snapshot());
            assert_eq!(s.history_summary().logical_bytes, requested);
            assert_eq!(s.history_summary().redo_groups, 1);
        } else {
            assert_eq!(summary.logical_bytes, 0);
            assert_eq!(summary.undo_groups, 0);
            assert_eq!(
                summary.barrier.unwrap().reason,
                HistoryBarrierReason::OverBudget
            );
            empty(&mut s);
        }
    }
}
#[test]
fn actual_byte_eviction_and_rejected_over_budget_proposal_leave_real_prior_state() {
    let large = "x".repeat(1_048_576);
    let mut s = admit(
        &["G", "H", "P"],
        vec![
            group("G", &["A", "B"]),
            para("A", &large),
            para("B", &large),
            group("H", &["C", "D"]),
            para("C", &large),
            para("D", &large),
            para("P", "a"),
        ],
    );
    apply(
        &mut s,
        vec![replace("P", 0, 1, "b")],
        SelectionRequest::Unrequested,
        HistoryIntent::Command,
    );
    let before = s.snapshot();
    let saved = s.history_summary();
    // Deleting both large groups would exceed the budget, but a later
    // invalid operation must discard the entire tentative capture/barrier.
    assert!(
        s.apply(TransactionBatch {
            context: s.context(),
            operations: vec![delete("G"), delete("H"), delete("missing")]
        })
        .is_err()
    );
    assert!(Arc::ptr_eq(&before, &s.snapshot()));
    assert_eq!(s.history_summary(), saved);
    apply(
        &mut s,
        vec![delete("G")],
        SelectionRequest::Unrequested,
        HistoryIntent::Command,
    );
    let first = s.history_summary();
    assert_eq!(first.undo_groups, 2);
    assert!(first.logical_bytes > 4_194_304);
    apply(
        &mut s,
        vec![delete("H")],
        SelectionRequest::Unrequested,
        HistoryIntent::Command,
    );
    assert_eq!(s.snapshot().root_child_ids(), &[id("P")]);
    let latest = s.history_summary();
    assert_eq!(latest.undo_groups, 1);
    assert!(latest.logical_bytes > 4_194_304 && latest.logical_bytes <= MAX_UNDO_BYTES);
    assert!(latest.evicted_through.is_some());
    assert_eq!(latest.barrier, None);
    undo(&mut s);
    assert_eq!(s.snapshot().root_child_ids(), &[id("H"), id("P")]);
    assert_eq!(text(&s, "P"), "b");
    empty(&mut s);
}
#[test]
fn explicit_typing_intent_cannot_override_adjacency_or_host_boundary_and_external_only_barriers_on_changed()
 {
    let mut s = simple();
    let sel = caret(&s, "P1", 1);
    apply(
        &mut s,
        vec![replace("P1", 1, 1, "b")],
        sel,
        HistoryIntent::Typing { run: 1 },
    );
    let sel = caret(&s, "P1", 2);
    apply(
        &mut s,
        vec![replace("P1", 2, 2, "c")],
        sel,
        HistoryIntent::Typing { run: 1 },
    );
    assert_eq!(s.history_summary().undo_groups, 1);
    // Same run token but a different actual insertion/caret location.
    let sel = caret(&s, "P1", 0);
    apply(
        &mut s,
        vec![replace("P1", 0, 0, "X")],
        sel,
        HistoryIntent::Typing { run: 1 },
    );
    assert_eq!(s.history_summary().undo_groups, 2);
    s.end_typing_run(s.context()).unwrap();
    let sel = caret(&s, "P1", 1);
    apply(
        &mut s,
        vec![replace("P1", 1, 1, "Y")],
        sel,
        HistoryIntent::Typing { run: 1 },
    );
    assert_eq!(s.history_summary().undo_groups, 3);
    let sel = caret(&s, "P1", 2);
    apply(
        &mut s,
        vec![replace("P1", 2, 2, "!")],
        sel,
        HistoryIntent::Command,
    );
    assert_eq!(s.history_summary().undo_groups, 4);
    assert!(!s.history_summary().typing_active);
    undo(&mut s);
    assert_eq!(s.history_summary().redo_groups, 1);
    let saved = s.history_summary();
    let snap = s.snapshot();
    let no = s
        .apply_with_history(
            TransactionBatch {
                context: s.context(),
                operations: vec![],
            },
            SelectionRequest::Unrequested,
            HistoryIntent::External,
        )
        .unwrap();
    assert!(matches!(
        no.transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    assert!(
        s.apply_with_history(
            TransactionBatch {
                context: s.context(),
                operations: vec![delete("missing")]
            },
            SelectionRequest::Unrequested,
            HistoryIntent::External
        )
        .is_err()
    );
    assert_eq!(s.history_summary(), saved);
    assert!(Arc::ptr_eq(&snap, &s.snapshot()));
    apply(
        &mut s,
        vec![replace("P2", 0, 4, "externally-accepted")],
        SelectionRequest::Unrequested,
        HistoryIntent::External,
    );
    assert_eq!(text(&s, "P2"), "externally-accepted");
    let summary = s.history_summary();
    assert_eq!(
        (
            summary.undo_groups,
            summary.redo_groups,
            summary.logical_bytes
        ),
        (0, 0, 0)
    );
    assert_eq!(
        summary.barrier.unwrap().reason,
        HistoryBarrierReason::ExternalChange
    );
    empty(&mut s);
    // New local edits beyond an accepted barrier start fresh undo history.
    apply(
        &mut s,
        vec![replace("P1", 0, 1, "Z")],
        SelectionRequest::Unrequested,
        HistoryIntent::Command,
    );
    assert_eq!(s.history_summary().undo_groups, 1);
    undo(&mut s);
    empty(&mut s);
}

#[test]
fn typing_group_extension_that_cannot_fit_starts_new_whole_group_then_evicts_oldest() {
    let original = "a".repeat(1_048_574);
    let mut s = admit(&["P"], vec![para("P", &original)]);
    let sel = caret(&s, "P", 1_048_574);
    apply(
        &mut s,
        vec![replace("P", 1_048_574, 1_048_574, "b")],
        sel,
        HistoryIntent::Typing { run: 17 },
    );
    let first = s.undo_top().unwrap();
    assert_eq!(first.transactions, 1);
    assert!(first.logical_bytes > MAX_UNDO_BYTES / 2 && first.logical_bytes <= MAX_UNDO_BYTES);
    let sel = caret(&s, "P", 1_048_575);
    apply(
        &mut s,
        vec![replace("P", 1_048_575, 1_048_575, "c")],
        sel,
        HistoryIntent::Typing { run: 17 },
    );
    let latest = s.undo_top().unwrap();
    assert_eq!(latest.transactions, 1);
    assert_ne!(first.first_revision, latest.first_revision);
    let summary = s.history_summary();
    assert_eq!(summary.undo_groups, 1);
    assert_eq!(summary.evicted_through, Some(first.last_revision));
    assert_eq!(summary.barrier, None);
    assert!(text(&s, "P").ends_with("bc"));
    assert_eq!(text(&s, "P").len(), 1_048_576);
    undo(&mut s);
    assert_eq!(text(&s, "P").len(), 1_048_575);
    assert!(text(&s, "P").ends_with('b'));
    empty(&mut s);
}

#[test]
fn join_seam_undo_restores_original_grapheme_context_without_public_split_guess() {
    let mut s = admit(&["L", "R"], vec![para("R", "\u{301}b"), para("L", "a")]);
    let base = s.snapshot();
    let sel = caret(&s, "R", 0);
    apply(
        &mut s,
        vec![Operation::Join {
            left: id("L"),
            right: id("R"),
            survivor: id("L"),
        }],
        sel,
        HistoryIntent::Command,
    );
    assert_eq!(text(&s, "L"), "a\u{301}b");
    assert!(s.is_retired_id(&id("R")));
    // Old concatenation position byte 1 is NOT an EGC boundary in joined
    // result. Public split at that byte cannot reconstruct history.
    assert!(
        s.apply(TransactionBatch {
            context: s.context(),
            operations: vec![Operation::Split {
                target: id("L"),
                split_byte: 1,
                new_id: id("fresh"),
                second_type: BlockType::Paragraph
            }]
        })
        .is_err()
    );
    let restored = undo(&mut s);
    assert_same(&base, &s.snapshot());
    verify_caret(&restored, "R", 0);
    assert!(!s.is_retired_id(&id("R")));
}
#[test]
fn ordinary_apply_is_local_history_and_stale_undo_preserves_actual_handoff_and_group() {
    let mut s = simple();
    let stale = s.context();
    s.apply(TransactionBatch {
        context: stale.clone(),
        operations: vec![replace("P1", 0, 1, "b")],
    })
    .unwrap();
    let history = s.history_summary();
    let before = s.snapshot();
    let top = s.undo_top().unwrap();
    let original_handoff = s.history_handoffs().entries().back().unwrap().clone();
    let original_out = s.outbound_handoffs().entries().back().unwrap().clone();
    let hc = s.history_handoffs().byte_charge();
    let oc = s.outbound_handoffs().byte_charge();
    assert!(
        matches!(s.undo(stale),Err(TransactionError::Rejected(e)) if e.class()=="stale-revision"&&e.operation_index().is_none())
    );
    assert_eq!(history, s.history_summary());
    assert_eq!(top, s.undo_top().unwrap());
    assert!(Arc::ptr_eq(&before, &s.snapshot()));
    assert_eq!(hc, s.history_handoffs().byte_charge());
    assert_eq!(oc, s.outbound_handoffs().byte_charge());
    assert!(Arc::ptr_eq(
        &original_handoff,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        &original_out,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    let restored = undo(&mut s);
    assert!(matches!(
        restored.selection().mapping(),
        SelectionMapping::Unrequested
    ));
    assert_eq!(text(&s, "P1"), "a");
}

#[test]
fn actual_history_replay_requires_resnapshot_directly_and_through_real_pending_receipt() {
    use solace_core::change_sets::{ChangeContinuityError, ChangeSetUnavailable};
    let mut s = simple();
    let initial = s.context();
    let changed = s
        .apply(TransactionBatch {
            context: initial.clone(),
            operations: vec![replace("P1", 1, 1, "b")],
        })
        .unwrap();
    let TransactionOutcome::Changed(first) = changed else {
        panic!("ordinary change")
    };
    let compact = first.change_set().unwrap();
    assert_eq!(compact.check_continuity(&initial), Ok(()));
    assert_eq!(compact.records().count(), 1);
    // Keep actual accepted context/snapshot, not an invented consumer
    // revision. History replay must not issue a successful empty change.
    let held = s.context();
    let held_snapshot = s.snapshot();
    let result = undo(&mut s);
    let TransactionOutcome::Changed(replay) = result.transaction() else {
        panic!("actual undo")
    };
    assert!(matches!(
        replay.change_set(),
        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    ));
    let outbound = s.outbound_handoffs().entries().back().unwrap();
    let intake = s.history_handoffs().entries().back().unwrap();
    assert!(Arc::ptr_eq(outbound, replay));
    assert!(Arc::ptr_eq(intake, replay));
    assert!(matches!(
        outbound.change_set(),
        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    ));
    assert!(matches!(
        intake.change_set(),
        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    ));
    assert_eq!(replay.base_revision(), held.base_revision);
    assert_eq!(
        held_snapshot.model().lookup(&id("P1")).unwrap().text(),
        Some("ab")
    );
    let replay_meta = replay.history_replay().unwrap();
    assert_eq!(replay_meta.direction(), HistoryDirection::Undo);
    assert_eq!(replay_meta.affected_ids(), &[id("P1")]);
    // Actual snapshot/context recapture is the independent recovery path.
    // A caller holding the old base cannot silently adopt a subsequent
    // ordinary delta; the real continuity guard refuses wrong base.
    let refreshed = s.snapshot();
    let recaptured = s.context();
    assert_eq!(refreshed.revision(), replay.revision());
    assert_eq!(recaptured.base_revision, refreshed.revision());
    assert_eq!(
        refreshed.model().lookup(&id("P1")).unwrap().text(),
        Some("a")
    );
    let next = s
        .apply(TransactionBatch {
            context: recaptured.clone(),
            operations: vec![replace("P1", 1, 1, "c")],
        })
        .unwrap();
    let TransactionOutcome::Changed(next) = next else {
        panic!("later actual ordinary change")
    };
    let compact = next.change_set().unwrap();
    assert_eq!(
        compact.check_continuity(&held),
        Err(ChangeContinuityError::WrongBase)
    );
    assert_eq!(compact.check_continuity(&recaptured), Ok(()));
}
