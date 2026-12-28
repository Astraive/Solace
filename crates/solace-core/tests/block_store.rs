use solace_core::{
    Revision,
    block_store::{BlockStore, LookupError, Parent, StoreError},
    model::{Block, BlockId, BlockProperties, BlockType, Document, DocumentId, HeadingLevel},
};

fn bid(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn group(id: &str) -> Block {
    Block::group(bid(id), vec![])
}
fn paragraph(id: &str, text: &str) -> Block {
    Block::paragraph(bid(id), text.to_owned())
}
fn heading() -> Block {
    Block::heading(bid("H1"), HeadingLevel::new(2).unwrap(), "Notes".into())
}
fn parent(id: &str) -> Parent {
    Parent::Block(bid(id))
}

fn reference_store() -> BlockStore {
    // Insert independently and intentionally not in semantic preorder.
    let mut store = BlockStore::new();
    store.insert(Parent::Root, 0, heading()).unwrap();
    store.insert(Parent::Root, 0, group("G2")).unwrap();
    store
        .insert(parent("G2"), 0, paragraph("P2", "keep"))
        .unwrap();
    store.insert(Parent::Root, 0, group("G1")).unwrap();
    store
        .insert(parent("G1"), 0, paragraph("P1", "alpha"))
        .unwrap();
    store.insert(parent("G1"), 1, group("G3")).unwrap();
    store
        .insert(parent("G3"), 0, paragraph("P3", "solar ink"))
        .unwrap();
    store
}

fn walk(store: &BlockStore) -> Vec<String> {
    store
        .ordered_walk()
        .unwrap()
        .iter()
        .map(|b| b.id().as_str().to_owned())
        .collect()
}

#[test]
fn indexed_lookup_and_child_order_agree_after_independent_insertions() {
    let store = reference_store();
    assert_eq!(
        store.ordered_children(&Parent::Root).unwrap(),
        &[bid("G1"), bid("G2"), bid("H1")]
    );
    assert_eq!(
        store.ordered_children(&parent("G1")).unwrap(),
        &[bid("P1"), bid("G3")]
    );
    assert_eq!(store.ordered_children(&parent("G3")).unwrap(), &[bid("P3")]);
    assert_eq!(store.ordered_children(&parent("G2")).unwrap(), &[bid("P2")]);
    assert!(store.ordered_children(&parent("P2")).unwrap().is_empty());
    assert_eq!(walk(&store), ["G1", "P1", "G3", "P3", "G2", "P2", "H1"]);
    // Point lookup must not depend on the insertion order or the neighboring row.
    for (id, text) in [
        ("P3", Some("solar ink")),
        ("G2", None),
        ("P1", Some("alpha")),
        ("H1", Some("Notes")),
        ("P2", Some("keep")),
    ] {
        let block = store.lookup(&bid(id)).unwrap();
        assert_eq!(block.id(), &bid(id));
        assert_eq!(block.text(), text);
    }
    assert_eq!(
        store.lookup(&bid("H1")).unwrap().properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        }
    );
    assert_eq!(store.parent_of(&bid("G1")).unwrap(), &Parent::Root);
    assert_eq!(store.parent_of(&bid("P3")).unwrap(), &parent("G3"));
    assert_eq!(store.parent_of(&bid("P2")).unwrap(), &parent("G2"));
}

#[test]
fn unknown_and_detached_ids_are_distinct_misses_not_neighboring_blocks() {
    let mut store = reference_store();
    store.stage_detached(paragraph("D", "detached")).unwrap();
    assert_eq!(
        store.lookup(&bid("D")).err(),
        Some(LookupError::DetachedBlock)
    );
    assert_eq!(
        store.parent_of(&bid("D")).err(),
        Some(LookupError::DetachedBlock)
    );
    assert_eq!(
        store.ordered_children(&parent("D")).err(),
        Some(LookupError::DetachedBlock)
    );
    assert_eq!(
        store.lookup(&bid("P4")).err(),
        Some(LookupError::UnknownBlock)
    );
    assert_eq!(
        store.lookup(&bid("root")).err(),
        Some(LookupError::UnknownBlock)
    );
    assert_eq!(walk(&store), ["G1", "P1", "G3", "P3", "G2", "P2", "H1"]);
    assert_eq!(store.lookup(&bid("P3")).unwrap().text(), Some("solar ink"));
    store.attach_detached(Parent::Root, 1, &bid("D")).unwrap();
    assert_eq!(store.lookup(&bid("D")).unwrap().text(), Some("detached"));
    assert_eq!(store.parent_of(&bid("D")).unwrap(), &Parent::Root);
    assert_eq!(
        walk(&store),
        ["G1", "P1", "G3", "P3", "D", "G2", "P2", "H1"]
    );
    assert_eq!(
        store.lookup(&bid("P4")).err(),
        Some(LookupError::UnknownBlock)
    );
}

#[test]
fn virtual_root_is_a_typed_parent_not_a_synthesized_block() {
    let mut store = BlockStore::new();
    assert!(store.ordered_children(&Parent::Root).unwrap().is_empty());
    assert_eq!(
        store.lookup(&bid("root")).err(),
        Some(LookupError::UnknownBlock)
    );
    // The opaque string "root" may identify an ordinary block; it must not
    // alias the virtual root parent or its entire child list.
    store
        .insert(Parent::Root, 0, paragraph("root", "ordinary block"))
        .unwrap();
    assert_eq!(
        store.lookup(&bid("root")).unwrap().text(),
        Some("ordinary block")
    );
    assert!(store.ordered_children(&parent("root")).unwrap().is_empty());
    assert_eq!(
        store.ordered_children(&Parent::Root).unwrap(),
        &[bid("root")]
    );
    assert_eq!(store.parent_of(&bid("root")).unwrap(), &Parent::Root);
}

#[test]
fn refused_insertions_leave_existing_order_and_lookup_unchanged() {
    let mut store = reference_store();
    store.stage_detached(group("D")).unwrap();
    let before = walk(&store);
    assert_eq!(
        store.insert(Parent::Root, 0, paragraph("P1", "duplicate")),
        Err(StoreError::DuplicateBlockId)
    );
    assert_eq!(
        store.insert(Parent::Root, 0, paragraph("D", "detached collision")),
        Err(StoreError::DuplicateBlockId)
    );
    assert_eq!(
        store.insert(Parent::Root, 4, paragraph("bad-index", "x")),
        Err(StoreError::InvalidChildIndex)
    );
    assert_eq!(
        store.insert(parent("P1"), 0, paragraph("bad-parent", "x")),
        Err(StoreError::NonGroupParent)
    );
    assert_eq!(
        store.insert(parent("unknown"), 0, paragraph("unknown-target", "x")),
        Err(StoreError::Lookup(LookupError::UnknownBlock))
    );
    assert_eq!(
        store.insert(parent("D"), 0, paragraph("detached-target", "x")),
        Err(StoreError::Lookup(LookupError::DetachedBlock))
    );
    assert_eq!(
        store.insert(
            Parent::Root,
            0,
            Block::group(bid("nonempty"), vec![bid("P1")])
        ),
        Err(StoreError::NonEmptyChildren)
    );
    assert_eq!(walk(&store), before);
    for id in [
        "bad-index",
        "bad-parent",
        "unknown-target",
        "detached-target",
        "nonempty",
    ] {
        assert_eq!(
            store.lookup(&bid(id)).err(),
            Some(LookupError::UnknownBlock)
        );
    }
    assert_eq!(
        store.lookup(&bid("D")).err(),
        Some(LookupError::DetachedBlock)
    );
    assert_eq!(store.lookup(&bid("P1")).unwrap().text(), Some("alpha"));
}

#[test]
fn attaching_new_detached_records_is_not_a_move_or_reparent_api() {
    let mut store = reference_store();
    store.stage_detached(group("D")).unwrap();
    assert_eq!(
        store.attach_detached(parent("D"), 0, &bid("D")),
        Err(StoreError::Lookup(LookupError::DetachedBlock))
    );
    assert_eq!(
        store.attach_detached(Parent::Root, 99, &bid("D")),
        Err(StoreError::InvalidChildIndex)
    );
    assert_eq!(
        store.lookup(&bid("D")).err(),
        Some(LookupError::DetachedBlock)
    );
    store.attach_detached(parent("G1"), 0, &bid("D")).unwrap();
    assert_eq!(
        store.attach_detached(Parent::Root, 0, &bid("D")),
        Err(StoreError::AlreadyAttached)
    );
    assert_eq!(
        store.attach_detached(parent("G2"), 0, &bid("P1")),
        Err(StoreError::AlreadyAttached)
    );
    assert_eq!(store.parent_of(&bid("D")).unwrap(), &parent("G1"));
    assert_eq!(
        store.ordered_children(&parent("G1")).unwrap(),
        &[bid("D"), bid("P1"), bid("G3")]
    );
}

#[test]
fn immutable_snapshot_index_reconstructs_semantic_order_from_shuffled_records() {
    let document = Document::try_new(
        DocumentId::new("doc-a").unwrap(),
        Revision::initial(),
        vec![bid("G1"), bid("G2"), bid("H1")],
        vec![
            heading(),
            paragraph("P2", "keep"),
            Block::group(bid("G2"), vec![bid("P2")]),
            paragraph("P3", "solar ink"),
            Block::group(bid("G3"), vec![bid("P3")]),
            paragraph("P1", "alpha"),
            Block::group(bid("G1"), vec![bid("P1"), bid("G3")]),
        ],
    )
    .unwrap();
    let snapshot = document.snapshot();
    drop(document);
    let store = reference_store();
    let snapshot_order: Vec<_> = snapshot
        .blocks()
        .iter()
        .map(|b| b.id().as_str().to_owned())
        .collect();
    assert_eq!(snapshot_order, walk(&store));
    // Both indexed snapshot and independently inserted store return exact values.
    for id in ["G1", "P1", "G3", "P3", "G2", "P2", "H1"] {
        let key = bid(id);
        let a = snapshot.lookup(&key).unwrap();
        let b = store.lookup(&key).unwrap();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.block_type(), b.block_type());
        assert_eq!(a.properties(), b.properties());
        assert_eq!(a.text(), b.text());
        assert_eq!(a.child_ids(), b.child_ids());
        assert_eq!(
            snapshot.parent_of(&key).unwrap(),
            store.parent_of(&key).unwrap()
        );
    }
    assert_eq!(
        snapshot.lookup(&bid("P4")).err(),
        Some(LookupError::UnknownBlock)
    );
    assert_eq!(
        snapshot.ordered_children(&Parent::Root).unwrap(),
        snapshot.root_child_ids()
    );
    assert_eq!(
        snapshot.ordered_children(&parent("G3")).unwrap(),
        &[bid("P3")]
    );
    assert_eq!(
        snapshot.lookup(&bid("P3")).unwrap().block_type(),
        BlockType::Paragraph
    );
}

#[test]
fn wide_independent_insertions_keep_index_identity_and_deterministic_order() {
    let mut store = BlockStore::new();
    // Descending new IDs placed at front; final child order is independent of insertion order.
    for n in (0..256).rev() {
        let id = format!("P-{n:03}");
        store
            .insert(Parent::Root, 0, paragraph(&id, &format!("value-{n}")))
            .unwrap();
    }
    let expected: Vec<_> = (0..256).map(|n| format!("P-{n:03}")).collect();
    assert_eq!(walk(&store), expected);
    for n in (0..256).rev() {
        let key = bid(&format!("P-{n:03}"));
        let block = store.lookup(&key).unwrap();
        assert_eq!(block.id(), &key);
        assert_eq!(block.text(), Some(format!("value-{n}").as_str()));
    }
    assert_eq!(
        store.lookup(&bid("P-256")).err(),
        Some(LookupError::UnknownBlock)
    );
}
