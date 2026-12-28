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
};

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}

fn paragraph(id_value: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(id_value),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}

fn session(text: &str) -> TransactionSession {
    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let snapshot = schema
        .admit_document(
            DocumentId::new("qa-selection-doc").unwrap(),
            Revision::initial(),
            vec![id("P1"), id("P2")],
            vec![paragraph("P2", "keep"), paragraph("P1", text)],
        )
        .ok()
        .unwrap()
        .snapshot();
    TransactionSession::new(snapshot)
}

fn caret(
    session: &TransactionSession,
    block: &str,
    byte: i64,
    affinity: Affinity,
) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        session.context(),
        id(block),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        affinity,
    ))
}

fn splice(target: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte,
        end_byte,
        text: text.into(),
    }
}

#[test]
fn insertion_at_both_affinities_maps_the_real_accepted_result() {
    for (affinity, expected) in [(Affinity::Before, 15), (Affinity::After, 16)] {
        let mut session = session("Ae\u{301}👩‍💻אבZ");
        let request = caret(&session, "P1", 15, affinity);
        let before = session.snapshot();
        let batch = TransactionBatch {
            context: session.context(),
            operations: vec![splice("P1", 15, 15, "!")],
        };
        let result = session.apply_with_selection(batch, request).unwrap();
        assert!(matches!(
            result.transaction(),
            TransactionOutcome::Changed(_)
        ));
        let SelectionMapping::MappedCaret(endpoint) = result.selection().mapping() else {
            panic!("expected mapped caret")
        };
        assert_eq!(endpoint.block_id(), &id("P1"));
        assert_eq!(endpoint.byte_offset(), expected);
        assert_eq!(endpoint.affinity(), affinity);
        assert!(!endpoint.adjusted());
        assert_eq!(
            result.selection().context().base_revision,
            session.snapshot().revision()
        );
        assert_eq!(
            session.snapshot().revision(),
            before.revision().checked_next().unwrap()
        );
        assert_eq!(
            before.model().lookup(&id("P1")).unwrap().text(),
            Some("Ae\u{301}👩‍💻אבZ")
        );
        assert_eq!(
            session.snapshot().model().lookup(&id("P1")).unwrap().text(),
            Some("Ae\u{301}👩‍💻!אבZ")
        );
    }
}

#[test]
fn ordered_resegmentation_adjusts_before_later_real_operation() {
    let mut session = session("ab");
    let request = caret(&session, "P1", 1, Affinity::Before);
    let batch = TransactionBatch {
        context: session.context(),
        operations: vec![splice("P1", 1, 1, "\u{301}"), splice("P1", 0, 0, "X")],
    };
    let result = session.apply_with_selection(batch, request).unwrap();
    let SelectionMapping::MappedCaret(endpoint) = result.selection().mapping() else {
        panic!("expected mapped caret")
    };
    assert_eq!(endpoint.byte_offset(), 0);
    assert!(endpoint.adjusted());
    assert_eq!(endpoint.last_mechanical_byte(), 0);
    assert_eq!(
        session.snapshot().model().lookup(&id("P1")).unwrap().text(),
        Some("Xa\u{301}b")
    );
    assert_eq!(session.history_handoffs().entries().len(), 1);
}

#[test]
fn net_nochange_keeps_original_selection_and_no_new_handoff() {
    let mut session = session("ab");
    let source = session.context();
    let request = caret(&session, "P1", 1, Affinity::Before);
    let batch = TransactionBatch {
        context: source.clone(),
        operations: vec![splice("P1", 1, 1, "!"), splice("P1", 1, 2, "")],
    };
    let result = session.apply_with_selection(batch, request).unwrap();
    assert!(matches!(
        result.transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    let SelectionMapping::MappedCaret(endpoint) = result.selection().mapping() else {
        panic!("expected original caret")
    };
    assert_eq!(endpoint.byte_offset(), 1);
    assert!(!endpoint.adjusted());
    assert_eq!(
        result.selection().context().base_revision,
        source.base_revision
    );
    assert!(session.history_handoffs().entries().is_empty());
}

#[test]
fn nochange_preserves_valid_source_collapsed_range_roles() {
    let mut session = session("ab");
    let context = session.context();
    let equal = || {
        AnchorRequest::new(
            context.clone(),
            id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 1),
            Affinity::After,
        )
    };
    let outcome = session
        .apply_with_selection(
            TransactionBatch {
                context: context.clone(),
                operations: vec![],
            },
            SelectionRequest::Range {
                anchor: equal(),
                focus: equal(),
            },
        )
        .unwrap();
    assert!(matches!(
        outcome.transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    let SelectionMapping::MappedRange(range) = outcome.selection().mapping() else {
        panic!("valid collapsed source range must retain its endpoint roles on NoChange");
    };
    assert_eq!(
        range.direction(),
        solace_core::text_offsets::LogicalDirection::Collapsed
    );
    assert_eq!(range.anchor().byte_offset(), 1);
    assert_eq!(range.focus().byte_offset(), 1);
    assert_eq!(
        outcome.selection().context().base_revision,
        context.base_revision
    );
}

#[test]
fn legal_split_join_net_zero_never_publishes_tentative_unresolved_selection() {
    use solace_core::model::BlockType;
    use std::sync::Arc;
    let mut session = session("ab");
    let before = session.snapshot();
    let context = session.context();
    let request = caret(&session, "P1", 1, Affinity::After);
    let result = session
        .apply_with_selection(
            TransactionBatch {
                context: context.clone(),
                operations: vec![
                    Operation::Split {
                        target: id("P1"),
                        split_byte: 1,
                        new_id: id("new"),
                        second_type: BlockType::Paragraph,
                    },
                    Operation::Join {
                        left: id("P1"),
                        right: id("new"),
                        survivor: id("P1"),
                    },
                ],
            },
            request,
        )
        .unwrap();
    assert!(matches!(
        result.transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    let SelectionMapping::MappedCaret(mapped) = result.selection().mapping() else {
        panic!("tentative split/join invalidation leaked")
    };
    assert_eq!(mapped.block_id(), &id("P1"));
    assert_eq!(mapped.byte_offset(), 1);
    assert_eq!(mapped.affinity(), Affinity::After);
    assert!(!mapped.adjusted());
    assert_eq!(
        result.selection().context().base_revision,
        context.base_revision
    );
    assert!(Arc::ptr_eq(&session.snapshot(), &before));
    assert!(!session.is_retired_id(&id("new")));
    assert!(session.history_handoffs().entries().is_empty());
    assert!(session.outbound_handoffs().entries().is_empty());
}

#[test]
fn direct_context_precedence_and_non_utf8_units_remain_typed() {
    use solace_core::transactions::TransactionError;
    let mut local = session("Ae\u{301}👩‍💻אבZ");
    let foreign = session("Ae\u{301}👩‍💻אבZ");
    let old = local.context();
    let other = foreign.context();
    assert_eq!(old.document_id, other.document_id);
    assert_eq!(old.base_revision, other.base_revision);
    assert!(!old.same_lineage(&other));
    assert!(
        matches!(local.resolve_selection(SelectionRequest::Caret(AnchorRequest::new(other,id("P1"),TextOffset::new(OffsetUnit::Utf8Byte,4),Affinity::Before))),Err(TransactionError::Rejected(e)) if e.reason()=="wrong-document")
    );
    for (unit, value) in [
        (OffsetUnit::Utf16CodeUnit, 8),
        (OffsetUnit::GraphemeOrdinal, 3),
    ] {
        let projection = local
            .resolve_selection(SelectionRequest::Caret(AnchorRequest::new(
                old.clone(),
                id("P1"),
                TextOffset::new(unit, value),
                Affinity::After,
            )))
            .unwrap();
        let SelectionMapping::MappedCaret(e) = projection.mapping() else {
            panic!("not caret")
        };
        assert_eq!(e.byte_offset(), 15);
        assert_eq!(e.boundary().utf16_code_unit(), 8);
        assert_eq!(e.boundary().grapheme_ordinal(), 3);
    }
    assert!(
        matches!(local.resolve_selection(SelectionRequest::Caret(AnchorRequest::new(old.clone(),id("P1"),TextOffset::new(OffsetUnit::Utf16CodeUnit,4),Affinity::After))),Err(TransactionError::Rejected(e)) if e.reason()=="not-scalar-boundary")
    );
    // A genuine prior revision, not forged numeric stamp.
    local
        .apply(TransactionBatch {
            context: old.clone(),
            operations: vec![splice("P2", 4, 4, "!")],
        })
        .unwrap();
    let snapshot = local.snapshot();
    let invalid = caret(&local, "P1", 3, Affinity::After);
    assert!(
        matches!(local.apply_with_selection(TransactionBatch{context:old,operations:vec![splice("P2",0,0,"x")]},invalid),Err(TransactionError::Rejected(e)) if e.class()=="stale-revision" && e.operation_index().is_none())
    );
    assert!(std::sync::Arc::ptr_eq(&snapshot, &local.snapshot()));
}

#[test]
fn explicitly_carried_contiguous_selections_and_retired_source_refusals() {
    use solace_core::{
        block_deletion::DeletionTarget, selection_mapping::SelectionCarryError,
        transactions::TransactionError,
    };
    let mut local = session("ab");
    let old = local.selection_read_view();
    let original = caret(&local, "P1", 1, Affinity::After);
    let first = local
        .apply_with_selection(
            TransactionBatch {
                context: local.context(),
                operations: vec![splice("P1", 1, 1, "!")],
            },
            original,
        )
        .unwrap();
    let context = local.context();
    let carry = first.selection().request_for_context(&context).unwrap();
    let second = local
        .apply_with_selection(
            TransactionBatch {
                context: context.clone(),
                operations: vec![splice("P1", 0, 0, "X")],
            },
            carry,
        )
        .unwrap();
    let SelectionMapping::MappedCaret(second_caret) = second.selection().mapping() else {
        panic!("not mapped caret")
    };
    assert_eq!(second_caret.byte_offset(), 3);
    assert!(matches!(
        first.selection().request_for_context(&local.context()),
        Err(SelectionCarryError::MappingUnavailable)
    ));
    let historical = old
        .resolve(SelectionRequest::Caret(AnchorRequest::new(
            old.context().clone(),
            id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 1),
            Affinity::After,
        )))
        .unwrap();
    assert!(matches!(
        historical.request_for_context(&local.context()),
        Err(SelectionCarryError::MappingUnavailable)
    ));
    let context = local.context();
    let selection = second.selection().request_for_context(&context).unwrap();
    let deleted = local
        .apply_with_selection(
            TransactionBatch {
                context,
                operations: vec![Operation::Delete {
                    target: DeletionTarget::Block(id("P1")),
                }],
            },
            selection,
        )
        .unwrap();
    assert!(matches!(
        deleted.selection().mapping(),
        SelectionMapping::Unresolved(_)
    ));
    assert!(matches!(
        deleted.selection().request_for_context(&local.context()),
        Err(SelectionCarryError::Unresolved)
    ));
    assert!(local.is_retired_id(&id("P1")));
    assert!(
        matches!(local.resolve_selection(caret(&local,"P1",0,Affinity::Before)),Err(TransactionError::Rejected(e)) if e.reason()=="deleted-block")
    );
    assert!(
        matches!(local.resolve_selection(caret(&local,"never-live",0,Affinity::Before)),Err(TransactionError::Rejected(e)) if e.reason()=="missing-block")
    );
}
