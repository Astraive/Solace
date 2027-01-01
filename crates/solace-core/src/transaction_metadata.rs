//! Bounded native opt-in transaction origin and history hints.
//!
//! This route accepts an already decoded finite PropertyRecord and a
//! separate explicit local host approval for the actual guarded owner.
//! Raw descriptive data cannot grant authority or choose an unapproved
//! history intent. Existing guarded transaction validation and native
//! history eligibility remain authoritative. TransactionMetadata is available only
//! alongside the actual Changed result of this opt-in route; it is not
//! stored in CommittedTransition, history/queues, a portable schema,
//! authentication credential, durability or synchronization receipt.
//! Ordinary transaction paths, history replay, and codec remain unchanged.
use crate::{
    block_schema::{PropertyRecord, PropertyValue},
    guarded_session::{GuardedError, GuardedTransactionSession},
    selection_mapping::{SelectionRequest, SelectionTransactionOutcome},
    transactions::{TransactionBatch, TransactionContext, TransactionOutcome},
    undo::HistoryIntent,
};

const MAX_SCANNED_FIELDS: usize = 8;
const MAX_STRING_BYTES: usize = 24;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransactionMetadataError {
    Limit,
    UnknownField,
    DuplicateField,
    MissingField,
    WrongType,
    UnsupportedVersion,
    UnknownOrigin,
    UnknownHint,
    UnapprovedHint,
    ApprovalScopeMismatch,
    Guarded(GuardedError),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    Formatting,
    Typing,
    Composition,
    Command,
}
impl Origin {
    fn admit(raw: PropertyValue) -> Result<Self, TransactionMetadataError> {
        match bounded_text(raw)?.as_str() {
            "formatting" => Ok(Self::Formatting),
            "typing" => Ok(Self::Typing),
            "composition" => Ok(Self::Composition),
            "command" => Ok(Self::Command),
            _ => Err(TransactionMetadataError::UnknownOrigin),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryHint {
    Command,
    Typing,
    Composition,
}
impl HistoryHint {
    fn admit(raw: PropertyValue) -> Result<Self, TransactionMetadataError> {
        match bounded_text(raw)?.as_str() {
            "command" => Ok(Self::Command),
            "typing" => Ok(Self::Typing),
            "composition" => Ok(Self::Composition),
            // External is not an allowed caller metadata hint.
            _ => Err(TransactionMetadataError::UnknownHint),
        }
    }
}

fn bounded_text(raw: PropertyValue) -> Result<String, TransactionMetadataError> {
    let PropertyValue::Text(text) = raw else {
        return Err(TransactionMetadataError::WrongType);
    };
    if text.len() > MAX_STRING_BYTES {
        return Err(TransactionMetadataError::Limit);
    }
    Ok(text)
}

/// Exact finite scalar description, not an authority object or a new
/// persistent schema. Version and hint are deliberately not derived from
/// the operation's effects or the origin label.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransactionMetadata {
    version: u8,
    origin: Origin,
    hint: HistoryHint,
}
impl TransactionMetadata {
    fn admit(raw: PropertyRecord) -> Result<Self, TransactionMetadataError> {
        if raw.len() > MAX_SCANNED_FIELDS {
            return Err(TransactionMetadataError::Limit);
        }
        let mut version = None;
        let mut origin = None;
        let mut hint = None;
        for (key, value) in raw {
            if key.len() > MAX_STRING_BYTES {
                return Err(TransactionMetadataError::Limit);
            }
            match key.as_str() {
                "version" => {
                    if version.is_some() {
                        return Err(TransactionMetadataError::DuplicateField);
                    }
                    let PropertyValue::Integer(version_value) = value else {
                        return Err(TransactionMetadataError::WrongType);
                    };
                    if version_value != 1 {
                        return Err(TransactionMetadataError::UnsupportedVersion);
                    }
                    version = Some(1);
                }
                "origin" => {
                    if origin.is_some() {
                        return Err(TransactionMetadataError::DuplicateField);
                    }
                    origin = Some(Origin::admit(value)?);
                }
                "historyHint" => {
                    if hint.is_some() {
                        return Err(TransactionMetadataError::DuplicateField);
                    }
                    hint = Some(HistoryHint::admit(value)?);
                }
                _ => return Err(TransactionMetadataError::UnknownField),
            }
        }
        Ok(Self {
            version: version.ok_or(TransactionMetadataError::MissingField)?,
            origin: origin.ok_or(TransactionMetadataError::MissingField)?,
            hint: hint.ok_or(TransactionMetadataError::MissingField)?,
        })
    }

    pub const fn version(self) -> u8 {
        self.version
    }

    pub const fn origin(self) -> Origin {
        self.origin
    }

    pub const fn history_hint(self) -> HistoryHint {
        self.hint
    }
}

/// Separate native host choice, not parsed from raw proposal fields.
/// An actual typing run identifier is supplied by the existing owner
/// policy and cannot be forged by tagging an operation. External changes
/// and durability/acknowledgement authority are not options here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApprovedHistory {
    Command,
    Typing { run: u64 },
    CompositionCommit,
}
impl ApprovedHistory {
    fn hint(self) -> HistoryHint {
        match self {
            Self::Command => HistoryHint::Command,
            Self::Typing { .. } => HistoryHint::Typing,
            Self::CompositionCommit => HistoryHint::Composition,
        }
    }

    fn native(self) -> HistoryIntent {
        match self {
            Self::Command => HistoryIntent::Command,
            Self::Typing { run } => HistoryIntent::Typing { run },
            Self::CompositionCommit => HistoryIntent::CompositionCommit,
        }
    }
}

/// Approval is created by the local host that already has the guarded
/// session. It binds complete current context including opaque lineage
/// and expires on a changed revision. This is a local choice, not an
/// authentication credential, permission grant or server identity. The
/// metadata route does not replace existing host authorization.
pub struct HostMetadataApproval {
    context: TransactionContext,
    history: ApprovedHistory,
}
impl HostMetadataApproval {
    pub fn for_owner(owner: &GuardedTransactionSession, history: ApprovedHistory) -> Self {
        Self {
            context: owner.context(),
            history,
        }
    }

    fn matches_owner(&self, owner: &GuardedTransactionSession) -> bool {
        let current = owner.context();
        self.context.same_lineage(&current)
            && self.context.document_id == current.document_id
            && self.context.base_revision == current.base_revision
            && self.context.schema_identity == current.schema_identity
            && self.context.validation_profile == current.validation_profile
    }
}

/// Separate descriptive receipt beside the actual native transaction outcome. On
/// NoChange the supplied metadata is discarded; native rejection returns
/// no receipt at all. No shared handoff/undo record is extended.
pub struct MetadataTransactionOutcome {
    outcome: SelectionTransactionOutcome,
    metadata: Option<TransactionMetadata>,
    selected_native_intent: Option<HistoryIntent>,
}
impl MetadataTransactionOutcome {
    pub fn outcome(&self) -> &SelectionTransactionOutcome {
        &self.outcome
    }

    pub fn metadata(&self) -> Option<TransactionMetadata> {
        self.metadata
    }

    /// The independently approved native intent supplied to actual guarded
    /// dispatch, not a promise that history coalesced into any group.
    pub fn selected_native_intent(&self) -> Option<HistoryIntent> {
        self.selected_native_intent
    }

    /// Consume this immediate receipt and return the existing actual native
    /// outcome, without changing shared transition metadata or history.
    pub fn into_outcome(self) -> SelectionTransactionOutcome {
        self.outcome
    }
}

impl GuardedTransactionSession {
    /// Apply one explicitly approved local metadata-bearing transaction via
    /// the existing guarded native path. Reject malformed metadata and
    /// mismatched current owner approval before dispatch. A valid owner
    /// approval never rebases or repairs the caller's actual batch context;
    /// the existing guarded driver checks batch authority, selections,
    /// content, protection, atomic staging, and history as before.
    /// Descriptive origin is independent of native history intent and
    /// cannot grant permissions, change authorization, or mark a rejected
    /// or unchanged proposal durable.
    pub fn apply_with_metadata(
        &mut self,
        approval: &HostMetadataApproval,
        batch: TransactionBatch,
        selection: SelectionRequest,
        raw: PropertyRecord,
    ) -> Result<MetadataTransactionOutcome, TransactionMetadataError> {
        let metadata = TransactionMetadata::admit(raw)?;
        if !approval.matches_owner(self) {
            return Err(TransactionMetadataError::ApprovalScopeMismatch);
        }
        if metadata.hint != approval.history.hint() {
            return Err(TransactionMetadataError::UnapprovedHint);
        }
        let native = approval.history.native();
        // One existing guarded native dispatch. No rewriting of the batch,
        // caller selection or native intent, no retry/rebase on refusal.
        let outcome = self
            .apply_with_history(batch, selection, native)
            .map_err(TransactionMetadataError::Guarded)?;
        let changed = matches!(outcome.transaction(), TransactionOutcome::Changed(_));
        Ok(MetadataTransactionOutcome {
            outcome,
            metadata: changed.then_some(metadata),
            selected_native_intent: changed.then_some(native),
        })
    }
}
