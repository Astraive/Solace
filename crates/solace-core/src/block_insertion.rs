//! Checked insertion, deletion and movement in a provisional schema-bound structural stage.
//!
//! The immutable admitted base retains its exact rules, document identity
//! and revision. This stage owns an indexed draft, with no access from the
//! live snapshot and no revision/transaction publication, history, codec,
//! host authority or persistence operation. Initialize the draft once from
//! the admitted model. Insertion preflights only its candidate, exact parent,
//! position, bounded parent chain and budgets. Deletion preflights its exact
//! subtree/attachment, slot repairs and checked accounting. Splitting
//! checks both text parts and their paired structural change; movement
//! checks current ancestry, post-detach position and prospective subtree
//! depth. Staged edits neither copy the whole document per operation nor
//! publish; the later transaction engine owns the final staging strategy.
//! IDs removed within this draft cannot
//! be recycled by ordinary insertion or splitting. Persisted lineage history/identity
//! allocation, including intentional restore, remains a separate concern.

use crate::{
    Revision,
    block_deletion::{DeletionError, DeletionReceipt, DeletionTarget},
    block_moves::{MoveError, MoveReceipt, MoveTarget},
    block_schema::{PropertyLimit, SchemaBoundSnapshot, SchemaError},
    block_split::{CheckedSplit, SplitError, SplitOutcome, split_known_block},
    block_store::{BlockStore, LookupError, Parent, StoreError},
    model::{
        Block, BlockId, BlockType, DocumentId, MAX_BLOCK_TEXT_BYTES, MAX_DOCUMENT_TEXT_BYTES,
        ModelError,
    },
    tree_validation::{MAX_BLOCK_COUNT, MAX_TREE_DEPTH},
};
use std::{collections::HashSet, sync::Arc};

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

/// A provisional structural stage, initialized only from an admitted bound
/// snapshot. It keeps the original snapshot alive and exposes read-only
/// observations of the draft; there is no unrestricted mutable store,
/// schema rebind, unrestricted existing-ID replacement or commit API.
/// Insertion, deletion, splitting and movement remain staged operations,
/// not history publication.
pub struct StructuralStage {
    base: Arc<SchemaBoundSnapshot>,
    store: BlockStore,
    totals: Totals,
    // Only IDs removed during this draft; not a persisted lineage allocator
    // or historical tombstone table. Ordinary insertion cannot recycle one
    // of these into a different logical block in the same stage.
    retired_ids: HashSet<BlockId>,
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
            retired_ids: HashSet::new(),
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

    // Each insertion adds a single record to a valid staged tree.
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

    /// True only for an ID removed in this same stage. Historic lineage
    /// identity/restore authority remains outside this draft.
    pub(crate) fn is_retired_id(&self, id: &BlockId) -> bool {
        self.retired_ids.contains(id)
    }

    /// Shared ordinary fresh-ID preflight for staged insertion and later
    /// split/creation operations. A removed draft ID is not newly available
    /// merely because it no longer has a live index slot.
    pub(crate) fn check_fresh_id(&self, id: &BlockId) -> Result<(), StoreError> {
        if self.is_retired_id(id) {
            return Err(StoreError::DuplicateBlockId);
        }
        self.store.check_fresh_id(id)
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
        self.check_fresh_id(block.id())?;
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

    /// Remove one complete live subtree from this draft, preserving exact
    /// semantic recovery material and the admitted base. The virtual root
    /// itself is never a deletable block. No accepted revision, history
    /// replay or state publication is defined here.
    pub fn delete_subtree(
        &mut self,
        target: DeletionTarget,
    ) -> Result<DeletionReceipt, DeletionError> {
        let id = match target {
            DeletionTarget::Root => return Err(DeletionError::RootSentinel),
            DeletionTarget::Block(id) => id,
        };
        if self.is_retired_id(&id) {
            return Err(DeletionError::DeletedBlock);
        }
        let schema = self.base.bound_schema();
        let before = self.totals;
        let retired = &self.retired_ids;
        let (removed, remaining) = self.store.remove_subtree_checked(&id, |store, ids| {
            let mut text = 0usize;
            let mut properties = 0usize;
            for id in ids {
                if retired.contains(id) {
                    return Err(DeletionError::CounterInconsistent);
                }
                let block = store.lookup(id).map_err(StoreError::Lookup)?;
                text = text
                    .checked_add(block.text().map_or(0, str::len))
                    .ok_or(DeletionError::CounterInconsistent)?;
                properties = properties
                    .checked_add(schema.validate_known_block(block)?)
                    .ok_or(DeletionError::CounterInconsistent)?;
            }
            Ok(Totals {
                live_blocks: before
                    .live_blocks
                    .checked_sub(ids.len())
                    .ok_or(DeletionError::CounterInconsistent)?,
                text_bytes: before
                    .text_bytes
                    .checked_sub(text)
                    .ok_or(DeletionError::CounterInconsistent)?,
                property_bytes: before
                    .property_bytes
                    .checked_sub(properties)
                    .ok_or(DeletionError::CounterInconsistent)?,
            })
        })?;
        // The store has already completed its exact indexed removal. These
        // staged identity and accounting updates do not authorize ordinary
        // reuse or actual history restoration of any deleted ID.
        for block in &removed.blocks {
            self.retired_ids.insert(block.id().clone());
        }
        self.totals = remaining;
        Ok(DeletionReceipt::from_removed(
            self.base.model().document_id().clone(),
            self.base.revision(),
            removed,
        ))
    }

    /// Split one live known text block at its exact canonical byte boundary.
    /// Retain the original ID and properties for the first part, and give the
    /// second an unseen explicit ID immediately after it under the same
    /// parent. The requested second type must equal the original type; keyboard
    /// policy and implicit type conversion are not part of this primitive.
    ///
    /// This works only on the admitted known-model stage. A future sidecar-
    /// carrying import path must establish its opaque preservation obligations
    /// separately and refuse unsafe split/reidentity. All ordinary typed
    /// failures occur before either structural or text mutation. The base
    /// snapshot and revision remain unchanged; no whole-document clone per
    /// split, history, cursor or transaction publication.
    pub fn split_text_block(
        &mut self,
        target: &BlockId,
        split_byte: i64,
        new_id: BlockId,
        second_type: BlockType,
    ) -> Result<SplitOutcome, SplitError> {
        if self.is_retired_id(target) {
            return Err(SplitError::DeletedBlock);
        }
        let source = self.store.lookup(target).map_err(StoreError::Lookup)?;
        let original = source.rich_text().ok_or(SplitError::NonTextTarget)?;
        if second_type != source.block_type() {
            return Err(SplitError::IncompatibleSiblingType);
        }
        let schema = self.base.bound_schema();
        let old_property_bytes = schema.validate_known_block(source)?;
        // Use the same private draft freshness rule as ordinary insertion.
        // A deleted ID is still unavailable for a different block in this
        // draft even though it no longer has an indexed live slot.
        self.check_fresh_id(&new_id)?;
        // Use current exact immediate parentage, never a base snapshot row or
        // index guessed by the host. Search only this bounded sibling list.
        let parent = self
            .store
            .parent_of(target)
            .map_err(StoreError::Lookup)?
            .clone();
        let siblings = self
            .store
            .ordered_children(&parent)
            .map_err(StoreError::Lookup)?;
        let mut positions = siblings.iter().enumerate().filter(|(_, id)| *id == target);
        let (index, _) = positions.next().ok_or(StoreError::InconsistentIndex)?;
        if positions.next().is_some() {
            return Err(StoreError::InconsistentIndex.into());
        }
        let second_index = index.checked_add(1).ok_or(StoreError::InvalidChildIndex)?;

        let checked = CheckedSplit::new(original, split_byte)?;
        let canonical = checked.canonical_byte()?;
        let original_bytes = original.text().len();
        self.check_insert_depth(&parent)?;
        // One new property record, one new live block, zero net new text
        // bytes. Validate count and property totals before expanding candidates.
        let totals = self.totals.with_record(0, old_property_bytes)?;
        let (first_text, second_text) = checked.into_parts()?;
        let first_bytes = first_text.text().len();
        let second_bytes = second_text.text().len();
        if first_bytes > MAX_BLOCK_TEXT_BYTES || second_bytes > MAX_BLOCK_TEXT_BYTES {
            return Err(ModelError::BlockTextBytesExceeded.into());
        }
        if first_bytes.checked_add(second_bytes) != Some(original_bytes) {
            return Err(SplitError::ComputedOffsetInvalid);
        }
        let (first, second) = split_known_block(source, new_id.clone(), first_text, second_text)?;
        // The actual candidates must still satisfy the exact retained rules.
        // Same-type split preserves first properties and duplicates the same
        // charge for the new second. A different charge may not slip through
        // a preflight based on the old valid shape.
        if schema.validate_known_block(&first)? != old_property_bytes
            || schema.validate_known_block(&second)? != old_property_bytes
        {
            return Err(SchemaError::InvalidProperty.into());
        }
        self.store
            .preflight_insertion(&parent, second_index, &second)?;
        let outcome = SplitOutcome::new(
            target.clone(),
            new_id,
            parent.clone(),
            second_index,
            canonical,
        );
        self.store
            .replace_leaf_and_insert_sibling(target, parent, second_index, first, second)?;
        self.totals = totals;
        Ok(outcome)
    }

    /// Move one existing live subtree within this exact schema-bound stage.
    /// Root and group placement use the accepted known-schema grammar;
    /// source and destination properties retain their exact bound rules.
    /// No changed text, IDs, logical resource totals or admitted base revision.
    pub fn move_block(
        &mut self,
        target: MoveTarget,
        destination: Parent,
        index: usize,
    ) -> Result<MoveReceipt, MoveError> {
        let id = match target {
            MoveTarget::Root => return Err(MoveError::RootTarget),
            MoveTarget::Block(id) => id,
        };
        if self.is_retired_id(&id) {
            return Err(MoveError::DeletedBlock);
        }
        let block = self.store.lookup(&id)?;
        self.base.bound_schema().validate_known_block(block)?;
        if let Parent::Block(destination_id) = &destination {
            if self.is_retired_id(destination_id) {
                return Err(MoveError::DeletedBlock);
            }
            let destination_block = self.store.lookup(destination_id)?;
            self.base
                .bound_schema()
                .validate_known_block(destination_block)?;
        }

        let placement = self.store.move_subtree_checked(&id, destination, index)?;
        // The subtree records and all per-record resource charges are
        // unchanged; do not remove/recount descendants or change totals.
        Ok(MoveReceipt {
            document_id: self.document_id().clone(),
            base_revision: self.base_revision(),
            block_id: id,
            source_parent: placement.source_parent,
            source_index: placement.source_index,
            destination_parent: placement.destination_parent,
            destination_index: placement.destination_index,
            changed: placement.changed,
        })
    }
}
