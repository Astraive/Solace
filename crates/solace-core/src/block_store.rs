//! Block identity index and ordered-child access.
//!
//! This construction store uses an exact typed ID-to-slot index and separate
//! ordered child lists. Its public construction API attaches a new detached
//! record once. The private checked structural-stage owner can remove or move a
//! complete subtree; no public unrestricted removal, move, history,
//! revision, resource admission or durable state API is exposed here.

use crate::{
    block_moves::{MoveError, MovePlacement},
    model::{Block, BlockId, BlockType, ModelError},
    tree_validation::{MAX_BLOCK_COUNT, MAX_TREE_DEPTH},
};
use std::collections::{HashMap, HashSet};

/// The virtual root is typed separately from all opaque block IDs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Parent {
    Root,
    Block(BlockId),
}

/// Structured lookup refusal, without echoing IDs or neighboring records.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LookupError {
    UnknownBlock,
    DetachedBlock,
    InconsistentIndex,
}

/// Errors from construction-only insertion or attachment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StoreError {
    DuplicateBlockId,
    Lookup(LookupError),
    NonGroupParent,
    InvalidChildIndex,
    NonEmptyChildren,
    AlreadyAttached,
    InconsistentIndex,
}

struct Entry {
    slot: usize,
    // No parent means a private, unadmitted detached record. It cannot be
    // read as a live block, serve as a parent or appear in a tree walk.
    parent: Option<Parent>,
}

#[derive(Clone, Copy)]
enum ParentSlot {
    Root,
    Group(usize),
}

// Internal removal plan, never a reusable caller-visible reservation.
// The descending physical slot order keeps remaining original removal slots
// stable. Each possible tail relocation is computed and checked before the
// first mutation; the receipt order is separately the semantic preorder.
struct RemovalStep {
    slot: usize,
    ordinal: usize,
    moved: Option<(BlockId, Entry)>,
}
struct RemovalPlan {
    parent: Parent,
    parent_slot: ParentSlot,
    index: usize,
    ids: Vec<BlockId>,
    steps: Vec<RemovalStep>,
}

pub(crate) struct RemovedSubtree {
    pub(crate) parent: Parent,
    pub(crate) index: usize,
    pub(crate) blocks: Vec<Block>,
}

/// Exact-indexed block construction store.
///
/// Block vector slots are internal storage addresses, not logical positions,
/// portable IDs, or exposed indexes. Lookup uses the hash index, not a tree
/// scan or a neighboring slot. Semantic iteration follows only root and
/// immediate child lists, independent of hash or insertion order.
#[derive(Default)]
pub struct BlockStore {
    root_child_ids: Vec<BlockId>,
    blocks: Vec<Block>,
    by_id: HashMap<BlockId, Entry>,
}

impl BlockStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Look up one live block by its exact identity. No detached record or
    /// virtual root is an editable block.
    pub fn lookup(&self, id: &BlockId) -> Result<&Block, LookupError> {
        let entry = self.live_entry(id)?;
        self.blocks
            .get(entry.slot)
            .ok_or(LookupError::InconsistentIndex)
    }

    /// Return the exact typed parent, or a structured miss for a nonlive ID.
    pub fn parent_of(&self, id: &BlockId) -> Result<&Parent, LookupError> {
        self.live_entry(id)?
            .parent
            .as_ref()
            .ok_or(LookupError::InconsistentIndex)
    }

    pub fn root_child_ids(&self) -> &[BlockId] {
        &self.root_child_ids
    }

    /// Direct access to the ordered immediate child list. Text blocks have
    /// an empty list; an unknown or detached parent is never retargeted.
    pub fn ordered_children(&self, parent: &Parent) -> Result<&[BlockId], LookupError> {
        match parent {
            Parent::Root => Ok(&self.root_child_ids),
            Parent::Block(id) => Ok(self.lookup(id)?.child_ids()),
        }
    }

    /// Walk only live blocks in semantic depth-first preorder, without
    /// following hash-table or storage-vector order. The explicit traversal
    /// is iterative; no partial walk is returned on a broken index.
    pub fn ordered_walk(&self) -> Result<Vec<&Block>, LookupError> {
        let mut stack: Vec<_> = self.root_child_ids.iter().rev().collect();
        let mut ordered = Vec::new();
        while let Some(id) = stack.pop() {
            if ordered.len() >= self.blocks.len() {
                return Err(LookupError::InconsistentIndex);
            }
            let block = self.lookup(id)?;
            ordered.push(block);
            stack.extend(block.child_ids().iter().rev());
        }
        Ok(ordered)
    }

    /// Stage an unseen, single detached block. It is intentionally invisible
    /// to lookup and ordered walk until explicitly attached to a live parent.
    /// Subtree admission is not a storage shortcut; use the complete document
    /// constructor for an already linked tree.
    pub fn stage_detached(&mut self, block: Block) -> Result<(), StoreError> {
        self.validate_new_block(&block)?;
        let id = block.id().clone();
        let slot = self.blocks.len();
        self.blocks.push(block);
        self.by_id.insert(id, Entry { slot, parent: None });
        Ok(())
    }

    // The admitted structural stage shares construction validation without
    // acquiring an editable slot or mutating the store. Stage-level schema,
    // prospective depth and resource accounting are separate preflights.
    pub(crate) fn preflight_insertion(
        &self,
        parent: &Parent,
        child_index: usize,
        block: &Block,
    ) -> Result<(), StoreError> {
        self.validate_new_block(block)?;
        self.validated_parent_slot(parent, child_index)?;
        Ok(())
    }

    /// Insert an unseen single block at an explicit position in a live
    /// parent's ordered child list. A new empty group can receive children
    /// later. All ordinary validation errors occur before changing the index
    /// or lists; there is no implicit attachment after a refused insertion.
    pub fn insert(
        &mut self,
        parent: Parent,
        child_index: usize,
        block: Block,
    ) -> Result<(), StoreError> {
        self.validate_new_block(&block)?;
        let parent_slot = self.validated_parent_slot(&parent, child_index)?;
        let id = block.id().clone();
        let slot = self.blocks.len();
        let children = children_mut(parent_slot, &mut self.root_child_ids, &mut self.blocks)?;
        children.insert(child_index, id.clone());
        self.blocks.push(block);
        self.by_id.insert(
            id,
            Entry {
                slot,
                parent: Some(parent),
            },
        );
        Ok(())
    }

    /// Internal compound split application for the admitted structural stage.
    /// Recheck current identity, source/part shape, parent and insertion slot
    /// before acquiring a mutable child list; no caller-visible prepared token
    /// and no ordinary typed failure after the first mutation. Schema, exact
    /// mark construction and incremental resource accounting are the stage's
    /// responsibilities, not a public bypass on this store.
    pub(crate) fn replace_leaf_and_insert_sibling(
        &mut self,
        original_id: &BlockId,
        parent: Parent,
        second_index: usize,
        first: Block,
        second: Block,
    ) -> Result<(), StoreError> {
        let entry = self.live_entry(original_id).map_err(StoreError::Lookup)?;
        let old_slot = entry.slot;
        if entry.parent.as_ref() != Some(&parent) {
            return Err(StoreError::InconsistentIndex);
        }
        let original = &self.blocks[old_slot];
        if first.id() != original_id
            || first.block_type() != original.block_type()
            || second.block_type() != original.block_type()
            || first.properties() != original.properties()
            || second.properties() != original.properties()
            || !original.child_ids().is_empty()
            || !first.child_ids().is_empty()
            || !second.child_ids().is_empty()
        {
            return Err(StoreError::InconsistentIndex);
        }
        let source_text = original.text().ok_or(StoreError::InconsistentIndex)?;
        let first_text = first.text().ok_or(StoreError::InconsistentIndex)?;
        let second_text = second.text().ok_or(StoreError::InconsistentIndex)?;
        if first_text.len().checked_add(second_text.len()) != Some(source_text.len())
            || !source_text.starts_with(first_text)
            || !source_text.ends_with(second_text)
        {
            return Err(StoreError::InconsistentIndex);
        }
        self.validate_new_block(&second)?;
        let parent_slot = self.validated_parent_slot(&parent, second_index)?;
        let first_index = second_index
            .checked_sub(1)
            .ok_or(StoreError::InvalidChildIndex)?;
        let children = self.ordered_children(&parent).map_err(StoreError::Lookup)?;
        if children.get(first_index) != Some(original_id) {
            return Err(StoreError::InvalidChildIndex);
        }
        let second_id = second.id().clone();
        let second_slot = self.blocks.len();
        // The last fallible access precedes mutation. The original is a
        // checked text slot, so cannot be the group owning this child list.
        let children = children_mut(parent_slot, &mut self.root_child_ids, &mut self.blocks)?;
        children.insert(second_index, second_id.clone());
        self.blocks[old_slot] = first;
        self.blocks.push(second);
        self.by_id.insert(
            second_id,
            Entry {
                slot: second_slot,
                parent: Some(parent),
            },
        );
        Ok(())
    }

    /// Move one admitted subtree without relocating its records or
    /// recreating identities. Check exact source/destination child lists,
    /// post-detach index, ancestry and candidate depth before mutating
    /// either list or the moved root's indexed parent.
    pub(crate) fn move_subtree_checked(
        &mut self,
        id: &BlockId,
        destination_parent: Parent,
        destination_index: usize,
    ) -> Result<MovePlacement, MoveError> {
        let source_parent = self
            .live_entry(id)?
            .parent
            .as_ref()
            .ok_or(StoreError::InconsistentIndex)?
            .clone();
        let source_children = self.ordered_children(&source_parent)?;
        let source_index = move_source_position(source_children, id)?;
        let source_slot = self.validated_parent_slot(&source_parent, source_index)?;
        let (destination_slot, destination_count) =
            self.parent_slot_and_count(&destination_parent)?;

        let same_parent = source_parent == destination_parent;
        if !same_parent && self.ordered_children(&destination_parent)?.contains(id) {
            // This cannot occur in a correctly admitted tree.
            return Err(StoreError::InconsistentIndex.into());
        }

        // CORE-003 orders valid target/topology before position and
        // projected quotas. A known candidate cycle must not be concealed
        // by a simultaneous bad destination index.
        let destination_depth = self.move_destination_depth(id, &destination_parent)?;
        let post_detach_len = if same_parent {
            // A pre-removal end index is not automatically clamped.
            destination_count
                .checked_sub(1)
                .ok_or(StoreError::InconsistentIndex)?
        } else {
            destination_count
        };
        if destination_index > post_detach_len {
            return Err(StoreError::InvalidChildIndex.into());
        }
        if !same_parent {
            let subtree_height = self.move_subtree_height(id)?;
            destination_depth
                .checked_add(subtree_height)
                .filter(|&depth| depth <= MAX_TREE_DEPTH)
                .ok_or(ModelError::TreeDepthExceeded)?;
        }
        let placement = MovePlacement {
            source_parent: source_parent.clone(),
            source_index,
            destination_parent: destination_parent.clone(),
            destination_index,
            changed: !same_parent || source_index != destination_index,
        };
        if !placement.changed {
            return Ok(placement);
        }

        if same_parent {
            // The same list is acquired once and reordered using the
            // already checked post-removal position. The parent index
            // entry doesn't change.
            let children = children_mut(source_slot, &mut self.root_child_ids, &mut self.blocks)?;
            let moved = children.remove(source_index);
            children.insert(destination_index, moved);
        } else {
            let entry = self
                .by_id
                .get_mut(id)
                .ok_or(StoreError::InconsistentIndex)?;
            if entry.parent.as_ref() != Some(&source_parent) {
                return Err(StoreError::InconsistentIndex.into());
            }
            // Acquire both distinct mutable lists before either is changed.
            // Source and destination are validated, so no fallible ordinary
            // validation step is needed after we remove a child.
            let (source, destination) = move_children_pair_mut(
                source_slot,
                destination_slot,
                &mut self.root_child_ids,
                &mut self.blocks,
            )?;
            let moved = source.remove(source_index);
            destination.insert(destination_index, moved);
            entry.parent = Some(destination_parent);
        }
        Ok(placement)
    }

    // Follow the current destination ancestry, detecting a move into self
    // or an existing descendant before checking the candidate depth.
    // Stage topology is already valid; cap even a broken internal path.
    fn move_destination_depth(
        &self,
        moved: &BlockId,
        destination: &Parent,
    ) -> Result<usize, MoveError> {
        let mut depth = 0usize; // virtual root depth zero
        let mut cursor = destination;
        while let Parent::Block(id) = cursor {
            if id == moved {
                return Err(ModelError::Cycle.into());
            }
            depth = depth
                .checked_add(1)
                .filter(|&value| value <= MAX_TREE_DEPTH)
                .ok_or(StoreError::InconsistentIndex)?;
            cursor = self.parent_of(id)?;
        }
        Ok(depth)
    }

    // The deepest descendant matters, not merely the moved root. Traverse
    // only that subtree with an explicit bounded stack and exact index
    // relationships. A same-parent reorder does not need this traversal.
    fn move_subtree_height(&self, id: &BlockId) -> Result<usize, MoveError> {
        let mut pending = vec![(self.lookup(id)?, 1usize)];
        let mut scheduled = 1usize;
        let mut seen = HashSet::new();
        let mut height = 0;
        while let Some((block, depth)) = pending.pop() {
            if !seen.insert(block.id()) || depth > MAX_TREE_DEPTH {
                return Err(StoreError::InconsistentIndex.into());
            }
            height = height.max(depth);
            scheduled = scheduled
                .checked_add(block.child_ids().len())
                .filter(|&count| count <= MAX_BLOCK_COUNT)
                .ok_or(StoreError::InconsistentIndex)?;
            let child_depth = depth.checked_add(1).ok_or(StoreError::InconsistentIndex)?;
            for child in block.child_ids().iter().rev() {
                if !matches!(self.parent_of(child)?, Parent::Block(parent) if parent == block.id())
                {
                    return Err(StoreError::InconsistentIndex.into());
                }
                pending.push((self.lookup(child)?, child_depth));
            }
        }
        Ok(height)
    }

    /// Attach a previously staged single detached block exactly once. This
    /// cannot move an already attached block or use a detached parent. A
    /// failed attachment keeps the detached record unadmitted.
    pub fn attach_detached(
        &mut self,
        parent: Parent,
        child_index: usize,
        id: &BlockId,
    ) -> Result<(), StoreError> {
        let entry = self.entry(id).map_err(StoreError::Lookup)?;
        if entry.parent.is_some() {
            return Err(StoreError::AlreadyAttached);
        }
        let parent_slot = self.validated_parent_slot(&parent, child_index)?;
        // Acquire both mutable locations before changing either one.
        let entry = self
            .by_id
            .get_mut(id)
            .ok_or(StoreError::InconsistentIndex)?;
        let children = children_mut(parent_slot, &mut self.root_child_ids, &mut self.blocks)?;
        children.insert(child_index, id.clone());
        entry.parent = Some(parent);
        Ok(())
    }

    /// Internally preflight one exact indexed subtree and all physical tail
    /// slot repairs. No document-wide copy, unbounded recursion, or traversal
    /// of unrelated descendants. The stage computes its own resource totals
    /// on the immutable checked IDs before a mutation can occur.
    fn plan_subtree_removal(&self, target: &BlockId) -> Result<RemovalPlan, StoreError> {
        let target_entry = self.live_entry(target).map_err(StoreError::Lookup)?;
        let parent = target_entry
            .parent
            .as_ref()
            .ok_or(StoreError::InconsistentIndex)?
            .clone();
        let siblings = self.ordered_children(&parent).map_err(StoreError::Lookup)?;
        let index = siblings
            .iter()
            .position(|id| id == target)
            .ok_or(StoreError::InconsistentIndex)?;
        if siblings[index + 1..].iter().any(|id| id == target) {
            return Err(StoreError::InconsistentIndex);
        }
        let parent_slot = self.validated_parent_slot(&parent, index)?;

        let mut pending = vec![(target, None)];
        let mut seen_slots = HashSet::new();
        let mut ids = Vec::new();
        let mut slots = Vec::new();
        while let Some((id, expected_parent)) = pending.pop() {
            let entry = self.live_entry(id).map_err(StoreError::Lookup)?;
            if let Some(expected) = expected_parent
                && !matches!(entry.parent.as_ref(), Some(Parent::Block(actual)) if actual == expected)
            {
                return Err(StoreError::InconsistentIndex);
            }
            if !seen_slots.insert(entry.slot) {
                return Err(StoreError::InconsistentIndex);
            }
            let block = &self.blocks[entry.slot]; // entry checked exact id and slot
            let ordinal = ids.len();
            ids.push(id.clone());
            slots.push((entry.slot, ordinal));
            // An admitted tree cannot have more pending and visited nodes
            // than occupied slots. Fail before expanding malformed fanout.
            if pending
                .len()
                .checked_add(block.child_ids().len())
                .and_then(|count| count.checked_add(ids.len()))
                .is_none_or(|count| count > self.blocks.len())
            {
                return Err(StoreError::InconsistentIndex);
            }
            pending.extend(
                block
                    .child_ids()
                    .iter()
                    .rev()
                    .map(|child| (child, Some(block.id()))),
            );
        }

        // Simulate swaps of tail slots into descending removal slots. The
        // virtual map stores only relocated original slot numbers, not a
        // copy of all records or of their payloads. Check every moved
        // survivor's original exact index before any mutation. A survivor
        // can relocate more than once as the tail shrinks; its parent is
        // copied unchanged from the original validated entry.
        slots.sort_unstable_by_key(|entry| std::cmp::Reverse(entry.0));
        let mut relocated = HashMap::new();
        let mut length = self.blocks.len();
        let mut steps = Vec::with_capacity(slots.len());
        for (slot, ordinal) in slots {
            let tail = length.checked_sub(1).ok_or(StoreError::InconsistentIndex)?;
            if slot > tail || relocated.remove(&slot).is_some() {
                return Err(StoreError::InconsistentIndex);
            }
            let moved = if slot == tail {
                None
            } else {
                let source = relocated.remove(&tail).unwrap_or(tail);
                if seen_slots.contains(&source) {
                    return Err(StoreError::InconsistentIndex);
                }
                let block = self
                    .blocks
                    .get(source)
                    .ok_or(StoreError::InconsistentIndex)?;
                let entry = self.entry(block.id()).map_err(StoreError::Lookup)?;
                if entry.slot != source {
                    return Err(StoreError::InconsistentIndex);
                }
                relocated.insert(slot, source);
                Some((
                    block.id().clone(),
                    Entry {
                        slot,
                        parent: entry.parent.clone(),
                    },
                ))
            };
            steps.push(RemovalStep {
                slot,
                ordinal,
                moved,
            });
            length -= 1;
        }
        Ok(RemovalPlan {
            parent,
            parent_slot,
            index,
            ids,
            steps,
        })
    }

    /// Checked removal is available only inside the structural-stage owner.
    /// The preflight callback borrows immutable store and exact planned IDs;
    /// it cannot mutate an index or publish an edit. All ordinary fallible
    /// lookups, accounting, target/index checks and planned slot repairs run
    /// before detaching any child. Removed records are moved, not copied.
    pub(crate) fn remove_subtree_checked<T, E>(
        &mut self,
        target: &BlockId,
        check: impl FnOnce(&Self, &[BlockId]) -> Result<T, E>,
    ) -> Result<(RemovedSubtree, T), E>
    where
        E: From<StoreError>,
    {
        let plan = self.plan_subtree_removal(target).map_err(E::from)?;
        let checked = check(self, &plan.ids)?;
        let RemovalPlan {
            parent,
            parent_slot,
            index,
            ids,
            steps,
        } = plan;
        let mut removed = Vec::with_capacity(steps.len());
        let children = children_mut(parent_slot, &mut self.root_child_ids, &mut self.blocks)
            .map_err(E::from)?;
        if children.get(index) != Some(target) {
            return Err(E::from(StoreError::InconsistentIndex));
        }

        // No ordinary typed failure after this point. Each removal slot was
        // checked, is unique, and descends; every moved tail survivor has
        // already been verified against its original entry. The simulated
        // replacement retains exact parent and updates only its slot.
        children.remove(index);
        for step in steps {
            let block = self.blocks.swap_remove(step.slot);
            debug_assert_eq!(block.id(), &ids[step.ordinal]);
            let previous = self.by_id.remove(block.id());
            debug_assert!(previous.is_some());
            if let Some((id, entry)) = step.moved {
                debug_assert_eq!(self.blocks.get(step.slot).map(Block::id), Some(&id));
                let previous = self.by_id.insert(id, entry);
                debug_assert!(previous.is_some());
            }
            removed.push((step.ordinal, block));
        }
        removed.sort_unstable_by_key(|(ordinal, _)| *ordinal);
        let blocks = removed.into_iter().map(|(_, block)| block).collect();
        Ok((
            RemovedSubtree {
                parent,
                index,
                blocks,
            },
            checked,
        ))
    }

    fn entry(&self, id: &BlockId) -> Result<&Entry, LookupError> {
        let entry = self.by_id.get(id).ok_or(LookupError::UnknownBlock)?;
        let block = self
            .blocks
            .get(entry.slot)
            .ok_or(LookupError::InconsistentIndex)?;
        if block.id() != id {
            return Err(LookupError::InconsistentIndex);
        }
        Ok(entry)
    }

    fn live_entry(&self, id: &BlockId) -> Result<&Entry, LookupError> {
        let entry = self.entry(id)?;
        if entry.parent.is_none() {
            return Err(LookupError::DetachedBlock);
        }
        Ok(entry)
    }

    /// The existing exact index includes both live and privately detached
    /// records. Structural-stage fresh-ID checks reuse this rule rather than
    /// a lookup that could misread a detached record as unused.
    pub(crate) fn check_fresh_id(&self, id: &BlockId) -> Result<(), StoreError> {
        if self.by_id.contains_key(id) {
            return Err(StoreError::DuplicateBlockId);
        }
        Ok(())
    }

    fn validate_new_block(&self, block: &Block) -> Result<(), StoreError> {
        self.check_fresh_id(block.id())?;
        if !block.child_ids().is_empty() {
            return Err(StoreError::NonEmptyChildren);
        }
        Ok(())
    }

    // Parent target/type validation without interpretation of a supplied
    // position. A staged move can check its candidate ancestry first;
    // construction insertion/attachment retain the same position check.
    fn parent_slot_and_count(&self, parent: &Parent) -> Result<(ParentSlot, usize), StoreError> {
        match parent {
            Parent::Root => Ok((ParentSlot::Root, self.root_child_ids.len())),
            Parent::Block(id) => {
                let entry = self.live_entry(id).map_err(StoreError::Lookup)?;
                let block = &self.blocks[entry.slot];
                if block.block_type() != BlockType::Group {
                    return Err(StoreError::NonGroupParent);
                }
                Ok((ParentSlot::Group(entry.slot), block.child_ids().len()))
            }
        }
    }

    fn validated_parent_slot(
        &self,
        parent: &Parent,
        child_index: usize,
    ) -> Result<ParentSlot, StoreError> {
        let (slot, child_count) = self.parent_slot_and_count(parent)?;
        if child_index > child_count {
            return Err(StoreError::InvalidChildIndex);
        }
        Ok(slot)
    }

    /// Build the persistent index for an already validated complete tree in
    /// semantic preorder. This is private to model admission: no detached
    /// records or arbitrary unreviewed row order can enter a live snapshot.
    pub(crate) fn from_validated_order(
        root_child_ids: Vec<BlockId>,
        blocks: Vec<Block>,
    ) -> Result<Self, ModelError> {
        let mut by_id = HashMap::with_capacity(blocks.len());
        for (slot, block) in blocks.iter().enumerate() {
            if by_id
                .insert(block.id().clone(), Entry { slot, parent: None })
                .is_some()
            {
                return Err(ModelError::DuplicateBlockId);
            }
        }
        for id in &root_child_ids {
            set_parent(&mut by_id, id, Parent::Root)?;
        }
        for block in &blocks {
            for child in block.child_ids() {
                set_parent(&mut by_id, child, Parent::Block(block.id().clone()))?;
            }
        }
        if by_id.values().any(|entry| entry.parent.is_none()) {
            return Err(ModelError::UnreachableBlock);
        }
        Ok(Self {
            root_child_ids,
            blocks,
            by_id,
        })
    }

    // Only the immutable model snapshot calls this, after construction via
    // from_validated_order and without any mutable store access thereafter.
    // A mutable construction store must instead use ordered_walk.
    pub(crate) fn preordered_snapshot_blocks(&self) -> &[Block] {
        &self.blocks
    }
}

fn set_parent(
    index: &mut HashMap<BlockId, Entry>,
    id: &BlockId,
    parent: Parent,
) -> Result<(), ModelError> {
    let entry = index.get_mut(id).ok_or(ModelError::MissingBlock)?;
    if entry.parent.is_some() {
        return Err(ModelError::InvalidParent);
    }
    entry.parent = Some(parent);
    Ok(())
}

fn children_mut<'a>(
    slot: ParentSlot,
    roots: &'a mut Vec<BlockId>,
    blocks: &'a mut [Block],
) -> Result<&'a mut Vec<BlockId>, StoreError> {
    match slot {
        ParentSlot::Root => Ok(roots),
        ParentSlot::Group(index) => move_group_children_mut(blocks, index),
    }
}

// Only the exact indexed source ID may be moved; no neighboring fallback
// or ambiguous source occurrence even if an internal list were inconsistent.
fn move_source_position(children: &[BlockId], id: &BlockId) -> Result<usize, StoreError> {
    let mut matches = children
        .iter()
        .enumerate()
        .filter_map(|(index, child)| (child == id).then_some(index));
    let index = matches.next().ok_or(StoreError::InconsistentIndex)?;
    if matches.next().is_some() {
        return Err(StoreError::InconsistentIndex);
    }
    Ok(index)
}

fn move_group_children_mut(
    blocks: &mut [Block],
    index: usize,
) -> Result<&mut Vec<BlockId>, StoreError> {
    blocks
        .get_mut(index)
        .and_then(Block::group_child_ids_mut)
        .ok_or(StoreError::InconsistentIndex)
}

// Borrow distinct lists simultaneously without unsafe or copying the store.
// Same-parent movement is handled separately as one list.
fn move_children_pair_mut<'a>(
    source: ParentSlot,
    destination: ParentSlot,
    roots: &'a mut Vec<BlockId>,
    blocks: &'a mut [Block],
) -> Result<(&'a mut Vec<BlockId>, &'a mut Vec<BlockId>), StoreError> {
    match (source, destination) {
        (ParentSlot::Root, ParentSlot::Group(to)) => {
            Ok((roots, move_group_children_mut(blocks, to)?))
        }
        (ParentSlot::Group(from), ParentSlot::Root) => {
            Ok((move_group_children_mut(blocks, from)?, roots))
        }
        (ParentSlot::Group(from), ParentSlot::Group(to)) if from < to && to < blocks.len() => {
            let (left, right) = blocks.split_at_mut(to);
            Ok((
                move_group_children_mut(left, from)?,
                move_group_children_mut(right, 0)?,
            ))
        }
        (ParentSlot::Group(from), ParentSlot::Group(to)) if to < from && from < blocks.len() => {
            let (left, right) = blocks.split_at_mut(from);
            Ok((
                move_group_children_mut(right, 0)?,
                move_group_children_mut(left, to)?,
            ))
        }
        _ => Err(StoreError::InconsistentIndex),
    }
}

#[cfg(test)]
mod removal_controls {
    use super::*;

    fn bid(value: &str) -> BlockId {
        BlockId::new(value).unwrap()
    }
    fn small_store() -> BlockStore {
        let mut store = BlockStore::new();
        store
            .insert(Parent::Root, 0, Block::group(bid("G"), vec![]))
            .unwrap();
        store
            .insert(
                Parent::Block(bid("G")),
                0,
                Block::paragraph(bid("P"), "payload".into()),
            )
            .unwrap();
        store
            .insert(
                Parent::Root,
                1,
                Block::paragraph(bid("keep"), "keep".into()),
            )
            .unwrap();
        store
    }

    #[test]
    fn caller_preflight_failure_leaves_every_slot_and_parent_untouched() {
        let mut store = small_store();
        let result = store.remove_subtree_checked(&bid("G"), |view, ids| {
            assert_eq!(ids, &[bid("G"), bid("P")]);
            assert_eq!(view.lookup(&bid("P")).unwrap().text(), Some("payload"));
            Err::<(), _>(StoreError::InconsistentIndex)
        });
        assert!(matches!(result, Err(StoreError::InconsistentIndex)));
        assert_eq!(store.root_child_ids(), &[bid("G"), bid("keep")]);
        assert_eq!(
            store.ordered_children(&Parent::Block(bid("G"))).unwrap(),
            &[bid("P")]
        );
        assert_eq!(store.by_id.get(&bid("P")).unwrap().slot, 1);
        assert_eq!(store.parent_of(&bid("P")), Ok(&Parent::Block(bid("G"))));
        assert_eq!(store.lookup(&bid("keep")).unwrap().text(), Some("keep"));
    }

    #[test]
    fn inconsistent_tail_slot_refuses_before_detachment_or_callback() {
        let mut store = small_store();
        // Synthetic impossible index: the tail survivor's index slot no
        // longer identifies its own record. Removal must preflight this
        // repair, not detach the selected group before finding the error.
        store.by_id.get_mut(&bid("keep")).unwrap().slot = 0;
        let mut checked = false;
        let result = store.remove_subtree_checked(&bid("G"), |_, _| {
            checked = true;
            Ok::<(), StoreError>(())
        });
        assert!(matches!(
            result,
            Err(StoreError::Lookup(LookupError::InconsistentIndex))
        ));
        assert!(!checked);
        assert_eq!(store.root_child_ids(), &[bid("G"), bid("keep")]);
        assert_eq!(
            store.ordered_children(&Parent::Block(bid("G"))).unwrap(),
            &[bid("P")]
        );
        assert_eq!(
            store.blocks.iter().map(Block::id).collect::<Vec<_>>(),
            vec![&bid("G"), &bid("P"), &bid("keep")]
        );
        assert_eq!(store.by_id.get(&bid("keep")).unwrap().slot, 0);
        assert_eq!(store.by_id.len(), 3);
    }
}
