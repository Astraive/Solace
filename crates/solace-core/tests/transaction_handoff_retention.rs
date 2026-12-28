//! Independent narrow CORE020 metadata retention proof. Test-only, outside
//! Solace repo, no product change or official issue acceptance.
use solace_core::{
    Revision,
    block_schema::{CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaDefinition, SchemaRegistry},
    model::{BlockId, DocumentId},
    rich_text::RichText,
    transactions::{
        CommittedTransition, Operation, OperationEffect, TransactionBatch, TransactionOutcome,
        TransactionSession,
    },
};
use std::sync::Arc;

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn session() -> TransactionSession {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let schema = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    let base = schema
        .admit_document(
            DocumentId::new("retention-reference").unwrap(),
            Revision::initial(),
            vec![id("P0")],
            vec![SchemaBlockInput {
                id: id("P0"),
                block_type: "paragraph".into(),
                properties: vec![],
                child_ids: vec![],
                text: Some(RichText::try_new(String::new(), vec![]).unwrap()),
            }],
        )
        .unwrap()
        .snapshot();
    TransactionSession::new(base)
}
fn replace(end: usize, value: String) -> Operation {
    Operation::ReplaceText {
        target: id("P0"),
        start_byte: 0,
        end_byte: i64::try_from(end).unwrap(),
        text: value,
    }
}
fn commit(session: &mut TransactionSession, operation: Operation) -> Arc<CommittedTransition> {
    match session
        .apply(TransactionBatch {
            context: session.context(),
            operations: vec![operation],
        })
        .unwrap_or_else(|_| panic!("unexpected rejection"))
    {
        TransactionOutcome::Changed(event) => event,
        _ => panic!("expected changed"),
    }
}
fn exact_charge(session: &TransactionSession, inserted_bytes: usize) -> usize {
    let c = session.context();
    // Independent logical-accounting arithmetic: documented v1 fields, not
    // Rust serialized size or handoff's returned charge used as its oracle.
    let context = 2
        + (4 + c.document_id.as_str().len())
        + (4 + c.schema_identity.id().len())
        + 4
        + (4 + c.validation_profile.len())
        + 16
        + 1
        + 8
        + 4;
    let effect = 1 + 8 + 3 * 8 + (4 + "P0".len()) + 16 + (4 + inserted_bytes);
    // CORE022 logical representation v2 adds one per-effect supplement
    // discriminator, empty splice-adjustment list count, root flag,
    // ordered affected count and actual retained P0 identity bytes.
    let compact_supplement = 1 + 4;
    let compact_summary = 1 + 4 + (4 + "P0".len());
    context + effect + compact_supplement + compact_summary
}
fn same_receipt_ids(a: &[Arc<CommittedTransition>], b: &[Arc<CommittedTransition>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Arc::ptr_eq(x, y))
}
#[test]
fn exact_aggregate_byte_cap_then_eviction_and_sticky_gap() {
    const BUDGET: usize = 8_388_608;
    const BLOCK: usize = 1_048_576;
    let mut s = session();
    let old = s.snapshot();
    let initial = old.revision();
    let overhead = exact_charge(&s, 0);
    let mut events = vec![];
    let mut text_len = 0;
    for i in 0..7 {
        let event = commit(
            &mut s,
            replace(text_len, char::from(b'a' + i).to_string().repeat(BLOCK)),
        );
        text_len = BLOCK;
        assert_eq!(event.handoff_charge(), Some(BLOCK + overhead));
        let prior = events
            .last()
            .map_or(initial, |e: &Arc<CommittedTransition>| e.revision());
        assert_eq!(event.base_revision(), prior);
        assert_eq!(prior.checked_next(), Some(event.revision()));
        events.push(event);
        assert!(s.outbound_handoffs().gap().is_none());
    }
    let remaining = BUDGET - 7 * (BLOCK + overhead) - overhead;
    assert!((1..BLOCK).contains(&remaining));
    let exact = commit(&mut s, replace(text_len, "h".repeat(remaining)));
    assert_eq!(exact.handoff_charge(), Some(remaining + overhead));
    events.push(exact.clone());
    text_len = remaining;
    assert_eq!(s.history_handoffs().byte_charge(), BUDGET);
    assert_eq!(s.outbound_handoffs().byte_charge(), BUDGET);
    assert_eq!(s.history_handoffs().entries().len(), 8);
    assert_eq!(s.outbound_handoffs().entries().len(), 8);
    assert_eq!(s.history_handoffs().barrier(), None);
    assert_eq!(s.history_handoffs().evicted_through(), None);
    assert_eq!(s.outbound_handoffs().gap(), None);
    let retained_history: Vec<_> = s.history_handoffs().entries().iter().cloned().collect();
    let retained_outbound: Vec<_> = s.outbound_handoffs().entries().iter().cloned().collect();
    assert!(
        same_receipt_ids(&retained_history, &events)
            && same_receipt_ids(&retained_outbound, &events)
    );
    // Byte pressure below count limit must NOT be mistaken for a rejected edit.
    let next = commit(&mut s, replace(text_len, "i".into()));
    let charge = overhead + 1;
    assert_eq!(next.handoff_charge(), Some(charge));
    let direct = next.change_set().expect("ordinary direct compact result");
    let records: Vec<_> = direct.records().collect();
    assert!(
        matches!(records.as_slice(), [solace_core::change_sets::ChangeRecord::TextSplice {
        id: block, inserted_text: "i", mark_adjustments, ..
    }] if *block == &id("P0") && mark_adjustments.is_empty())
    );
    assert_eq!(direct.affected_block_ids(), &[id("P0")]);
    assert_eq!(
        s.history_handoffs().evicted_through(),
        Some(events[0].revision())
    );
    assert_eq!(
        s.history_handoffs().byte_charge(),
        BUDGET - (BLOCK + overhead) + charge
    );
    assert_eq!(s.history_handoffs().entries().len(), 8);
    assert_eq!(s.history_handoffs().barrier(), None);
    assert!(s.outbound_handoffs().entries().is_empty());
    assert_eq!(s.outbound_handoffs().byte_charge(), 0);
    let gap = s.outbound_handoffs().gap().unwrap();
    assert_eq!(gap.from_revision(), initial);
    assert_eq!(gap.latest_revision(), next.revision());
    let held = s.snapshot();
    let before_history: Vec<_> = s.history_handoffs().entries().iter().cloned().collect();
    let before_charge = s.history_handoffs().byte_charge();
    assert!(matches!(
        s.apply(TransactionBatch {
            context: s.context(),
            operations: vec![replace(1, "i".into())]
        }),
        Ok(TransactionOutcome::NoChange { .. })
    ));
    let invalid = Operation::ReplaceText {
        target: id("unknown"),
        start_byte: 0,
        end_byte: 0,
        text: "x".into(),
    };
    assert!(
        s.apply(TransactionBatch {
            context: s.context(),
            operations: vec![replace(1, "j".into()), invalid]
        })
        .is_err()
    );
    assert!(Arc::ptr_eq(&held, &s.snapshot()));
    assert_eq!(s.outbound_handoffs().gap(), Some(gap));
    assert_eq!(s.history_handoffs().byte_charge(), before_charge);
    assert!(same_receipt_ids(
        &before_history,
        &s.history_handoffs()
            .entries()
            .iter()
            .cloned()
            .collect::<Vec<_>>()
    ));
    let later = commit(&mut s, replace(1, "j".into()));
    let updated = s.outbound_handoffs().gap().unwrap();
    assert_eq!(updated.from_revision(), initial);
    assert_eq!(updated.latest_revision(), later.revision());
    assert!(s.outbound_handoffs().entries().is_empty());
    assert_eq!(s.outbound_handoffs().byte_charge(), 0);
    assert_eq!(old.model().lookup(&id("P0")).unwrap().text(), Some(""));
    assert_eq!(
        s.snapshot().model().lookup(&id("P0")).unwrap().text(),
        Some("j")
    );
    let [effect] = later.effects() else {
        panic!("unexpected effect count")
    };
    assert!(
        matches!(&effect.effect,OperationEffect::TextSplice{id:block,start_byte:0,end_byte:1,inserted_text} if block==&id("P0")&&inserted_text=="j")
    );
    eprintln!(
        "exact metadata base + packed records: overhead={overhead}; eighth payload bytes={remaining}; cap={BUDGET}; ninth charge={charge}, history whole eviction and sticky outbound gap verified"
    );
}
