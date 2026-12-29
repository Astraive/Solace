//! Original independent CODEC-001/006 fixture oracles and actual guarded
//! native transactions. No host persistence or plugin implementation.
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::DecodeError,
    opaque_extensions::{OpaqueEditError, OpaqueEditableSession},
};
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_store::Parent,
    model::{BlockId, BlockType},
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{Operation, TransactionBatch, TransactionOutcome},
    undo::UndoOutcome,
};
use std::sync::Arc;

const ORIGINAL: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/original.json");
const EDITED: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/safe-text-move-oracle.json");
const MOVE_OUT: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/opaque-guard-v1/safe-move-out-delete-ancestor-oracle.json"
);
const JOIN_SOURCE: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/join-protected-left-source.json");
const GROUP_SOURCE: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/group-protected-source.json");
const GROUP_EDIT: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/group-child-delete-oracle.json");
const DOC_SOURCE: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/document-only-source.json");
const DOC_EDIT: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/document-only-empty-oracle.json");
const DECLARATION: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/opaque-guard-v1/declaration-only-source.json");
fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn open(source: &[u8]) -> OpaqueEditableSession<'_> {
    let DecodedEnvelope::InspectionOnly(value) = decode_snapshot(source).unwrap() else {
        panic!("opaque input must require explicit guarded carrier");
    };
    OpaqueEditableSession::from_inspection(value).unwrap()
}
fn delete(target: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(target)),
    }
}
fn move_(target: &str, parent: Parent, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(target)),
        parent,
        index,
    }
}
fn append() -> Operation {
    Operation::ReplaceText {
        target: id("P1"),
        start_byte: 20,
        end_byte: 20,
        text: "!".into(),
    }
}
fn apply(
    s: &mut OpaqueEditableSession<'_>,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, OpaqueEditError> {
    s.apply(TransactionBatch {
        context: s.context(),
        operations,
    })
}
fn refused(s: &mut OpaqueEditableSession<'_>, operations: Vec<Operation>, at: usize) {
    let context = s.context();
    let original = s.source_bytes().to_vec();
    let expected = s.encode().unwrap();
    let summary = s.history_summary();
    let history = s
        .history_handoffs()
        .entries()
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    let outbound = s
        .outbound_handoffs()
        .entries()
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    let hcharge = s.history_handoffs().byte_charge();
    let ocharge = s.outbound_handoffs().byte_charge();
    let barrier = s.history_handoffs().barrier();
    let eviction = s.history_handoffs().evicted_through();
    let gap = s.outbound_handoffs().gap();
    let undo = s.undo_top();
    let redo = s.redo_top();
    let Err(error) = apply(s, operations) else {
        panic!("destructive association change must hold");
    };
    assert_eq!(error.class(), Some("schema-mismatch"));
    assert_eq!(
        error.reason(),
        Some("opaque-extension-preservation-required")
    );
    assert_eq!(error.profile(), Some("portable-format-v1"));
    assert_eq!(error.operation_index(), Some(at));
    assert_eq!(s.source_bytes(), original);
    assert_eq!(s.encode().unwrap(), expected);
    assert_eq!(s.context().base_revision, context.base_revision);
    assert!(s.context().same_lineage(&context));
    assert_eq!(s.history_summary(), summary);
    assert_eq!(s.undo_top(), undo);
    assert_eq!(s.redo_top(), redo);
    assert_eq!(s.history_handoffs().byte_charge(), hcharge);
    assert_eq!(s.outbound_handoffs().byte_charge(), ocharge);
    assert_eq!(s.history_handoffs().barrier(), barrier);
    assert_eq!(s.history_handoffs().evicted_through(), eviction);
    assert_eq!(s.outbound_handoffs().gap(), gap);
    assert_eq!(s.history_handoffs().entries().len(), history.len());
    assert_eq!(s.outbound_handoffs().entries().len(), outbound.len());
    assert!(
        s.history_handoffs()
            .entries()
            .iter()
            .zip(history)
            .all(|(a, b)| Arc::ptr_eq(a, &b))
    );
    assert!(
        s.outbound_handoffs()
            .entries()
            .iter()
            .zip(outbound)
            .all(|(a, b)| Arc::ptr_eq(a, &b))
    );
    assert!(!s.is_retired_id(&id("P1")));
}
#[test]
fn actual_known_edit_selection_and_guarded_undo_redo_preserve_opaque_value() {
    let mut s = open(ORIGINAL);
    assert_eq!(s.encode().unwrap(), ORIGINAL);
    assert_eq!(s.optional_features(), ["example.fixture-note@1"]);
    let prior = s.view();
    let values = s
        .opaque_entries()
        .map(|e| e.canonical_value_bytes().to_vec())
        .collect::<Vec<_>>();
    let context = s.context();
    let selection = SelectionRequest::Caret(AnchorRequest::new(
        context.clone(),
        id("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, 20),
        Affinity::After,
    ));
    let result = s
        .apply_with_selection(
            TransactionBatch {
                context,
                operations: vec![append(), move_("P1", Parent::Block(id("G1")), 1)],
            },
            selection,
        )
        .unwrap();
    assert!(matches!(
        result.transaction(),
        TransactionOutcome::Changed(_)
    ));
    let SelectionMapping::MappedCaret(caret) = result.selection().mapping() else {
        panic!("known selection mapped");
    };
    assert_eq!((caret.block_id().as_str(), caret.byte_offset()), ("P1", 21));
    assert_eq!(s.encode().unwrap(), EDITED);
    assert_eq!(
        prior.model().lookup(&id("P1")).unwrap().text(),
        Some("Ae\u{301}👩‍💻אבZ")
    );
    assert_eq!(s.source_bytes(), ORIGINAL);
    assert_eq!(
        s.opaque_entries()
            .map(|e| e.canonical_value_bytes().to_vec())
            .collect::<Vec<_>>(),
        values
    );
    assert!(matches!(s.undo(s.context()), Ok(UndoOutcome::Restored(_))));
    assert_eq!(s.encode().unwrap(), ORIGINAL);
    assert!(matches!(s.redo(s.context()), Ok(UndoOutcome::Restored(_))));
    assert_eq!(s.encode().unwrap(), EDITED);
    assert_eq!(s.history_handoffs().entries().len(), 3);
    assert_eq!(s.outbound_handoffs().entries().len(), 3);
}
#[test]
fn actual_move_out_delete_safe_and_move_in_delete_held() {
    let mut s = open(ORIGINAL);
    refused(
        &mut s,
        vec![move_("P1", Parent::Block(id("G2")), 1), delete("G2")],
        1,
    );
    refused(&mut s, vec![delete("G1")], 0);
    assert!(matches!(
        apply(&mut s, vec![move_("P1", Parent::Root, 2), delete("G1")]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert_eq!(s.encode().unwrap(), MOVE_OUT);
    assert_eq!(s.source_bytes(), ORIGINAL);
    assert!(s.is_retired_id(&id("G1")));
}
#[test]
fn actual_guard_refusal_preserves_real_prior_history_redo_and_outbound() {
    let mut s = open(ORIGINAL);
    assert!(matches!(
        apply(&mut s, vec![append()]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert!(matches!(s.undo(s.context()), Ok(UndoOutcome::Restored(_))));
    assert_eq!(s.encode().unwrap(), ORIGINAL);
    assert_eq!(s.history_summary().redo_groups, 1);
    assert_eq!(s.history_handoffs().entries().len(), 2);
    refused(&mut s, vec![append(), delete("G1")], 1);
    refused(&mut s, vec![delete("P1")], 0);
    assert!(matches!(s.redo(s.context()), Ok(UndoOutcome::Restored(_))));
    assert_eq!(
        s.view().model().lookup(&id("P1")).unwrap().text(),
        Some("Ae\u{301}👩‍💻אבZ!")
    );
}
#[test]
fn protected_split_and_join_hold_even_when_stable_id_would_survive() {
    let mut s = open(ORIGINAL);
    refused(
        &mut s,
        vec![Operation::Split {
            target: id("P1"),
            split_byte: 4,
            new_id: id("NEW"),
            second_type: BlockType::Paragraph,
        }],
        0,
    );
    for survivor in ["P1", "P3"] {
        let mut s = open(JOIN_SOURCE);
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
}
#[test]
fn protected_group_can_change_unprotected_children_document_bag_stays_on_empty_document() {
    let mut s = open(GROUP_SOURCE);
    refused(&mut s, vec![delete("G2")], 0);
    assert!(matches!(
        apply(&mut s, vec![delete("P2")]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert_eq!(s.encode().unwrap(), GROUP_EDIT);
    let mut doc = open(DOC_SOURCE);
    assert!(matches!(
        apply(&mut doc, vec![delete("H1"), delete("G1")]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert_eq!(doc.encode().unwrap(), DOC_EDIT);
    assert_eq!(doc.source_bytes(), DOC_SOURCE);
    assert!(doc.view().blocks().is_empty());
    assert_eq!(doc.opaque_entries().count(), 1);
}
#[test]
fn declaration_only_preserved_and_required_or_large_opaque_independently_refused() {
    let mut s = open(DECLARATION);
    assert_eq!(s.encode().unwrap(), DECLARATION);
    assert_eq!(s.opaque_entries().count(), 0);
    assert!(matches!(
        apply(&mut s, vec![append()]),
        Ok(TransactionOutcome::Changed(_))
    ));
    assert_eq!(s.optional_features(), ["example.fixture-note@1"]);
    assert_eq!(
        s.view().revision(),
        Revision::initial().checked_next().unwrap()
    );
    let source = std::str::from_utf8(ORIGINAL).unwrap();
    let required = source.replace(
        "\"requiredFeatures\":[]",
        "\"requiredFeatures\":[\"example.required@1\"]",
    );
    let Err(DecodeError::Rejected(error)) = decode_snapshot(required.as_bytes()) else {
        panic!("unknown required");
    };
    assert_eq!(error.reason(), "unsupported-required-feature");
    let token = "example.fixture-note@1";
    let large = format!(
        ",\"extensionData\":{{\"{token}\":\"{}\"}},\"format\":",
        "x".repeat(65_537 - 3 - token.len())
    );
    let input = source.replace(",\"format\":", &large);
    let Err(DecodeError::Rejected(error)) = decode_snapshot(input.as_bytes()) else {
        panic!("opaque quota");
    };
    assert_eq!(error.reason(), "limit-exceeded");
    assert_eq!(error.limit().unwrap().id(), "portable-extension-bag-bytes");
}

#[test]
fn actual_canonical_opaque_reexport_and_redecode_reopens_fresh_guarded_lineage() {
    let source = include_bytes!(
        "../../../tests/fixtures/codec/opaque-guard-v1/distinct-scope-utf16-source.json"
    );
    let expected = include_bytes!(
        "../../../tests/fixtures/codec/opaque-guard-v1/distinct-scope-utf16-oracle.json"
    );
    let s = open(source);
    let canonical = s.encode().unwrap();
    assert_eq!(canonical, expected);
    let reopened = open(&canonical);
    assert_eq!(reopened.encode().unwrap(), expected);
    assert_eq!(reopened.source_bytes(), canonical);
    assert!(!s.context().same_lineage(&reopened.context()));
    assert_eq!(reopened.opaque_entries().count(), 2);
    let values: Vec<_> = s
        .opaque_entries()
        .map(|e| {
            (
                e.association().clone(),
                e.feature_token().to_owned(),
                e.canonical_value_bytes().to_vec(),
            )
        })
        .collect();
    let second: Vec<_> = reopened
        .opaque_entries()
        .map(|e| {
            (
                e.association().clone(),
                e.feature_token().to_owned(),
                e.canonical_value_bytes().to_vec(),
            )
        })
        .collect();
    assert_eq!(values, second);
}
