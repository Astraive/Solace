//! Exact staged structural move controls: order, stable subtree identities,
//! bounded ancestry/depth, and refusal without changing the original stage.
use solace_core::{
    Revision,
    block_insertion::StructuralStage,
    block_moves::{MoveError, MoveTarget},
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyRecord, PropertyValue, SchemaBlockInput,
        SchemaBoundDocument, SchemaDefinition, SchemaRegistry,
    },
    block_store::{LookupError, Parent, StoreError},
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, ModelError},
    rich_text::{Mark, MarkSpan, RichText},
};
use std::sync::Arc;

fn bid(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}

fn parent(id: &str) -> Parent {
    Parent::Block(bid(id))
}

fn target(id: &str) -> MoveTarget {
    MoveTarget::Block(bid(id))
}

fn plain(text: &str) -> RichText {
    RichText::try_new(text.into(), vec![]).unwrap()
}

fn group(id: &str, children: Vec<BlockId>) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: PropertyRecord::new(),
        child_ids: children,
        text: None,
    }
}

fn paragraph(id: &str, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "paragraph".into(),
        properties: PropertyRecord::new(),
        child_ids: vec![],
        text: Some(text),
    }
}

fn admitted(roots: Vec<BlockId>, blocks: Vec<SchemaBlockInput>) -> SchemaBoundDocument {
    let def = SchemaDefinition::review_core();
    let id = def.identity.clone();
    let registry = SchemaRegistry::new(vec![def]).unwrap();
    let schema = registry.bind(&id, CORE_VALIDATION_PROFILE).unwrap();
    let mut revision = Revision::initial();
    for _ in 0..7 {
        revision = revision.checked_next().unwrap();
    }
    schema
        .admit_document(
            DocumentId::new("doc-move").unwrap(),
            revision,
            roots,
            blocks,
        )
        .unwrap()
}

fn reference() -> SchemaBoundDocument {
    let marked = RichText::try_new(
        "solar ink".into(),
        vec![
            MarkSpan::new(0, 5, Mark::Bold),
            MarkSpan::new(6, 9, Mark::Emphasis),
        ],
    )
    .unwrap();
    admitted(
        vec![bid("G1"), bid("G2"), bid("H1")],
        vec![
            paragraph("P3", marked),
            group("G1", vec![bid("P1"), bid("G3"), bid("P4")]),
            paragraph("P2", plain("keep")),
            group("G3", vec![bid("P3")]),
            SchemaBlockInput {
                id: bid("H1"),
                block_type: "heading".into(),
                properties: vec![("level".into(), PropertyValue::Integer(2))],
                child_ids: vec![],
                text: Some(plain("Notes")),
            },
            group("G2", vec![bid("P2")]),
            paragraph("P4", plain("tail")),
            paragraph("P1", plain("alpha")),
        ],
    )
}

fn ordered(stage: &StructuralStage) -> Vec<String> {
    stage
        .ordered_walk()
        .unwrap()
        .iter()
        .map(|b| b.id().as_str().to_owned())
        .collect()
}

fn counts(stage: &StructuralStage) -> (usize, usize, usize) {
    (
        stage.live_block_count(),
        stage.total_text_bytes(),
        stage.total_property_bytes(),
    )
}

type Row = (
    BlockId,
    BlockType,
    BlockProperties,
    Option<RichText>,
    Vec<BlockId>,
    Parent,
);
fn projection(stage: &StructuralStage) -> Vec<Row> {
    stage
        .ordered_walk()
        .unwrap()
        .into_iter()
        .map(|b| {
            (
                b.id().clone(),
                b.block_type(),
                b.properties(),
                b.rich_text().cloned(),
                b.child_ids().to_vec(),
                stage.parent_of(b.id()).unwrap().clone(),
            )
        })
        .collect()
}

#[test]
fn same_parent_reorder_uses_post_detach_index_and_noop_is_explicit() {
    let document = reference();
    let base = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let old_counts = counts(&stage);
    let receipt = stage.move_block(target("P1"), parent("G1"), 2).unwrap();
    assert_eq!(receipt.block_id, bid("P1"));
    assert_eq!(receipt.document_id, base.model().document_id().clone());
    assert_eq!(receipt.base_revision, base.revision());
    assert_eq!(receipt.source_parent, parent("G1"));
    assert_eq!(receipt.source_index, 0);
    assert_eq!(receipt.destination_parent, parent("G1"));
    assert_eq!(receipt.destination_index, 2);
    assert!(receipt.changed);
    assert_eq!(
        stage.ordered_children(&parent("G1")).unwrap(),
        &[bid("G3"), bid("P4"), bid("P1")]
    );

    let previous = projection(&stage);
    let noop = stage.move_block(target("P1"), parent("G1"), 2).unwrap();
    assert!(!noop.changed);
    assert_eq!(noop.source_index, 2);
    assert_eq!(noop.destination_index, 2);
    assert_eq!(projection(&stage), previous);
    let backwards = stage.move_block(target("P1"), parent("G1"), 0).unwrap();
    assert!(backwards.changed);
    assert_eq!(
        stage.ordered_children(&parent("G1")).unwrap(),
        &[bid("P1"), bid("G3"), bid("P4")]
    );
    assert_eq!(counts(&stage), old_counts);
    assert!(Arc::ptr_eq(&base, &document.snapshot()));
    assert_eq!(
        base.model().ordered_children(&parent("G1")).unwrap(),
        &[bid("P1"), bid("G3"), bid("P4")]
    );
}

#[test]
fn cross_parent_subtree_and_root_move_preserves_descendant_ids_content_and_marks() {
    let document = reference();
    let base = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let old_counts = counts(&stage);
    let receipt = stage.move_block(target("G3"), parent("G2"), 0).unwrap();
    assert_eq!(receipt.source_parent, parent("G1"));
    assert_eq!(receipt.source_index, 1);
    assert_eq!(receipt.destination_parent, parent("G2"));
    assert_eq!(receipt.destination_index, 0);
    assert!(receipt.changed);
    assert_eq!(
        stage.ordered_children(&parent("G1")).unwrap(),
        &[bid("P1"), bid("P4")]
    );
    assert_eq!(
        stage.ordered_children(&parent("G2")).unwrap(),
        &[bid("G3"), bid("P2")]
    );
    assert_eq!(stage.parent_of(&bid("G3")).unwrap(), &parent("G2"));
    assert_eq!(stage.parent_of(&bid("P3")).unwrap(), &parent("G3"));
    assert_eq!(
        stage.lookup(&bid("P3")).unwrap().rich_text(),
        base.model().lookup(&bid("P3")).unwrap().rich_text()
    );
    assert_eq!(
        stage.lookup(&bid("H1")).unwrap().properties(),
        base.model().lookup(&bid("H1")).unwrap().properties()
    );
    assert_eq!(
        ordered(&stage),
        ["G1", "P1", "P4", "G2", "G3", "P3", "P2", "H1"]
    );

    let to_root = stage.move_block(target("G3"), Parent::Root, 1).unwrap();
    assert_eq!(to_root.source_parent, parent("G2"));
    assert_eq!(to_root.source_index, 0);
    assert_eq!(to_root.destination_parent, Parent::Root);
    assert_eq!(
        stage.root_child_ids(),
        &[bid("G1"), bid("G3"), bid("G2"), bid("H1")]
    );
    assert_eq!(stage.parent_of(&bid("G3")).unwrap(), &Parent::Root);
    assert_eq!(stage.parent_of(&bid("P3")).unwrap(), &parent("G3"));
    assert_eq!(
        ordered(&stage),
        ["G1", "P1", "P4", "G3", "P3", "G2", "P2", "H1"]
    );
    assert_eq!(counts(&stage), old_counts);
    assert_eq!(stage.base_revision(), base.revision());
    assert!(Arc::ptr_eq(&base, &document.snapshot()));
}

#[test]
fn invalid_target_parent_or_post_removal_position_preserves_tree_and_index() {
    let document = reference();
    let prior = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&prior)).unwrap();
    let roots = stage.root_child_ids().to_vec();
    let old = projection(&stage);
    let old_counts = counts(&stage);
    let cases = [
        (MoveTarget::Root, Parent::Root, 0, MoveError::RootTarget),
        (
            target("missing"),
            Parent::Root,
            0,
            MoveError::Store(StoreError::Lookup(LookupError::UnknownBlock)),
        ),
        (
            target("G3"),
            parent("missing"),
            0,
            MoveError::Store(StoreError::Lookup(LookupError::UnknownBlock)),
        ),
        (
            target("G3"),
            parent("P2"),
            0,
            MoveError::Store(StoreError::NonGroupParent),
        ),
        (
            target("P1"),
            parent("G1"),
            3,
            MoveError::Store(StoreError::InvalidChildIndex),
        ),
        (
            target("P1"),
            parent("G1"),
            usize::MAX,
            MoveError::Store(StoreError::InvalidChildIndex),
        ),
        (
            target("G3"),
            Parent::Root,
            4,
            MoveError::Store(StoreError::InvalidChildIndex),
        ),
    ];
    for (target, dest, index, expected) in cases {
        assert_eq!(stage.move_block(target, dest, index), Err(expected));
        assert_eq!(projection(&stage), old);
        assert_eq!(stage.root_child_ids(), roots);
        assert_eq!(counts(&stage), old_counts);
        assert!(Arc::ptr_eq(&prior, &document.snapshot()));
    }
}

#[test]
fn moving_into_self_or_descendant_refuses_before_changing_ancestor_index() {
    let document = reference();
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    let old = projection(&stage);
    let old_counts = counts(&stage);
    for (moved, destination) in [("G3", "G3"), ("G1", "G3")] {
        // CORE-003 orders permitted topology before staged position.
        // A simultaneously invalid destination index cannot conceal the
        // candidate cycle, even on a known group parent.
        for index in [0, usize::MAX] {
            assert_eq!(
                stage.move_block(target(moved), parent(destination), index),
                Err(MoveError::Model(ModelError::Cycle))
            );
            assert_eq!(projection(&stage), old);
            assert_eq!(counts(&stage), old_counts);
            assert_eq!(stage.parent_of(&bid("G3")).unwrap(), &parent("G1"));
            assert_eq!(stage.parent_of(&bid("P3")).unwrap(), &parent("G3"));
        }
    }
}

#[test]
fn prospective_depth_checks_entire_subtree_height_not_only_moved_root() {
    let mut blocks = vec![
        group("S", vec![bid("S1")]),
        group("S1", vec![bid("S2")]),
        paragraph("S2", plain("leaf")),
    ];
    for n in 0..126 {
        let children = if n + 1 < 126 {
            vec![bid(&format!("D{}", n + 1))]
        } else {
            vec![]
        };
        blocks.push(group(&format!("D{n}"), children));
    }
    blocks.reverse();
    let document = admitted(vec![bid("S"), bid("D0")], blocks);
    let prior = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&prior)).unwrap();
    let old = projection(&stage);
    let old_counts = counts(&stage);
    // Destination D125 is depth126, subtree height3, so deepest 129.
    assert_eq!(
        stage.move_block(target("S"), parent("D125"), 0),
        Err(MoveError::Model(ModelError::TreeDepthExceeded))
    );
    assert_eq!(projection(&stage), old);
    assert_eq!(counts(&stage), old_counts);

    // D124 is depth125 and already has D125 at index0. Exact bound128.
    stage.move_block(target("S"), parent("D124"), 1).unwrap();
    assert_eq!(stage.root_child_ids(), &[bid("D0")]);
    assert_eq!(
        stage.ordered_children(&parent("D124")).unwrap(),
        &[bid("D125"), bid("S")]
    );
    assert_eq!(stage.parent_of(&bid("S1")).unwrap(), &parent("S"));
    assert_eq!(stage.parent_of(&bid("S2")).unwrap(), &parent("S1"));
    assert_eq!(stage.lookup(&bid("S2")).unwrap().text(), Some("leaf"));
    let checkpoint = projection(&stage);
    assert_eq!(
        stage.move_block(target("S"), parent("D125"), 0),
        Err(MoveError::Model(ModelError::TreeDepthExceeded))
    );
    assert_eq!(projection(&stage), checkpoint);
    assert_eq!(counts(&stage), old_counts);
    assert!(Arc::ptr_eq(&prior, &document.snapshot()));
}

#[test]
fn ordinary_id_root_is_not_the_virtual_root_target() {
    let document = reference();
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    stage
        .insert(
            Parent::Root,
            3,
            Block::paragraph(bid("root"), "ordinary".into()),
        )
        .unwrap();
    let moved = stage.move_block(target("root"), parent("G2"), 0).unwrap();
    assert_eq!(moved.block_id, bid("root"));
    assert_eq!(stage.parent_of(&bid("root")).unwrap(), &parent("G2"));
    assert_eq!(stage.lookup(&bid("root")).unwrap().text(), Some("ordinary"));
    assert_eq!(
        stage.move_block(MoveTarget::Root, parent("G2"), 0),
        Err(MoveError::RootTarget)
    );
}

#[test]
fn both_physical_group_slot_directions_and_root_list_reorder_are_exact() {
    let document = reference();
    let base = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let original = projection(&stage);
    let original_counts = counts(&stage);

    // Existing cross-parent test covers G1's earlier slot -> G2's later
    // slot. This path covers root->group, the reverse physical slots,
    // and same-root-list post-detach ordering without relying on rows.
    stage.move_block(target("G3"), Parent::Root, 1).unwrap();
    let into_group = stage.move_block(target("G3"), parent("G2"), 1).unwrap();
    assert_eq!(into_group.source_parent, Parent::Root);
    assert_eq!(into_group.source_index, 1);
    assert_eq!(
        stage.ordered_children(&parent("G2")).unwrap(),
        &[bid("P2"), bid("G3")]
    );
    let back = stage.move_block(target("G3"), parent("G1"), 1).unwrap();
    assert_eq!(back.source_parent, parent("G2"));
    assert_eq!(back.destination_parent, parent("G1"));
    assert_eq!(stage.parent_of(&bid("P3")).unwrap(), &parent("G3"));
    assert_eq!(projection(&stage), original);

    stage.move_block(target("H1"), Parent::Root, 0).unwrap();
    assert_eq!(stage.root_child_ids(), &[bid("H1"), bid("G1"), bid("G2")]);
    assert_eq!(
        stage.move_block(target("H1"), Parent::Root, 3),
        Err(MoveError::Store(StoreError::InvalidChildIndex))
    );
    assert_eq!(stage.root_child_ids(), &[bid("H1"), bid("G1"), bid("G2")]);
    stage.move_block(target("H1"), Parent::Root, 2).unwrap();
    assert_eq!(projection(&stage), original);
    assert_eq!(counts(&stage), original_counts);
    assert!(Arc::ptr_eq(&base, &document.snapshot()));
}

#[test]
fn known_retired_move_target_and_destination_refuse_after_slot_repair() {
    use solace_core::block_deletion::DeletionTarget;

    let document = reference();
    let base = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    // The accepted deletion primitive removes G3/P3 and may swap surviving
    // physical slots. The identities do not become fresh or movable again.
    stage
        .delete_subtree(DeletionTarget::Block(bid("G3")))
        .unwrap();
    assert_eq!(
        stage.lookup(&bid("G3")).err(),
        Some(LookupError::UnknownBlock)
    );
    assert_eq!(
        stage.lookup(&bid("P3")).err(),
        Some(LookupError::UnknownBlock)
    );
    let checkpoint = projection(&stage);
    let checkpoint_counts = counts(&stage);
    for (moved, destination) in [
        (target("G3"), Parent::Root),
        (target("P3"), Parent::Root),
        (target("P1"), parent("G3")),
    ] {
        assert_eq!(
            stage.move_block(moved, destination, 0),
            Err(MoveError::DeletedBlock)
        );
        assert_eq!(projection(&stage), checkpoint);
        assert_eq!(counts(&stage), checkpoint_counts);
    }
    // A never-known ID is still a distinct missing-block reason.
    assert_eq!(
        stage.move_block(target("never-known"), Parent::Root, 0),
        Err(MoveError::Store(StoreError::Lookup(
            LookupError::UnknownBlock
        )))
    );
    assert_eq!(
        stage.move_block(target("P1"), parent("never-known"), 0),
        Err(MoveError::Store(StoreError::Lookup(
            LookupError::UnknownBlock
        )))
    );
    assert_eq!(projection(&stage), checkpoint);
    assert_eq!(counts(&stage), checkpoint_counts);

    // Surviving G2 and P2 remain addressable by exact repaired slots after
    // deletion, including when the subsequent move traverses its subtree.
    let moved = stage.move_block(target("G2"), parent("G1"), 0).unwrap();
    assert_eq!(moved.block_id, bid("G2"));
    assert_eq!(stage.root_child_ids(), &[bid("G1"), bid("H1")]);
    assert_eq!(
        stage.ordered_children(&parent("G1")).unwrap(),
        &[bid("G2"), bid("P1"), bid("P4")]
    );
    assert_eq!(stage.parent_of(&bid("P2")).unwrap(), &parent("G2"));
    assert_eq!(stage.lookup(&bid("P2")).unwrap().text(), Some("keep"));
    assert_eq!(ordered(&stage), ["G1", "G2", "P2", "P1", "P4", "H1"]);
    assert_eq!(counts(&stage), checkpoint_counts);
    assert!(Arc::ptr_eq(&base, &document.snapshot()));
}
