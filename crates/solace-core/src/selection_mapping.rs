//! Context-bound logical selection mapping on actual accepted transaction
//! stages. No host geometry, DOM indexes, global cursor, speculative edit,
//! delayed replay of metadata-only handoffs or specialized identity guesses.

use crate::{
    block_insertion::StructuralStage,
    block_schema::SchemaBoundSnapshot,
    block_store::{LookupError, Parent},
    model::{BlockId, DocumentSnapshot},
    text_offsets::{
        Affinity, Boundary, LogicalDirection, OffsetError, OffsetUnit, TextOffset, TextOffsets,
    },
    transaction_error::{InternalFault, TransactionError, envelope},
    transactions::{OperationEffect, TransactionContext, TransactionOutcome, TransactionSession},
    tree_validation::MAX_TREE_DEPTH,
};
use std::{cmp::Ordering, sync::Arc};

#[path = "revision_maps.rs"]
pub mod revision_maps;

/// Caller-supplied endpoint against one explicit actual context. Typed
/// logical offsets are validated by CORE-011; this value is not admitted.
pub struct AnchorRequest {
    context: TransactionContext,
    block_id: BlockId,
    offset: TextOffset,
    affinity: Affinity,
}

impl AnchorRequest {
    pub fn new(
        context: TransactionContext,
        block_id: BlockId,
        offset: TextOffset,
        affinity: Affinity,
    ) -> Self {
        Self {
            context,
            block_id,
            offset,
            affinity,
        }
    }
}

/// One caller selection. Unrequested is not a guessed caret or another
/// observer's selection. A range retains original anchor and focus roles.
pub enum SelectionRequest {
    Unrequested,
    Caret(AnchorRequest),
    Range {
        anchor: AnchorRequest,
        focus: AnchorRequest,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EndpointRole {
    Caret,
    Anchor,
    Focus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnresolvedReason {
    DeletedBlock,
    DeletedAncestor,
    SpecializedMappingUnavailable,
    /// A captured history endpoint could not be revalidated in its
    /// corresponding restored semantic state. Never synthesize a fallback.
    HistoryRestoreUnavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnresolvedEndpoint {
    pub role: EndpointRole,
    pub reason: UnresolvedReason,
}

/// A resolved endpoint in the projection's exact context. Adjusted reports
/// any EGC adjustment along the accepted staged sequence; the last mechanical
/// byte is the candidate immediately before the last text-boundary check.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MappedEndpoint {
    block_id: BlockId,
    boundary: Boundary,
    affinity: Affinity,
    adjusted: bool,
    last_mechanical_byte: u32,
}

impl MappedEndpoint {
    pub fn block_id(&self) -> &BlockId {
        &self.block_id
    }
    pub fn byte_offset(&self) -> u32 {
        self.boundary.utf8_byte()
    }
    pub fn boundary(&self) -> Boundary {
        self.boundary
    }
    pub fn affinity(&self) -> Affinity {
        self.affinity
    }
    pub fn adjusted(&self) -> bool {
        self.adjusted
    }
    pub fn last_mechanical_byte(&self) -> u32 {
        self.last_mechanical_byte
    }

    fn request(&self, context: &TransactionContext) -> AnchorRequest {
        AnchorRequest::new(
            context.clone(),
            self.block_id.clone(),
            TextOffset::new(OffsetUnit::Utf8Byte, i64::from(self.byte_offset())),
            self.affinity,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MappedRange {
    anchor: MappedEndpoint,
    focus: MappedEndpoint,
    direction: LogicalDirection,
}

impl MappedRange {
    pub fn anchor(&self) -> &MappedEndpoint {
        &self.anchor
    }
    pub fn focus(&self) -> &MappedEndpoint {
        &self.focus
    }
    pub fn direction(&self) -> LogicalDirection {
        self.direction
    }
    pub fn normalized_start(&self) -> &MappedEndpoint {
        if self.direction == LogicalDirection::Backward {
            &self.focus
        } else {
            &self.anchor
        }
    }
    pub fn normalized_end(&self) -> &MappedEndpoint {
        if self.direction == LogicalDirection::Backward {
            &self.anchor
        } else {
            &self.focus
        }
    }
}

/// An invalidated entire selection, not a fallback selection. Surviving
/// endpoint evidence remains explicitly scoped to its original role and
/// cannot be turned into a normalized range or caret by this mapper.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnresolvedSelection {
    affected: Vec<UnresolvedEndpoint>,
    surviving: Option<(EndpointRole, MappedEndpoint)>,
}
impl UnresolvedSelection {
    pub fn affected(&self) -> &[UnresolvedEndpoint] {
        &self.affected
    }
    pub fn surviving(&self) -> Option<(EndpointRole, &MappedEndpoint)> {
        self.surviving
            .as_ref()
            .map(|(role, endpoint)| (*role, endpoint))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SelectionMapping {
    Unrequested,
    MappedCaret(MappedEndpoint),
    MappedRange(MappedRange),
    Unresolved(UnresolvedSelection),
}

/// Exactly the validated source or final accepted successor context.
pub struct SelectionProjection {
    context: TransactionContext,
    mapping: SelectionMapping,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionCarryError {
    /// No identified contiguous result matches the requested revision/lineage.
    MappingUnavailable,
    /// A legal prior operation invalidated an endpoint; a new explicit
    /// selection must be resolved by the caller, not inferred here.
    Unresolved,
}

impl SelectionProjection {
    pub fn context(&self) -> &TransactionContext {
        &self.context
    }
    pub fn mapping(&self) -> &SelectionMapping {
        &self.mapping
    }

    /// Carry an actual mapped selection to an immediately matching context.
    /// A skipped or foreign transition cannot be reconstructed from
    /// metadata-only handoffs. Obtain an authoritative current view and
    /// explicitly establish selection if continuity is unavailable.
    pub fn request_for_context(
        &self,
        context: &TransactionContext,
    ) -> Result<SelectionRequest, SelectionCarryError> {
        if check_context(&self.context, context).is_err() {
            return Err(SelectionCarryError::MappingUnavailable);
        }
        match &self.mapping {
            SelectionMapping::Unrequested => Ok(SelectionRequest::Unrequested),
            SelectionMapping::MappedCaret(caret) => {
                Ok(SelectionRequest::Caret(caret.request(&self.context)))
            }
            SelectionMapping::MappedRange(range) => Ok(SelectionRequest::Range {
                anchor: range.anchor.request(&self.context),
                focus: range.focus.request(&self.context),
            }),
            SelectionMapping::Unresolved(_) => Err(SelectionCarryError::Unresolved),
        }
    }
}

pub struct SelectionTransactionOutcome {
    transaction: TransactionOutcome,
    selection: SelectionProjection,
}

impl SelectionTransactionOutcome {
    pub(crate) fn new(transaction: TransactionOutcome, selection: SelectionProjection) -> Self {
        Self {
            transaction,
            selection,
        }
    }
    pub fn transaction(&self) -> &TransactionOutcome {
        &self.transaction
    }
    pub fn selection(&self) -> &SelectionProjection {
        &self.selection
    }
    pub fn into_parts(self) -> (TransactionOutcome, SelectionProjection) {
        (self.transaction, self.selection)
    }
}

/// An authoritative historical read view minted from an actual admitted
/// session at capture time. A raw snapshot and separately invented context
/// cannot be paired through a public constructor.
pub struct SelectionReadView {
    snapshot: Arc<SchemaBoundSnapshot>,
    context: TransactionContext,
}
impl SelectionReadView {
    pub fn context(&self) -> &TransactionContext {
        &self.context
    }
    pub fn resolve(
        &self,
        request: SelectionRequest,
    ) -> Result<SelectionProjection, TransactionError> {
        // The immutable historical read view proves live membership but does
        // not retain a retirement ledger. Missing identity is a typed miss,
        // never an invented historical deletion or fallback.
        resolve_source(self.snapshot.as_ref(), &self.context, |_| false, request)
    }
}

impl TransactionSession {
    pub fn selection_read_view(&self) -> SelectionReadView {
        SelectionReadView {
            snapshot: self.snapshot(),
            context: self.context(),
        }
    }

    /// Read-only validation against the actual current session. No global
    /// selection state or history/navigation revision is installed.
    pub fn resolve_selection(
        &self,
        request: SelectionRequest,
    ) -> Result<SelectionProjection, TransactionError> {
        resolve_source(
            self.snapshot().as_ref(),
            &self.context(),
            |id| self.is_retired_id(id),
            request,
        )
    }
}

fn check_context(
    actual: &TransactionContext,
    declared: &TransactionContext,
) -> Result<(), TransactionError> {
    if declared.schema_identity != actual.schema_identity {
        return Err(envelope("schema-mismatch", "unsupported-schema"));
    }
    if declared.validation_profile != actual.validation_profile {
        return Err(envelope(
            "schema-mismatch",
            "unsupported-validation-profile",
        ));
    }
    if declared.document_id != actual.document_id || !declared.same_lineage(actual) {
        return Err(envelope("invalid-target", "wrong-document"));
    }
    if declared.base_revision != actual.base_revision {
        return Err(envelope("stale-revision", "base-revision-mismatch"));
    }
    Ok(())
}

fn internal(operation_index: Option<usize>) -> TransactionError {
    TransactionError::Internal {
        operation_index,
        fault: InternalFault::InconsistentStage,
    }
}

fn invalid_offset(error: OffsetError) -> TransactionError {
    let reason = match error {
        OffsetError::OffsetOutsideText => "offset-outside-text",
        OffsetError::OffsetOverflow => "offset-overflow",
        OffsetError::NotScalarBoundary => "not-scalar-boundary",
        OffsetError::NotGraphemeBoundary => "not-grapheme-boundary",
        OffsetError::ConflictingAffinity => "conflicting-affinity",
        // The source snapshot was already admitted to this text budget.
        OffsetError::BlockTextBytesExceeded => return internal(None),
    };
    envelope("invalid-range", reason)
}

fn resolve_anchor(
    model: &DocumentSnapshot,
    context: &TransactionContext,
    retired: &impl Fn(&BlockId) -> bool,
    input: AnchorRequest,
) -> Result<MappedEndpoint, TransactionError> {
    check_context(context, &input.context)?;
    let block = model.lookup(&input.block_id).map_err(|error| match error {
        LookupError::UnknownBlock if retired(&input.block_id) => {
            envelope("invalid-target", "deleted-block")
        }
        LookupError::UnknownBlock => envelope("invalid-target", "missing-block"),
        _ => internal(None),
    })?;
    let text = block
        .text()
        .ok_or_else(|| envelope("invalid-target", "non-text-target"))?;
    let table = TextOffsets::try_new(text).map_err(|_| internal(None))?;
    let boundary = table.resolve(input.offset).map_err(invalid_offset)?;
    Ok(MappedEndpoint {
        block_id: input.block_id,
        boundary,
        affinity: input.affinity,
        adjusted: false,
        last_mechanical_byte: boundary.utf8_byte(),
    })
}

fn resolve_source(
    snapshot: &SchemaBoundSnapshot,
    context: &TransactionContext,
    retired: impl Fn(&BlockId) -> bool,
    request: SelectionRequest,
) -> Result<SelectionProjection, TransactionError> {
    let model = snapshot.model();
    if context.document_id != *model.document_id()
        || context.base_revision != snapshot.revision()
        || &context.schema_identity != snapshot.schema_identity()
        || context.validation_profile != snapshot.validation_profile()
    {
        return Err(internal(None));
    }
    let mapping = match request {
        SelectionRequest::Unrequested => SelectionMapping::Unrequested,
        SelectionRequest::Caret(anchor) => {
            SelectionMapping::MappedCaret(resolve_anchor(model, context, &retired, anchor)?)
        }
        SelectionRequest::Range { anchor, focus } => {
            // Both declarations must match before consulting coordinates.
            check_context(context, &anchor.context)?;
            check_context(context, &focus.context)?;
            let anchor = resolve_anchor(model, context, &retired, anchor)?;
            let focus = resolve_anchor(model, context, &retired, focus)?;
            normalize(model, anchor, focus, false)?
        }
    };
    Ok(SelectionProjection {
        context: context.clone(),
        mapping,
    })
}

/// Exact preorder comparison for two text leaves. Same-block selection
/// does not walk the tree; cross-block comparison visits only bounded
/// ancestor chains and the relevant ordered sibling lists, not a guessed
/// physical slot or lexical ID order.
fn preorder_path(model: &DocumentSnapshot, id: &BlockId) -> Result<Vec<usize>, TransactionError> {
    let mut current = id.clone();
    let mut path = Vec::new();
    for _ in 0..MAX_TREE_DEPTH {
        let parent = model.parent_of(&current).map_err(|_| internal(None))?;
        let siblings = model.ordered_children(parent).map_err(|_| internal(None))?;
        let mut positions = siblings
            .iter()
            .enumerate()
            .filter(|(_, child)| *child == &current);
        let (index, _) = positions.next().ok_or_else(|| internal(None))?;
        if positions.next().is_some() {
            return Err(internal(None));
        }
        path.push(index);
        match parent {
            Parent::Root => {
                path.reverse();
                return Ok(path);
            }
            Parent::Block(id) => current = id.clone(),
        }
    }
    Err(internal(None))
}

fn normalize(
    model: &DocumentSnapshot,
    anchor: MappedEndpoint,
    focus: MappedEndpoint,
    mapped: bool,
) -> Result<SelectionMapping, TransactionError> {
    let order = if anchor.block_id == focus.block_id {
        anchor.byte_offset().cmp(&focus.byte_offset())
    } else {
        let order =
            preorder_path(model, &anchor.block_id)?.cmp(&preorder_path(model, &focus.block_id)?);
        if order == Ordering::Equal {
            return Err(internal(None));
        }
        order
    };
    let direction = match order {
        Ordering::Less => LogicalDirection::Forward,
        Ordering::Greater => LogicalDirection::Backward,
        Ordering::Equal if !mapped => {
            if anchor.affinity != focus.affinity {
                return Err(envelope("invalid-range", "conflicting-affinity"));
            }
            // Preserve the caller's already-valid endpoint roles at the
            // exact source, including on a transaction that accepts no change.
            LogicalDirection::Collapsed
        }
        Ordering::Equal => {
            // A mapped collapsed range takes the actual focus affinity.
            // If either endpoint needed adjustment retain that fact.
            let mut focus = focus;
            focus.adjusted |= anchor.adjusted;
            return Ok(SelectionMapping::MappedCaret(focus));
        }
    };
    Ok(SelectionMapping::MappedRange(MappedRange {
        anchor,
        focus,
        direction,
    }))
}

#[derive(Clone, Copy)]
struct SpliceMap {
    start: u32,
    end: u32,
    inserted: u32,
    old_len: u32,
    operation_index: usize,
}

enum EndpointProgress {
    Valid(MappedEndpoint),
    Unresolved(UnresolvedReason),
}
impl EndpointProgress {
    fn touches(&self, id: &BlockId) -> bool {
        matches!(self, Self::Valid(endpoint) if &endpoint.block_id == id)
    }
    fn invalidate(&mut self, id: &BlockId, reason: UnresolvedReason) {
        if self.touches(id) {
            *self = Self::Unresolved(reason);
        }
    }
    fn delete(&mut self, removed: &[BlockId]) {
        if let Self::Valid(endpoint) = self
            && let Some(index) = removed.iter().position(|id| id == &endpoint.block_id)
        {
            *self = Self::Unresolved(if index == 0 {
                UnresolvedReason::DeletedBlock
            } else {
                UnresolvedReason::DeletedAncestor
            });
        }
    }
    fn text_splice(
        &mut self,
        id: &BlockId,
        table: &TextOffsets<'_>,
        splice: SpliceMap,
    ) -> Result<(), TransactionError> {
        let SpliceMap {
            start,
            end,
            inserted,
            old_len,
            operation_index,
        } = splice;
        let Self::Valid(endpoint) = self else {
            return Ok(());
        };
        if &endpoint.block_id != id {
            return Ok(());
        }
        let fault = || internal(Some(operation_index));
        let x = endpoint.byte_offset();
        if x > old_len || end > old_len || start > end {
            return Err(fault());
        }
        let inserted_end = start.checked_add(inserted).ok_or_else(fault)?;
        let candidate = if x < start {
            x
        } else if x > end {
            x.checked_sub(end)
                .and_then(|suffix| suffix.checked_add(inserted_end))
                .ok_or_else(fault)?
        } else if x == end && start < end {
            inserted_end
        } else {
            match endpoint.affinity {
                Affinity::Before => start,
                Affinity::After => inserted_end,
            }
        };
        let (boundary, adjusted) = table
            .adjust_mapped_byte(candidate, endpoint.affinity)
            .map_err(|_| fault())?;
        endpoint.boundary = boundary;
        endpoint.adjusted |= adjusted;
        endpoint.last_mechanical_byte = candidate;
        Ok(())
    }
    fn finish(self, model: &DocumentSnapshot) -> Result<Self, TransactionError> {
        if let Self::Valid(endpoint) = &self {
            let text = model
                .lookup(&endpoint.block_id)
                .map_err(|_| internal(None))?
                .text()
                .ok_or_else(|| internal(None))?;
            let table = TextOffsets::try_new(text).map_err(|_| internal(None))?;
            let current = table
                .resolve(TextOffset::new(
                    OffsetUnit::Utf8Byte,
                    i64::from(endpoint.byte_offset()),
                ))
                .map_err(|_| internal(None))?;
            if current != endpoint.boundary {
                return Err(internal(None));
            }
        }
        Ok(self)
    }
}

enum Tentative {
    Unrequested,
    Caret(EndpointProgress),
    Range {
        anchor: EndpointProgress,
        focus: EndpointProgress,
    },
}
impl Tentative {
    fn touches(&self, id: &BlockId) -> bool {
        match self {
            Self::Unrequested => false,
            Self::Caret(caret) => caret.touches(id),
            Self::Range { anchor, focus } => anchor.touches(id) || focus.touches(id),
        }
    }
    fn for_each(
        &mut self,
        mut action: impl FnMut(&mut EndpointProgress) -> Result<(), TransactionError>,
    ) -> Result<(), TransactionError> {
        match self {
            Self::Unrequested => Ok(()),
            Self::Caret(caret) => action(caret),
            Self::Range { anchor, focus } => {
                action(anchor)?;
                action(focus)
            }
        }
    }
}

pub(crate) struct PendingSelection {
    source: SelectionProjection,
    tentative: Tentative,
}
impl PendingSelection {
    pub(crate) fn from_request(
        snapshot: &SchemaBoundSnapshot,
        context: &TransactionContext,
        retired: impl Fn(&BlockId) -> bool,
        request: SelectionRequest,
    ) -> Result<Self, TransactionError> {
        let source = resolve_source(snapshot, context, retired, request)?;
        let tentative = match &source.mapping {
            SelectionMapping::Unrequested => Tentative::Unrequested,
            SelectionMapping::MappedCaret(caret) => {
                Tentative::Caret(EndpointProgress::Valid(caret.clone()))
            }
            SelectionMapping::MappedRange(range) => Tentative::Range {
                anchor: EndpointProgress::Valid(range.anchor.clone()),
                focus: EndpointProgress::Valid(range.focus.clone()),
            },
            SelectionMapping::Unresolved(_) => return Err(internal(None)),
        };
        Ok(Self { source, tentative })
    }

    /// Observe the real accepted local effect immediately against its
    /// resulting stage. Do not independently execute/reconstruct the
    /// operation or retain every old/new text to map after commit.
    pub(crate) fn observe(
        &mut self,
        stage: &StructuralStage,
        operation_index: usize,
        effect: &OperationEffect,
    ) -> Result<(), TransactionError> {
        match effect {
            OperationEffect::TextSplice {
                id,
                start_byte,
                end_byte,
                inserted_text,
            } => {
                if !self.tentative.touches(id) {
                    return Ok(());
                }
                let fault = || internal(Some(operation_index));
                let text = stage
                    .lookup(id)
                    .map_err(|_| fault())?
                    .text()
                    .ok_or_else(fault)?;
                let start = u32::try_from(*start_byte).map_err(|_| fault())?;
                let end = u32::try_from(*end_byte).map_err(|_| fault())?;
                let inserted = u32::try_from(inserted_text.len()).map_err(|_| fault())?;
                let removed = end.checked_sub(start).ok_or_else(fault)?;
                let new_len = u32::try_from(text.len()).map_err(|_| fault())?;
                let old_len = new_len
                    .checked_sub(inserted)
                    .and_then(|n| n.checked_add(removed))
                    .ok_or_else(fault)?;
                let table = TextOffsets::try_new(text).map_err(|_| fault())?;
                let splice = SpliceMap {
                    start,
                    end,
                    inserted,
                    old_len,
                    operation_index,
                };
                self.tentative
                    .for_each(|endpoint| endpoint.text_splice(id, &table, splice))
            }
            OperationEffect::Delete { removed, .. } => self.tentative.for_each(|endpoint| {
                endpoint.delete(removed);
                Ok(())
            }),
            OperationEffect::Split {
                first_id,
                second_id,
                ..
            } => self.tentative.for_each(|endpoint| {
                endpoint.invalidate(first_id, UnresolvedReason::SpecializedMappingUnavailable);
                endpoint.invalidate(second_id, UnresolvedReason::SpecializedMappingUnavailable);
                Ok(())
            }),
            OperationEffect::Join { left, right, .. } => self.tentative.for_each(|endpoint| {
                endpoint.invalidate(left, UnresolvedReason::SpecializedMappingUnavailable);
                endpoint.invalidate(right, UnresolvedReason::SpecializedMappingUnavailable);
                Ok(())
            }),
            OperationEffect::Insert { .. }
            | OperationEffect::Move { .. }
            | OperationEffect::Mark { .. }
            | OperationEffect::Properties { .. } => Ok(()),
        }
    }

    pub(crate) fn source_mapping(&self) -> &SelectionMapping {
        self.source.mapping()
    }

    pub(crate) fn no_change(self) -> SelectionProjection {
        self.source
    }

    /// Resolve against actual admitted successor before installing commit.
    /// A legal lost endpoint is explicit unresolved, not a rejection of
    /// the already validated semantic edit or an assumed adjacent caret.
    pub(crate) fn finish(
        self,
        snapshot: &SchemaBoundSnapshot,
        context: TransactionContext,
    ) -> Result<SelectionProjection, TransactionError> {
        let model = snapshot.model();
        if !self.source.context.same_lineage(&context)
            || context.document_id != *model.document_id()
            || context.base_revision != snapshot.revision()
            || self.source.context.base_revision.checked_next() != Some(context.base_revision)
            || &context.schema_identity != snapshot.schema_identity()
            || context.validation_profile != snapshot.validation_profile()
        {
            return Err(internal(None));
        }
        let mapping = match self.tentative {
            Tentative::Unrequested => SelectionMapping::Unrequested,
            Tentative::Caret(caret) => match caret.finish(model)? {
                EndpointProgress::Valid(caret) => SelectionMapping::MappedCaret(caret),
                EndpointProgress::Unresolved(reason) => {
                    SelectionMapping::Unresolved(UnresolvedSelection {
                        affected: vec![UnresolvedEndpoint {
                            role: EndpointRole::Caret,
                            reason,
                        }],
                        surviving: None,
                    })
                }
            },
            Tentative::Range { anchor, focus } => {
                match (anchor.finish(model)?, focus.finish(model)?) {
                    (EndpointProgress::Valid(anchor), EndpointProgress::Valid(focus)) => {
                        normalize(model, anchor, focus, true)?
                    }
                    (EndpointProgress::Unresolved(reason), EndpointProgress::Valid(focus)) => {
                        SelectionMapping::Unresolved(UnresolvedSelection {
                            affected: vec![UnresolvedEndpoint {
                                role: EndpointRole::Anchor,
                                reason,
                            }],
                            surviving: Some((EndpointRole::Focus, focus)),
                        })
                    }
                    (EndpointProgress::Valid(anchor), EndpointProgress::Unresolved(reason)) => {
                        SelectionMapping::Unresolved(UnresolvedSelection {
                            affected: vec![UnresolvedEndpoint {
                                role: EndpointRole::Focus,
                                reason,
                            }],
                            surviving: Some((EndpointRole::Anchor, anchor)),
                        })
                    }
                    (EndpointProgress::Unresolved(anchor), EndpointProgress::Unresolved(focus)) => {
                        SelectionMapping::Unresolved(UnresolvedSelection {
                            affected: vec![
                                UnresolvedEndpoint {
                                    role: EndpointRole::Anchor,
                                    reason: anchor,
                                },
                                UnresolvedEndpoint {
                                    role: EndpointRole::Focus,
                                    reason: focus,
                                },
                            ],
                            surviving: None,
                        })
                    }
                }
            }
        };
        Ok(SelectionProjection { context, mapping })
    }
}

/// Resolve captured local history selection against an actual admitted
/// restored successor. Ordinary caller requests remain context-checked;
/// historical stamps themselves are never reissued as current anchors.
/// Selection restoration failure is explicit unresolved, not an invented
/// caret or a failed document replay masked by a fallback.
pub(crate) fn restore_history_selection(
    recorded: &SelectionMapping,
    snapshot: &SchemaBoundSnapshot,
    context: TransactionContext,
) -> Result<SelectionProjection, TransactionError> {
    if &context.document_id != snapshot.model().document_id()
        || context.base_revision != snapshot.revision()
        || &context.schema_identity != snapshot.schema_identity()
        || context.validation_profile != snapshot.validation_profile()
    {
        return Err(internal(None));
    }
    let unresolved = |roles: &[EndpointRole]| {
        SelectionMapping::Unresolved(UnresolvedSelection {
            affected: roles
                .iter()
                .map(|role| UnresolvedEndpoint {
                    role: *role,
                    reason: UnresolvedReason::HistoryRestoreUnavailable,
                })
                .collect(),
            surviving: None,
        })
    };
    let mapping = match recorded {
        SelectionMapping::Unrequested => SelectionMapping::Unrequested,
        SelectionMapping::MappedCaret(caret) => {
            match resolve_source(
                snapshot,
                &context,
                |_| false,
                SelectionRequest::Caret(caret.request(&context)),
            ) {
                Ok(projection) => projection.mapping,
                Err(TransactionError::Rejected(_)) => unresolved(&[EndpointRole::Caret]),
                Err(error) => return Err(error),
            }
        }
        SelectionMapping::MappedRange(range) => {
            match resolve_source(
                snapshot,
                &context,
                |_| false,
                SelectionRequest::Range {
                    anchor: range.anchor.request(&context),
                    focus: range.focus.request(&context),
                },
            ) {
                Ok(projection) if matches!(&projection.mapping, SelectionMapping::MappedRange(restored) if restored.direction()==range.direction()) => {
                    projection.mapping
                }
                Ok(_) | Err(TransactionError::Rejected(_)) => {
                    unresolved(&[EndpointRole::Anchor, EndpointRole::Focus])
                }
                Err(error) => return Err(error),
            }
        }
        SelectionMapping::Unresolved(unknown) => {
            let surviving = match unknown.surviving() {
                Some((role, endpoint)) => match resolve_anchor(
                    snapshot.model(),
                    &context,
                    &|_| false,
                    endpoint.request(&context),
                ) {
                    Ok(endpoint) => Some((role, endpoint)),
                    Err(TransactionError::Rejected(_)) => None,
                    Err(error) => return Err(error),
                },
                None => None,
            };
            SelectionMapping::Unresolved(UnresolvedSelection {
                affected: unknown.affected.clone(),
                surviving,
            })
        }
    };
    Ok(SelectionProjection { context, mapping })
}
