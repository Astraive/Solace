//! Independent original synthetic CODEC-008 preview witness.
//! Actual guarded prior-state, source-bound name and partial-preservation contrasts.
//! No host adoption, production migration or broader codec/browser qualification.
use solace_codec::{
    decode::{DecodedEnvelope, OpaqueAssociation, decode_snapshot},
    decode_error::DecodeError,
    opaque_extensions::OpaqueEditableSession,
};
use solace_core::{
    Revision,
    block_moves::MoveTarget,
    block_schema::PropertyValue,
    block_store::Parent,
    guarded_session::GuardedSnapshotView,
    model::BlockId,
    property_edits::PropertyChange,
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, TransactionBatch, TransactionContext, TransactionOutcome,
    },
    undo::{HistoryGroupInfo, HistorySummary, UndoOutcome},
};
use std::sync::Arc;
const SOURCE: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-noncanonical-input.json"
);
const INITIAL: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-canonical-expected.json"
);
const EDITED: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-edited-canonical-expected.json"
);
const WITHOUT_APPEND: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-reopened-delete-oracle.json"
);
const DOC_VALUE: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-document-value-expected.json"
);
const BLOCK_VALUE: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-block-p1-value-expected.json"
);
const DECLARATION: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/optional-declaration-only.json"
);
const UNKNOWN_MARK: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/unknown-mark-sentinel.json"
);
const MALFORMED_UTF8: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/malformed-utf8-sentinel.bin"
);

fn id(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}
fn replace(block: &str, start: i64, end: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(block),
        start_byte: start,
        end_byte: end,
        text: text.into(),
    }
}
fn sidecars(s: &OpaqueEditableSession<'_>) {
    assert_eq!(
        s.optional_features(),
        [
            "example.empty@1",
            "example.geometry-note@2",
            "example.meta-note@1"
        ]
    );
    let entries = s.opaque_entries().collect::<Vec<_>>();
    assert_eq!(entries.len(), 2);
    let d = entries
        .iter()
        .find(|e| matches!(e.association(), OpaqueAssociation::Document))
        .unwrap();
    let b = entries
        .iter()
        .find(|e| matches!(e.association(),OpaqueAssociation::Block(x) if x.as_str()=="P1"))
        .unwrap();
    assert_eq!(d.feature_token(), "example.meta-note@1");
    assert_eq!(d.canonical_value_bytes(), DOC_VALUE);
    assert_eq!(b.feature_token(), "example.geometry-note@2");
    assert_eq!(b.canonical_value_bytes(), BLOCK_VALUE);
}
fn exact_caret(mapping: &SelectionMapping, offset: u32) {
    let SelectionMapping::MappedCaret(caret) = mapping else {
        panic!("actual retained P1 caret")
    };
    assert_eq!(caret.block_id(), &id("P1"));
    assert_eq!(caret.byte_offset(), offset);
    assert_eq!(caret.affinity(), Affinity::After);
}
fn prior() -> (OpaqueEditableSession<'static>, SelectionMapping) {
    let DecodedEnvelope::InspectionOnly(value) = decode_snapshot(SOURCE).unwrap() else {
        panic!("actual opaque inspection")
    };
    let mut s = OpaqueEditableSession::from_inspection(value).unwrap();
    assert_eq!(s.encode().unwrap(), INITIAL);
    sidecars(&s);
    let base = s.context();
    let out = s
        .apply(TransactionBatch {
            context: base.clone(),
            operations: vec![
                replace("P3", 4, 5, "C"),
                Operation::UpdateProperties {
                    target: id("H1"),
                    patch: vec![PropertyChange::Set {
                        key: "level".into(),
                        value: PropertyValue::Integer(4),
                    }],
                },
                Operation::Move {
                    target: MoveTarget::Block(id("P1")),
                    parent: Parent::Block(id("G2")),
                    index: 1,
                },
                replace("P1", 10, 10, "!"),
            ],
        })
        .unwrap();
    let TransactionOutcome::Changed(first) = out else {
        panic!("actual prior accepted change")
    };
    assert_eq!(first.revision(), base.base_revision.checked_next().unwrap());
    assert_eq!(s.encode().unwrap(), EDITED);
    sidecars(&s);
    let prior = s.context();
    let req = SelectionRequest::Caret(AnchorRequest::new(
        prior.clone(),
        id("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, 11),
        Affinity::After,
    ));
    let out = s
        .apply_with_selection(
            TransactionBatch {
                context: prior,
                operations: vec![replace("P1", 10, 11, "")],
            },
            req,
        )
        .unwrap();
    assert!(matches!(out.transaction(), TransactionOutcome::Changed(_)));
    exact_caret(out.selection().mapping(), 10);
    assert_eq!(s.encode().unwrap(), WITHOUT_APPEND);
    sidecars(&s);
    let UndoOutcome::Restored(undo) = s.undo(s.context()).unwrap() else {
        panic!("real prior undo")
    };
    assert!(matches!(undo.transaction(), TransactionOutcome::Changed(_)));
    exact_caret(undo.selection().mapping(), 11);
    assert_eq!(s.encode().unwrap(), EDITED);
    sidecars(&s);
    assert_eq!(s.source_bytes(), SOURCE);
    assert_eq!(s.history_summary().undo_groups, 1);
    assert_eq!(s.history_summary().redo_groups, 1);
    assert_eq!(s.history_handoffs().entries().len(), 3);
    assert_eq!(s.outbound_handoffs().entries().len(), 3);
    let mapping = undo.selection().mapping().clone();
    (s, mapping)
}
struct PriorEvidence {
    context: TransactionContext,
    view: GuardedSnapshotView,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    summary: HistorySummary,
    intake_entries: Vec<Arc<CommittedTransition>>,
    pending_entries: Vec<Arc<CommittedTransition>>,
    intake_charge: usize,
    pending_charge: usize,
    intake_barrier: Option<Revision>,
    intake_evicted: Option<Revision>,
    pending_gap: Option<(Revision, Revision)>,
    local_selection: SelectionMapping,
}
impl PriorEvidence {
    fn capture(s: &OpaqueEditableSession<'_>, selection: &SelectionMapping) -> Self {
        let i = s.history_handoffs();
        let o = s.outbound_handoffs();
        Self {
            context: s.context(),
            view: s.view(),
            undo: s.undo_top(),
            redo: s.redo_top(),
            summary: s.history_summary(),
            intake_entries: i.entries().iter().cloned().collect(),
            pending_entries: o.entries().iter().cloned().collect(),
            intake_charge: i.byte_charge(),
            pending_charge: o.byte_charge(),
            intake_barrier: i.barrier(),
            intake_evicted: i.evicted_through(),
            pending_gap: o.gap().map(|g| (g.from_revision(), g.latest_revision())),
            local_selection: selection.clone(),
        }
    }
    fn unchanged(&self, s: &OpaqueEditableSession<'_>, selection: &SelectionMapping) {
        let now = s.context();
        assert!(now.same_lineage(&self.context));
        assert_eq!(now.base_revision, self.context.base_revision);
        assert_eq!(now.document_id, self.context.document_id);
        assert_eq!(now.schema_identity, self.context.schema_identity);
        assert_eq!(now.validation_profile, self.context.validation_profile);
        let current = s.view();
        assert!(std::ptr::eq(self.view.model(), current.model()));
        assert_eq!(current.revision(), self.view.revision());
        assert_eq!(
            self.view.model().lookup(&id("P1")).unwrap().text(),
            Some("line\n\"\\end!")
        );
        assert_eq!(s.encode().unwrap(), EDITED);
        sidecars(s);
        assert_eq!(s.source_bytes(), SOURCE);
        assert_eq!(s.history_summary(), self.summary);
        assert_eq!(s.undo_top(), self.undo);
        assert_eq!(s.redo_top(), self.redo);
        let i = s.history_handoffs();
        let o = s.outbound_handoffs();
        assert_eq!(i.byte_charge(), self.intake_charge);
        assert_eq!(o.byte_charge(), self.pending_charge);
        assert_eq!(i.barrier(), self.intake_barrier);
        assert_eq!(i.evicted_through(), self.intake_evicted);
        assert_eq!(
            o.gap().map(|g| (g.from_revision(), g.latest_revision())),
            self.pending_gap
        );
        assert_eq!(i.entries().len(), self.intake_entries.len());
        assert_eq!(o.entries().len(), self.pending_entries.len());
        for (a, b) in i.entries().iter().zip(&self.intake_entries) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (a, b) in o.entries().iter().zip(&self.pending_entries) {
            assert!(Arc::ptr_eq(a, b));
        }
        // Selection is caller-local evidence, not a newly introduced core cursor.
        assert_eq!(selection, &self.local_selection);
        exact_caret(selection, 11);
    }
}
use solace_codec::import_preview::{
    Coverage, FindingDisposition, FindingKind, ImportPreview, NameResolutionError, PreviewOutcome,
    SourceDigestStatus, Subject, TokenRole, preview_import,
};
const LATE_OPAQUE: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-late-unknown-mark.json"
);
const DIFFERENT_TOKEN: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/import-preview-v1/qa-independent/unknown-mark-same-length-different-token.json"
);

fn assert_source_bound_mark(
    report: &ImportPreview<'_>,
    name: &str,
    range: std::ops::Range<usize>,
    row: usize,
    run: usize,
) {
    assert_eq!(report.outcome(), PreviewOutcome::RejectedUnsupported);
    assert_eq!(report.coverage(), Coverage::Partial);
    assert!(report.validated_current_identity().is_none());
    assert!(report.report_limit().is_none());
    assert_eq!(
        report.source_digest_status(),
        SourceDigestStatus::NotComputed
    );
    let Some(DecodeError::Rejected(d)) = report.diagnostic() else {
        panic!("actual typed mark refusal")
    };
    assert_eq!(
        (d.class().id(), d.reason(), d.profile()),
        ("schema-mismatch", "unknown-mark", "core-validation-v1")
    );
    assert_eq!(
        report.finding_count(),
        1,
        "partial source must not report previous opaque observations as preserved"
    );
    let f = report.finding(0).unwrap();
    assert_eq!(f.kind(), FindingKind::Unsupported);
    assert_eq!(f.subject(), Subject::Mark);
    assert_eq!(f.reason(), "unknown-mark");
    assert_eq!(f.disposition(), FindingDisposition::NoTarget);
    assert_eq!(f.token_role(), Some(TokenRole::StringValue));
    assert_eq!(f.token_range(), Some(range));
    assert_eq!(f.block_row(), Some(row));
    assert_eq!(f.mark_run_ordinal(), Some(run));
    assert_eq!(f.declaration_ordinal(), None);
    assert_eq!(report.resolve_name(0).unwrap(), name);
    assert_eq!(
        report.resolve_name(1),
        Err(NameResolutionError::UnknownFinding)
    );
    let safe = format!("{report:?} {f:?} {d}");
    for sentinel in [
        name,
        "qa-doc-秘密",
        "qa-b-α",
        "QA-draft-copy",
        "QA-craft-copy",
        "qa-late-mark",
        "example.geometry-note@2",
        "example.meta-note@1",
    ] {
        assert!(
            !safe.contains(sentinel),
            "display-safe output must not echo source token or content"
        );
    }
}

#[test]
fn actual_preview_complete_opaque_associations_and_late_refusal_leave_existing_guarded_authority_intact()
 {
    let (session, caret) = prior();
    let pinned = PriorEvidence::capture(&session, &caret);
    let source_before = SOURCE.to_vec();
    let report = preview_import(SOURCE);
    assert_eq!(report.outcome(), PreviewOutcome::InspectionOnlyPreserved);
    assert_eq!(report.coverage(), Coverage::Complete);
    assert_eq!(report.source_byte_length(), SOURCE.len());
    assert_eq!(
        report.source_digest_status(),
        SourceDigestStatus::NotComputed
    );
    assert!(report.diagnostic().is_none());
    assert!(report.report_limit().is_none());
    let identity = report.validated_current_identity().unwrap();
    assert_eq!(identity.format, "solace.document");
    assert_eq!(identity.format_version, 1);
    assert_eq!(identity.required_features, 0);
    assert_eq!(identity.optional_features, 3);
    assert_eq!(report.finding_count(), 3);
    let exact = [
        (
            "example.empty@1",
            TokenRole::StringValue,
            379..396,
            Some(2),
            None,
        ),
        (
            "example.geometry-note@2",
            TokenRole::Key,
            684..709,
            None,
            Some(0),
        ),
        (
            "example.meta-note@1",
            TokenRole::Key,
            2726..2747,
            None,
            None,
        ),
    ];
    for (idx, (name, role, range, ordinal, row)) in exact.into_iter().enumerate() {
        let f = report.finding(idx).unwrap();
        assert_eq!(f.kind(), FindingKind::PreservedOpaque);
        assert_eq!(f.subject(), Subject::OptionalFeature);
        assert_eq!(
            f.disposition(),
            FindingDisposition::RetainedInertInspectionOnly
        );
        assert_eq!(f.reason(), "opaque-preserved");
        assert_eq!(f.token_role(), Some(role));
        assert_eq!(f.token_range(), Some(range));
        assert_eq!(f.declaration_ordinal(), ordinal);
        assert_eq!(f.block_row(), row);
        assert_eq!(report.resolve_name(idx).unwrap(), name);
        let safe = format!("{f:?}");
        assert!(!safe.contains(name));
    }
    assert_eq!(report.finding_page(0).unwrap().len(), 3);
    assert!(report.finding_page(1).is_none());
    assert!(report.finding_page(usize::MAX).is_none());
    pinned.unchanged(&session, &caret);
    // Cancel an ordinary read-only assessment by dropping it: no accepted import
    // or host/model authority is returned by this API in the first place.
    drop(report);
    pinned.unchanged(&session, &caret);
    assert_eq!(SOURCE, source_before);
    let bad_before = LATE_OPAQUE.to_vec();
    let refused = preview_import(LATE_OPAQUE);
    assert_source_bound_mark(&refused, "qa-late-mark", 2291..2305, 5, 0);
    assert_eq!(refused.source_byte_length(), LATE_OPAQUE.len());
    drop(refused);
    assert_eq!(LATE_OPAQUE, bad_before);
    pinned.unchanged(&session, &caret);
}

#[test]
fn actual_preview_declaration_only_and_each_exact_source_borrow_resolves_safe_local_name() {
    let (session, caret) = prior();
    let pinned = PriorEvidence::capture(&session, &caret);
    let declaration_before = DECLARATION.to_vec();
    let declaration = preview_import(DECLARATION);
    assert_eq!(
        declaration.outcome(),
        PreviewOutcome::InspectionOnlyPreserved
    );
    assert_eq!(declaration.coverage(), Coverage::Complete);
    assert_eq!(
        declaration
            .validated_current_identity()
            .unwrap()
            .optional_features,
        1
    );
    assert_eq!(declaration.finding_count(), 1);
    let f = declaration.finding(0).unwrap();
    assert_eq!(f.kind(), FindingKind::PreservedOpaque);
    assert_eq!(f.subject(), Subject::OptionalFeature);
    assert_eq!(f.token_role(), Some(TokenRole::StringValue));
    assert_eq!(f.token_range(), Some(249..285));
    assert_eq!(f.declaration_ordinal(), Some(0));
    assert_eq!(f.block_row(), None);
    assert_eq!(
        declaration.resolve_name(0).unwrap(),
        "example.preview-declaration-only@1"
    );
    drop(declaration);
    assert_eq!(DECLARATION, declaration_before);
    pinned.unchanged(&session, &caret);
    let a = preview_import(UNKNOWN_MARK);
    let b = preview_import(DIFFERENT_TOKEN);
    assert_eq!(a.source_byte_length(), b.source_byte_length());
    assert_ne!(UNKNOWN_MARK, DIFFERENT_TOKEN);
    assert_source_bound_mark(&a, "qa-local-mark", 159..179, 0, 0);
    assert_source_bound_mark(&b, "qa-local-mork", 159..179, 0, 0);
    // Separate equal-length report cannot change the older report's exact
    // immutable source lookup; no runtime digest or arbitrary rebind claimed.
    assert_eq!(a.resolve_name(0).unwrap(), "qa-local-mark");
    assert_eq!(b.resolve_name(0).unwrap(), "qa-local-mork");
    drop(a);
    drop(b);
    let invalid = preview_import(MALFORMED_UTF8);
    assert_eq!(invalid.outcome(), PreviewOutcome::RejectedInvalid);
    assert_eq!(invalid.coverage(), Coverage::Partial);
    assert!(invalid.validated_current_identity().is_none());
    assert_eq!(invalid.finding_count(), 0);
    assert_eq!(
        invalid.resolve_name(0),
        Err(NameResolutionError::UnknownFinding)
    );
    let Some(DecodeError::Rejected(d)) = invalid.diagnostic() else {
        panic!("actual typed malformed scalar refusal")
    };
    assert_eq!(
        (d.class().id(), d.reason(), d.profile()),
        (
            "malformed-data",
            "invalid-scalar-encoding",
            "portable-format-v1"
        )
    );
    drop(invalid);
    pinned.unchanged(&session, &caret);
}
