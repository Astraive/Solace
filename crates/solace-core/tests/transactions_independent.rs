//! Independent external CORE-020 witness based on the original synthetic
//! QA reference `transaction-fixture-plan-v1` SHA-256 280bd3773937d343b2461e799c44735ca8bc9c07d1730ee64d90c62157c48218.
//! Native driver only: all snapshots, transition receipts and queue metadata
//! below must come from the actual session; no independent mock transaction
//! or fake history/store. No compact delta, selection/undo or host proof.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::{LookupError, Parent},
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    property_edits::PropertyChange,
    rich_text::{Mark, MarkSpan, RichText},
    transactions::{
        CommittedTransition, Operation, OperationEffect, TransactionBatch, TransactionContext,
        TransactionError, TransactionOutcome, TransactionSession,
    },
};
use std::sync::Arc;

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn parent(s: &str) -> Parent {
    Parent::Block(id(s))
}
fn rich(text: &str, runs: Vec<MarkSpan>) -> RichText {
    RichText::try_new(text.into(), runs).unwrap()
}
fn para(id_: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(id_),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(rich(text, vec![])),
    }
}
fn group(id_: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(id_),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|x| id(x)).collect(),
        text: None,
    }
}
fn initial() -> Arc<SchemaBoundSnapshot> {
    // Deliberately not definition/storage preorder. The actual admission
    // constructs the canonical index. Predecessor s0lar makes a genuine
    // successful seed transition to the independently expected base.
    let p1 = SchemaBlockInput {
        id: id("P1"),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(rich(
            "Ae\u{301}👩‍💻Z",
            vec![
                MarkSpan::new(1, 15, Mark::Bold),
                MarkSpan::new(4, 16, Mark::Emphasis),
            ],
        )),
    };
    let h1 = SchemaBlockInput {
        id: id("H1"),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(2))],
        child_ids: vec![],
        text: Some(rich("Notes", vec![])),
    };
    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    schema
        .admit_document(
            DocumentId::new("qa-txn-document").unwrap(),
            Revision::initial(),
            ["G1", "G2", "H1"].map(id).to_vec(),
            vec![
                h1,
                para("D1", "gone"),
                para("P3", "s0lar"),
                group("D", &["D1"]),
                p1,
                group("G2", &["P3", "D"]),
                para("P2", "keep"),
                group("G1", &["P1", "P2"]),
            ],
        )
        .ok()
        .unwrap()
        .snapshot()
}
fn replace(target: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte,
        end_byte,
        text: text.into(),
    }
}
fn insert(target: &str, p: &str, index: usize, text: &str) -> Operation {
    Operation::Insert {
        parent: parent(p),
        index,
        block: Block::paragraph(id(target), text.into()),
    }
}
fn mark(
    target: &str,
    start_byte: i64,
    end_byte: i64,
    kind: &str,
    action: MarkEditAction,
) -> Operation {
    Operation::EditMark {
        target: id(target),
        start_byte,
        end_byte,
        mark: kind.into(),
        action,
    }
}
fn delete(target: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(target)),
    }
}
fn move_to(target: &str, p: &str, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(target)),
        parent: parent(p),
        index,
    }
}
fn level(target: &str, value: i64) -> Operation {
    Operation::UpdateProperties {
        target: id(target),
        patch: vec![PropertyChange::Set {
            key: "level".into(),
            value: PropertyValue::Integer(value),
        }],
    }
}
fn apply(
    s: &mut TransactionSession,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, TransactionError> {
    s.apply(TransactionBatch {
        context: s.context(),
        operations,
    })
}
fn commit(s: &mut TransactionSession, ops: Vec<Operation>) -> Arc<CommittedTransition> {
    match apply(s, ops) {
        Ok(TransactionOutcome::Changed(c)) => c,
        _ => panic!("expected actual committed transition"),
    }
}
fn mixed() -> Vec<Operation> {
    vec![
        replace("P3", 0, 5, "lunar"),
        insert("P4", "G1", 1, "X"),
        mark("P4", 0, 1, "bold", MarkEditAction::Apply),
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
        level("H1", 4),
        delete("D"),
        mark("P4", 0, 1, "bold", MarkEditAction::Remove),
    ]
}

// Independently authored complete semantic rows; not reconstructed by the
// transaction implementation and not only a hash of selected fields.
#[derive(Debug, Eq, PartialEq)]
struct Row<'a> {
    id: &'a str,
    parent: Option<&'a str>,
    kind: BlockType,
    properties: BlockProperties,
    children: Vec<&'a str>,
    text: Option<&'a str>,
    marks: Vec<(usize, usize, Vec<Mark>)>,
}
fn g<'a>(id: &'a str, parent: Option<&'a str>, children: &[&'a str]) -> Row<'a> {
    Row {
        id,
        parent,
        kind: BlockType::Group,
        properties: BlockProperties::Empty,
        children: children.to_vec(),
        text: None,
        marks: vec![],
    }
}
fn p<'a>(
    id: &'a str,
    parent: Option<&'a str>,
    text: &'a str,
    marks: Vec<(usize, usize, Vec<Mark>)>,
) -> Row<'a> {
    Row {
        id,
        parent,
        kind: BlockType::Paragraph,
        properties: BlockProperties::Empty,
        children: vec![],
        text: Some(text),
        marks,
    }
}
fn h<'a>(id: &'a str, level: u8) -> Row<'a> {
    Row {
        id,
        parent: None,
        kind: BlockType::Heading,
        properties: BlockProperties::Heading {
            level: HeadingLevel::new(level).unwrap(),
        },
        children: vec![],
        text: Some("Notes"),
        marks: vec![],
    }
}
fn base_rows() -> Vec<Row<'static>> {
    use Mark::{Bold, Emphasis};
    vec![
        g("G1", None, &["P1", "P2"]),
        p(
            "P1",
            Some("G1"),
            "Ae\u{301}👩‍💻Z",
            vec![
                (1, 4, vec![Bold]),
                (4, 15, vec![Bold, Emphasis]),
                (15, 16, vec![Emphasis]),
            ],
        ),
        p("P2", Some("G1"), "keep", vec![]),
        g("G2", None, &["P3", "D"]),
        p("P3", Some("G2"), "solar", vec![]),
        g("D", Some("G2"), &["D1"]),
        p("D1", Some("D"), "gone", vec![]),
        h("H1", 2),
    ]
}
fn final_rows() -> Vec<Row<'static>> {
    use Mark::{Bold, Emphasis};
    vec![
        g("G1", None, &["P1", "P4", "P2"]),
        p("P1", Some("G1"), "Ae\u{301}", vec![(1, 4, vec![Bold])]),
        p("P4", Some("G1"), "X", vec![]),
        p("P2", Some("G1"), "keep", vec![]),
        g("G2", None, &["P3"]),
        p(
            "P3",
            Some("G2"),
            "lunar👩‍💻Z",
            vec![(5, 16, vec![Bold, Emphasis]), (16, 17, vec![Emphasis])],
        ),
        h("H1", 4),
    ]
}
fn rows(snapshot: &SchemaBoundSnapshot) -> Vec<Row<'_>> {
    assert_eq!(snapshot.model().document_id().as_str(), "qa-txn-document");
    assert_eq!(snapshot.schema_identity().id(), "solace.review-core");
    assert_eq!(snapshot.schema_identity().version(), 1);
    assert_eq!(snapshot.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(
        snapshot
            .root_child_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        ["G1", "G2", "H1"]
    );
    snapshot
        .blocks()
        .iter()
        .map(|block| {
            let lookup = snapshot.model().lookup(block.id()).unwrap();
            assert!(std::ptr::eq(block, lookup));
            let parent = snapshot.model().parent_of(block.id()).unwrap();
            assert!(
                snapshot
                    .model()
                    .ordered_children(parent)
                    .unwrap()
                    .contains(block.id())
            );
            assert_eq!(
                snapshot
                    .model()
                    .ordered_children(&Parent::Block(block.id().clone()))
                    .unwrap(),
                block.child_ids()
            );
            let parent = match parent {
                Parent::Root => None,
                Parent::Block(id) => Some(id.as_str()),
            };
            let marks = block.rich_text().map_or_else(Vec::new, |value| {
                value
                    .runs()
                    .iter()
                    .map(|r| (r.start_byte(), r.end_byte(), r.marks().iter().collect()))
                    .collect()
            });
            Row {
                id: block.id().as_str(),
                parent,
                kind: block.block_type(),
                properties: block.properties(),
                children: block.child_ids().iter().map(BlockId::as_str).collect(),
                text: block.text(),
                marks,
            }
        })
        .collect()
}

const TRACKED: &[&str] = &[
    "G1", "P1", "P2", "G2", "P3", "D", "D1", "H1", "P4", "P1b", "Z", "P2-new",
];
#[derive(Debug, Eq, PartialEq)]
struct OwnedRow {
    id: String,
    parent: Option<String>,
    kind: BlockType,
    properties: BlockProperties,
    children: Vec<String>,
    text: Option<String>,
    marks: Vec<(usize, usize, Vec<Mark>)>,
}
fn owned_rows(snapshot: &SchemaBoundSnapshot) -> Vec<OwnedRow> {
    rows(snapshot)
        .into_iter()
        .map(|r| OwnedRow {
            id: r.id.into(),
            parent: r.parent.map(str::to_owned),
            kind: r.kind,
            properties: r.properties,
            children: r.children.into_iter().map(str::to_owned).collect(),
            text: r.text.map(str::to_owned),
            marks: r.marks,
        })
        .collect()
}
struct Capture {
    base: Arc<SchemaBoundSnapshot>,
    semantic: Vec<OwnedRow>,
    context: TransactionContext,
    history: Vec<Arc<CommittedTransition>>,
    outbound: Vec<Arc<CommittedTransition>>,
    history_bytes: usize,
    outbound_bytes: usize,
    barrier: Option<Revision>,
    evicted: Option<Revision>,
    gap: Option<(Revision, Revision)>,
    retired: Vec<bool>,
}
fn capture(s: &TransactionSession) -> Capture {
    Capture {
        base: s.snapshot(),
        semantic: owned_rows(&s.snapshot()),
        context: s.context(),
        history: s.history_handoffs().entries().iter().cloned().collect(),
        outbound: s.outbound_handoffs().entries().iter().cloned().collect(),
        history_bytes: s.history_handoffs().byte_charge(),
        outbound_bytes: s.outbound_handoffs().byte_charge(),
        barrier: s.history_handoffs().barrier(),
        evicted: s.history_handoffs().evicted_through(),
        gap: s
            .outbound_handoffs()
            .gap()
            .map(|g| (g.from_revision(), g.latest_revision())),
        retired: TRACKED.iter().map(|x| s.is_retired_id(&id(x))).collect(),
    }
}
fn assert_unchanged(s: &TransactionSession, c: &Capture) {
    let now = s.snapshot();
    let context = s.context();
    assert!(context.same_lineage(&c.context));
    assert_eq!(context.document_id, c.context.document_id);
    assert_eq!(context.base_revision, c.context.base_revision);
    assert_eq!(context.schema_identity, c.context.schema_identity);
    assert_eq!(context.validation_profile, c.context.validation_profile);
    assert!(Arc::ptr_eq(&now, &c.base));
    assert_eq!(now.revision(), c.base.revision());
    assert_eq!(owned_rows(&now), c.semantic);
    assert_eq!(owned_rows(&c.base), c.semantic);
    assert_eq!(s.history_handoffs().byte_charge(), c.history_bytes);
    assert_eq!(s.outbound_handoffs().byte_charge(), c.outbound_bytes);
    assert_eq!(s.history_handoffs().barrier(), c.barrier);
    assert_eq!(s.history_handoffs().evicted_through(), c.evicted);
    assert_eq!(
        s.outbound_handoffs()
            .gap()
            .map(|g| (g.from_revision(), g.latest_revision())),
        c.gap
    );
    for (actual, old) in [
        (s.history_handoffs().entries(), &c.history),
        (s.outbound_handoffs().entries(), &c.outbound),
    ] {
        assert_eq!(actual.len(), old.len());
        for (x, y) in actual.iter().zip(old) {
            assert!(Arc::ptr_eq(x, y));
        }
    }
    assert_eq!(
        TRACKED
            .iter()
            .map(|x| s.is_retired_id(&id(x)))
            .collect::<Vec<_>>(),
        c.retired
    );
}
fn seeded() -> (TransactionSession, Arc<CommittedTransition>) {
    let mut s = TransactionSession::new(initial());
    let seed = commit(&mut s, vec![replace("P3", 1, 2, "o")]);
    assert_eq!(rows(&s.snapshot()), base_rows());
    assert_eq!(s.history_handoffs().entries().len(), 1);
    assert_eq!(s.outbound_handoffs().entries().len(), 1);
    assert!(Arc::ptr_eq(&s.history_handoffs().entries()[0], &seed));
    assert!(Arc::ptr_eq(&s.outbound_handoffs().entries()[0], &seed));
    (s, seed)
}
fn assert_rejected(
    result: Result<TransactionOutcome, TransactionError>,
    class: &str,
    reason: &str,
    index: Option<usize>,
) {
    let Err(TransactionError::Rejected(d)) = result else {
        panic!("expected actual typed refusal")
    };
    assert_eq!(d.class(), class);
    assert_eq!(d.reason(), reason);
    assert_eq!(d.profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(d.operation_index(), index);
    let rendered = format!("{d:?}");
    for raw in ["synthetic-unreviewed-mark", "foreign-doc", "later-missing"] {
        assert!(!rendered.contains(raw));
    }
}

#[test]
fn independent_full_model_witness_with_actual_prior_transition_and_exact_index() {
    let (mut s, seed) = seeded();
    let retained = s.snapshot();
    let base_revision = retained.revision();
    let receipt = commit(&mut s, mixed());
    let now = s.snapshot();
    assert_eq!(receipt.base_revision(), base_revision);
    assert_eq!(receipt.revision(), base_revision.checked_next().unwrap());
    assert_eq!(now.revision(), receipt.revision());
    assert!(!Arc::ptr_eq(&now, &retained));
    assert_eq!(rows(&retained), base_rows());
    assert_eq!(rows(&now), final_rows());
    for missing in ["D", "D1", "P1b"] {
        assert!(matches!(
            now.model().lookup(&id(missing)),
            Err(LookupError::UnknownBlock)
        ));
        assert!(s.is_retired_id(&id(missing)));
    }
    let expected = [
        (0, 8, 34, 23),
        (1, 9, 35, 24),
        (2, 9, 35, 24),
        (3, 10, 35, 25),
        (4, 10, 35, 25),
        (5, 9, 35, 24),
        (6, 9, 35, 24),
        (7, 7, 31, 22),
        (8, 7, 31, 22),
    ];
    assert_eq!(
        receipt
            .effects()
            .iter()
            .map(|e| (
                e.operation_index,
                e.counts.live_blocks,
                e.counts.text_bytes,
                e.counts.property_bytes
            ))
            .collect::<Vec<_>>(),
        expected
    );
    // These are actual localized accepted operation facts from the stage,
    // not a compact renderer delta or guessed selection mapping. Match
    // exact identity participants, old/new staged locations and text extent.
    let effects = receipt.effects();
    assert!(
        matches!(&effects[0].effect,OperationEffect::TextSplice{id:target,start_byte:0,end_byte:5,inserted_text} if target==&id("P3") && inserted_text=="lunar")
    );
    assert!(
        matches!(&effects[1].effect,OperationEffect::Insert{id:target,parent:p,index:1} if target==&id("P4") && p==&parent("G1"))
    );
    assert!(
        matches!(&effects[2].effect,OperationEffect::Mark{id:target,start_byte:0,end_byte:1,mark:Mark::Bold,action:MarkEditAction::Apply} if target==&id("P4"))
    );
    assert!(
        matches!(&effects[3].effect,OperationEffect::Split{first_id,second_id,parent:p,second_index:1,split_byte:4} if first_id==&id("P1") && second_id==&id("P1b") && p==&parent("G1"))
    );
    assert!(
        matches!(&effects[4].effect,OperationEffect::Move{id:target,source_parent,source_index:1,destination_parent,destination_index:1} if target==&id("P1b") && source_parent==&parent("G1") && destination_parent==&parent("G2"))
    );
    assert!(
        matches!(&effects[5].effect,OperationEffect::Join{left,right,survivor,parent:p,survivor_index:0,old_left_byte_extent:5,removed} if left==&id("P3") && right==&id("P1b") && survivor==&id("P3") && p==&parent("G2") && removed==&id("P1b"))
    );
    assert!(
        matches!(&effects[6].effect,OperationEffect::Properties{id:target,entries} if target==&id("H1") && entries==&vec![("level".into(),PropertyValue::Integer(4))])
    );
    assert!(
        matches!(&effects[7].effect,OperationEffect::Delete{parent:p,index:1,removed} if p==&parent("G2") && removed==&vec![id("D"),id("D1")])
    );
    assert!(
        matches!(&effects[8].effect,OperationEffect::Mark{id:target,start_byte:0,end_byte:1,mark:Mark::Bold,action:MarkEditAction::Remove} if target==&id("P4"))
    );
    assert!(receipt.context().same_lineage(&s.context()));
    assert_eq!(receipt.document_id().as_str(), "qa-txn-document");
    let charge = seed
        .handoff_charge()
        .unwrap()
        .checked_add(receipt.handoff_charge().unwrap())
        .unwrap();
    assert_eq!(s.history_handoffs().byte_charge(), charge);
    assert_eq!(s.outbound_handoffs().byte_charge(), charge);

    for entries in [
        s.history_handoffs().entries(),
        s.outbound_handoffs().entries(),
    ] {
        assert_eq!(entries.len(), 2);
        assert!(Arc::ptr_eq(&entries[0], &seed));
        assert!(Arc::ptr_eq(&entries[1], &receipt));
    }
    assert!(s.history_handoffs().barrier().is_none());
    assert!(s.outbound_handoffs().gap().is_none());
}

#[test]
fn failure_after_eight_distinct_staged_operations_never_poisoned_actual_state_or_handoffs() {
    // Prior eight candidate operations already insert, format, split,
    // move, join/retire, property-update and delete a nested subtree.
    // An invalid ninth operation must roll back all of those stage effects,
    // not merely a single earlier text splice. Reuse same actual seeded
    // session across independent refused calls to show no latent poisoning.
    let (mut s, _seed) = seeded();
    let old = capture(&s);
    let errors = [
        (
            mark(
                "P4",
                0,
                0,
                "synthetic-unreviewed-mark",
                MarkEditAction::Apply,
            ),
            "schema-mismatch",
            "unknown-mark",
        ),
        (
            insert("P1b", "G1", usize::MAX, "recycle"),
            "invalid-target",
            "duplicate-block-id",
        ),
        (move_to("G1", "G1", usize::MAX), "invalid-target", "cycle"),
        (
            mark("P4", 0, 0, "bold", MarkEditAction::Remove),
            "invalid-range",
            "invalid-interval",
        ),
    ];
    for (fault, class, reason) in errors {
        let mut ops = mixed();
        ops.pop();
        ops.push(fault);
        ops.push(replace("later-missing", 0, 0, "x"));
        assert_rejected(apply(&mut s, ops), class, reason, Some(8));
        assert_unchanged(&s, &old);
        assert_eq!(rows(&s.snapshot()), base_rows());
        for transient in ["P4", "P1b"] {
            assert!(!s.is_retired_id(&id(transient)));
            assert!(matches!(
                s.snapshot().model().lookup(&id(transient)),
                Err(LookupError::UnknownBlock)
            ));
        }
    }
    // Every same staged identity can still be used appropriately in a valid
    // retry, and retirement appears only for the actual committed batch.
    let receipt = commit(&mut s, mixed());
    assert_eq!(rows(&s.snapshot()), final_rows());
    assert_eq!(rows(&old.base), base_rows());
    assert_eq!(
        receipt.revision(),
        old.base.revision().checked_next().unwrap()
    );
    for missing in ["P1b", "D", "D1"] {
        assert!(s.is_retired_id(&id(missing)));
    }
}

fn over_count_with_malformed_first() -> Vec<Operation> {
    let mut ops = vec![Operation::UpdateProperties {
        target: id("H1"),
        patch: vec![
            PropertyChange::Set {
                key: "level".into(),
                value: PropertyValue::Integer(2),
            },
            PropertyChange::Unset {
                key: "level".into(),
            },
        ],
    }];
    ops.extend((0..1024).map(|_| mark("P1", 1, 4, "bold", MarkEditAction::Apply)));
    ops
}
#[test]
fn actual_readable_context_precedence_before_bounded_input_preflight() {
    let (mut s, _seed) = seeded();
    let old = capture(&s);
    // Multi-defect real operation inputs, not direct calls to an isolated
    // helper. No stale or wrong lineage may be hidden by a payload guard.
    let mut c = s.context();
    c.schema_identity = SchemaIdentity::new("unknown-synthetic-schema", 1).unwrap();
    c.document_id = DocumentId::new("foreign-doc").unwrap();
    c.base_revision = Revision::initial();
    assert_rejected(
        s.apply(TransactionBatch {
            context: c,
            operations: over_count_with_malformed_first(),
        }),
        "schema-mismatch",
        "unsupported-schema",
        None,
    );
    assert_unchanged(&s, &old);
    let mut c = s.context();
    c.validation_profile = "unknown".into();
    c.document_id = DocumentId::new("foreign-doc").unwrap();
    c.base_revision = Revision::initial();
    assert_rejected(
        s.apply(TransactionBatch {
            context: c,
            operations: over_count_with_malformed_first(),
        }),
        "schema-mismatch",
        "unsupported-validation-profile",
        None,
    );
    assert_unchanged(&s, &old);
    let mut c = s.context();
    c.document_id = DocumentId::new("foreign-doc").unwrap();
    c.base_revision = Revision::initial();
    assert_rejected(
        s.apply(TransactionBatch {
            context: c,
            operations: over_count_with_malformed_first(),
        }),
        "invalid-target",
        "wrong-document",
        None,
    );
    assert_unchanged(&s, &old);
    let mut c = s.context();
    c.base_revision = Revision::initial();
    assert_rejected(
        s.apply(TransactionBatch {
            context: c,
            operations: over_count_with_malformed_first(),
        }),
        "stale-revision",
        "base-revision-mismatch",
        None,
    );
    assert_unchanged(&s, &old);
    let foreign = TransactionSession::new(s.snapshot());
    assert_rejected(
        s.apply(TransactionBatch {
            context: foreign.context(),
            operations: over_count_with_malformed_first(),
        }),
        "invalid-target",
        "wrong-document",
        None,
    );
    assert_unchanged(&s, &old);
    assert_rejected(
        apply(&mut s, over_count_with_malformed_first()),
        "quota-rejected",
        "limit-exceeded",
        None,
    );
    assert_unchanged(&s, &old);
}

#[test]
fn no_change_and_rejection_preserve_already_committed_retirement_and_real_prior_entries() {
    let (mut s, seed) = seeded();
    let deletion = commit(&mut s, vec![delete("D")]);
    assert!(s.is_retired_id(&id("D")));
    assert!(s.is_retired_id(&id("D1")));
    let mut after_delete = base_rows();
    after_delete.retain(|row| row.id != "D" && row.id != "D1");
    after_delete
        .iter_mut()
        .find(|row| row.id == "G2")
        .unwrap()
        .children = vec!["P3"];
    assert_eq!(rows(&s.snapshot()), after_delete);
    assert!(Arc::ptr_eq(&s.history_handoffs().entries()[0], &seed));
    assert!(Arc::ptr_eq(&s.history_handoffs().entries()[1], &deletion));
    let old = capture(&s);
    for ops in [
        vec![],
        vec![mark("P1", 1, 4, "bold", MarkEditAction::Apply)],
        vec![replace("P3", 0, 5, "lunar"), replace("P3", 0, 5, "solar")],
        vec![insert("Z", "G1", 1, "X"), delete("Z")],
    ] {
        let Ok(TransactionOutcome::NoChange { context, revision }) = apply(&mut s, ops) else {
            panic!("expected explicit NoChange")
        };
        assert_eq!(revision, old.base.revision());
        assert!(context.same_lineage(&old.context));
        assert_eq!(context.document_id, old.context.document_id);
        assert_eq!(context.base_revision, old.context.base_revision);
        assert_eq!(context.schema_identity, old.context.schema_identity);
        assert_eq!(context.validation_profile, old.context.validation_profile);
        assert_unchanged(&s, &old);
    }
    assert_rejected(
        apply(&mut s, vec![insert("D1", "G1", 1, "recycle")]),
        "invalid-target",
        "duplicate-block-id",
        Some(0),
    );
    assert_unchanged(&s, &old);
    assert!(!s.is_retired_id(&id("Z")));
    let fresh = commit(&mut s, vec![insert("Z", "G1", 1, "X")]);
    assert_eq!(
        fresh.revision(),
        old.base.revision().checked_next().unwrap()
    );
    assert!(s.is_retired_id(&id("D")));
    assert!(s.is_retired_id(&id("D1")));
    assert!(!s.is_retired_id(&id("Z")));
    // Same displayed text under a different stable identity is not NoChange.
    let before = s.snapshot();
    let equal_text = commit(
        &mut s,
        vec![delete("P2"), insert("P2-new", "G1", 2, "keep")],
    );
    assert_eq!(equal_text.base_revision(), before.revision());
    assert_eq!(
        equal_text.revision(),
        before.revision().checked_next().unwrap()
    );
    assert!(s.is_retired_id(&id("P2")));
    assert_eq!(
        s.snapshot().model().lookup(&id("P2-new")).unwrap().text(),
        Some("keep")
    );
}

#[test]
fn changed_receipt_keeps_original_operation_indices_and_omits_valid_noop_facts() {
    let (mut s, seed) = seeded();
    let base = s.snapshot();
    let receipt = commit(
        &mut s,
        vec![
            mark("P1", 1, 4, "bold", MarkEditAction::Apply), // duplicate existing mark
            replace("P3", 0, 5, "lunar"),
            move_to("P1", "G1", 0), // existing post-detach position
            level("H1", 2),         // same known property
            insert("P4", "G1", 1, "X"),
            mark("P4", 0, 1, "bold", MarkEditAction::Remove), // absent mark
        ],
    );
    assert_eq!(receipt.base_revision(), base.revision());
    assert_eq!(receipt.revision(), base.revision().checked_next().unwrap());
    assert_eq!(
        receipt
            .effects()
            .iter()
            .map(|effect| effect.operation_index)
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert!(
        matches!(&receipt.effects()[0].effect,OperationEffect::TextSplice{id:target,start_byte:0,end_byte:5,inserted_text} if target==&id("P3") && inserted_text=="lunar")
    );
    assert!(
        matches!(&receipt.effects()[1].effect,OperationEffect::Insert{id:target,parent:p,index:1} if target==&id("P4") && p==&parent("G1"))
    );
    assert_eq!(receipt.effects()[0].counts.live_blocks, 8);
    assert_eq!(receipt.effects()[1].counts.live_blocks, 9);
    let mut expected = base_rows();
    expected.iter_mut().find(|r| r.id == "G1").unwrap().children = vec!["P1", "P4", "P2"];
    expected.iter_mut().find(|r| r.id == "P3").unwrap().text = Some("lunar");
    expected.insert(2, p("P4", Some("G1"), "X", vec![]));
    assert_eq!(rows(&s.snapshot()), expected);
    assert_eq!(rows(&base), base_rows());
    for entries in [
        s.history_handoffs().entries(),
        s.outbound_handoffs().entries(),
    ] {
        assert_eq!(entries.len(), 2);
        assert!(Arc::ptr_eq(&entries[0], &seed));
        assert!(Arc::ptr_eq(&entries[1], &receipt));
    }
}
