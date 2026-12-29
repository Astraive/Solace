//! Actual bounded local handle ownership for WASM-004. This registry owns
//! fully admitted core sessions through BootstrapDocument. A portable ID,
//! a revision, a pointer or a serialized value is never a live handle.
use crate::build_and_load::{BootstrapDocument, BootstrapError};
use solace_core::transactions::TransactionContext;
use std::rc::{Rc, Weak};

pub const LIVE_HANDLE_LIMIT: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HandleError {
    InvalidHandle,
    LiveLimit,
    GenerationExhausted,
    Open(BootstrapError),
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
}
impl Slot {
    fn vacant() -> Self {
        Self {
            generation: 1,
            retired: false,
            document: None,
        }
    }
    fn invalidate(&mut self) -> Option<BootstrapDocument> {
        // Invalidate the live identity before transferring/dropping state.
        match self.generation.checked_add(1) {
            Some(next) => self.generation = next,
            None => self.retired = true,
        }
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
        let slot = &mut self.slots[index];
        let key = HandleKey {
            owner: Rc::downgrade(&self.owner),
            slot: index,
            generation: slot.generation,
        };
        slot.document = Some(document);
        Ok(key)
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
