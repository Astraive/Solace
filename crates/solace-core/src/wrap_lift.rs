//! Explicit one-level transforms of a contiguous sibling range.
//!
//! The current native owner checks the declared context, then plans a bounded
//! sequence of ordinary typed operations against its immutable current model.
//! The owner alone stages and commits that single command, including actual
//! schema admission, identity retirement, selection mapping and local history.
//! No selected block is recreated, no wrapper ID is generated, and no
//! intermediate tree or independent authority is exposed.
use crate::{
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_store::{LookupError, Parent},
    content_constraints::{ConstrainedTransactionSession, ConstraintSessionError, Diagnostic},
    model::{Block, BlockId, BlockType, DocumentSnapshot},
    selection_mapping::{SelectionRequest, SelectionTransactionOutcome},
    transaction_input::BatchInputLimit,
    transactions::{
        Operation, TransactionBatch, TransactionContext, TransactionError, TransactionSession,
    },
};

/// Exact immediate child identities in actual parent order, starting at the
/// declared index. A caller does not supply a prepared tree or authority.
pub struct SiblingRange {
    pub parent: Parent,
    pub start: usize,
    pub ids: Vec<BlockId>,
}

/// Finite local planning refusals or the actual checked owner diagnostic.
/// No caller payload or new native/wire error class is manufactured.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WrapLiftError {
    EmptyRange,
    OperationLimit,
    UnknownParent,
    NonGroupParent,
    RangeMismatch,
    InvalidWrapper,
    RootCannotLift,
    InteriorRange,
    InconsistentPlacement,
    Core(TransactionError),
    Constraint(Diagnostic),
}

impl From<TransactionError> for WrapLiftError {
    fn from(error: TransactionError) -> Self {
        Self::Core(error)
    }
}
impl From<ConstraintSessionError> for WrapLiftError {
    fn from(error: ConstraintSessionError) -> Self {
        match error {
            ConstraintSessionError::Core(error) => Self::Core(error),
            ConstraintSessionError::Constraint(diagnostic) => Self::Constraint(diagnostic),
        }
    }
}

fn check_count(selected: usize, extra: usize) -> Result<usize, WrapLiftError> {
    if selected == 0 {
        return Err(WrapLiftError::EmptyRange);
    }
    selected
        .checked_add(extra)
        .filter(|&n| n <= BatchInputLimit::Operations.maximum())
        .ok_or(WrapLiftError::OperationLimit)
}

fn group_children<'a>(
    model: &'a DocumentSnapshot,
    parent: &Parent,
) -> Result<&'a [BlockId], WrapLiftError> {
    match parent {
        Parent::Root => Ok(model.root_child_ids()),
        Parent::Block(id) => {
            let row = model.lookup(id).map_err(|error| match error {
                LookupError::UnknownBlock | LookupError::DetachedBlock => {
                    WrapLiftError::UnknownParent
                }
                LookupError::InconsistentIndex => WrapLiftError::InconsistentPlacement,
            })?;
            if row.block_type() != BlockType::Group {
                return Err(WrapLiftError::NonGroupParent);
            }
            Ok(row.child_ids())
        }
    }
}

fn checked_range(
    model: &DocumentSnapshot,
    range: &SiblingRange,
) -> Result<(usize, usize), WrapLiftError> {
    let children = group_children(model, &range.parent)?;
    let end = range
        .start
        .checked_add(range.ids.len())
        .ok_or(WrapLiftError::RangeMismatch)?;
    if children.get(range.start..end) != Some(range.ids.as_slice()) {
        return Err(WrapLiftError::RangeMismatch);
    }
    Ok((end, children.len()))
}

fn wrap_operations(
    model: &DocumentSnapshot,
    range: SiblingRange,
    wrapper: Block,
) -> Result<Vec<Operation>, WrapLiftError> {
    let count = check_count(range.ids.len(), 1)?;
    checked_range(model, &range)?;
    if wrapper.block_type() != BlockType::Group || !wrapper.child_ids().is_empty() {
        return Err(WrapLiftError::InvalidWrapper);
    }
    let destination = Parent::Block(wrapper.id().clone());
    let mut operations = Vec::with_capacity(count);
    // Existing staged insertion admits or refuses the caller's exact new ID.
    // It never reserves, recycles or fabricates a wrapper identity here.
    operations.push(Operation::Insert {
        parent: range.parent,
        index: range.start,
        block: wrapper,
    });
    for (index, id) in range.ids.into_iter().enumerate() {
        operations.push(Operation::Move {
            target: MoveTarget::Block(id),
            parent: destination.clone(),
            index,
        });
    }
    Ok(operations)
}

fn lift_operations(
    model: &DocumentSnapshot,
    range: SiblingRange,
) -> Result<Vec<Operation>, WrapLiftError> {
    check_count(range.ids.len(), 0)?;
    let Parent::Block(wrapper) = &range.parent else {
        return Err(WrapLiftError::RootCannotLift);
    };
    let (end, child_count) = checked_range(model, &range)?;
    let full = range.ids.len() == child_count;
    let prefix = range.start == 0;
    let suffix = end == child_count;
    // A strict middle cannot preserve the original depth-first ordering
    // while retaining the same unsplit wrapper without another identity.
    // This one-level transform does not create an extra wrapper or relocate
    // unrelated siblings. Such a request is explicitly ineligible.
    if !prefix && !suffix {
        return Err(WrapLiftError::InteriorRange);
    }
    let count = check_count(range.ids.len(), usize::from(full))?;
    // This is the wrapper's literal current attachment, not a guessed or
    // caller-selected ancestor. The exact admitted parent list is bounded by
    // the existing document-model limits; no full document scan is needed.
    let outer = model
        .parent_of(wrapper)
        .map_err(|_| WrapLiftError::InconsistentPlacement)?;
    let wrapper_index = group_children(model, outer)
        .map_err(|_| WrapLiftError::InconsistentPlacement)?
        .iter()
        .position(|id| id == wrapper)
        .ok_or(WrapLiftError::InconsistentPlacement)?;
    let first = wrapper_index
        .checked_add(usize::from(!prefix))
        .ok_or(WrapLiftError::InconsistentPlacement)?;
    // A prefix or full range is inserted immediately before the wrapper;
    // a proper suffix is inserted immediately after it. The source is a
    // different parent, so each prior move extends the destination by one.
    let mut operations = Vec::with_capacity(count);
    for (offset, id) in range.ids.into_iter().enumerate() {
        let index = first
            .checked_add(offset)
            .ok_or(WrapLiftError::InconsistentPlacement)?;
        operations.push(Operation::Move {
            target: MoveTarget::Block(id),
            parent: outer.clone(),
            index,
        });
    }
    if full {
        // Only the now-empty wrapper is deleted, after every selected child
        // has moved successfully in the same provisional transaction. A
        // proper prefix/suffix never deletes or recreates the wrapper.
        operations.push(Operation::Delete {
            target: DeletionTarget::Block(wrapper.clone()),
        });
    }
    Ok(operations)
}

impl TransactionSession {
    /// Wrap exact siblings within a caller-supplied new empty group.
    pub fn wrap_range(
        &mut self,
        context: TransactionContext,
        range: SiblingRange,
        wrapper: Block,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, WrapLiftError> {
        self.check_context(&context)?;
        let operations = wrap_operations(self.snapshot().model(), range, wrapper)?;
        self.apply_with_selection(
            TransactionBatch {
                context,
                operations,
            },
            selection,
        )
        .map_err(WrapLiftError::from)
    }

    /// Lift a full, proper prefix or proper suffix sibling range one level.
    /// Root and strict interior partial ranges do not qualify.
    pub fn lift_range(
        &mut self,
        context: TransactionContext,
        range: SiblingRange,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, WrapLiftError> {
        self.check_context(&context)?;
        let operations = lift_operations(self.snapshot().model(), range)?;
        self.apply_with_selection(
            TransactionBatch {
                context,
                operations,
            },
            selection,
        )
        .map_err(WrapLiftError::from)
    }
}

impl ConstrainedTransactionSession {
    /// Same exact transform through the actual retained constrained owner,
    /// including its optional native final compiled policy. It is never
    /// rebound to the ordinary schema or exposed as a raw inner session.
    pub fn wrap_range(
        &mut self,
        context: TransactionContext,
        range: SiblingRange,
        wrapper: Block,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, WrapLiftError> {
        self.check_context(&context)?;
        let operations = wrap_operations(self.view().model(), range, wrapper)?;
        self.apply_with_selection(
            TransactionBatch {
                context,
                operations,
            },
            selection,
        )
        .map_err(WrapLiftError::from)
    }

    /// One exact ancestor level, preserving all selected identities and using
    /// the same real constrained transaction and native final admission.
    pub fn lift_range(
        &mut self,
        context: TransactionContext,
        range: SiblingRange,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, WrapLiftError> {
        self.check_context(&context)?;
        let operations = lift_operations(self.view().model(), range)?;
        self.apply_with_selection(
            TransactionBatch {
                context,
                operations,
            },
            selection,
        )
        .map_err(WrapLiftError::from)
    }
}
