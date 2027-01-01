//! Actual native public opt-in transaction metadata test-first qualification.
//! Independent current expected-only bank 28980 bytes, SHA-256
//! cda5e547b91cb09a1e4d68cff28b743c40d221a890813de8acc4c16599462ea7.
//! No production auth service, durable acknowledgement, queue/history data
//! annotations, codec or wire claim. Prior private proof is separately fixed.
use solace_core::transaction_metadata::{
    ApprovedHistory, HistoryHint, HostMetadataApproval, MetadataTransactionOutcome, Origin,
    TransactionMetadata, TransactionMetadataError,
};
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyRecord, PropertyValue, SchemaBlockInput, SchemaDefinition,
        SchemaRegistry,
    },
    guarded_session::{GuardedError, GuardedSnapshotView, GuardedTransactionSession},
    mark_edits::MarkEditAction,
    model::{BlockId, BlockProperties, BlockType, DocumentId},
    rich_text::{Mark, RichText},
    selection_mapping::{
        AnchorRequest, SelectionMapping, SelectionRequest, SelectionTransactionOutcome,
    },
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, OutboundGap, TransactionBatch, TransactionContext,
        TransactionError, TransactionOutcome,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistoryIntent, HistorySummary, UndoOutcome},
};
use std::{collections::VecDeque, sync::Arc};

fn id(name: &str) -> BlockId {
    BlockId::new(name).unwrap()
}

fn revision(value: u64) -> Revision {
    Revision::from_bridge_v1_bytes(value.to_le_bytes())
}

fn raw(origin: &str, hint: &str) -> PropertyRecord {
    vec![
        ("version".into(), PropertyValue::Integer(1)),
        ("origin".into(), PropertyValue::Text(origin.into())),
        ("historyHint".into(), PropertyValue::Text(hint.into())),
    ]
}

fn paragraph(name: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}

fn fixture() -> GuardedTransactionSession {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let schema = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    let snapshot = schema
        .admit_document(
            DocumentId::new("qa-origin-metadata").unwrap(),
            Revision::initial(),
            vec![id("P1"), id("P2"), id("P3")],
            vec![
                paragraph("P3", "side"),
                paragraph("P1", "AéZ"),
                paragraph("P2", "locked"),
            ],
        )
        .unwrap()
        .snapshot();
    GuardedTransactionSession::new(snapshot, vec![id("P2")]).unwrap()
}

fn replace(target: &str, start: i64, end: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte: start,
        end_byte: end,
        text: text.into(),
    }
}

fn formatting() -> Operation {
    Operation::EditMark {
        target: id("P1"),
        start_byte: 1,
        end_byte: 3,
        mark: "bold".into(),
        action: MarkEditAction::Apply,
    }
}

fn caret(owner: &GuardedTransactionSession, byte: i64) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        owner.context(),
        id("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        Affinity::After,
    ))
}

fn submit(
    owner: &mut GuardedTransactionSession,
    approval: &HostMetadataApproval,
    metadata: PropertyRecord,
    operations: Vec<Operation>,
    selection: SelectionRequest,
) -> Result<MetadataTransactionOutcome, TransactionMetadataError> {
    let batch = TransactionBatch {
        context: owner.context(),
        operations,
    };
    owner.apply_with_metadata(approval, batch, selection, metadata)
}

fn context_same(a: &TransactionContext, b: &TransactionContext) {
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
    assert!(a.same_lineage(b));
}

type Top = Option<(u64, u64, usize)>;

fn top(group: Option<HistoryGroupInfo>) -> Top {
    group.map(|g| {
        (
            u64::from_le_bytes(g.first_revision.bridge_v1_bytes()),
            u64::from_le_bytes(g.last_revision.bridge_v1_bytes()),
            g.transactions,
        )
    })
}

fn assert_state(
    owner: &GuardedTransactionSession,
    rev: u64,
    text: &str,
    bold: bool,
    history: (usize, usize, bool),
    undo: Top,
    redo: Top,
) {
    let context = owner.context();
    assert_eq!(context.document_id.as_str(), "qa-origin-metadata");
    assert_eq!(context.base_revision, revision(rev));
    assert_eq!(context.schema_identity.id(), "solace.review-core");
    assert_eq!(context.schema_identity.version(), 1);
    assert_eq!(context.validation_profile, CORE_VALIDATION_PROFILE);
    let view = owner.view();
    assert_eq!(view.revision(), revision(rev));
    assert_eq!(view.root_child_ids(), [id("P1"), id("P2"), id("P3")]);
    assert_eq!(view.blocks().len(), 3);
    for (block, (name, expected_text)) in
        view.blocks()
            .iter()
            .zip([("P1", text), ("P2", "locked"), ("P3", "side")])
    {
        assert_eq!(block.id(), &id(name));
        assert_eq!(block.block_type(), BlockType::Paragraph);
        assert_eq!(block.properties(), BlockProperties::Empty);
        assert!(block.child_ids().is_empty());
        assert_eq!(block.text(), Some(expected_text));
        let runs: Vec<_> = block
            .rich_text()
            .unwrap()
            .runs()
            .iter()
            .map(|r| {
                (
                    r.start_byte(),
                    r.end_byte(),
                    r.marks().iter().collect::<Vec<_>>(),
                )
            })
            .collect();
        if name == "P1" && bold {
            assert_eq!(runs, [(1, 3, vec![Mark::Bold])]);
        } else {
            assert!(runs.is_empty());
        }
        assert!(!owner.is_retired_id(block.id()));
    }
    owner.verify_associations().unwrap();
    let actual = owner.history_summary();
    assert_eq!(
        (actual.undo_groups, actual.redo_groups, actual.typing_active),
        history
    );
    assert!(actual.barrier.is_none());
    assert!(actual.evicted_through.is_none());
    assert_eq!(top(owner.undo_top()), undo);
    assert_eq!(top(owner.redo_top()), redo);
    println!(
        "CORE043P_STATE r={rev} P1={:?} bold={bold} undo={:?} redo={:?} typing={}",
        view.blocks()[0].text().unwrap(),
        top(owner.undo_top()),
        top(owner.redo_top()),
        actual.typing_active
    );
}

struct Before {
    view: GuardedSnapshotView,
    context: TransactionContext,
    history: HistorySummary,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    intake: VecDeque<Arc<CommittedTransition>>,
    intake_charge: usize,
    intake_barrier: Option<Revision>,
    intake_evicted: Option<Revision>,
    outgoing: VecDeque<Arc<CommittedTransition>>,
    outgoing_charge: usize,
    outgoing_gap: Option<OutboundGap>,
}

impl Before {
    fn capture(owner: &GuardedTransactionSession) -> Self {
        Self {
            view: owner.view(),
            context: owner.context(),
            history: owner.history_summary(),
            undo: owner.undo_top(),
            redo: owner.redo_top(),
            intake: owner.history_handoffs().entries().clone(),
            intake_charge: owner.history_handoffs().byte_charge(),
            intake_barrier: owner.history_handoffs().barrier(),
            intake_evicted: owner.history_handoffs().evicted_through(),
            outgoing: owner.outbound_handoffs().entries().clone(),
            outgoing_charge: owner.outbound_handoffs().byte_charge(),
            outgoing_gap: owner.outbound_handoffs().gap(),
        }
    }
    fn unchanged(&self, owner: &GuardedTransactionSession) {
        let view = owner.view();
        assert!(
            std::ptr::eq(self.view.model(), view.model()),
            "same actual immutable model pointer"
        );
        context_same(&self.context, &owner.context());
        assert_eq!(self.history, owner.history_summary());
        assert_eq!(self.undo, owner.undo_top());
        assert_eq!(self.redo, owner.redo_top());
        assert_eq!(self.intake.len(), owner.history_handoffs().entries().len());
        assert_eq!(
            self.outgoing.len(),
            owner.outbound_handoffs().entries().len()
        );
        for (a, b) in self.intake.iter().zip(owner.history_handoffs().entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (a, b) in self
            .outgoing
            .iter()
            .zip(owner.outbound_handoffs().entries())
        {
            assert!(Arc::ptr_eq(a, b));
        }
        assert_eq!(self.intake_charge, owner.history_handoffs().byte_charge());
        assert_eq!(self.intake_barrier, owner.history_handoffs().barrier());
        assert_eq!(
            self.intake_evicted,
            owner.history_handoffs().evicted_through()
        );
        assert_eq!(
            self.outgoing_charge,
            owner.outbound_handoffs().byte_charge()
        );
        assert_eq!(self.outgoing_gap, owner.outbound_handoffs().gap());
        assert!(!owner.is_retired_id(&id("P1")));
        assert!(!owner.is_retired_id(&id("P2")));
        assert!(!owner.is_retired_id(&id("P3")));
        owner.verify_associations().unwrap();
    }
}

fn assert_changed(
    receipt: &MetadataTransactionOutcome,
    origin: Origin,
    hint: HistoryHint,
    native: HistoryIntent,
    rev: u64,
) {
    let metadata: TransactionMetadata = receipt
        .metadata()
        .expect("changed result has descriptive data");
    assert_eq!(metadata.version(), 1);
    assert_eq!(metadata.origin(), origin);
    assert_eq!(metadata.history_hint(), hint);
    assert_eq!(receipt.selected_native_intent(), Some(native));
    let TransactionOutcome::Changed(transition) = receipt.outcome().transaction() else {
        panic!("expected actual changed transaction");
    };
    assert_eq!(transition.revision(), revision(rev));
    assert_eq!(transition.effects().len(), 1);
    println!(
        "CORE043P_CHANGED r={rev} origin={:?} hint={:?} explicitNative={native:?}",
        metadata.origin(),
        metadata.history_hint()
    );
}

fn assert_selection(result: &SelectionTransactionOutcome, units: Option<[u32; 3]>) {
    match (result.selection().mapping(), units) {
        (SelectionMapping::Unrequested, None) => {}
        (SelectionMapping::MappedCaret(actual), Some(expected)) => {
            let b = actual.boundary();
            let triple = [b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal()];
            assert_eq!(actual.block_id(), &id("P1"));
            assert_eq!(triple, expected);
            assert_eq!(actual.affinity(), Affinity::After);
            assert!(!actual.adjusted());
            assert_eq!(actual.last_mechanical_byte(), expected[0]);
            println!(
                "CORE043P_CARET {:?} affinity={:?}",
                triple,
                actual.affinity()
            );
        }
        _ => panic!("wrong actual selection kind"),
    }
}

fn formatting_accept(owner: &mut GuardedTransactionSession) -> MetadataTransactionOutcome {
    let approval = HostMetadataApproval::for_owner(owner, ApprovedHistory::Command);

    let receipt = submit(
        owner,
        &approval,
        raw("formatting", "command"),
        vec![formatting()],
        SelectionRequest::Unrequested,
    )
    .unwrap();
    assert_changed(
        &receipt,
        Origin::Formatting,
        HistoryHint::Command,
        HistoryIntent::Command,
        1,
    );
    assert_selection(receipt.outcome(), None);
    receipt
}

fn assert_metadata_error(
    result: Result<MetadataTransactionOutcome, TransactionMetadataError>,
    expected: TransactionMetadataError,
) {
    match result {
        Err(actual) => assert_eq!(actual, expected),
        Ok(_) => panic!("unanticipated native metadata acceptance"),
    }
}

#[test]
fn formatting_and_independently_approved_typing_then_real_undo_redo() {
    let mut owner = fixture();

    assert_state(&owner, 0, "AéZ", false, (0, 0, false), None, None);
    let receipt = formatting_accept(&mut owner);
    let typed: TransactionMetadata = receipt
        .metadata()
        .expect("actual copyable descriptive metadata");
    let copied = typed;
    assert_eq!(typed, copied);
    assert_eq!(copied.version(), 1);
    assert_eq!(copied.origin(), Origin::Formatting);
    assert_eq!(copied.history_hint(), HistoryHint::Command);
    assert_eq!(
        receipt.selected_native_intent(),
        Some(HistoryIntent::Command)
    );
    let native = receipt.into_outcome();
    let TransactionOutcome::Changed(transition) = native.transaction() else {
        panic!("consumed public receipt did not return the actual existing Changed");
    };
    assert_eq!(transition.revision(), revision(1));
    assert!(Arc::ptr_eq(
        transition,
        owner.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        transition,
        owner.outbound_handoffs().entries().back().unwrap()
    ));
    println!(
        "CORE043P_PUBLIC_ROUNDTRIP r=1 actual existing Changed and queue identity; metadata copied"
    );
    assert_state(&owner, 1, "AéZ", true, (1, 0, false), Some((1, 1, 1)), None);
    let before = Before::capture(&owner);
    let approval = HostMetadataApproval::for_owner(&owner, ApprovedHistory::Command);
    let receipt = submit(
        &mut owner,
        &approval,
        raw("formatting", "command"),
        vec![formatting()],
        SelectionRequest::Unrequested,
    )
    .unwrap();
    assert!(matches!(
        receipt.outcome().transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    assert!(receipt.metadata().is_none());
    assert!(receipt.selected_native_intent().is_none());

    before.unchanged(&owner);
    println!("CORE043P_NOCHANGE actual r1 no descriptive metadata");
    let selection = caret(&owner, 4);
    let rejected = submit(
        &mut owner,
        &approval,
        raw("formatting", "typing"),
        vec![replace("P1", 4, 4, "!")],
        selection,
    );
    assert_metadata_error(rejected, TransactionMetadataError::UnapprovedHint);

    before.unchanged(&owner);
    println!("CORE043P_POLICY unapproved typing despite formatting origin; exact unchanged owner");

    let host_run = ApprovedHistory::Typing { run: 7 };
    let approval = HostMetadataApproval::for_owner(&owner, host_run);
    let selection = caret(&owner, 4);
    let first = submit(
        &mut owner,
        &approval,
        raw("formatting", "typing"),
        vec![replace("P1", 4, 4, "!")],
        selection,
    )
    .unwrap();
    assert_changed(
        &first,
        Origin::Formatting,
        HistoryHint::Typing,
        HistoryIntent::Typing { run: 7 },
        2,
    );
    assert_selection(first.outcome(), Some([5, 4, 4]));
    assert_state(&owner, 2, "AéZ!", true, (2, 0, true), Some((2, 2, 1)), None);
    let approval = HostMetadataApproval::for_owner(&owner, host_run);
    let selection = caret(&owner, 5);
    let second = submit(
        &mut owner,
        &approval,
        raw("typing", "typing"),
        vec![replace("P1", 5, 5, "?")],
        selection,
    )
    .unwrap();
    assert_changed(
        &second,
        Origin::Typing,
        HistoryHint::Typing,
        HistoryIntent::Typing { run: 7 },
        3,
    );
    assert_selection(second.outcome(), Some([6, 5, 5]));

    assert_state(
        &owner,
        3,
        "AéZ!?",
        true,
        (2, 0, true),
        Some((2, 3, 2)),
        None,
    );

    for (direction, rev, transaction_count, units, text, bold, history, undo, redo) in [
        (
            HistoryDirection::Undo,
            4,
            2,
            Some([4, 3, 3]),
            "AéZ",
            true,
            (1, 1, false),
            Some((1, 1, 1)),
            Some((2, 3, 2)),
        ),
        (
            HistoryDirection::Undo,
            5,
            1,
            None,
            "AéZ",
            false,
            (0, 2, false),
            None,
            Some((1, 1, 1)),
        ),
        (
            HistoryDirection::Redo,
            6,
            1,
            None,
            "AéZ",
            true,
            (1, 1, false),
            Some((1, 1, 1)),
            Some((2, 3, 2)),
        ),
        (
            HistoryDirection::Redo,
            7,
            2,
            Some([6, 5, 5]),
            "AéZ!?",
            true,
            (2, 0, false),
            Some((2, 3, 2)),
            None,
        ),
    ] {
        let context = owner.context();
        let restored = match direction {
            HistoryDirection::Undo => owner.undo(context),
            HistoryDirection::Redo => owner.redo(context),
        }
        .unwrap();
        let UndoOutcome::Restored(restored) = restored else {
            panic!("native replay did not restore");
        };
        let TransactionOutcome::Changed(handoff) = restored.transaction() else {
            panic!("native replay not changed");
        };
        assert_eq!(handoff.revision(), revision(rev));
        let replay = handoff
            .history_replay()
            .expect("actual replay, not ordinary delta");
        assert_eq!(replay.direction(), direction);
        assert_eq!(replay.transaction_count(), transaction_count);
        assert_eq!(replay.record_count(), transaction_count);
        assert_eq!(replay.affected_ids(), [id("P1")]);
        assert!(!replay.root_touched());
        assert!(handoff.effects().is_empty());
        assert!(handoff.change_set().is_err());
        assert_selection(&restored, units);
        assert_state(&owner, rev, text, bold, history, undo, redo);
        println!(
            "CORE043P_REPLAY r={rev} {:?} tx={} rows={}",
            replay.direction(),
            replay.transaction_count(),
            replay.record_count()
        );
    }
}

#[test]
fn finite_decoded_metadata_refuses_before_state_change() {
    let mut owner = fixture();

    let _ = formatting_accept(&mut owner);
    let approval = HostMetadataApproval::for_owner(&owner, ApprovedHistory::Command);
    let before = Before::capture(&owner);
    let with_value = |origin: &str, hint: &str, index: usize, value| {
        let mut record = raw(origin, hint);
        record[index].1 = value;
        record
    };
    let without = |index: usize| {
        let mut record = raw("formatting", "command");
        record.remove(index);
        record
    };
    let extra = |origin: &str, hint: &str, key: &str, value| {
        let mut record = raw(origin, hint);
        record.push((key.into(), value));
        record
    };
    use PropertyValue::{Boolean, Integer, Text};
    use TransactionMetadataError::*;
    let cases = [
        (
            "wrong-version",
            with_value("formatting", "command", 0, Integer(2)),
            UnsupportedVersion,
        ),
        (
            "wrong-version-type",
            with_value("formatting", "command", 0, Text("1".into())),
            WrongType,
        ),
        ("missing-version", without(0), MissingField),
        ("missing-origin", without(1), MissingField),
        ("missing-hint", without(2), MissingField),
        (
            "duplicate-origin",
            extra("formatting", "command", "origin", Text("typing".into())),
            DuplicateField,
        ),
        (
            "unknown-raw-field",
            extra("formatting", "command", "extra", Boolean(true)),
            UnknownField,
        ),
        (
            "raw-history-run",
            extra("typing", "typing", "run", Integer(7)),
            UnknownField,
        ),
        (
            "raw-author",
            extra("command", "command", "author", Text("fixture".into())),
            UnknownField,
        ),
        (
            "raw-permission",
            extra("command", "command", "permission", Text("allowed".into())),
            UnknownField,
        ),
        (
            "raw-ack",
            extra("command", "command", "ack", Boolean(true)),
            UnknownField,
        ),
        (
            "origin-uppercase",
            raw("Formatting", "command"),
            UnknownOrigin,
        ),
        ("origin-unknown", raw("external", "command"), UnknownOrigin),
        ("origin-oversize", raw("ééééééééééééé", "command"), Limit),
        (
            "origin-not-text",
            with_value("formatting", "command", 1, Boolean(true)),
            WrongType,
        ),
        ("hint-external", raw("command", "external"), UnknownHint),
        ("hint-case", raw("command", "Typing"), UnknownHint),
        (
            "hint-not-text",
            with_value("command", "command", 2, Integer(7)),
            WrongType,
        ),
    ];
    for (name, raw, expected) in cases {
        let result = submit(
            &mut owner,
            &approval,
            raw,
            vec![replace("P3", 4, 4, "!")],
            SelectionRequest::Unrequested,
        );
        assert_metadata_error(result, expected);

        before.unchanged(&owner);
        println!("CORE043P_REFUSAL {name} {expected:?} typed_refusal=true unchanged=true");
    }
    assert_state(&owner, 1, "AéZ", true, (1, 0, false), Some((1, 1, 1)), None);
}

fn assert_core_refused(
    result: Result<MetadataTransactionOutcome, TransactionMetadataError>,
    class: &str,
    reason: &str,
    op: Option<usize>,
) {
    let Err(TransactionMetadataError::Guarded(GuardedError::Core(TransactionError::Rejected(
        actual,
    )))) = result
    else {
        panic!("expected genuine existing native guarded diagnostic");
    };
    assert_eq!(
        (actual.class(), actual.reason(), actual.operation_index()),
        (class, reason, op)
    );
    assert_eq!(actual.profile(), "core-validation-v1");
    assert_eq!(actual.limit(), None);
    println!(
        "CORE043P_NATIVE_REFUSAL {} {} op={:?}",
        actual.class(),
        actual.reason(),
        actual.operation_index()
    );
}

#[test]
fn independent_policy_never_bypasses_guard_or_native_context() {
    let mut owner = fixture();

    let stale_context = owner.context();
    let expired = HostMetadataApproval::for_owner(&owner, ApprovedHistory::Typing { run: 7 });
    let _ = formatting_accept(&mut owner);
    let mut foreign = fixture();

    let _ = formatting_accept(&mut foreign);
    let foreign_before = Before::capture(&foreign);
    let foreign_context = foreign.context();
    assert_eq!(foreign_context.document_id, owner.context().document_id);
    assert_eq!(foreign_context.base_revision, owner.context().base_revision);
    assert!(!foreign_context.same_lineage(&owner.context()));
    let foreign_approval =
        HostMetadataApproval::for_owner(&foreign, ApprovedHistory::Typing { run: 7 });
    let approval = HostMetadataApproval::for_owner(&owner, ApprovedHistory::Command);
    let before = Before::capture(&owner);

    let protected = submit(
        &mut owner,
        &approval,
        raw("command", "command"),
        vec![Operation::Delete {
            target: DeletionTarget::Block(id("P2")),
        }],
        SelectionRequest::Unrequested,
    );
    assert_metadata_error(
        protected,
        TransactionMetadataError::Guarded(GuardedError::PreservationRequired {
            operation_index: Some(0),
        }),
    );

    before.unchanged(&owner);
    println!("CORE043P_NATIVE_REFUSAL protected-P2-delete PreservationRequired op=0");

    let late = submit(
        &mut owner,
        &approval,
        raw("command", "command"),
        vec![replace("P3", 4, 4, "!"), replace("P1", 2, 2, "X")],
        SelectionRequest::Unrequested,
    );
    assert_core_refused(late, "invalid-range", "not-scalar-boundary", Some(1));

    before.unchanged(&owner);

    for (ctx, class, reason) in [
        (stale_context, "stale-revision", "base-revision-mismatch"),
        (foreign_context, "invalid-target", "wrong-document"),
    ] {
        let result = owner.apply_with_metadata(
            &approval,
            TransactionBatch {
                context: ctx,
                operations: vec![replace("P1", 4, 4, "!")],
            },
            SelectionRequest::Unrequested,
            raw("command", "command"),
        );
        assert_core_refused(result, class, reason, None);

        before.unchanged(&owner);
        foreign_before.unchanged(&foreign);
    }
    for (label, approval) in [
        ("expired-host-approval", &expired),
        ("foreign-host-approval", &foreign_approval),
    ] {
        let result = submit(
            &mut owner,
            approval,
            raw("typing", "typing"),
            vec![replace("P1", 4, 4, "!")],
            SelectionRequest::Unrequested,
        );
        assert_metadata_error(result, TransactionMetadataError::ApprovalScopeMismatch);

        before.unchanged(&owner);
        foreign_before.unchanged(&foreign);
        println!(
            "CORE043P_REFUSAL {label} ApprovalScopeMismatch typed_refusal=true unchanged=true"
        );
    }

    let unapproved = submit(
        &mut owner,
        &approval,
        raw("composition", "composition"),
        vec![replace("P1", 4, 4, "日")],
        SelectionRequest::Unrequested,
    );
    assert_metadata_error(unapproved, TransactionMetadataError::UnapprovedHint);

    before.unchanged(&owner);
    println!(
        "CORE043P_REFUSAL composition-unapproved UnapprovedHint typed_refusal=true unchanged=true"
    );
    assert_state(&owner, 1, "AéZ", true, (1, 0, false), Some((1, 1, 1)), None);
}

#[test]
fn separate_host_approved_composition_commit_does_not_derive_from_origin() {
    let mut owner = fixture();

    let approval = HostMetadataApproval::for_owner(&owner, ApprovedHistory::CompositionCommit);
    let selection = caret(&owner, 4);
    let receipt = submit(
        &mut owner,
        &approval,
        raw("command", "composition"),
        vec![replace("P1", 4, 4, "日")],
        selection,
    )
    .unwrap();
    assert_changed(
        &receipt,
        Origin::Command,
        HistoryHint::Composition,
        HistoryIntent::CompositionCommit,
        1,
    );
    assert_selection(receipt.outcome(), Some([7, 4, 4]));

    assert_state(
        &owner,
        1,
        "AéZ日",
        false,
        (1, 0, false),
        Some((1, 1, 1)),
        None,
    );
}
