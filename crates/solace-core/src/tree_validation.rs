//! Bounded admission of a complete structural tree.
//!
//! A successfully validated order is a private construction result, not an
//! editable document, wire diagnostic, schema/profile negotiation, or host
//! permission. The model publishes only after its other checks also succeed.

use crate::model::{Block, BlockId, ModelError};
use std::collections::HashMap;

// Inclusive structural dimensions of core-validation-v1. The virtual root
// is depth zero and does not consume a block count.
pub(crate) const MAX_BLOCK_COUNT: usize = 100_000;
pub(crate) const MAX_TREE_DEPTH: usize = 128;

/// Validate every record and reference, returning only semantic-root preorder.
///
/// Refusal order for already typed model inputs: bounded block/reference
/// counts; duplicate record IDs; unresolved references; cycles; conflicting
/// incoming memberships; unreachable records; depth. A known input bound may
/// stop inspection before later faults are classified. This is not an encoded
/// cross-binding error precedence or a transaction validation policy.
///
/// Count/reference bounds precede allocation of graph work. Every ID lookup
/// is for a bounded typed ID and every node is entered at most once, with
/// each outgoing reference inspected a bounded number of times. Traversal
/// uses explicit frames, not call-stack recursion, even for rejected input.
/// Diagnostics use only the bounded ModelError reason; no caller ID or text
/// is copied into an error or partial result.
pub(crate) fn validated_order(
    roots: &[BlockId],
    blocks: &[Block],
) -> Result<Vec<usize>, ModelError> {
    if blocks.len() > MAX_BLOCK_COUNT {
        return Err(ModelError::BlockCountExceeded);
    }
    // A valid complete tree has exactly one incoming root/parent reference
    // per block. More than the maximum legal block count is necessarily an
    // illegal membership graph. Bound it before any traversal allocation.
    let mut references = roots.len();
    if references > MAX_BLOCK_COUNT {
        return Err(ModelError::InvalidParent);
    }
    for block in blocks {
        references = references
            .checked_add(block.child_ids().len())
            .ok_or(ModelError::InvalidParent)?;
        if references > MAX_BLOCK_COUNT {
            return Err(ModelError::InvalidParent);
        }
    }

    let mut by_id = HashMap::with_capacity(blocks.len());
    for (index, block) in blocks.iter().enumerate() {
        if by_id.insert(block.id(), index).is_some() {
            return Err(ModelError::DuplicateBlockId);
        }
    }

    // Inspect the entire bounded candidate, including orphan components.
    // Remember conflicting membership even if it is outside the root walk;
    // do not let an orphan conceal a dangling reference or conflicting parent.
    // Defer the conflict reason until cycle detection is complete so a cyclic
    // candidate is not misreported as a parent conflict or depth overflow.
    let mut incoming = vec![false; blocks.len()];
    let mut conflicting_parent = false;
    for children in std::iter::once(roots).chain(blocks.iter().map(Block::child_ids)) {
        for id in children {
            let index = *by_id.get(id).ok_or(ModelError::MissingBlock)?;
            conflicting_parent |= std::mem::replace(&mut incoming[index], true);
        }
    }

    let mut walk = TreeWalk::new(blocks, &by_id);
    for id in roots {
        let index = *by_id.get(id).ok_or(ModelError::MissingBlock)?;
        walk.component(index, true)?;
    }
    // Scan any remaining candidate component only to classify topology. Its
    // nodes are never appended to the root-derived semantic order.
    for index in 0..blocks.len() {
        walk.component(index, false)?;
    }

    if conflicting_parent {
        return Err(ModelError::InvalidParent);
    }
    if walk.order.len() != blocks.len() {
        return Err(ModelError::UnreachableBlock);
    }
    if walk.deepest_rooted > MAX_TREE_DEPTH {
        return Err(ModelError::TreeDepthExceeded);
    }
    Ok(walk.order)
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum VisitState {
    Unseen,
    Visiting,
    Complete,
}

struct Frame {
    index: usize,
    next_child: usize,
}

struct TreeWalk<'a> {
    blocks: &'a [Block],
    by_id: &'a HashMap<&'a BlockId, usize>,
    states: Vec<VisitState>,
    // One frame per active node, independent of sibling width. A malformed
    // deep path can reach MAX_BLOCK_COUNT frames, but cannot overflow the
    // native call stack or grow past the bounded candidate count.
    frames: Vec<Frame>,
    order: Vec<usize>,
    deepest_rooted: usize,
}

impl<'a> TreeWalk<'a> {
    fn new(blocks: &'a [Block], by_id: &'a HashMap<&'a BlockId, usize>) -> Self {
        Self {
            blocks,
            by_id,
            states: vec![VisitState::Unseen; blocks.len()],
            frames: Vec::new(),
            order: Vec::with_capacity(blocks.len()),
            deepest_rooted: 0,
        }
    }

    fn enter(&mut self, index: usize, capture: bool) {
        self.states[index] = VisitState::Visiting;
        self.frames.push(Frame {
            index,
            next_child: 0,
        });
        if capture {
            self.order.push(index);
            self.deepest_rooted = self.deepest_rooted.max(self.frames.len());
        }
    }

    fn component(&mut self, index: usize, capture: bool) -> Result<(), ModelError> {
        match self.states[index] {
            VisitState::Complete => return Ok(()),
            VisitState::Visiting => return Err(ModelError::Cycle),
            VisitState::Unseen => self.enter(index, capture),
        }

        while let Some(frame) = self.frames.last_mut() {
            let children = self.blocks[frame.index].child_ids();
            if let Some(id) = children.get(frame.next_child) {
                frame.next_child += 1;
                let child = *self.by_id.get(id).ok_or(ModelError::MissingBlock)?;
                match self.states[child] {
                    VisitState::Visiting => return Err(ModelError::Cycle),
                    // A second incoming edge to a completed node is checked
                    // by the independent membership pass; no duplicate node
                    // is added to canonical order.
                    VisitState::Complete => {}
                    VisitState::Unseen => self.enter(child, capture),
                }
            } else {
                self.states[frame.index] = VisitState::Complete;
                self.frames.pop();
            }
        }
        Ok(())
    }
}
