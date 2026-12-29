//! Explicit opt-in guarded editing of v1 transport-only opaque data. No
//! plugin execution, feature interpretation, implicit data loss or host
//! persistence authority. Complete values, tokens and stable associations
//! are immutable; the existing native transaction/replay driver alone
//! publishes the known semantic tree.
use crate::{
    decode::{InspectedDocument, OpaqueAssociation, OpaqueEntry},
    encode::{EncodeError, PORTABLE_PROFILE, encode_opaque_view},
};
use solace_core::{
    guarded_session::{GuardedError, GuardedSnapshotView, GuardedTransactionSession},
    model::BlockId,
    public_errors::PublicError,
    selection_mapping::{SelectionRequest, SelectionTransactionOutcome},
    transactions::{
        HistoryTransitionIntake, PendingOutboundTransitions, TransactionBatch, TransactionContext,
        TransactionOutcome,
    },
    undo::{HistoryGroupInfo, HistoryIntent, HistorySummary, UndoOutcome},
};
use std::{collections::BTreeMap, fmt};

/// Codec preservation is a distinct finite refusal, not a new core
/// validation class or a claimed wire format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpaqueEditError {
    Core(PublicError),
    PreservationRequired { operation_index: Option<usize> },
}
impl From<GuardedError> for OpaqueEditError {
    fn from(error: GuardedError) -> Self {
        match error {
            GuardedError::Core(error) => Self::Core(PublicError::from(error)),
            GuardedError::PreservationRequired { operation_index } => {
                Self::PreservationRequired { operation_index }
            }
        }
    }
}
impl OpaqueEditError {
    const fn preservation() -> Self {
        Self::PreservationRequired {
            operation_index: None,
        }
    }
    pub fn class(self) -> Option<&'static str> {
        match self {
            Self::PreservationRequired { .. } => Some("schema-mismatch"),
            Self::Core(PublicError::Rejected(error)) => Some(error.class()),
            Self::Core(PublicError::Fault(_)) => None,
        }
    }
    pub fn reason(self) -> Option<&'static str> {
        match self {
            Self::PreservationRequired { .. } => Some("opaque-extension-preservation-required"),
            Self::Core(PublicError::Rejected(error)) => Some(error.reason()),
            Self::Core(PublicError::Fault(_)) => None,
        }
    }
    pub fn profile(self) -> Option<&'static str> {
        match self {
            Self::PreservationRequired { .. } => Some(PORTABLE_PROFILE),
            Self::Core(PublicError::Rejected(error)) => Some(error.profile()),
            Self::Core(PublicError::Fault(_)) => None,
        }
    }
    pub fn operation_index(self) -> Option<usize> {
        match self {
            Self::PreservationRequired { operation_index } => operation_index,
            Self::Core(PublicError::Rejected(error)) => error.operation_index(),
            Self::Core(PublicError::Fault(error)) => error.operation_index(),
        }
    }
}
impl fmt::Display for OpaqueEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(error) => error.fmt(f),
            Self::PreservationRequired { operation_index } => {
                write!(
                    f,
                    "schema-mismatch / opaque-extension-preservation-required ({PORTABLE_PROFILE})"
                )?;
                if let Some(index) = operation_index {
                    write!(f, "; operationIndex={index}")?;
                }
                Ok(())
            }
        }
    }
}
impl std::error::Error for OpaqueEditError {}

/// Group exact immutable decoded entries by association, never by block
/// position. Canonical export looks up bags in current semantic preorder.
pub(crate) struct OpaqueBags {
    document: Vec<OpaqueEntry>,
    blocks: BTreeMap<String, Vec<OpaqueEntry>>,
}
impl OpaqueBags {
    fn new(
        entries: Vec<OpaqueEntry>,
        optional: &[String],
    ) -> Result<(Self, Vec<BlockId>), OpaqueEditError> {
        let mut bags = Self {
            document: vec![],
            blocks: BTreeMap::new(),
        };
        let mut protected = Vec::new();
        for entry in entries {
            if optional
                .binary_search_by(|token| token.as_str().cmp(entry.feature_token()))
                .is_err()
            {
                return Err(OpaqueEditError::preservation());
            }
            match entry.association() {
                OpaqueAssociation::Document => bags.document.push(entry),
                OpaqueAssociation::Block(id) => {
                    let bag = bags.blocks.entry(id.as_str().to_owned()).or_default();
                    if bag.is_empty() {
                        protected.push(id.clone());
                    }
                    bag.push(entry);
                }
            }
        }
        for bag in std::iter::once(&mut bags.document).chain(bags.blocks.values_mut()) {
            bag.sort_unstable_by(|a, b| a.feature_token().cmp(b.feature_token()));
            if bag
                .windows(2)
                .any(|pair| pair[0].feature_token() == pair[1].feature_token())
            {
                return Err(OpaqueEditError::preservation());
            }
        }
        Ok((bags, protected))
    }
    pub(crate) fn document(&self) -> &[OpaqueEntry] {
        &self.document
    }
    pub(crate) fn for_block(&self, id: &BlockId) -> &[OpaqueEntry] {
        self.blocks
            .get(id.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    fn entries(&self) -> impl Iterator<Item = &OpaqueEntry> {
        self.document
            .iter()
            .chain(self.blocks.values().flat_map(|bag| bag.iter()))
    }
    pub(crate) fn valid_for(&self, view: &GuardedSnapshotView, optional: &[String]) -> bool {
        self.document.iter().all(|e|matches!(e.association(),OpaqueAssociation::Document))
            && self.blocks.iter().all(|(key,entries)|entries.iter().all(|e|
                matches!(e.association(),OpaqueAssociation::Block(id) if id.as_str()==key && view.model().lookup(id).is_ok())))
            && self.entries().all(|e|optional.binary_search_by(|token|token.as_str().cmp(e.feature_token())).is_ok())
    }
}

/// Explicit guarded carrier. Original bytes, complete canonical values
/// and declaration identities are immutable, and export uses the current
/// committed guarded model rather than a separate reducer. Keeping the
/// opaque carrier is mandatory; inspection still has no plain editable
/// extraction. No mutable underlying session is exposed.
/// Compact transitions and history/outbound handoffs are known semantic
/// metadata only, not a standalone opaque-portable export, persistence or
/// adoption route. The carrier must retain the sidecars; a host must not
/// use those handoffs as permission to discard them.
///
/// No consuming known-only snapshot or accidental plain exporter:
///
/// ```compile_fail
/// use solace_codec::opaque_extensions::OpaqueEditableSession;
/// fn lose(value: OpaqueEditableSession<'_>) { let _ = value.into_snapshot(); }
/// ```
///
/// ```compile_fail
/// use solace_codec::{opaque_extensions::OpaqueEditableSession, encode::{encode_snapshot, EncodeTarget}};
/// fn lose(value: OpaqueEditableSession<'_>) { let _ = encode_snapshot(&value.view(), EncodeTarget::v1()); }
/// ```
pub struct OpaqueEditableSession<'a> {
    original: &'a [u8],
    session: GuardedTransactionSession,
    optional: Vec<String>,
    bags: OpaqueBags,
}
impl<'a> OpaqueEditableSession<'a> {
    pub fn from_inspection(value: InspectedDocument<'a>) -> Result<Self, OpaqueEditError> {
        let (original, snapshot, optional, entries) = value.into_carrier_parts();
        let (bags, protected) = OpaqueBags::new(entries, &optional)?;
        // Dedup protected IDs before passing them to the bounded core guard.
        let session = GuardedTransactionSession::new(snapshot, protected)?;
        Ok(Self {
            original,
            session,
            optional,
            bags,
        })
    }
    pub fn source_bytes(&self) -> &'a [u8] {
        self.original
    }
    pub fn optional_features(&self) -> &[String] {
        &self.optional
    }
    pub fn opaque_entries(&self) -> impl Iterator<Item = &OpaqueEntry> {
        self.bags.entries()
    }
    pub fn view(&self) -> GuardedSnapshotView {
        self.session.view()
    }
    pub fn context(&self) -> TransactionContext {
        self.session.context()
    }
    pub fn is_retired_id(&self, id: &BlockId) -> bool {
        self.session.is_retired_id(id)
    }
    pub fn history_summary(&self) -> HistorySummary {
        self.session.history_summary()
    }
    pub fn undo_top(&self) -> Option<HistoryGroupInfo> {
        self.session.undo_top()
    }
    pub fn redo_top(&self) -> Option<HistoryGroupInfo> {
        self.session.redo_top()
    }
    pub fn history_handoffs(&self) -> &HistoryTransitionIntake {
        self.session.history_handoffs()
    }
    pub fn outbound_handoffs(&self) -> &PendingOutboundTransitions {
        self.session.outbound_handoffs()
    }
    pub fn apply(
        &mut self,
        batch: TransactionBatch,
    ) -> Result<TransactionOutcome, OpaqueEditError> {
        self.session.apply(batch).map_err(Into::into)
    }
    pub fn apply_with_selection(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, OpaqueEditError> {
        self.session
            .apply_with_selection(batch, selection)
            .map_err(Into::into)
    }
    pub fn apply_with_history(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
        intent: HistoryIntent,
    ) -> Result<SelectionTransactionOutcome, OpaqueEditError> {
        self.session
            .apply_with_history(batch, selection, intent)
            .map_err(Into::into)
    }
    pub fn end_typing_run(&mut self, context: TransactionContext) -> Result<(), OpaqueEditError> {
        self.session.end_typing_run(context).map_err(Into::into)
    }
    pub fn undo(&mut self, context: TransactionContext) -> Result<UndoOutcome, OpaqueEditError> {
        self.session.undo(context).map_err(Into::into)
    }
    pub fn redo(&mut self, context: TransactionContext) -> Result<UndoOutcome, OpaqueEditError> {
        self.session.redo(context).map_err(Into::into)
    }
    /// Export the exact guarded current view with all original opaque
    /// values, stable token and associations. No ordinary plain encoder
    /// bypass or output on failure. A legal core edit may exceed portable
    /// framing; that independently refuses export without changing state.
    pub fn encode(&self) -> Result<Vec<u8>, EncodeError> {
        self.session
            .verify_associations()
            .map_err(|_| EncodeError::OpaqueExtensionPreservationRequired)?;
        encode_opaque_view(&self.session.view(), &self.optional, &self.bags)
    }
}
