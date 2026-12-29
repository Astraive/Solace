//! Actual bounded local handle ownership for WASM-004. This registry owns
//! fully admitted core sessions through BootstrapDocument. A portable ID,
//! a revision, a pointer or a serialized value is never a live handle.
use crate::{
    bridge_patches::{CompactEncodeError, DELTA_BYTES, encode_with_maximum},
    build_and_load::{BootstrapDocument, BootstrapError},
    dispatch::{CONTROL_BYTES, DispatchError, write_control},
};
use solace_core::{
    selection_mapping::SelectionTransactionOutcome,
    transactions::{TransactionContext, TransactionOutcome},
};
use std::rc::{Rc, Weak};

pub const LIVE_HANDLE_LIMIT: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HandleError {
    InvalidHandle,
    LiveLimit,
    GenerationExhausted,
    Open(BootstrapError),
}

/// Distinct from a core rejection and from an interrupted handoff.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DispatchHandleError {
    Handle(HandleError),
    Dispatch(DispatchError),
    NotCommitted,
    OutcomeUncertain,
}
impl From<HandleError> for DispatchHandleError {
    fn from(value: HandleError) -> Self {
        Self::Handle(value)
    }
}
pub struct DispatchContext {
    stamp: u64,
    context: TransactionContext,
}
impl DispatchContext {
    pub fn stamp(&self) -> u64 {
        self.stamp
    }
    pub fn context(&self) -> &TransactionContext {
        &self.context
    }
}
/// One actual native outcome and already reserved bounded control space.
/// Future compact-response adapters consume this same outcome, not a
/// replay or a second snapshot-derived edit.
pub struct DispatchReceipt {
    outcome: SelectionTransactionOutcome,
    stamp: u64,
    control: Vec<u8>,
}
impl DispatchReceipt {
    pub fn outcome(&self) -> &SelectionTransactionOutcome {
        &self.outcome
    }
    /// ABI4 consumes the one actual outcome and already reserved control.
    /// Ordinary bytes are SCP1; an accepted changed result that cannot
    /// deliver a complete compact response becomes a bounded SCR1 notice.
    /// No edit is rerun, rejected retroactively, or relabeled NoChange.
    pub fn into_compact_bytes(self) -> Result<Vec<u8>, DispatchHandleError> {
        self.into_compact_bytes_with_maximum(DELTA_BYTES)
    }
    fn into_compact_bytes_with_maximum(
        self,
        maximum: usize,
    ) -> Result<Vec<u8>, DispatchHandleError> {
        match encode_with_maximum(&self.outcome, self.stamp, maximum) {
            Ok(bytes) => Ok(bytes),
            Err(error) => {
                if !matches!(self.outcome.transaction(), TransactionOutcome::Changed(_)) {
                    // The actual core says NoChange, so no commit occurred.
                    // Never fabricate a changed recovery notice.
                    return Err(DispatchHandleError::NotCommitted);
                }
                let cause = match error {
                    CompactEncodeError::DeltaLimit => 1,
                    CompactEncodeError::MappingUnavailable => 2,
                    CompactEncodeError::OutputUnavailable => 3,
                    CompactEncodeError::InconsistentOutcome => 4,
                };
                let mut control = self.into_control_bytes()?;
                // Reuse the precommit-reserved actual SDA1 body. SCR1 has
                // its own magic and trailing finite reason. The ABI3
                // control encoder and its exact wire contract are unchanged.
                let length = control
                    .len()
                    .checked_add(1)
                    .filter(|n| *n <= CONTROL_BYTES && *n <= control.capacity())
                    .ok_or(DispatchHandleError::OutcomeUncertain)?;
                if control.get(..6) != Some(b"SDA1\x01\x01") {
                    return Err(DispatchHandleError::OutcomeUncertain);
                }
                control[..4].copy_from_slice(b"SCR1");
                control[6..8].copy_from_slice(
                    &u16::try_from(length)
                        .map_err(|_| DispatchHandleError::OutcomeUncertain)?
                        .to_le_bytes(),
                );
                control.push(cause);
                Ok(control)
            }
        }
    }
    pub fn into_control_bytes(mut self) -> Result<Vec<u8>, DispatchHandleError> {
        let (tag, context, next) = match self.outcome.transaction() {
            TransactionOutcome::Changed(transition) => {
                (1, transition.context(), transition.revision())
            }
            TransactionOutcome::NoChange { context, revision } => (0, context, *revision),
        };
        write_control(&mut self.control, tag, self.stamp, context, next)
            .ok_or(DispatchHandleError::OutcomeUncertain)?;
        Ok(self.control)
    }
}
fn reserve_control() -> Result<Vec<u8>, DispatchHandleError> {
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(CONTROL_BYTES)
        .map_err(|_| DispatchHandleError::NotCommitted)?;
    Ok(bytes)
}

/// An internal typed identity. Its private fields cannot be reconstructed
/// from document bytes, numeric slot or a caller-supplied identifier.
/// The browser wrapper never publishes this generated/native key.
pub struct HandleKey {
    owner: Weak<()>,
    slot: usize,
    generation: u32,
}

struct Slot {
    generation: u32,
    retired: bool,
    document: Option<BootstrapDocument>,
    lineage_stamp: Option<u64>,
}
impl Slot {
    fn vacant() -> Self {
        Self {
            generation: 1,
            retired: false,
            document: None,
            lineage_stamp: None,
        }
    }
    fn invalidate(&mut self) -> Option<BootstrapDocument> {
        // Invalidate the live identity before transferring/dropping state.
        match self.generation.checked_add(1) {
            Some(next) => self.generation = next,
            None => self.retired = true,
        }
        self.lineage_stamp = None;
        self.document.take()
    }
}

/// One local registry; a separate registry has independent owner identity.
/// Explicit disposal is deterministic; no host GC, pointer or allocator
/// identity is used as an authorization or logical handle.
pub struct HandleRegistry {
    owner: Rc<()>,
    slots: [Slot; LIVE_HANDLE_LIMIT],
    disposed: bool,
    next_stamp: Option<u64>,
}
impl Default for HandleRegistry {
    fn default() -> Self {
        Self::new()
    }
}
impl HandleRegistry {
    pub fn new() -> Self {
        Self {
            owner: Rc::new(()),
            slots: std::array::from_fn(|_| Slot::vacant()),
            disposed: false,
            next_stamp: Some(1),
        }
    }

    pub fn live_count(&self) -> usize {
        self.slots.iter().filter(|s| s.document.is_some()).count()
    }

    /// Preflight without allocating a session or decoding portable data.
    pub fn check_open(&self) -> Result<(), HandleError> {
        self.available().map(|_| ())
    }

    fn available(&self) -> Result<usize, HandleError> {
        if self.disposed {
            return Err(HandleError::InvalidHandle);
        }
        if let Some(index) = self
            .slots
            .iter()
            .position(|slot| !slot.retired && slot.document.is_none())
        {
            return Ok(index);
        }
        if self.live_count() == LIVE_HANDLE_LIMIT {
            Err(HandleError::LiveLimit)
        } else {
            Err(HandleError::GenerationExhausted)
        }
    }

    pub fn open_known_portable(&mut self, source: &[u8]) -> Result<HandleKey, HandleError> {
        let index = self.available()?;
        // Only publish the actual slot after complete bounded codec + core
        // admission succeeds. Failed input cannot consume a slot.
        let document = BootstrapDocument::open_known_portable(source).map_err(HandleError::Open)?;
        Ok(self.publish(index, document, None))
    }
    fn publish(
        &mut self,
        index: usize,
        document: BootstrapDocument,
        stamp: Option<u64>,
    ) -> HandleKey {
        let slot = &mut self.slots[index];
        let key = HandleKey {
            owner: Rc::downgrade(&self.owner),
            slot: index,
            generation: slot.generation,
        };
        slot.lineage_stamp = stamp;
        slot.document = Some(document);
        key
    }
    pub fn check_dispatch_open(&self) -> Result<(), DispatchHandleError> {
        self.available()?;
        self.next_stamp.ok_or(HandleError::GenerationExhausted)?;
        Ok(())
    }
    pub fn open_dispatch_known_portable(
        &mut self,
        source: &[u8],
    ) -> Result<HandleKey, DispatchHandleError> {
        let index = self.available()?;
        let stamp = self.next_stamp.ok_or(HandleError::GenerationExhausted)?;
        let document = BootstrapDocument::open_projected(source)?;
        // No stamp or slot consumed by failed codec/projection admission.
        let key = self.publish(index, document, Some(stamp));
        self.next_stamp = stamp.checked_add(1);
        Ok(key)
    }
    fn dispatch_stamp(&self, index: usize) -> Result<u64, DispatchHandleError> {
        self.slots[index]
            .lineage_stamp
            .ok_or(HandleError::InvalidHandle.into())
    }
    pub fn dispatch_context(
        &self,
        key: &HandleKey,
    ) -> Result<DispatchContext, DispatchHandleError> {
        let index = self.checked_slot(key)?;
        let stamp = self.dispatch_stamp(index)?;
        Ok(DispatchContext {
            stamp,
            context: self.context(key)?,
        })
    }
    pub fn context_control(&self, key: &HandleKey) -> Result<Vec<u8>, DispatchHandleError> {
        let context = self.dispatch_context(key)?;
        let mut control = reserve_control()?;
        write_control(
            &mut control,
            2,
            context.stamp,
            &context.context,
            context.context.base_revision,
        )
        .ok_or(DispatchHandleError::NotCommitted)?;
        Ok(control)
    }
    pub fn dispatch(
        &mut self,
        key: &HandleKey,
        lineage: &HandleKey,
        source: &[u8],
    ) -> Result<DispatchReceipt, DispatchHandleError> {
        // Both opaque capabilities and dispatch eligibility are checked
        // before reading a body or allocating a control response.
        let index = self.checked_slot(key)?;
        let stamp = self.dispatch_stamp(index)?;
        let asserted = self.dispatch_context(lineage)?;
        let control = reserve_control()?;
        let document = self.slots[index]
            .document
            .as_mut()
            .ok_or(HandleError::InvalidHandle)?;
        let outcome = document.dispatch(asserted.context, asserted.stamp, source)?;
        Ok(DispatchReceipt {
            outcome,
            stamp,
            control,
        })
    }

    fn checked_slot(&self, key: &HandleKey) -> Result<usize, HandleError> {
        if self.disposed || !Weak::ptr_eq(&key.owner, &Rc::downgrade(&self.owner)) {
            return Err(HandleError::InvalidHandle);
        }
        let slot = self
            .slots
            .get(key.slot)
            .filter(|slot| {
                !slot.retired && slot.generation == key.generation && slot.document.is_some()
            })
            .ok_or(HandleError::InvalidHandle)?;
        // The checked index is private and valid for the remainder of this
        // immutable/mutating registry borrow.
        debug_assert!(slot.document.is_some());
        Ok(key.slot)
    }

    pub fn check_handle(&self, key: &HandleKey) -> Result<(), HandleError> {
        self.checked_slot(key).map(|_| ())
    }
    pub fn document(&self, key: &HandleKey) -> Result<&BootstrapDocument, HandleError> {
        self.slots[self.checked_slot(key)?]
            .document
            .as_ref()
            .ok_or(HandleError::InvalidHandle)
    }

    /// Actual lineage context for native authority/later bridge integration.
    /// This is not an editable snapshot, public wire handle or host grant.
    pub fn context(&self, key: &HandleKey) -> Result<TransactionContext, HandleError> {
        Ok(self.document(key)?.context())
    }

    pub fn close(&mut self, key: &HandleKey) -> Result<(), HandleError> {
        let index = self.checked_slot(key)?;
        // checked_slot established presence; invalidate first, then release.
        drop(
            self.slots[index]
                .invalidate()
                .ok_or(HandleError::InvalidHandle)?,
        );
        Ok(())
    }

    pub fn teardown(&mut self) -> Result<(), HandleError> {
        if self.disposed {
            return Err(HandleError::InvalidHandle);
        }
        self.disposed = true;
        // All keys are now invalid before any document is released.
        for slot in &mut self.slots {
            if slot.document.is_some() {
                drop(slot.invalidate());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/handles-v1/A-ink.json");

    #[test]
    fn actual_accepted_compact_limit_retains_real_successor_and_nochange_never_fakes_change() {
        const DISPATCH_A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/a.json");
        const MIX: &[u8] =
            include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/mixed-command.bin");
        const SAME: &[u8] =
            include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/no-change-command.bin");
        let mut r = HandleRegistry::new();
        let key = r.open_dispatch_known_portable(DISPATCH_A).unwrap();
        let accepted = r.dispatch(&key, &key, MIX).unwrap();
        // Test-only small cap, exactly one byte below the real mixed SCP1.
        let control = accepted.into_compact_bytes_with_maximum(446).unwrap();
        assert_eq!(&control[..6], b"SCR1\x01\x01");
        assert_eq!(
            u16::from_le_bytes(control[6..8].try_into().unwrap()) as usize,
            control.len()
        );
        assert!(control.len() <= CONTROL_BYTES);
        assert_eq!(&control[8..16], &1u64.to_le_bytes());
        assert_eq!(
            &control[control.len() - 17..control.len() - 9],
            &0u64.to_le_bytes()
        );
        assert_eq!(
            &control[control.len() - 9..control.len() - 1],
            &1u64.to_le_bytes()
        );
        assert_eq!(control.last(), Some(&1)); // accepted delta-limit recovery
        assert_eq!(
            r.context(&key).unwrap().base_revision.bridge_v1_bytes(),
            1u64.to_le_bytes()
        );
        assert_eq!(
            r.document(&key).unwrap().text("P1").unwrap(),
            "Ae\u{301}🙂!"
        );
        let unchanged = r.dispatch(&key, &key, SAME).unwrap();
        assert_eq!(
            unchanged.into_compact_bytes_with_maximum(1),
            Err(DispatchHandleError::NotCommitted)
        );
        assert_eq!(
            r.context(&key).unwrap().base_revision.bridge_v1_bytes(),
            1u64.to_le_bytes()
        );
        assert_eq!(
            r.document(&key).unwrap().text("P1").unwrap(),
            "Ae\u{301}🙂!"
        );
        assert_eq!(r.live_count(), 1);

        let mut fresh = HandleRegistry::new();
        let key = fresh.open_dispatch_known_portable(DISPATCH_A).unwrap();
        let accepted = fresh
            .dispatch(&key, &key, MIX)
            .unwrap()
            .into_compact_bytes()
            .unwrap();
        assert_eq!(&accepted[..4], b"SCP1");
        assert_eq!(accepted.len(), 447);
        assert_eq!(
            fresh.context(&key).unwrap().base_revision.bridge_v1_bytes(),
            1u64.to_le_bytes()
        );
    }

    #[test]
    fn projected_lineage_stamp_never_wraps_or_revives() {
        let mut r = HandleRegistry::new();
        let first = r.open_dispatch_known_portable(A).unwrap();
        r.next_stamp = Some(u64::MAX);
        let last = r.open_dispatch_known_portable(A).unwrap();
        assert_eq!(r.dispatch_context(&last).unwrap().stamp(), u64::MAX);
        assert_eq!(r.dispatch_context(&first).unwrap().stamp(), 1);
        r.close(&last).unwrap();
        assert!(matches!(
            r.open_dispatch_known_portable(A),
            Err(DispatchHandleError::Handle(
                HandleError::GenerationExhausted
            ))
        ));
        assert_eq!(r.live_count(), 1);
        assert_eq!(r.dispatch_context(&first).unwrap().stamp(), 1);
    }
    #[test]
    fn generation_exhaustion_retires_slot_without_revival() {
        let mut r = HandleRegistry::new();
        r.slots[0].generation = u32::MAX - 1;
        let first = r.open_known_portable(A).unwrap();
        assert_eq!(first.slot, 0);
        r.close(&first).unwrap();
        let last = r.open_known_portable(A).unwrap();
        assert_eq!(last.slot, 0);
        assert_eq!(last.generation, u32::MAX);
        assert_eq!(r.check_handle(&first), Err(HandleError::InvalidHandle));
        r.close(&last).unwrap();
        assert!(r.slots[0].retired && r.slots[0].document.is_none());
        let next = r.open_known_portable(A).unwrap();
        assert_eq!(next.slot, 1);
        assert_eq!(r.check_handle(&last), Err(HandleError::InvalidHandle));
        assert_eq!(r.live_count(), 1);
        r.teardown().unwrap();
        assert!(r.slots.iter().all(|s| s.document.is_none()));
    }

    #[test]
    fn exhaustion_and_disposed_owner_never_retarget() {
        let mut r = HandleRegistry::new();
        let key = r.open_known_portable(A).unwrap();
        r.teardown().unwrap();
        drop(r);
        let mut next = HandleRegistry::new();
        let new = next.open_known_portable(A).unwrap();
        assert_eq!(next.check_handle(&key), Err(HandleError::InvalidHandle));
        assert_eq!(next.check_handle(&new), Ok(()));
        next.close(&new).unwrap();
        for s in &mut next.slots {
            s.retired = true;
        }
        assert_eq!(next.check_open(), Err(HandleError::GenerationExhausted));
        assert!(matches!(
            next.open_known_portable(A),
            Err(HandleError::GenerationExhausted)
        ));
        assert_eq!(next.live_count(), 0);
    }
}
