//! Checked insertion into a provisional schema-bound structural stage.
//!
//! The immutable admitted base retains its exact rules, document identity
//! and revision. This stage owns an indexed draft, with no access from the
//! live snapshot and no revision/transaction publication, history, codec,
//! host authority or persistence operation. Initialize the draft once from
//! the admitted model. Individual insertions preflight only the candidate,
//! exact parent/position, bounded parent chain and incremental budgets;
//! they do not reserialize or copy the whole document per insert. The later
//! transaction engine owns the final staging strategy and publication.

use crate::{
    Revision,
    block_schema::{PropertyLimit, SchemaBoundSnapshot, SchemaError},
    block_store::{BlockStore, LookupError, Parent, StoreError},
    model::{
        Block, BlockId, DocumentId, MAX_BLOCK_TEXT_BYTES, MAX_DOCUMENT_TEXT_BYTES, ModelError,
    },
    tree_validation::{MAX_BLOCK_COUNT, MAX_TREE_DEPTH},
};
use std::sync::Arc;

/// Structured local insertion refusal; no caller-supplied diagnostic data
/// and no accepted revision or partial block. Existing model/store/schema
/// reasons keep their meaning, without defining a wire error ABI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InsertionError {
    Store(StoreError),
    Model(ModelError),
    Schema(SchemaError),
}

impl From<StoreError> for InsertionError {
    fn from(value: StoreError) -> Self {
        Self::Store(value)
    }
}
impl From<ModelError> for InsertionError {
    fn from(value: ModelError) -> Self {
        Self::Model(value)
    }
}
impl From<SchemaError> for InsertionError {
    fn from(value: SchemaError) -> Self {
        Self::Schema(value)
    }
}

#[derive(Clone, Copy, Default)]
struct Totals {
    live_blocks: usize,
    text_bytes: usize,
    property_bytes: usize,
}

impl Totals {
    // Candidate accounting is detached from actual mutation. Cumulative
    // property accounting uses CORE-009's validated exact typed record charge,
    // not a second schema table or transport-byte estimate.
    fn with_record(self, text_bytes: usize, property_bytes: usize) -> Result<Self, InsertionError> {
        let live_blocks = self
            .live_blocks
            .checked_add(1)
            .filter(|&count| count <= MAX_BLOCK_COUNT)
            .ok_or(ModelError::BlockCountExceeded)?;
        if text_bytes > MAX_BLOCK_TEXT_BYTES {
            return Err(ModelError::BlockTextBytesExceeded.into());
        }
        let text_bytes = self
            .text_bytes
            .checked_add(text_bytes)
            .filter(|&count| count <= MAX_DOCUMENT_TEXT_BYTES)
            .ok_or(ModelError::DocumentTextBytesExceeded)?;
        let property_limit = PropertyLimit::DocumentPropertyBytes;
        let property_bytes = self
            .property_bytes
            .checked_add(property_bytes)
            .filter(|&count| count <= property_limit.maximum())
            .ok_or(SchemaError::LimitExceeded(property_limit))?;
        Ok(Self {
            live_blocks,
            text_bytes,
            property_bytes,
        })
    }
}

/// A provisional insertion stage, initialized only from an admitted bound
/// snapshot. It keeps the original snapshot alive and exposes read-only
/// observations of the draft; there is no unrestricted mutable store or
/// schema rebind, existing-ID replacement, move/delete or commit API.
pub struct StructuralStage {
    base: Arc<SchemaBoundSnapshot>,
    store: BlockStore,
    totals: Totals,
}

impl StructuralStage {
    /// Initialize from the exact retained schema and canonical root/tree.
    /// Copy records once into the draft owned by this stage. This is not a
    /// promise of a final copy-on-write transaction strategy.
    pub fn from_snapshot(base: Arc<SchemaBoundSnapshot>) -> Result<Self, InsertionError> {
        let model = base.model();
        let mut totals = Totals::default();
        for block in model.blocks() {
            let property_bytes = base.bound_schema().validate_known_block(block)?;
            totals = totals.with_record(block.text().map_or(0, str::len), property_bytes)?;
        }
        let store = BlockStore::from_validated_order(
            model.root_child_ids().to_vec(),
            model.blocks().to_vec(),
        )?;
        Ok(Self {
            base,
            store,
            totals,
        })
    }

    pub fn document_id(&self) -> &DocumentId {
        self.base.model().document_id()
    }

    /// The admitted starting revision, not a committed edit result.
    pub fn base_revision(&self) -> Revision {
        self.base.revision()
    }

    pub fn live_block_count(&self) -> usize {
        self.totals.live_blocks
    }

    pub fn total_text_bytes(&self) -> usize {
        self.totals.text_bytes
    }

    /// Logical property accounting of the exact admitted schema rules.
    pub fn total_property_bytes(&self) -> usize {
        self.totals.property_bytes
    }

    pub fn lookup(&self, id: &BlockId) -> Result<&Block, LookupError> {
        self.store.lookup(id)
    }

    pub fn parent_of(&self, id: &BlockId) -> Result<&Parent, LookupError> {
        self.store.parent_of(id)
    }

    pub fn root_child_ids(&self) -> &[BlockId] {
        self.store.root_child_ids()
    }

    pub fn ordered_children(&self, parent: &Parent) -> Result<&[BlockId], LookupError> {
        self.store.ordered_children(parent)
    }

    pub fn ordered_walk(&self) -> Result<Vec<&Block>, LookupError> {
        self.store.ordered_walk()
    }

    // The stage starts from a valid tree and only admits new single records.
    // Its indexed ancestor walk is bounded by the structural depth profile,
    // not a full preorder scan; no unbounded walk on a broken parent index.
    fn check_insert_depth(&self, parent: &Parent) -> Result<(), InsertionError> {
        let mut prospective_depth = 1usize; // virtual root depth 0
        let mut current = parent;
        while let Parent::Block(id) = current {
            prospective_depth = prospective_depth
                .checked_add(1)
                .filter(|&depth| depth <= MAX_TREE_DEPTH)
                .ok_or(ModelError::TreeDepthExceeded)?;
            current = self.store.parent_of(id).map_err(StoreError::Lookup)?;
        }
        Ok(())
    }

    /// Validate the candidate against the exact admitted schema, then
    /// target/identity/position and prospective depth/count/text/property
    /// budgets, without changing the draft. A legal child is a known single
    /// block (new groups have no children) under the typed virtual root or
    /// an admitted group. There is no detached-record reparenting or move.
    ///
    /// Update the index, immediate ordered child list and accounting only
    /// when every ordinary typed preflight succeeds; no reusable stale
    /// reservation or externally mutable stage is exposed.
    pub fn insert(
        &mut self,
        parent: Parent,
        index: usize,
        block: Block,
    ) -> Result<(), InsertionError> {
        let property_bytes = self.base.bound_schema().validate_known_block(&block)?;
        self.store.preflight_insertion(&parent, index, &block)?;
        self.check_insert_depth(&parent)?;
        let totals = self
            .totals
            .with_record(block.text().map_or(0, str::len), property_bytes)?;

        // Reuse the construction store's existing atomic indexed insertion.
        // It rechecks its own target/position preconditions; no external
        // mutation can interleave. Totals aren't installed on a store error.
        self.store.insert(parent, index, block)?;
        self.totals = totals;
        Ok(())
    }
}
