//! Actual prior native authority witness. No import or preview API is required.
use solace_core::{
    block_schema::SchemaBoundSnapshot,
    model::BlockId,
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{Operation, TransactionBatch, TransactionOutcome, TransactionSession},
    undo::UndoOutcome,
};
use std::sync::Arc;

fn existing_session(snapshot: Arc<SchemaBoundSnapshot>) -> (TransactionSession, SelectionMapping) {
    let mut session = TransactionSession::new(snapshot);
    let target = BlockId::new("P1").unwrap();
    for (pos, suffix) in [(3i64, "!"), (4, "?")] {
        let context = session.context();
        let selection = SelectionRequest::Caret(AnchorRequest::new(
            context.clone(),
            target.clone(),
            TextOffset::new(OffsetUnit::Utf8Byte, pos),
            Affinity::After,
        ));
        let outcome = session
            .apply_with_selection(
                TransactionBatch {
                    context,
                    operations: vec![Operation::ReplaceText {
                        target: target.clone(),
                        start_byte: pos,
                        end_byte: pos,
                        text: suffix.into(),
                    }],
                },
                selection,
            )
            .unwrap();
        assert!(matches!(
            outcome.transaction(),
            TransactionOutcome::Changed(_)
        ));
        assert!(matches!(
            outcome.selection().mapping(),
            SelectionMapping::MappedCaret(_)
        ));
    }
    let UndoOutcome::Restored(result) = session.undo(session.context()).unwrap() else {
        panic!("actual undo")
    };
    assert_eq!(session.history_summary().undo_groups, 1);
    assert_eq!(session.history_summary().redo_groups, 1);
    assert_eq!(session.snapshot().blocks()[0].text(), Some("ink!"));
    assert!(matches!(
        result.selection().mapping(),
        SelectionMapping::MappedCaret(_)
    ));
    (session, result.selection().mapping().clone())
}

/// Run an independent read-only assessment while a real established local
/// session exists, then verify the exact retained authority/caller marker.
pub fn with_existing_session_unchanged<T>(
    snapshot: Arc<SchemaBoundSnapshot>,
    operation: impl FnOnce() -> T,
) -> T {
    let (session, selection) = existing_session(snapshot);
    let snapshot = session.snapshot();
    let context = session.context();
    let summary = session.history_summary();
    let tops = (session.undo_top(), session.redo_top());
    let history = session.history_handoffs().entries().clone();
    let outbound = session.outbound_handoffs().entries().clone();
    let hmeta = (
        session.history_handoffs().byte_charge(),
        session.history_handoffs().barrier(),
        session.history_handoffs().evicted_through(),
    );
    let ometa = (
        session.outbound_handoffs().byte_charge(),
        session.outbound_handoffs().gap(),
    );
    let held_selection = selection.clone();
    let result = operation();
    assert!(Arc::ptr_eq(&session.snapshot(), &snapshot));
    let now = session.context();
    assert!(now.same_lineage(&context));
    assert_eq!(now.base_revision, context.base_revision);
    assert_eq!(now.document_id, context.document_id);
    assert_eq!(now.schema_identity, context.schema_identity);
    assert_eq!(now.validation_profile, context.validation_profile);
    assert_eq!(session.history_summary(), summary);
    assert_eq!((session.undo_top(), session.redo_top()), tops);
    assert_eq!(session.history_handoffs().entries().len(), history.len());
    assert_eq!(session.outbound_handoffs().entries().len(), outbound.len());
    assert!(
        session
            .history_handoffs()
            .entries()
            .iter()
            .zip(&history)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert!(
        session
            .outbound_handoffs()
            .entries()
            .iter()
            .zip(&outbound)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert_eq!(
        (
            session.history_handoffs().byte_charge(),
            session.history_handoffs().barrier(),
            session.history_handoffs().evicted_through()
        ),
        hmeta
    );
    assert_eq!(
        (
            session.outbound_handoffs().byte_charge(),
            session.outbound_handoffs().gap()
        ),
        ometa
    );
    assert_eq!(selection, held_selection);
    result
}
