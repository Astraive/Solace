use solace_core::{
    Revision,
    block_store::Parent,
    model::{Block, BlockId, Document, DocumentId, ModelError},
};
use std::sync::Arc;

// Pinned inclusive maxima from core-validation-v1. These fixture literals
// intentionally do not import implementation constants.
const BLOCK_COUNT: usize = 100_000;
const TREE_DEPTH: usize = 128;

fn bid(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}

fn group(id: &str, children: &[&str]) -> Block {
    Block::group(bid(id), children.iter().map(|value| bid(value)).collect())
}

fn paragraph(id: &str) -> Block {
    Block::paragraph(bid(id), String::new())
}

fn build(roots: Vec<BlockId>, blocks: Vec<Block>) -> Result<Document, ModelError> {
    Document::try_new(
        DocumentId::new("tree-fixture").unwrap(),
        Revision::initial(),
        roots,
        blocks,
    )
}

fn rejected(roots: Vec<BlockId>, blocks: Vec<Block>, error: ModelError) {
    // A refusal creates no replacement document or partially initialized
    // snapshot. An already accepted independent same-ID document is retained.
    let accepted = build(vec![bid("keep")], vec![paragraph("keep")]).unwrap();
    let prior = accepted.snapshot();
    assert_eq!(build(roots, blocks).err(), Some(error));
    let after = accepted.snapshot();
    assert!(Arc::ptr_eq(&prior, &after));
    assert_eq!(after.revision(), Revision::initial());
    assert_eq!(after.blocks().len(), 1);
    assert_eq!(after.root_child_ids(), &[bid("keep")]);
    assert_eq!(after.lookup(&bid("keep")).unwrap().text(), Some(""));
    assert_eq!(after.parent_of(&bid("keep")).unwrap(), &Parent::Root);
}

fn chain(depth: usize, cycle: bool) -> Vec<Block> {
    (0..depth)
        .map(|index| {
            let id = bid(&format!("D{index}"));
            if index + 1 < depth {
                Block::group(id, vec![bid(&format!("D{}", index + 1))])
            } else if cycle {
                Block::group(id, vec![bid("D0")])
            } else {
                Block::paragraph(id, String::new())
            }
        })
        .collect()
}

#[test]
fn combined_maximum_depth_and_count_are_inclusive_and_canonical() {
    let mut blocks = chain(TREE_DEPTH, false);
    let mut roots = vec![bid("D0")];
    for index in 0..BLOCK_COUNT - TREE_DEPTH {
        let id = bid(&format!("W{index}"));
        roots.push(id.clone());
        blocks.push(Block::paragraph(id, String::new()));
    }
    blocks.reverse(); // input table order is deliberately not semantic order
    let document = build(roots.clone(), blocks).unwrap();
    let snapshot = document.snapshot();
    assert_eq!(snapshot.blocks().len(), BLOCK_COUNT);
    assert_eq!(snapshot.root_child_ids(), roots);
    for (index, block) in snapshot.blocks().iter().enumerate() {
        let expected = if index < TREE_DEPTH {
            format!("D{index}")
        } else {
            format!("W{}", index - TREE_DEPTH)
        };
        assert_eq!(block.id().as_str(), expected);
    }
    let deepest = bid("D127");
    assert_eq!(snapshot.lookup(&deepest).unwrap().text(), Some(""));
    assert_eq!(
        snapshot.parent_of(&deepest).unwrap(),
        &Parent::Block(bid("D126"))
    );
    assert_eq!(snapshot.parent_of(&bid("W99871")).unwrap(), &Parent::Root);
}

#[test]
fn empty_virtual_root_is_a_legal_empty_document() {
    let accepted = build(vec![], vec![]).unwrap();
    let snapshot = accepted.snapshot();
    assert!(snapshot.root_child_ids().is_empty());
    assert!(snapshot.blocks().is_empty());
    assert!(snapshot.ordered_children(&Parent::Root).unwrap().is_empty());
}

#[test]
fn count_and_depth_one_above_maximum_are_refused() {
    rejected(
        vec![bid("D0")],
        chain(TREE_DEPTH + 1, false),
        ModelError::TreeDepthExceeded,
    );
    // All unique, nonempty and structurally legal IDs, with exactly one
    // independently oversized logical limit, not a duplicate-ID shortcut.
    let roots: Vec<_> = (0..=BLOCK_COUNT)
        .map(|index| bid(&format!("B{index}")))
        .collect();
    let blocks = roots
        .iter()
        .cloned()
        .map(|id| Block::paragraph(id, String::new()))
        .collect();
    rejected(roots, blocks, ModelError::BlockCountExceeded);
}

#[test]
fn duplicate_record_and_repeated_root_or_child_membership_are_refused() {
    rejected(
        vec![bid("P")],
        vec![paragraph("P"), paragraph("P")],
        ModelError::DuplicateBlockId,
    );
    rejected(
        vec![bid("P"), bid("P")],
        vec![paragraph("P")],
        ModelError::InvalidParent,
    );
    rejected(
        vec![bid("G")],
        vec![group("G", &["P", "P"]), paragraph("P")],
        ModelError::InvalidParent,
    );
    rejected(
        vec![bid("G"), bid("P")],
        vec![group("G", &["P"]), paragraph("P")],
        ModelError::InvalidParent,
    );
}

#[test]
fn unreachable_acyclic_records_are_refused_without_hidden_detachment() {
    rejected(
        vec![bid("P")],
        vec![paragraph("P"), group("G", &["Q"]), paragraph("Q")],
        ModelError::UnreachableBlock,
    );
    rejected(vec![], vec![paragraph("P")], ModelError::UnreachableBlock);
}

#[test]
fn rooted_and_disconnected_cycles_are_identified_before_depth() {
    rejected(
        vec![bid("D0")],
        chain(TREE_DEPTH + 1, true),
        ModelError::Cycle,
    );
    rejected(vec![bid("G")], vec![group("G", &["G"])], ModelError::Cycle);
    for blocks in [
        vec![paragraph("P"), group("G", &["H"]), group("H", &["G"])],
        vec![group("H", &["G"]), group("G", &["H"]), paragraph("P")],
    ] {
        rejected(vec![bid("P")], blocks, ModelError::Cycle);
    }
}

#[test]
fn dangling_reference_even_in_disconnected_record_is_a_missing_block() {
    rejected(vec![bid("missing")], vec![], ModelError::MissingBlock);
    rejected(
        vec![bid("P")],
        vec![paragraph("P"), group("G", &["missing"])],
        ModelError::MissingBlock,
    );
}

#[test]
fn conflicting_parentage_is_detected_in_disconnected_records_too() {
    rejected(
        vec![bid("P")],
        vec![
            paragraph("Q"),
            group("G", &["Q"]),
            paragraph("P"),
            group("H", &["Q"]),
        ],
        ModelError::InvalidParent,
    );
}

#[test]
fn malformed_reference_fanout_is_bounded_before_tree_work() {
    rejected(
        vec![bid("P"); BLOCK_COUNT + 1],
        vec![paragraph("P")],
        ModelError::InvalidParent,
    );
    rejected(
        vec![bid("G")],
        vec![
            Block::group(bid("G"), vec![bid("P"); BLOCK_COUNT]),
            paragraph("P"),
        ],
        ModelError::InvalidParent,
    );
}

#[test]
fn maximum_size_disconnected_cycle_does_not_recurse_or_admit() {
    // Exactly 100k nodes and 100k references: topology inspection is
    // necessary, while recursive traversal or unbounded diagnostics are not.
    // No root reference is present, so reference count stays within bound.
    rejected(vec![], chain(BLOCK_COUNT, true), ModelError::Cycle);
}
