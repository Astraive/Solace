use Mark::{Bold, Emphasis};
use solace_core::{
    block_split::{SplitError, split_rich_text},
    rich_text::{Mark, MarkSpan, RichText},
    text_offsets::OffsetError,
};

const MIXED: &str = "Ae\u{301}👩‍💻אבZ";

fn rich(text: &str, spans: &[(usize, usize, Mark)]) -> RichText {
    RichText::try_new(
        text.into(),
        spans
            .iter()
            .map(|&(a, b, m)| MarkSpan::new(a, b, m))
            .collect(),
    )
    .unwrap()
}

fn runs(text: &RichText) -> Vec<(usize, usize, Vec<Mark>)> {
    text.runs()
        .iter()
        .map(|r| (r.start_byte(), r.end_byte(), r.marks().iter().collect()))
        .collect()
}

fn mixed() -> RichText {
    rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)])
}

#[test]
fn split_multilingual_fixture_clips_both_overlapping_marks() {
    let original = mixed();
    let (first, second) = split_rich_text(&original, 15).unwrap();
    assert_eq!(first.text(), "Ae\u{301}👩‍💻");
    assert_eq!(second.text(), "אבZ");
    assert_eq!(first.text().len(), 15);
    assert_eq!(second.text().len(), 5);
    assert_eq!(
        runs(&first),
        vec![(1, 4, vec![Bold]), (4, 15, vec![Bold, Emphasis])]
    );
    assert_eq!(
        runs(&second),
        vec![(0, 2, vec![Bold, Emphasis]), (2, 4, vec![Emphasis])]
    );
    assert_eq!([first.text(), second.text()].concat(), MIXED);
    assert_eq!(original, mixed());
}

#[test]
fn split_at_zero_end_and_empty_source_preserves_exact_separate_values() {
    let original = mixed();
    let (a, b) = split_rich_text(&original, 0).unwrap();
    assert_eq!(a, rich("", &[]));
    assert_eq!(b, original);
    let (a, b) = split_rich_text(&original, 20).unwrap();
    assert_eq!(a, original);
    assert_eq!(b, rich("", &[]));
    let empty = rich("", &[]);
    let (a, b) = split_rich_text(&empty, 0).unwrap();
    assert_eq!(a, empty);
    assert_eq!(b, empty);
}

#[test]
fn reject_invalid_utf8_offsets_not_rounding_to_nearby_boundary() {
    let original = mixed();
    for (offset, error) in [
        (-1, OffsetError::OffsetOutsideText),
        (21, OffsetError::OffsetOutsideText),
        (3, OffsetError::NotScalarBoundary),
        (2, OffsetError::NotGraphemeBoundary),
        (8, OffsetError::NotGraphemeBoundary),
        (i64::MAX, OffsetError::OffsetOverflow),
    ] {
        assert_eq!(
            split_rich_text(&original, offset),
            Err(SplitError::Offset(error))
        );
        assert_eq!(original, mixed());
    }
}

#[test]
fn every_valid_mixed_boundary_preserves_exact_pointwise_marks_and_scalars() {
    // The independent byte coverage oracle never calls RichText's mark
    // normalization or split implementation to predict expected contents.
    let original = mixed();
    let expected = |pos: usize| ((1..17).contains(&pos), (4..19).contains(&pos));
    for split in [0usize, 1, 4, 15, 17, 19, 20] {
        let (first, second) = split_rich_text(&original, split as i64).unwrap();
        assert_eq!(first.text(), &MIXED[..split]);
        assert_eq!(second.text(), &MIXED[split..]);
        for (start, part) in [(0usize, &first), (split, &second)] {
            for pos in 0..part.text().len() {
                let marks = part
                    .runs()
                    .iter()
                    .find(|r| r.start_byte() <= pos && pos < r.end_byte())
                    .map(|r| r.marks());
                assert_eq!(
                    (
                        marks.is_some_and(|set| set.contains(Bold)),
                        marks.is_some_and(|set| set.contains(Emphasis))
                    ),
                    expected(start + pos)
                );
            }
        }
    }
}

#[test]
fn other_complex_cluster_boundaries_keep_exact_runs() {
    let source = rich(
        "X\r\n🇦🇧👩‍💻Y",
        &[(0, 3, Bold), (3, 11, Emphasis), (11, 22, Bold)],
    );
    for cut in [0, 1, 3, 11, 22, 23] {
        let (a, b) = split_rich_text(&source, cut).unwrap();
        assert_eq!([a.text(), b.text()].concat(), source.text());
        for r in a.runs().iter().chain(b.runs()) {
            assert!(r.start_byte() < r.end_byte());
        }
    }
    for invalid in [2, 7, 15, 18] {
        assert_eq!(
            split_rich_text(&source, invalid),
            Err(SplitError::Offset(OffsetError::NotGraphemeBoundary))
        );
    }
}

#[test]
fn split_maximum_byte_block_is_exact_without_recounting_text_as_insert() {
    let source = "é".repeat(524_288);
    let original = rich(&source, &[]);
    let (a, b) = split_rich_text(&original, 524_288).unwrap();
    assert_eq!(a.text().len(), 524_288);
    assert_eq!(b.text().len(), 524_288);
    assert_eq!([a.text(), b.text()].concat(), source);
}

use solace_core::{
    Revision,
    block_insertion::StructuralStage,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundDocument,
        SchemaDefinition, SchemaRegistry,
    },
    block_store::{LookupError, Parent, StoreError},
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel, ModelError},
};
use std::sync::Arc;

fn bid(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}

fn group(id: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|id| bid(id)).collect(),
        text: None,
    }
}

fn paragraph(id: BlockId, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id,
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(text),
    }
}

fn admitted(roots: Vec<BlockId>, blocks: Vec<SchemaBlockInput>) -> SchemaBoundDocument {
    let def = SchemaDefinition::review_core();
    let identity = def.identity.clone();
    let schema = SchemaRegistry::new(vec![def])
        .unwrap()
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap();
    let revision = (0..7).fold(Revision::initial(), |r, _| r.checked_next().unwrap());
    schema
        .admit_document(DocumentId::new("doc-a").unwrap(), revision, roots, blocks)
        .unwrap()
}

fn reference_tree() -> SchemaBoundDocument {
    admitted(
        vec![bid("G"), bid("G2"), bid("root")],
        vec![
            paragraph(bid("P2"), rich("after", &[(0, 5, Emphasis)])),
            group("G2", &["P9"]),
            SchemaBlockInput {
                id: bid("H1"),
                block_type: "heading".into(),
                properties: vec![("level".into(), PropertyValue::Integer(2))],
                child_ids: vec![],
                text: Some(mixed()),
            },
            paragraph(bid("P0"), rich("before", &[(0, 6, Bold)])),
            group("G", &["P0", "H1", "P2"]),
            paragraph(bid("P9"), rich("unrelated", &[])),
            paragraph(bid("root"), rich("real root-named block", &[])),
        ],
    )
}

fn parent(id: &str) -> Parent {
    Parent::Block(bid(id))
}

fn counts(stage: &StructuralStage) -> (usize, usize, usize) {
    (
        stage.live_block_count(),
        stage.total_text_bytes(),
        stage.total_property_bytes(),
    )
}

fn walk(stage: &StructuralStage) -> Vec<BlockId> {
    stage
        .ordered_walk()
        .unwrap()
        .iter()
        .map(|b| b.id().clone())
        .collect()
}

#[derive(Debug, Eq, PartialEq)]
struct Observation {
    id: BlockId,
    parent: Parent,
    kind: BlockType,
    properties: BlockProperties,
    children: Vec<BlockId>,
    rich_text: Option<RichText>,
}

fn state(stage: &StructuralStage) -> Vec<Observation> {
    stage
        .ordered_walk()
        .unwrap()
        .into_iter()
        .map(|block| Observation {
            id: block.id().clone(),
            parent: stage.parent_of(block.id()).unwrap().clone(),
            kind: block.block_type(),
            properties: block.properties(),
            children: block.child_ids().to_vec(),
            rich_text: block.rich_text().cloned(),
        })
        .collect()
}

#[test]
fn split_stage_preserves_all_ids_properties_marks_and_immediate_sibling_order() {
    let doc = reference_tree();
    let base = doc.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let before = counts(&stage);
    // A prior staged insertion shifts H1's immediate index. Split must read
    // the current parent list, not a row/index in the original snapshot.
    stage
        .insert(
            parent("G"),
            0,
            Block::paragraph(bid("new-before"), "".into()),
        )
        .unwrap();
    let updated_before = counts(&stage);
    assert_eq!(updated_before, (before.0 + 1, before.1, before.2 + 1));
    let outcome = stage
        .split_text_block(&bid("H1"), 15, bid("H2"), BlockType::Heading)
        .unwrap();
    assert_eq!(outcome.first_id(), &bid("H1"));
    assert_eq!(outcome.second_id(), &bid("H2"));
    assert_eq!(outcome.parent(), &parent("G"));
    assert_eq!(outcome.second_index(), 3);
    assert_eq!(outcome.split_byte(), 15);
    assert_eq!(
        stage.ordered_children(&parent("G")).unwrap(),
        &[
            bid("new-before"),
            bid("P0"),
            bid("H1"),
            bid("H2"),
            bid("P2")
        ]
    );
    assert_eq!(
        walk(&stage),
        [
            "G",
            "new-before",
            "P0",
            "H1",
            "H2",
            "P2",
            "G2",
            "P9",
            "root"
        ]
        .map(bid)
    );
    let first = stage.lookup(&bid("H1")).unwrap();
    let second = stage.lookup(&bid("H2")).unwrap();
    assert_eq!(first.text(), Some("Ae\u{301}👩‍💻"));
    assert_eq!(second.text(), Some("אבZ"));
    for b in [first, second] {
        assert_eq!(b.block_type(), BlockType::Heading);
        assert_eq!(
            b.properties(),
            BlockProperties::Heading {
                level: HeadingLevel::new(2).unwrap()
            }
        );
        assert!(b.child_ids().is_empty());
        assert_eq!(stage.parent_of(b.id()).unwrap(), &parent("G"));
    }
    assert_eq!(
        runs(first.rich_text().unwrap()),
        vec![(1, 4, vec![Bold]), (4, 15, vec![Bold, Emphasis])]
    );
    assert_eq!(
        runs(second.rich_text().unwrap()),
        vec![(0, 2, vec![Bold, Emphasis]), (2, 4, vec![Emphasis])]
    );
    for name in ["P0", "P2", "P9", "root"] {
        assert_eq!(
            stage.lookup(&bid(name)).unwrap().rich_text(),
            base.model().lookup(&bid(name)).unwrap().rich_text()
        );
    }
    assert_eq!(stage.root_child_ids(), base.root_child_ids());
    assert_eq!(
        counts(&stage),
        (
            updated_before.0 + 1,
            updated_before.1,
            updated_before.2 + 16
        )
    );
    assert_eq!(stage.base_revision(), base.revision());
    assert_eq!(stage.document_id(), base.model().document_id());
    assert!(Arc::ptr_eq(&base, &doc.snapshot()));
    assert_eq!(
        base.model().lookup(&bid("H1")).unwrap().rich_text(),
        Some(&mixed())
    );
    assert!(matches!(
        base.model().lookup(&bid("H2")),
        Err(LookupError::UnknownBlock)
    ));
}

#[test]
fn split_at_root_edges_ordinary_root_named_block_is_not_virtual_sentinel() {
    let doc = reference_tree();
    let base = doc.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let before = counts(&stage);
    let first = stage
        .split_text_block(&bid("root"), 0, bid("tail"), BlockType::Paragraph)
        .unwrap();
    assert_eq!(first.parent(), &Parent::Root);
    assert_eq!(
        stage.root_child_ids(),
        &[bid("G"), bid("G2"), bid("root"), bid("tail")]
    );
    assert_eq!(stage.lookup(&bid("root")).unwrap().text(), Some(""));
    assert_eq!(
        stage.lookup(&bid("tail")).unwrap().text(),
        Some("real root-named block")
    );
    let length = stage.lookup(&bid("tail")).unwrap().text().unwrap().len() as i64;
    stage
        .split_text_block(&bid("tail"), length, bid("empty"), BlockType::Paragraph)
        .unwrap();
    assert_eq!(
        stage.root_child_ids(),
        &[bid("G"), bid("G2"), bid("root"), bid("tail"), bid("empty")]
    );
    assert_eq!(stage.lookup(&bid("empty")).unwrap().text(), Some(""));
    assert_eq!(counts(&stage), (before.0 + 2, before.1, before.2 + 2));
    assert!(Arc::ptr_eq(&base, &doc.snapshot()));
}

#[test]
fn invalid_target_duplicate_new_id_boundary_or_sibling_kind_leaves_exact_stage_untouched() {
    let doc = reference_tree();
    let base = doc.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let before = state(&stage);
    let before_counts = counts(&stage);
    let before_roots = stage.root_child_ids().to_vec();
    for (target, offset, new_id, kind, error) in [
        (
            "H1",
            3,
            "fresh",
            BlockType::Heading,
            SplitError::Offset(OffsetError::NotScalarBoundary),
        ),
        (
            "H1",
            2,
            "fresh",
            BlockType::Heading,
            SplitError::Offset(OffsetError::NotGraphemeBoundary),
        ),
        (
            "H1",
            8,
            "fresh",
            BlockType::Heading,
            SplitError::Offset(OffsetError::NotGraphemeBoundary),
        ),
        (
            "H1",
            -1,
            "fresh",
            BlockType::Heading,
            SplitError::Offset(OffsetError::OffsetOutsideText),
        ),
        (
            "H1",
            21,
            "fresh",
            BlockType::Heading,
            SplitError::Offset(OffsetError::OffsetOutsideText),
        ),
        (
            "H1",
            i64::MAX,
            "fresh",
            BlockType::Heading,
            SplitError::Offset(OffsetError::OffsetOverflow),
        ),
        (
            "H1",
            15,
            "P2",
            BlockType::Heading,
            SplitError::Store(StoreError::DuplicateBlockId),
        ),
        (
            "H1",
            15,
            "H1",
            BlockType::Heading,
            SplitError::Store(StoreError::DuplicateBlockId),
        ),
        (
            "H1",
            15,
            "fresh",
            BlockType::Paragraph,
            SplitError::IncompatibleSiblingType,
        ),
        (
            "H1",
            15,
            "fresh",
            BlockType::Group,
            SplitError::IncompatibleSiblingType,
        ),
        ("G", 0, "fresh", BlockType::Group, SplitError::NonTextTarget),
        (
            "no-such-block",
            0,
            "fresh",
            BlockType::Paragraph,
            SplitError::Store(StoreError::Lookup(LookupError::UnknownBlock)),
        ),
    ] {
        assert_eq!(
            stage
                .split_text_block(&bid(target), offset, bid(new_id), kind)
                .err(),
            Some(error)
        );
        assert_eq!(state(&stage), before);
        assert_eq!(counts(&stage), before_counts);
        assert_eq!(stage.root_child_ids(), before_roots.as_slice());
        assert!(matches!(
            stage.lookup(&bid("fresh")),
            Err(LookupError::UnknownBlock)
        ));
        assert!(Arc::ptr_eq(&base, &doc.snapshot()));
    }
}

#[test]
fn split_live_count_exact_max_and_next_refusal_are_atomic() {
    const MAX: usize = 100_000;
    let ids: Vec<_> = (0..MAX - 1).map(|i| bid(&format!("p-{i}"))).collect();
    let raw = ids
        .iter()
        .map(|id| paragraph(id.clone(), rich("a", &[])))
        .collect();
    let doc = admitted(ids.clone(), raw);
    let base = doc.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    stage
        .split_text_block(&ids[0], 0, bid("fresh"), BlockType::Paragraph)
        .unwrap();
    assert_eq!(stage.live_block_count(), MAX);
    assert_eq!(stage.total_text_bytes(), MAX - 1);
    assert_eq!(stage.total_property_bytes(), MAX);
    assert_eq!(
        &stage.root_child_ids()[..3],
        &[ids[0].clone(), bid("fresh"), ids[1].clone()]
    );
    assert_eq!(stage.lookup(&ids[0]).unwrap().text(), Some(""));
    assert_eq!(stage.lookup(&bid("fresh")).unwrap().text(), Some("a"));
    let roots = stage.root_child_ids().to_vec();
    assert_eq!(
        stage
            .split_text_block(&ids[1], 0, bid("over"), BlockType::Paragraph)
            .err(),
        Some(SplitError::Model(ModelError::BlockCountExceeded))
    );
    assert_eq!(stage.root_child_ids(), roots.as_slice());
    assert_eq!(stage.lookup(&ids[1]).unwrap().text(), Some("a"));
    assert!(matches!(
        stage.lookup(&bid("over")),
        Err(LookupError::UnknownBlock)
    ));
    assert_eq!(counts(&stage), (MAX, MAX - 1, MAX));
    assert!(Arc::ptr_eq(&base, &doc.snapshot()));
    assert_eq!(base.blocks().len(), MAX - 1);
}

#[test]
fn split_at_full_document_text_budget_does_not_charge_duplicate_text() {
    const BLOCK: usize = 1_048_576;
    const TOTAL: usize = 67_108_864;
    let ids: Vec<_> = (0..64).map(|i| bid(&format!("max-{i}"))).collect();
    let raw = ids
        .iter()
        .map(|id| {
            paragraph(
                id.clone(),
                RichText::try_new("x".repeat(BLOCK), vec![]).unwrap(),
            )
        })
        .collect();
    let doc = admitted(ids.clone(), raw);
    let base = doc.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    assert_eq!(stage.total_text_bytes(), TOTAL);
    stage
        .split_text_block(&ids[0], 524_288, bid("split-tail"), BlockType::Paragraph)
        .unwrap();
    assert_eq!(counts(&stage), (65, TOTAL, 65));
    assert_eq!(
        stage.lookup(&ids[0]).unwrap().text().unwrap().len(),
        524_288
    );
    assert_eq!(
        stage
            .lookup(&bid("split-tail"))
            .unwrap()
            .text()
            .unwrap()
            .len(),
        524_288
    );
    assert_eq!(stage.lookup(&ids[1]).unwrap().text().unwrap().len(), BLOCK);
    assert_eq!(
        base.model().lookup(&ids[0]).unwrap().text().unwrap().len(),
        BLOCK
    );
    assert!(Arc::ptr_eq(&base, &doc.snapshot()));
}

#[test]
fn split_refuses_reuse_of_retired_subtree_ids_without_partial_mutation() {
    use solace_core::block_deletion::DeletionTarget;
    let doc = reference_tree();
    let base = doc.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    stage
        .delete_subtree(DeletionTarget::Block(bid("G2")))
        .unwrap();
    let before = state(&stage);
    let before_counts = counts(&stage);
    let root_ids = stage.root_child_ids().to_vec();
    for retired in ["G2", "P9"] {
        assert_eq!(
            stage
                .split_text_block(&bid("H1"), 15, bid(retired), BlockType::Heading)
                .err(),
            Some(SplitError::Store(StoreError::DuplicateBlockId))
        );
        assert_eq!(state(&stage), before);
        assert_eq!(counts(&stage), before_counts);
        assert_eq!(stage.root_child_ids(), root_ids.as_slice());
        assert!(matches!(
            stage.lookup(&bid(retired)),
            Err(LookupError::UnknownBlock)
        ));
        assert!(Arc::ptr_eq(&base, &doc.snapshot()));
    }
    // A genuinely unseen ID works on the same post-deletion stage; guards did
    // not reserve a fresh identity or partially replace the original heading.
    stage
        .split_text_block(&bid("H1"), 15, bid("H2"), BlockType::Heading)
        .unwrap();
    assert_eq!(
        stage.lookup(&bid("H1")).unwrap().text(),
        Some("Ae\u{301}👩‍💻")
    );
    assert_eq!(stage.lookup(&bid("H2")).unwrap().text(), Some("אבZ"));
}

#[test]
fn split_retired_target_refuses_with_deleted_identity_reason() {
    use solace_core::block_deletion::DeletionTarget;
    let doc = reference_tree();
    let base = doc.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    stage
        .delete_subtree(DeletionTarget::Block(bid("G2")))
        .unwrap();
    let before = state(&stage);
    let before_counts = counts(&stage);
    assert_eq!(
        stage
            .split_text_block(&bid("P9"), 0, bid("never-used"), BlockType::Paragraph)
            .err(),
        Some(SplitError::DeletedBlock)
    );
    assert_eq!(state(&stage), before);
    assert_eq!(counts(&stage), before_counts);
    assert!(matches!(
        stage.lookup(&bid("never-used")),
        Err(LookupError::UnknownBlock)
    ));
    assert!(Arc::ptr_eq(&base, &doc.snapshot()));
}
