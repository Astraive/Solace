//! Actual bounded local intake of accepted transition metadata.
//!
//! This is not CORE-004 undo/redo storage or CORE-005 compact changes, and
//! a pending outbound receipt is never a durable/network acknowledgement.
//! These conservative internal handoff limits are independent from future
//! undo-group/complete inverse-forward accounting. Lost continuity is an
//! explicit gap requiring resnapshot; consumer revision is never advanced.

use crate::{
    Revision,
    block_schema::{SchemaError, account_supplied_properties, known_block_properties},
    block_store::Parent,
    change_sets::{MarkAdjustment, Supplement},
    model::{Block, BlockId},
    transactions::{CommittedTransition, OperationEffect},
};
use std::{collections::VecDeque, sync::Arc};

const MAX_HANDOFF_ENTRIES: usize = 100;
const MAX_HANDOFF_BYTES: usize = 8_388_608;

/// A pending metadata transition stream that cannot supply a contiguous
/// sequence to its previous recipient. These two revisions state the exact
/// uncovered interval; no automatic adoption or network acknowledgement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutboundGap {
    from_revision: Revision,
    latest_revision: Revision,
}
impl OutboundGap {
    pub const fn from_revision(self) -> Revision {
        self.from_revision
    }
    pub const fn latest_revision(self) -> Revision {
        self.latest_revision
    }
}

/// Versioned, metadata-only intake for the later history owner. Each entry
/// is an actual committed transition, not an undo step or an inverse payload.
/// Whole-entry count/byte eviction and oversize barriers are observable.
#[derive(Default)]
pub struct HistoryTransitionIntake {
    entries: VecDeque<Arc<CommittedTransition>>,
    byte_charge: usize,
    barrier: Option<Revision>,
    evicted_through: Option<Revision>,
}
impl HistoryTransitionIntake {
    pub fn entries(&self) -> &VecDeque<Arc<CommittedTransition>> {
        &self.entries
    }
    pub const fn byte_charge(&self) -> usize {
        self.byte_charge
    }
    pub const fn barrier(&self) -> Option<Revision> {
        self.barrier
    }
    pub const fn evicted_through(&self) -> Option<Revision> {
        self.evicted_through
    }
    pub(crate) fn record(&mut self, entry: Arc<CommittedTransition>) {
        let Some(charge) = entry.handoff_charge().filter(|&n| n <= MAX_HANDOFF_BYTES) else {
            if let Some(last) = self.entries.back() {
                self.evicted_through = Some(last.revision());
            }
            self.entries.clear();
            self.byte_charge = 0;
            self.barrier = Some(entry.revision());
            return;
        };
        while self.entries.len() >= MAX_HANDOFF_ENTRIES
            || self.byte_charge > MAX_HANDOFF_BYTES - charge
        {
            let oldest = self
                .entries
                .pop_front()
                .expect("nonempty over-budget handoff intake");
            self.byte_charge -= oldest.handoff_charge().expect("retained metadata charge");
            self.evicted_through = Some(oldest.revision());
        }
        self.byte_charge += charge;
        self.entries.push_back(entry);
    }
}

/// Actual pending outbound metadata intake. If retained pending receipts
/// cannot remain contiguous within its independent limit, retain explicit
/// resnapshot-required state instead of silently evicting a receipt. The
/// later emitter/recovery owner defines consumer adoption/draining policy.
#[derive(Default)]
pub struct PendingOutboundTransitions {
    entries: VecDeque<Arc<CommittedTransition>>,
    byte_charge: usize,
    gap: Option<OutboundGap>,
}
impl PendingOutboundTransitions {
    pub fn entries(&self) -> &VecDeque<Arc<CommittedTransition>> {
        &self.entries
    }
    pub const fn byte_charge(&self) -> usize {
        self.byte_charge
    }
    pub const fn gap(&self) -> Option<OutboundGap> {
        self.gap
    }
    pub(crate) fn record(&mut self, entry: Arc<CommittedTransition>) {
        if let Some(gap) = &mut self.gap {
            gap.latest_revision = entry.revision();
            return;
        }
        let charge = entry.handoff_charge();
        if let Some(charge) = charge.filter(|&charge| {
            charge <= MAX_HANDOFF_BYTES
                && self.entries.len() < MAX_HANDOFF_ENTRIES
                && self.byte_charge <= MAX_HANDOFF_BYTES - charge
        }) {
            self.byte_charge += charge;
            self.entries.push_back(entry);
            return;
        }
        let from_revision = self
            .entries
            .front()
            .map_or(entry.base_revision(), |first| first.base_revision());
        self.entries.clear();
        self.byte_charge = 0;
        self.gap = Some(OutboundGap {
            from_revision,
            latest_revision: entry.revision(),
        });
    }
}

/// Internal logical handoff representation v2 (not wire size):
/// v1 metadata plus one supplement tag per actual effect, retained new
/// block body/authoritative mark runs or specialized payload, plus the root
/// flag and ordered affected ID list. Account every actually owned supplemental
/// field. Borrowing ordinary effect text/IDs into the view is not a second
/// copy. Caller-specific selection projection is not retained here.
///
/// One version tag; scoped lineage marker; document/schema/profile text as
/// 4-byte length + exact UTF-8; schema version; two 8-byte opaque revision
/// accounting terms; optional charge metadata tag+8; 4-byte effect count.
/// Per effect one tag + operation index and three counts (8 bytes each).
/// Each identity/text term has 4-byte logical length plus exact UTF-8;
/// parent adds a root/block tag; numeric positions/indices use 8 bytes
/// except canonical split/join u32 facts. Mark/action each one tag. Lists
/// include a 4-byte count. Property facts use exact shared logical property
/// record accounting. Count all retained content even when shared by Arc
/// between handoffs. Nothing here accounts for undo replay or wire records.
struct Measure(usize);
#[derive(Clone, Copy)]
struct ChargeOverflow;
impl From<SchemaError> for ChargeOverflow {
    fn from(_: SchemaError) -> Self {
        Self
    }
}
impl Measure {
    fn charge(&mut self, n: usize) -> Result<(), ChargeOverflow> {
        self.0 = self.0.checked_add(n).ok_or(ChargeOverflow)?;
        Ok(())
    }
    fn text(&mut self, value: &str) -> Result<(), ChargeOverflow> {
        self.charge(4)?;
        self.charge(value.len())
    }
    fn id(&mut self, id: &BlockId) -> Result<(), ChargeOverflow> {
        self.text(id.as_str())
    }
    fn parent(&mut self, parent: &Parent) -> Result<(), ChargeOverflow> {
        self.charge(1)?;
        if let Parent::Block(id) = parent {
            self.id(id)?;
        }
        Ok(())
    }

    fn block_payload(&mut self, block: &Block) -> Result<(), ChargeOverflow> {
        // Complete owned new-block payload; its ID is separately retained
        // inside this actual copied Block. Known schema property accounting
        // remains shared with model admission.
        self.id(block.id())?;
        self.charge(1)?; // exact known type tag
        let (_, properties) = known_block_properties(block)?;
        account_supplied_properties(
            properties
                .iter()
                .map(|(key, value)| (key.as_str(), Some(value))),
            |n| self.charge(n),
        )?;
        self.charge(4)?; // child count
        for id in block.child_ids() {
            self.id(id)?;
        }
        self.charge(1)?; // text optional tag
        if let Some(text) = block.rich_text() {
            self.text(text.text())?;
            self.charge(4)?; // canonical sparse run count
            for run in text.runs() {
                self.charge(16 + 4)?; // two logical coordinates and mark count
                self.charge(run.marks().iter().count())?;
            }
        }
        Ok(())
    }
    fn adjustment(&mut self, value: &MarkAdjustment) -> Result<(), ChargeOverflow> {
        self.charge(16 + 4)?; // region and run count
        for run in &value.runs {
            self.charge(16 + 4)?; // run coordinates, mark count
            self.charge(run.marks.len())?;
        }
        Ok(())
    }
    fn adjustments(&mut self, values: &[MarkAdjustment]) -> Result<(), ChargeOverflow> {
        self.charge(4)?;
        for value in values {
            self.adjustment(value)?;
        }
        Ok(())
    }
    fn supplement(&mut self, value: &Supplement) -> Result<(), ChargeOverflow> {
        self.charge(1)?; // supplement discriminator
        match value {
            Supplement::None => Ok(()),
            Supplement::Inserted(block) => self.block_payload(block),
            Supplement::Text(adjustments) => self.adjustments(adjustments),
            Supplement::Mark(adjustment) => self.adjustment(adjustment),
            Supplement::Split(p) => {
                self.charge(8)?; // original trim extent
                self.adjustments(&p.first_adjustments)?;
                self.block_payload(&p.second)
            }
            Supplement::Join(p) => {
                self.charge(16)?; // exact removed index + insert position
                self.text(&p.inserted_text)?;
                self.adjustments(&p.mark_adjustments)
            }
        }
    }

    fn effect(&mut self, effect: &OperationEffect) -> Result<(), ChargeOverflow> {
        self.charge(1 + 8 + 3 * 8)?;
        match effect {
            OperationEffect::Insert {
                id,
                parent,
                index: _,
            } => {
                self.id(id)?;
                self.parent(parent)?;
                self.charge(8)
            }
            OperationEffect::Delete {
                parent,
                index: _,
                removed,
            } => {
                self.parent(parent)?;
                self.charge(8 + 4)?;
                for id in removed {
                    self.id(id)?;
                }
                Ok(())
            }
            OperationEffect::Move {
                id,
                source_parent,
                source_index: _,
                destination_parent,
                destination_index: _,
            } => {
                self.id(id)?;
                self.parent(source_parent)?;
                self.parent(destination_parent)?;
                self.charge(16)
            }
            OperationEffect::TextSplice {
                id,
                start_byte: _,
                end_byte: _,
                inserted_text,
            } => {
                self.id(id)?;
                self.charge(16)?;
                self.text(inserted_text)
            }
            OperationEffect::Mark {
                id,
                start_byte: _,
                end_byte: _,
                mark: _,
                action: _,
            } => {
                self.id(id)?;
                self.charge(16 + 2)
            }
            OperationEffect::Properties { id, entries } => {
                self.id(id)?;
                account_supplied_properties(
                    entries
                        .iter()
                        .map(|(key, value)| (key.as_str(), Some(value))),
                    |amount| self.charge(amount),
                )
            }
            OperationEffect::Split {
                first_id,
                second_id,
                parent,
                second_index: _,
                split_byte: _,
            } => {
                self.id(first_id)?;
                self.id(second_id)?;
                self.parent(parent)?;
                self.charge(8 + 4)
            }
            OperationEffect::Join {
                left,
                right,
                survivor,
                parent,
                survivor_index: _,
                old_left_byte_extent: _,
                removed,
            } => {
                self.id(left)?;
                self.id(right)?;
                self.id(survivor)?;
                self.parent(parent)?;
                self.charge(8 + 4)?;
                self.id(removed)
            }
        }
    }
}
fn measure_entry(record: &CommittedTransition) -> Result<usize, ChargeOverflow> {
    let context = record.context();
    let mut m = Measure(0);
    m.charge(1 + 1)?;
    m.text(context.document_id.as_str())?;
    m.text(context.schema_identity.id())?;
    m.charge(4)?;
    m.text(&context.validation_profile)?;
    m.charge(16 + 1 + 8)?;
    match (record.history_replay(), record.compact_summary()) {
        (Some(replay), None) => {
            // Separate history metadata variant. The existing version/kind
            // field distinguishes it; no ordinary supplement/summary or
            // replay payload Arc is retained. Actual bounded receipt stays
            // in each queue and explicitly refuses compact adoption.
            m.charge(1 + 8 + 8 + 1 + 4)?;
            for id in replay.affected_ids() {
                m.id(id)?;
            }
        }
        (None, Some(summary)) => {
            // Preserve exact accepted ordinary v2 accounting.
            m.charge(4)?;
            for applied in record.effects() {
                m.effect(&applied.effect)?;
                m.supplement(&applied.supplement)?;
            }
            m.charge(1 + 4)?;
            for id in &summary.affected {
                m.id(id)?;
            }
        }
        _ => return Err(ChargeOverflow),
    }
    Ok(m.0)
}
pub(crate) fn measure_handoff(record: &CommittedTransition) -> Option<usize> {
    measure_entry(record).ok()
}
