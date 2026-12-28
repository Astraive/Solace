//! Staged, exact subtree deletion and recovery material (CORE-015).
//!
//! A deletion is an operation on the private indexed structural stage, not
//! on an admitted immutable snapshot. It removes live records and preserves
//! the removed original payloads for the later history/transaction owner.
//! Neither a committed revision nor an inverse/restore operation is emitted.

use crate::{
    Revision,
    block_schema::SchemaError,
    block_store::{Parent, RemovedSubtree, StoreError},
    model::{Block, BlockId, DocumentId},
};

/// A typed root selector can be refused explicitly; a real block whose
/// opaque ID happens to spell "root" remains a different logical identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeletionTarget {
    Root,
    Block(BlockId),
}

/// Bounded internal reasons, not encoded diagnostic wire shapes. Deleted
/// means removed in this same provisional draft; historic lineage lookup
/// remains the responsibility of the later identity/history owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeletionError {
    RootSentinel,
    DeletedBlock,
    Store(StoreError),
    Schema(SchemaError),
    CounterInconsistent,
}

impl From<StoreError> for DeletionError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}
impl From<SchemaError> for DeletionError {
    fn from(error: SchemaError) -> Self {
        Self::Schema(error)
    }
}

/// Owned, exact semantic recovery material from one admitted stage deletion.
/// Removed records are in semantic preorder, with original internal child
/// lists, properties, scalar text and checked marks. Parent and sibling
/// position describe the original attachment, not a permission to restore.
/// History must revalidate intent against its current expected revision.
pub struct DeletionReceipt {
    document_id: DocumentId,
    base_revision: Revision,
    original_parent: Parent,
    original_index: usize,
    removed_blocks: Vec<Block>,
}

impl DeletionReceipt {
    pub(crate) fn from_removed(
        document_id: DocumentId,
        base_revision: Revision,
        removed: RemovedSubtree,
    ) -> Self {
        Self {
            document_id,
            base_revision,
            original_parent: removed.parent,
            original_index: removed.index,
            removed_blocks: removed.blocks,
        }
    }
    pub fn document_id(&self) -> &DocumentId {
        &self.document_id
    }
    pub const fn base_revision(&self) -> Revision {
        self.base_revision
    }
    pub fn original_parent(&self) -> &Parent {
        &self.original_parent
    }
    pub const fn original_index(&self) -> usize {
        self.original_index
    }
    pub fn removed_blocks(&self) -> &[Block] {
        &self.removed_blocks
    }
    pub fn removed_ids(&self) -> impl ExactSizeIterator<Item = &BlockId> {
        self.removed_blocks.iter().map(Block::id)
    }
}
