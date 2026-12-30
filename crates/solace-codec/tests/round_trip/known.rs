//! Independent original reviewed known-model round-trip expectations.
//! Actual native integration witness; no browser or backup-durability claim.
use super::{ByteMismatch, compare_literal};
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::DecodeError,
    encode::{EncodeTarget, encode_snapshot},
};
use solace_core::{
    Revision,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    model::{BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    property_edits::PropertyChange,
    rich_text::{
        Mark::{self, Bold, Emphasis},
        MarkSpan, RichText,
    },
    transactions::{Operation, TransactionBatch, TransactionOutcome, TransactionSession},
};
use std::sync::Arc;
const NESTED_INPUT: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/round-trip-v1/known/nested-input.json");
const NESTED: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/round-trip-v1/known/nested-canonical.json");
const NESTED_EDITED: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/known/nested-edited-canonical.json"
);
const SPARSE_INPUT: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/round-trip-v1/known/sparse-input.json");
const SPARSE: &[u8] =
    include_bytes!("../../../../tests/fixtures/codec/round-trip-v1/known/sparse-canonical.json");
const SPARSE_EDITED: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/known/sparse-edited-canonical.json"
);
const ALTERED: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/known/nested-altered-oracle.json"
);
const VERSION: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json"
);
const REQUIRED: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/known/unsupported-required-input.json"
);
const TRANSIENT: &[u8] = include_bytes!(
    "../../../../tests/fixtures/codec/round-trip-v1/known/transient-field-input.json"
);
fn bid(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn typed_group(id: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|c| bid(c)).collect(),
        text: None,
    }
}
fn typed_text(
    id: &str,
    kind: &str,
    value: &str,
    level: Option<i64>,
    spans: &[(usize, usize, Mark)],
) -> SchemaBlockInput {
    let properties = level.map_or_else(Vec::new, |n| {
        vec![("level".into(), PropertyValue::Integer(n))]
    });
    let rich = RichText::try_new(
        value.into(),
        spans
            .iter()
            .map(|&(a, b, m)| MarkSpan::new(a, b, m))
            .collect(),
    )
    .unwrap();
    SchemaBlockInput {
        id: bid(id),
        block_type: kind.into(),
        properties,
        child_ids: vec![],
        text: Some(rich),
    }
}
fn admit_typed(
    document: &str,
    roots: &[&str],
    blocks: Vec<SchemaBlockInput>,
) -> Arc<SchemaBoundSnapshot> {
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new(document).unwrap(),
            Revision::initial(),
            roots.iter().map(|r| bid(r)).collect(),
            blocks,
        )
        .unwrap()
        .snapshot()
}
fn typed_nested() -> Arc<SchemaBoundSnapshot> {
    use Mark::{Bold, Emphasis};
    // Deliberately unrelated input row order, independently authored exact typed values.
    admit_typed(
        "qa-codec-roundtrip-nested",
        &["G2", "H1", "G1"],
        vec![
            typed_text("P1", "paragraph", "line\n\"\\end", None, &[]),
            typed_group("G1", &["P1"]),
            typed_text(
                "P2",
                "paragraph",
                "e\u{301} 👩\u{200d}💻",
                None,
                &[(4, 15, Emphasis), (4, 15, Bold), (0, 3, Emphasis)],
            ),
            typed_text(
                "H1",
                "heading",
                "Résumé",
                Some(2),
                &[(1, 3, Bold), (0, 1, Bold)],
            ),
            typed_group("G3", &["P2"]),
            typed_text(
                "P3",
                "paragraph",
                "A\u{200b}B",
                None,
                &[(4, 5, Emphasis), (0, 1, Bold)],
            ),
            typed_group("G2", &["P3", "G3"]),
        ],
    )
}
fn typed_sparse() -> Arc<SchemaBoundSnapshot> {
    use Mark::{Bold, Emphasis};
    admit_typed(
        "qa-codec-roundtrip-sparse",
        &["a", "A"],
        vec![
            typed_text("A", "heading", "", Some(6), &[]),
            typed_text(
                "a",
                "paragraph",
                "\r\n👨\u{200d}👩\u{200d}👧\u{200d}👦",
                None,
                &[(2, 27, Emphasis), (0, 2, Bold)],
            ),
        ],
    )
}

fn parent(s: &str) -> Parent {
    if s == "-" {
        Parent::Root
    } else {
        Parent::Block(bid(s))
    }
}
type Marks<'a> = &'a [(usize, usize, &'a [Mark])];
struct Row<'a> {
    id: &'a str,
    kind: BlockType,
    parent: &'a str,
    children: &'a [&'a str],
    text: Option<&'a str>,
    level: Option<u8>,
    marks: Marks<'a>,
}
fn group<'a>(id: &'a str, p: &'a str, children: &'a [&'a str]) -> Row<'a> {
    Row {
        id,
        kind: BlockType::Group,
        parent: p,
        children,
        text: None,
        level: None,
        marks: &[],
    }
}
fn para<'a>(id: &'a str, p: &'a str, t: &'a str, marks: Marks<'a>) -> Row<'a> {
    Row {
        id,
        kind: BlockType::Paragraph,
        parent: p,
        children: &[],
        text: Some(t),
        level: None,
        marks,
    }
}
fn heading<'a>(id: &'a str, p: &'a str, t: &'a str, level: u8, marks: Marks<'a>) -> Row<'a> {
    Row {
        id,
        kind: BlockType::Heading,
        parent: p,
        children: &[],
        text: Some(t),
        level: Some(level),
        marks,
    }
}
fn model(s: &SchemaBoundSnapshot, doc: &str, roots: &[&str], rows: &[Row<'_>]) {
    assert_eq!(s.model().document_id().as_str(), doc);
    assert_eq!(s.schema_identity().id(), "solace.review-core");
    assert_eq!(s.schema_identity().version(), 1);
    assert_eq!(s.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(
        s.root_child_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        roots
    );
    assert_eq!(s.blocks().len(), rows.len());
    for (b, r) in s.blocks().iter().zip(rows) {
        assert_eq!(b.id().as_str(), r.id);
        assert_eq!(b.block_type(), r.kind);
        assert_eq!(s.model().parent_of(b.id()).unwrap(), &parent(r.parent));
        assert_eq!(
            b.child_ids()
                .iter()
                .map(BlockId::as_str)
                .collect::<Vec<_>>(),
            r.children
        );
        assert_eq!(b.text(), r.text);
        assert_eq!(
            b.properties(),
            r.level
                .map_or(BlockProperties::Empty, |n| BlockProperties::Heading {
                    level: HeadingLevel::new(n).unwrap()
                })
        );
        if let Some(v) = b.rich_text() {
            let actual = v
                .runs()
                .iter()
                .map(|x| {
                    (
                        x.start_byte(),
                        x.end_byte(),
                        x.marks().iter().collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>();
            let expected = r
                .marks
                .iter()
                .map(|&(a, z, m)| (a, z, m.to_vec()))
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "literal mark runs {}", r.id)
        } else {
            assert!(r.text.is_none() && r.marks.is_empty());
        }
    }
}
fn decode(input: &[u8]) -> Arc<SchemaBoundSnapshot> {
    match decode_snapshot(input).unwrap() {
        DecodedEnvelope::Editable(d) => {
            assert_eq!(d.source_bytes(), input);
            let s = d.into_snapshot();
            assert_eq!(s.revision(), Revision::initial());
            s
        }
        DecodedEnvelope::InspectionOnly(_) => {
            panic!("known-only fixture must be actual editable validated model")
        }
    }
}
fn canonical(s: &SchemaBoundSnapshot, expected: &[u8]) -> Vec<u8> {
    let a = encode_snapshot(s, EncodeTarget::v1()).unwrap();
    let b = encode_snapshot(s, EncodeTarget::v1()).unwrap();
    assert_eq!(compare_literal(&a, expected), Ok(()));
    assert_eq!(compare_literal(&b, expected), Ok(()));
    a
}
fn changed(s: &mut TransactionSession, ops: Vec<Operation>) {
    let base = s.snapshot();
    let TransactionOutcome::Changed(t) = s
        .apply(TransactionBatch {
            context: s.context(),
            operations: ops,
        })
        .unwrap()
    else {
        panic!("actual accepted decoded edit")
    };
    assert_eq!(t.base_revision(), base.revision());
    assert_eq!(t.revision(), base.revision().checked_next().unwrap());
}
#[test]
fn actual_known_nested_decode_literal_and_edit() {
    let roots = ["G2", "H1", "G1"];
    let before = [
        group("G2", "-", &["P3", "G3"]),
        para(
            "P3",
            "G2",
            "A\u{200b}B",
            &[(0, 1, &[Bold]), (4, 5, &[Emphasis])],
        ),
        group("G3", "G2", &["P2"]),
        para(
            "P2",
            "G3",
            "e\u{301} 👩\u{200d}💻",
            &[(0, 3, &[Emphasis]), (4, 15, &[Bold, Emphasis])],
        ),
        heading("H1", "-", "Résumé", 2, &[(0, 3, &[Bold])]),
        group("G1", "-", &["P1"]),
        para("P1", "G1", "line\n\"\\end", &[]),
    ];
    let after = [
        group("G2", "-", &["P3", "P1", "G3"]),
        para(
            "P3",
            "G2",
            "A\u{200b}C",
            &[(0, 1, &[Bold]), (4, 5, &[Emphasis])],
        ),
        para("P1", "G2", "line\n\"\\end", &[]),
        group("G3", "G2", &["P2"]),
        para(
            "P2",
            "G3",
            "e\u{301} 👩\u{200d}💻",
            &[(0, 3, &[Emphasis]), (4, 15, &[Bold, Emphasis])],
        ),
        heading("H1", "-", "Résumé", 4, &[(0, 3, &[Bold])]),
        group("G1", "-", &[]),
    ];
    let typed = typed_nested();
    model(&typed, "qa-codec-roundtrip-nested", &roots, &before);
    let direct_bytes = canonical(&typed, NESTED);
    let initial_origins = [typed, decode(NESTED_INPUT), decode(&direct_bytes)];
    let mut origin_contexts = Vec::new();
    for b in initial_origins {
        model(&b, "qa-codec-roundtrip-nested", &roots, &before);
        let canonical_before = canonical(&b, NESTED);
        let mut session = TransactionSession::new(b.clone());
        let original_context = session.context();
        assert!(
            origin_contexts
                .iter()
                .all(|c| !original_context.same_lineage(c))
        );
        origin_contexts.push(original_context.clone());
        changed(
            &mut session,
            vec![
                Operation::ReplaceText {
                    target: bid("P3"),
                    start_byte: 4,
                    end_byte: 5,
                    text: "C".into(),
                },
                Operation::UpdateProperties {
                    target: bid("H1"),
                    patch: vec![PropertyChange::Set {
                        key: "level".into(),
                        value: PropertyValue::Integer(4),
                    }],
                },
                Operation::Move {
                    target: MoveTarget::Block(bid("P1")),
                    parent: parent("G2"),
                    index: 1,
                },
            ],
        );
        model(&b, "qa-codec-roundtrip-nested", &roots, &before);
        let edited = session.snapshot();
        model(&edited, "qa-codec-roundtrip-nested", &roots, &after);
        let edited_bytes = canonical(&edited, NESTED_EDITED);
        let reopened_snapshot = decode(&edited_bytes);
        model(
            &reopened_snapshot,
            "qa-codec-roundtrip-nested",
            &roots,
            &after,
        );
        let mut reopened = TransactionSession::new(reopened_snapshot.clone());
        assert!(!reopened.context().same_lineage(&original_context));
        changed(
            &mut reopened,
            vec![
                Operation::ReplaceText {
                    target: bid("P3"),
                    start_byte: 4,
                    end_byte: 5,
                    text: "B".into(),
                },
                Operation::UpdateProperties {
                    target: bid("H1"),
                    patch: vec![PropertyChange::Set {
                        key: "level".into(),
                        value: PropertyValue::Integer(2),
                    }],
                },
                Operation::Move {
                    target: MoveTarget::Block(bid("P1")),
                    parent: parent("G1"),
                    index: 0,
                },
            ],
        );
        model(
            &reopened.snapshot(),
            "qa-codec-roundtrip-nested",
            &roots,
            &before,
        );
        canonical(&reopened.snapshot(), NESTED);
        model(
            &reopened_snapshot,
            "qa-codec-roundtrip-nested",
            &roots,
            &after,
        );
        canonical(&reopened_snapshot, NESTED_EDITED);
        canonical(&b, NESTED);
        assert_eq!(canonical_before, NESTED);
        assert_eq!(edited_bytes, NESTED_EDITED);
    }
}
#[test]
fn actual_known_sparse_decode_case_sensitive_crlf_family_and_empty_bag() {
    let roots = ["a", "A"];
    let before = [
        para(
            "a",
            "-",
            "\r\n👨\u{200d}👩\u{200d}👧\u{200d}👦",
            &[(0, 2, &[Bold]), (2, 27, &[Emphasis])],
        ),
        heading("A", "-", "", 6, &[]),
    ];
    let after = [
        para(
            "a",
            "-",
            "\r\n👨\u{200d}👩\u{200d}👧\u{200d}👦",
            &[(0, 2, &[Bold]), (2, 27, &[Emphasis])],
        ),
        heading("A", "-", "x", 6, &[]),
    ];
    let typed = typed_sparse();
    model(&typed, "qa-codec-roundtrip-sparse", &roots, &before);
    let direct_bytes = canonical(&typed, SPARSE);
    let initial_origins = [typed, decode(SPARSE_INPUT), decode(&direct_bytes)];
    let mut origin_contexts = Vec::new();
    for b in initial_origins {
        model(&b, "qa-codec-roundtrip-sparse", &roots, &before);
        let canonical_before = canonical(&b, SPARSE);
        let mut session = TransactionSession::new(b.clone());
        let original_context = session.context();
        assert!(
            origin_contexts
                .iter()
                .all(|c| !original_context.same_lineage(c))
        );
        origin_contexts.push(original_context.clone());
        changed(
            &mut session,
            vec![Operation::ReplaceText {
                target: bid("A"),
                start_byte: 0,
                end_byte: 0,
                text: "x".into(),
            }],
        );
        model(&b, "qa-codec-roundtrip-sparse", &roots, &before);
        let edited = session.snapshot();
        model(&edited, "qa-codec-roundtrip-sparse", &roots, &after);
        let edited_bytes = canonical(&edited, SPARSE_EDITED);
        let reopened_snapshot = decode(&edited_bytes);
        model(
            &reopened_snapshot,
            "qa-codec-roundtrip-sparse",
            &roots,
            &after,
        );
        let mut reopened = TransactionSession::new(reopened_snapshot.clone());
        assert!(!reopened.context().same_lineage(&original_context));
        changed(
            &mut reopened,
            vec![Operation::ReplaceText {
                target: bid("A"),
                start_byte: 0,
                end_byte: 1,
                text: String::new(),
            }],
        );
        model(
            &reopened.snapshot(),
            "qa-codec-roundtrip-sparse",
            &roots,
            &before,
        );
        canonical(&reopened.snapshot(), SPARSE);
        model(
            &reopened_snapshot,
            "qa-codec-roundtrip-sparse",
            &roots,
            &after,
        );
        canonical(&reopened_snapshot, SPARSE_EDITED);
        canonical(&b, SPARSE);
        assert_eq!(canonical_before, SPARSE);
        assert_eq!(edited_bytes, SPARSE_EDITED);
    }
}
#[test]
fn independent_typed_version_required_transient_refusals() {
    for (b, why) in [
        (VERSION, "unsupported-format-version"),
        (REQUIRED, "unsupported-required-feature"),
        (TRANSIENT, "unsupported-format-field"),
    ] {
        let Err(DecodeError::Rejected(d)) = decode_snapshot(b) else {
            panic!("must refuse {why}")
        };
        assert_eq!(d.class().id(), "schema-mismatch");
        assert_eq!(d.reason(), why);
        assert_eq!(d.profile(), "portable-format-v1");
        assert_eq!(d.limit(), None);
    }
}
#[test]
fn actual_correct_and_deliberately_altered_valid_goldens_are_distinct() {
    let s = decode(NESTED_INPUT);
    let actual = canonical(&s, NESTED);
    assert_eq!(actual.len(), ALTERED.len());
    let diff = actual.iter().zip(ALTERED).filter(|(a, b)| a != b).count();
    assert_eq!(diff, 1);
    assert_eq!(compare_literal(&actual, NESTED), Ok(()));
    assert_eq!(
        compare_literal(&actual, ALTERED),
        Err(ByteMismatch {
            offset: 247,
            actual: Some(b'B'),
            expected: Some(b'C'),
        })
    );
    let altered = decode(ALTERED);
    assert_eq!(
        s.model().lookup(&bid("P3")).unwrap().text(),
        Some("A\u{200b}B")
    );
    assert_eq!(
        altered.model().lookup(&bid("P3")).unwrap().text(),
        Some("A\u{200b}C")
    );
    canonical(&altered, ALTERED);
}
