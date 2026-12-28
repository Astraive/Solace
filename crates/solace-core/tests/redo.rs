//! CORE-024 actual native replay from independently authored QA redo plan v1.
//! No mocked history, selection, or handoff; physical IME behavior is outside this test.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::ChangeSetUnavailable,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    property_edits::PropertyChange,
    redo::RedoOutcome,
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{
        AnchorRequest, EndpointRole, MappedEndpoint, SelectionMapping, SelectionProjection,
        SelectionRequest, UnresolvedReason,
    },
    text_offsets::{Affinity, LogicalDirection, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, OutboundGap, TransactionBatch, TransactionContext,
        TransactionError, TransactionOutcome, TransactionSession,
    },
    undo::{
        HistoryBarrierReason, HistoryDirection, HistoryGroupInfo, HistoryIntent, HistorySummary,
        UndoOutcome,
    },
};
use std::sync::Arc;

fn bid(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn parent(s: &str) -> Parent {
    Parent::Block(bid(s))
}
fn plain(s: &str) -> RichText {
    RichText::try_new(s.into(), vec![]).unwrap()
}
fn group(id: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|id| bid(id)).collect(),
        text: None,
    }
}
fn paragraph(id: &str, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(text),
    }
}
fn heading(id: &str, level: i64, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(text),
    }
}
fn admit(
    document: &str,
    roots: &[&str],
    blocks: Vec<SchemaBlockInput>,
) -> Arc<SchemaBoundSnapshot> {
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new(document).unwrap(),
            Revision::initial(),
            roots.iter().map(|id| bid(id)).collect(),
            blocks,
        )
        .ok()
        .unwrap()
        .snapshot()
}
fn doc_h() -> Arc<SchemaBoundSnapshot> {
    admit(
        "doc-h",
        &["G1", "G2"],
        vec![
            paragraph("P2", plain("keep")),
            group("G1", &["P1"]),
            group("G2", &["P2"]),
            paragraph("P1", plain("a")),
        ],
    )
}
fn deleted_anchor_doc() -> Arc<SchemaBoundSnapshot> {
    admit(
        "redo-deleted-anchor",
        &["L", "R"],
        vec![paragraph("R", plain("keep")), paragraph("L", plain("xyz"))],
    )
}
fn mixed_doc() -> Arc<SchemaBoundSnapshot> {
    let rich = RichText::try_new(
        "Ae\u{301}👩‍💻Z".into(),
        vec![
            MarkSpan::new(1, 15, Mark::Bold),
            MarkSpan::new(4, 16, Mark::Emphasis),
        ],
    )
    .unwrap();
    admit(
        "qa-txn-document",
        &["G1", "G2", "H1"],
        vec![
            paragraph("D1", plain("gone")),
            group("G1", &["P1", "P2"]),
            paragraph("P2", plain("keep")),
            group("D", &["D1"]),
            paragraph("P1", rich),
            heading("H1", 2, plain("Notes")),
            group("G2", &["P3", "D"]),
            paragraph("P3", plain("solar")),
        ],
    )
}
fn replace(id: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: bid(id),
        start_byte,
        end_byte,
        text: text.into(),
    }
}
fn mixed_ops() -> Vec<Operation> {
    use solace_core::block_deletion::DeletionTarget;
    use solace_core::block_moves::MoveTarget;
    vec![
        replace("P3", 0, 5, "lunar"),
        Operation::Insert {
            parent: parent("G1"),
            index: 1,
            block: Block::paragraph(bid("P4"), "X".into()),
        },
        Operation::EditMark {
            target: bid("P4"),
            start_byte: 0,
            end_byte: 1,
            mark: "bold".into(),
            action: MarkEditAction::Apply,
        },
        Operation::Split {
            target: bid("P1"),
            split_byte: 4,
            new_id: bid("P1b"),
            second_type: BlockType::Paragraph,
        },
        Operation::Move {
            target: MoveTarget::Block(bid("P1b")),
            parent: parent("G2"),
            index: 1,
        },
        Operation::Join {
            left: bid("P3"),
            right: bid("P1b"),
            survivor: bid("P3"),
        },
        Operation::UpdateProperties {
            target: bid("H1"),
            patch: vec![PropertyChange::Set {
                key: "level".into(),
                value: PropertyValue::Integer(4),
            }],
        },
        Operation::Delete {
            target: DeletionTarget::Block(bid("D")),
        },
        Operation::EditMark {
            target: bid("P4"),
            start_byte: 0,
            end_byte: 1,
            mark: "bold".into(),
            action: MarkEditAction::Remove,
        },
    ]
}
fn anchor(context: &TransactionContext, id: &str, byte: i64, affinity: Affinity) -> AnchorRequest {
    AnchorRequest::new(
        context.clone(),
        bid(id),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        affinity,
    )
}
fn caret(
    context: &TransactionContext,
    id: &str,
    byte: i64,
    affinity: Affinity,
) -> SelectionRequest {
    SelectionRequest::Caret(anchor(context, id, byte, affinity))
}
fn backward_mixed_range(context: &TransactionContext) -> SelectionRequest {
    SelectionRequest::Range {
        anchor: anchor(context, "D1", 2, Affinity::Before),
        focus: anchor(context, "P2", 1, Affinity::After),
    }
}
fn same_context(actual: &TransactionContext, expected: &TransactionContext) {
    assert!(actual.same_lineage(expected));
    assert_eq!(actual.document_id, expected.document_id);
    assert_eq!(actual.base_revision, expected.base_revision);
    assert_eq!(actual.schema_identity, expected.schema_identity);
    assert_eq!(actual.validation_profile, expected.validation_profile);
}
fn endpoint(endpoint: &MappedEndpoint, id: &str, byte: u32, affinity: Affinity) {
    assert_eq!(endpoint.block_id(), &bid(id));
    assert_eq!(endpoint.byte_offset(), byte);
    assert_eq!(endpoint.affinity(), affinity);
}
fn mapped_caret(
    selection: &SelectionProjection,
    context: &TransactionContext,
    id: &str,
    byte: u32,
    affinity: Affinity,
) {
    same_context(selection.context(), context);
    match selection.mapping() {
        SelectionMapping::MappedCaret(c) => endpoint(c, id, byte, affinity),
        _ => panic!("expected actual historical mapped caret at current revision"),
    }
}
fn mixed_before_range(selection: &SelectionProjection, context: &TransactionContext) {
    same_context(selection.context(), context);
    let SelectionMapping::MappedRange(range) = selection.mapping() else {
        panic!("expected backward range")
    };
    assert_eq!(range.direction(), LogicalDirection::Backward);
    endpoint(range.anchor(), "D1", 2, Affinity::Before);
    endpoint(range.focus(), "P2", 1, Affinity::After);
    endpoint(range.normalized_start(), "P2", 1, Affinity::After);
    endpoint(range.normalized_end(), "D1", 2, Affinity::Before);
}
fn mixed_after_unresolved(selection: &SelectionProjection, context: &TransactionContext) {
    same_context(selection.context(), context);
    let SelectionMapping::Unresolved(unresolved) = selection.mapping() else {
        panic!("expected exact unresolved marker")
    };
    assert_eq!(unresolved.affected().len(), 1);
    assert_eq!(unresolved.affected()[0].role, EndpointRole::Anchor);
    assert_eq!(
        unresolved.affected()[0].reason,
        UnresolvedReason::DeletedAncestor
    );
    let (role, surviving) = unresolved
        .surviving()
        .expect("diagnostic surviving focus only");
    assert_eq!(role, EndpointRole::Focus);
    endpoint(surviving, "P2", 1, Affinity::After);
}
fn deleted_after_unresolved(selection: &SelectionProjection, context: &TransactionContext) {
    same_context(selection.context(), context);
    let SelectionMapping::Unresolved(unresolved) = selection.mapping() else {
        panic!("expected recorded deleted caret unresolved")
    };
    assert_eq!(unresolved.affected().len(), 1);
    assert_eq!(unresolved.affected()[0].role, EndpointRole::Caret);
    assert_eq!(
        unresolved.affected()[0].reason,
        UnresolvedReason::DeletedBlock
    );
    assert!(unresolved.surviving().is_none());
}
type SemanticRow = (
    String,
    BlockType,
    BlockProperties,
    Vec<BlockId>,
    Option<RichText>,
    Parent,
);
fn fingerprint(snapshot: &SchemaBoundSnapshot) -> (Vec<BlockId>, Vec<SemanticRow>) {
    (
        snapshot.root_child_ids().to_vec(),
        snapshot
            .blocks()
            .iter()
            .map(|b| {
                let indexed = snapshot.model().lookup(b.id()).unwrap();
                assert!(std::ptr::eq(indexed, b));
                let p = snapshot.model().parent_of(b.id()).unwrap();
                assert!(
                    snapshot
                        .model()
                        .ordered_children(p)
                        .unwrap()
                        .contains(b.id())
                );
                (
                    b.id().as_str().into(),
                    b.block_type(),
                    b.properties(),
                    b.child_ids().to_vec(),
                    b.rich_text().cloned(),
                    p.clone(),
                )
            })
            .collect(),
    )
}
fn expected_doc_h(snapshot: &SchemaBoundSnapshot, text: &str, moved: bool) {
    let g1 = snapshot.model().lookup(&bid("G1")).unwrap();
    let g2 = snapshot.model().lookup(&bid("G2")).unwrap();
    assert_eq!(snapshot.root_child_ids(), &[bid("G1"), bid("G2")]);
    if moved {
        assert!(g1.child_ids().is_empty());
        assert_eq!(g2.child_ids(), &[bid("P1"), bid("P2")]);
    } else {
        assert_eq!(g1.child_ids(), &[bid("P1")]);
        assert_eq!(g2.child_ids(), &[bid("P2")]);
    }
    assert_eq!(
        snapshot.model().lookup(&bid("P1")).unwrap().rich_text(),
        Some(&plain(text))
    );
    assert_eq!(
        snapshot.model().lookup(&bid("P2")).unwrap().rich_text(),
        Some(&plain("keep"))
    );
}
fn literal_text_runs(
    snapshot: &SchemaBoundSnapshot,
    id: &str,
    text: &str,
    expected: &[(usize, usize, &[Mark])],
) {
    let rich = snapshot
        .model()
        .lookup(&bid(id))
        .unwrap()
        .rich_text()
        .unwrap();
    assert_eq!(rich.text(), text);
    let actual = rich
        .runs()
        .iter()
        .map(|run| {
            (
                run.start_byte(),
                run.end_byte(),
                run.marks().iter().collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let expected = expected
        .iter()
        .map(|(start, end, marks)| (*start, *end, marks.to_vec()))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "literal independent mark runs for {id}");
}
fn expected_mixed_before(snapshot: &SchemaBoundSnapshot) {
    literal_text_runs(
        snapshot,
        "P1",
        "Ae\u{301}👩‍💻Z",
        &[
            (1, 4, &[Mark::Bold]),
            (4, 15, &[Mark::Bold, Mark::Emphasis]),
            (15, 16, &[Mark::Emphasis]),
        ],
    );
    for (id, text) in [
        ("P2", "keep"),
        ("P3", "solar"),
        ("D1", "gone"),
        ("H1", "Notes"),
    ] {
        literal_text_runs(snapshot, id, text, &[]);
    }
}
fn expected_mixed_after(snapshot: &SchemaBoundSnapshot) {
    // Compare literal byte endpoints and exact mark sets, not only an
    // expected RichText constructed with the same product normalizer.
    literal_text_runs(snapshot, "P1", "Ae\u{301}", &[(1, 4, &[Mark::Bold])]);
    literal_text_runs(
        snapshot,
        "P3",
        "lunar👩‍💻Z",
        &[
            (5, 16, &[Mark::Bold, Mark::Emphasis]),
            (16, 17, &[Mark::Emphasis]),
        ],
    );
    for (id, text) in [("P4", "X"), ("P2", "keep"), ("H1", "Notes")] {
        literal_text_runs(snapshot, id, text, &[]);
    }

    assert_eq!(
        snapshot.root_child_ids(),
        &[bid("G1"), bid("G2"), bid("H1")]
    );
    assert_eq!(
        snapshot
            .blocks()
            .iter()
            .map(|b| b.id().as_str())
            .collect::<Vec<_>>(),
        ["G1", "P1", "P4", "P2", "G2", "P3", "H1"]
    );
    assert_eq!(
        snapshot.model().lookup(&bid("G1")).unwrap().child_ids(),
        &[bid("P1"), bid("P4"), bid("P2")]
    );
    assert_eq!(
        snapshot.model().lookup(&bid("G2")).unwrap().child_ids(),
        &[bid("P3")]
    );
    assert_eq!(
        snapshot.model().lookup(&bid("P1")).unwrap().rich_text(),
        Some(
            &RichText::try_new("Ae\u{301}".into(), vec![MarkSpan::new(1, 4, Mark::Bold)]).unwrap()
        )
    );
    assert_eq!(
        snapshot.model().lookup(&bid("P3")).unwrap().rich_text(),
        Some(
            &RichText::try_new(
                "lunar👩‍💻Z".into(),
                vec![
                    MarkSpan::new(5, 16, Mark::Bold),
                    MarkSpan::new(5, 17, Mark::Emphasis)
                ]
            )
            .unwrap()
        )
    );
    assert_eq!(
        snapshot.model().lookup(&bid("P4")).unwrap().rich_text(),
        Some(&plain("X"))
    );
    assert_eq!(
        snapshot.model().lookup(&bid("P2")).unwrap().rich_text(),
        Some(&plain("keep"))
    );
    assert_eq!(
        snapshot.model().lookup(&bid("H1")).unwrap().properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(4).unwrap()
        }
    );
    assert_eq!(
        snapshot.model().lookup(&bid("H1")).unwrap().rich_text(),
        Some(&plain("Notes"))
    );
}

fn moved(target: &str, p: &str, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(bid(target)),
        parent: parent(p),
        index,
    }
}
fn insert(id: &str, p: &str, index: usize, text: &str) -> Operation {
    Operation::Insert {
        parent: parent(p),
        index,
        block: Block::paragraph(bid(id), text.into()),
    }
}
fn deleted(id: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(bid(id)),
    }
}
fn mark(target: &str, start_byte: i64, end_byte: i64, name: &str) -> Operation {
    Operation::EditMark {
        target: bid(target),
        start_byte,
        end_byte,
        mark: name.into(),
        action: MarkEditAction::Apply,
    }
}
fn commit(
    s: &mut TransactionSession,
    ops: Vec<Operation>,
    selection: SelectionRequest,
    intent: HistoryIntent,
) -> solace_core::selection_mapping::SelectionTransactionOutcome {
    let context = s.context();
    let result = s
        .apply_with_history(
            TransactionBatch {
                context: context.clone(),
                operations: ops,
            },
            selection,
            intent,
        )
        .unwrap();
    let TransactionOutcome::Changed(receipt) = result.transaction() else {
        panic!("expected changed")
    };
    same_context(receipt.context(), &context);
    assert_eq!(
        receipt.revision(),
        context.base_revision.checked_next().unwrap()
    );
    assert_eq!(s.snapshot().revision(), receipt.revision());
    assert!(receipt.history_replay().is_none());
    assert!(receipt.change_set().is_ok());
    result
}
fn undo(s: &mut TransactionSession) -> solace_core::selection_mapping::SelectionTransactionOutcome {
    let UndoOutcome::Restored(result) = s.undo(s.context()).unwrap() else {
        panic!("expected undo")
    };
    result
}
fn redo(s: &mut TransactionSession) -> solace_core::selection_mapping::SelectionTransactionOutcome {
    let RedoOutcome::Restored(result) = s.redo(s.context()).unwrap() else {
        panic!("expected redo")
    };
    result
}
fn assert_replay(
    s: &TransactionSession,
    prior: &TransactionContext,
    result: &solace_core::selection_mapping::SelectionTransactionOutcome,
    direction: HistoryDirection,
    counts: (usize, usize),
    ids: &[&str],
    root: bool,
) {
    let TransactionOutcome::Changed(receipt) = result.transaction() else {
        panic!("expected replay transition")
    };
    same_context(receipt.context(), prior);
    assert_eq!(
        receipt.revision(),
        prior.base_revision.checked_next().unwrap()
    );
    assert_eq!(receipt.revision(), s.snapshot().revision());
    same_context(result.selection().context(), &s.context());
    assert!(receipt.effects().is_empty());
    assert!(matches!(
        receipt.change_set(),
        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    ));
    let facts = receipt.history_replay().unwrap();
    assert_eq!(facts.direction(), direction);
    assert_eq!((facts.transaction_count(), facts.record_count()), counts);
    assert_eq!(facts.root_touched(), root);
    let mut actual = facts
        .affected_ids()
        .iter()
        .map(|id| id.as_str())
        .collect::<Vec<_>>();
    actual.sort_unstable();
    let mut expected = ids.to_vec();
    expected.sort_unstable();
    assert_eq!(actual, expected);
    assert!(receipt.handoff_charge().unwrap() > 0);
    // All replay fixtures here have bounded preceding handoffs. Specialized
    // replay itself must neither lose the receipt nor manufacture a gap.
    // Both metadata consumers see the exact committed Arc and must recover
    // through a resnapshot rather than accept a fabricated empty delta.
    assert_eq!(s.outbound_handoffs().gap(), None);
    for queued in [
        s.history_handoffs().entries().back().unwrap(),
        s.outbound_handoffs().entries().back().unwrap(),
    ] {
        assert!(Arc::ptr_eq(receipt, queued));
        assert!(matches!(
            queued.change_set(),
            Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
        ));
    }
}
struct ExactState {
    snapshot: Arc<SchemaBoundSnapshot>,
    context: TransactionContext,
    summary: HistorySummary,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    history: Vec<Arc<CommittedTransition>>,
    outbound: Vec<Arc<CommittedTransition>>,
    history_bytes: usize,
    outbound_bytes: usize,
    history_barrier: Option<Revision>,
    evicted_through: Option<Revision>,
    gap: Option<OutboundGap>,
    retired: Vec<(&'static str, bool)>,
}
impl ExactState {
    fn read(s: &TransactionSession, ids: &[&'static str]) -> Self {
        Self {
            snapshot: s.snapshot(),
            context: s.context(),
            summary: s.history_summary(),
            undo: s.undo_top(),
            redo: s.redo_top(),
            history: s.history_handoffs().entries().iter().cloned().collect(),
            outbound: s.outbound_handoffs().entries().iter().cloned().collect(),
            history_bytes: s.history_handoffs().byte_charge(),
            outbound_bytes: s.outbound_handoffs().byte_charge(),
            history_barrier: s.history_handoffs().barrier(),
            evicted_through: s.history_handoffs().evicted_through(),
            gap: s.outbound_handoffs().gap(),
            retired: ids
                .iter()
                .map(|id| (*id, s.is_retired_id(&bid(id))))
                .collect(),
        }
    }
    fn unchanged(&self, s: &TransactionSession) {
        assert!(Arc::ptr_eq(&self.snapshot, &s.snapshot()));
        same_context(&s.context(), &self.context);
        assert_eq!(s.history_summary(), self.summary);
        assert_eq!(s.undo_top(), self.undo);
        assert_eq!(s.redo_top(), self.redo);
        assert_eq!(s.history_handoffs().entries().len(), self.history.len());
        assert_eq!(s.outbound_handoffs().entries().len(), self.outbound.len());
        for (a, b) in self.history.iter().zip(s.history_handoffs().entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (a, b) in self.outbound.iter().zip(s.outbound_handoffs().entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        assert_eq!(s.history_handoffs().byte_charge(), self.history_bytes);
        assert_eq!(s.outbound_handoffs().byte_charge(), self.outbound_bytes);
        assert_eq!(s.history_handoffs().barrier(), self.history_barrier);
        assert_eq!(s.history_handoffs().evicted_through(), self.evicted_through);
        assert_eq!(s.outbound_handoffs().gap(), self.gap);
        for (id, retired) in &self.retired {
            assert_eq!(s.is_retired_id(&bid(id)), *retired);
        }
    }
}
fn empty_redo(s: &mut TransactionSession) {
    let state = ExactState::read(s, &["P1", "P2", "P3", "L", "D1"]);
    let RedoOutcome::EmptyHistory { context, barrier } = s.redo(s.context()).unwrap() else {
        panic!("expected exhausted redo")
    };
    same_context(&context, &state.context);
    assert_eq!(barrier, state.summary.barrier);
    state.unchanged(s);
}
fn stack_counts(s: &TransactionSession, undo: usize, redo: usize, bytes: usize) {
    let h = s.history_summary();
    assert_eq!(
        (h.undo_groups, h.redo_groups, h.logical_bytes),
        (undo, redo, bytes)
    );
}
#[test]
fn mixed_nine_operation_forward_replays_exact_ids_marks_and_recorded_unresolved_after() {
    let mut s = TransactionSession::new(mixed_doc());
    let base = s.snapshot();
    expected_mixed_before(&base);
    empty_redo(&mut s);
    let selection = backward_mixed_range(&s.context());
    let result = commit(&mut s, mixed_ops(), selection, HistoryIntent::Command);
    expected_mixed_after(&s.snapshot());
    mixed_after_unresolved(result.selection(), &s.context());
    let final_state = s.snapshot();
    let group = s.undo_top().unwrap();
    assert_eq!(group.transactions, 1);
    let charge = group.logical_bytes;
    stack_counts(&s, 1, 0, charge);
    let change = s
        .resolve_selection(caret(&s.context(), "H1", 2, Affinity::Before))
        .unwrap();
    mapped_caret(&change, &s.context(), "H1", 2, Affinity::Before);
    s.end_typing_run(s.context()).unwrap();
    let prior = s.context();
    let result = undo(&mut s);
    assert_replay(
        &s,
        &prior,
        &result,
        HistoryDirection::Undo,
        (1, 9),
        &["D", "D1", "G1", "G2", "H1", "P1", "P1b", "P3", "P4"],
        false,
    );
    assert_eq!(fingerprint(&s.snapshot()), fingerprint(&base));
    mixed_before_range(result.selection(), &s.context());
    expected_mixed_before(&s.snapshot());
    assert_eq!(s.redo_top(), Some(group));
    stack_counts(&s, 0, 1, charge);
    assert!(s.is_retired_id(&bid("P4")));
    assert!(s.is_retired_id(&bid("P1b")));
    assert!(!s.is_retired_id(&bid("D1")));
    let host = s
        .resolve_selection(caret(&s.context(), "P3", 1, Affinity::After))
        .unwrap();
    mapped_caret(&host, &s.context(), "P3", 1, Affinity::After);
    let prior = s.context();
    let result = redo(&mut s);
    assert_replay(
        &s,
        &prior,
        &result,
        HistoryDirection::Redo,
        (1, 9),
        &["D", "D1", "G1", "G2", "H1", "P1", "P1b", "P3", "P4"],
        false,
    );
    expected_mixed_after(&s.snapshot());
    mixed_after_unresolved(result.selection(), &s.context());
    assert_eq!(fingerprint(&s.snapshot()), fingerprint(&final_state));
    assert_eq!(s.undo_top(), Some(group));
    stack_counts(&s, 1, 0, charge);
    for id in ["D", "D1", "P1b"] {
        assert!(s.is_retired_id(&bid(id)));
    }
    assert!(!s.is_retired_id(&bid("P4")));
    empty_redo(&mut s);
    let prior = s.context();
    let r = undo(&mut s);
    assert_replay(
        &s,
        &prior,
        &r,
        HistoryDirection::Undo,
        (1, 9),
        &["D", "D1", "G1", "G2", "H1", "P1", "P1b", "P3", "P4"],
        false,
    );
    mixed_before_range(r.selection(), &s.context());
    expected_mixed_before(&s.snapshot());
    let prior = s.context();
    let r = redo(&mut s);
    assert_replay(
        &s,
        &prior,
        &r,
        HistoryDirection::Redo,
        (1, 9),
        &["D", "D1", "G1", "G2", "H1", "P1", "P1b", "P3", "P4"],
        false,
    );
    mixed_after_unresolved(r.selection(), &s.context());
    assert_eq!(s.undo_top(), Some(group));
    expected_mixed_after(&s.snapshot());
    stack_counts(&s, 1, 0, charge);
    // Both old immutable views remain independently readable with original revisions/payloads.
    assert_eq!(base.revision(), Revision::initial());
    expected_mixed_after(&final_state);
    assert_eq!(
        base.model().lookup(&bid("P3")).unwrap().text(),
        Some("solar")
    );
}
struct Seed {
    session: TransactionSession,
    typing: HistoryGroupInfo,
    movement: HistoryGroupInfo,
    charge: usize,
    stale: TransactionContext,
}
fn seed_undone() -> Seed {
    let mut s = TransactionSession::new(doc_h());
    let base = s.snapshot();
    for (byte, ch) in [(1, "b"), (2, "c")] {
        let selection = caret(&s.context(), "P1", byte, Affinity::After);
        let r = commit(
            &mut s,
            vec![replace("P1", byte, byte, ch)],
            selection,
            HistoryIntent::Typing { run: 1 },
        );
        mapped_caret(
            r.selection(),
            &s.context(),
            "P1",
            (byte + 1) as u32,
            Affinity::After,
        );
    }
    let typing = s.undo_top().unwrap();
    assert_eq!(typing.transactions, 2);
    assert_eq!(s.history_summary().undo_groups, 1);
    let selection = caret(&s.context(), "P1", 3, Affinity::After);
    commit(
        &mut s,
        vec![moved("P1", "G2", 0)],
        selection,
        HistoryIntent::Command,
    );
    expected_doc_h(&s.snapshot(), "abc", true);
    let movement = s.undo_top().unwrap();
    assert_eq!(movement.transactions, 1);
    let charge = typing.logical_bytes + movement.logical_bytes;
    stack_counts(&s, 2, 0, charge);
    let prior = s.context();
    let r = undo(&mut s);
    assert_replay(
        &s,
        &prior,
        &r,
        HistoryDirection::Undo,
        (1, 1),
        &["G1", "G2", "P1"],
        false,
    );
    expected_doc_h(&s.snapshot(), "abc", false);
    mapped_caret(r.selection(), &s.context(), "P1", 3, Affinity::After);
    let stale = s.context();
    let r = undo(&mut s);
    assert_replay(
        &s,
        &stale,
        &r,
        HistoryDirection::Undo,
        (2, 2),
        &["P1"],
        false,
    );
    assert_eq!(fingerprint(&s.snapshot()), fingerprint(&base));
    mapped_caret(r.selection(), &s.context(), "P1", 1, Affinity::After);
    assert_eq!(s.redo_top(), Some(typing));
    stack_counts(&s, 0, 2, charge);
    Seed {
        session: s,
        typing,
        movement,
        charge,
        stale,
    }
}
fn redo_typing(seed: &mut Seed) {
    let s = &mut seed.session;
    let prior = s.context();
    let before = s.snapshot();
    let r = redo(s);
    assert_replay(
        s,
        &prior,
        &r,
        HistoryDirection::Redo,
        (2, 2),
        &["P1"],
        false,
    );
    mapped_caret(r.selection(), &s.context(), "P1", 3, Affinity::After);
    expected_doc_h(&s.snapshot(), "abc", false);
    expected_doc_h(&before, "a", false);
    assert_eq!(s.undo_top(), Some(seed.typing));
    assert_eq!(s.redo_top(), Some(seed.movement));
    stack_counts(s, 1, 1, seed.charge);
}
#[test]
fn redo_lifo_moves_same_charged_groups_and_one_revision_for_two_typing_transactions() {
    let mut seed = seed_undone();
    redo_typing(&mut seed);
    let s = &mut seed.session;
    let prior = s.context();
    let r = redo(s);
    assert_replay(
        s,
        &prior,
        &r,
        HistoryDirection::Redo,
        (1, 1),
        &["G1", "G2", "P1"],
        false,
    );
    expected_doc_h(&s.snapshot(), "abc", true);
    mapped_caret(r.selection(), &s.context(), "P1", 3, Affinity::After);
    assert_eq!(s.undo_top(), Some(seed.movement));
    stack_counts(s, 2, 0, seed.charge);
    assert_eq!(s.history_handoffs().entries().len(), 7);
    empty_redo(s);
}
fn assert_rejection<T>(
    result: Result<T, TransactionError>,
    class: &str,
    reason: &str,
    index: Option<usize>,
) {
    let Err(TransactionError::Rejected(diagnostic)) = result else {
        panic!("expected typed refusal")
    };
    assert_eq!(diagnostic.class(), class);
    assert_eq!(diagnostic.reason(), reason);
    assert_eq!(diagnostic.operation_index(), index);
}
#[test]
fn valid_nochange_and_rejected_batches_or_stale_replay_preserve_actual_redo_stack_and_handoffs() {
    for ops in [
        vec![],
        vec![moved("P1", "G1", 0)],
        vec![replace("P1", 1, 1, "x"), replace("P1", 1, 2, "")],
        vec![insert("P3", "G1", 1, "note"), deleted("P3")],
    ] {
        let mut seed = seed_undone();
        let s = &mut seed.session;
        let state = ExactState::read(s, &["P1", "P2", "P3"]);
        let context = s.context();
        let result = s
            .apply_with_history(
                TransactionBatch {
                    context: context.clone(),
                    operations: ops,
                },
                caret(&context, "P1", 1, Affinity::After),
                HistoryIntent::Command,
            )
            .unwrap();
        let TransactionOutcome::NoChange {
            context: unchanged,
            revision,
        } = result.transaction()
        else {
            panic!("expected legal nochange")
        };
        same_context(unchanged, &context);
        assert_eq!(*revision, context.base_revision);
        state.unchanged(s);
        redo_typing(&mut seed);
    }
    for (ops, class, reason, index) in [
        (
            vec![replace("P1", 1, 1, "x"), insert("P2", "G1", 1, "duplicate")],
            "invalid-target",
            "duplicate-block-id",
            1,
        ),
        (
            vec![replace("P1", 1, 1, "x"), mark("P1", 0, 1, "not-a-mark")],
            "schema-mismatch",
            "unknown-mark",
            1,
        ),
    ] {
        let mut seed = seed_undone();
        let s = &mut seed.session;
        let state = ExactState::read(s, &["P1", "P2", "P3"]);
        let context = s.context();
        let result = s.apply_with_history(
            TransactionBatch {
                context: context.clone(),
                operations: ops,
            },
            caret(&context, "P1", 1, Affinity::After),
            HistoryIntent::Command,
        );
        assert_rejection(result, class, reason, Some(index));
        state.unchanged(s);
        redo_typing(&mut seed);
    }
    let mut seed = seed_undone();
    let s = &mut seed.session;
    let state = ExactState::read(s, &["P1", "P2"]);
    assert_rejection(
        s.redo(seed.stale.clone()),
        "stale-revision",
        "base-revision-mismatch",
        None,
    );
    state.unchanged(s);
    assert_rejection(
        s.apply(TransactionBatch {
            context: seed.stale.clone(),
            operations: vec![replace("P1", 1, 1, "x")],
        }),
        "stale-revision",
        "base-revision-mismatch",
        None,
    );
    state.unchanged(s);
    // Same document/revision from a distinct lineage is not authority to replay.
    let other = TransactionSession::new(s.snapshot());
    assert_rejection(
        s.redo(other.context()),
        "invalid-target",
        "wrong-document",
        None,
    );
    state.unchanged(s);
    redo_typing(&mut seed);
}
#[test]
fn host_selection_or_cancelled_composition_boundary_does_not_rewrite_history_or_consume_redo() {
    let mut seed = seed_undone();
    let s = &mut seed.session;
    let state = ExactState::read(s, &["P1", "P2"]);
    let current = s.context();
    let selection = s
        .resolve_selection(caret(&current, "P2", 2, Affinity::Before))
        .unwrap();
    mapped_caret(&selection, &current, "P2", 2, Affinity::Before);
    s.end_typing_run(current).unwrap();
    state.unchanged(s);
    // A canceled provisional composition has no core edit request. This tests
    // the actual non-edit run boundary only, not physical IME cancellation.
    s.end_typing_run(s.context()).unwrap();
    state.unchanged(s);
    redo_typing(&mut seed);
}
#[test]
fn accepted_divergence_clears_old_redo_only_after_commit_and_authorized_redo_restores_new_group() {
    let mut seed = seed_undone();
    let s = &mut seed.session;
    let selection = caret(&s.context(), "P1", 1, Affinity::After);
    let r = commit(
        s,
        vec![replace("P1", 1, 1, "é")],
        selection,
        HistoryIntent::CompositionCommit,
    );
    expected_doc_h(&s.snapshot(), "aé", false);
    mapped_caret(r.selection(), &s.context(), "P1", 3, Affinity::After);
    let group = s.undo_top().unwrap();
    stack_counts(s, 1, 0, group.logical_bytes);
    empty_redo(s);

    let mut seed = seed_undone();
    let s = &mut seed.session;
    let selection = caret(&s.context(), "P1", 1, Affinity::After);
    commit(
        s,
        vec![insert("P3", "G1", 1, "note"), mark("P3", 0, 4, "bold")],
        selection,
        HistoryIntent::Command,
    );
    let after = s.snapshot();
    assert_eq!(
        after.model().lookup(&bid("P3")).unwrap().rich_text(),
        Some(&RichText::try_new("note".into(), vec![MarkSpan::new(0, 4, Mark::Bold)]).unwrap())
    );
    let group = s.undo_top().unwrap();
    stack_counts(s, 1, 0, group.logical_bytes);
    empty_redo(s);
    let prior = s.context();
    let r = undo(s);
    assert_replay(
        s,
        &prior,
        &r,
        HistoryDirection::Undo,
        (1, 2),
        &["G1", "P3"],
        false,
    );
    expected_doc_h(&s.snapshot(), "a", false);
    mapped_caret(r.selection(), &s.context(), "P1", 1, Affinity::After);
    let state = ExactState::read(s, &["P3"]);
    assert!(s.is_retired_id(&bid("P3")));
    assert_rejection(
        s.apply(TransactionBatch {
            context: s.context(),
            operations: vec![insert("P3", "G1", 1, "note")],
        }),
        "invalid-target",
        "duplicate-block-id",
        Some(0),
    );
    state.unchanged(s);
    assert_eq!(s.redo_top(), Some(group));
    let prior = s.context();
    let r = redo(s);
    assert_replay(
        s,
        &prior,
        &r,
        HistoryDirection::Redo,
        (1, 2),
        &["G1", "P3"],
        false,
    );
    assert_eq!(fingerprint(&after), fingerprint(&s.snapshot()));
    mapped_caret(r.selection(), &s.context(), "P1", 1, Affinity::After);
    assert!(!s.is_retired_id(&bid("P3")));
    assert_eq!(s.undo_top(), Some(group));
    stack_counts(s, 1, 0, group.logical_bytes);
    empty_redo(s);

    let mut seed = seed_undone();
    let s = &mut seed.session;
    let selection = caret(&s.context(), "P1", 1, Affinity::After);
    commit(
        s,
        vec![deleted("P2"), insert("P2-new", "G2", 0, "keep")],
        selection,
        HistoryIntent::Command,
    );
    let d = s.snapshot();
    assert_eq!(
        d.model().lookup(&bid("G2")).unwrap().child_ids(),
        &[bid("P2-new")]
    );
    assert_eq!(
        d.model().lookup(&bid("P2-new")).unwrap().text(),
        Some("keep")
    );
    assert!(s.is_retired_id(&bid("P2")));
    let group = s.undo_top().unwrap();
    stack_counts(s, 1, 0, group.logical_bytes);
    empty_redo(s);

    let mut seed = seed_undone();
    let s = &mut seed.session;
    let selection = caret(&s.context(), "P1", 1, Affinity::After);
    commit(
        s,
        vec![replace("P1", 0, 1, "z")],
        selection,
        HistoryIntent::External,
    );
    expected_doc_h(&s.snapshot(), "z", false);
    stack_counts(s, 0, 0, 0);
    let barrier = s.history_summary().barrier.unwrap();
    assert_eq!(barrier.reason, HistoryBarrierReason::ExternalChange);
    assert_eq!(barrier.revision, s.snapshot().revision());
    empty_redo(s);
}
#[test]
fn deleted_anchor_redo_preserves_unresolved_after_marker_not_latest_host_caret() {
    let mut s = TransactionSession::new(deleted_anchor_doc());
    let base = s.snapshot();
    let selection = caret(&s.context(), "L", 1, Affinity::After);
    let r = commit(
        &mut s,
        vec![deleted("L")],
        selection,
        HistoryIntent::Command,
    );
    deleted_after_unresolved(r.selection(), &s.context());
    let final_state = s.snapshot();
    let group = s.undo_top().unwrap();
    stack_counts(&s, 1, 0, group.logical_bytes);
    let prior = s.context();
    let r = undo(&mut s);
    assert_replay(&s, &prior, &r, HistoryDirection::Undo, (1, 1), &["L"], true);
    assert_eq!(fingerprint(&s.snapshot()), fingerprint(&base));
    mapped_caret(r.selection(), &s.context(), "L", 1, Affinity::After);
    assert_eq!(s.redo_top(), Some(group));
    stack_counts(&s, 0, 1, group.logical_bytes);
    let state = ExactState::read(&s, &["L", "R"]);
    let current = s.context();
    let selection = s
        .resolve_selection(caret(&current, "R", 2, Affinity::Before))
        .unwrap();
    mapped_caret(&selection, &current, "R", 2, Affinity::Before);
    s.end_typing_run(current).unwrap();
    state.unchanged(&s);
    let prior = s.context();
    let r = redo(&mut s);
    assert_replay(&s, &prior, &r, HistoryDirection::Redo, (1, 1), &["L"], true);
    deleted_after_unresolved(r.selection(), &s.context());
    assert_eq!(fingerprint(&s.snapshot()), fingerprint(&final_state));
    assert!(s.is_retired_id(&bid("L")));
    assert_eq!(s.undo_top(), Some(group));
    stack_counts(&s, 1, 0, group.logical_bytes);
    empty_redo(&mut s);
}

#[test]
fn overbudget_divergence_only_barriers_on_changed_not_tentative_capture_or_net_nochange() {
    // Each replacement has two full 1 MiB before/after text images in both
    // directional charges. Two such records alone reach 8 MiB before their
    // positive ID, row, transaction and group overhead. This is actual
    // bounded core accounting, not an injected synthetic charge.
    let n = 1_048_576;
    let x = "x".repeat(n);
    let y = "y".repeat(n);
    let z = "z".repeat(n);
    let mut s = TransactionSession::new(admit(
        "redo-overbudget",
        &["P1", "P2"],
        vec![paragraph("P1", plain("a")), paragraph("P2", plain(&x))],
    ));
    let selection = caret(&s.context(), "P1", 1, Affinity::After);
    commit(
        &mut s,
        vec![replace("P1", 1, 1, "b")],
        selection,
        HistoryIntent::Command,
    );
    let group = s.undo_top().unwrap();
    undo(&mut s);
    assert_eq!(s.redo_top(), Some(group));
    stack_counts(&s, 0, 1, group.logical_bytes);
    let original = ExactState::read(&s, &["P1", "P2", "missing"]);
    let bound = i64::try_from(n).unwrap();

    let ctx = s.context();
    let result = s
        .apply_with_history(
            TransactionBatch {
                context: ctx.clone(),
                operations: vec![replace("P2", 0, bound, &y), replace("P2", 0, bound, &x)],
            },
            caret(&ctx, "P1", 1, Affinity::After),
            HistoryIntent::Command,
        )
        .unwrap();
    assert!(matches!(
        result.transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    original.unchanged(&s);
    let ctx = s.context();
    let result = s.apply_with_history(
        TransactionBatch {
            context: ctx.clone(),
            operations: vec![
                replace("P2", 0, bound, &y),
                replace("P2", 0, bound, &z),
                deleted("missing"),
            ],
        },
        caret(&ctx, "P1", 1, Affinity::After),
        HistoryIntent::Command,
    );
    assert_rejection(result, "invalid-target", "missing-block", Some(2));
    original.unchanged(&s);
    // Rejected over-limit history capture left the *actual* prior redo
    // usable, not only matching count metadata. Replay then undo once more.
    let prior = s.context();
    let result = redo(&mut s);
    assert_replay(
        &s,
        &prior,
        &result,
        HistoryDirection::Redo,
        (1, 1),
        &["P1"],
        false,
    );
    assert_eq!(s.undo_top(), Some(group));
    assert_eq!(
        s.snapshot().model().lookup(&bid("P1")).unwrap().text(),
        Some("ab")
    );
    undo(&mut s);
    assert_eq!(s.redo_top(), Some(group));
    let ctx = s.context();
    let selection = caret(&ctx, "P1", 1, Affinity::After);
    let result = commit(
        &mut s,
        vec![replace("P2", 0, bound, &y), replace("P2", 0, bound, &z)],
        selection,
        HistoryIntent::Command,
    );
    assert_eq!(
        s.snapshot().revision(),
        ctx.base_revision.checked_next().unwrap()
    );
    assert_eq!(
        s.snapshot().model().lookup(&bid("P2")).unwrap().text(),
        Some(z.as_str())
    );
    mapped_caret(result.selection(), &s.context(), "P1", 1, Affinity::After);
    stack_counts(&s, 0, 0, 0);
    let barrier = s.history_summary().barrier.unwrap();
    assert_eq!(barrier.reason, HistoryBarrierReason::OverBudget);
    assert_eq!(barrier.revision, s.snapshot().revision());
    empty_redo(&mut s);
    assert_eq!(
        original.snapshot.model().lookup(&bid("P2")).unwrap().text(),
        Some(x.as_str())
    );
}
