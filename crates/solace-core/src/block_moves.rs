//! Staged subtree movement facts and bounded local refusal reasons.
//!
//! One move keeps the exact existing block identities/text/marks/properties
//! and changes only the moved root's parent and immediate child order. The
//! destination index addresses its post-detach list. This is a provisional
//! edit fact, not a committed revision/change set, history or host authority.

use crate::{
    Revision,
    block_schema::SchemaError,
    block_store::{LookupError, Parent, StoreError},
    model::{BlockId, DocumentId, ModelError},
};

/// The virtual root is explicitly not a movable block. An ordinary block
/// whose opaque identity is "root" is still an ordinary Block target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MoveTarget {
    Root,
    Block(BlockId),
}

/// Structured local validation reasons without caller payload diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoveError {
    RootTarget,
    /// Exact ID previously removed in this same uncommitted stage.
    DeletedBlock,
    Store(StoreError),
    Model(ModelError),
    Schema(SchemaError),
}

impl From<StoreError> for MoveError {
    fn from(value: StoreError) -> Self {
        Self::Store(value)
    }
}
impl From<LookupError> for MoveError {
    fn from(value: LookupError) -> Self {
        StoreError::Lookup(value).into()
    }
}
impl From<ModelError> for MoveError {
    fn from(value: ModelError) -> Self {
        Self::Model(value)
    }
}
impl From<SchemaError> for MoveError {
    fn from(value: SchemaError) -> Self {
        Self::Schema(value)
    }
}

/// Exact observed staged placement, not a publishable transaction result.
/// A same-parent move to its current post-detach index is explicitly
/// unchanged. The starting document revision is not advanced by this call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MoveReceipt {
    pub document_id: DocumentId,
    pub base_revision: Revision,
    pub block_id: BlockId,
    pub source_parent: Parent,
    pub source_index: usize,
    pub destination_parent: Parent,
    pub destination_index: usize,
    pub changed: bool,
}

/// Private store-to-stage result. No independently reusable mutation token.
pub(crate) struct MovePlacement {
    pub(crate) source_parent: Parent,
    pub(crate) source_index: usize,
    pub(crate) destination_parent: Parent,
    pub(crate) destination_index: usize,
    pub(crate) changed: bool,
}
