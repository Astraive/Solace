//! Independent true-history group extension/retention control. Formula
//! derived from actual retained row-image accounting v1, not observed
//! history_summary bytes or queue metadata. Recheck against exact source.
use solace_core::{
    Revision,
    block_schema::{
        CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    model::{BlockId, DocumentId},
    rich_text::RichText,
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{Operation, TransactionBatch, TransactionOutcome, TransactionSession},
    undo::{HistoryDirection, HistoryIntent, MAX_UNDO_BYTES, UndoOutcome},
};
use std::sync::Arc;

const INITIAL: usize = 1_048_531;
fn bid(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}

fn session() -> TransactionSession {
    let block = SchemaBlockInput {
        id: bid("P1"),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new("x".repeat(INITIAL), vec![]).unwrap()),
    };
    let snapshot = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new("qa-history-extension").unwrap(),
            Revision::initial(),
            vec![bid("P1")],
            vec![block],
        )
        .ok()
        .unwrap()
        .snapshot();
    TransactionSession::new(snapshot)
}
fn type_one(s: &mut TransactionSession, len: usize, text: &str) {
    let context = s.context();
    let offset = i64::try_from(len).unwrap();
    let selection = SelectionRequest::Caret(AnchorRequest::new(
        context.clone(),
        bid("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, offset),
        Affinity::After,
    ));
    let outcome = s
        .apply_with_history(
            TransactionBatch {
                context,
                operations: vec![Operation::ReplaceText {
                    target: bid("P1"),
                    start_byte: offset,
                    end_byte: offset,
                    text: text.into(),
                }],
            },
            selection,
            HistoryIntent::Typing { run: 7 },
        )
        .ok()
        .unwrap();
    assert!(matches!(
        outcome.transaction(),
        TransactionOutcome::Changed(_)
    ));
    let SelectionMapping::MappedCaret(c) = outcome.selection().mapping() else {
        panic!("real typing mapped caret")
    };
    assert_eq!(c.block_id(), &bid("P1"));
    assert_eq!(c.byte_offset() as usize, len + 1);
    assert_eq!(c.affinity(), Affinity::After);
}
fn text(s: &TransactionSession) -> String {
    s.snapshot()
        .model()
        .lookup(&bid("P1"))
        .unwrap()
        .text()
        .unwrap()
        .into()
}
// Actual logical fields for one root paragraph text op:
// row list+root-pair option 5; P1 row ID6; two optional image tags2;
// each plain typed P1 block image 21 + exact text length; both directions.
// Tx base/successor16, record count4, cached charge8. Group common15,
// run token8, first+last caret mapping25 each.
const TYPING_GROUP_FIXED: usize = 15 + 8 + 25 + 25;
fn tx_charge(before: usize) -> usize {
    2 * (5 + 6 + 2 + 2 * 21 + before + before + 1) + 16 + 4 + 8
}

#[test]
fn adjacent_typing_group_extension_over_8mib_closes_prior_whole_group_without_barrier() {
    assert_eq!(
        TYPING_GROUP_FIXED + tx_charge(INITIAL) + tx_charge(INITIAL + 1),
        8_388_605
    );
    assert!(
        TYPING_GROUP_FIXED + tx_charge(INITIAL) + tx_charge(INITIAL + 1) + tx_charge(INITIAL + 2)
            > MAX_UNDO_BYTES
    );
    let mut s = session();
    let original = s.snapshot();
    type_one(&mut s, INITIAL, "b");
    assert_eq!(s.history_summary().undo_groups, 1);
    assert_eq!(
        s.history_summary().logical_bytes,
        TYPING_GROUP_FIXED + tx_charge(INITIAL)
    );
    type_one(&mut s, INITIAL + 1, "c");
    let prior = s.snapshot();
    let group = s.undo_top().expect("actual two-insertion group");
    assert_eq!(group.transactions, 2);
    assert_eq!(group.logical_bytes, 8_388_605);
    assert_eq!(s.history_summary().undo_groups, 1);
    assert!(s.history_summary().typing_active);
    type_one(&mut s, INITIAL + 2, "d");
    assert_eq!(text(&s).len(), INITIAL + 3);
    assert!(text(&s).ends_with("bcd"));
    assert_eq!(
        s.snapshot().revision(),
        prior.revision().checked_next().unwrap()
    );
    let newest = s.undo_top().expect("actual new single-insertion group");
    assert_eq!(newest.transactions, 1);
    assert_eq!(
        newest.logical_bytes,
        TYPING_GROUP_FIXED + tx_charge(INITIAL + 2)
    );
    let summary = s.history_summary();
    assert_eq!((summary.undo_groups, summary.redo_groups), (1, 0));
    assert_eq!(summary.logical_bytes, 4_194_345);
    assert_eq!(summary.evicted_through, Some(group.last_revision));
    assert_eq!(summary.barrier, None);
    let context = s.context();
    let UndoOutcome::Restored(restored) = s.undo(context).ok().unwrap() else {
        panic!("real undo newest group")
    };
    assert!(text(&s).ends_with("bc"));
    assert_eq!(
        s.snapshot().model().lookup(&bid("P1")).unwrap().rich_text(),
        prior.model().lookup(&bid("P1")).unwrap().rich_text()
    );
    let TransactionOutcome::Changed(receipt) = restored.transaction() else {
        panic!("replay transition")
    };
    assert_eq!(
        receipt.history_replay().unwrap().direction(),
        HistoryDirection::Undo
    );
    let after = s.history_summary();
    assert_eq!((after.undo_groups, after.redo_groups), (0, 1));
    assert_eq!(after.logical_bytes, summary.logical_bytes);
    assert_eq!(s.redo_top(), Some(newest));
    assert_eq!(after.barrier, None);
    let current = s.snapshot();
    let context = s.context();
    assert!(matches!(
        s.undo(context).ok().unwrap(),
        UndoOutcome::EmptyHistory { .. }
    ));
    assert!(Arc::ptr_eq(&current, &s.snapshot()));
    assert_eq!(
        original
            .model()
            .lookup(&bid("P1"))
            .unwrap()
            .text()
            .unwrap()
            .len(),
        INITIAL
    );
}
