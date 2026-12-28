// Private CORE020 driver draft; API names converge with actual implementation.
// Expected semantic fixtures are independently authored by QA, not observed
// product outputs. Final source must rerun actual accepted dependency tree.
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
        AppliedCounts, CommittedTransition, Operation, TransactionBatch, TransactionError,
        TransactionOutcome, TransactionSession, ValidationDiagnostic,
    },
};
use std::sync::Arc;

fn bid(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}
fn parent(id: &str) -> Parent {
    Parent::Block(bid(id))
}
fn plain(text: &str) -> RichText {
    RichText::try_new(text.into(), vec![]).unwrap()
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
fn admit(roots: &[&str], blocks: Vec<SchemaBlockInput>) -> Arc<SchemaBoundSnapshot> {
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new("qa-txn-document").unwrap(),
            Revision::initial(),
            roots.iter().map(|id| bid(id)).collect(),
            blocks,
        )
        .ok()
        .unwrap()
        .snapshot()
}
fn base_small(p3: &str) -> Arc<SchemaBoundSnapshot> {
    let p1 = RichText::try_new(
        "Ae\u{301}👩‍💻Z".into(),
        vec![
            MarkSpan::new(1, 15, Mark::Bold),
            MarkSpan::new(4, 16, Mark::Emphasis),
        ],
    )
    .unwrap();
    admit(
        &["G1", "G2", "H1"],
        vec![
            paragraph("D1", plain("gone")),
            group("G1", &["P1", "P2"]),
            paragraph("P2", plain("keep")),
            group("D", &["D1"]),
            paragraph("P1", p1),
            heading("H1", 2, plain("Notes")),
            group("G2", &["P3", "D"]),
            paragraph("P3", plain(p3)),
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
fn insert(id: &str, p: Parent, index: usize, text: &str) -> Operation {
    Operation::Insert {
        parent: p,
        index,
        block: Block::paragraph(bid(id), text.into()),
    }
}
fn mark(id: &str, start_byte: i64, end_byte: i64, kind: &str, action: MarkEditAction) -> Operation {
    Operation::EditMark {
        target: bid(id),
        start_byte,
        end_byte,
        mark: kind.into(),
        action,
    }
}
fn delete(id: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(bid(id)),
    }
}
fn move_to(id: &str, p: Parent, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(bid(id)),
        parent: p,
        index,
    }
}
fn set_level(id: &str, level: i64) -> Operation {
    patch(
        id,
        vec![PropertyChange::Set {
            key: "level".into(),
            value: PropertyValue::Integer(level),
        }],
    )
}
fn patch(id: &str, patch: Vec<PropertyChange>) -> Operation {
    Operation::UpdateProperties {
        target: bid(id),
        patch,
    }
}
fn apply(
    session: &mut TransactionSession,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, TransactionError> {
    session.apply(TransactionBatch {
        context: session.context(),
        operations,
    })
}
fn changed(session: &mut TransactionSession, ops: Vec<Operation>) -> Arc<CommittedTransition> {
    match apply(session, ops) {
        Ok(TransactionOutcome::Changed(receipt)) => receipt,
        _ => panic!("expected actual state-changing transition"),
    }
}
fn seeded() -> (TransactionSession, Arc<CommittedTransition>) {
    let mut session = TransactionSession::new(base_small("s0lar"));
    let seed = changed(&mut session, vec![replace("P3", 1, 2, "o")]);
    assert_eq!(
        session
            .snapshot()
            .model()
            .lookup(&bid("P3"))
            .unwrap()
            .text(),
        Some("solar")
    );
    assert_eq!(session.history_handoffs().entries().len(), 1);
    assert_eq!(session.outbound_handoffs().entries().len(), 1);
    assert!(Arc::ptr_eq(&seed, &session.history_handoffs().entries()[0]));
    assert!(Arc::ptr_eq(
        &seed,
        &session.outbound_handoffs().entries()[0]
    ));
    (session, seed)
}

fn rejected(
    result: Result<TransactionOutcome, TransactionError>,
    class: &str,
    reason: &str,
    index: Option<usize>,
) -> ValidationDiagnostic {
    let Err(TransactionError::Rejected(error)) = result else {
        panic!("expected typed validation refusal");
    };
    assert_eq!(error.class(), class);
    assert_eq!(error.reason(), reason);
    assert_eq!(error.profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(error.operation_index(), index);
    error
}

fn snapshot_counts(snapshot: &SchemaBoundSnapshot) -> AppliedCounts {
    let text_bytes = snapshot
        .blocks()
        .iter()
        .map(|b| b.text().map_or(0, str::len))
        .sum();
    let property_bytes = snapshot
        .blocks()
        .iter()
        .map(|b| {
            if b.block_type() == BlockType::Heading {
                16
            } else {
                1
            }
        })
        .sum();
    AppliedCounts {
        live_blocks: snapshot.blocks().len(),
        text_bytes,
        property_bytes,
    }
}
fn roots_and_ids(snapshot: &SchemaBoundSnapshot, roots: &[&str], ids: &[&str]) {
    assert_eq!(
        snapshot
            .root_child_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        roots
    );
    assert_eq!(
        snapshot
            .blocks()
            .iter()
            .map(|b| b.id().as_str())
            .collect::<Vec<_>>(),
        ids
    );
    for b in snapshot.blocks() {
        let lookup = snapshot.model().lookup(b.id()).unwrap();
        assert!(std::ptr::eq(b, lookup));
        let p = snapshot.model().parent_of(b.id()).unwrap();
        assert!(
            snapshot
                .model()
                .ordered_children(p)
                .unwrap()
                .contains(b.id())
        );
        assert_eq!(
            snapshot
                .model()
                .ordered_children(&Parent::Block(b.id().clone()))
                .unwrap(),
            b.child_ids()
        );
    }
}
fn assert_base(snapshot: &SchemaBoundSnapshot) {
    roots_and_ids(
        snapshot,
        &["G1", "G2", "H1"],
        &["G1", "P1", "P2", "G2", "P3", "D", "D1", "H1"],
    );
    assert_eq!(
        snapshot_counts(snapshot),
        AppliedCounts {
            live_blocks: 8,
            text_bytes: 34,
            property_bytes: 23
        }
    );
    assert_eq!(
        snapshot.model().lookup(&bid("P3")).unwrap().text(),
        Some("solar")
    );
    assert_eq!(
        snapshot.model().lookup(&bid("H1")).unwrap().properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        }
    );
}
fn mark_runs(snapshot: &SchemaBoundSnapshot, id: &str) -> Vec<(usize, usize, Vec<Mark>)> {
    snapshot
        .model()
        .lookup(&bid(id))
        .unwrap()
        .rich_text()
        .unwrap()
        .runs()
        .iter()
        .map(|r| (r.start_byte(), r.end_byte(), r.marks().iter().collect()))
        .collect()
}

#[test]
fn mixed_nine_operations_use_staged_targets_publish_once_and_keep_seeded_handoffs() {
    let (mut session, seed) = seeded();
    let old = session.snapshot();
    let receipt = changed(
        &mut session,
        vec![
            replace("P3", 0, 5, "lunar"),
            insert("P4", parent("G1"), 1, "X"),
            mark("P4", 0, 1, "bold", MarkEditAction::Apply),
            Operation::Split {
                target: bid("P1"),
                split_byte: 4,
                new_id: bid("P1b"),
                second_type: BlockType::Paragraph,
            },
            move_to("P1b", parent("G2"), 1),
            Operation::Join {
                left: bid("P3"),
                right: bid("P1b"),
                survivor: bid("P3"),
            },
            set_level("H1", 4),
            delete("D"),
            mark("P4", 0, 1, "bold", MarkEditAction::Remove),
        ],
    );
    assert_eq!(receipt.base_revision(), old.revision());
    assert_eq!(receipt.revision(), old.revision().checked_next().unwrap());
    let now = session.snapshot();
    assert_eq!(now.revision(), receipt.revision());
    assert!(!Arc::ptr_eq(&old, &now));
    let actual = receipt
        .effects()
        .iter()
        .map(|e| {
            (
                e.operation_index,
                e.counts.live_blocks,
                e.counts.text_bytes,
                e.counts.property_bytes,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        vec![
            (0, 8, 34, 23),
            (1, 9, 35, 24),
            (2, 9, 35, 24),
            (3, 10, 35, 25),
            (4, 10, 35, 25),
            (5, 9, 35, 24),
            (6, 9, 35, 24),
            (7, 7, 31, 22),
            (8, 7, 31, 22)
        ]
    );
    roots_and_ids(
        &now,
        &["G1", "G2", "H1"],
        &["G1", "P1", "P4", "P2", "G2", "P3", "H1"],
    );
    assert_eq!(
        snapshot_counts(&now),
        AppliedCounts {
            live_blocks: 7,
            text_bytes: 31,
            property_bytes: 22
        }
    );
    assert_eq!(
        now.model().lookup(&bid("G1")).unwrap().child_ids(),
        &[bid("P1"), bid("P4"), bid("P2")]
    );
    assert_eq!(
        now.model().lookup(&bid("G2")).unwrap().child_ids(),
        &[bid("P3")]
    );
    assert_eq!(
        now.model().lookup(&bid("P1")).unwrap().text(),
        Some("Ae\u{301}")
    );
    assert_eq!(mark_runs(&now, "P1"), vec![(1, 4, vec![Mark::Bold])]);
    assert_eq!(
        now.model().lookup(&bid("P3")).unwrap().text(),
        Some("lunar👩‍💻Z")
    );
    assert_eq!(
        mark_runs(&now, "P3"),
        vec![
            (5, 16, vec![Mark::Bold, Mark::Emphasis]),
            (16, 17, vec![Mark::Emphasis])
        ]
    );
    assert_eq!(now.model().lookup(&bid("P4")).unwrap().text(), Some("X"));
    assert!(mark_runs(&now, "P4").is_empty());
    assert_eq!(
        now.model().lookup(&bid("P2")).unwrap().rich_text(),
        old.model().lookup(&bid("P2")).unwrap().rich_text()
    );
    assert_eq!(
        now.model().lookup(&bid("H1")).unwrap().properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(4).unwrap()
        }
    );
    for removed in ["P1b", "D", "D1"] {
        assert!(matches!(
            now.model().lookup(&bid(removed)),
            Err(LookupError::UnknownBlock)
        ));
        assert!(session.is_retired_id(&bid(removed)));
    }
    assert_base(&old);
    for entries in [
        session.history_handoffs().entries(),
        session.outbound_handoffs().entries(),
    ] {
        assert_eq!(entries.len(), 2);
        assert!(Arc::ptr_eq(&entries[0], &seed));
        assert!(Arc::ptr_eq(&entries[1], &receipt));
    }
}

struct Checkpoint {
    snapshot: Arc<SchemaBoundSnapshot>,
    history: Vec<Arc<CommittedTransition>>,
    outbound: Vec<Arc<CommittedTransition>>,
    history_bytes: usize,
    outbound_bytes: usize,
    history_barrier: Option<Revision>,
    history_evicted: Option<Revision>,
    gap: Option<(Revision, Revision)>,
    tracked_retired: Vec<(BlockId, bool)>,
}
fn checkpoint(s: &TransactionSession) -> Checkpoint {
    Checkpoint {
        snapshot: s.snapshot(),
        history: s.history_handoffs().entries().iter().cloned().collect(),
        outbound: s.outbound_handoffs().entries().iter().cloned().collect(),
        history_bytes: s.history_handoffs().byte_charge(),
        outbound_bytes: s.outbound_handoffs().byte_charge(),
        history_barrier: s.history_handoffs().barrier(),
        history_evicted: s.history_handoffs().evicted_through(),
        gap: s
            .outbound_handoffs()
            .gap()
            .map(|g| (g.from_revision(), g.latest_revision())),
        tracked_retired: ["Z", "D", "D1", "P1b", "H1"]
            .iter()
            .map(|id| (bid(id), s.is_retired_id(&bid(id))))
            .collect(),
    }
}
fn unchanged(s: &TransactionSession, c: &Checkpoint) {
    assert!(Arc::ptr_eq(&s.snapshot(), &c.snapshot));
    assert_eq!(s.snapshot().revision(), c.snapshot.revision());
    assert_eq!(s.history_handoffs().byte_charge(), c.history_bytes);
    assert_eq!(s.outbound_handoffs().byte_charge(), c.outbound_bytes);
    assert_eq!(s.history_handoffs().barrier(), c.history_barrier);
    assert_eq!(s.history_handoffs().evicted_through(), c.history_evicted);
    assert_eq!(
        s.outbound_handoffs()
            .gap()
            .map(|g| (g.from_revision(), g.latest_revision())),
        c.gap
    );
    for (actual, previous) in [
        (s.history_handoffs().entries(), &c.history),
        (s.outbound_handoffs().entries(), &c.outbound),
    ] {
        assert_eq!(actual.len(), previous.len());
        for (a, b) in actual.iter().zip(previous) {
            assert!(Arc::ptr_eq(a, b));
        }
    }
    for (id, retired) in &c.tracked_retired {
        assert_eq!(s.is_retired_id(id), *retired);
    }
}

#[test]
fn late_rejection_and_stale_preserve_actual_prior_receipt_and_retirement_then_retry() {
    let (mut session, _) = seeded();
    let c = checkpoint(&session);
    rejected(
        apply(
            &mut session,
            vec![
                insert("Z", parent("G1"), 1, "X"),
                delete("Z"),
                patch(
                    "H1",
                    vec![PropertyChange::Unset {
                        key: "level".into(),
                    }],
                ),
            ],
        ),
        "schema-mismatch",
        "invalid-property",
        Some(2),
    );
    unchanged(&session, &c);
    assert_base(&session.snapshot());
    let mut context = session.context();
    context.base_revision = Revision::initial();
    rejected(
        session.apply(TransactionBatch {
            context,
            operations: vec![replace("P3", 0, 5, "lunar")],
        }),
        "stale-revision",
        "base-revision-mismatch",
        None,
    );
    unchanged(&session, &c);
    // Tentative ID creation and deletion did not leak.
    changed(&mut session, vec![insert("Z", parent("G1"), 1, "X")]);
    assert!(!session.is_retired_id(&bid("Z")));
}

#[test]
fn wrong_context_and_all_legal_net_no_change_preserve_real_prior_handoffs() {
    let (mut session, _) = seeded();
    let c = checkpoint(&session);
    let foreign = TransactionSession::new(session.snapshot());
    rejected(
        session.apply(TransactionBatch {
            context: foreign.context(),
            operations: vec![replace("P3", 0, 5, "lunar")],
        }),
        "invalid-target",
        "wrong-document",
        None,
    );
    unchanged(&session, &c);
    let mut context = session.context();
    context.document_id = DocumentId::new("different").unwrap();
    rejected(
        session.apply(TransactionBatch {
            context,
            operations: vec![],
        }),
        "invalid-target",
        "wrong-document",
        None,
    );
    let mut context = session.context();
    context.schema_identity = SchemaIdentity::new("unknown", 1).unwrap();
    rejected(
        session.apply(TransactionBatch {
            context,
            operations: vec![],
        }),
        "schema-mismatch",
        "unsupported-schema",
        None,
    );
    let mut context = session.context();
    context.validation_profile = "unknown".into();
    rejected(
        session.apply(TransactionBatch {
            context,
            operations: vec![],
        }),
        "schema-mismatch",
        "unsupported-validation-profile",
        None,
    );
    unchanged(&session, &c);
    for ops in [
        vec![],
        vec![mark("P1", 1, 4, "bold", MarkEditAction::Apply)],
        vec![move_to("P1", parent("G1"), 0)],
        vec![replace("P3", 0, 5, "lunar"), replace("P3", 0, 5, "solar")],
        vec![insert("Z", parent("G1"), 1, "X"), delete("Z")],
    ] {
        assert!(
            matches!(apply(&mut session,ops),Ok(TransactionOutcome::NoChange{revision,..}) if revision==c.snapshot.revision())
        );
        unchanged(&session, &c);
    }
    changed(&mut session, vec![insert("Z", parent("G1"), 1, "X")]);
}

#[test]
fn committed_retired_ids_are_not_reusable_in_future_batches() {
    let (mut session, _) = seeded();
    changed(&mut session, vec![delete("D")]);
    let c = checkpoint(&session);
    assert!(session.is_retired_id(&bid("D")));
    assert!(session.is_retired_id(&bid("D1")));
    rejected(
        apply(&mut session, vec![insert("D1", parent("G1"), 1, "new")]),
        "invalid-target",
        "duplicate-block-id",
        Some(0),
    );
    unchanged(&session, &c);
    rejected(
        apply(&mut session, vec![replace("D1", 0, 0, "x")]),
        "invalid-target",
        "deleted-block",
        Some(0),
    );
    unchanged(&session, &c);
}

#[test]
fn independent_late_validation_contrasts_preserve_real_seeded_state() {
    let (mut session, _) = seeded();
    let c = checkpoint(&session);
    type RefusalCase = (
        Vec<Operation>,
        &'static str,
        &'static str,
        usize,
        Option<(&'static str, usize)>,
    );
    let cases: Vec<RefusalCase> = vec![
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                mark("P1", 1, 4, "unknown", MarkEditAction::Apply),
            ],
            "schema-mismatch",
            "unknown-mark",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                patch(
                    "H1",
                    vec![PropertyChange::Set {
                        key: "unknown".into(),
                        value: PropertyValue::Null,
                    }],
                ),
            ],
            "schema-mismatch",
            "invalid-property",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                patch(
                    "H1",
                    vec![PropertyChange::Set {
                        key: "level".into(),
                        value: PropertyValue::Text("4".into()),
                    }],
                ),
            ],
            "schema-mismatch",
            "invalid-property",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                patch(
                    "H1",
                    vec![
                        PropertyChange::Set {
                            key: "level".into(),
                            value: PropertyValue::Integer(3),
                        },
                        PropertyChange::Unset {
                            key: "level".into(),
                        },
                    ],
                ),
            ],
            "malformed-data",
            "duplicate-property-key",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                replace("never-lived", 0, 0, "x"),
            ],
            "invalid-target",
            "missing-block",
            1,
            None,
        ),
        (
            vec![delete("D"), replace("D1", 0, 0, "x")],
            "invalid-target",
            "deleted-block",
            1,
            None,
        ),
        (
            vec![delete("D"), insert("D1", parent("G1"), 1, "x")],
            "invalid-target",
            "duplicate-block-id",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                move_to("G2", parent("D"), usize::MAX),
            ],
            "invalid-target",
            "cycle",
            1,
            None,
        ),
        (
            vec![
                insert("P4", parent("G1"), 1, "X"),
                move_to("P4", parent("G1"), 3),
            ],
            "invalid-range",
            "invalid-index",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                mark("P1", 3, 4, "bold", MarkEditAction::Apply),
            ],
            "invalid-range",
            "not-scalar-boundary",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                mark("P1", 2, 4, "bold", MarkEditAction::Apply),
            ],
            "invalid-range",
            "not-grapheme-boundary",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                mark("P1", 1, 1, "bold", MarkEditAction::Apply),
            ],
            "invalid-range",
            "invalid-interval",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                mark("P1", 4, 1, "bold", MarkEditAction::Apply),
            ],
            "invalid-range",
            "invalid-interval",
            1,
            None,
        ),
        (
            vec![replace("P3", 0, 5, "lunar"), replace("G1", 0, 0, "x")],
            "invalid-target",
            "non-text-target",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                insert("P5", parent("G1"), 1, &"a".repeat(1_048_577)),
            ],
            "quota-rejected",
            "limit-exceeded",
            1,
            Some(("block-text-bytes", 1_048_576)),
        ),
        (
            vec![
                insert("Z", parent("G1"), 1, "X"),
                mark("Z", 0, 1, "unknown", MarkEditAction::Apply),
                delete("Z"),
            ],
            "schema-mismatch",
            "unknown-mark",
            1,
            None,
        ),
        (
            vec![
                replace("P3", 0, 5, "lunar"),
                Operation::Delete {
                    target: DeletionTarget::Root,
                },
            ],
            "invalid-target",
            "root-misuse",
            1,
            None,
        ),
    ];
    for (ops, class, reason, index, limit) in cases {
        let error = rejected(apply(&mut session, ops), class, reason, Some(index));
        assert_eq!(error.limit(), limit);
        unchanged(&session, &c);
        assert_base(&session.snapshot());
    }
}

#[test]
fn actual_handoff_count_limit_evicts_whole_intake_and_marks_outbound_gap_only_on_changed() {
    let mut session = TransactionSession::new(admit(&["P0"], vec![paragraph("P0", plain(""))]));
    let initial = session.snapshot().revision();
    let mut first = None;
    for i in 0..101 {
        let receipt = changed(&mut session, vec![replace("P0", i, i, "x")]);
        if i == 0 {
            first = Some(receipt);
        }
    }
    assert_eq!(
        session
            .snapshot()
            .model()
            .lookup(&bid("P0"))
            .unwrap()
            .text()
            .unwrap()
            .len(),
        101
    );
    assert_eq!(session.history_handoffs().entries().len(), 100);
    assert_eq!(
        session.history_handoffs().evicted_through(),
        Some(first.as_ref().unwrap().revision())
    );
    let gap = session
        .outbound_handoffs()
        .gap()
        .expect("explicit pending queue continuity gap");
    assert_eq!(gap.from_revision(), initial);
    assert_eq!(gap.latest_revision(), session.snapshot().revision());
    let c = checkpoint(&session);
    rejected(
        apply(
            &mut session,
            vec![replace("P0", 101, 101, "y"), replace("not-live", 0, 0, "z")],
        ),
        "invalid-target",
        "missing-block",
        Some(1),
    );
    unchanged(&session, &c);
    assert!(matches!(
        apply(&mut session, vec![]),
        Ok(TransactionOutcome::NoChange { .. })
    ));
    unchanged(&session, &c);
}

#[test]
fn whole_batch_payload_limit_and_oversized_actual_handoff_are_distinct() {
    let mut session = TransactionSession::new(admit(&["P0"], vec![paragraph("P0", plain(""))]));
    changed(&mut session, vec![replace("P0", 0, 0, "seed")]);
    let c = checkpoint(&session);
    // Each operation is individually legal and <=1MiB. The complete
    // submitted payload includes every overwritten operand, not the net.
    let replacements = || {
        (0..8)
            .map(|i| Operation::ReplaceText {
                target: bid("P0"),
                start_byte: 0,
                end_byte: if i == 0 { 4 } else { 1_048_576 },
                text: char::from(b'a' + i).to_string().repeat(1_048_576),
            })
            .collect::<Vec<_>>()
    };
    let mut plus_one = replacements();
    plus_one.push(replace("P0", 0, 1, "x"));
    let error = rejected(
        apply(&mut session, plus_one),
        "quota-rejected",
        "limit-exceeded",
        None,
    );
    assert_eq!(error.limit(), Some(("batch-payload-bytes", 8_388_608)));
    unchanged(&session, &c);
    let receipt = changed(&mut session, replacements());
    assert_eq!(
        session
            .snapshot()
            .model()
            .lookup(&bid("P0"))
            .unwrap()
            .text()
            .unwrap()
            .len(),
        1_048_576
    );
    assert!(
        session
            .snapshot()
            .model()
            .lookup(&bid("P0"))
            .unwrap()
            .text()
            .unwrap()
            .bytes()
            .all(|byte| byte == b'h')
    );
    // Exact batch supplied text is accepted, but complete transition handoff
    // metadata includes this text AND logical structured overhead. The
    // independent handoff cap cannot reject the valid document change.
    assert_eq!(
        session.history_handoffs().barrier(),
        Some(receipt.revision())
    );
    assert!(session.history_handoffs().entries().is_empty());
    let gap = session
        .outbound_handoffs()
        .gap()
        .expect("explicit resnapshot-required gap");
    assert_eq!(gap.latest_revision(), receipt.revision());
    let after = checkpoint(&session);
    rejected(
        apply(
            &mut session,
            vec![replace("P0", 0, 1, "z"), delete("missing")],
        ),
        "invalid-target",
        "missing-block",
        Some(1),
    );
    unchanged(&session, &after);
    assert!(matches!(
        apply(&mut session, vec![]),
        Ok(TransactionOutcome::NoChange { .. })
    ));
    unchanged(&session, &after);
}

#[test]
fn exact_batch_operation_max_is_one_commit_and_plus_one_rejects_before_staging() {
    let mut session = TransactionSession::new(admit(&["P0"], vec![paragraph("P0", plain(""))]));
    let c = checkpoint(&session);
    let ops = |n| (0..n).map(|i| replace("P0", i, i, "x")).collect::<Vec<_>>();
    let error = rejected(
        apply(&mut session, ops(1025)),
        "quota-rejected",
        "limit-exceeded",
        None,
    );
    assert_eq!(error.limit(), Some(("batch-operations", 1024)));
    unchanged(&session, &c);
    let receipt = changed(&mut session, ops(1024));
    assert_eq!(
        receipt.revision(),
        c.snapshot.revision().checked_next().unwrap()
    );
    assert_eq!(
        session
            .snapshot()
            .model()
            .lookup(&bid("P0"))
            .unwrap()
            .text()
            .unwrap()
            .len(),
        1024
    );
    assert_eq!(session.history_handoffs().entries().len(), 1);
    assert_eq!(session.outbound_handoffs().entries().len(), 1);
}

#[test]
fn prospective_count_depth_and_document_text_refuse_late_without_partial_publication() {
    // Independently authored virtual recipe, actual construction.
    let ids = (0..100_000).map(|n| format!("P{n}")).collect::<Vec<_>>();
    let roots = ids.iter().map(String::as_str).collect::<Vec<_>>();
    let blocks = ids.iter().map(|id| paragraph(id, plain(""))).collect();
    let mut session = TransactionSession::new(admit(&roots, blocks));
    let c = checkpoint(&session);
    let error = rejected(
        apply(
            &mut session,
            vec![
                replace("P0", 0, 0, "x"),
                insert("fresh", Parent::Root, 0, ""),
                delete("P1"),
            ],
        ),
        "quota-rejected",
        "limit-exceeded",
        Some(1),
    );
    assert_eq!(error.limit(), Some(("block-count", 100_000)));
    unchanged(&session, &c);
    assert_eq!(session.snapshot().blocks().len(), 100_000);
    assert_eq!(
        session
            .snapshot()
            .model()
            .lookup(&bid("P0"))
            .unwrap()
            .text(),
        Some("")
    );
    drop(session);
    drop(c);

    let ids = (1..=128).map(|n| format!("G{n}")).collect::<Vec<_>>();
    let blocks = ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            let children = ids
                .get(index + 1)
                .map(|child| vec![child.as_str()])
                .unwrap_or_default();
            group(id, &children)
        })
        .collect();
    let mut session = TransactionSession::new(admit(&["G1"], blocks));
    let c = checkpoint(&session);
    let error = rejected(
        apply(
            &mut session,
            vec![
                insert("fresh-root", Parent::Root, 1, "x"),
                insert("too-deep", parent("G128"), 0, ""),
            ],
        ),
        "quota-rejected",
        "limit-exceeded",
        Some(1),
    );
    assert_eq!(error.limit(), Some(("tree-depth", 128)));
    unchanged(&session, &c);
    assert_eq!(session.snapshot().root_child_ids(), &[bid("G1")]);
    drop(session);
    drop(c);

    let ids = (0..65).map(|n| format!("P{n}")).collect::<Vec<_>>();
    let roots = ids.iter().map(String::as_str).collect::<Vec<_>>();
    let blocks = ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            if index == 64 {
                paragraph(id, plain(""))
            } else {
                paragraph(
                    id,
                    RichText::try_new("a".repeat(1_048_576), vec![]).unwrap(),
                )
            }
        })
        .collect();
    let mut session = TransactionSession::new(admit(&roots, blocks));
    let c = checkpoint(&session);
    let error = rejected(
        apply(
            &mut session,
            vec![
                mark("P0", 0, 1, "bold", MarkEditAction::Apply),
                replace("P64", 0, 0, "x"),
            ],
        ),
        "quota-rejected",
        "limit-exceeded",
        Some(1),
    );
    assert_eq!(error.limit(), Some(("document-text-bytes", 67_108_864)));
    unchanged(&session, &c);
    assert!(mark_runs(&session.snapshot(), "P0").is_empty());
    assert_eq!(
        session
            .snapshot()
            .model()
            .lookup(&bid("P64"))
            .unwrap()
            .text(),
        Some("")
    );
}
