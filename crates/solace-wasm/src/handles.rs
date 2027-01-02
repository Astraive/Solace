//! Actual bounded local handle ownership for WASM-004. This registry owns
//! fully admitted core sessions through BootstrapDocument. A portable ID,
//! a revision, a pointer or a serialized value is never a live handle.
use crate::{
    bridge_exchange::{
        CHUNK_BYTES, ExchangeError, PreviewSummary, TransferInfo, TransferKind, encode_projection,
        known_import_target, summarize_preview,
    },
    bridge_patches::{CompactEncodeError, DELTA_BYTES, encode_with_maximum},
    build_and_load::{BootstrapDocument, BootstrapError},
    dispatch::{BULK_BYTES, CONTROL_BYTES, DispatchError, write_control},
};
use solace_codec::encode::{EncodeTarget, encode_snapshot};
use solace_core::{
    selection_mapping::{
        SelectionProjection, SelectionReadView, SelectionRequest, SelectionTransactionOutcome,
        revision_maps::RevisionMapError,
    },
    transactions::{TransactionContext, TransactionOutcome},
};
use std::rc::{Rc, Weak};

#[path = "bridge_retained_selection.rs"]
mod retained_selection_wire;
pub use retained_selection_wire::RetainedSelectionWireError;

pub const LIVE_HANDLE_LIMIT: usize = 16;
const RETAINED_SELECTION_LIMIT: usize = 4;
const RETAINED_SELECTION_LOGICAL_BYTES: u64 = 1_048_576;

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
    TransferBusy,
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
#[cfg(feature = "parity-verification")]
pub(crate) struct VerificationReplay {
    pub outcome: solace_core::undo::UndoOutcome,
    pub stamp: u64,
    pub control: Vec<u8>,
}

#[cfg(feature = "parity-verification")]
impl DispatchReceipt {
    pub(crate) fn verification_restored(
        outcome: SelectionTransactionOutcome,
        stamp: u64,
        control: Vec<u8>,
    ) -> Self {
        Self {
            outcome,
            stamp,
            control,
        }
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

/// Native capability separate from every handle, document ID or revision.
pub struct TransferKey {
    owner: Weak<()>,
    serial: u64,
}

/// Native-only opaque named selection identity. A serial or portable document
/// identifier cannot recreate this capability. Nothing is exported to a
/// generated WASM or SDK boundary by this native registry API.
pub struct RetainedSelectionKey {
    owner: Weak<()>,
    serial: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RetainedSelectionError {
    InvalidOwner,
    InvalidReference,
    StaleCurrent,
    TransferBusy,
    ReferenceLimit,
    LogicalLimit,
    SerialExhausted,
    InvalidSource,
    NativeMap(RevisionMapError),
}

struct RetainedSelection {
    serial: u64,
    origin: usize,
    generation: u32,
    stamp: u64,
    charge: u64,
    source: SelectionReadView,
    initial: SelectionProjection,
}

struct CompletedCapture {
    serial: u64,
    stamp: u64,
    context: TransactionContext,
}
struct OutputTransfer {
    serial: u64,
    origin: usize,
    kind: TransferKind,
    stamp: u64,
    context: TransactionContext,
    total: usize,
    next: u32,
    offset: usize,
    bytes: Vec<u8>,
}

struct UploadTransfer {
    serial: u64,
    total: usize,
    next: u32,
    bytes: Vec<u8>,
    pending: bool,
}

struct Slot {
    generation: u32,
    retired: bool,
    document: Option<BootstrapDocument>,
    lineage_stamp: Option<u64>,
    completed: Option<CompletedCapture>,
}
impl Slot {
    fn vacant() -> Self {
        Self {
            generation: 1,
            retired: false,
            document: None,
            lineage_stamp: None,
            completed: None,
        }
    }
    fn invalidate(&mut self) -> Option<BootstrapDocument> {
        // Invalidate the live identity before transferring/dropping state.
        match self.generation.checked_add(1) {
            Some(next) => self.generation = next,
            None => self.retired = true,
        }
        self.lineage_stamp = None;
        self.completed = None;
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
    next_transfer: Option<u64>,
    active_transfer: Option<OutputTransfer>,
    active_upload: Option<UploadTransfer>,
    next_retained_selection: Option<u64>,
    retained_selections: [Option<RetainedSelection>; RETAINED_SELECTION_LIMIT],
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
            next_transfer: Some(1),
            active_transfer: None,
            active_upload: None,
            next_retained_selection: Some(1),
            retained_selections: std::array::from_fn(|_| None),
        }
    }

    pub fn live_count(&self) -> usize {
        self.slots.iter().filter(|s| s.document.is_some()).count()
    }

    /// Registry-wide count and logical charge for actual held source views.
    /// This deliberately narrower native limit is not a heap measurement or
    /// a projection, transport, history-retention or caller-memory guarantee.
    /// Duplicate source views are charged independently at admission.
    pub fn retained_selection_usage(&self) -> (usize, u64) {
        self.retained_selections
            .iter()
            .flatten()
            .fold((0, 0), |(count, charge), row| {
                (count + 1, charge + row.charge)
            })
    }

    fn retained_owner(&self, key: &HandleKey) -> Result<(usize, u64), RetainedSelectionError> {
        let index = self
            .checked_slot(key)
            .map_err(|_| RetainedSelectionError::InvalidOwner)?;
        let stamp = self
            .dispatch_stamp(index)
            .map_err(|_| RetainedSelectionError::InvalidOwner)?;
        Ok((index, stamp))
    }

    fn checked_retained_index(
        &self,
        origin: usize,
        stamp: u64,
        key: &RetainedSelectionKey,
    ) -> Result<usize, RetainedSelectionError> {
        if !Weak::ptr_eq(&key.owner, &Rc::downgrade(&self.owner)) {
            return Err(RetainedSelectionError::InvalidReference);
        }
        let generation = self.slots[origin].generation;
        self.retained_selections
            .iter()
            .position(|row| {
                row.as_ref().is_some_and(|row| {
                    row.serial == key.serial
                        && row.origin == origin
                        && row.generation == generation
                        && row.stamp == stamp
                })
            })
            .ok_or(RetainedSelectionError::InvalidReference)
    }

    fn retained_document(
        &self,
        index: usize,
    ) -> Result<&BootstrapDocument, RetainedSelectionError> {
        self.slots[index]
            .document
            .as_ref()
            .ok_or(RetainedSelectionError::InvalidOwner)
    }

    fn check_retained_current(
        document: &BootstrapDocument,
        current: &TransactionContext,
    ) -> Result<(), RetainedSelectionError> {
        let actual = document.context();
        if !actual.same_lineage(current)
            || actual.document_id != current.document_id
            || actual.schema_identity != current.schema_identity
            || actual.validation_profile != current.validation_profile
            || actual.base_revision != current.base_revision
        {
            return Err(RetainedSelectionError::StaleCurrent);
        }
        Ok(())
    }

    fn check_retained_idle(&self) -> Result<(), RetainedSelectionError> {
        if self.active_transfer.is_some() || self.active_upload.is_some() {
            return Err(RetainedSelectionError::TransferBusy);
        }
        Ok(())
    }

    /// Admit one named, actually checked canonical selection against the
    /// current projected owner's exact context. Reserve a bounded retained
    /// source slot/charge only after all checks succeed. No edit or transfer
    /// is requested; the immutable source never escapes this registry.
    pub fn retain_selection(
        &mut self,
        owner: &HandleKey,
        current: &TransactionContext,
        request: SelectionRequest,
    ) -> Result<RetainedSelectionKey, RetainedSelectionError> {
        let (origin, stamp) = self.retained_owner(owner)?;
        let document = self.retained_document(origin)?;
        Self::check_retained_current(document, current)?;
        self.check_retained_idle()?;
        let index = self
            .retained_selections
            .iter()
            .position(Option::is_none)
            .ok_or(RetainedSelectionError::ReferenceLimit)?;
        let remaining = RETAINED_SELECTION_LOGICAL_BYTES
            .checked_sub(self.retained_selection_usage().1)
            .ok_or(RetainedSelectionError::LogicalLimit)?;
        let serial = self
            .next_retained_selection
            .ok_or(RetainedSelectionError::SerialExhausted)?;
        let generation = self.slots[origin].generation;
        let (source, initial, charge) = document.retain_projected_selection(remaining, request)?;
        self.retained_selections[index] = Some(RetainedSelection {
            serial,
            origin,
            generation,
            stamp,
            charge,
            source,
            initial,
        });
        self.next_retained_selection = serial.checked_add(1);
        Ok(RetainedSelectionKey {
            owner: Rc::downgrade(&self.owner),
            serial,
        })
    }

    /// Read only the original registered selection, through the actual
    /// native retained-history mapper and exact current owner. No caller
    /// can replace the saved endpoints or manufacture a previous context.
    /// Native mapping refusal leaves the bounded source held until explicit
    /// release/close; it is never relabeled as a current nearby selection.
    pub fn map_retained_selection(
        &self,
        owner: &HandleKey,
        key: &RetainedSelectionKey,
        current: &TransactionContext,
    ) -> Result<SelectionProjection, RetainedSelectionError> {
        let (origin, stamp) = self.retained_owner(owner)?;
        let index = self.checked_retained_index(origin, stamp, key)?;
        let document = self.retained_document(origin)?;
        Self::check_retained_current(document, current)?;
        self.check_retained_idle()?;
        let row = self.retained_selections[index]
            .as_ref()
            .ok_or(RetainedSelectionError::InvalidReference)?;
        let request = row
            .initial
            .request_for_context(row.source.context())
            .map_err(|_| RetainedSelectionError::InvalidSource)?;
        document.map_projected_retained_selection(&row.source, request)
    }

    /// Release exactly one live named source. Explicit release is allowed
    /// during any transfer. Reused slots never revive a retired key, and
    /// an invalid native release never removes another owner's source.
    pub fn release_retained_selection(
        &mut self,
        owner: &HandleKey,
        key: &RetainedSelectionKey,
    ) -> Result<(), RetainedSelectionError> {
        let (origin, stamp) = self.retained_owner(owner)?;
        let index = self.checked_retained_index(origin, stamp, key)?;
        drop(
            self.retained_selections[index]
                .take()
                .ok_or(RetainedSelectionError::InvalidReference)?,
        );
        Ok(())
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
        if self
            .active_transfer
            .as_ref()
            .is_some_and(|t| t.origin == index)
        {
            return Err(DispatchHandleError::TransferBusy);
        }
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

    /// Explicit ordinary history profile. Both real owner keys, current
    /// projected context and absence of an originating transfer are required.
    /// Two bounded responses are reserved before the only authority call.
    #[cfg(feature = "ordinary-history-replay")]
    pub fn history_control(
        &mut self,
        key: &HandleKey,
        lineage: &HandleKey,
        source: &[u8],
    ) -> Result<Vec<u8>, DispatchHandleError> {
        self.history_control_with_extent(key, lineage, source, CONTROL_BYTES)
    }

    #[cfg(feature = "ordinary-history-replay")]
    fn history_control_with_extent(
        &mut self,
        key: &HandleKey,
        lineage: &HandleKey,
        source: &[u8],
        maximum: usize,
    ) -> Result<Vec<u8>, DispatchHandleError> {
        let index = self.checked_slot(key)?;
        let stamp = self.dispatch_stamp(index)?;
        let asserted = self.dispatch_context(lineage)?;
        if self
            .active_transfer
            .as_ref()
            .is_some_and(|t| t.origin == index)
        {
            return Err(DispatchHandleError::TransferBusy);
        }
        let control = reserve_control()?;
        let fallback = reserve_control()?;
        let document = self.slots[index]
            .document
            .as_mut()
            .ok_or(HandleError::InvalidHandle)?;
        let receipt = document.history_control(asserted.context, asserted.stamp, source)?;
        crate::bridge_history::encode(receipt, stamp, control, fallback, maximum)
    }

    // Only the sealed fixed-synthetic runner can call this feature-gated
    // local method. No generated/public arbitrary replay handle.
    #[cfg(feature = "parity-verification")]
    pub(crate) fn verification_replay(
        &mut self,
        key: &HandleKey,
        context: TransactionContext,
        direction: solace_core::undo::HistoryDirection,
    ) -> Result<VerificationReplay, DispatchHandleError> {
        let index = self.checked_slot(key)?;
        let stamp = self.dispatch_stamp(index)?;
        if self
            .active_transfer
            .as_ref()
            .is_some_and(|t| t.origin == index)
        {
            return Err(DispatchHandleError::TransferBusy);
        }
        let control = reserve_control()?;
        let document = self.slots[index]
            .document
            .as_mut()
            .ok_or(HandleError::InvalidHandle)?;
        let outcome = document.verification_replay(context, direction)?;
        // Keep the actual enum and already reserved control together; do
        // not allocate a second boxed postcommit receipt.
        Ok(VerificationReplay {
            outcome,
            stamp,
            control,
        })
    }

    fn transfer_available(&self) -> Result<u64, ExchangeError> {
        if self.disposed {
            return Err(ExchangeError::Handle(HandleError::InvalidHandle));
        }
        if self.active_transfer.is_some() || self.active_upload.is_some() {
            return Err(ExchangeError::Busy);
        }
        self.next_transfer.ok_or(ExchangeError::TransferExhausted)
    }

    fn checked_transfer(&self, key: &TransferKey) -> Result<&OutputTransfer, ExchangeError> {
        if self.disposed || !Weak::ptr_eq(&key.owner, &Rc::downgrade(&self.owner)) {
            return Err(ExchangeError::InvalidTransfer);
        }
        self.active_transfer
            .as_ref()
            .filter(|t| t.serial == key.serial)
            .ok_or(ExchangeError::InvalidTransfer)
    }

    fn begin_output(
        &mut self,
        key: &HandleKey,
        kind: TransferKind,
        target: Option<EncodeTarget<'_>>,
    ) -> Result<TransferKey, ExchangeError> {
        let origin = self.checked_slot(key).map_err(ExchangeError::Handle)?;
        let stamp = self
            .dispatch_stamp(origin)
            .map_err(ExchangeError::Dispatch)?;
        let serial = self.transfer_available()?;
        let (captured, charge) = self
            .document(key)
            .map_err(ExchangeError::Handle)?
            .projected_capture()
            .map_err(ExchangeError::Dispatch)?;
        let bytes = match kind {
            TransferKind::Snapshot => {
                encode_projection(&captured, stamp, charge).map_err(ExchangeError::Snapshot)?
            }
            TransferKind::PortableExport => {
                let target = target.ok_or(ExchangeError::MissingTarget)?;
                encode_snapshot(captured.view(), target).map_err(ExchangeError::Encode)?
            }
            TransferKind::PortableUpload | TransferKind::PendingImport => {
                return Err(ExchangeError::InvalidTransfer);
            }
        };
        let total = bytes.len();
        if total == 0 || total > BULK_BYTES as usize {
            return Err(ExchangeError::OutputUnavailable);
        }
        // No live-state change or token publication before actual complete
        // read-only encoding. Only small capture metadata outlives the body.
        self.active_transfer = Some(OutputTransfer {
            serial,
            origin,
            kind,
            stamp,
            context: captured.context().clone(),
            total,
            next: 0,
            offset: 0,
            bytes,
        });
        self.next_transfer = serial.checked_add(1);
        Ok(TransferKey {
            owner: Rc::downgrade(&self.owner),
            serial,
        })
    }

    pub fn begin_snapshot(&mut self, key: &HandleKey) -> Result<TransferKey, ExchangeError> {
        self.begin_output(key, TransferKind::Snapshot, None)
    }

    pub fn begin_export(
        &mut self,
        key: &HandleKey,
        target: Option<EncodeTarget<'_>>,
    ) -> Result<TransferKey, ExchangeError> {
        self.begin_output(key, TransferKind::PortableExport, target)
    }

    pub fn transfer_info(&self, key: &TransferKey) -> Result<TransferInfo, ExchangeError> {
        if let Ok(t) = self.checked_transfer(key) {
            return Ok(TransferInfo {
                kind: t.kind,
                total: u32::try_from(t.total).map_err(|_| ExchangeError::OutputUnavailable)?,
                stamp: Some(t.stamp),
                context: Some(t.context.clone()),
            });
        }
        let upload = self.checked_upload(key)?;
        Ok(TransferInfo {
            kind: if upload.pending {
                TransferKind::PendingImport
            } else {
                TransferKind::PortableUpload
            },
            total: u32::try_from(upload.total).map_err(|_| ExchangeError::OutputUnavailable)?,
            stamp: None,
            context: None,
        })
    }

    pub fn transfer_context_control(
        &mut self,
        key: &TransferKey,
    ) -> Result<Vec<u8>, ExchangeError> {
        let t = self.checked_transfer(key)?;
        let result = (|| {
            let mut control = reserve_control().map_err(|_| ExchangeError::OutputUnavailable)?;
            write_control(
                &mut control,
                2,
                t.stamp,
                &t.context,
                t.context.base_revision,
            )
            .ok_or(ExchangeError::OutputUnavailable)?;
            Ok(control)
        })();
        if result.is_err() {
            self.active_transfer = None;
        }
        result
    }

    pub fn transfer_chunk(
        &mut self,
        key: &TransferKey,
        index: u32,
    ) -> Result<Vec<u8>, ExchangeError> {
        let current = self.checked_transfer(key)?;
        if index != current.next || current.offset == current.total {
            return Err(ExchangeError::Sequence);
        }
        let result = (|| {
            let t = self
                .active_transfer
                .as_mut()
                .ok_or(ExchangeError::InvalidTransfer)?;
            let end = t
                .offset
                .checked_add(CHUNK_BYTES)
                .map(|n| n.min(t.total))
                .ok_or(ExchangeError::OutputUnavailable)?;
            let source = t
                .bytes
                .get(t.offset..end)
                .ok_or(ExchangeError::OutputUnavailable)?;
            let mut owned = Vec::new();
            owned
                .try_reserve_exact(source.len())
                .map_err(|_| ExchangeError::OutputUnavailable)?;
            owned.extend_from_slice(source);
            t.next = t
                .next
                .checked_add(1)
                .ok_or(ExchangeError::OutputUnavailable)?;
            t.offset = end;
            if end == t.total {
                // Final copied chunk owns its data; release body even
                // while awaiting the explicit finish.
                t.bytes = Vec::new();
            }
            Ok(owned)
        })();
        if result.is_err() {
            // A genuine matched output failure releases the capture.
            // Foreign/sequence refusals above never consume a transfer.
            self.active_transfer = None;
        }
        result
    }

    pub fn finish_output(&mut self, key: &TransferKey) -> Result<(), ExchangeError> {
        self.checked_transfer(key)?;
        let t = self
            .active_transfer
            .take()
            .ok_or(ExchangeError::InvalidTransfer)?;
        if t.offset != t.total {
            return Err(ExchangeError::Incomplete);
        }
        if t.kind == TransferKind::Snapshot {
            let slot = self
                .slots
                .get_mut(t.origin)
                .ok_or(ExchangeError::InvalidTransfer)?;
            if slot.lineage_stamp != Some(t.stamp) || slot.document.is_none() {
                return Err(ExchangeError::InvalidTransfer);
            }
            slot.completed = Some(CompletedCapture {
                serial: t.serial,
                stamp: t.stamp,
                context: t.context,
            });
        }
        Ok(())
    }

    /// Validate an actual, completely transferred capture against its
    /// still-current live owner. Consumes only the receipt on success.
    /// This is not proof that a caller installed the host projection.
    pub fn adopt_snapshot(
        &mut self,
        key: &HandleKey,
        transfer: &TransferKey,
    ) -> Result<Vec<u8>, ExchangeError> {
        let index = self.checked_slot(key).map_err(ExchangeError::Handle)?;
        if !Weak::ptr_eq(&transfer.owner, &Rc::downgrade(&self.owner)) {
            return Err(ExchangeError::InvalidTransfer);
        }
        let stamp = self
            .dispatch_stamp(index)
            .map_err(ExchangeError::Dispatch)?;
        let complete = self.slots[index]
            .completed
            .as_ref()
            .filter(|c| c.serial == transfer.serial && c.stamp == stamp)
            .ok_or(ExchangeError::InvalidTransfer)?;
        let context = self.context(key).map_err(ExchangeError::Handle)?;
        if !complete.context.same_lineage(&context)
            || complete.context.base_revision != context.base_revision
            || complete.context.document_id != context.document_id
            || complete.context.schema_identity != context.schema_identity
            || complete.context.validation_profile != context.validation_profile
        {
            return Err(ExchangeError::StaleCapture);
        }
        let mut control = reserve_control().map_err(|_| ExchangeError::OutputUnavailable)?;
        write_control(
            &mut control,
            2,
            stamp,
            &complete.context,
            complete.context.base_revision,
        )
        .ok_or(ExchangeError::OutputUnavailable)?;
        self.slots[index].completed = None;
        Ok(control)
    }

    fn checked_upload(&self, key: &TransferKey) -> Result<&UploadTransfer, ExchangeError> {
        if self.disposed || !Weak::ptr_eq(&key.owner, &Rc::downgrade(&self.owner)) {
            return Err(ExchangeError::InvalidTransfer);
        }
        self.active_upload
            .as_ref()
            .filter(|t| t.serial == key.serial)
            .ok_or(ExchangeError::InvalidTransfer)
    }

    pub fn begin_import(
        &mut self,
        target: Option<EncodeTarget<'_>>,
        total: u32,
    ) -> Result<TransferKey, ExchangeError> {
        known_import_target(target)?;
        let serial = self.transfer_available()?;
        let total = usize::try_from(total).map_err(|_| ExchangeError::BulkLimit)?;
        if total > BULK_BYTES as usize {
            return Err(ExchangeError::BulkLimit);
        }
        // The declared extent only bounds observed future chunks. No
        // capacity allocation based on a caller's desired total.
        self.active_upload = Some(UploadTransfer {
            serial,
            total,
            next: 0,
            bytes: Vec::new(),
            pending: false,
        });
        self.next_transfer = serial.checked_add(1);
        Ok(TransferKey {
            owner: Rc::downgrade(&self.owner),
            serial,
        })
    }

    pub fn push_import_chunk(
        &mut self,
        key: &TransferKey,
        index: u32,
        source: &[u8],
    ) -> Result<(), ExchangeError> {
        let current = self.checked_upload(key)?;
        if current.pending || index != current.next {
            return Err(ExchangeError::Sequence);
        }
        let result = (|| {
            let upload = self
                .active_upload
                .as_mut()
                .ok_or(ExchangeError::InvalidTransfer)?;
            let remaining = upload
                .total
                .checked_sub(upload.bytes.len())
                .ok_or(ExchangeError::ChunkExtent)?;
            // Deterministic sequence: each chunk is the full bounded next
            // extent except the final remainder. No partial/mixed body.
            if source.len() > CHUNK_BYTES {
                return Err(ExchangeError::ChunkLimit);
            }
            if remaining == 0 || source.len() != remaining.min(CHUNK_BYTES) {
                return Err(ExchangeError::ChunkExtent);
            }
            upload
                .bytes
                .try_reserve_exact(source.len())
                .map_err(|_| ExchangeError::OutputUnavailable)?;
            upload.bytes.extend_from_slice(source);
            upload.next = upload
                .next
                .checked_add(1)
                .ok_or(ExchangeError::ChunkExtent)?;
            Ok(())
        })();
        if result.is_err() {
            // Genuine invalid extent or inability to safely receive this
            // upload aborts only that matched transfer, not a live session.
            self.active_upload = None;
        }
        result
    }

    pub fn preview_import(&mut self, key: &TransferKey) -> Result<PreviewSummary, ExchangeError> {
        let upload = self.checked_upload(key)?;
        if upload.pending {
            return Err(ExchangeError::InvalidTransfer);
        }
        if upload.bytes.len() != upload.total {
            self.active_upload = None;
            return Err(ExchangeError::Incomplete);
        }
        let summary = summarize_preview(&upload.bytes);
        // Drop the borrowed report and all noneligible input. Retain only
        // the exact immutable upload for explicit known-only acceptance.
        if summary.pending_known {
            self.active_upload
                .as_mut()
                .ok_or(ExchangeError::InvalidTransfer)?
                .pending = true;
        } else {
            self.active_upload = None;
        }
        Ok(summary)
    }

    pub fn accept_import(&mut self, key: &TransferKey) -> Result<HandleKey, ExchangeError> {
        if !self.checked_upload(key)?.pending {
            return Err(ExchangeError::InvalidTransfer);
        }
        let upload = self
            .active_upload
            .take()
            .ok_or(ExchangeError::InvalidTransfer)?;
        let index = self.available().map_err(ExchangeError::Handle)?;
        let stamp = self
            .next_stamp
            .ok_or(ExchangeError::Handle(HandleError::GenerationExhausted))?;
        // Explicit acceptance revalidates precisely the retained bytes
        // through actual shared decoding and projected admission. Never
        // receives a new source/target, an existing live handle, or a
        // caller-created codec report. No original session is replaced.
        let document = BootstrapDocument::open_projected_bulk(&upload.bytes)
            .map_err(ExchangeError::Dispatch)?;
        let published = self.publish(index, document, Some(stamp));
        self.next_stamp = stamp.checked_add(1);
        Ok(published)
    }

    pub fn cancel_transfer(&mut self, key: &TransferKey) -> Result<(), ExchangeError> {
        if self.checked_transfer(key).is_ok() {
            self.active_transfer = None;
        } else {
            self.checked_upload(key)?;
            self.active_upload = None;
        }
        Ok(())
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
        if self
            .active_transfer
            .as_ref()
            .is_some_and(|t| t.origin == index)
        {
            self.active_transfer = None;
        }
        // Retire all retained keys for this exact owning slot before its
        // generation is invalidated and its document is released.
        for retained in &mut self.retained_selections {
            if retained.as_ref().is_some_and(|row| row.origin == index) {
                *retained = None;
            }
        }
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
        self.active_transfer = None;
        self.active_upload = None;
        // All keys are now invalid before any document is released.
        // Drop the bounded retained sources before the document owners.
        for retained in &mut self.retained_selections {
            *retained = None;
        }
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

    #[cfg(feature = "ordinary-history-replay")]
    #[test]
    fn artificial_history_response_extent_preserves_accepted_revision_and_never_retries() {
        const SOURCE: &[u8] =
            include_bytes!("../../../tests/fixtures/wasm/parity-v1/portable-A.json");
        const EDIT: &[u8] =
            include_bytes!("../../../tests/fixtures/wasm/parity-v1/insert-nested.bin");
        let hex = |s: &str| {
            s.as_bytes()
                .as_chunks::<2>()
                .0
                .iter()
                .map(|x| u8::from_str_radix(std::str::from_utf8(x).unwrap(), 16).unwrap())
                .collect::<Vec<_>>()
        };
        let mut r = HandleRegistry::new();
        let key = r.open_dispatch_known_portable(SOURCE).unwrap();
        r.dispatch(&key, &key, EDIT).unwrap();
        let undo = hex(
            "53485131010000007500000001000000000000001000646f632d6e61746976652d6d697865641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763010000000000000001",
        );
        let redo = hex(
            "53485131010000007500000001000000000000001000646f632d6e61746976652d6d697865641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763020000000000000002",
        );
        // Test-private artificial output extent: one less than actual
        // 189 bytes, NOT a reachable ordinary runtime configuration.
        assert_eq!(
            r.history_control_with_extent(&key, &key, &undo, 188)
                .unwrap(),
            hex(
                "534852310106780001000000000000001000646f632d6e61746976652d6d697865641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d65676301000000000000000200000000000000"
            )
        );
        assert_eq!(
            r.context(&key).unwrap().base_revision.bridge_v1_bytes(),
            2u64.to_le_bytes()
        );
        assert!(r.document(&key).unwrap().block_type("G3").is_err());
        assert!(r.history_control(&key, &key, &undo).is_err());
        assert_eq!(
            r.history_control_with_extent(&key, &key, &redo, 188)
                .unwrap(),
            hex(
                "534852310107780001000000000000001000646f632d6e61746976652d6d697865641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d65676302000000000000000300000000000000"
            )
        );
        assert_eq!(
            r.context(&key).unwrap().base_revision.bridge_v1_bytes(),
            3u64.to_le_bytes()
        );
        assert_eq!(r.document(&key).unwrap().text("P3").unwrap(), "solar ink");
        let read = hex(
            "53485131010000007500000001000000000000001000646f632d6e61746976652d6d697865641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763030000000000000000",
        );
        assert_eq!(
            r.history_control_with_extent(&key, &key, &read, 1),
            Err(DispatchHandleError::NotCommitted)
        );
        let boundary = hex(
            "53485131010000007500000001000000000000001000646f632d6e61746976652d6d697865641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763030000000000000003",
        );
        assert_eq!(
            r.history_control_with_extent(&key, &key, &boundary, 1),
            Err(DispatchHandleError::OutcomeUncertain)
        );
        assert_eq!(
            r.history_control(&key, &key, &read).unwrap(),
            hex(
                "5348523101009d0001000000000000001000646f632d6e61746976652d6d697865641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d65676303000000000000000300000000000000010000009f0100000000000101000000000000000100000000000000010000009f01000000"
            )
        );
        r.close(&key).unwrap();
        assert_eq!(r.live_count(), 0);
    }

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
    fn inconsistent_capture_control_releases_only_matched_transfer() {
        let mut r = HandleRegistry::new();
        let a = r.open_dispatch_known_portable(A).unwrap();
        let capture = r.begin_snapshot(&a).unwrap();
        // Internal invariant calibration: impossible actual captured
        // metadata cannot leave the originating handle permanently busy.
        r.active_transfer
            .as_mut()
            .unwrap()
            .context
            .validation_profile
            .clear();
        assert_eq!(
            r.transfer_context_control(&capture),
            Err(ExchangeError::OutputUnavailable)
        );
        assert!(r.active_transfer.is_none());
        assert!(r.begin_snapshot(&a).is_ok());
        assert_eq!(r.live_count(), 1);
    }

    #[test]
    fn inconsistent_owned_capture_releases_only_matched_transfer() {
        let mut r = HandleRegistry::new();
        let a = r.open_dispatch_known_portable(A).unwrap();
        let capture = r.begin_snapshot(&a).unwrap();
        // Internal invariant calibration only: corrupt the private
        // retained body to exercise the real output-failure cleanup.
        r.active_transfer.as_mut().unwrap().bytes.clear();
        assert_eq!(
            r.transfer_chunk(&capture, 0),
            Err(ExchangeError::OutputUnavailable)
        );
        assert!(r.active_transfer.is_none());
        assert_eq!(
            r.transfer_chunk(&capture, 0),
            Err(ExchangeError::InvalidTransfer)
        );
        assert!(r.begin_snapshot(&a).is_ok());
        assert_eq!(r.live_count(), 1);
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
