//! Opt-in delayed read-only mapping for a genuine held selection read view.
//!
//! The ordinary live mapper observes real staged text directly. This separate
//! route uses only the current session's already retained immutable ordinary
//! handoffs and the caller's genuine historical view: at most the two
//! endpoint-local texts are reconstructed from actual admitted byte splices.
//! The same native endpoint mapper performs affinity/grapheme adjustment.
//! Surviving reconstructed texts and final boundaries must agree exactly with
//! the current actual model. No full-model clone, extra retained map journal,
//! replayable command, history replay, or authority/selection mutation.
//!
//! Retention is the existing handoff intake's count/byte policy. Holding a
//! source read view does not pin evicted transitions. Unsupported specialized
//! transitions, lost endpoints, and ambiguous intermediate range collapse
//! explicitly require a new caller-established current selection.

use super::{
    EndpointProgress, EndpointRole, SelectionMapping, SelectionProjection, SelectionReadView,
    SelectionRequest, SpliceMap, Tentative, UnresolvedEndpoint, normalize,
};
use crate::{
    Revision,
    model::{BlockId, MAX_BLOCK_TEXT_BYTES},
    text_offsets::{OffsetUnit, TextOffset, TextOffsets},
    transactions::{
        CommittedTransition, OperationEffect, TransactionContext, TransactionError,
        TransactionSession,
    },
};

/// Local native map refusal, not a new portable error or an edit outcome.
/// Lost endpoints retain the original role(s) and the first actual committed
/// revision of the loss; no surviving pointer is promoted to a current range.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RevisionMapError {
    WrongScope,
    InvalidSource(TransactionError),
    Unrequested,
    HistoryUnavailable {
        source: Revision,
        current: Revision,
    },
    UnsupportedTransition {
        base: Revision,
        revision: Revision,
    },
    EndpointLost {
        revision: Revision,
        affected: Vec<UnresolvedEndpoint>,
    },
    AmbiguousCollapse {
        revision: Revision,
    },
    InconsistentHistory,
}

fn same_scope(a: &TransactionContext, b: &TransactionContext) -> bool {
    a.same_lineage(b)
        && a.document_id == b.document_id
        && a.schema_identity == b.schema_identity
        && a.validation_profile == b.validation_profile
}

fn unsupported(t: &CommittedTransition) -> RevisionMapError {
    RevisionMapError::UnsupportedTransition {
        base: t.base_revision(),
        revision: t.revision(),
    }
}

/// Preflight the entire actual retained chain before interpreting any
/// endpoint-local evidence. This does not advance a consumer cursor.
fn retained_chain<'a>(
    session: &'a TransactionSession,
    source: &TransactionContext,
    current: &TransactionContext,
) -> Result<Vec<&'a CommittedTransition>, RevisionMapError> {
    let unavailable = || RevisionMapError::HistoryUnavailable {
        source: source.base_revision,
        current: current.base_revision,
    };
    let entries = session.history_handoffs().entries();
    let start = entries
        .iter()
        .position(|t| t.base_revision() == source.base_revision)
        .ok_or_else(unavailable)?;
    let mut expected = source.clone();
    let mut chain = Vec::new();
    for t in entries.iter().skip(start) {
        if t.base_revision() != expected.base_revision {
            return Err(unavailable());
        }
        if !same_scope(&expected, t.context())
            || t.base_revision().checked_next() != Some(t.revision())
        {
            return Err(RevisionMapError::InconsistentHistory);
        }
        let view = t.change_set().map_err(|_| unsupported(t))?;
        view.check_continuity(&expected)
            .map_err(|_| RevisionMapError::InconsistentHistory)?;
        if t.effects().iter().any(|op| {
            matches!(
                &op.effect,
                OperationEffect::Split { .. } | OperationEffect::Join { .. }
            )
        }) {
            return Err(unsupported(t));
        }
        chain.push(t.as_ref());
        expected.base_revision = t.revision();
        if expected.base_revision == current.base_revision {
            return Ok(chain);
        }
    }
    Err(unavailable())
}

struct LocalText {
    id: BlockId,
    text: String,
}

fn keep_text(
    source: &SelectionReadView,
    texts: &mut Vec<LocalText>,
    id: &BlockId,
) -> Result<(), RevisionMapError> {
    if texts.iter().any(|row| &row.id == id) {
        return Ok(());
    }
    let text = source
        .snapshot
        .model()
        .lookup(id)
        .map_err(|_| RevisionMapError::InconsistentHistory)?
        .text()
        .ok_or(RevisionMapError::InconsistentHistory)?;
    if text.len() > MAX_BLOCK_TEXT_BYTES {
        return Err(RevisionMapError::InconsistentHistory);
    }
    texts.push(LocalText {
        id: id.clone(),
        text: text.to_owned(),
    });
    Ok(())
}

/// Recover only the resulting exact endpoint-local text from an already
/// committed ordinary splice. Never execute the caller's original batch,
/// build a document candidate, project marks, or infer a structural edit.
fn observe_local_splice(
    tentative: &mut Tentative,
    texts: &mut [LocalText],
    operation_index: usize,
    effect: &OperationEffect,
) -> Result<(), RevisionMapError> {
    let OperationEffect::TextSplice {
        id,
        start_byte,
        end_byte,
        inserted_text,
    } = effect
    else {
        return Err(RevisionMapError::InconsistentHistory);
    };
    if !tentative.touches(id) {
        return Ok(());
    }
    let bad = || RevisionMapError::InconsistentHistory;
    let row = texts.iter_mut().find(|row| &row.id == id).ok_or_else(bad)?;
    let old_len = u32::try_from(row.text.len()).map_err(|_| bad())?;
    let (start, end) = {
        let old = TextOffsets::try_new(&row.text).map_err(|_| bad())?;
        (
            old.resolve(TextOffset::new(OffsetUnit::Utf8Byte, *start_byte))
                .map_err(|_| bad())?
                .utf8_byte(),
            old.resolve(TextOffset::new(OffsetUnit::Utf8Byte, *end_byte))
                .map_err(|_| bad())?
                .utf8_byte(),
        )
    };
    let removed = end.checked_sub(start).ok_or_else(bad)?;
    let inserted = u32::try_from(inserted_text.len()).map_err(|_| bad())?;
    let new_len = old_len
        .checked_sub(removed)
        .and_then(|len| len.checked_add(inserted))
        .ok_or_else(bad)?;
    let new_len = usize::try_from(new_len).map_err(|_| bad())?;
    if new_len > MAX_BLOCK_TEXT_BYTES {
        return Err(bad());
    }
    let start_index = usize::try_from(start).map_err(|_| bad())?;
    let end_index = usize::try_from(end).map_err(|_| bad())?;
    let mut next = String::with_capacity(new_len);
    next.push_str(row.text.get(..start_index).ok_or_else(bad)?);
    next.push_str(inserted_text);
    next.push_str(row.text.get(end_index..).ok_or_else(bad)?);
    if next.len() != new_len {
        return Err(bad());
    }
    {
        let table = TextOffsets::try_new(&next).map_err(|_| bad())?;
        let splice = SpliceMap {
            start,
            end,
            inserted,
            old_len,
            operation_index,
        };
        tentative
            .for_each(|endpoint| endpoint.text_splice(id, &table, splice))
            .map_err(|_| bad())?;
    }
    row.text = next;
    Ok(())
}

fn lost(tentative: &Tentative) -> Vec<UnresolvedEndpoint> {
    let mut affected = Vec::new();
    let mut collect = |role, endpoint: &EndpointProgress| {
        if let EndpointProgress::Unresolved(reason) = endpoint {
            affected.push(UnresolvedEndpoint {
                role,
                reason: *reason,
            });
        }
    };
    match tentative {
        Tentative::Unrequested => {}
        Tentative::Caret(caret) => collect(EndpointRole::Caret, caret),
        Tentative::Range { anchor, focus } => {
            collect(EndpointRole::Anchor, anchor);
            collect(EndpointRole::Focus, focus);
        }
    }
    affected
}

impl TransactionSession {
    /// Resolve an explicitly supplied independent caret or range from an
    /// actual historical view of this precise lineage to its current view.
    /// Successful mapping is a current read result only, not authority to
    /// rebase or submit a stale batch. Consecutive ordinary effects are
    /// observed in their admitted order, with cumulative adjustment evidence.
    ///
    /// The caller owns the held view. A lost or unsupported map needs a
    /// fresh caller selection, never a guessed neighboring position. A valid
    /// same-revision caller read retains its original roles unchanged.
    pub fn map_selection_from(
        &self,
        source: &SelectionReadView,
        request: SelectionRequest,
    ) -> Result<SelectionProjection, RevisionMapError> {
        let current = self.context();
        if !same_scope(source.context(), &current) {
            return Err(RevisionMapError::WrongScope);
        }
        let initial = source
            .resolve(request)
            .map_err(RevisionMapError::InvalidSource)?;
        if matches!(initial.mapping(), SelectionMapping::Unrequested) {
            return Err(RevisionMapError::Unrequested);
        }
        if source.context().base_revision == current.base_revision {
            return Ok(initial);
        }
        let chain = retained_chain(self, source.context(), &current)?;
        let mut texts = Vec::new();
        let mut tentative = match initial.mapping() {
            SelectionMapping::MappedCaret(caret) => {
                keep_text(source, &mut texts, caret.block_id())?;
                Tentative::Caret(EndpointProgress::Valid(caret.clone()))
            }
            SelectionMapping::MappedRange(range) => {
                keep_text(source, &mut texts, range.anchor().block_id())?;
                keep_text(source, &mut texts, range.focus().block_id())?;
                Tentative::Range {
                    anchor: EndpointProgress::Valid(range.anchor().clone()),
                    focus: EndpointProgress::Valid(range.focus().clone()),
                }
            }
            _ => return Err(RevisionMapError::InconsistentHistory),
        };

        for t in chain {
            for op in t.effects() {
                match &op.effect {
                    OperationEffect::TextSplice { .. } => {
                        observe_local_splice(
                            &mut tentative,
                            &mut texts,
                            op.operation_index,
                            &op.effect,
                        )?;
                    }
                    OperationEffect::Delete { removed, .. } => {
                        tentative
                            .for_each(|endpoint| {
                                endpoint.delete(removed);
                                Ok(())
                            })
                            .map_err(|_| RevisionMapError::InconsistentHistory)?;
                    }
                    OperationEffect::Insert { .. }
                    | OperationEffect::Move { .. }
                    | OperationEffect::Mark { .. }
                    | OperationEffect::Properties { .. } => {}
                    OperationEffect::Split { .. } | OperationEffect::Join { .. } => {
                        return Err(unsupported(t));
                    }
                }
            }
            let affected = lost(&tentative);
            if !affected.is_empty() {
                return Err(RevisionMapError::EndpointLost {
                    revision: t.revision(),
                    affected,
                });
            }
            // The ordinary interactive mapper may collapse to a caret. An
            // independent historical range cannot silently drop either role
            // and continue to future revisions as a different selection.
            if let Tentative::Range {
                anchor: EndpointProgress::Valid(anchor),
                focus: EndpointProgress::Valid(focus),
            } = &tentative
                && anchor.block_id() == focus.block_id()
                && anchor.byte_offset() == focus.byte_offset()
            {
                return Err(RevisionMapError::AmbiguousCollapse {
                    revision: t.revision(),
                });
            }
        }

        let snapshot = self.snapshot();
        let model = snapshot.model();
        // Current authoritative text and boundary validation are mandatory,
        // not a clamp or authorization of the reconstructed local scratch.
        for row in &texts {
            let actual = model
                .lookup(&row.id)
                .map_err(|_| RevisionMapError::InconsistentHistory)?
                .text()
                .ok_or(RevisionMapError::InconsistentHistory)?;
            if actual != row.text {
                return Err(RevisionMapError::InconsistentHistory);
            }
        }
        let valid = |endpoint: EndpointProgress| match endpoint
            .finish(model)
            .map_err(|_| RevisionMapError::InconsistentHistory)?
        {
            EndpointProgress::Valid(endpoint) => Ok(endpoint),
            EndpointProgress::Unresolved(_) => Err(RevisionMapError::InconsistentHistory),
        };
        let mapping = match tentative {
            Tentative::Caret(caret) => SelectionMapping::MappedCaret(valid(caret)?),
            Tentative::Range { anchor, focus } => {
                normalize(model, valid(anchor)?, valid(focus)?, true)
                    .map_err(|_| RevisionMapError::InconsistentHistory)?
            }
            Tentative::Unrequested => return Err(RevisionMapError::InconsistentHistory),
        };
        Ok(SelectionProjection {
            context: current,
            mapping,
        })
    }
}
