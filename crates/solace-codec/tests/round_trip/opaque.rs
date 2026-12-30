//! Independent original guarded-opaque round-trip expectations.
//! Actual native guarded carrier witness; no browser or persistence claim.
use super::{ByteMismatch, compare_literal};
use solace_codec::{
    decode::{DecodedEnvelope, OpaqueAssociation, decode_snapshot},
    decode_error::DecodeError,
    opaque_extensions::OpaqueEditableSession,
};
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{CORE_VALIDATION_PROFILE, PropertyValue},
    block_store::Parent,
    guarded_session::GuardedSnapshotView,
    model::{BlockId, BlockProperties, BlockType, HeadingLevel},
    property_edits::PropertyChange,
    rich_text::Mark::{self, Bold, Emphasis},
    transactions::{Operation, TransactionBatch, TransactionOutcome},
};
use std::sync::Arc;
const INPUT: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-noncanonical-input.json"
);
const CANON: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-canonical-expected.json"
);
const EDITED: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-edited-canonical-expected.json"
);
const REOPENED_DELETE: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-reopened-delete-oracle.json"
);
const ALTERED: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/opaque/opaque-nested-altered-valid-oracle.json"
);
const UNDECLARED: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/opaque/opaque-undeclared-negative-input.json"
);
const DOC_VALUE: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-document-value-expected.json"
);
const BLOCK_VALUE: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/import-preview-v1/qa-independent/opaque-block-p1-value-expected.json"
);

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn open(input: &[u8]) -> OpaqueEditableSession<'_> {
    let DecodedEnvelope::InspectionOnly(value) = decode_snapshot(input).unwrap() else {
        panic!("opaque data must require guarded carrier, not bare editable model");
    };
    assert_eq!(value.source_bytes(), input);
    OpaqueEditableSession::from_inspection(value).unwrap()
}
fn assert_sidecars(s: &OpaqueEditableSession<'_>) {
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
    let document = entries
        .iter()
        .find(|e| matches!(e.association(), OpaqueAssociation::Document))
        .unwrap();
    let block = entries
        .iter()
        .find(|e| matches!(e.association(),OpaqueAssociation::Block(b) if b.as_str()=="P1"))
        .unwrap();
    assert_eq!(document.feature_token(), "example.meta-note@1");
    assert_eq!(block.feature_token(), "example.geometry-note@2");
    assert_eq!(document.canonical_value_bytes(), DOC_VALUE);
    assert_eq!(block.canonical_value_bytes(), BLOCK_VALUE);
}
fn marks(view: &GuardedSnapshotView, id_: &str, want: &[(usize, usize, &[Mark])]) {
    let b = view.model().lookup(&id(id_)).unwrap();
    let actual = b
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
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        want.iter()
            .map(|(a, b, m)| (*a, *b, m.to_vec()))
            .collect::<Vec<_>>()
    );
}
fn assert_semantics(view: &GuardedSnapshotView, edited: bool, append: bool) {
    assert_eq!(
        view.model().document_id().as_str(),
        "qa-codec-roundtrip-nested"
    );
    assert_eq!(view.schema_identity().id(), "solace.review-core");
    assert_eq!(view.schema_identity().version(), 1);
    assert_eq!(view.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(
        view.root_child_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        ["G2", "H1", "G1"]
    );
    let order = view
        .blocks()
        .iter()
        .map(|b| b.id().as_str())
        .collect::<Vec<_>>();
    if edited {
        assert_eq!(order, ["G2", "P3", "P1", "G3", "P2", "H1", "G1"]);
    } else {
        assert_eq!(order, ["G2", "P3", "G3", "P2", "H1", "G1", "P1"]);
    }
    for b in view.blocks() {
        let children = b
            .child_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>();
        let parent = view.model().parent_of(b.id()).unwrap();
        match b.id().as_str() {
            "G2" => {
                assert_eq!(b.block_type(), BlockType::Group);
                assert_eq!(b.properties(), BlockProperties::Empty);
                assert_eq!(parent, &Parent::Root);
                assert!(b.rich_text().is_none());
                if edited {
                    assert_eq!(children, ["P3", "P1", "G3"]);
                } else {
                    assert_eq!(children, ["P3", "G3"]);
                }
            }
            "G1" => {
                assert_eq!(b.block_type(), BlockType::Group);
                assert_eq!(b.properties(), BlockProperties::Empty);
                assert_eq!(parent, &Parent::Root);
                assert!(b.rich_text().is_none());
                if edited {
                    assert!(children.is_empty())
                } else {
                    assert_eq!(children, ["P1"])
                }
            }
            "G3" => {
                assert_eq!(b.block_type(), BlockType::Group);
                assert_eq!(b.properties(), BlockProperties::Empty);
                assert_eq!(parent, &Parent::Block(id("G2")));
                assert_eq!(children, ["P2"]);
                assert!(b.rich_text().is_none());
            }
            "P1" => {
                assert_eq!(b.block_type(), BlockType::Paragraph);
                assert_eq!(b.properties(), BlockProperties::Empty);
                assert!(children.is_empty());
                assert_eq!(parent, &Parent::Block(id(if edited { "G2" } else { "G1" })));
                assert_eq!(
                    b.text(),
                    Some(if append {
                        "line\n\"\\end!"
                    } else {
                        "line\n\"\\end"
                    })
                );
                marks(view, "P1", &[]);
            }
            "P2" => {
                assert_eq!(b.block_type(), BlockType::Paragraph);
                assert_eq!(b.properties(), BlockProperties::Empty);
                assert!(children.is_empty());
                assert_eq!(parent, &Parent::Block(id("G3")));
                assert_eq!(b.text(), Some("e\u{301} 👩‍💻"));
                marks(
                    view,
                    "P2",
                    &[(0, 3, &[Emphasis]), (4, 15, &[Bold, Emphasis])],
                );
            }
            "P3" => {
                assert_eq!(b.block_type(), BlockType::Paragraph);
                assert_eq!(b.properties(), BlockProperties::Empty);
                assert!(children.is_empty());
                assert_eq!(parent, &Parent::Block(id("G2")));
                assert_eq!(
                    b.text(),
                    Some(if edited { "A\u{200b}C" } else { "A\u{200b}B" })
                );
                marks(view, "P3", &[(0, 1, &[Bold]), (4, 5, &[Emphasis])]);
            }
            "H1" => {
                assert_eq!(b.block_type(), BlockType::Heading);
                assert!(children.is_empty());
                assert_eq!(parent, &Parent::Root);
                assert_eq!(
                    b.properties(),
                    BlockProperties::Heading {
                        level: HeadingLevel::new(if edited { 4 } else { 2 }).unwrap()
                    }
                );
                assert_eq!(b.text(), Some("Résumé"));
                marks(view, "H1", &[(0, 3, &[Bold])]);
            }
            _ => panic!("unknown literal row"),
        }
    }
}
fn changed(s: &mut OpaqueEditableSession<'_>, operations: Vec<Operation>) {
    let current = s.context();
    let count = operations.len();
    let TransactionOutcome::Changed(t) = s
        .apply(TransactionBatch {
            context: current.clone(),
            operations,
        })
        .unwrap()
    else {
        panic!("actual guarded accepted edit")
    };
    assert_eq!(t.base_revision(), current.base_revision);
    assert_eq!(t.revision(), current.base_revision.checked_next().unwrap());
    assert_eq!(t.effects().len(), count);
    assert!(s.context().same_lineage(&current));
    assert_eq!(s.view().revision(), t.revision());
    assert!(Arc::ptr_eq(
        s.history_handoffs().entries().back().unwrap(),
        &t
    ));
    assert!(Arc::ptr_eq(
        s.outbound_handoffs().entries().back().unwrap(),
        &t
    ));
}
fn edit(target: &str, start: i64, end: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte: start,
        end_byte: end,
        text: text.into(),
    }
}

#[test]
fn actual_opaque_nested_canonical_round_trip_and_reopened_known_edit() {
    let mut s = open(INPUT);
    assert_eq!(s.view().revision(), Revision::initial());
    assert_eq!(s.encode().unwrap(), CANON);
    assert_eq!(s.encode().unwrap(), CANON);
    assert_semantics(&s.view(), false, false);
    assert_sidecars(&s);
    let old = s.view();
    let canonical_before = s.encode().unwrap();
    let mut canonical_reopened = open(&canonical_before);
    assert_eq!(canonical_reopened.encode().unwrap(), CANON);
    assert!(!s.context().same_lineage(&canonical_reopened.context()));
    assert_sidecars(&canonical_reopened);
    // Both original and canonical-reopened actual guarded carriers execute
    // the same known command trace, including movement/edit of protected P1.
    for authority in [&mut s, &mut canonical_reopened] {
        changed(
            authority,
            vec![
                edit("P3", 4, 5, "C"),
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
                edit("P1", 10, 10, "!"),
            ],
        );
        assert_semantics(&authority.view(), true, true);
        assert_sidecars(authority);
        assert_eq!(authority.encode().unwrap(), EDITED);
    }
    assert_eq!(s.source_bytes(), INPUT);
    assert_eq!(canonical_reopened.source_bytes(), CANON);
    assert_semantics(&old, false, false);
    assert_eq!(old.revision(), Revision::initial());
    let handoff = s.history_handoffs().entries().back().unwrap().clone();
    let outbound = s.outbound_handoffs().entries().back().unwrap().clone();
    let summary = s.history_summary();
    let ctx = s.context();
    let Err(refusal) = s.apply(TransactionBatch {
        context: ctx.clone(),
        operations: vec![
            edit("P3", 4, 5, "D"),
            Operation::Delete {
                target: DeletionTarget::Block(id("G2")),
            },
        ],
    }) else {
        panic!("late protected ancestor delete must hold")
    };
    assert_eq!(
        (
            refusal.class(),
            refusal.reason(),
            refusal.profile(),
            refusal.operation_index()
        ),
        (
            Some("schema-mismatch"),
            Some("opaque-extension-preservation-required"),
            Some("portable-format-v1"),
            Some(1)
        )
    );
    assert_eq!(s.context().base_revision, ctx.base_revision);
    assert_eq!(s.history_summary(), summary);
    assert!(Arc::ptr_eq(
        s.history_handoffs().entries().back().unwrap(),
        &handoff
    ));
    assert!(Arc::ptr_eq(
        s.outbound_handoffs().entries().back().unwrap(),
        &outbound
    ));
    assert_eq!(s.encode().unwrap(), EDITED);
    assert_sidecars(&s);
    assert_eq!(s.source_bytes(), INPUT);
    let actual = s.encode().unwrap();
    let mut reopened = open(&actual);
    assert_eq!(reopened.view().revision(), Revision::initial());
    assert!(!reopened.context().same_lineage(&ctx));
    changed(&mut reopened, vec![edit("P1", 10, 11, "")]);
    assert_semantics(&reopened.view(), true, false);
    assert_sidecars(&reopened);
    let removed_bytes = reopened.encode().unwrap();
    assert_eq!(compare_literal(&removed_bytes, REOPENED_DELETE), Ok(()));
    let removed_view = reopened.view();
    let removed_context = reopened.context();
    // O2 is also a declared model, not merely an intermediate export.
    // Re-open its exact bytes in a fresh guarded authority and edit it.
    let mut removed_reopened = open(&removed_bytes);
    assert_eq!(removed_reopened.view().revision(), Revision::initial());
    assert!(!removed_reopened.context().same_lineage(&removed_context));
    assert!(!removed_reopened.context().same_lineage(&ctx));
    assert_semantics(&removed_reopened.view(), true, false);
    assert_sidecars(&removed_reopened);
    assert_eq!(removed_reopened.encode().unwrap(), REOPENED_DELETE);
    let old_removed = removed_reopened.view();
    changed(&mut removed_reopened, vec![edit("P1", 10, 10, "!")]);
    assert_semantics(&removed_reopened.view(), true, true);
    assert_sidecars(&removed_reopened);
    assert_eq!(removed_reopened.encode().unwrap(), EDITED);
    assert_eq!(removed_reopened.source_bytes(), REOPENED_DELETE);
    assert_semantics(&old_removed, true, false);
    assert_eq!(old_removed.revision(), Revision::initial());
    assert_eq!(removed_bytes, REOPENED_DELETE);
    changed(&mut reopened, vec![edit("P1", 10, 10, "!")]);
    assert_semantics(&removed_view, true, false);
    assert_semantics(&reopened.view(), true, true);
    assert_sidecars(&reopened);
    assert_eq!(reopened.encode().unwrap(), EDITED);
    assert_eq!(reopened.source_bytes(), EDITED);
}

#[test]
fn independently_altered_valid_sidecar_and_undeclared_refusal() {
    let base = open(EDITED);
    let altered = open(ALTERED);
    assert_semantics(&base.view(), true, true);
    assert_semantics(&altered.view(), true, true);
    let actual = base.encode().unwrap();
    let altered_bytes = altered.encode().unwrap();
    assert_eq!(compare_literal(&actual, EDITED), Ok(()));
    assert_eq!(compare_literal(&altered_bytes, ALTERED), Ok(()));
    assert_eq!(actual.len(), altered_bytes.len());
    assert_eq!(
        actual
            .iter()
            .zip(&altered_bytes)
            .filter(|(a, b)| a != b)
            .count(),
        1
    );
    assert_eq!(
        compare_literal(&actual, ALTERED),
        Err(ByteMismatch {
            offset: 390,
            actual: Some(b'1'),
            expected: Some(b'2'),
        })
    );
    assert_sidecars(&base);
    let opaque = altered
        .opaque_entries()
        .find(|x| matches!(x.association(),OpaqueAssociation::Block(b) if b.as_str()=="P1"))
        .unwrap();
    assert_eq!(opaque.feature_token(), "example.geometry-note@2");
    assert_ne!(opaque.canonical_value_bytes(), BLOCK_VALUE);
    let Err(DecodeError::Rejected(reason)) = decode_snapshot(UNDECLARED) else {
        panic!("undeclared sidecar token must refuse")
    };
    assert_eq!(
        (reason.class().id(), reason.reason(), reason.profile()),
        (
            "malformed-data",
            "invalid-field-shape",
            "portable-format-v1"
        )
    );
    assert_eq!(reason.limit(), None);
}
