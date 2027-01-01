//! Narrow WASM-003 known-document bootstrap. Actual core and codec admission
//! are authoritative; this is not the full WASM-001 dispatch/snapshot/close
//! contract, a durable document, or an opaque-extension editing route.
use crate::{
    dispatch::{BULK_BYTES, DispatchError, execute_dispatch, projection_budget_for},
    handles::{DispatchHandleError, HandleError, RetainedSelectionError},
};
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::{DecodeDiagnostic, DecodeError},
};
use solace_core::{
    Revision,
    block_schema::SchemaBoundSnapshot,
    model::{Block, BlockId, BlockProperties, BlockType},
    projection_budget::ProjectedTransactionSession,
    rich_text::Mark,
    selection_mapping::{
        MappedEndpoint, SelectionMapping, SelectionProjection, SelectionReadView, SelectionRequest,
        SelectionTransactionOutcome,
    },
    snapshot::RevisionedSnapshot,
    transactions::{TransactionContext, TransactionSession},
};
use std::sync::Arc;

/// Initial single owned chunk subset, intentionally narrower than the
/// complete bridge's 128 MiB bulk transfer limit.
pub const BOOTSTRAP_CHUNK_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootstrapError {
    TransferLimit,
    PortableRejected(DecodeDiagnostic),
    InspectionOnly,
    Internal,
    InvalidIdentity,
    MissingBlock,
    InvalidIndex,
    WrongKind,
}

impl BootstrapError {
    /// Finite bootstrap diagnostic code. No raw codec payload or arbitrary
    /// error display crosses this provisional boundary.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TransferLimit => "transfer-limit",
            Self::PortableRejected(_) => "portable-rejected",
            Self::InspectionOnly => "inspection-only",
            Self::Internal => "internal-bootstrap",
            Self::InvalidIdentity => "invalid-identity",
            Self::MissingBlock => "missing-block",
            Self::InvalidIndex => "invalid-index",
            Self::WrongKind => "wrong-kind",
        }
    }
}

/// Small honest known-mark observation (not a mutable mark representation).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BootstrapMarkRun {
    pub start_byte: u32,
    pub end_byte: u32,
    pub bold: bool,
    pub emphasis: bool,
}

/// One owned, known-compatible actual local session. There is no editing
/// method or portable-ID-as-handle in the bootstrap API. Dropping this
/// owner releases its session; multi-handle lifecycle belongs to WASM-004.
pub struct BootstrapDocument {
    session: OwnedSession,
}
enum OwnedSession {
    Read(TransactionSession),
    Projected(ProjectedTransactionSession),
}
fn known_snapshot(
    source: &[u8],
    maximum: usize,
) -> Result<Arc<SchemaBoundSnapshot>, BootstrapError> {
    if source.len() > maximum {
        return Err(BootstrapError::TransferLimit);
    }
    match decode_snapshot(source) {
        Ok(DecodedEnvelope::Editable(document)) => {
            let snapshot = document.into_snapshot();
            if snapshot.revision() != Revision::initial() {
                return Err(BootstrapError::Internal);
            }
            Ok(snapshot)
        }
        // The known-only profile never strips or bypasses opaque payload.
        Ok(DecodedEnvelope::InspectionOnly(_)) => Err(BootstrapError::InspectionOnly),
        Err(DecodeError::Rejected(diagnostic)) => Err(BootstrapError::PortableRejected(diagnostic)),
        Err(DecodeError::Internal(_)) => Err(BootstrapError::Internal),
    }
}
impl BootstrapDocument {
    pub fn open_known_portable(source: &[u8]) -> Result<Self, BootstrapError> {
        Ok(Self {
            session: OwnedSession::Read(TransactionSession::new(known_snapshot(
                source,
                BOOTSTRAP_CHUNK_BYTES,
            )?)),
        })
    }
    pub(crate) fn open_projected(source: &[u8]) -> Result<Self, DispatchHandleError> {
        Self::open_projected_with_limit(source, BOOTSTRAP_CHUNK_BYTES)
    }
    /// Used only by the explicit already-completed known import transfer.
    /// Direct bootstrap/dispatch open retains its original 1 MiB bound.
    pub(crate) fn open_projected_bulk(source: &[u8]) -> Result<Self, DispatchHandleError> {
        Self::open_projected_with_limit(source, BULK_BYTES as usize)
    }
    fn open_projected_with_limit(
        source: &[u8],
        maximum: usize,
    ) -> Result<Self, DispatchHandleError> {
        let snapshot = known_snapshot(source, maximum)
            .map_err(|e| DispatchHandleError::Handle(HandleError::Open(e)))?;
        let budget = projection_budget_for(&snapshot).map_err(DispatchHandleError::Dispatch)?;
        let session = ProjectedTransactionSession::new(snapshot, budget)
            .map_err(|e| DispatchHandleError::Dispatch(DispatchError::Projection(e)))?;
        Ok(Self {
            session: OwnedSession::Projected(session),
        })
    }
    /// Exact immutable snapshot and cached projected extent from one
    /// borrow of the same real projected authority.
    pub(crate) fn projected_capture(
        &self,
    ) -> Result<(RevisionedSnapshot, u64), DispatchHandleError> {
        match &self.session {
            OwnedSession::Projected(session) => {
                Ok((session.revisioned_snapshot(), session.projection_bytes()))
            }
            OwnedSession::Read(_) => Err(DispatchHandleError::Handle(HandleError::InvalidHandle)),
        }
    }
    /// Admit a genuine projected source view and original checked named
    /// selection on one borrow of the existing owner. Check the actual
    /// cached logical extent before retaining any view. No independent
    /// mapping, coordinate or snapshot authority is created.
    pub(crate) fn retain_projected_selection(
        &self,
        remaining: u64,
        request: SelectionRequest,
    ) -> Result<(SelectionReadView, SelectionProjection, u64), RetainedSelectionError> {
        let OwnedSession::Projected(session) = &self.session else {
            return Err(RetainedSelectionError::InvalidOwner);
        };
        let charge = session.projection_bytes();
        if charge > remaining {
            return Err(RetainedSelectionError::LogicalLimit);
        }
        let source = session.selection_read_view();
        let selection = source
            .resolve(request)
            .map_err(|_| RetainedSelectionError::InvalidSource)?;
        let exact = |endpoint: &MappedEndpoint| {
            !endpoint.adjusted() && endpoint.last_mechanical_byte() == endpoint.byte_offset()
        };
        let admitted = match selection.mapping() {
            SelectionMapping::MappedCaret(endpoint) => exact(endpoint),
            SelectionMapping::MappedRange(range) => exact(range.anchor()) && exact(range.focus()),
            SelectionMapping::Unrequested | SelectionMapping::Unresolved(_) => false,
        };
        if !admitted {
            return Err(RetainedSelectionError::InvalidSource);
        }
        Ok((source, selection, charge))
    }

    /// Borrow only the same projected authority and delegate to the
    /// accepted native read-only retained-history map.
    pub(crate) fn map_projected_retained_selection(
        &self,
        source: &SelectionReadView,
        request: SelectionRequest,
    ) -> Result<SelectionProjection, RetainedSelectionError> {
        let OwnedSession::Projected(session) = &self.session else {
            return Err(RetainedSelectionError::InvalidOwner);
        };
        session
            .map_selection_from(source, request)
            .map_err(RetainedSelectionError::NativeMap)
    }

    #[cfg(feature = "parity-verification")]
    pub(crate) fn verification_projected(&self) -> Option<&ProjectedTransactionSession> {
        match &self.session {
            OwnedSession::Projected(session) => Some(session),
            OwnedSession::Read(_) => None,
        }
    }

    #[cfg(feature = "parity-verification")]
    pub(crate) fn verification_replay(
        &mut self,
        context: TransactionContext,
        direction: solace_core::undo::HistoryDirection,
    ) -> Result<solace_core::undo::UndoOutcome, DispatchHandleError> {
        let OwnedSession::Projected(session) = &mut self.session else {
            return Err(HandleError::InvalidHandle.into());
        };
        session
            .verification_replay(context, direction)
            .map_err(|error| {
                DispatchHandleError::Dispatch(match error {
                    solace_core::projection_budget::ProjectedTransactionError::Core(error) => {
                        DispatchError::Core(solace_core::public_errors::PublicError::from(error))
                    }
                    solace_core::projection_budget::ProjectedTransactionError::Projection(
                        error,
                    ) => DispatchError::Projection(error),
                })
            })
    }

    pub(crate) fn context(&self) -> TransactionContext {
        match &self.session {
            OwnedSession::Read(session) => session.context(),
            OwnedSession::Projected(session) => session.context(),
        }
    }
    fn revisioned_snapshot(&self) -> RevisionedSnapshot {
        match &self.session {
            OwnedSession::Read(session) => session.revisioned_snapshot(),
            OwnedSession::Projected(session) => session.revisioned_snapshot(),
        }
    }
    pub(crate) fn dispatch(
        &mut self,
        context: TransactionContext,
        stamp: u64,
        bytes: &[u8],
    ) -> Result<SelectionTransactionOutcome, DispatchHandleError> {
        match &mut self.session {
            OwnedSession::Read(_) => Err(DispatchHandleError::Handle(HandleError::InvalidHandle)),
            OwnedSession::Projected(session) => execute_dispatch(session, context, stamp, bytes)
                .map_err(DispatchHandleError::Dispatch),
        }
    }

    #[cfg(feature = "ordinary-history-replay")]
    pub(crate) fn history_control(
        &mut self,
        context: TransactionContext,
        stamp: u64,
        bytes: &[u8],
    ) -> Result<crate::bridge_history::HistoryReceipt, DispatchHandleError> {
        match &mut self.session {
            OwnedSession::Read(_) => Err(DispatchHandleError::Handle(HandleError::InvalidHandle)),
            OwnedSession::Projected(session) => {
                crate::bridge_history::execute(session, context, stamp, bytes)
                    .map_err(DispatchHandleError::Dispatch)
            }
        }
    }

    pub fn document_id(&self) -> String {
        let view = self.revisioned_snapshot();
        view.context().document_id.as_str().to_owned()
    }

    pub fn is_initial_revision(&self) -> bool {
        self.revisioned_snapshot().revision() == Revision::initial()
    }

    pub fn root_count(&self) -> u32 {
        // The admitted CORE-003 model caps all blocks at 100,000, so this
        // actual root count is always an exact u32, not an unbounded cast.
        self.revisioned_snapshot().view().root_child_ids().len() as u32
    }

    pub fn root_id(&self, index: u32) -> Result<String, BootstrapError> {
        self.revisioned_snapshot()
            .view()
            .root_child_ids()
            .get(index as usize)
            .map(|id| id.as_str().to_owned())
            .ok_or(BootstrapError::InvalidIndex)
    }

    fn with_block<T>(
        &self,
        id: &str,
        read: impl FnOnce(&Block) -> Result<T, BootstrapError>,
    ) -> Result<T, BootstrapError> {
        let id = BlockId::new(id).map_err(|_| BootstrapError::InvalidIdentity)?;
        let view = self.revisioned_snapshot();
        let block = view
            .view()
            .model()
            .lookup(&id)
            .map_err(|_| BootstrapError::MissingBlock)?;
        read(block)
    }

    pub fn block_type(&self, id: &str) -> Result<&'static str, BootstrapError> {
        self.with_block(id, |block| {
            Ok(match block.block_type() {
                BlockType::Group => "group",
                BlockType::Paragraph => "paragraph",
                BlockType::Heading => "heading",
            })
        })
    }

    pub fn child_count(&self, id: &str) -> Result<u32, BootstrapError> {
        self.with_block(id, |block| {
            u32::try_from(block.child_ids().len()).map_err(|_| BootstrapError::Internal)
        })
    }

    pub fn child_id(&self, id: &str, index: u32) -> Result<String, BootstrapError> {
        self.with_block(id, |block| {
            block
                .child_ids()
                .get(index as usize)
                .map(|child| child.as_str().to_owned())
                .ok_or(BootstrapError::InvalidIndex)
        })
    }

    pub fn text(&self, id: &str) -> Result<String, BootstrapError> {
        self.with_block(id, |block| {
            let text = block.text().ok_or(BootstrapError::WrongKind)?;
            if text.len() > BOOTSTRAP_CHUNK_BYTES {
                return Err(BootstrapError::TransferLimit);
            }
            Ok(text.to_owned())
        })
    }

    pub fn heading_level(&self, id: &str) -> Result<u8, BootstrapError> {
        self.with_block(id, |block| match block.properties() {
            BlockProperties::Heading { level } => Ok(level.get()),
            BlockProperties::Empty => Err(BootstrapError::WrongKind),
        })
    }

    pub fn mark_run_count(&self, id: &str) -> Result<u32, BootstrapError> {
        self.with_block(id, |block| {
            let rich = block.rich_text().ok_or(BootstrapError::WrongKind)?;
            u32::try_from(rich.runs().len()).map_err(|_| BootstrapError::Internal)
        })
    }

    pub fn mark_run(&self, id: &str, index: u32) -> Result<BootstrapMarkRun, BootstrapError> {
        self.with_block(id, |block| {
            let rich = block.rich_text().ok_or(BootstrapError::WrongKind)?;
            let run = rich
                .runs()
                .get(index as usize)
                .ok_or(BootstrapError::InvalidIndex)?;
            Ok(BootstrapMarkRun {
                start_byte: u32::try_from(run.start_byte())
                    .map_err(|_| BootstrapError::Internal)?,
                end_byte: u32::try_from(run.end_byte()).map_err(|_| BootstrapError::Internal)?,
                bold: run.marks().contains(Mark::Bold),
                emphasis: run.marks().contains(Mark::Emphasis),
            })
        })
    }
}
