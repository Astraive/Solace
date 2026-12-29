//! Original synthetic model and exact footprint controls for the actual
//! projected transaction authority. No browser/capture encoder claim.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaRegistry,
    },
    block_store::Parent,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockType, DocumentId},
    projection_budget::{
        ProjectedTransactionError, ProjectedTransactionSession, ProjectionAdmissionError,
        ProjectionBudget,
    },
    property_edits::PropertyChange,
    rich_text::{Mark, MarkSpan, RichText},
    transactions::{Operation, TransactionBatch, TransactionOutcome},
};
use std::sync::Arc;
fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn plain(s: &str) -> RichText {
    RichText::try_new(s.into(), vec![]).unwrap()
}
fn fixture() -> Arc<SchemaBoundSnapshot> {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let schema = SchemaRegistry::new(vec![definition])
        .unwrap()
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap();
    let leaf = |name: &str, kind: &str, properties, text| SchemaBlockInput {
        id: id(name),
        block_type: kind.into(),
        properties,
        child_ids: vec![],
        text: Some(text),
    };
    schema
        .admit_document(
            DocumentId::new("qa-wasm-dispatch-v1").unwrap(),
            Revision::initial(),
            vec![id("G0"), id("H1")],
            vec![
                SchemaBlockInput {
                    id: id("G0"),
                    block_type: "group".into(),
                    properties: vec![],
                    child_ids: vec![id("P1"), id("P2")],
                    text: None,
                },
                leaf(
                    "P1",
                    "paragraph",
                    vec![],
                    RichText::try_new(
                        "Ae\u{301}🙂Z".into(),
                        vec![
                            MarkSpan::new(0, 1, Mark::Bold),
                            MarkSpan::new(4, 8, Mark::Emphasis),
                        ],
                    )
                    .unwrap(),
                ),
                leaf("P2", "paragraph", vec![], plain("ink")),
                leaf(
                    "H1",
                    "heading",
                    vec![("level".into(), PropertyValue::Integer(2))],
                    plain("heading"),
                ),
            ],
        )
        .unwrap()
        .snapshot()
}
fn budget(maximum: u64) -> ProjectionBudget {
    ProjectionBudget::new(maximum, 127, 18, 2, 1, 9)
}
fn replace(a: i64, b: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id("P1"),
        start_byte: a,
        end_byte: b,
        text: text.into(),
    }
}
fn mark(a: i64, b: i64) -> Operation {
    Operation::EditMark {
        target: id("P1"),
        start_byte: a,
        end_byte: b,
        mark: "bold".into(),
        action: MarkEditAction::Apply,
    }
}
fn delete(name: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(name)),
    }
}
fn apply(
    s: &mut ProjectedTransactionSession,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, ProjectedTransactionError> {
    s.apply(TransactionBatch {
        context: s.context(),
        operations,
    })
}
fn mixed() -> Vec<Operation> {
    vec![
        replace(8, 9, "!"),
        mark(1, 4),
        Operation::UpdateProperties {
            target: id("H1"),
            patch: vec![PropertyChange::Set {
                key: "level".into(),
                value: PropertyValue::Integer(4),
            }],
        },
        Operation::Insert {
            parent: Parent::Block(id("G0")),
            index: 1,
            block: Block::paragraph(id("P3"), "new".into()),
        },
        Operation::Move {
            target: MoveTarget::Block(id("P2")),
            parent: Parent::Root,
            index: 2,
        },
        Operation::Split {
            target: id("P3"),
            split_byte: 1,
            new_id: id("P4"),
            second_type: BlockType::Paragraph,
        },
        Operation::Join {
            left: id("P3"),
            right: id("P4"),
            survivor: id("P3"),
        },
        delete("P2"),
    ]
}
#[test]
fn exact_admission_and_final_candidate_budget() {
    let before = fixture();
    assert!(matches!(
        ProjectedTransactionSession::new(before.clone(), budget(251)),
        Err(ProjectionAdmissionError::LimitExceeded { maximum: 251 })
    ));
    let mut s = ProjectedTransactionSession::new(before.clone(), budget(252)).unwrap();
    assert_eq!(s.projection_bytes(), 252);
    let initial = s.context();
    let TransactionOutcome::Changed(transition) = apply(&mut s, mixed()).unwrap() else {
        panic!("actual mixed commit")
    };
    assert_eq!(transition.base_revision(), initial.base_revision);
    assert_eq!(
        transition.revision(),
        initial.base_revision.checked_next().unwrap()
    );
    assert_eq!(transition.effects().len(), 8);
    assert_eq!(s.projection_bytes(), 252);
    assert_eq!(
        s.revisioned_snapshot()
            .view()
            .model()
            .lookup(&id("P1"))
            .unwrap()
            .text(),
        Some("Ae\u{301}🙂!")
    );
    assert_eq!(
        s.revisioned_snapshot()
            .view()
            .model()
            .lookup(&id("G0"))
            .unwrap()
            .child_ids(),
        [id("P1"), id("P3")]
    );
    assert_eq!(s.history_summary().undo_groups, 1);
    assert!(s.is_retired_id(&id("P2")));
    assert_eq!(
        before.model().lookup(&id("P1")).unwrap().text(),
        Some("Ae\u{301}🙂Z")
    );
    let old = s.revisioned_snapshot();
    let summary = s.history_summary();
    let old_history = s.history_handoffs().entries().back().unwrap().clone();
    let old_outbound = s.outbound_handoffs().entries().back().unwrap().clone();
    for op in [replace(9, 9, "x"), mark(8, 9)] {
        assert!(matches!(
            apply(&mut s, vec![op]),
            Err(ProjectedTransactionError::Projection(
                ProjectionAdmissionError::LimitExceeded { maximum: 252 }
            ))
        ));
        assert_eq!(s.context().base_revision, old.revision());
        assert!(Arc::ptr_eq(s.revisioned_snapshot().view(), old.view()));
        assert_eq!(s.history_summary(), summary);
        assert!(Arc::ptr_eq(
            s.history_handoffs().entries().back().unwrap(),
            &old_history
        ));
        assert!(Arc::ptr_eq(
            s.outbound_handoffs().entries().back().unwrap(),
            &old_outbound
        ));
        assert_eq!(s.projection_bytes(), 252);
    }
    assert!(matches!(
        apply(
            &mut s,
            vec![Operation::Move {
                target: MoveTarget::Block(id("P3")),
                parent: Parent::Block(id("G0")),
                index: 0
            }]
        ),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert_eq!(s.projection_bytes(), 252);
    assert!(matches!(
        apply(&mut s, vec![delete("P3")]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert_eq!(s.projection_bytes(), 227);
    assert!(s.is_retired_id(&id("P3")));
}
#[test]
fn no_change_or_core_rejection_never_advances_projection() {
    let mut s = ProjectedTransactionSession::new(fixture(), budget(252)).unwrap();
    let old = s.revisioned_snapshot();
    let summary = s.history_summary();
    assert!(matches!(
        apply(&mut s, vec![]),
        Ok(TransactionOutcome::NoChange { .. })
    ));
    assert!(matches!(
        apply(
            &mut s,
            vec![
                Operation::Insert {
                    parent: Parent::Root,
                    index: 2,
                    block: Block::paragraph(id("TEMP"), "a".into())
                },
                delete("TEMP")
            ]
        ),
        Ok(TransactionOutcome::NoChange { .. })
    ));
    assert!(!s.is_retired_id(&id("TEMP")));
    assert!(matches!(
        apply(&mut s, vec![replace(9, 9, "x"), replace(3, 3, "?")]),
        Err(ProjectedTransactionError::Core(_))
    ));
    assert_eq!(s.projection_bytes(), 252);
    assert_eq!(s.context().base_revision, old.revision());
    assert!(Arc::ptr_eq(s.revisioned_snapshot().view(), old.view()));
    assert_eq!(s.history_summary(), summary);
    assert!(
        s.history_handoffs().entries().is_empty() && s.outbound_handoffs().entries().is_empty()
    );
}
#[test]
fn overflowing_configuration_is_not_a_measured_quota() {
    assert!(matches!(
        ProjectedTransactionSession::new(
            fixture(),
            ProjectionBudget::new(u64::MAX, u64::MAX, 18, 2, 1, 9)
        ),
        Err(ProjectionAdmissionError::UnsupportedProjection)
    ));
}
