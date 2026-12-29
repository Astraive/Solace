//! Independent CORE-025 recovery witness. Actual accepted native
//! history/compact records and authority-minted captures, not a mock
//! core or a second production renderer. No host/browser/persistence claim.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::{ChangeContinuityError, ChangeRecord, ChangeSetUnavailable},
    model::{BlockId, BlockProperties, BlockType, DocumentId},
    redo::RedoOutcome,
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{
        AnchorRequest, SelectionMapping, SelectionRequest, SelectionTransactionOutcome,
    },
    snapshot::RevisionedSnapshot,
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, OutboundGap, TransactionBatch, TransactionContext,
        TransactionError, TransactionOutcome, TransactionSession,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistoryIntent, HistorySummary, UndoOutcome},
};
use std::sync::Arc;

fn bid(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn ids(values: &[BlockId]) -> Vec<String> {
    values.iter().map(|v| v.as_str().to_owned()).collect()
}
fn rich(text: &str, runs: Vec<MarkSpan>) -> RichText {
    RichText::try_new(text.to_owned(), runs).unwrap()
}
fn start() -> TransactionSession {
    // Input row order deliberately differs from semantic order. P2 has
    // unrelated decomposed Unicode and a mark, H has typed properties.
    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let rows = vec![
        SchemaBlockInput {
            id: bid("H"),
            block_type: "heading".into(),
            properties: vec![("level".into(), PropertyValue::Integer(2))],
            child_ids: vec![],
            text: Some(rich("Summary", vec![])),
        },
        SchemaBlockInput {
            id: bid("P2"),
            block_type: "paragraph".into(),
            properties: vec![],
            child_ids: vec![],
            text: Some(rich(
                "e\u{301} keep",
                vec![MarkSpan::new(0, 3, Mark::Emphasis)],
            )),
        },
        SchemaBlockInput {
            id: bid("G"),
            block_type: "group".into(),
            properties: vec![],
            child_ids: vec![bid("A"), bid("P2")],
            text: None,
        },
        SchemaBlockInput {
            id: bid("A"),
            block_type: "paragraph".into(),
            properties: vec![],
            child_ids: vec![],
            text: Some(rich("ink", vec![])),
        },
    ];
    let snapshot = schema
        .admit_document(
            DocumentId::new("qa-recovered-history-capture").unwrap(),
            Revision::initial(),
            vec![bid("G"), bid("H")],
            rows,
        )
        .ok()
        .unwrap()
        .snapshot();
    TransactionSession::new(snapshot)
}
fn same_scope(a: &TransactionContext, b: &TransactionContext) -> bool {
    a.same_lineage(b)
        && a.document_id == b.document_id
        && a.schema_identity == b.schema_identity
        && a.validation_profile == b.validation_profile
}
fn same_context(a: &TransactionContext, b: &TransactionContext) {
    assert!(same_scope(a, b));
    assert_eq!(a.base_revision, b.base_revision);
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Row {
    id: String,
    parent: Parent,
    kind: BlockType,
    properties: BlockProperties,
    children: Vec<String>,
    text: Option<String>,
    marks: Vec<(usize, usize, Vec<Mark>)>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Picture {
    roots: Vec<String>,
    rows: Vec<Row>,
}
fn picture(cap: &RevisionedSnapshot) -> Picture {
    assert_eq!(cap.revision(), cap.context().base_revision);
    assert_eq!(cap.revision(), cap.view().revision());
    assert_eq!(&cap.context().document_id, cap.view().model().document_id());
    assert_eq!(&cap.context().schema_identity, cap.view().schema_identity());
    assert_eq!(
        cap.context().validation_profile,
        cap.view().validation_profile()
    );
    Picture {
        roots: ids(cap.view().root_child_ids()),
        rows: cap
            .view()
            .blocks()
            .iter()
            .map(|b| Row {
                id: b.id().as_str().to_owned(),
                parent: cap.view().model().parent_of(b.id()).unwrap().clone(),
                kind: b.block_type(),
                properties: b.properties(),
                children: ids(b.child_ids()),
                text: b.text().map(str::to_owned),
                marks: b
                    .rich_text()
                    .map(|t| {
                        t.runs()
                            .iter()
                            .map(|run| {
                                (
                                    run.start_byte(),
                                    run.end_byte(),
                                    run.marks().iter().collect(),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            })
            .collect(),
    }
}
fn authored(main: &str) -> Picture {
    use BlockProperties::{Empty, Heading};
    Picture {
        roots: vec!["G".into(), "H".into()],
        rows: vec![
            Row {
                id: "G".into(),
                parent: Parent::Root,
                kind: BlockType::Group,
                properties: Empty,
                children: vec!["A".into(), "P2".into()],
                text: None,
                marks: vec![],
            },
            Row {
                id: "A".into(),
                parent: Parent::Block(bid("G")),
                kind: BlockType::Paragraph,
                properties: Empty,
                children: vec![],
                text: Some(main.to_owned()),
                marks: vec![],
            },
            Row {
                id: "P2".into(),
                parent: Parent::Block(bid("G")),
                kind: BlockType::Paragraph,
                properties: Empty,
                children: vec![],
                text: Some("e\u{301} keep".into()),
                marks: vec![(0, 3, vec![Mark::Emphasis])],
            },
            Row {
                id: "H".into(),
                parent: Parent::Root,
                kind: BlockType::Heading,
                properties: Heading {
                    level: solace_core::model::HeadingLevel::new(2).unwrap(),
                },
                children: vec![],
                text: Some("Summary".into()),
                marks: vec![],
            },
        ],
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TestRefusal {
    Specialized,
    NeedsSnapshot,
    WrongCapture,
    WrongBase,
    Unsupported,
}
struct Consumer {
    context: TransactionContext,
    picture: Picture,
    stale: bool,
}
impl Consumer {
    fn new(cap: &RevisionedSnapshot) -> Self {
        Self {
            context: cap.context().clone(),
            picture: picture(cap),
            stale: false,
        }
    }
    fn adopt(&mut self, cap: &RevisionedSnapshot) -> Result<(), TestRefusal> {
        if !same_scope(&self.context, cap.context()) {
            return Err(TestRefusal::WrongCapture);
        }
        *self = Self::new(cap);
        Ok(())
    }
    // Exactly the ordinary ASCII unmarked splice subset used by this
    // fixture: apply the actual emitted borrowed record, not the caller
    // command. Other semantics explicitly need separate qualification.
    fn observe(&mut self, receipt: &CommittedTransition) -> Result<(), TestRefusal> {
        if self.stale {
            return Err(TestRefusal::NeedsSnapshot);
        }
        let change = match receipt.change_set() {
            Ok(v) => v,
            Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot) => {
                self.stale = true;
                return Err(TestRefusal::Specialized);
            }
        };
        if change.check_continuity(&self.context).is_err() {
            self.stale = true;
            return Err(TestRefusal::WrongBase);
        }
        let mut candidate = self.picture.clone();
        let mut records = change.records();
        let Some(ChangeRecord::TextSplice {
            id,
            start_byte,
            end_byte,
            inserted_text,
            mark_adjustments,
        }) = records.next()
        else {
            self.stale = true;
            return Err(TestRefusal::Unsupported);
        };
        if records.next().is_some()
            || !mark_adjustments.is_empty()
            || change.root_list_changed()
            || change.affected_block_ids() != [id.clone()]
        {
            self.stale = true;
            return Err(TestRefusal::Unsupported);
        }
        let Some(row) = candidate.rows.iter_mut().find(|row| row.id == id.as_str()) else {
            self.stale = true;
            return Err(TestRefusal::Unsupported);
        };
        let Some(text) = row.text.as_mut() else {
            self.stale = true;
            return Err(TestRefusal::Unsupported);
        };
        if !row.marks.is_empty()
            || !text.is_ascii()
            || !inserted_text.is_ascii()
            || text.get(start_byte..end_byte).is_none()
        {
            self.stale = true;
            return Err(TestRefusal::Unsupported);
        }
        text.replace_range(start_byte..end_byte, inserted_text);
        self.picture = candidate;
        self.context.base_revision = change.revision();
        Ok(())
    }
}
struct Frozen {
    arc: Arc<SchemaBoundSnapshot>,
    ctx: TransactionContext,
    summary: HistorySummary,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    history: Vec<Arc<CommittedTransition>>,
    out: Vec<Arc<CommittedTransition>>,
    hbytes: usize,
    obytes: usize,
    barrier: Option<Revision>,
    evicted: Option<Revision>,
    gap: Option<OutboundGap>,
}
impl Frozen {
    fn from(s: &TransactionSession) -> Self {
        Self {
            arc: s.snapshot(),
            ctx: s.context(),
            summary: s.history_summary(),
            undo: s.undo_top(),
            redo: s.redo_top(),
            history: s.history_handoffs().entries().iter().cloned().collect(),
            out: s.outbound_handoffs().entries().iter().cloned().collect(),
            hbytes: s.history_handoffs().byte_charge(),
            obytes: s.outbound_handoffs().byte_charge(),
            barrier: s.history_handoffs().barrier(),
            evicted: s.history_handoffs().evicted_through(),
            gap: s.outbound_handoffs().gap(),
        }
    }
    fn exact(&self, s: &TransactionSession) {
        assert!(Arc::ptr_eq(&self.arc, &s.snapshot()));
        same_context(&self.ctx, &s.context());
        assert_eq!(self.summary, s.history_summary());
        assert_eq!(self.undo, s.undo_top());
        assert_eq!(self.redo, s.redo_top());
        assert_eq!(self.history.len(), s.history_handoffs().entries().len());
        assert_eq!(self.out.len(), s.outbound_handoffs().entries().len());
        assert!(
            self.history
                .iter()
                .zip(s.history_handoffs().entries())
                .all(|(a, b)| Arc::ptr_eq(a, b))
        );
        assert!(
            self.out
                .iter()
                .zip(s.outbound_handoffs().entries())
                .all(|(a, b)| Arc::ptr_eq(a, b))
        );
        assert_eq!(self.hbytes, s.history_handoffs().byte_charge());
        assert_eq!(self.obytes, s.outbound_handoffs().byte_charge());
        assert_eq!(self.barrier, s.history_handoffs().barrier());
        assert_eq!(self.evicted, s.history_handoffs().evicted_through());
        assert_eq!(self.gap, s.outbound_handoffs().gap());
        for id in ["G", "A", "P2", "H", "missing"] {
            assert!(!s.is_retired_id(&bid(id)));
        }
    }
}
fn fresh(s: &TransactionSession, expected: &str) -> RevisionedSnapshot {
    let frozen = Frozen::from(s);
    let cap = s.revisioned_snapshot();
    assert!(Arc::ptr_eq(cap.view(), &frozen.arc));
    same_context(cap.context(), &frozen.ctx);
    assert_eq!(picture(&cap), authored(expected));
    frozen.exact(s);
    cap
}
fn replace(at: i64, t: &str) -> Operation {
    Operation::ReplaceText {
        target: bid("A"),
        start_byte: at,
        end_byte: at,
        text: t.to_owned(),
    }
}
fn caret(s: &TransactionSession, at: i64) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        s.context(),
        bid("A"),
        TextOffset::new(OffsetUnit::Utf8Byte, at),
        Affinity::After,
    ))
}
fn ordinary(s: &mut TransactionSession, at: i64, t: &str) -> SelectionTransactionOutcome {
    let context = s.context();
    let selection = caret(s, at);
    s.apply_with_history(
        TransactionBatch {
            context,
            operations: vec![replace(at, t)],
        },
        selection,
        HistoryIntent::Command,
    )
    .unwrap()
}
fn receipt(
    s: &TransactionSession,
    result: &SelectionTransactionOutcome,
    prior: &TransactionContext,
    byte: u32,
) -> Arc<CommittedTransition> {
    let TransactionOutcome::Changed(r) = result.transaction() else {
        panic!("actual changed required")
    };
    same_context(r.context(), prior);
    assert_eq!(r.revision(), prior.base_revision.checked_next().unwrap());
    same_context(result.selection().context(), &s.context());
    let SelectionMapping::MappedCaret(c) = result.selection().mapping() else {
        panic!("actual selection required")
    };
    assert_eq!(c.block_id(), &bid("A"));
    assert_eq!(c.byte_offset(), byte);
    assert_eq!(c.affinity(), Affinity::After);
    assert!(Arc::ptr_eq(
        r,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        r,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    Arc::clone(r)
}
fn specialized(s: &TransactionSession, r: &Arc<CommittedTransition>, direction: HistoryDirection) {
    assert_eq!(r.history_replay().unwrap().direction(), direction);
    assert_eq!(r.history_replay().unwrap().transaction_count(), 1);
    assert_eq!(r.history_replay().unwrap().record_count(), 1);
    assert!(r.effects().is_empty());
    assert!(matches!(
        r.change_set(),
        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    ));
    for queued in [
        s.history_handoffs().entries().back().unwrap(),
        s.outbound_handoffs().entries().back().unwrap(),
    ] {
        assert!(matches!(
            queued.change_set(),
            Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
        ));
    }
}
#[test]
fn actual_history_recovery_requires_authoritative_capture_between_replays_and_later_delta() {
    let mut s = start();
    let initial = fresh(&s, "ink");
    let mut reader = Consumer::new(&initial);
    let ctx = s.context();
    let result = ordinary(&mut s, 3, "!");
    let first = receipt(&s, &result, &ctx, 4);
    reader.observe(&first).unwrap();
    let changed = fresh(&s, "ink!");
    assert_eq!(reader.picture, picture(&changed));
    same_context(&reader.context, changed.context());
    let group = s.undo_top().unwrap();
    assert_eq!(s.history_summary().logical_bytes, group.logical_bytes);

    let held = reader.picture.clone();
    let held_context = reader.context.clone();
    let ctx = s.context();
    let UndoOutcome::Restored(result) = s.undo(ctx.clone()).unwrap() else {
        panic!("actual undo")
    };
    let undone = receipt(&s, &result, &ctx, 3);
    specialized(&s, &undone, HistoryDirection::Undo);
    assert_eq!(reader.observe(&undone), Err(TestRefusal::Specialized));
    assert!(reader.stale);
    assert_eq!(reader.picture, held);
    same_context(&reader.context, &held_context);
    let r2 = fresh(&s, "ink");
    assert_eq!(s.redo_top(), Some(group));
    assert_eq!(s.history_summary().logical_bytes, group.logical_bytes);
    // Do not relabel the stale view from metadata; adopt the genuine
    // capture object, which retains the one actual committed context+model.
    reader.adopt(&r2).unwrap();
    assert!(!reader.stale);

    let held = reader.picture.clone();
    let held_context = reader.context.clone();
    let ctx = s.context();
    let RedoOutcome::Restored(result) = s.redo(ctx.clone()).unwrap() else {
        panic!("actual redo")
    };
    let redone = receipt(&s, &result, &ctx, 4);
    specialized(&s, &redone, HistoryDirection::Redo);
    assert_eq!(reader.observe(&redone), Err(TestRefusal::Specialized));
    assert!(reader.stale);
    assert_eq!(reader.picture, held);
    same_context(&reader.context, &held_context);
    let r3 = fresh(&s, "ink!");
    assert_eq!(s.undo_top(), Some(group));
    assert_eq!(s.history_summary().logical_bytes, group.logical_bytes);

    // A real foreign session with the same admitted lexical snapshot and
    // revision cannot be adopted in this lineage.
    let foreign = TransactionSession::new(Arc::clone(r3.view())).revisioned_snapshot();
    assert_eq!(foreign.revision(), r3.revision());
    assert!(!foreign.context().same_lineage(r3.context()));
    assert_eq!(reader.adopt(&foreign), Err(TestRefusal::WrongCapture));
    assert!(reader.stale);
    assert_eq!(reader.picture, held);
    same_context(&reader.context, &held_context);

    let ctx = s.context();
    let result = ordinary(&mut s, 4, "?");
    let next = receipt(&s, &result, &ctx, 5);
    let delta = next.change_set().unwrap();
    assert_eq!(
        delta.check_continuity(&reader.context),
        Err(ChangeContinuityError::WrongBase)
    );
    assert_eq!(reader.observe(&next), Err(TestRefusal::NeedsSnapshot));
    assert_eq!(reader.picture, held);
    same_context(&reader.context, &held_context);
    reader.adopt(&r3).unwrap();
    assert_eq!(delta.check_continuity(&reader.context), Ok(()));
    reader.observe(&next).unwrap();
    let r4 = fresh(&s, "ink!?");
    assert_eq!(reader.picture, picture(&r4));
    same_context(&reader.context, r4.context());
    assert_eq!(reader.observe(&next), Err(TestRefusal::WrongBase));
    assert_eq!(reader.picture, authored("ink!?"));
    same_context(&reader.context, r4.context());
    assert!(reader.stale);

    // A genuine accepted first staged edit followed by a failing later
    // operation never leaks partial semantic state into the next capture.
    let frozen = Frozen::from(&s);
    let context = s.context();
    let selection = caret(&s, 5);
    let result = s.apply_with_history(
        TransactionBatch {
            context,
            operations: vec![
                replace(5, "x"),
                Operation::Delete {
                    target: DeletionTarget::Block(bid("missing")),
                },
            ],
        },
        selection,
        HistoryIntent::Command,
    );
    assert!(
        matches!(result,Err(TransactionError::Rejected(e)) if e.reason()=="missing-block" && e.operation_index()==Some(1))
    );
    frozen.exact(&s);
    let unchanged = fresh(&s, "ink!?");
    assert!(Arc::ptr_eq(unchanged.view(), r4.view()));
    assert_eq!(picture(&initial), authored("ink"));
    assert_eq!(picture(&changed), authored("ink!"));
    assert_eq!(picture(&r2), authored("ink"));
    assert_eq!(picture(&r3), authored("ink!"));
}
