//! Original known synthetic projected authority history prototype. Default
//! production core API, not the off-default sealed verification route.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::ChangeSetUnavailable,
    model::{Block, BlockId, BlockType, DocumentId},
    projection_budget::{ProjectedTransactionError, ProjectedTransactionSession, ProjectionBudget},
    rich_text::RichText,
    selection_mapping::{
        AnchorRequest, EndpointRole, SelectionCarryError, SelectionMapping, SelectionRequest,
        SelectionTransactionOutcome, UnresolvedReason,
    },
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        Operation, TransactionBatch, TransactionContext, TransactionError, TransactionOutcome,
    },
    undo::{HistoryBarrierReason, HistoryDirection, HistoryIntent, UndoOutcome},
};
use std::sync::Arc;

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn rev(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}
fn plain(s: &str) -> RichText {
    RichText::try_new(s.into(), vec![]).unwrap()
}
fn group(s: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(s),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|x| id(x)).collect(),
        text: None,
    }
}
fn leaf(
    s: &str,
    kind: &str,
    text: &str,
    properties: Vec<(String, PropertyValue)>,
) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(s),
        block_type: kind.into(),
        properties,
        child_ids: vec![],
        text: Some(plain(text)),
    }
}
fn a() -> Arc<SchemaBoundSnapshot> {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    SchemaRegistry::new(vec![definition])
        .unwrap()
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap()
        .admit_document(
            DocumentId::new("doc-native-mixed").unwrap(),
            Revision::initial(),
            vec![id("G1"), id("G2"), id("H1")],
            vec![
                group("G1", &["P1"]),
                leaf("P1", "paragraph", "alpha", vec![]),
                group("G2", &["P2"]),
                leaf("P2", "paragraph", "keep", vec![]),
                leaf(
                    "H1",
                    "heading",
                    "Notes",
                    vec![("level".into(), PropertyValue::Integer(2))],
                ),
            ],
        )
        .unwrap()
        .snapshot()
}
fn session(maximum: u64) -> ProjectedTransactionSession {
    // Finite trusted native test accounting, not the actual SPS1 extent.
    ProjectedTransactionSession::new(a(), ProjectionBudget::new(maximum, 124, 18, 2, 1, 9)).unwrap()
}
fn caret(s: &ProjectedTransactionSession, byte: i64) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        s.context(),
        id("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        Affinity::After,
    ))
}
fn apply(
    s: &mut ProjectedTransactionSession,
    ops: Vec<Operation>,
    at: i64,
    intent: HistoryIntent,
) -> SelectionTransactionOutcome {
    let context = s.context();
    let selection = caret(s, at);
    s.apply_with_history(
        TransactionBatch {
            context,
            operations: ops,
        },
        selection,
        intent,
    )
    .unwrap()
}
fn append(
    s: &mut ProjectedTransactionSession,
    at: i64,
    text: &str,
    intent: HistoryIntent,
) -> SelectionTransactionOutcome {
    apply(
        s,
        vec![Operation::ReplaceText {
            target: id("P1"),
            start_byte: at,
            end_byte: at,
            text: text.into(),
        }],
        at,
        intent,
    )
}
fn text(s: &ProjectedTransactionSession, p: &str) -> String {
    s.revisioned_snapshot()
        .view()
        .model()
        .lookup(&id(p))
        .unwrap()
        .text()
        .unwrap()
        .into()
}
fn same_model(a: &SchemaBoundSnapshot, b: &SchemaBoundSnapshot) {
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
fn restored(o: UndoOutcome) -> SelectionTransactionOutcome {
    let UndoOutcome::Restored(v) = o else {
        panic!("actual native replay")
    };
    v
}
fn assert_selection(
    s: &ProjectedTransactionSession,
    result: &SelectionTransactionOutcome,
    byte: u32,
) {
    let selection = result.selection();
    assert_eq!(selection.context().base_revision, s.context().base_revision);
    assert!(selection.context().same_lineage(&s.context()));
    let SelectionMapping::MappedCaret(c) = selection.mapping() else {
        panic!("actual native caret")
    };
    assert_eq!(c.block_id(), &id("P1"));
    assert_eq!(c.byte_offset(), byte);
    assert_eq!(c.boundary().utf16_code_unit(), byte);
    assert_eq!(c.boundary().grapheme_ordinal(), byte);
    assert_eq!(c.affinity(), Affinity::After);
    assert!(!c.adjusted());
    assert_eq!(c.last_mechanical_byte(), byte);
}
fn assert_replay(
    s: &ProjectedTransactionSession,
    result: &SelectionTransactionOutcome,
    direction: HistoryDirection,
    base: u64,
    next: u64,
) {
    let TransactionOutcome::Changed(t) = result.transaction() else {
        panic!("native committed replay")
    };
    assert_eq!(t.base_revision(), rev(base));
    assert_eq!(t.revision(), rev(next));
    assert!(t.effects().is_empty());
    assert!(matches!(
        t.change_set(),
        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    ));
    let meta = t.history_replay().unwrap();
    assert_eq!(meta.direction(), direction);
    assert!(Arc::ptr_eq(
        t,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        t,
        s.outbound_handoffs().entries().back().unwrap()
    ));
}
fn reject(result: Result<UndoOutcome, ProjectedTransactionError>, class: &str, reason: &str) {
    let Err(ProjectedTransactionError::Core(TransactionError::Rejected(d))) = result else {
        panic!("definite actual native refusal")
    };
    assert_eq!(d.class(), class);
    assert_eq!(d.reason(), reason);
    assert_eq!(d.operation_index(), None);
}
fn assert_same_context(a: &TransactionContext, b: &TransactionContext) {
    assert!(a.same_lineage(b));
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
}
#[test]
fn default_projected_nested_replay_moves_same_real_group_and_requires_snapshot() {
    // A: 5 rows IDs10 text14 => 124+90+20+14=248.
    // B: 7 rows IDs14 text23 => 124+126+28+23=301.
    let mut s = session(301);
    assert_eq!(s.projection_bytes(), 248);
    assert!(s.undo_top().is_none() && s.redo_top().is_none());
    let initial = s.revisioned_snapshot();
    let initial_context = s.context();
    let empty_summary = s.history_summary();
    let UndoOutcome::EmptyHistory { context, barrier } = s.undo(initial_context.clone()).unwrap()
    else {
        panic!("initial empty")
    };
    assert_same_context(&context, &initial_context);
    assert_eq!(barrier, None);
    assert!(Arc::ptr_eq(initial.view(), s.revisioned_snapshot().view()));
    assert_eq!(s.history_summary(), empty_summary);
    assert!(
        s.history_handoffs().entries().is_empty() && s.outbound_handoffs().entries().is_empty()
    );
    let edited = apply(
        &mut s,
        vec![
            Operation::Insert {
                parent: Parent::Block(id("G1")),
                index: 1,
                block: Block::group(id("G3"), vec![]),
            },
            Operation::Insert {
                parent: Parent::Block(id("G3")),
                index: 0,
                block: Block::paragraph(id("P3"), "solar ink".into()),
            },
        ],
        5,
        HistoryIntent::Command,
    );
    assert_selection(&s, &edited, 5);
    assert_eq!(s.context().base_revision, rev(1));
    assert_eq!(s.projection_bytes(), 301);
    let b = s.revisioned_snapshot();
    let bctx = s.context();
    let group = s.undo_top().unwrap();
    let charge = s.history_summary().logical_bytes;
    assert_eq!(
        (
            group.first_revision,
            group.last_revision,
            group.transactions
        ),
        (rev(1), rev(1), 1)
    );
    assert_eq!(group.logical_bytes, 415);
    assert_eq!(charge, 415);
    let TransactionOutcome::Changed(ordinary) = edited.transaction() else {
        panic!("actual admitted ordinary nested edit")
    };
    assert_eq!(ordinary.handoff_charge(), Some(275));
    let compact = ordinary.change_set().unwrap();
    assert_eq!(compact.affected_block_ids(), [id("G3"), id("G1"), id("P3")]);
    assert!(!compact.root_list_changed());
    assert_eq!(compact.records().count(), 2);
    assert!(s.redo_top().is_none());
    assert_eq!(
        b.view().model().lookup(&id("G1")).unwrap().child_ids(),
        [id("P1"), id("G3")]
    );
    assert_eq!(
        b.view().model().lookup(&id("G3")).unwrap().child_ids(),
        [id("P3")]
    );
    assert_eq!(text(&s, "P3"), "solar ink");
    // Independently defined complete B: original unaffected rows retain
    // exact properties, children, rich-text and parent, not just redo==B.
    assert_eq!(b.view().root_child_ids(), [id("G1"), id("G2"), id("H1")]);
    assert_eq!(
        b.view()
            .blocks()
            .iter()
            .map(|row| row.id().clone())
            .collect::<Vec<_>>(),
        ["G1", "P1", "G3", "P3", "G2", "P2", "H1"].map(id)
    );
    for unaffected in ["P1", "G2", "P2", "H1"] {
        let id = id(unaffected);
        let old = initial.view().model().lookup(&id).unwrap();
        let got = b.view().model().lookup(&id).unwrap();
        assert_eq!(got.block_type(), old.block_type());
        assert_eq!(got.properties(), old.properties());
        assert_eq!(got.child_ids(), old.child_ids());
        assert_eq!(got.rich_text(), old.rich_text());
        assert_eq!(
            b.view().model().parent_of(&id).unwrap(),
            initial.view().model().parent_of(&id).unwrap()
        );
    }
    let g = b.view().model().lookup(&id("G3")).unwrap();
    let p = b.view().model().lookup(&id("P3")).unwrap();
    assert_eq!(g.block_type(), BlockType::Group);
    assert_eq!(p.block_type(), BlockType::Paragraph);
    assert!(g.rich_text().is_none());
    assert!(p.rich_text().unwrap().runs().is_empty());
    assert!(p.child_ids().is_empty());
    assert_eq!(
        b.view().model().parent_of(&id("G3")).unwrap(),
        &Parent::Block(id("G1"))
    );
    assert_eq!(
        b.view().model().parent_of(&id("P3")).unwrap(),
        &Parent::Block(id("G3"))
    );

    let mut other = session(301);
    append(&mut other, 5, "?", HistoryIntent::Command);
    let otherctx = other.context();
    assert_eq!(otherctx.base_revision, bctx.base_revision);
    let other_snapshot = other.revisioned_snapshot();
    let saved = s.history_summary();
    let h = s.history_handoffs().entries().back().unwrap().clone();
    let q = s.outbound_handoffs().entries().back().unwrap().clone();
    let hc = s.history_handoffs().byte_charge();
    let qc = s.outbound_handoffs().byte_charge();
    reject(
        s.undo(initial_context),
        "stale-revision",
        "base-revision-mismatch",
    );
    reject(s.undo(otherctx), "invalid-target", "wrong-document");
    assert!(Arc::ptr_eq(
        other_snapshot.view(),
        other.revisioned_snapshot().view()
    ));
    assert_eq!(other.context().base_revision, rev(1));
    assert_same_context(&s.context(), &bctx);
    assert!(Arc::ptr_eq(b.view(), s.revisioned_snapshot().view()));
    assert_eq!(s.history_summary(), saved);
    assert_eq!(s.undo_top(), Some(group));
    assert_eq!(s.redo_top(), None);
    assert_eq!(s.history_handoffs().byte_charge(), hc);
    assert_eq!(s.outbound_handoffs().byte_charge(), qc);
    assert!(Arc::ptr_eq(
        &h,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        &q,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    let u = restored(s.undo(s.context()).unwrap());
    assert_replay(&s, &u, HistoryDirection::Undo, 1, 2);
    let TransactionOutcome::Changed(t) = u.transaction() else {
        panic!("actual undo receipt")
    };
    let replay = t.history_replay().unwrap();
    assert_eq!((replay.transaction_count(), replay.record_count()), (1, 2));
    assert!(!replay.root_touched());
    assert_eq!(replay.affected_ids(), [id("G3"), id("P3"), id("G1")]);
    assert_eq!(t.handoff_charge(), Some(135));
    assert_selection(&s, &u, 5);
    assert_eq!(s.projection_bytes(), 248);
    same_model(initial.view(), s.revisioned_snapshot().view());
    assert!(s.is_retired_id(&id("G3")) && s.is_retired_id(&id("P3")));
    assert_eq!(
        (
            s.history_summary().undo_groups,
            s.history_summary().redo_groups,
            s.history_summary().logical_bytes
        ),
        (0, 1, charge)
    );
    assert_eq!(s.undo_top(), None);
    assert_eq!(s.redo_top(), Some(group));
    let ah = s.revisioned_snapshot();
    let ac = s.context();
    let hs = s.history_summary();
    reject(s.redo(bctx), "stale-revision", "base-revision-mismatch");
    reject(s.redo(other.context()), "invalid-target", "wrong-document");
    assert_eq!(s.history_summary(), hs);
    assert!(Arc::ptr_eq(ah.view(), s.revisioned_snapshot().view()));
    let UndoOutcome::EmptyHistory { context, barrier } = s.undo(ac.clone()).unwrap() else {
        panic!("empty undo with redo")
    };
    assert_same_context(&ac, &context);
    assert_eq!(barrier, None);
    assert_eq!(s.history_summary(), hs);
    assert!(Arc::ptr_eq(ah.view(), s.revisioned_snapshot().view()));
    let redo = restored(s.redo(s.context()).unwrap());
    assert_replay(&s, &redo, HistoryDirection::Redo, 2, 3);
    let TransactionOutcome::Changed(t) = redo.transaction() else {
        panic!("actual redo receipt")
    };
    let replay = t.history_replay().unwrap();
    assert_eq!((replay.transaction_count(), replay.record_count()), (1, 2));
    assert!(!replay.root_touched());
    assert_eq!(replay.affected_ids(), [id("G1"), id("G3"), id("P3")]);
    assert_eq!(t.handoff_charge(), Some(135));
    for queue in [
        s.history_handoffs().entries(),
        s.outbound_handoffs().entries(),
    ] {
        assert_eq!(queue.len(), 3);
        assert_eq!(
            queue
                .iter()
                .map(|t| (t.base_revision(), t.revision()))
                .collect::<Vec<_>>(),
            [(rev(0), rev(1)), (rev(1), rev(2)), (rev(2), rev(3))]
        );
    }
    assert_eq!(s.history_handoffs().byte_charge(), 545);
    assert_eq!(s.outbound_handoffs().byte_charge(), 545);
    assert_selection(&s, &redo, 5);
    same_model(b.view(), s.revisioned_snapshot().view());
    assert_eq!(s.projection_bytes(), 301);
    assert!(!s.is_retired_id(&id("G3")) && !s.is_retired_id(&id("P3")));
    assert_eq!(
        (
            s.history_summary().undo_groups,
            s.history_summary().redo_groups,
            s.history_summary().logical_bytes
        ),
        (1, 0, charge)
    );
    assert_eq!(s.undo_top(), Some(group));
    assert_eq!(s.redo_top(), None);
    let c = s.context();
    let h = s.history_handoffs().entries().len();
    assert!(matches!(
        s.redo(c).unwrap(),
        UndoOutcome::EmptyHistory { barrier: None, .. }
    ));
    assert_eq!(s.context().base_revision, rev(3));
    assert_eq!(s.history_handoffs().entries().len(), h);
    same_model(b.view(), s.revisioned_snapshot().view());
}
#[test]
fn default_projected_grouping_boundary_stale_and_new_edit_clear_redo() {
    let mut s = session(400);
    let initial = s.context();
    let intent = HistoryIntent::Typing { run: 7 };
    append(&mut s, 5, "!", intent);
    append(&mut s, 6, "?", intent);
    let group = s.undo_top().unwrap();
    assert_eq!(
        (
            group.first_revision,
            group.last_revision,
            group.transactions
        ),
        (rev(1), rev(2), 2)
    );
    assert!(s.history_summary().typing_active);
    assert_eq!(s.history_summary().undo_groups, 1);
    let held = s.revisioned_snapshot();
    let h = s.history_handoffs().entries().back().unwrap().clone();
    let q = s.outbound_handoffs().entries().back().unwrap().clone();
    let summary = s.history_summary();
    assert!(s.end_typing_run(initial).is_err());
    let mut foreign = session(400);
    append(&mut foreign, 5, "x", HistoryIntent::Command);
    append(&mut foreign, 6, "y", HistoryIntent::Command);
    assert_eq!(foreign.context().base_revision, s.context().base_revision);
    assert!(s.end_typing_run(foreign.context()).is_err());
    assert_eq!(s.history_summary(), summary);
    s.end_typing_run(s.context()).unwrap();
    let after_boundary = s.history_summary();
    s.end_typing_run(s.context()).unwrap();
    assert_eq!(s.history_summary(), after_boundary);
    assert!(!s.history_summary().typing_active);
    assert_eq!(s.history_summary().undo_groups, 1);
    assert_eq!(s.undo_top(), Some(group));
    assert_eq!(s.history_summary().logical_bytes, summary.logical_bytes);
    assert_eq!(s.context().base_revision, rev(2));
    assert!(Arc::ptr_eq(held.view(), s.revisioned_snapshot().view()));
    assert!(Arc::ptr_eq(
        &h,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        &q,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    append(&mut s, 7, "+", intent);
    assert_eq!(s.history_summary().undo_groups, 2);
    let first = restored(s.undo(s.context()).unwrap());
    assert_selection(&s, &first, 7);
    assert_eq!(text(&s, "P1"), "alpha!?");
    assert_eq!(s.history_summary().redo_groups, 1);
    let second = restored(s.undo(s.context()).unwrap());
    assert_selection(&s, &second, 5);
    assert_eq!(text(&s, "P1"), "alpha");
    assert_eq!(s.history_summary().redo_groups, 2);
    assert_eq!(s.redo_top(), Some(group));
    let r = restored(s.redo(s.context()).unwrap());
    assert_selection(&s, &r, 7);
    assert_eq!(text(&s, "P1"), "alpha!?");
    assert_eq!(s.history_summary().redo_groups, 1);
    let last = restored(s.redo(s.context()).unwrap());
    assert_selection(&s, &last, 8);
    assert_eq!(text(&s, "P1"), "alpha!?+");
    let last = restored(s.undo(s.context()).unwrap());
    assert_selection(&s, &last, 7);
    assert_eq!(text(&s, "P1"), "alpha!?");
    append(&mut s, 7, ".", HistoryIntent::Command);
    assert_eq!(text(&s, "P1"), "alpha!?.");
    assert_eq!(s.history_summary().redo_groups, 0);
    assert!(s.redo_top().is_none());
    assert!(matches!(
        s.redo(s.context()).unwrap(),
        UndoOutcome::EmptyHistory { barrier: None, .. }
    ));
    // External changed intent creates a real barrier, not an inferred UI state.
    append(&mut s, 8, "e", HistoryIntent::External);
    let barrier = s.history_summary().barrier.unwrap();
    assert_eq!(barrier.reason, HistoryBarrierReason::ExternalChange);
    assert_eq!(barrier.revision, s.context().base_revision);
    assert_eq!(s.history_summary().undo_groups, 0);
    assert!(
        matches!(s.undo(s.context()).unwrap(),UndoOutcome::EmptyHistory{barrier:Some(x),..} if x==barrier)
    );
}

#[test]
fn projected_new_nested_edit_refusal_keeps_true_history_empty_and_projection_unchanged() {
    let mut s = session(300);
    let held = s.revisioned_snapshot();
    let initial = s.context();
    let summary = s.history_summary();
    let selection = caret(&s, 5);
    let result = s.apply_with_history(
        TransactionBatch {
            context: initial.clone(),
            operations: vec![
                Operation::Insert {
                    parent: Parent::Block(id("G1")),
                    index: 1,
                    block: Block::group(id("G3"), vec![]),
                },
                Operation::Insert {
                    parent: Parent::Block(id("G3")),
                    index: 0,
                    block: Block::paragraph(id("P3"), "solar ink".into()),
                },
            ],
        },
        selection,
        HistoryIntent::Command,
    );
    assert!(matches!(
        result,
        Err(ProjectedTransactionError::Projection(
            solace_core::projection_budget::ProjectionAdmissionError::LimitExceeded {
                maximum: 300
            }
        ))
    ));
    assert_same_context(&s.context(), &initial);
    assert!(Arc::ptr_eq(held.view(), s.revisioned_snapshot().view()));
    assert_eq!(s.projection_bytes(), 248);
    assert_eq!(s.history_summary(), summary);
    assert!(s.undo_top().is_none() && s.redo_top().is_none());
    assert!(
        s.history_handoffs().entries().is_empty() && s.outbound_handoffs().entries().is_empty()
    );
    assert!(!s.is_retired_id(&id("G3")) && !s.is_retired_id(&id("P3")));
    assert!(matches!(
        s.undo(s.context()).unwrap(),
        UndoOutcome::EmptyHistory { barrier: None, .. }
    ));
    assert!(Arc::ptr_eq(held.view(), s.revisioned_snapshot().view()));
}

#[test]
fn default_projected_history_restores_actual_lost_selection_without_fake_caret() {
    let mut s = session(301);
    let original = s.revisioned_snapshot();
    let before = s.context();
    let deleted = apply(
        &mut s,
        vec![Operation::Delete {
            target: DeletionTarget::Block(id("P1")),
        }],
        5,
        HistoryIntent::Command,
    );
    let lost = deleted.selection();
    let SelectionMapping::Unresolved(selection) = lost.mapping() else {
        panic!("real deleted endpoint loss")
    };
    assert_eq!(selection.affected().len(), 1);
    assert_eq!(selection.affected()[0].role, EndpointRole::Caret);
    assert_eq!(
        selection.affected()[0].reason,
        UnresolvedReason::DeletedBlock
    );
    assert!(selection.surviving().is_none());
    assert!(matches!(
        lost.request_for_context(&s.context()),
        Err(SelectionCarryError::Unresolved)
    ));
    assert!(s.is_retired_id(&id("P1")));
    let after = s.revisioned_snapshot();
    let prior_loss = lost.mapping().clone();
    let undo = restored(s.undo(s.context()).unwrap());
    assert_replay(&s, &undo, HistoryDirection::Undo, 1, 2);
    assert_selection(&s, &undo, 5);
    assert!(!s.is_retired_id(&id("P1")));
    same_model(original.view(), s.revisioned_snapshot().view());
    assert!(matches!(
        undo.selection().request_for_context(&before),
        Err(SelectionCarryError::MappingUnavailable)
    ));
    let redo = restored(s.redo(s.context()).unwrap());
    assert_replay(&s, &redo, HistoryDirection::Redo, 2, 3);
    assert_eq!(redo.selection().mapping(), &prior_loss);
    assert_same_context(redo.selection().context(), &s.context());
    assert!(matches!(
        redo.selection().request_for_context(&s.context()),
        Err(SelectionCarryError::Unresolved)
    ));
    assert!(s.is_retired_id(&id("P1")));
    same_model(after.view(), s.revisioned_snapshot().view());
}
