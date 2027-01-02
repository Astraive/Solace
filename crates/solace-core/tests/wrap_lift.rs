//! Original independent CORE-037 literal bank, sealed before this source:
//! 40820 bytes SHA256 573b0217044e7e60ba7d7b0fea440c8c015d15b500b2a4e34474cfeca221deaa.
//! Test-first against prospective native methods only; no independent tree mutation.
use solace_core::{
    Revision,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaRegistry,
    },
    block_store::Parent,
    content_constraints::{
        ConstrainedSnapshotView, ConstrainedTransactionSession, Diagnostic, NativeCalloutSchema,
        Phase, Reason,
    },
    model::{
        Block, BlockId, BlockProperties, BlockType, DocumentId, DocumentSnapshot, HeadingLevel,
    },
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{
        AnchorRequest, MappedEndpoint, SelectionMapping, SelectionRequest,
        SelectionTransactionOutcome,
    },
    text_offsets::{Affinity, LogicalDirection, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, HistoryTransitionIntake, OperationEffect, OutboundGap,
        PendingOutboundTransitions, TransactionContext, TransactionError, TransactionOutcome,
        TransactionSession,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistorySummary, UndoOutcome},
    wrap_lift::{SiblingRange, WrapLiftError},
};
use std::sync::Arc;

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn ids(v: &[&str]) -> Vec<BlockId> {
    v.iter().map(|s| id(s)).collect()
}
fn names(v: &[BlockId]) -> Vec<&str> {
    v.iter().map(BlockId::as_str).collect()
}
fn parent(p: &str) -> Parent {
    if p == "root" {
        Parent::Root
    } else {
        Parent::Block(id(p))
    }
}
fn parent_name(p: &Parent) -> &str {
    match p {
        Parent::Root => "root",
        Parent::Block(p) => p.as_str(),
    }
}
fn revision(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}
fn range(p: &str, start: usize, selected: &[&str]) -> SiblingRange {
    SiblingRange {
        parent: parent(p),
        start,
        ids: ids(selected),
    }
}
fn wrapper(name: &str) -> Block {
    Block::group(id(name), vec![])
}
fn rich(s: &str, marks: &[(usize, usize, Mark)]) -> RichText {
    RichText::try_new(
        s.into(),
        marks
            .iter()
            .map(|&(a, b, m)| MarkSpan::new(a, b, m))
            .collect(),
    )
    .unwrap()
}
fn group(name: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: ids(children),
        text: None,
    }
}
fn paragraph(name: &str, text: &str, marks: &[(usize, usize, Mark)]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(rich(text, marks)),
    }
}
fn heading(name: &str, text: &str, level: i64) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(rich(text, &[])),
    }
}
fn callout_rows() -> Vec<SchemaBlockInput> {
    vec![
        group("C", &["T", "B"]),
        heading("T", "Title", 2),
        group("B", &["P1", "P2", "P3", "N"]),
        paragraph("P1", "one", &[]),
        paragraph("P2", "Ae\u{301}👩‍💻Z", &[(4, 15, Mark::Bold)]),
        paragraph("P3", "אבZ", &[(0, 4, Mark::Emphasis)]),
        group("N", &["P4"]),
        paragraph("P4", "nested", &[]),
    ]
}
fn ordinary_rows() -> Vec<SchemaBlockInput> {
    vec![
        group("G", &["R1", "R2", "R3"]),
        paragraph("R1", "first", &[]),
        paragraph("R2", "middle", &[]),
        paragraph("R3", "last", &[]),
        paragraph("U", "side", &[]),
        heading("V", "Other", 3),
    ]
}
fn ordinary_session(
    doc: &str,
    roots: Vec<BlockId>,
    rows: Vec<SchemaBlockInput>,
) -> TransactionSession {
    let def = SchemaDefinition::review_core();
    let identity = def.identity.clone();
    let registry = SchemaRegistry::new(vec![def]).unwrap();
    let bound = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    TransactionSession::new(
        bound
            .admit_document(
                DocumentId::new(doc).unwrap(),
                Revision::initial(),
                roots,
                rows,
            )
            .unwrap()
            .snapshot(),
    )
}

enum View {
    Native(ConstrainedSnapshotView),
    Ordinary(Arc<SchemaBoundSnapshot>),
}
impl View {
    fn model(&self) -> &DocumentSnapshot {
        match self {
            Self::Native(x) => x.model(),
            Self::Ordinary(x) => x.model(),
        }
    }
}
enum Owner {
    Native(ConstrainedTransactionSession),
    Ordinary(TransactionSession),
}
impl Owner {
    fn native() -> Self {
        let schema = NativeCalloutSchema::new().unwrap();
        Self::Native(
            schema
                .admit_session(
                    DocumentId::new("qa-wrap-lift-callout").unwrap(),
                    Revision::initial(),
                    ids(&["C"]),
                    callout_rows(),
                )
                .unwrap(),
        )
    }
    fn ordinary_callout() -> Self {
        Self::Ordinary(ordinary_session(
            "qa-wrap-lift-callout",
            ids(&["C"]),
            callout_rows(),
        ))
    }
    fn ordinary() -> Self {
        Self::Ordinary(ordinary_session(
            "qa-wrap-lift-root",
            ids(&["G", "U", "V"]),
            ordinary_rows(),
        ))
    }
    fn context(&self) -> TransactionContext {
        match self {
            Self::Native(s) => s.context(),
            Self::Ordinary(s) => s.context(),
        }
    }
    fn view(&self) -> View {
        match self {
            Self::Native(s) => View::Native(s.view()),
            Self::Ordinary(s) => View::Ordinary(s.snapshot()),
        }
    }
    fn retired(&self, x: &str) -> bool {
        match self {
            Self::Native(s) => s.is_retired_id(&id(x)),
            Self::Ordinary(s) => s.is_retired_id(&id(x)),
        }
    }
    fn history(&self) -> HistorySummary {
        match self {
            Self::Native(s) => s.history_summary(),
            Self::Ordinary(s) => s.history_summary(),
        }
    }
    fn tops(&self) -> (Option<HistoryGroupInfo>, Option<HistoryGroupInfo>) {
        match self {
            Self::Native(s) => (s.undo_top(), s.redo_top()),
            Self::Ordinary(s) => (s.undo_top(), s.redo_top()),
        }
    }
    fn handoffs(&self) -> (&HistoryTransitionIntake, &PendingOutboundTransitions) {
        match self {
            Self::Native(s) => (s.history_handoffs(), s.outbound_handoffs()),
            Self::Ordinary(s) => (s.history_handoffs(), s.outbound_handoffs()),
        }
    }
    fn wrap(
        &mut self,
        c: TransactionContext,
        r: SiblingRange,
        w: Block,
        sel: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, WrapLiftError> {
        match self {
            Self::Native(s) => s.wrap_range(c, r, w, sel),
            Self::Ordinary(s) => s.wrap_range(c, r, w, sel),
        }
    }
    fn lift(
        &mut self,
        c: TransactionContext,
        r: SiblingRange,
        sel: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, WrapLiftError> {
        match self {
            Self::Native(s) => s.lift_range(c, r, sel),
            Self::Ordinary(s) => s.lift_range(c, r, sel),
        }
    }
    fn undo(&mut self) -> SelectionTransactionOutcome {
        let c = self.context();
        let x = match self {
            Self::Native(s) => s.undo(c).unwrap(),
            Self::Ordinary(s) => s.undo(c).unwrap(),
        };
        let UndoOutcome::Restored(v) = x else {
            panic!("real undo required")
        };
        v
    }
    fn redo(&mut self) -> SelectionTransactionOutcome {
        let c = self.context();
        let x = match self {
            Self::Native(s) => s.redo(c).unwrap(),
            Self::Ordinary(s) => s.redo(c).unwrap(),
        };
        let UndoOutcome::Restored(v) = x else {
            panic!("real redo required")
        };
        v
    }
}

fn same_context(a: &TransactionContext, b: &TransactionContext) {
    assert!(a.same_lineage(b));
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
}
fn assert_shape(
    s: &DocumentSnapshot,
    root: &[&str],
    groups: &[(&str, &[&str])],
    preorder: &[&str],
) {
    assert_eq!(names(s.root_child_ids()), root);
    assert_eq!(
        s.blocks()
            .iter()
            .map(|b| b.id().as_str())
            .collect::<Vec<_>>(),
        preorder
    );
    for b in s.blocks() {
        let name = b.id().as_str();
        let expected = groups.iter().find(|(id, _)| *id == name);
        match expected {
            Some((_, rows)) => {
                assert_eq!(b.block_type(), BlockType::Group);
                assert_eq!(names(b.child_ids()), *rows);
            }
            None => assert!(b.child_ids().is_empty()),
        }
        let expected_parent = if root.contains(&name) {
            "root"
        } else {
            groups
                .iter()
                .find(|(_, children)| children.contains(&name))
                .unwrap()
                .0
        };
        assert_eq!(parent_name(s.parent_of(b.id()).unwrap()), expected_parent);
    }
    println!(
        "CORE037 observed shape revision={:?} root={:?} preorder={:?} groups={:?}",
        s.revision(),
        names(s.root_child_ids()),
        s.blocks()
            .iter()
            .map(|b| b.id().as_str())
            .collect::<Vec<_>>(),
        s.blocks()
            .iter()
            .filter(|b| b.block_type() == BlockType::Group)
            .map(|b| (b.id().as_str(), names(b.child_ids())))
            .collect::<Vec<_>>()
    );
}
fn same_values(original: &DocumentSnapshot, current: &DocumentSnapshot) {
    for b in original.blocks() {
        let other = current.lookup(b.id()).unwrap();
        assert_eq!(b.id(), other.id());
        assert_eq!(b.properties(), other.properties());
        assert_eq!(b.block_type(), other.block_type());
        assert_eq!(b.rich_text(), other.rich_text());
    }
}
fn assert_native_literal(s: &DocumentSnapshot, wrapped: bool) {
    if wrapped {
        assert_shape(
            s,
            &["C"],
            &[
                ("C", &["T", "B"]),
                ("B", &["P1", "W", "N"]),
                ("W", &["P2", "P3"]),
                ("N", &["P4"]),
            ],
            &["C", "T", "B", "P1", "W", "P2", "P3", "N", "P4"],
        );
    } else {
        assert_shape(
            s,
            &["C"],
            &[
                ("C", &["T", "B"]),
                ("B", &["P1", "P2", "P3", "N"]),
                ("N", &["P4"]),
            ],
            &["C", "T", "B", "P1", "P2", "P3", "N", "P4"],
        );
    }
    for (name, text, kind, props, marks) in [
        (
            "T",
            "Title",
            BlockType::Heading,
            BlockProperties::Heading {
                level: HeadingLevel::new(2).unwrap(),
            },
            &[][..],
        ),
        (
            "P1",
            "one",
            BlockType::Paragraph,
            BlockProperties::Empty,
            &[][..],
        ),
        (
            "P2",
            "Ae\u{301}👩‍💻Z",
            BlockType::Paragraph,
            BlockProperties::Empty,
            &[(4, 15, Mark::Bold)][..],
        ),
        (
            "P3",
            "אבZ",
            BlockType::Paragraph,
            BlockProperties::Empty,
            &[(0, 4, Mark::Emphasis)][..],
        ),
        (
            "P4",
            "nested",
            BlockType::Paragraph,
            BlockProperties::Empty,
            &[][..],
        ),
    ] {
        let b = s.lookup(&id(name)).unwrap();
        assert_eq!(b.block_type(), kind);
        assert_eq!(b.properties(), props);
        assert_eq!(b.rich_text(), Some(&rich(text, marks)));
    }
    for b in s
        .blocks()
        .iter()
        .filter(|b| b.block_type() == BlockType::Group)
    {
        assert_eq!(b.properties(), BlockProperties::Empty);
        assert!(b.rich_text().is_none());
    }
}
fn assert_ordinary_literal(s: &DocumentSnapshot) {
    assert_shape(
        s,
        &["G", "U", "V"],
        &[("G", &["R1", "R2", "R3"])],
        &["G", "R1", "R2", "R3", "U", "V"],
    );
    for (name, text) in [
        ("R1", "first"),
        ("R2", "middle"),
        ("R3", "last"),
        ("U", "side"),
        ("V", "Other"),
    ] {
        let b = s.lookup(&id(name)).unwrap();
        assert_eq!(b.rich_text(), Some(&rich(text, &[])));
    }
    assert_eq!(
        s.lookup(&id("V")).unwrap().properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(3).unwrap()
        }
    );
}
fn selection(c: &TransactionContext) -> SelectionRequest {
    SelectionRequest::Range {
        anchor: AnchorRequest::new(
            c.clone(),
            id("P3"),
            TextOffset::new(OffsetUnit::Utf8Byte, 4),
            Affinity::After,
        ),
        focus: AnchorRequest::new(
            c.clone(),
            id("P2"),
            TextOffset::new(OffsetUnit::Utf8Byte, 4),
            Affinity::Before,
        ),
    }
}
fn endpoint(x: &MappedEndpoint, name: &str, utf16: u32, affinity: Affinity) {
    let b = x.boundary();
    assert_eq!(x.block_id(), &id(name));
    assert_eq!(
        (b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal()),
        (4, utf16, 2)
    );
    assert_eq!(x.affinity(), affinity);
    assert!(!x.adjusted());
    assert_eq!(x.last_mechanical_byte(), 4);
}
fn assert_selection(v: &SelectionTransactionOutcome, o: &Owner) {
    let s = v.selection();
    same_context(s.context(), &o.context());
    let SelectionMapping::MappedRange(r) = s.mapping() else {
        panic!("literal retained backward range required")
    };
    assert_eq!(r.direction(), LogicalDirection::Backward);
    endpoint(r.anchor(), "P3", 2, Affinity::After);
    endpoint(r.focus(), "P2", 3, Affinity::Before);
    println!(
        "CORE037 observed selection revision={:?} mapping={:?}",
        s.context().base_revision,
        s.mapping()
    );
}

#[derive(Debug, PartialEq, Eq)]
enum Effect<'a> {
    Insert(&'a str, &'a str, usize),
    Move(&'a str, &'a str, usize, &'a str, usize),
    Delete(&'a str, usize, Vec<&'a str>),
}
fn effects(t: &CommittedTransition) -> Vec<Effect<'_>> {
    t.effects()
        .iter()
        .enumerate()
        .map(|(i, e)| {
            assert_eq!(e.operation_index, i);
            match &e.effect {
                OperationEffect::Insert { id, parent, index } => {
                    Effect::Insert(id.as_str(), parent_name(parent), *index)
                }
                OperationEffect::Move {
                    id,
                    source_parent,
                    source_index,
                    destination_parent,
                    destination_index,
                } => Effect::Move(
                    id.as_str(),
                    parent_name(source_parent),
                    *source_index,
                    parent_name(destination_parent),
                    *destination_index,
                ),
                OperationEffect::Delete {
                    parent,
                    index,
                    removed,
                } => Effect::Delete(parent_name(parent), *index, names(removed)),
                _ => panic!("only native insert/move/delete expected"),
            }
        })
        .collect()
}
fn changed(v: &SelectionTransactionOutcome) -> &Arc<CommittedTransition> {
    let TransactionOutcome::Changed(t) = v.transaction() else {
        panic!("genuine changed transition required")
    };
    t
}
fn queue_tail(o: &Owner, t: &Arc<CommittedTransition>) {
    let (h, u) = o.handoffs();
    assert!(Arc::ptr_eq(h.entries().back().unwrap(), t));
    assert!(Arc::ptr_eq(u.entries().back().unwrap(), t));
    assert_eq!(u.gap(), None);
}
fn ordinary_effect(
    o: &Owner,
    v: &SelectionTransactionOutcome,
    base: u64,
    want: &[Effect<'_>],
    affected: &[&str],
    root: bool,
) {
    let t = changed(v);
    assert_eq!(t.base_revision(), revision(base));
    assert_eq!(t.revision(), revision(base + 1));
    assert_eq!(effects(t), want);
    assert!(t.history_replay().is_none());
    let delta = t.change_set().unwrap();
    assert_eq!(names(delta.affected_block_ids()), affected);
    assert_eq!(delta.root_list_changed(), root);
    queue_tail(o, t);
    println!(
        "CORE037 observed ordinary base={:?} next={:?} effects={:?} affected={:?} root={}",
        t.base_revision(),
        t.revision(),
        effects(t),
        names(delta.affected_block_ids()),
        delta.root_list_changed()
    );
}
fn replay_effect(
    o: &Owner,
    v: &SelectionTransactionOutcome,
    base: u64,
    direction: HistoryDirection,
    affected: &[&str],
) {
    let t = changed(v);
    assert_eq!(t.base_revision(), revision(base));
    assert_eq!(t.revision(), revision(base + 1));
    assert!(t.effects().is_empty());
    assert!(t.change_set().is_err());
    let h = t.history_replay().unwrap();
    assert_eq!(h.direction(), direction);
    assert_eq!(h.transaction_count(), 1);
    assert_eq!(h.record_count(), 3);
    assert_eq!(names(h.affected_ids()), affected);
    assert!(!h.root_touched());
    queue_tail(o, t);
    println!(
        "CORE037 observed replay base={:?} next={:?} direction={:?} records={} transactions={} affected={:?} root={}",
        t.base_revision(),
        t.revision(),
        h.direction(),
        h.record_count(),
        h.transaction_count(),
        names(h.affected_ids()),
        h.root_touched()
    );
}
fn top(x: Option<HistoryGroupInfo>) -> Option<(Revision, Revision, usize)> {
    x.map(|v| (v.first_revision, v.last_revision, v.transactions))
}
fn native_state(o: &Owner, expected: (u64, bool, bool, usize, usize, Option<u64>, Option<u64>)) {
    let (n, wrapped, retired, undo, redo, ut, rt) = expected;
    let v = o.view();
    assert_native_literal(v.model(), wrapped);
    assert_eq!(v.model().revision(), revision(n));
    assert_eq!(o.retired("W"), retired);
    for x in ["C", "T", "B", "P1", "P2", "P3", "N", "P4"] {
        assert!(!o.retired(x));
    }
    let s = o.history();
    assert_eq!(
        (s.undo_groups, s.redo_groups, s.barrier),
        (undo, redo, None)
    );
    let (a, b) = o.tops();
    assert_eq!(top(a), ut.map(|x| (revision(x), revision(x), 1)));
    assert_eq!(top(b), rt.map(|x| (revision(x), revision(x), 1)));
    let (h, u) = o.handoffs();
    assert_eq!(
        (h.entries().len(), u.entries().len()),
        (n as usize, n as usize)
    );
    println!(
        "CORE037 observed native state revision={:?} W_live={} W_retired={} undo={} redo={} history_handoffs={} outbound={}",
        v.model().revision(),
        v.model().lookup(&id("W")).is_ok(),
        o.retired("W"),
        s.undo_groups,
        s.redo_groups,
        h.entries().len(),
        u.entries().len()
    );
}
fn wrap_native(o: &mut Owner) -> SelectionTransactionOutcome {
    let c = o.context();
    let sel = selection(&c);
    o.wrap(c, range("B", 1, &["P2", "P3"]), wrapper("W"), sel)
        .unwrap()
}
fn lift_native(o: &mut Owner) -> SelectionTransactionOutcome {
    let c = o.context();
    let sel = selection(&c);
    o.lift(c, range("W", 0, &["P2", "P3"]), sel).unwrap()
}

#[test]
fn actual_native_wrap_lift_and_two_real_undo_redo_groups() {
    let mut o = Owner::native();
    let initial = o.view();
    native_state(&o, (0, false, false, 0, 0, None, None));
    let w = wrap_native(&mut o);
    ordinary_effect(
        &o,
        &w,
        0,
        &[
            Effect::Insert("W", "B", 1),
            Effect::Move("P2", "B", 2, "W", 0),
            Effect::Move("P3", "B", 2, "W", 1),
        ],
        &["W", "B", "P2", "P3"],
        false,
    );
    assert_selection(&w, &o);
    native_state(&o, (1, true, false, 1, 0, Some(1), None));
    let wrapped = o.view();
    let c = o.context();
    let carry = w.selection().request_for_context(&c).unwrap();
    let l = o.lift(c, range("W", 0, &["P2", "P3"]), carry).unwrap();
    ordinary_effect(
        &o,
        &l,
        1,
        &[
            Effect::Move("P2", "W", 0, "B", 1),
            Effect::Move("P3", "W", 0, "B", 2),
            Effect::Delete("B", 3, vec!["W"]),
        ],
        &["P2", "W", "B", "P3"],
        false,
    );
    assert_selection(&l, &o);
    native_state(&o, (2, false, true, 2, 0, Some(2), None));
    let a = o.undo();
    replay_effect(&o, &a, 2, HistoryDirection::Undo, &["B", "W", "P3", "P2"]);
    assert_selection(&a, &o);
    native_state(&o, (3, true, false, 1, 1, Some(1), Some(2)));
    let b = o.undo();
    replay_effect(&o, &b, 3, HistoryDirection::Undo, &["P3", "B", "W", "P2"]);
    assert_selection(&b, &o);
    native_state(&o, (4, false, true, 0, 2, None, Some(1)));
    let c = o.redo();
    replay_effect(&o, &c, 4, HistoryDirection::Redo, &["B", "W", "P2", "P3"]);
    assert_selection(&c, &o);
    native_state(&o, (5, true, false, 1, 1, Some(1), Some(2)));
    let d = o.redo();
    replay_effect(&o, &d, 5, HistoryDirection::Redo, &["P2", "W", "B", "P3"]);
    assert_selection(&d, &o);
    native_state(&o, (6, false, true, 2, 0, Some(2), None));
    assert_native_literal(initial.model(), false);
    assert_eq!(initial.model().revision(), revision(0));
    assert_native_literal(wrapped.model(), true);
    assert_eq!(wrapped.model().revision(), revision(1));
    same_values(initial.model(), o.view().model());
    println!(
        "CORE037 primary actual wrap/lift/undo/undo/redo/redo revisions0..6 stable native identities+marks+selection+history+queues"
    );
}

#[test]
fn actual_eligible_partial_and_root_ranges_preserve_original_order() {
    let mut n = Owner::native();
    let original = n.view();
    wrap_native(&mut n);
    let c = n.context();
    let sel = selection(&c);
    let x = n.lift(c, range("W", 0, &["P2"]), sel).unwrap();
    ordinary_effect(
        &n,
        &x,
        1,
        &[Effect::Move("P2", "W", 0, "B", 1)],
        &["P2", "W", "B"],
        false,
    );
    assert_selection(&x, &n);
    let cur = n.view();
    assert_shape(
        cur.model(),
        &["C"],
        &[
            ("C", &["T", "B"]),
            ("B", &["P1", "P2", "W", "N"]),
            ("W", &["P3"]),
            ("N", &["P4"]),
        ],
        &["C", "T", "B", "P1", "P2", "W", "P3", "N", "P4"],
    );
    assert!(!n.retired("W"));
    same_values(original.model(), cur.model());
    println!("CORE037 native-lift-proper-prefix actual");
    let mut o = Owner::ordinary_callout();
    let orig = o.view();
    wrap_native(&mut o);
    let c = o.context();
    let sel = selection(&c);
    let x = o.lift(c, range("W", 1, &["P3"]), sel).unwrap();
    ordinary_effect(
        &o,
        &x,
        1,
        &[Effect::Move("P3", "W", 1, "B", 2)],
        &["P3", "W", "B"],
        false,
    );
    assert_selection(&x, &o);
    let v = o.view();
    assert_shape(
        v.model(),
        &["C"],
        &[
            ("C", &["T", "B"]),
            ("B", &["P1", "W", "P3", "N"]),
            ("W", &["P2"]),
            ("N", &["P4"]),
        ],
        &["C", "T", "B", "P1", "W", "P2", "P3", "N", "P4"],
    );
    assert!(!o.retired("W"));
    same_values(orig.model(), v.model());
    println!("CORE037 ordinary-lift-proper-suffix actual");
    let mut o = Owner::ordinary();
    let orig = o.view();
    assert_ordinary_literal(orig.model());
    let c = o.context();
    let x = o
        .wrap(
            c,
            range("root", 1, &["U", "V"]),
            wrapper("W"),
            SelectionRequest::Unrequested,
        )
        .unwrap();
    ordinary_effect(
        &o,
        &x,
        0,
        &[
            Effect::Insert("W", "root", 1),
            Effect::Move("U", "root", 2, "W", 0),
            Effect::Move("V", "root", 2, "W", 1),
        ],
        &["W", "U", "V"],
        true,
    );
    let v = o.view();
    assert_shape(
        v.model(),
        &["G", "W"],
        &[("G", &["R1", "R2", "R3"]), ("W", &["U", "V"])],
        &["G", "R1", "R2", "R3", "W", "U", "V"],
    );
    same_values(orig.model(), v.model());
    assert!(!o.retired("W"));
    println!("CORE037 ordinary-root-wrap actual");
    let c = o.context();
    let x = o
        .lift(c, range("W", 0, &["U", "V"]), SelectionRequest::Unrequested)
        .unwrap();
    ordinary_effect(
        &o,
        &x,
        1,
        &[
            Effect::Move("U", "W", 0, "root", 1),
            Effect::Move("V", "W", 0, "root", 2),
            Effect::Delete("root", 3, vec!["W"]),
        ],
        &["U", "W", "V"],
        true,
    );
    assert_ordinary_literal(o.view().model());
    same_values(orig.model(), o.view().model());
    assert!(o.retired("W"));
    println!("CORE037 ordinary-root-full-lift actual");
    for (label, start, which, dst, roots, children, preorder) in [
        (
            "ordinary-lift-proper-prefix-three",
            0,
            "R1",
            0,
            &["R1", "G", "U", "V"][..],
            &["R2", "R3"][..],
            &["R1", "G", "R2", "R3", "U", "V"][..],
        ),
        (
            "ordinary-lift-proper-suffix-three",
            2,
            "R3",
            1,
            &["G", "R3", "U", "V"][..],
            &["R1", "R2"][..],
            &["G", "R1", "R2", "R3", "U", "V"][..],
        ),
    ] {
        let mut o = Owner::ordinary();
        let old = o.view();
        let c = o.context();
        let x = o
            .lift(
                c,
                range("G", start, &[which]),
                SelectionRequest::Unrequested,
            )
            .unwrap();
        ordinary_effect(
            &o,
            &x,
            0,
            &[Effect::Move(which, "G", start, "root", dst)],
            &[which, "G"],
            true,
        );
        let after = o.view();
        assert_shape(after.model(), roots, &[("G", children)], preorder);
        same_values(old.model(), after.model());
        assert!(!o.retired("G"));
        println!("CORE037 {label} actual");
    }
}

struct Held {
    view: View,
    context: TransactionContext,
    summary: HistorySummary,
    tops: (Option<HistoryGroupInfo>, Option<HistoryGroupInfo>),
    history: Vec<Arc<CommittedTransition>>,
    outbound: Vec<Arc<CommittedTransition>>,
    charges: (usize, usize),
    limits: (Option<Revision>, Option<Revision>, Option<OutboundGap>),
    retired: Vec<(String, bool)>,
}
impl Held {
    fn capture(o: &Owner) -> Self {
        let v = o.view();
        let (h, u) = o.handoffs();
        let mut retired = v
            .model()
            .blocks()
            .iter()
            .map(|b| (b.id().as_str().to_owned(), o.retired(b.id().as_str())))
            .collect::<Vec<_>>();
        for x in ["W", "N", "MISSING"] {
            if !retired.iter().any(|(n, _)| n == x) {
                retired.push((x.into(), o.retired(x)));
            }
        }
        Self {
            view: v,
            context: o.context(),
            summary: o.history(),
            tops: o.tops(),
            history: h.entries().iter().cloned().collect(),
            outbound: u.entries().iter().cloned().collect(),
            charges: (h.byte_charge(), u.byte_charge()),
            limits: (h.barrier(), h.evicted_through(), u.gap()),
            retired,
        }
    }
    fn unchanged(&self, o: &Owner) {
        let v = o.view();
        assert!(std::ptr::eq(self.view.model(), v.model()));
        same_context(&self.context, &o.context());
        assert_eq!(self.summary, o.history());
        assert_eq!(self.tops, o.tops());
        let (h, u) = o.handoffs();
        assert_eq!(self.charges, (h.byte_charge(), u.byte_charge()));
        assert_eq!(self.limits, (h.barrier(), h.evicted_through(), u.gap()));
        assert_eq!(self.history.len(), h.entries().len());
        assert_eq!(self.outbound.len(), u.entries().len());
        for (a, b) in self.history.iter().zip(h.entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (a, b) in self.outbound.iter().zip(u.entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (n, r) in &self.retired {
            assert_eq!(o.retired(n), *r);
        }
    }
}
enum Expected {
    Local(WrapLiftError),
    Constraint(Diagnostic),
    Core(&'static str, &'static str, Option<usize>),
}
fn constraint(
    reason: Reason,
    role: usize,
    slot: Option<usize>,
    preorder: usize,
    next: usize,
) -> Expected {
    Expected::Constraint(Diagnostic {
        phase: Phase::Validate,
        reason,
        role: Some(role),
        slot,
        preorder: Some(preorder),
        next_child: Some(next),
    })
}
fn refused(
    o: &mut Owner,
    label: &str,
    context: TransactionContext,
    r: SiblingRange,
    w: Option<Block>,
    want: Expected,
) {
    let held = Held::capture(o);
    let result = match w {
        Some(w) => o.wrap(context, r, w, SelectionRequest::Unrequested),
        None => o.lift(context, r, SelectionRequest::Unrequested),
    };
    let actual = match result {
        Err(e) => e,
        Ok(_) => panic!("{label}: unexpectedly accepted"),
    };
    println!("CORE037 observed refusal {label} diagnostic={actual:?}");
    match want {
        Expected::Local(e) => assert_eq!(actual, e, "{label}"),
        Expected::Constraint(d) => assert_eq!(actual, WrapLiftError::Constraint(d), "{label}"),
        Expected::Core(class, code, index) => {
            let WrapLiftError::Core(TransactionError::Rejected(d)) = actual else {
                panic!("{label}: wrong diagnostic {actual:?}")
            };
            assert_eq!(
                (d.class(), d.reason(), d.operation_index()),
                (class, code, index),
                "{label}"
            );
            assert_eq!(d.profile(), CORE_VALIDATION_PROFILE);
        }
    }
    held.unchanged(o);
    println!("CORE037 refusal {label} actual atomic old owner/order/history/queues preserved");
}

#[test]
fn exact_typed_atomic_refusals_from_independent_literal_bank() {
    {
        let mut o = Owner::native();
        wrap_native(&mut o);
        let c = o.context();
        refused(
            &mut o,
            "native-suffix-fails-order",
            c,
            range("W", 1, &["P3"]),
            None,
            constraint(Reason::UnexpectedChild, 0, None, 2, 2),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "native-wrap-entire-body-paragraph-slot",
            c,
            range("B", 0, &["P1", "P2", "P3"]),
            Some(wrapper("W")),
            constraint(Reason::MissingRequiredSlot, 0, Some(0), 2, 0),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "native-wrap-title-required",
            c,
            range("C", 0, &["T"]),
            Some(wrapper("W")),
            constraint(Reason::MissingRequiredSlot, 1, Some(0), 0, 0),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "native-forbidden-ancestor-lift",
            c,
            range("B", 0, &["P1"]),
            None,
            constraint(Reason::MissingRequiredSlot, 1, Some(1), 0, 1),
        );
    }
    {
        let mut o = Owner::ordinary();
        let c = o.context();
        refused(
            &mut o,
            "interior-partial-no-legal-order-preserving-no-split",
            c,
            range("G", 1, &["R2"]),
            None,
            Expected::Local(WrapLiftError::InteriorRange),
        );
    }
    {
        let mut o = Owner::ordinary();
        let c = o.context();
        refused(
            &mut o,
            "root-lift",
            c,
            range("root", 1, &["U"]),
            None,
            Expected::Local(WrapLiftError::RootCannotLift),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "empty-wrap",
            c,
            range("B", 1, &[]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::EmptyRange),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "empty-lift",
            c,
            range("B", 1, &[]),
            None,
            Expected::Local(WrapLiftError::EmptyRange),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "unknown-parent-wrap",
            c,
            range("MISSING", 0, &["P2"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::UnknownParent),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "unknown-parent-lift",
            c,
            range("MISSING", 0, &["P2"]),
            None,
            Expected::Local(WrapLiftError::UnknownParent),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "text-parent-wrap",
            c,
            range("P1", 0, &["P2"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::NonGroupParent),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "text-parent-lift",
            c,
            range("P1", 0, &["P2"]),
            None,
            Expected::Local(WrapLiftError::NonGroupParent),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "wrong-start",
            c,
            range("B", 0, &["P2", "P3"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::RangeMismatch),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "noncontiguous",
            c,
            range("B", 0, &["P1", "P3"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::RangeMismatch),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "reverse-selected-order",
            c,
            range("B", 1, &["P3", "P2"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::RangeMismatch),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "duplicate-selected-id",
            c,
            range("B", 1, &["P2", "P2"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::RangeMismatch),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "unrelated-foreign-parent-range",
            c,
            range("N", 0, &["P2"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::RangeMismatch),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "start-overflow",
            c,
            range("B", usize::MAX, &["P2", "P3"]),
            Some(wrapper("W")),
            Expected::Local(WrapLiftError::RangeMismatch),
        );
    }
    {
        let mut o = Owner::native();
        wrap_native(&mut o);
        let c = o.context();
        refused(
            &mut o,
            "out-of-range-lift",
            c,
            range("W", 1, &["P2", "P3"]),
            None,
            Expected::Local(WrapLiftError::RangeMismatch),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "invalid-wrapper-kind",
            c,
            range("B", 1, &["P2", "P3"]),
            Some(Block::paragraph(id("W"), "invalid".into())),
            Expected::Local(WrapLiftError::InvalidWrapper),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "invalid-wrapper-nonempty",
            c,
            range("B", 1, &["P2", "P3"]),
            Some(Block::group(id("W"), ids(&["P2"]))),
            Expected::Local(WrapLiftError::InvalidWrapper),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        refused(
            &mut o,
            "duplicate-wrapper-id",
            c,
            range("B", 1, &["P2", "P3"]),
            Some(wrapper("N")),
            Expected::Core("invalid-target", "duplicate-block-id", Some(0)),
        );
    }
    {
        let mut o = Owner::native();
        wrap_native(&mut o);
        lift_native(&mut o);
        let c = o.context();
        refused(
            &mut o,
            "retired-wrapper-id",
            c,
            range("B", 1, &["P2", "P3"]),
            Some(wrapper("W")),
            Expected::Core("invalid-target", "duplicate-block-id", Some(0)),
        );
    }
    {
        let mut o = Owner::native();
        let c = o.context();
        wrap_native(&mut o);
        refused(
            &mut o,
            "stale-context-first",
            c,
            range("B", 1, &["P2", "P3"]),
            Some(wrapper("W")),
            Expected::Core("stale-revision", "base-revision-mismatch", None),
        );
    }
    {
        let mut o = Owner::native();
        let c = Owner::native().context();
        assert!(!o.context().same_lineage(&c));
        refused(
            &mut o,
            "foreign-same-lexical-lineage",
            c,
            range("B", 1, &["P2", "P3"]),
            Some(wrapper("W")),
            Expected::Core("invalid-target", "wrong-document", None),
        );
    }
    {
        let mut o = Owner::native();
        let c = Owner::ordinary_callout().context();
        refused(
            &mut o,
            "schema-mismatch-before-range",
            c,
            range("B", 1, &["P2", "P3"]),
            Some(wrapper("W")),
            Expected::Core("schema-mismatch", "unsupported-schema", None),
        );
    }
    {
        let mut o = Owner::native();
        let mut c = o.context();
        c.validation_profile = "unsupported-profile".into();
        refused(
            &mut o,
            "profile-mismatch-before-range",
            c,
            range("W", 0, &["P2", "P3"]),
            None,
            Expected::Core("schema-mismatch", "unsupported-validation-profile", None),
        );
    }
}

fn qids(count: usize) -> Vec<BlockId> {
    (0..count).map(|n| id(&format!("Q{n:04}"))).collect()
}
fn cap_owner(count: usize, wrapped: bool) -> Owner {
    let selected = qids(count);
    let mut rows = selected
        .iter()
        .map(|i| paragraph(i.as_str(), "x", &[]))
        .collect::<Vec<_>>();
    let roots = if wrapped {
        rows.push(SchemaBlockInput {
            id: id("W"),
            block_type: "group".into(),
            properties: vec![],
            child_ids: selected,
            text: None,
        });
        ids(&["W"])
    } else {
        selected
    };
    Owner::Ordinary(ordinary_session("qa-wrap-lift-cap", roots, rows))
}
fn check_cap_selected(s: &DocumentSnapshot, n: usize) {
    for x in qids(n) {
        let b = s.lookup(&x).unwrap();
        assert_eq!(b.id(), &x);
        assert_eq!(b.block_type(), BlockType::Paragraph);
        assert_eq!(b.properties(), BlockProperties::Empty);
        assert_eq!(b.rich_text(), Some(&rich("x", &[])));
    }
}
#[test]
fn exact_operation_caps_and_large_real_ordinary_range_controls() {
    let mut o = cap_owner(1024, false);
    let c = o.context();
    refused(
        &mut o,
        "wrap-1024-selection-refused-before-build",
        c,
        SiblingRange {
            parent: Parent::Root,
            start: 0,
            ids: qids(1024),
        },
        Some(wrapper("W")),
        Expected::Local(WrapLiftError::OperationLimit),
    );
    let c = o.context();
    let v = o
        .wrap(
            c,
            SiblingRange {
                parent: Parent::Root,
                start: 0,
                ids: qids(1023),
            },
            wrapper("W"),
            SelectionRequest::Unrequested,
        )
        .unwrap();
    let t = changed(&v);
    let e = effects(t);
    assert_eq!(e.len(), 1024);
    assert_eq!(e[0], Effect::Insert("W", "root", 0));
    assert_eq!(e[1], Effect::Move("Q0000", "root", 1, "W", 0));
    assert_eq!(e[1023], Effect::Move("Q1022", "root", 1, "W", 1022));
    assert!(e[1..].iter().all(|e| matches!(e, Effect::Move(..))));
    assert!(t.change_set().unwrap().root_list_changed());
    let cur = o.view();
    assert_eq!(cur.model().root_child_ids(), ids(&["W", "Q1023"]));
    assert_eq!(
        cur.model().ordered_children(&parent("W")).unwrap(),
        qids(1023)
    );
    check_cap_selected(cur.model(), 1024);
    println!(
        "CORE037 wrap-1023-inserts-plus-moves-exact actual operations={} first={:?} last={:?} root_extent={} W_extent={}",
        e.len(),
        e.first(),
        e.last(),
        cur.model().root_child_ids().len(),
        cur.model().ordered_children(&parent("W")).unwrap().len()
    );
    let c = o.context();
    let v = o
        .lift(
            c,
            SiblingRange {
                parent: parent("W"),
                start: 0,
                ids: qids(1023),
            },
            SelectionRequest::Unrequested,
        )
        .unwrap();
    let e = effects(changed(&v));
    assert_eq!(e.len(), 1024);
    assert_eq!(e[0], Effect::Move("Q0000", "W", 0, "root", 0));
    assert_eq!(e[1022], Effect::Move("Q1022", "W", 0, "root", 1022));
    assert_eq!(e[1023], Effect::Delete("root", 1023, vec!["W"]));
    let cur = o.view();
    assert_eq!(cur.model().root_child_ids(), qids(1024));
    check_cap_selected(cur.model(), 1024);
    assert!(o.retired("W"));
    println!(
        "CORE037 full-lift-1023-moves-plus-delete actual operations={} first={:?} last={:?} root_extent={} W_retired={}",
        e.len(),
        e.first(),
        e.last(),
        cur.model().root_child_ids().len(),
        o.retired("W")
    );
    let mut o = cap_owner(1024, true);
    let c = o.context();
    refused(
        &mut o,
        "full-lift-1024-children-refused",
        c,
        SiblingRange {
            parent: parent("W"),
            start: 0,
            ids: qids(1024),
        },
        None,
        Expected::Local(WrapLiftError::OperationLimit),
    );
    let mut o = cap_owner(1025, true);
    let c = o.context();
    let v = o
        .lift(
            c,
            SiblingRange {
                parent: parent("W"),
                start: 0,
                ids: qids(1024),
            },
            SelectionRequest::Unrequested,
        )
        .unwrap();
    let t = changed(&v);
    let e = effects(t);
    assert_eq!(e.len(), 1024);
    assert!(e.iter().all(|x| matches!(x, Effect::Move(..))));
    assert!(t.change_set().unwrap().root_list_changed());
    let view = o.view();
    let mut roots = qids(1024);
    roots.push(id("W"));
    assert_eq!(view.model().root_child_ids(), roots);
    assert_eq!(
        view.model().ordered_children(&parent("W")).unwrap(),
        ids(&["Q1024"])
    );
    check_cap_selected(view.model(), 1025);
    assert!(!o.retired("W"));
    println!(
        "CORE037 partial-lift-1024-of-1025-prefix-allowed actual operations={} first={:?} last={:?} root_extent={} W_extent={}",
        e.len(),
        e.first(),
        e.last(),
        view.model().root_child_ids().len(),
        view.model().ordered_children(&parent("W")).unwrap().len()
    );
    let mut o = cap_owner(1025, true);
    let c = o.context();
    refused(
        &mut o,
        "oversize-1025-request-refused",
        c,
        SiblingRange {
            parent: parent("W"),
            start: 0,
            ids: qids(1025),
        },
        None,
        Expected::Local(WrapLiftError::OperationLimit),
    );
}
