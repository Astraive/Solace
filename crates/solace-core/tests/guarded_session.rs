//! Actual staged opaque-association guard controls with original synthetic
//! known-block inputs. No codec payload, host, or separate replay reducer.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaDefinition, SchemaRegistry},
    block_store::Parent,
    guarded_session::{GuardedError, GuardedTransactionSession},
    model::{BlockId, BlockType, DocumentId},
    rich_text::RichText,
    transactions::{Operation, TransactionBatch, TransactionOutcome},
    undo::UndoOutcome,
};

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn fixture() -> GuardedTransactionSession {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let schema = SchemaRegistry::new(vec![definition])
        .unwrap()
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap();
    let paragraph = |name: &str, text: &str| SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    };
    let group = |name: &str, children: &[&str]| SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|name| id(name)).collect(),
        text: None,
    };
    let snapshot = schema
        .admit_document(
            DocumentId::new("guard-doc").unwrap(),
            Revision::initial(),
            vec![id("G1"), id("G2")],
            vec![
                group("G1", &["P1", "P3"]),
                paragraph("P1", "hello"),
                paragraph("P3", "tail"),
                group("G2", &["P2"]),
                paragraph("P2", "world"),
            ],
        )
        .unwrap()
        .snapshot();
    GuardedTransactionSession::new(snapshot, vec![id("P1")]).unwrap()
}
fn move_(target: &str, parent: Parent, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(target)),
        parent,
        index,
    }
}
fn delete(target: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(target)),
    }
}
fn append() -> Operation {
    Operation::ReplaceText {
        target: id("P1"),
        start_byte: 5,
        end_byte: 5,
        text: "!".into(),
    }
}
fn apply(
    s: &mut GuardedTransactionSession,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, GuardedError> {
    s.apply(TransactionBatch {
        context: s.context(),
        operations,
    })
}
fn assert_unchanged(s: &GuardedTransactionSession) {
    assert_eq!(s.context().base_revision, Revision::initial());
    assert_eq!(
        s.view().model().lookup(&id("P1")).unwrap().text(),
        Some("hello")
    );
    assert_eq!(s.view().root_child_ids(), [id("G1"), id("G2")]);
    assert!(!s.is_retired_id(&id("P1")));
    assert_eq!(
        (
            s.history_summary().undo_groups,
            s.history_summary().redo_groups
        ),
        (0, 0)
    );
    assert!(s.history_handoffs().entries().is_empty());
    assert!(s.outbound_handoffs().entries().is_empty());
}
fn refused(s: &mut GuardedTransactionSession, ops: Vec<Operation>, at: usize) {
    assert!(
        matches!(apply(s,ops),Err(GuardedError::PreservationRequired{operation_index:Some(i)}) if i==at)
    );
    assert_unchanged(s);
}
#[test]
fn actual_staged_dynamic_ancestor_guard_and_atomic_refusal() {
    let mut s = fixture();
    refused(
        &mut s,
        vec![move_("P1", Parent::Block(id("G2")), 1), delete("G2")],
        1,
    );
    refused(&mut s, vec![append(), delete("G1")], 1);
    refused(&mut s, vec![delete("P1")], 0);
    refused(&mut s, vec![delete("G1")], 0);
    assert_eq!(
        s.view().model().parent_of(&id("P1")).unwrap(),
        &Parent::Block(id("G1"))
    );
}
#[test]
fn both_split_and_join_participants_hold_regardless_of_survivor() {
    let mut s = fixture();
    refused(
        &mut s,
        vec![Operation::Split {
            target: id("P1"),
            split_byte: 2,
            new_id: id("N1"),
            second_type: BlockType::Paragraph,
        }],
        0,
    );
    // Even a deliberately net-identical split then join-back must refuse
    // the first reidentity effect rather than return an opaque-losing NoChange.
    refused(
        &mut s,
        vec![
            Operation::Split {
                target: id("P1"),
                split_byte: 2,
                new_id: id("N1"),
                second_type: BlockType::Paragraph,
            },
            Operation::Join {
                left: id("P1"),
                right: id("N1"),
                survivor: id("P1"),
            },
        ],
        0,
    );
    for survivor in ["P1", "P3"] {
        refused(
            &mut s,
            vec![Operation::Join {
                left: id("P1"),
                right: id("P3"),
                survivor: id(survivor),
            }],
            0,
        );
    }
    assert!(s.view().model().lookup(&id("N1")).is_err());
    assert!(!s.is_retired_id(&id("N1")));
}
#[test]
fn move_out_then_delete_is_real_commit_and_guarded_undo_redo() {
    let mut s = fixture();
    let initial = s.context();
    assert!(matches!(
        apply(&mut s, vec![move_("P1", Parent::Root, 2), delete("G1")]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert!(s.context().same_lineage(&initial));
    assert_eq!(s.view().root_child_ids(), [id("G2"), id("P1")]);
    assert_eq!(
        s.view().model().lookup(&id("P1")).unwrap().text(),
        Some("hello")
    );
    assert!(s.is_retired_id(&id("G1")) && s.is_retired_id(&id("P3")));
    assert!(!s.is_retired_id(&id("P1")));
    assert_eq!(s.history_summary().undo_groups, 1);
    assert!(matches!(s.undo(s.context()), Ok(UndoOutcome::Restored(_))));
    assert_eq!(s.view().root_child_ids(), [id("G1"), id("G2")]);
    assert_eq!(
        s.view().model().parent_of(&id("P1")).unwrap(),
        &Parent::Block(id("G1"))
    );
    assert!(matches!(s.redo(s.context()), Ok(UndoOutcome::Restored(_))));
    assert_eq!(s.view().root_child_ids(), [id("G2"), id("P1")]);
    assert_eq!(s.history_handoffs().entries().len(), 3);
    assert_eq!(s.outbound_handoffs().entries().len(), 3);
    assert_eq!(s.history_summary().undo_groups, 1);
}
#[test]
fn actual_known_edit_and_core_refusal_are_not_opaque_loss() {
    let mut s = fixture();
    let initial = s.context();
    assert!(matches!(
        apply(&mut s, vec![append()]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert_eq!(
        s.view().model().lookup(&id("P1")).unwrap().text(),
        Some("hello!")
    );
    let before = s.context().base_revision;
    let summary = s.history_summary();
    let history = s.history_handoffs().entries().len();
    assert!(matches!(
        s.apply(TransactionBatch {
            context: initial,
            operations: vec![delete("P1")]
        }),
        Err(GuardedError::Core(_))
    ));
    assert_eq!(s.context().base_revision, before);
    assert_eq!(s.history_summary(), summary);
    assert_eq!(s.history_handoffs().entries().len(), history);
}

#[test]
fn same_lexical_document_foreign_lineage_precedes_preservation_guard() {
    let mut s = fixture();
    let other = fixture();
    assert!(
        matches!(s.apply(TransactionBatch{context:other.context(),operations:vec![delete("P1")]}),
        Err(GuardedError::Core(solace_core::transactions::TransactionError::Rejected(error)))
        if error.reason()=="wrong-document")
    );
    assert_unchanged(&s);
}
