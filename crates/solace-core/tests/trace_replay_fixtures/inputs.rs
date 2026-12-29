//! Original synthetic native trace inputs, independent of the oracle.
//! Actual command and initial-model construction only; no observation or
//! reference-state calculation. The engine runs these through its public API.
use super::{bid, revision};
use solace_core::{
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaDefinition, SchemaIdentity,
        SchemaRegistry,
    },
    block_store::Parent,
    mark_edits::MarkEditAction,
    model::{Block, DocumentId},
    property_edits::PropertyChange,
    rich_text::RichText,
    transactions::{Operation, TransactionSession},
};
pub(super) fn initial_session() -> TransactionSession {
    // Explicit independent input uses non-preorder input ordering.
    fn group(id: &str, children: &[&str]) -> SchemaBlockInput {
        SchemaBlockInput {
            id: bid(id),
            block_type: "group".into(),
            properties: vec![],
            child_ids: children.iter().map(|x| bid(x)).collect(),
            text: None,
        }
    }
    fn para(id: &str, text: &str) -> SchemaBlockInput {
        SchemaBlockInput {
            id: bid(id),
            block_type: "paragraph".into(),
            properties: vec![],
            child_ids: vec![],
            text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
        }
    }
    let heading = SchemaBlockInput {
        id: bid("H1"),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(2))],
        child_ids: vec![],
        text: Some(RichText::try_new("Notes".into(), vec![]).unwrap()),
    };
    let snapshot = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new("doc-native-mixed").unwrap(),
            revision(7),
            vec![bid("G1"), bid("G2"), bid("H1")],
            vec![
                para("P2", "keep"),
                heading,
                group("G1", &["P1"]),
                para("P1", "alpha"),
                group("G2", &["P2"]),
            ],
        )
        .ok()
        .unwrap()
        .snapshot();
    TransactionSession::new(snapshot)
}
fn insert(group: &str, index: usize, b: Block) -> Operation {
    Operation::Insert {
        parent: Parent::Block(bid(group)),
        index,
        block: b,
    }
}
fn move_to(id: &str, group: &str, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(bid(id)),
        parent: Parent::Block(bid(group)),
        index,
    }
}
pub(super) fn replace(id: &str, start_byte: i64, end_byte: i64, value: &str) -> Operation {
    Operation::ReplaceText {
        target: bid(id),
        start_byte,
        end_byte,
        text: value.into(),
    }
}
fn mark(id: &str, start_byte: i64, end_byte: i64, value: &str) -> Operation {
    Operation::EditMark {
        target: bid(id),
        start_byte,
        end_byte,
        mark: value.into(),
        action: MarkEditAction::Apply,
    }
}
fn duplicate() -> Operation {
    insert("G1", 1, Block::paragraph(bid("P2"), "keep".into()))
}

pub(super) enum ActualAction {
    Edit(Vec<Operation>),
    Stale,
    Select,
    Undo,
    Redo,
}
fn command(step: &str) -> ActualAction {
    use ActualAction::*;
    match step {
        "empty-undo" | "undo-format" | "undo-move" | "undo-insert" | "undo-delete" => Undo,
        "redo-insert" | "redo-move" | "redo-format" | "redo-empty" => Redo,
        "insert-nested" => Edit(vec![
            insert("G1", 1, Block::group(bid("G3"), vec![])),
            insert("G3", 0, Block::paragraph(bid("P3"), "solar ink".into())),
        ]),
        "select-backward" => Select,
        "move-subtree" => Edit(vec![move_to("G3", "G2", 0)]),
        "replace-and-format" => Edit(vec![
            replace("P3", 6, 9, "wind"),
            mark("P3", 6, 10, "bold"),
            mark("P3", 0, 10, "emphasis"),
        ]),
        "failed-staged-duplicate" => Edit(vec![replace("P3", 0, 5, "lunar"), duplicate()]),
        "rejected-cycle" => Edit(vec![move_to("G2", "G3", 1)]),
        "reject-stale" => Stale,
        "legal-noop" => Edit(vec![mark("P3", 6, 10, "bold")]),
        "redo-retained-refusal" => Edit(vec![duplicate()]),
        "delete-anchored" => Edit(vec![Operation::Delete {
            target: DeletionTarget::Block(bid("G3")),
        }]),
        "nochange-retains-redo" => Edit(vec![mark("P3", 0, 10, "emphasis")]),
        "divergent-property" => Edit(vec![Operation::UpdateProperties {
            target: bid("H1"),
            patch: vec![PropertyChange::Set {
                key: "level".into(),
                value: PropertyValue::Integer(3),
            }],
        }]),
        _ => panic!("unregistered operation {step}"),
    }
}
// This actual input sequence is fixed independently of the expected checkpoint
// list. A missing oracle row cannot silently skip an intended operation.
pub(super) fn commands() -> impl Iterator<Item = (&'static str, ActualAction)> {
    [
        "empty-undo",
        "insert-nested",
        "select-backward",
        "move-subtree",
        "replace-and-format",
        "failed-staged-duplicate",
        "rejected-cycle",
        "reject-stale",
        "legal-noop",
        "undo-format",
        "undo-move",
        "undo-insert",
        "redo-retained-refusal",
        "redo-insert",
        "redo-move",
        "redo-format",
        "delete-anchored",
        "undo-delete",
        "nochange-retains-redo",
        "divergent-property",
        "redo-empty",
    ]
    .into_iter()
    .map(|id| (id, command(id)))
}
