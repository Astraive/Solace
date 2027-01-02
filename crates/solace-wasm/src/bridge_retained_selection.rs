//! Native-only bounded SRQ1/SRR1 support over the exact existing retained
//! registry. No generated exports, ABI/profile selection, new editing
//! authority, binary refusal schema, or SDK binding is introduced here.
use super::{HandleKey, HandleRegistry, RetainedSelectionError, RetainedSelectionKey};
use crate::{
    bridge_patches::encode_retained_selection_response,
    dispatch::{decode_retained_map, decode_retained_registration},
};

/// Finite local native failures. Refusals never return partial response
/// bytes or expose a raw historical selection, owner key or context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RetainedSelectionWireError {
    ExtentLimit,
    UnsupportedContract,
    UnsupportedVersion,
    UnsupportedAction,
    MalformedRequest,
    Registry(RetainedSelectionError),
    OutputUnavailable,
}

impl From<RetainedSelectionError> for RetainedSelectionWireError {
    fn from(error: RetainedSelectionError) -> Self {
        Self::Registry(error)
    }
}

impl HandleRegistry {
    /// Admit the exact named current source through the existing native
    /// authority. The actual projected owner is checked before reading
    /// any caller bytes. SRQ1 is only an asserted current read request;
    /// neither its serialized stamp nor its document ID creates lineage.
    pub fn retain_selection_wire(
        &mut self,
        owner: &HandleKey,
        bytes: &[u8],
    ) -> Result<RetainedSelectionKey, RetainedSelectionWireError> {
        let (origin, stamp) = self.retained_owner(owner)?;
        let current = self.retained_document(origin)?.context();
        let request = decode_retained_registration(bytes, &current, stamp)?;
        Ok(self.retain_selection(owner, &current, request)?)
    }

    /// Resolve only the genuine named source through the existing native
    /// read mapper. Validate real owner and opaque key membership before
    /// the body, then compare the complete asserted current context.
    /// On success return a fresh bounded SRR1 owned byte vector. Any
    /// native loss/refusal or writer failure returns no response bytes.
    /// Explicit release continues to use the existing typed owner/key
    /// operation, including during active transfers.
    pub fn map_retained_selection_wire(
        &self,
        owner: &HandleKey,
        key: &RetainedSelectionKey,
        bytes: &[u8],
    ) -> Result<Vec<u8>, RetainedSelectionWireError> {
        let (origin, stamp) = self.retained_owner(owner)?;
        self.checked_retained_index(origin, stamp, key)?;
        let current = self.retained_document(origin)?.context();
        decode_retained_map(bytes, &current, stamp)?;
        let projected = self.map_retained_selection(owner, key, &current)?;
        encode_retained_selection_response(&projected, &current, stamp)
            .map_err(|_| RetainedSelectionWireError::OutputUnavailable)
    }
}
