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
fn maximum_size_disconnected_cycle_does_not_recurse_or_admit() {
    // Exactly 100k nodes and 100k references: topology inspection is
    // necessary, while recursive traversal or unbounded diagnostics are not.
    // No root reference is present, so reference count stays within bound.
    rejected(vec![], chain(BLOCK_COUNT, true), ModelError::Cycle);
}
