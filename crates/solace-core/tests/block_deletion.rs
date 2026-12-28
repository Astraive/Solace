//! Exact subtree deletion, slot repair and refusal controls in a private stage.
use solace_core::{
    Revision,
    block_deletion::{DeletionError, DeletionTarget},
    block_insertion::{InsertionError, StructuralStage},
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundDocument,
        SchemaDefinition, SchemaRegistry,
    },
    block_store::{LookupError, Parent, StoreError},
    model::{Block, BlockId, BlockProperties, BlockType, Document, DocumentId, HeadingLevel},
    rich_text::{Mark, MarkSpan, RichText},
};
use std::sync::Arc;

fn bid(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn target(value: &str) -> DeletionTarget {
    DeletionTarget::Block(bid(value))
}
fn parent(value: &str) -> Parent {
    Parent::Block(bid(value))
}
fn plain(value: &str) -> RichText {
    RichText::try_new(value.into(), vec![]).unwrap()
}
fn marked(value: &str, start: usize, end: usize, mark: Mark) -> RichText {
    RichText::try_new(value.into(), vec![MarkSpan::new(start, end, mark)]).unwrap()
}
fn group(id: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|value| bid(value)).collect(),
        text: None,
    }
}
fn paragraph(id: &str, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(text),
    }
}
fn heading(id: &str, level: i64, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(text),
    }
}
fn admitted(roots: Vec<BlockId>, blocks: Vec<SchemaBlockInput>) -> SchemaBoundDocument {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let bound = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    bound
        .admit_document(
            DocumentId::new("doc-delete").unwrap(),
            Revision::initial().checked_next().unwrap(),
            roots,
            blocks,
        )
        .ok()
        .unwrap()
}
fn reference() -> SchemaBoundDocument {
    admitted(
        vec![bid("outer"), bid("root-heading"), bid("keep-group")],
        vec![
            paragraph("keep", marked("keep", 0, 4, Mark::Bold)),
            group("nested", &["deep"]),
            heading("root-heading", 2, plain("Root")),
            paragraph("right", plain("right")),
            group("outer", &["left", "delete-group", "right"]),
            paragraph("gone", marked("gone e\u{301}", 5, 8, Mark::Bold)),
            group("keep-group", &["keep"]),
            heading("deleted-heading", 3, marked("Notes", 0, 5, Mark::Emphasis)),
            group("delete-group", &["gone", "nested", "deleted-heading"]),
            paragraph("deep", plain("deep")),
            paragraph("left", plain("left")),
        ],
    )
}
fn ordered(stage: &StructuralStage) -> Vec<String> {
    stage
        .ordered_walk()
        .unwrap()
        .iter()
        .map(|block| block.id().as_str().to_owned())
        .collect()
}
fn counts(stage: &StructuralStage) -> (usize, usize, usize) {
    (
        stage.live_block_count(),
        stage.total_text_bytes(),
        stage.total_property_bytes(),
    )
}
#[derive(Debug, Eq, PartialEq)]
struct Row {
    id: BlockId,
    parent: Parent,
    kind: BlockType,
    properties: BlockProperties,
    children: Vec<BlockId>,
    rich: Option<RichText>,
}
#[derive(Debug, Eq, PartialEq)]
struct StageImage {
    root: Vec<BlockId>,
    rows: Vec<Row>,
    totals: (usize, usize, usize),
    document: DocumentId,
    revision: Revision,
}
fn image(stage: &StructuralStage) -> StageImage {
    StageImage {
        root: stage.root_child_ids().to_vec(),
        rows: stage
            .ordered_walk()
            .unwrap()
            .into_iter()
            .map(|block| Row {
                id: block.id().clone(),
                parent: stage.parent_of(block.id()).unwrap().clone(),
                kind: block.block_type(),
                properties: block.properties(),
                children: block.child_ids().to_vec(),
                rich: block.rich_text().cloned(),
            })
            .collect(),
        totals: counts(stage),
        document: stage.document_id().clone(),
        revision: stage.base_revision(),
    }
}
fn assert_valid_model(stage: &StructuralStage) {
    let walking = stage.ordered_walk().unwrap();
    let records = walking.into_iter().rev().cloned().collect::<Vec<_>>();
    let snapshot = Document::try_new(
        stage.document_id().clone(),
        stage.base_revision(),
        stage.root_child_ids().to_vec(),
        records,
    )
    .unwrap()
    .snapshot();
    assert_eq!(
        snapshot
            .blocks()
            .iter()
            .map(|block| block.id().as_str().to_owned())
            .collect::<Vec<_>>(),
        ordered(stage)
    );
}

#[test]
fn nested_subtree_returns_exact_preorder_recovery_and_preserves_unrelated_content() {
    let document = reference();
    let base = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let before = image(&stage);
    assert_eq!(counts(&stage), (11, 34, 41));
    let removed = stage.delete_subtree(target("delete-group")).unwrap();
    assert_eq!(removed.document_id(), &before.document);
    assert_eq!(removed.base_revision(), before.revision);
    assert_eq!(removed.original_parent(), &parent("outer"));
    assert_eq!(removed.original_index(), 1);
    assert_eq!(
        removed
            .removed_ids()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["delete-group", "gone", "nested", "deep", "deleted-heading"]
    );
    let records = removed.removed_blocks();
    assert_eq!(
        records[0].child_ids(),
        &[bid("gone"), bid("nested"), bid("deleted-heading")]
    );
    assert_eq!(records[2].child_ids(), &[bid("deep")]);
    assert_eq!(
        records[1].rich_text(),
        Some(&marked("gone e\u{301}", 5, 8, Mark::Bold))
    );
    assert_eq!(
        records[4].properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(3).unwrap()
        }
    );
    assert_eq!(
        records[4].rich_text(),
        Some(&marked("Notes", 0, 5, Mark::Emphasis))
    );
    assert_eq!(counts(&stage), (6, 17, 21));
    assert_eq!(
        ordered(&stage),
        [
            "outer",
            "left",
            "right",
            "root-heading",
            "keep-group",
            "keep"
        ]
    );
    assert_eq!(
        stage.ordered_children(&parent("outer")).unwrap(),
        &[bid("left"), bid("right")]
    );
    assert_eq!(stage.root_child_ids(), before.root.as_slice());
    for id in removed.removed_ids() {
        assert!(matches!(stage.lookup(id), Err(LookupError::UnknownBlock)));
        assert_eq!(stage.parent_of(id), Err(LookupError::UnknownBlock));
    }
    let after = image(&stage);
    for row in after.rows.iter().filter(|row| row.id != bid("outer")) {
        assert_eq!(
            row,
            before.rows.iter().find(|old| old.id == row.id).unwrap()
        );
    }
    assert_eq!(
        stage.lookup(&bid("keep")).unwrap().rich_text(),
        Some(&marked("keep", 0, 4, Mark::Bold))
    );
    assert_eq!(stage.base_revision(), base.revision());
    assert!(Arc::ptr_eq(&base, &document.snapshot()));
    assert_eq!(base.blocks().len(), 11);
    assert_valid_model(&stage);
}

#[test]
fn root_sentinel_unknown_and_deleted_targets_refuse_without_index_or_payload_change() {
    let document = reference();
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    let before = image(&stage);
    assert_eq!(
        stage.delete_subtree(DeletionTarget::Root).err(),
        Some(DeletionError::RootSentinel)
    );
    assert_eq!(
        stage.delete_subtree(target("unseen")).err(),
        Some(DeletionError::Store(StoreError::Lookup(
            LookupError::UnknownBlock
        )))
    );
    assert_eq!(image(&stage), before);
    stage.delete_subtree(target("delete-group")).unwrap();
    let after = image(&stage);
    for stale in ["delete-group", "gone", "nested", "deep", "deleted-heading"] {
        assert_eq!(
            stage.delete_subtree(target(stale)).err(),
            Some(DeletionError::DeletedBlock)
        );
        assert_eq!(image(&stage), after);
        assert!(matches!(
            stage.lookup(&bid(stale)),
            Err(LookupError::UnknownBlock)
        ));
    }
    assert_valid_model(&stage);
}

#[test]
fn actual_block_named_root_is_not_the_typed_virtual_root_and_empty_tree_is_legal() {
    let doc = admitted(
        vec![bid("root")],
        vec![group("root", &["leaf"]), paragraph("leaf", plain("x"))],
    );
    let mut stage = StructuralStage::from_snapshot(doc.snapshot()).unwrap();
    let before = image(&stage);
    assert_eq!(
        stage.delete_subtree(DeletionTarget::Root).err(),
        Some(DeletionError::RootSentinel)
    );
    assert_eq!(image(&stage), before);
    let removed = stage.delete_subtree(target("root")).unwrap();
    assert_eq!(removed.original_parent(), &Parent::Root);
    assert_eq!(removed.original_index(), 0);
    assert_eq!(
        removed
            .removed_ids()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["root", "leaf"]
    );
    assert!(stage.root_child_ids().is_empty());
    assert_eq!(counts(&stage), (0, 0, 0));
    assert_valid_model(&stage);
    stage
        .insert(
            Parent::Root,
            0,
            Block::paragraph(bid("fresh"), "fresh".into()),
        )
        .unwrap();
    assert_eq!(ordered(&stage), ["fresh"]);
    assert_eq!(counts(&stage), (1, 5, 1));
    assert_valid_model(&stage);
}

#[test]
fn sparse_physical_slots_are_repaired_for_survivors_and_later_operations() {
    let document = reference();
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    // New records go at the physical tail, but semantic position varies.
    stage
        .insert(
            parent("delete-group"),
            0,
            Block::paragraph(bid("late-deleted"), "late".into()),
        )
        .unwrap();
    stage
        .insert(Parent::Root, 0, Block::group(bid("tail-survivor"), vec![]))
        .unwrap();
    stage
        .insert(
            parent("tail-survivor"),
            0,
            Block::paragraph(bid("tail-child"), "survives".into()),
        )
        .unwrap();
    stage
        .insert(
            parent("nested"),
            1,
            Block::paragraph(bid("another-deleted"), "also".into()),
        )
        .unwrap();
    stage
        .insert(
            parent("outer"),
            0,
            Block::paragraph(bid("tail-left"), "leftmost".into()),
        )
        .unwrap();
    let receipt = stage.delete_subtree(target("delete-group")).unwrap();
    assert_eq!(
        receipt
            .removed_ids()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        [
            "delete-group",
            "late-deleted",
            "gone",
            "nested",
            "deep",
            "another-deleted",
            "deleted-heading"
        ]
    );
    let expected = [
        "tail-survivor",
        "tail-child",
        "outer",
        "tail-left",
        "left",
        "right",
        "root-heading",
        "keep-group",
        "keep",
    ];
    assert_eq!(ordered(&stage), expected);
    for id in expected {
        assert_eq!(stage.lookup(&bid(id)).unwrap().id(), &bid(id));
    }
    assert_eq!(
        stage.parent_of(&bid("tail-child")).unwrap(),
        &parent("tail-survivor")
    );
    assert_eq!(
        stage.parent_of(&bid("tail-left")).unwrap(),
        &parent("outer")
    );
    assert_valid_model(&stage);
    stage
        .insert(
            parent("tail-survivor"),
            1,
            Block::paragraph(bid("fresh-child"), "next".into()),
        )
        .unwrap();
    let second = stage.delete_subtree(target("tail-survivor")).unwrap();
    assert_eq!(
        second
            .removed_ids()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["tail-survivor", "tail-child", "fresh-child"]
    );
    assert_eq!(
        ordered(&stage),
        [
            "outer",
            "tail-left",
            "left",
            "right",
            "root-heading",
            "keep-group",
            "keep"
        ]
    );
    assert_valid_model(&stage);
}

#[test]
fn ordinary_insertion_cannot_recycle_ids_deleted_in_the_same_stage() {
    let document = reference();
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    stage
        .insert(
            parent("outer"),
            0,
            Block::paragraph(bid("inserted-then-deleted"), "new".into()),
        )
        .unwrap();
    stage
        .delete_subtree(target("inserted-then-deleted"))
        .unwrap();
    stage.delete_subtree(target("delete-group")).unwrap();
    let before = image(&stage);
    // Same typed freshness refusal for retired IDs and an existing live ID.
    for retired in ["inserted-then-deleted", "gone", "delete-group", "keep"] {
        let refusal = stage.insert(
            Parent::Root,
            0,
            Block::paragraph(bid(retired), "different logical block".into()),
        );
        assert_eq!(
            refusal,
            Err(InsertionError::Store(StoreError::DuplicateBlockId))
        );
        assert_eq!(image(&stage), before);
    }
    stage
        .insert(
            Parent::Root,
            0,
            Block::paragraph(bid("new-id"), "different logical block".into()),
        )
        .unwrap();
    assert_valid_model(&stage);
}

#[test]
fn maximum_live_subtree_deletion_is_iterative_and_exact() {
    let count = 100_000usize;
    let children = (1..count)
        .map(|i| bid(&format!("B{i}")))
        .collect::<Vec<_>>();
    let mut records = Vec::with_capacity(count);
    records.push(SchemaBlockInput {
        id: bid("G"),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.clone(),
        text: None,
    });
    records.extend(children.into_iter().map(|id| SchemaBlockInput {
        id,
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(plain("")),
    }));
    let document = admitted(vec![bid("G")], records);
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    assert_eq!(counts(&stage), (count, 0, count));
    let removed = stage.delete_subtree(target("G")).unwrap();
    assert_eq!(removed.removed_blocks().len(), count);
    assert_eq!(removed.removed_blocks()[0].id(), &bid("G"));
    assert_eq!(removed.removed_blocks()[1].id(), &bid("B1"));
    assert_eq!(
        removed.removed_blocks()[count - 1].id(),
        &bid(&format!("B{}", count - 1))
    );
    assert_eq!(counts(&stage), (0, 0, 0));
    assert!(stage.root_child_ids().is_empty());
    assert_valid_model(&stage);
    assert_eq!(document.snapshot().blocks().len(), count);
}

#[test]
fn every_small_group_membership_pattern_preserves_semantic_order_after_tail_swaps() {
    // Independently construct every possible subset of later physical
    // slots belonging to a selected group at each of seven positions.
    // Alternate front/end insertion, so neither receipt nor survivor oracle
    // is the order of insertion or physical slots.
    let mut cases = 0;
    for group_position in 0..7usize {
        for mask in 0..(1usize << (6 - group_position)) {
            let document = admitted(vec![], vec![]);
            let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
            let mut expected_root = Vec::<BlockId>::new();
            let mut expected_children = Vec::<BlockId>::new();
            for i in 0..7usize {
                if i == group_position {
                    let index = expected_root.len() / 2;
                    stage
                        .insert(Parent::Root, index, Block::group(bid("selected"), vec![]))
                        .unwrap();
                    expected_root.insert(index, bid("selected"));
                    continue;
                }
                let id = bid(&format!("N{i}"));
                let selected = i > group_position && mask & (1 << (i - group_position - 1)) != 0;
                let (owner, expected) = if selected {
                    (parent("selected"), &mut expected_children)
                } else {
                    (Parent::Root, &mut expected_root)
                };
                let index = if i % 2 == 0 { 0 } else { expected.len() };
                stage
                    .insert(
                        owner,
                        index,
                        Block::paragraph(id.clone(), id.as_str().into()),
                    )
                    .unwrap();
                expected.insert(index, id);
            }
            let root_index = expected_root
                .iter()
                .position(|id| id == &bid("selected"))
                .unwrap();
            expected_root.remove(root_index);
            let receipt = stage.delete_subtree(target("selected")).unwrap();
            assert_eq!(receipt.original_parent(), &Parent::Root);
            assert_eq!(receipt.original_index(), root_index);
            let expected_removed = std::iter::once(bid("selected"))
                .chain(expected_children.clone())
                .collect::<Vec<_>>();
            assert_eq!(
                receipt.removed_ids().cloned().collect::<Vec<_>>(),
                expected_removed
            );
            assert_eq!(
                receipt.removed_blocks()[0].child_ids(),
                expected_children.as_slice()
            );
            assert_eq!(stage.root_child_ids(), expected_root.as_slice());
            assert_eq!(
                stage
                    .ordered_walk()
                    .unwrap()
                    .into_iter()
                    .map(|block| block.id().clone())
                    .collect::<Vec<_>>(),
                expected_root
            );
            for id in &expected_root {
                assert_eq!(stage.parent_of(id), Ok(&Parent::Root));
                assert_eq!(stage.lookup(id).unwrap().text(), Some(id.as_str()));
            }
            for id in expected_removed {
                assert!(matches!(stage.lookup(&id), Err(LookupError::UnknownBlock)));
            }
            assert_valid_model(&stage);
            if let Some(id) = expected_root.pop() {
                stage.delete_subtree(DeletionTarget::Block(id)).unwrap();
                assert_eq!(stage.root_child_ids(), expected_root.as_slice());
                assert_valid_model(&stage);
            }
            cases += 1;
        }
    }
    assert_eq!(cases, 127);
}
