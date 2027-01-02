//! Checked edits in a provisional schema-bound structural stage.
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
//! depth. Joining checks ordered compatible leaves, exact seam marks and
//! paired removal before mutation. Staged edits neither copy the whole
//! document per operation nor
//! publish; the later transaction engine owns the final staging strategy.
//! IDs removed within this draft cannot
//! be recycled by ordinary insertion or splitting. Persisted lineage history/identity
//! allocation, including intentional restore, remains a separate concern.

use crate::{
    Revision,
    block_deletion::{DeletionError, DeletionReceipt, DeletionTarget},
    block_join::{JoinError, JoinFacts, JoinOutcome, checked_join_len, join_rich_text},
    block_moves::{MoveError, MoveReceipt, MoveTarget},
    block_schema::{
        PropertyLimit, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot, SchemaError,
        construct_block, known_block_properties,
    },
    block_split::{CheckedSplit, SplitError, SplitOutcome, split_known_block},
    block_store::{BlockStore, LookupError, Parent, RemovedSubtree, StoreError},
    change_sets::{
        MarkAdjustment, Supplement, TracePhase, actual_mark_region, splice_adjustments, trace_scope,
    },
    content_constraints::{Diagnostic as ConstraintDiagnostic, NativeConstraintAdmissionError},
    mark_edits::{MarkEditAction, checked_mark, edit_mark},
    model::{
        Block, BlockId, BlockType, DocumentId, MAX_BLOCK_TEXT_BYTES, MAX_DOCUMENT_TEXT_BYTES,
        ModelError,
    },
    property_edits::{PropertyChange, checked_property_candidate},
    text_edits::{TextEditError, replace_rich_text_preflight},
    transaction_error::StageFailure,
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

/// Internal final-stage admission distinguishes native fixed-schema
/// content refusal from an unexpected ordinary accounting fault.
pub(crate) enum FinalStageAdmissionError {
    Inconsistent,
    Constraint(ConstraintDiagnostic),
}

/// A provisional structural stage, initialized only from an admitted bound
/// snapshot. It keeps the original snapshot alive and exposes read-only
/// observations of the draft; there is no unrestricted mutable store,
/// schema rebind, unrestricted existing-ID replacement or commit API.
/// Insertion, deletion, splitting, movement and joining remain staged
/// operations, not history publication.
pub struct StructuralStage {
    base: Arc<SchemaBoundSnapshot>,
    store: BlockStore,
    totals: Totals,
    // Only IDs removed during this draft; not a persisted lineage allocator
    // or historical tombstone table. Ordinary insertion cannot recycle one
    // of these into a different logical block in the same stage.
    retired_ids: HashSet<BlockId>,
    // Transaction-created drafts share their engine lineage membership
    // read-only; standalone structural stages start with an empty set.
    prior_retired_ids: Arc<HashSet<BlockId>>,
}

impl StructuralStage {
    /// Initialize from the exact retained schema and canonical root/tree.
    /// Copy records once into the draft owned by this stage. This is not a
    /// promise of a final copy-on-write transaction strategy.
    pub fn from_snapshot(base: Arc<SchemaBoundSnapshot>) -> Result<Self, InsertionError> {
        Self::from_snapshot_with_retired(base, Arc::new(HashSet::new()))
    }

    pub(crate) fn from_snapshot_with_retired(
        base: Arc<SchemaBoundSnapshot>,
        prior_retired_ids: Arc<HashSet<BlockId>>,
    ) -> Result<Self, InsertionError> {
        let model = base.model();
        let mut totals = Totals::default();
        for block in model.blocks() {
            if prior_retired_ids.contains(block.id()) {
                return Err(StoreError::InconsistentIndex.into());
            }
            let property_bytes = base.bound_schema().validate_known_block(block)?;
            totals = totals.with_record(block.text().map_or(0, str::len), property_bytes)?;
        }
        let (roots, blocks) = trace_scope(TracePhase::Stage, || {
            let roots = model.root_child_ids().to_vec();
            let blocks = model.blocks().to_vec();
            #[cfg(test)]
            crate::change_sets::fixture_trace::stage_model_copied(roots.len());
            (roots, blocks)
        });
        let store = BlockStore::from_validated_order(roots, blocks)?;
        Ok(Self {
            base,
            store,
            totals,
            retired_ids: HashSet::new(),
            prior_retired_ids,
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

    /// Common post-success retirement of the actual removed records, whether
    /// a subtree deletion or the removed leaf of a paired join. Preflight
    /// proved each is live and not already retired in this draft.
    fn retire_removed_records(&mut self, removed: &RemovedSubtree) {
        for block in &removed.blocks {
            let fresh = self.retired_ids.insert(block.id().clone());
            debug_assert!(fresh);
        }
    }

    /// Same-draft retirement plus exact committed local lineage membership
    /// when this stage is created by transaction authority. Intentional
    /// history restoration remains outside ordinary edits.
    pub(crate) fn is_retired_id(&self, id: &BlockId) -> bool {
        self.retired_ids.contains(id) || self.prior_retired_ids.contains(id)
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
        self.retire_removed_records(&removed);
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
        self.split_text_block_observed(target, split_byte, new_id, second_type, |_, _, _| Ok(()))
            .map(|(outcome, _)| outcome)
    }

    /// Collect only the actual localized checked split witness before either
    /// candidate is moved into the store; discard it if the operation fails.
    pub(crate) fn split_text_block_observed<T>(
        &mut self,
        target: &BlockId,
        split_byte: i64,
        new_id: BlockId,
        second_type: BlockType,
        witness: impl FnOnce(&crate::rich_text::RichText, &Block, &Block) -> Result<T, SplitError>,
    ) -> Result<(SplitOutcome, T), SplitError> {
        if self.is_retired_id(target) {
            return Err(SplitError::DeletedBlock);
        }
        let source = self.store.lookup(target).map_err(StoreError::Lookup)?;
        #[cfg(feature = "native-extension-metadata")]
        if !source.extension_metadata().is_empty() {
            // No implicit duplication or reassignment of attachment metadata.
            return Err(SchemaError::InvalidProperty.into());
        }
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
        let supplement = witness(original, &first, &second)?;
        self.store
            .replace_leaf_and_insert_sibling(target, parent, second_index, first, second)?;
        self.totals = totals;
        Ok((outcome, supplement))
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

    /// Join exact adjacent compatible known text siblings in their current
    /// left/right order, retaining the explicitly selected survivor ID at
    /// the old left sibling position. Preflight both operands, rich seam,
    /// schema, resource totals and original attachment before a paired
    /// replacement/removal. No implicit type conversion, child flattening,
    /// opaque sidecar loss or identity restoration. Future codec/session
    /// admission must hold edits with unsupported opaque associations.
    pub fn join_text_blocks(
        &mut self,
        left: &BlockId,
        right: &BlockId,
        survivor: &BlockId,
    ) -> Result<JoinOutcome, JoinError> {
        if left == right {
            return Err(JoinError::SameBlock);
        }
        if survivor != left && survivor != right {
            return Err(JoinError::InvalidSurvivor);
        }
        if self.is_retired_id(left) || self.is_retired_id(right) {
            return Err(JoinError::DeletedBlock);
        }
        let left_block = self.store.lookup(left).map_err(StoreError::Lookup)?;
        let right_block = self.store.lookup(right).map_err(StoreError::Lookup)?;
        #[cfg(feature = "native-extension-metadata")]
        if !left_block.extension_metadata().is_empty()
            || !right_block.extension_metadata().is_empty()
        {
            // There is no admitted merge policy for block metadata, even
            // when both tables happen to have identical current values.
            return Err(SchemaError::InvalidProperty.into());
        }
        let left_text = left_block.rich_text().ok_or(JoinError::NonTextTarget)?;
        let right_text = right_block.rich_text().ok_or(JoinError::NonTextTarget)?;
        if !left_block.child_ids().is_empty() || !right_block.child_ids().is_empty() {
            return Err(JoinError::NonTextTarget);
        }
        if left_block.block_type() != right_block.block_type() {
            return Err(JoinError::IncompatibleType);
        }
        if left_block.properties() != right_block.properties() {
            return Err(JoinError::IncompatibleProperties);
        }
        let parent = self
            .store
            .parent_of(left)
            .map_err(StoreError::Lookup)?
            .clone();
        if self.store.parent_of(right).map_err(StoreError::Lookup)? != &parent {
            return Err(JoinError::DifferentParent);
        }
        let siblings = self
            .store
            .ordered_children(&parent)
            .map_err(StoreError::Lookup)?;
        let mut positions = siblings.iter().enumerate().filter(|(_, id)| *id == left);
        let (left_index, _) = positions.next().ok_or(StoreError::InconsistentIndex)?;
        if positions.next().is_some() {
            return Err(StoreError::InconsistentIndex.into());
        }
        let right_index = left_index
            .checked_add(1)
            .ok_or(StoreError::InvalidChildIndex)?;
        if siblings.get(right_index) != Some(right) {
            return Err(JoinError::NonAdjacent);
        }
        if siblings.iter().filter(|id| *id == right).count() != 1 {
            return Err(StoreError::InconsistentIndex.into());
        }

        let schema = self.base.bound_schema();
        let left_properties = schema.validate_known_block(left_block)?;
        let right_properties = schema.validate_known_block(right_block)?;
        let (survivor_block, removed_properties, survivor_properties) = if survivor == left {
            (left_block, right_properties, left_properties)
        } else {
            (right_block, left_properties, right_properties)
        };
        // Establish exact result extent and all incremental staged budgets
        // before allocating a concatenation. Deletion of one record cannot
        // increase live count, property total or tree depth; text is net
        // unchanged and checked against the existing admitted totals.
        let result_bytes = checked_join_len(left_text, right_text)?;
        let old_left_byte_extent =
            u32::try_from(left_text.text().len()).map_err(|_| JoinError::CounterInconsistent)?;
        let updated_text_bytes = self
            .totals
            .text_bytes
            .checked_sub(result_bytes)
            .and_then(|remaining| remaining.checked_add(result_bytes))
            .filter(|&value| value <= MAX_DOCUMENT_TEXT_BYTES)
            .ok_or(JoinError::CounterInconsistent)?;
        if updated_text_bytes != self.totals.text_bytes {
            return Err(JoinError::CounterInconsistent);
        }
        let totals = Totals {
            live_blocks: self
                .totals
                .live_blocks
                .checked_sub(1)
                .ok_or(JoinError::CounterInconsistent)?,
            text_bytes: updated_text_bytes,
            property_bytes: self
                .totals
                .property_bytes
                .checked_sub(removed_properties)
                .ok_or(JoinError::CounterInconsistent)?,
        };
        let joined = join_rich_text(left_text, right_text)?;
        if joined.text().len() != result_bytes {
            return Err(JoinError::CounterInconsistent);
        }
        let (kind, properties) = known_block_properties(survivor_block)?;
        // Reuse CORE-009/019's exact projection and checked constructor.
        if schema
            .validate_properties(kind, &properties)?
            .accounted_bytes()
            != survivor_properties
        {
            return Err(SchemaError::InvalidProperty.into());
        }
        let candidate = construct_block(SchemaBlockInput {
            id: survivor.clone(),
            block_type: kind.into(),
            properties,
            child_ids: vec![],
            text: Some(joined),
        })?;
        if schema.validate_known_block(&candidate)? != survivor_properties {
            return Err(SchemaError::InvalidProperty.into());
        }
        let facts = JoinFacts {
            left: left.clone(),
            right: right.clone(),
            survivor: survivor.clone(),
            parent,
            survivor_index: left_index,
            old_left_byte_extent,
        };
        let document_id = self.base.model().document_id().clone();
        let revision = self.base.revision();
        let (prior_survivor, removed) = self
            .store
            .replace_leaf_and_remove_sibling(left, right, survivor, candidate)?;
        // One paired checked operation completed; only the non-survivor is
        // retired within this draft, not an implicit reusable identity.
        self.retire_removed_records(&removed);
        self.totals = totals;
        Ok(JoinOutcome::new(
            facts,
            prior_survivor,
            DeletionReceipt::from_removed(document_id, revision, removed),
        ))
    }
}

// Restricted methods for the transaction owner. None expose a mutable live
// store or allow an operation to publish a revision independently.
impl StructuralStage {
    fn edit_target(&self, id: &BlockId) -> Result<&Block, StageFailure> {
        if self.is_retired_id(id) {
            return Err(StageFailure::target("deleted-block"));
        }
        Ok(self.store.lookup(id)?)
    }

    fn replace_checked_leaf(&mut self, id: &BlockId, candidate: Block) -> Result<(), StageFailure> {
        let original = self.edit_target(id)?;
        let schema = self.base.bound_schema();
        let old_property = schema.validate_known_block(original)?;
        let new_property = schema.validate_known_block(&candidate)?;
        let old_text = original.text().map_or(0, str::len);
        let new_text = candidate.text().map_or(0, str::len);
        if new_text > MAX_BLOCK_TEXT_BYTES {
            return Err(ModelError::BlockTextBytesExceeded.into());
        }
        let text_bytes = self
            .totals
            .text_bytes
            .checked_sub(old_text)
            .ok_or_else(StageFailure::inconsistent)?
            .checked_add(new_text)
            .filter(|&n| n <= MAX_DOCUMENT_TEXT_BYTES)
            .ok_or(ModelError::DocumentTextBytesExceeded)?;
        let prop_limit = PropertyLimit::DocumentPropertyBytes;
        let property_bytes = self
            .totals
            .property_bytes
            .checked_sub(old_property)
            .ok_or_else(StageFailure::inconsistent)?
            .checked_add(new_property)
            .filter(|&n| n <= prop_limit.maximum())
            .ok_or(SchemaError::LimitExceeded(prop_limit))?;
        self.store.replace_live_leaf(id, candidate)?;
        self.totals.text_bytes = text_bytes;
        self.totals.property_bytes = property_bytes;
        Ok(())
    }

    pub(crate) fn stage_replace_text(
        &mut self,
        id: &BlockId,
        start_byte: i64,
        end_byte: i64,
        replacement: &str,
    ) -> Result<Option<Supplement>, StageFailure> {
        let original = self.edit_target(id)?;
        let rich = original.rich_text().ok_or(TextEditError::NonTextTarget)?;
        let old_len = rich.text().len();
        let current_total = self.totals.text_bytes;
        let candidate = replace_rich_text_preflight::<StageFailure>(
            rich,
            start_byte,
            end_byte,
            replacement,
            |projected| {
                current_total
                    .checked_sub(old_len)
                    .ok_or_else(StageFailure::inconsistent)?
                    .checked_add(projected)
                    .filter(|&n| n <= MAX_DOCUMENT_TEXT_BYTES)
                    .ok_or(ModelError::DocumentTextBytesExceeded)?;
                Ok(())
            },
        )?;
        if &candidate == rich {
            return Ok(None);
        }
        let start = usize::try_from(start_byte).map_err(|_| StageFailure::inconsistent())?;
        let end = usize::try_from(end_byte).map_err(|_| StageFailure::inconsistent())?;
        let adjustments = splice_adjustments(rich, &candidate, start..end, replacement)?;
        let replacement = original.with_rich_text_candidate(candidate)?;
        self.replace_checked_leaf(id, replacement)?;
        Ok(Some(Supplement::Text(adjustments)))
    }

    pub(crate) fn stage_edit_mark(
        &mut self,
        id: &BlockId,
        start_byte: i64,
        end_byte: i64,
        discriminator: &str,
        action: MarkEditAction,
    ) -> Result<Option<Supplement>, StageFailure> {
        let kind = checked_mark(discriminator)?;
        let original = self.edit_target(id)?;
        let rich = original.rich_text().ok_or(TextEditError::NonTextTarget)?;
        let candidate = edit_mark(rich, start_byte, end_byte, kind, action)?;
        if &candidate == rich {
            return Ok(None);
        }
        let start = usize::try_from(start_byte).map_err(|_| StageFailure::inconsistent())?;
        let end = usize::try_from(end_byte).map_err(|_| StageFailure::inconsistent())?;
        let adjustment: MarkAdjustment = actual_mark_region(&candidate, start..end)?;
        let replacement = original.with_rich_text_candidate(candidate)?;
        self.replace_checked_leaf(id, replacement)?;
        Ok(Some(Supplement::Mark(adjustment)))
    }

    /// Actual validated changed property entries from the resulting known
    /// typed record, not a copy of unvalidated caller input. Current live
    /// schema has only a required heading level, so no accepted removal.
    pub(crate) fn stage_property_patch(
        &mut self,
        id: &BlockId,
        patch: Vec<PropertyChange>,
    ) -> Result<Vec<(String, PropertyValue)>, StageFailure> {
        let original = self.edit_target(id)?;
        let checked = checked_property_candidate(self.base.bound_schema(), original, patch)?;
        let Some(replacement) = checked.replacement else {
            return Ok(vec![]);
        };
        let (_, properties) = known_block_properties(&replacement)?;
        let mut changes = Vec::with_capacity(checked.changed_keys.len());
        for key in checked.changed_keys {
            let value = properties
                .iter()
                .find(|(name, _)| name == &key)
                .map(|(_, value)| value.clone())
                .ok_or_else(StageFailure::inconsistent)?;
            changes.push((key, value));
        }
        self.replace_checked_leaf(id, replacement)?;
        Ok(changes)
    }

    /// Exact final semantic comparison after every op passed, including
    /// cancellations. One ordered walk per transaction, not per operation.
    pub(crate) fn semantically_unchanged(&self) -> Result<bool, StageFailure> {
        if self.root_child_ids() != self.base.root_child_ids()
            || self.live_block_count() != self.base.blocks().len()
        {
            return Ok(false);
        }
        let staged = self.store.ordered_walk()?;
        let prior = self.base.blocks();
        Ok(staged.len() == prior.len()
            && staged.into_iter().zip(prior).all(|(a, b)| {
                #[cfg(feature = "native-extension-metadata")]
                if a.extension_metadata() != b.extension_metadata() {
                    return false;
                }
                a.id() == b.id()
                    && a.block_type() == b.block_type()
                    && a.properties() == b.properties()
                    && a.child_ids() == b.child_ids()
                    && a.rich_text() == b.rich_text()
            }))
    }

    /// Consume private staged records into one canonical bound snapshot.
    /// Check independent final totals against incremental stage bookkeeping.
    /// An unexpected mismatch is not a caller-facing validation reason.
    pub(crate) fn finish_transaction(
        self,
        revision: Revision,
    ) -> Result<(Arc<SchemaBoundSnapshot>, HashSet<BlockId>), FinalStageAdmissionError> {
        let Self {
            base,
            store,
            totals,
            retired_ids,
            prior_retired_ids: _,
        } = self;
        let (roots, blocks) = store.into_stage_records();
        let (snapshot, property_bytes) = base
            .bound_schema()
            .admit_staged_model(base.model().document_id().clone(), revision, roots, blocks)
            .map_err(|error| match error {
                NativeConstraintAdmissionError::Constraint(diagnostic) => {
                    FinalStageAdmissionError::Constraint(diagnostic)
                }
                NativeConstraintAdmissionError::Ordinary(_) => {
                    FinalStageAdmissionError::Inconsistent
                }
            })?;
        let text_bytes = snapshot
            .blocks()
            .iter()
            .try_fold(0usize, |total, block| {
                total.checked_add(block.text().map_or(0, str::len))
            })
            .ok_or(FinalStageAdmissionError::Inconsistent)?;
        if snapshot.blocks().len() != totals.live_blocks
            || text_bytes != totals.text_bytes
            || property_bytes != totals.property_bytes
        {
            return Err(FinalStageAdmissionError::Inconsistent);
        }
        Ok((snapshot, retired_ids))
    }
}
