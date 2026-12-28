//! Bounded CORE-003 diagnostics for typed Rust transaction admission.
//! See docs/architecture/contracts/validation-contract.md. Compatibility
//! refusals without an approved public reason remain explicit local enum
//! variants; the future diagnostic wire mapping must review them separately.

use crate::{
    block_deletion::DeletionError,
    block_insertion::InsertionError,
    block_join::JoinError,
    block_moves::MoveError,
    block_schema::{CORE_VALIDATION_PROFILE, SchemaError},
    block_split::SplitError,
    block_store::{LookupError, StoreError},
    mark_edits::MarkEditError,
    model::{MAX_BLOCK_TEXT_BYTES, MAX_DOCUMENT_TEXT_BYTES, ModelError},
    property_edits::PropertyEditError,
    text_edits::TextEditError,
    text_offsets::OffsetError,
    transaction_input::BatchInputError,
    tree_validation::{MAX_BLOCK_COUNT, MAX_TREE_DEPTH},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidationDiagnostic {
    class: &'static str,
    reason: &'static str,
    operation_index: Option<usize>,
    limit: Option<(&'static str, usize)>,
}
impl ValidationDiagnostic {
    pub const fn class(self) -> &'static str {
        self.class
    }
    pub const fn reason(self) -> &'static str {
        self.reason
    }
    pub const fn profile(self) -> &'static str {
        CORE_VALIDATION_PROFILE
    }
    pub const fn operation_index(self) -> Option<usize> {
        self.operation_index
    }
    pub const fn limit(self) -> Option<(&'static str, usize)> {
        self.limit
    }
}

/// Known model incompatibility, not an unknown schema or guessed public
/// diagnostic wire code. These specific local reasons require the later
/// CORE-030 diagnostic mapping review before binding exposure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompatibilityReason {
    SplitSiblingType,
    JoinSameBlock,
    JoinInvalidSurvivor,
    JoinIncompatibleType,
    JoinIncompatibleProperties,
    JoinDifferentParent,
    JoinNonAdjacent,
}

/// Unexpected core consistency/exhaustion failures are not fabricated
/// user validation classes. No partial commit accompanies these faults.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InternalFault {
    InconsistentStage,
    ComputedFormatting,
    RevisionExhausted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransactionError {
    Rejected(ValidationDiagnostic),
    Compatibility {
        operation_index: usize,
        reason: CompatibilityReason,
    },
    Internal {
        operation_index: Option<usize>,
        fault: InternalFault,
    },
}

#[derive(Clone, Copy)]
pub(crate) enum StageFailure {
    Validation {
        class: &'static str,
        reason: &'static str,
        limit: Option<(&'static str, usize)>,
    },
    Compatibility(CompatibilityReason),
    Internal(InternalFault),
}
impl StageFailure {
    pub(crate) const fn validation(class: &'static str, reason: &'static str) -> Self {
        Self::Validation {
            class,
            reason,
            limit: None,
        }
    }
    pub(crate) const fn quota(id: &'static str, maximum: usize) -> Self {
        Self::Validation {
            class: "quota-rejected",
            reason: "limit-exceeded",
            limit: Some((id, maximum)),
        }
    }
    pub(crate) const fn target(reason: &'static str) -> Self {
        Self::validation("invalid-target", reason)
    }
    const fn range(reason: &'static str) -> Self {
        Self::validation("invalid-range", reason)
    }
    pub(crate) const fn inconsistent() -> Self {
        Self::Internal(InternalFault::InconsistentStage)
    }
    pub(crate) fn at(self, index: usize) -> TransactionError {
        match self {
            Self::Validation {
                class,
                reason,
                limit,
            } => TransactionError::Rejected(ValidationDiagnostic {
                class,
                reason,
                operation_index: Some(index),
                limit,
            }),
            Self::Compatibility(reason) => TransactionError::Compatibility {
                operation_index: index,
                reason,
            },
            Self::Internal(fault) => TransactionError::Internal {
                operation_index: Some(index),
                fault,
            },
        }
    }
}
pub(crate) fn envelope(class: &'static str, reason: &'static str) -> TransactionError {
    TransactionError::Rejected(ValidationDiagnostic {
        class,
        reason,
        operation_index: None,
        limit: None,
    })
}
impl From<BatchInputError> for TransactionError {
    fn from(error: BatchInputError) -> Self {
        Self::Rejected(ValidationDiagnostic {
            class: error.class(),
            reason: error.reason(),
            operation_index: error.operation_index(),
            limit: error.limit(),
        })
    }
}
impl From<SchemaError> for StageFailure {
    fn from(error: SchemaError) -> Self {
        Self::Validation {
            class: error.class(),
            reason: error.reason(),
            limit: error.limit().map(|(limit, max)| (limit.id(), max)),
        }
    }
}
impl From<LookupError> for StageFailure {
    fn from(error: LookupError) -> Self {
        match error {
            LookupError::UnknownBlock => Self::target("missing-block"),
            LookupError::DetachedBlock | LookupError::InconsistentIndex => Self::inconsistent(),
        }
    }
}
impl From<StoreError> for StageFailure {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::DuplicateBlockId => Self::target("duplicate-block-id"),
            StoreError::Lookup(error) => error.into(),
            StoreError::NonGroupParent | StoreError::NonEmptyChildren => {
                Self::target("invalid-parent")
            }
            StoreError::InvalidChildIndex => Self::range("invalid-index"),
            StoreError::AlreadyAttached | StoreError::InconsistentIndex => Self::inconsistent(),
        }
    }
}
impl From<ModelError> for StageFailure {
    fn from(error: ModelError) -> Self {
        match error {
            ModelError::EmptyIdentifier | ModelError::IdentifierTooLong => {
                Self::validation("malformed-data", "invalid-field-shape")
            }
            ModelError::InvalidHeadingLevel => {
                Self::validation("schema-mismatch", "invalid-property")
            }
            ModelError::DuplicateBlockId => Self::target("duplicate-block-id"),
            ModelError::MissingBlock => Self::target("missing-block"),
            ModelError::InvalidParent | ModelError::UnreachableBlock => {
                Self::target("invalid-parent")
            }
            ModelError::Cycle => Self::target("cycle"),
            ModelError::TreeDepthExceeded => Self::quota("tree-depth", MAX_TREE_DEPTH),
            ModelError::BlockCountExceeded => Self::quota("block-count", MAX_BLOCK_COUNT),
            ModelError::BlockTextBytesExceeded => {
                Self::quota("block-text-bytes", MAX_BLOCK_TEXT_BYTES)
            }
            ModelError::DocumentTextBytesExceeded => {
                Self::quota("document-text-bytes", MAX_DOCUMENT_TEXT_BYTES)
            }
        }
    }
}
impl From<OffsetError> for StageFailure {
    fn from(error: OffsetError) -> Self {
        match error {
            OffsetError::BlockTextBytesExceeded => Self::from(ModelError::BlockTextBytesExceeded),
            OffsetError::OffsetOutsideText => Self::range("offset-outside-text"),
            OffsetError::OffsetOverflow => Self::range("offset-overflow"),
            OffsetError::NotScalarBoundary => Self::range("not-scalar-boundary"),
            OffsetError::NotGraphemeBoundary => Self::range("not-grapheme-boundary"),
            OffsetError::ConflictingAffinity => Self::range("conflicting-affinity"),
        }
    }
}
impl From<TextEditError> for StageFailure {
    fn from(error: TextEditError) -> Self {
        match error {
            TextEditError::NonTextTarget => Self::target("non-text-target"),
            TextEditError::ReversedRange => Self::range("invalid-interval"),
            TextEditError::Offset(error) => error.into(),
            TextEditError::BlockTextBytesExceeded => Self::from(ModelError::BlockTextBytesExceeded),
            TextEditError::ComputedOffsetInvalid | TextEditError::Formatting(_) => {
                Self::Internal(InternalFault::ComputedFormatting)
            }
        }
    }
}
impl From<MarkEditError> for StageFailure {
    fn from(error: MarkEditError) -> Self {
        match error {
            MarkEditError::UnknownMark => Self::validation("schema-mismatch", "unknown-mark"),
            MarkEditError::EmptyRange | MarkEditError::ReversedRange => {
                Self::range("invalid-interval")
            }
            MarkEditError::Offset(error) => error.into(),
            MarkEditError::Formatting(_) => Self::Internal(InternalFault::ComputedFormatting),
        }
    }
}
impl From<InsertionError> for StageFailure {
    fn from(error: InsertionError) -> Self {
        match error {
            InsertionError::Store(error) => error.into(),
            InsertionError::Model(error) => error.into(),
            InsertionError::Schema(error) => error.into(),
        }
    }
}
impl From<DeletionError> for StageFailure {
    fn from(error: DeletionError) -> Self {
        match error {
            DeletionError::RootSentinel => Self::target("root-misuse"),
            DeletionError::DeletedBlock => Self::target("deleted-block"),
            DeletionError::Store(error) => error.into(),
            DeletionError::Schema(error) => error.into(),
            DeletionError::CounterInconsistent => Self::inconsistent(),
        }
    }
}
impl From<MoveError> for StageFailure {
    fn from(error: MoveError) -> Self {
        match error {
            MoveError::RootTarget => Self::target("root-misuse"),
            MoveError::DeletedBlock => Self::target("deleted-block"),
            MoveError::Store(error) => error.into(),
            MoveError::Model(error) => error.into(),
            MoveError::Schema(error) => error.into(),
        }
    }
}
impl From<SplitError> for StageFailure {
    fn from(error: SplitError) -> Self {
        match error {
            SplitError::Store(error) => error.into(),
            SplitError::Model(error) => error.into(),
            SplitError::Schema(error) => error.into(),
            SplitError::NonTextTarget => Self::target("non-text-target"),
            SplitError::DeletedBlock => Self::target("deleted-block"),
            SplitError::IncompatibleSiblingType => {
                Self::Compatibility(CompatibilityReason::SplitSiblingType)
            }
            SplitError::Offset(error) => error.into(),
            SplitError::ComputedOffsetInvalid | SplitError::Formatting(_) => {
                Self::Internal(InternalFault::ComputedFormatting)
            }
        }
    }
}
impl From<JoinError> for StageFailure {
    fn from(error: JoinError) -> Self {
        match error {
            JoinError::Store(error) => error.into(),
            JoinError::Schema(error) => error.into(),
            JoinError::Model(error) => error.into(),
            JoinError::Text(error) => error.into(),
            JoinError::DeletedBlock => Self::target("deleted-block"),
            JoinError::NonTextTarget => Self::target("non-text-target"),
            JoinError::SameBlock => Self::Compatibility(CompatibilityReason::JoinSameBlock),
            JoinError::InvalidSurvivor => {
                Self::Compatibility(CompatibilityReason::JoinInvalidSurvivor)
            }
            JoinError::IncompatibleType => {
                Self::Compatibility(CompatibilityReason::JoinIncompatibleType)
            }
            JoinError::IncompatibleProperties => {
                Self::Compatibility(CompatibilityReason::JoinIncompatibleProperties)
            }
            JoinError::DifferentParent => {
                Self::Compatibility(CompatibilityReason::JoinDifferentParent)
            }
            JoinError::NonAdjacent => Self::Compatibility(CompatibilityReason::JoinNonAdjacent),
            JoinError::CounterInconsistent => Self::inconsistent(),
        }
    }
}
impl From<PropertyEditError> for StageFailure {
    fn from(error: PropertyEditError) -> Self {
        match error {
            PropertyEditError::Lookup(error) => error.into(),
            PropertyEditError::Schema(error) => error.into(),
            PropertyEditError::Model(error) => error.into(),
        }
    }
}
