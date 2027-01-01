//! Explicit bounded ordinary local history authority. No model copy,
//! replay data, inferred delta, or second authority operation is emitted.
use crate::{
    bridge_patches::encode_history,
    dispatch::{DispatchError, decode_history_request, write_control},
    handles::DispatchHandleError,
};
use solace_core::{
    projection_budget::{ProjectedTransactionError, ProjectedTransactionSession},
    public_errors::PublicError,
    selection_mapping::SelectionTransactionOutcome,
    transactions::{TransactionContext, TransactionOutcome},
    undo::{HistoryBarrier, HistoryDirection, HistoryGroupInfo, HistorySummary, UndoOutcome},
};

#[derive(Clone, Copy)]
pub(crate) enum HistoryAction {
    Read,
    Undo,
    Redo,
    Boundary,
}
pub(crate) enum HistoryResult {
    Read(TransactionContext),
    Boundary(TransactionContext),
    Empty {
        context: TransactionContext,
        direction: HistoryDirection,
        barrier: Option<HistoryBarrier>,
    },
    Restored {
        outcome: SelectionTransactionOutcome,
        direction: HistoryDirection,
    },
}
pub(crate) struct HistoryReceipt {
    pub result: HistoryResult,
    pub summary: HistorySummary,
    pub undo_top: Option<HistoryGroupInfo>,
    pub redo_top: Option<HistoryGroupInfo>,
}
fn error(error: ProjectedTransactionError) -> DispatchError {
    match error {
        ProjectedTransactionError::Core(error) => DispatchError::Core(PublicError::from(error)),
        ProjectedTransactionError::Projection(error) => DispatchError::Projection(error),
    }
}
pub(crate) fn execute(
    session: &mut ProjectedTransactionSession,
    asserted: TransactionContext,
    stamp: u64,
    bytes: &[u8],
) -> Result<HistoryReceipt, DispatchError> {
    let (context, action) = decode_history_request(bytes, asserted, stamp, session)?;
    let result = match action {
        HistoryAction::Read => HistoryResult::Read(context),
        HistoryAction::Boundary => {
            // Clone the owned context before the grouping mutation.
            session.end_typing_run(context.clone()).map_err(error)?;
            HistoryResult::Boundary(context)
        }
        HistoryAction::Undo | HistoryAction::Redo => {
            let (direction, outcome) = match action {
                HistoryAction::Undo => (HistoryDirection::Undo, session.undo(context)),
                HistoryAction::Redo => (HistoryDirection::Redo, session.redo(context)),
                _ => unreachable!("matched replay action"),
            };
            match outcome.map_err(error)? {
                UndoOutcome::Restored(outcome) => HistoryResult::Restored { outcome, direction },
                UndoOutcome::EmptyHistory { context, barrier } => HistoryResult::Empty {
                    context,
                    direction,
                    barrier,
                },
            }
        }
    };
    // Only immutable bounded scalars from the same actual owner, no
    // allocation or reapplication after a committed replay.
    Ok(HistoryReceipt {
        result,
        summary: session.history_summary(),
        undo_top: session.undo_top(),
        redo_top: session.redo_top(),
    })
}
pub(crate) fn encode(
    receipt: HistoryReceipt,
    stamp: u64,
    control: Vec<u8>,
    mut fallback: Vec<u8>,
    maximum: usize,
) -> Result<Vec<u8>, DispatchHandleError> {
    if let Ok(bytes) = encode_history(&receipt, stamp, control, maximum) {
        return Ok(bytes);
    }
    match receipt.result {
        HistoryResult::Read(_) | HistoryResult::Empty { .. } => {
            Err(DispatchHandleError::NotCommitted)
        }
        // Grouping can have changed at the same revision.
        HistoryResult::Boundary(_) => Err(DispatchHandleError::OutcomeUncertain),
        HistoryResult::Restored { outcome, direction } => {
            let TransactionOutcome::Changed(transition) = outcome.transaction() else {
                return Err(DispatchHandleError::OutcomeUncertain);
            };
            if transition.base_revision().checked_next() != Some(transition.revision())
                || transition
                    .history_replay()
                    .is_none_or(|effect| effect.direction() != direction)
            {
                return Err(DispatchHandleError::OutcomeUncertain);
            }
            write_control(
                &mut fallback,
                1,
                stamp,
                transition.context(),
                transition.revision(),
            )
            .ok_or(DispatchHandleError::OutcomeUncertain)?;
            fallback[..4].copy_from_slice(b"SHR1");
            fallback[5] = match direction {
                HistoryDirection::Undo => 6,
                HistoryDirection::Redo => 7,
            };
            // No summary, selection or invented ordinary compact record.
            Ok(fallback)
        }
    }
}
