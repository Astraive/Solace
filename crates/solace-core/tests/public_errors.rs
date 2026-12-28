//! Original synthetic native CORE-030 public diagnostic and rollback controls.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockType, DocumentId},
    property_edits::PropertyChange,
    public_errors::{PublicError, PublicValidationError},
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{
        AnchorRequest, EndpointRole, SelectionMapping, SelectionRequest,
        SelectionTransactionOutcome, UnresolvedEndpoint, UnresolvedReason,
    },
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, TransactionBatch, TransactionContext, TransactionOutcome,
        TransactionSession,
    },
};
use std::sync::Arc;

fn id(name: &str) -> BlockId {
    BlockId::new(name).unwrap()
}
fn group(name: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|v| id(v)).collect(),
        text: None,
    }
}
fn paragraph(name: &str, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(text),
    }
}
fn heading(name: &str, level: i64, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(text),
    }
}
fn plain(text: &str) -> RichText {
    RichText::try_new(text.into(), vec![]).unwrap()
}
fn session() -> TransactionSession {
    // Original synthetic known schema, compatible and incompatible siblings,
    // mixed Unicode and marks, plus a root-owned unrelated seed block.
    let mixed = RichText::try_new(
        "Ae\u{301}👩‍💻Z".into(),
        vec![
            MarkSpan::new(1, 15, Mark::Bold),
            MarkSpan::new(4, 16, Mark::Emphasis),
        ],
    )
    .unwrap();
    let snapshot = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new("core030-fixture").unwrap(),
            Revision::initial(),
            ["SEED", "G1", "G2", "H1", "H2", "P9"]
                .iter()
                .map(|v| id(v))
                .collect(),
            vec![
                paragraph("P2", plain("keep")),
                group("G1", &["P1", "P2", "P4"]),
                paragraph("P1", mixed),
                paragraph("P4", plain("far")),
                group("G2", &["P5"]),
                paragraph("P5", plain("other")),
                heading("H1", 1, plain("one")),
                heading("H2", 2, plain("two")),
                paragraph("P9", plain("leaf")),
                paragraph("SEED", plain("s0lar")),
            ],
        )
        .unwrap()
        .snapshot();
    let mut s = TransactionSession::new(snapshot);
    let outcome = apply(&mut s, vec![replace("SEED", 1, 2, "o")]).unwrap();
    let TransactionOutcome::Changed(receipt) = outcome else {
        panic!("real seed transition expected")
    };
    assert!(Arc::ptr_eq(&receipt, &s.history_handoffs().entries()[0]));
    assert!(Arc::ptr_eq(&receipt, &s.outbound_handoffs().entries()[0]));
    s
}
fn replace(target: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte,
        end_byte,
        text: text.into(),
    }
}
fn edit_mark(target: &str, start_byte: i64, end_byte: i64, mark: &str) -> Operation {
    Operation::EditMark {
        target: id(target),
        start_byte,
        end_byte,
        mark: mark.into(),
        action: MarkEditAction::Apply,
    }
}
fn join(a: &str, b: &str, survivor: &str) -> Operation {
    Operation::Join {
        left: id(a),
        right: id(b),
        survivor: id(survivor),
    }
}
fn apply(
    s: &mut TransactionSession,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, PublicError> {
    let context = s.context();
    apply_context(s, context, operations)
}
fn apply_context(
    s: &mut TransactionSession,
    context: TransactionContext,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, PublicError> {
    s.apply_public(TransactionBatch {
        context,
        operations,
    })
}
fn later(op: Operation) -> Vec<Operation> {
    vec![replace("SEED", 0, 5, "lunar"), op]
}
struct Checkpoint {
    snapshot: Arc<SchemaBoundSnapshot>,
    history: Vec<Arc<CommittedTransition>>,
    outbound: Vec<Arc<CommittedTransition>>,
    charge: (usize, usize),
    barrier: Option<Revision>,
    evicted: Option<Revision>,
    gap: Option<(Revision, Revision)>,
    retired: Vec<(BlockId, bool)>,
}
fn checkpoint(s: &TransactionSession) -> Checkpoint {
    Checkpoint {
        snapshot: s.snapshot(),
        history: s.history_handoffs().entries().iter().cloned().collect(),
        outbound: s.outbound_handoffs().entries().iter().cloned().collect(),
        charge: (
            s.history_handoffs().byte_charge(),
            s.outbound_handoffs().byte_charge(),
        ),
        barrier: s.history_handoffs().barrier(),
        evicted: s.history_handoffs().evicted_through(),
        gap: s
            .outbound_handoffs()
            .gap()
            .map(|g| (g.from_revision(), g.latest_revision())),
        retired: ["P1", "P2", "P4", "P5", "H1", "H2", "NEW", "BIG"]
            .iter()
            .map(|n| {
                let b = id(n);
                let r = s.is_retired_id(&b);
                (b, r)
            })
            .collect(),
    }
}
fn unchanged(s: &TransactionSession, c: &Checkpoint) {
    // Same immutable Arc verifies complete prior semantic state, not a
    // hand-picked projection. Actual history/outbound Arc identities and
    // metadata/counters remain unchanged even after a legal earlier edit.
    assert!(Arc::ptr_eq(&s.snapshot(), &c.snapshot));
    assert_eq!(s.snapshot().revision(), c.snapshot.revision());
    assert_eq!(
        (
            s.history_handoffs().byte_charge(),
            s.outbound_handoffs().byte_charge()
        ),
        c.charge
    );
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
        for (a, b) in actual.iter().zip(old) {
            assert!(Arc::ptr_eq(a, b));
        }
    }
    for (i, r) in &c.retired {
        assert_eq!(s.is_retired_id(i), *r);
    }
}
fn rejected<T>(
    result: Result<T, PublicError>,
    class: &str,
    reason: &str,
    index: Option<usize>,
    limit: Option<(&str, u32)>,
) -> PublicValidationError {
    let Err(PublicError::Rejected(error)) = result else {
        panic!("expected public typed validation rejection")
    };
    assert_eq!(error.class(), class);
    assert_eq!(error.reason(), reason);
    assert_eq!(error.profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(error.operation_index(), index);
    assert_eq!(error.limit().map(|l| (l.id(), l.maximum())), limit);
    assert!(format!("{error:?}").len() <= 1024);
    error
}

#[test]
fn actual_envelope_failures_are_precise_redacted_and_index_absent() {
    let mut s = session();
    let c = checkpoint(&s);
    let mut context = s.context();
    context.base_revision = Revision::initial();
    rejected(
        apply_context(&mut s, context, later(join("P1", "P1", "P1"))),
        "stale-revision",
        "base-revision-mismatch",
        None,
        None,
    );
    unchanged(&s, &c);
    let mut context = s.context();
    context.document_id = DocumentId::new("PRIVATE-ID-SENTINEL").unwrap();
    let e = rejected(
        apply_context(&mut s, context, vec![]),
        "invalid-target",
        "wrong-document",
        None,
        None,
    );
    assert!(!format!("{e:?}").contains("PRIVATE-ID-SENTINEL"));
    unchanged(&s, &c);
    let foreign = TransactionSession::new(s.snapshot());
    rejected(
        apply_context(&mut s, foreign.context(), vec![]),
        "invalid-target",
        "wrong-document",
        None,
        None,
    );
    unchanged(&s, &c);
    let mut context = s.context();
    context.schema_identity = SchemaIdentity::new("PRIVATE-SCHEMA-SENTINEL", 1).unwrap();
    let e = rejected(
        apply_context(&mut s, context, vec![]),
        "schema-mismatch",
        "unsupported-schema",
        None,
        None,
    );
    assert!(!format!("{e:?}").contains("PRIVATE-SCHEMA-SENTINEL"));
    unchanged(&s, &c);
    let mut context = s.context();
    context.validation_profile = "PRIVATE-PROFILE-SENTINEL".repeat(130);
    let e = rejected(
        apply_context(&mut s, context, vec![]),
        "schema-mismatch",
        "unsupported-validation-profile",
        None,
        None,
    );
    assert!(!format!("{e:?}").contains("PRIVATE-PROFILE-SENTINEL"));
    unchanged(&s, &c);
}
#[test]
fn actual_range_missing_deleted_and_quota_failures_preserve_prior_state() {
    let mut s = session();
    let c = checkpoint(&s);
    for (op, class, reason, lim) in [
        (
            edit_mark("P1", 3, 4, "bold"),
            "invalid-range",
            "not-scalar-boundary",
            None,
        ),
        (
            edit_mark("P1", 2, 4, "bold"),
            "invalid-range",
            "not-grapheme-boundary",
            None,
        ),
        (
            replace("MISSING-PRIVATE-ID", 0, 0, "x"),
            "invalid-target",
            "missing-block",
            None,
        ),
        (
            Operation::Insert {
                parent: Parent::Root,
                index: 0,
                block: Block::paragraph(id("BIG"), "x".repeat(1_048_577)),
            },
            "quota-rejected",
            "limit-exceeded",
            Some(("block-text-bytes", 1_048_576)),
        ),
    ] {
        let e = rejected(apply(&mut s, later(op)), class, reason, Some(1), lim);
        assert!(!format!("{e:?}").contains("MISSING-PRIVATE-ID"));
        unchanged(&s, &c);
    }
    rejected(
        apply(
            &mut s,
            vec![
                Operation::Delete {
                    target: DeletionTarget::Block(id("P4")),
                },
                replace("P4", 0, 0, "x"),
            ],
        ),
        "invalid-target",
        "deleted-block",
        Some(1),
        None,
    );
    unchanged(&s, &c);
}
#[test]
fn actual_oversized_caller_description_and_key_value_never_enter_public_error() {
    let mut s = session();
    let c = checkpoint(&s);
    let sentinel = "PRIVATE-SENTINEL".repeat(150);
    assert!(sentinel.len() > 2048);
    let invalids = [
        (edit_mark("P1", 1, 4, &sentinel), "unknown-mark"),
        (
            Operation::UpdateProperties {
                target: id("H1"),
                patch: vec![PropertyChange::Set {
                    key: sentinel.clone(),
                    value: PropertyValue::Text(sentinel.clone()),
                }],
            },
            "invalid-property",
        ),
    ];
    for (op, reason) in invalids {
        let e = rejected(
            apply(&mut s, later(op)),
            "schema-mismatch",
            reason,
            Some(1),
            None,
        );
        let p = PublicError::Rejected(e);
        let debug = format!("{p:?}");
        let display = p.to_string();
        for v in [debug, display] {
            assert!(!v.contains("PRIVATE-SENTINEL"));
            assert!(v.len() <= 1024);
        }
        unchanged(&s, &c);
    }
}
#[test]
fn actual_compatibility_reasons_are_explicit_and_never_mislabeled_unknown_type() {
    let mut s = session();
    let c = checkpoint(&s);
    for (op, class, reason) in [
        (
            Operation::Split {
                target: id("P1"),
                split_byte: 4,
                new_id: id("NEW"),
                second_type: BlockType::Heading,
            },
            "schema-mismatch",
            "incompatible-block-type",
        ),
        (
            join("H2", "P9", "H2"),
            "schema-mismatch",
            "incompatible-block-type",
        ),
        (
            join("H1", "H2", "H1"),
            "schema-mismatch",
            "incompatible-block-properties",
        ),
        (join("P1", "P1", "P1"), "invalid-target", "same-block"),
        (join("P1", "P2", "P4"), "invalid-target", "invalid-survivor"),
        (join("P1", "P5", "P1"), "invalid-target", "different-parent"),
        (
            join("P1", "P4", "P1"),
            "invalid-target",
            "nonadjacent-blocks",
        ),
    ] {
        rejected(apply(&mut s, later(op)), class, reason, Some(1), None);
        unchanged(&s, &c);
    }
}
#[test]
fn actual_operation_index_inclusive_upper_bound_and_whole_batch_refusal() {
    let mut s = session();
    let c = checkpoint(&s);
    let mut ops = (0..1023)
        .map(|_| replace("SEED", 0, 5, "solar"))
        .collect::<Vec<_>>();
    ops.push(replace("never-live", 0, 0, "x"));
    rejected(
        apply(&mut s, ops),
        "invalid-target",
        "missing-block",
        Some(1023),
        None,
    );
    unchanged(&s, &c);
    let ops = (0..1025).map(|_| replace("SEED", 0, 5, "solar")).collect();
    rejected(
        apply(&mut s, ops),
        "quota-rejected",
        "limit-exceeded",
        None,
        Some(("batch-operations", 1024)),
    );
    unchanged(&s, &c);
    let mut ops = (0..8)
        .map(|_| replace("SEED", 0, 5, &"x".repeat(1_048_576)))
        .collect::<Vec<_>>();
    ops.push(replace("SEED", 0, 0, "x"));
    rejected(
        apply(&mut s, ops),
        "quota-rejected",
        "limit-exceeded",
        None,
        Some(("batch-payload-bytes", 8_388_608)),
    );
    unchanged(&s, &c);
}

#[test]
fn actual_prior_committed_retirement_and_no_change_outcome_are_preserved() {
    let mut s = session();
    let before = s.snapshot();
    let result = apply(
        &mut s,
        vec![Operation::Delete {
            target: DeletionTarget::Block(id("P4")),
        }],
    )
    .unwrap();
    let TransactionOutcome::Changed(receipt) = result else {
        panic!("actual deletion must commit")
    };
    assert_eq!(receipt.base_revision(), before.revision());
    assert_eq!(
        receipt.revision(),
        before.revision().checked_next().unwrap()
    );
    assert!(Arc::ptr_eq(
        &receipt,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        &receipt,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    assert!(s.is_retired_id(&id("P4")));
    let c = checkpoint(&s);
    rejected(
        apply(&mut s, later(replace("P4", 0, 0, "x"))),
        "invalid-target",
        "deleted-block",
        Some(1),
        None,
    );
    unchanged(&s, &c);
    rejected(
        apply(
            &mut s,
            later(Operation::Insert {
                parent: Parent::Root,
                index: 0,
                block: Block::paragraph(id("P4"), "other".into()),
            }),
        ),
        "invalid-target",
        "duplicate-block-id",
        Some(1),
        None,
    );
    unchanged(&s, &c);
    let expected_context = s.context();
    let TransactionOutcome::NoChange { context, revision } =
        apply(&mut s, vec![replace("SEED", 0, 5, "solar")]).unwrap()
    else {
        panic!("equal edit must remain NoChange through public boundary")
    };
    assert_eq!(revision, c.snapshot.revision());
    assert!(context.same_lineage(&expected_context));
    assert_eq!(context.document_id, expected_context.document_id);
    assert_eq!(context.schema_identity, expected_context.schema_identity);
    assert_eq!(
        context.validation_profile,
        expected_context.validation_profile
    );
    assert_eq!(context.base_revision, expected_context.base_revision);
    unchanged(&s, &c);
}

// Exercise the same actual CORE-021 authority through the public error entrypoint.
fn requested_caret(s: &TransactionSession, target: &str, byte: i64) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        s.context(),
        id(target),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        Affinity::After,
    ))
}
fn apply_selection(
    s: &mut TransactionSession,
    selection: SelectionRequest,
    operations: Vec<Operation>,
) -> Result<SelectionTransactionOutcome, PublicError> {
    let context = s.context();
    s.apply_public_with_selection(
        TransactionBatch {
            context,
            operations,
        },
        selection,
    )
}

#[test]
fn public_selection_source_refusal_and_late_edit_refusal_leave_real_state_unchanged() {
    let mut s = session();
    let c = checkpoint(&s);
    let invalid = requested_caret(&s, "PRIVATE-SELECTION-ID-SENTINEL", 0);
    let e = rejected(
        apply_selection(&mut s, invalid, vec![replace("SEED", 0, 5, "lunar")]),
        "invalid-target",
        "missing-block",
        None,
        None,
    );
    assert!(!format!("{e:?}").contains("PRIVATE-SELECTION-ID-SENTINEL"));
    unchanged(&s, &c);
    let invalid = requested_caret(&s, "P1", 3);
    rejected(
        apply_selection(&mut s, invalid, vec![replace("SEED", 0, 5, "lunar")]),
        "invalid-range",
        "not-scalar-boundary",
        None,
        None,
    );
    unchanged(&s, &c);
    let invalid = requested_caret(&s, "P1", 2);
    rejected(
        apply_selection(&mut s, invalid, vec![replace("SEED", 0, 5, "lunar")]),
        "invalid-range",
        "not-grapheme-boundary",
        None,
        None,
    );
    unchanged(&s, &c);
    // Tentative selection would move through the first valid edit, but an
    // invalid later operation has no published selection or state result.
    let caret = requested_caret(&s, "SEED", 2);
    rejected(
        apply_selection(
            &mut s,
            caret,
            vec![replace("SEED", 2, 2, "!"), replace("never-live", 0, 0, "x")],
        ),
        "invalid-target",
        "missing-block",
        Some(1),
        None,
    );
    unchanged(&s, &c);
}

#[test]
fn public_selection_acceptance_preserves_exact_mapped_unresolved_and_nochange_outcomes() {
    let mut s = session();
    let source = s.context();
    let base = s.snapshot();
    let initial_history = s.history_handoffs().entries().len();
    let initial_outbound = s.outbound_handoffs().entries().len();
    let caret = requested_caret(&s, "SEED", 2);
    let changed = apply_selection(&mut s, caret, vec![replace("SEED", 2, 2, "!")]).unwrap();
    let TransactionOutcome::Changed(receipt) = changed.transaction() else {
        panic!("actual selection edit must commit")
    };
    assert_eq!(receipt.base_revision(), base.revision());
    assert_eq!(receipt.revision(), base.revision().checked_next().unwrap());
    assert_eq!(receipt.effects().len(), 1);
    assert_eq!(s.history_handoffs().entries().len(), initial_history + 1);
    assert_eq!(s.outbound_handoffs().entries().len(), initial_outbound + 1);
    assert!(Arc::ptr_eq(
        receipt,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        receipt,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    assert_eq!(
        base.model().lookup(&id("SEED")).unwrap().text(),
        Some("solar")
    );
    assert_eq!(
        s.snapshot().model().lookup(&id("SEED")).unwrap().text(),
        Some("so!lar")
    );
    let SelectionMapping::MappedCaret(endpoint) = changed.selection().mapping() else {
        panic!("mapped caret must pass through")
    };
    assert_eq!(endpoint.block_id(), &id("SEED"));
    assert_eq!(endpoint.byte_offset(), 3);
    assert_eq!(endpoint.affinity(), Affinity::After);
    assert!(!endpoint.adjusted());
    assert_eq!(
        changed.selection().context().base_revision,
        receipt.revision()
    );
    assert!(changed.selection().context().same_lineage(&source));

    let c = checkpoint(&s);
    let caret = changed
        .selection()
        .request_for_context(&s.context())
        .unwrap();
    let nochange = apply_selection(&mut s, caret, vec![replace("SEED", 2, 3, "!")]).unwrap();
    assert!(
        matches!(nochange.transaction(),TransactionOutcome::NoChange{revision,..} if *revision==c.snapshot.revision())
    );
    assert_eq!(
        nochange.selection().mapping(),
        changed.selection().mapping()
    );
    assert_eq!(
        nochange.selection().context().base_revision,
        c.snapshot.revision()
    );
    unchanged(&s, &c);

    // A legal deletion that loses the selected endpoint is an accepted
    // unresolved projection, not a validation refusal or fallback caret.
    let caret = requested_caret(&s, "P4", 1);
    let gone = apply_selection(
        &mut s,
        caret,
        vec![Operation::Delete {
            target: DeletionTarget::Block(id("P4")),
        }],
    )
    .unwrap();
    let TransactionOutcome::Changed(receipt) = gone.transaction() else {
        panic!("valid deletion must commit")
    };
    assert_eq!(
        receipt.revision(),
        c.snapshot.revision().checked_next().unwrap()
    );
    let SelectionMapping::Unresolved(unresolved) = gone.selection().mapping() else {
        panic!("unresolved endpoint must remain explicit")
    };
    assert_eq!(
        unresolved.affected(),
        &[UnresolvedEndpoint {
            role: EndpointRole::Caret,
            reason: UnresolvedReason::DeletedBlock
        }]
    );
    assert!(unresolved.surviving().is_none());
    assert!(s.is_retired_id(&id("P4")));
    assert_eq!(gone.selection().context().base_revision, receipt.revision());
    assert_eq!(s.history_handoffs().entries().len(), initial_history + 2);
    assert_eq!(s.outbound_handoffs().entries().len(), initial_outbound + 2);
}
