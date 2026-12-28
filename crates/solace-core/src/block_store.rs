//! Block identity index and ordered-child access.
//!
//! This construction store uses an exact typed ID-to-slot index and separate
//! ordered child lists. It is not a document transaction API: a new detached
//! record can be attached once, but moves, removal, editing, history, resource
//! admission and durable state are separate engine decisions.

use crate::model::{Block, BlockId, BlockType, ModelError};
use std::collections::HashMap;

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

    fn validate_new_block(&self, block: &Block) -> Result<(), StoreError> {
        if self.by_id.contains_key(block.id()) {
            return Err(StoreError::DuplicateBlockId);
        }
        if !block.child_ids().is_empty() {
            return Err(StoreError::NonEmptyChildren);
        }
        Ok(())
    }

    fn validated_parent_slot(
        &self,
        parent: &Parent,
        child_index: usize,
    ) -> Result<ParentSlot, StoreError> {
        let (slot, child_count) = match parent {
            Parent::Root => (ParentSlot::Root, self.root_child_ids.len()),
            Parent::Block(id) => {
                let entry = self.live_entry(id).map_err(StoreError::Lookup)?;
                let block = &self.blocks[entry.slot];
                if block.block_type() != BlockType::Group {
                    return Err(StoreError::NonGroupParent);
                }
                (ParentSlot::Group(entry.slot), block.child_ids().len())
            }
        };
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
        ParentSlot::Group(index) => blocks
            .get_mut(index)
            .and_then(Block::group_child_ids_mut)
            .ok_or(StoreError::InconsistentIndex),
    }
}
