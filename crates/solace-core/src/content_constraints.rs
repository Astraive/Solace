//! CORE-032 private native content-constraint candidates.
//! Stage A's finite compiler/validator is unchanged. Stage B is an explicit
//! local policy on an ordinary owner. Stage C binds the fixed compiled rules
//! into a distinct native-only schema and validates each actual snapshot mint.
//! The ordinary schema/profile, model, codec, wire, and plugin authority stay
//! unchanged. No inferred role, fallback insertion or mutable session escape.

use crate::model::{BlockId, BlockType, DocumentSnapshot};
use std::collections::BTreeMap;

const MAX_ROLES: usize = 32;
const MAX_SLOTS: usize = 8;
const MAX_REFERENCES: usize = 128;
const MAX_DEPTH: usize = 16;
const MAX_EXPANDED: usize = 4096;
const MAX_SLOT: usize = 32;
const MAX_NAME_BYTES: usize = 64;

/// Decoded finite declaration. No predicates, callback or schema/registry
/// registration. Named fallbacks identify an explicit required content
/// alternative; they are not insertion instructions or block templates.
pub struct Definition {
    pub root: String,
    pub roles: Vec<Role>,
}

pub struct Role {
    pub name: String,
    pub kind: BlockType,
    /// Leaf payload is already required by the known typed model. This
    /// optional condition checks exact nonempty bytes, never trims or infers.
    pub nonempty_text: bool,
    pub slots: Vec<Slot>,
}

#[derive(Clone)]
pub struct Slot {
    pub allowed: Vec<String>,
    pub min: usize,
    pub max: usize,
    pub fallback: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Compile,
    Validate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    RoleLimitExceeded,
    SlotLimitExceeded,
    ReferenceLimitExceeded,
    InvalidRoleName,
    DuplicateRole,
    UnknownRole,
    UnknownRef,
    InvalidRoleShape,
    InvalidCardinality,
    OverlappingKind,
    MissingFallback,
    AmbiguousFallback,
    InvalidFallback,
    Cycle,
    DepthLimitExceeded,
    ExpansionLimitExceeded,
    RootCount,
    RootKindMismatch,
    TitleTextRequired,
    MissingRequiredSlot,
    CardinalityExceeded,
    UnexpectedChild,
    SnapshotLimitExceeded,
    InconsistentOrdinarySnapshot,
}

/// Only bounded ordinals from validated declarations/snapshots; no caller
/// string, raw ID, text or unchecked diagnostic allocation. Compilation
/// ordinals are zero-based lexical role order and declared slot order.
/// Validation uses actual semantic preorder and logical child position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub phase: Phase,
    pub reason: Reason,
    pub role: Option<usize>,
    pub slot: Option<usize>,
    pub preorder: Option<usize>,
    pub next_child: Option<usize>,
}

fn compile_error(reason: Reason, role: Option<usize>, slot: Option<usize>) -> Diagnostic {
    Diagnostic {
        phase: Phase::Compile,
        reason,
        role,
        slot,
        preorder: None,
        next_child: None,
    }
}

fn validate_error(
    reason: Reason,
    role: Option<usize>,
    slot: Option<usize>,
    preorder: Option<usize>,
    next_child: Option<usize>,
) -> Diagnostic {
    Diagnostic {
        phase: Phase::Validate,
        reason,
        role,
        slot,
        preorder,
        next_child,
    }
}

fn valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_NAME_BYTES
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn kind_index(kind: BlockType) -> usize {
    match kind {
        BlockType::Group => 0,
        BlockType::Paragraph => 1,
        BlockType::Heading => 2,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CompiledSlot {
    min: usize,
    max: usize,
    /// Select at most one named role for each actual known block kind.
    allowed: [Option<usize>; 3],
    fallback: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CompiledRole {
    name: String,
    kind: BlockType,
    nonempty_text: bool,
    slots: Vec<CompiledSlot>,
}

/// Immutable deterministic candidate. No outward mutable slot references.
/// Role lookup uses exact case-sensitive lexical names (no normalization).
pub struct CompiledConstraints {
    root: usize,
    roles: Vec<CompiledRole>,
    depth: usize,
    expanded_max: usize,
}

impl CompiledConstraints {
    pub fn compile(definition: &Definition) -> Result<Self, Diagnostic> {
        // Bound all raw list counts before semantic validation, sorting,
        // name copies or graph construction. Caller-owned decoded Vecs already
        // exist; the candidate compiler does not allocate from unbounded size.
        if definition.roles.is_empty() || definition.roles.len() > MAX_ROLES {
            return Err(compile_error(Reason::RoleLimitExceeded, None, None));
        }
        if definition
            .roles
            .iter()
            .any(|role| role.slots.len() > MAX_SLOTS)
        {
            return Err(compile_error(Reason::SlotLimitExceeded, None, None));
        }
        let mut references = 0usize;
        for role in &definition.roles {
            for slot in &role.slots {
                references = references
                    .checked_add(slot.allowed.len())
                    .filter(|n| *n <= MAX_REFERENCES)
                    .ok_or_else(|| compile_error(Reason::ReferenceLimitExceeded, None, None))?;
            }
        }
        // Check bounded admitted role names before sorting them. Reference/
        // fallback names are similarly checked before lookup, not copied.
        if definition.roles.iter().any(|role| !valid_name(&role.name)) {
            return Err(compile_error(Reason::InvalidRoleName, None, None));
        }
        let mut declared: Vec<_> = definition.roles.iter().collect();
        declared.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        if declared
            .windows(2)
            .any(|roles| roles[0].name == roles[1].name)
        {
            return Err(compile_error(Reason::DuplicateRole, None, None));
        }
        let resolve = |name: &str| {
            if !valid_name(name) {
                return None;
            }
            declared
                .binary_search_by(|r| r.name.as_str().cmp(name))
                .ok()
        };
        let root = resolve(&definition.root)
            .ok_or_else(|| compile_error(Reason::UnknownRole, None, None))?;
        let mut roles = Vec::with_capacity(declared.len());
        for (ri, rule) in declared.iter().enumerate() {
            let at_role = |reason| compile_error(reason, Some(ri), None);
            match rule.kind {
                BlockType::Group if rule.nonempty_text => {
                    return Err(at_role(Reason::InvalidRoleShape));
                }
                BlockType::Paragraph | BlockType::Heading if !rule.slots.is_empty() => {
                    return Err(at_role(Reason::InvalidRoleShape));
                }
                _ => {}
            }
            let mut sibling_kinds = [false; 3];
            let mut slots = Vec::with_capacity(rule.slots.len());
            for (si, slot) in rule.slots.iter().enumerate() {
                let at_slot = |reason| compile_error(reason, Some(ri), Some(si));
                if slot.max == 0
                    || slot.min > slot.max
                    || slot.max > MAX_SLOT
                    || slot.allowed.is_empty()
                {
                    return Err(at_slot(Reason::InvalidCardinality));
                }
                let mut allowed = [None; 3];
                for target in &slot.allowed {
                    let role = resolve(target).ok_or_else(|| at_slot(Reason::UnknownRef))?;
                    let index = kind_index(declared[role].kind);
                    // Across all sibling slots and within the alternatives of
                    // one slot there is only one possible match by kind.
                    if sibling_kinds[index] {
                        return Err(at_slot(Reason::OverlappingKind));
                    }
                    sibling_kinds[index] = true;
                    allowed[index] = Some(role);
                }
                let fallback = if slot.min == 0 {
                    if !slot.fallback.is_empty() {
                        return Err(at_slot(Reason::InvalidFallback));
                    }
                    None
                } else {
                    // Count before even looking at fallback names; no
                    // iteration or allocation over an oversized fallback list.
                    match slot.fallback.as_slice() {
                        [] => return Err(at_slot(Reason::MissingFallback)),
                        [name] => {
                            let role =
                                resolve(name).ok_or_else(|| at_slot(Reason::InvalidFallback))?;
                            if !allowed.contains(&Some(role)) {
                                return Err(at_slot(Reason::InvalidFallback));
                            }
                            Some(role)
                        }
                        _ => return Err(at_slot(Reason::AmbiguousFallback)),
                    }
                };
                slots.push(CompiledSlot {
                    min: slot.min,
                    max: slot.max,
                    allowed,
                    fallback,
                });
            }
            roles.push(CompiledRole {
                name: rule.name.clone(),
                kind: rule.kind,
                nonempty_text: rule.nonempty_text,
                slots,
            });
        }
        // Determine a bounded deterministic child-before-parent order for ALL
        // declarations, even unreachable/optional roles. No recursive expansion,
        // no backtracking. Fail if no unresolved role has all dependencies
        // already complete (cycle); report a bounded unresolved role ordinal,
        // not a purported exact cycle edge.
        let mut order = Vec::with_capacity(roles.len());
        let mut done = vec![false; roles.len()];
        while order.len() < roles.len() {
            let next = (0..roles.len()).find(|&ri| {
                !done[ri]
                    && roles[ri]
                        .slots
                        .iter()
                        .flat_map(|slot| slot.allowed.iter().flatten())
                        .all(|&child| done[child])
            });
            let Some(ri) = next else {
                return Err(compile_error(
                    Reason::Cycle,
                    done.iter().position(|v| !v),
                    None,
                ));
            };
            done[ri] = true;
            order.push(ri);
        }
        let mut depths = vec![0usize; roles.len()];
        let mut expanded = vec![0usize; roles.len()];
        for ri in order {
            let mut depth = 1usize;
            let mut nodes = 1usize;
            for (si, slot) in roles[ri].slots.iter().enumerate() {
                // Every slot has at least one allowed child. Multiple
                // alternatives contribute the largest possible expansion
                // rather than an exponential enumeration of candidate paths.
                let child_depth = slot
                    .allowed
                    .iter()
                    .flatten()
                    .map(|&c| depths[c])
                    .max()
                    .unwrap();
                let child_nodes = slot
                    .allowed
                    .iter()
                    .flatten()
                    .map(|&c| expanded[c])
                    .max()
                    .unwrap();
                let depth_here = child_depth
                    .checked_add(1)
                    .filter(|d| *d <= MAX_DEPTH)
                    .ok_or_else(|| compile_error(Reason::DepthLimitExceeded, Some(ri), Some(si)))?;
                depth = depth.max(depth_here);
                nodes = child_nodes
                    .checked_mul(slot.max)
                    .and_then(|n| nodes.checked_add(n))
                    .filter(|n| *n <= MAX_EXPANDED)
                    .ok_or_else(|| {
                        compile_error(Reason::ExpansionLimitExceeded, Some(ri), Some(si))
                    })?;
            }
            depths[ri] = depth;
            expanded[ri] = nodes;
        }
        Ok(Self {
            root,
            roles,
            depth: depths[root],
            expanded_max: expanded[root],
        })
    }

    pub fn ordinal(&self, name: &str) -> Option<usize> {
        if !valid_name(name) {
            return None;
        }
        self.roles
            .binary_search_by(|r| r.name.as_str().cmp(name))
            .ok()
    }

    pub fn depth(&self) -> usize {
        self.depth
    }
    pub fn expanded_max(&self) -> usize {
        self.expanded_max
    }

    /// Read the one admitted explicit fallback role for a required slot.
    /// No constructor, generated ID, data insertion or mutation.
    pub fn fallback(&self, role: usize, slot: usize) -> Option<usize> {
        self.roles.get(role)?.slots.get(slot)?.fallback
    }

    pub fn validate(&self, snapshot: &DocumentSnapshot) -> Result<(), Diagnostic> {
        // The typed ordinary snapshot is already structurally admitted.
        // Candidate limits remain independent and default-off. Bound work
        // and ordinal allocation before any traversal of the snapshot.
        if snapshot.root_child_ids().len() != 1 {
            return Err(validate_error(Reason::RootCount, None, None, None, None));
        }
        if snapshot.blocks().len() > MAX_EXPANDED {
            return Err(validate_error(
                Reason::SnapshotLimitExceeded,
                None,
                None,
                None,
                None,
            ));
        }
        let preorder: BTreeMap<&str, usize> = snapshot
            .blocks()
            .iter()
            .enumerate()
            .map(|(i, block)| (block.id().as_str(), i))
            .collect();
        let root_id = &snapshot.root_child_ids()[0];
        let root = snapshot.lookup(root_id).map_err(|_| {
            validate_error(Reason::InconsistentOrdinarySnapshot, None, None, None, None)
        })?;
        if root.block_type() != self.roles[self.root].kind {
            return Err(validate_error(
                Reason::RootKindMismatch,
                Some(self.root),
                None,
                Some(0),
                None,
            ));
        }
        // Actual input root identifies the explicitly selected entry role.
        // Validate parent local sequence first, then children in its original
        // order using an explicit bounded work stack. No mutation or global
        // model graph reconstruction; no arbitrary caller-supplied ID copy.
        let mut pending: Vec<(&BlockId, usize)> = vec![(root_id, self.root)];
        let mut visited = 0usize;
        while let Some((id, ri)) = pending.pop() {
            visited += 1;
            let block = snapshot.lookup(id).map_err(|_| {
                validate_error(
                    Reason::InconsistentOrdinarySnapshot,
                    Some(ri),
                    None,
                    None,
                    None,
                )
            })?;
            let node = *preorder.get(id.as_str()).ok_or_else(|| {
                validate_error(
                    Reason::InconsistentOrdinarySnapshot,
                    Some(ri),
                    None,
                    None,
                    None,
                )
            })?;
            let at_node =
                |reason, slot, next| validate_error(reason, Some(ri), slot, Some(node), next);
            let role = &self.roles[ri];
            if block.block_type() != role.kind {
                return Err(at_node(Reason::InconsistentOrdinarySnapshot, None, None));
            }
            if role.nonempty_text && block.text().is_none_or(str::is_empty) {
                return Err(at_node(Reason::TitleTextRequired, None, None));
            }
            let children = block.child_ids();
            let mut assigned = Vec::new();
            let mut cursor = 0usize;
            for (si, slot) in role.slots.iter().enumerate() {
                let mut count = 0usize;
                while let Some(child_id) = children.get(cursor) {
                    let child = snapshot.lookup(child_id).map_err(|_| {
                        at_node(Reason::InconsistentOrdinarySnapshot, Some(si), Some(cursor))
                    })?;
                    let Some(child_role) = slot.allowed[kind_index(child.block_type())] else {
                        break;
                    };
                    if count == slot.max {
                        return Err(at_node(Reason::CardinalityExceeded, Some(si), Some(cursor)));
                    }
                    assigned.push((child_id, child_role));
                    count += 1;
                    cursor += 1;
                }
                if count < slot.min {
                    // No guessing defaults or setting missing nodes. A child
                    // of the wrong or later role at this position cannot
                    // satisfy the still-mandatory current slot.
                    return Err(at_node(Reason::MissingRequiredSlot, Some(si), Some(cursor)));
                }
            }
            if cursor != children.len() {
                return Err(at_node(Reason::UnexpectedChild, None, Some(cursor)));
            }
            pending.extend(assigned.into_iter().rev());
        }
        if visited != snapshot.blocks().len() {
            return Err(validate_error(
                Reason::InconsistentOrdinarySnapshot,
                None,
                None,
                None,
                None,
            ));
        }
        Ok(())
    }
}

// The native candidates remain separate from portable schema/codec authority.
// Stage B supplies an optional local policy; Stage C retains the exact same
// kind of concrete immutable compiler in its private bound native schema.
use crate::{
    Revision,
    block_schema::{
        BoundSchema, DocumentAdmissionError, SchemaBlockInput, SchemaBoundSnapshot, SchemaError,
        SchemaIdentity,
    },
    model::DocumentId,
    selection_mapping::{SelectionRequest, SelectionTransactionOutcome},
    transactions::{
        DriverError, HistoryTransitionIntake, InternalFault, PendingOutboundTransitions,
        TransactionBatch, TransactionContext, TransactionError, TransactionOutcome,
        TransactionSession,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistoryIntent, HistorySummary, UndoOutcome},
};
use std::sync::Arc;

/// Only this fixed, versioned native schema selects its literal descriptor.
/// No registry-provided executable callback or caller-supplied alternate
/// definition can bind the reserved identity.
pub(crate) fn compile_fixed_native_callout() -> Result<CompiledConstraints, Diagnostic> {
    fn slot(allowed: &str, min: usize, max: usize, required: bool) -> Slot {
        Slot {
            allowed: vec![allowed.into()],
            min,
            max,
            fallback: if required {
                vec![allowed.into()]
            } else {
                vec![]
            },
        }
    }
    fn role(name: &str, kind: BlockType, nonempty_text: bool, slots: Vec<Slot>) -> Role {
        Role {
            name: name.into(),
            kind,
            nonempty_text,
            slots,
        }
    }
    CompiledConstraints::compile(&Definition {
        root: "Callout".into(),
        roles: vec![
            role(
                "Callout",
                BlockType::Group,
                false,
                vec![slot("Title", 1, 1, true), slot("Body", 1, 1, true)],
            ),
            role("Title", BlockType::Heading, true, vec![]),
            role(
                "Body",
                BlockType::Group,
                false,
                vec![slot("Paragraph", 1, 8, true), slot("Nested", 0, 4, false)],
            ),
            role(
                "Nested",
                BlockType::Group,
                false,
                vec![slot("Paragraph", 1, 8, true)],
            ),
            role("Paragraph", BlockType::Paragraph, false, vec![]),
        ],
    })
}

/// Typed native-only bound admission. The existing ordinary public schema,
/// transaction and wire error enums are not widened.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeConstraintAdmissionError {
    Ordinary(DocumentAdmissionError),
    Constraint(Diagnostic),
}
impl From<DocumentAdmissionError> for NativeConstraintAdmissionError {
    fn from(error: DocumentAdmissionError) -> Self {
        Self::Ordinary(error)
    }
}
impl From<SchemaError> for NativeConstraintAdmissionError {
    fn from(error: SchemaError) -> Self {
        Self::Ordinary(DocumentAdmissionError::Schema(error))
    }
}

/// Explicit fixed native schema factory. Its exact compiled descriptor is
/// retained by each admitted snapshot, including after this handle is
/// dropped. No raw bound schema, replaceable descriptor or portable codec
/// path is exported.
pub struct NativeCalloutSchema {
    bound: BoundSchema,
}
impl NativeCalloutSchema {
    pub fn new() -> Result<Self, Diagnostic> {
        Ok(Self {
            bound: BoundSchema::native_callout()?,
        })
    }
    /// The exact reserved native identity; no bound schema or policy escape.
    pub fn schema_identity(&self) -> &SchemaIdentity {
        self.bound.identity()
    }
    pub fn validation_profile(&self) -> &'static str {
        self.bound.validation_profile()
    }
    pub fn admit_session(
        &self,
        document_id: DocumentId,
        revision: Revision,
        roots: Vec<BlockId>,
        blocks: Vec<SchemaBlockInput>,
    ) -> Result<ConstrainedTransactionSession, NativeConstraintAdmissionError> {
        let snapshot =
            self.bound
                .admit_native_callout_document(document_id, revision, roots, blocks)?;
        Ok(ConstrainedTransactionSession {
            session: TransactionSession::new(snapshot),
            local_constraints: None,
        })
    }
}

/// Distinct local final-candidate rejection, not an invented public wire
/// class or a guessed index of one operation in a compound transaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstraintSessionError {
    Core(TransactionError),
    Constraint(Diagnostic),
}
impl ConstraintSessionError {
    fn from_driver(error: DriverError) -> Self {
        match error {
            DriverError::Constraint(diagnostic) => Self::Constraint(diagnostic),
            DriverError::Guarded(error) => Self::Core(error.ordinary()),
            // This owner never requests projected admission.
            DriverError::Projection(_) => Self::Core(TransactionError::Internal {
                operation_index: None,
                fault: InternalFault::InconsistentStage,
            }),
        }
    }
}

/// Fresh constrained owner, either Stage B explicit local policy on an
/// ordinary review-core view or Stage C on the fixed native bound schema.
/// Stage C has no additional local validator: actual bound minting checks
/// its retained descriptor. No raw session extraction or policy rebinding.
pub struct ConstrainedTransactionSession {
    session: TransactionSession,
    local_constraints: Option<CompiledConstraints>,
}
impl ConstrainedTransactionSession {
    pub fn new(
        snapshot: Arc<SchemaBoundSnapshot>,
        constraints: CompiledConstraints,
    ) -> Result<Self, Diagnostic> {
        // Stage B is intentionally ordinary-only. A bound native schema
        // cannot be downgraded or stacked with an unrelated local policy.
        if !snapshot.schema_identity().is_review() {
            return Err(validate_error(
                Reason::InconsistentOrdinarySnapshot,
                None,
                None,
                None,
                None,
            ));
        }
        constraints.validate(snapshot.model())?;
        Ok(Self {
            session: TransactionSession::new(snapshot),
            local_constraints: Some(constraints),
        })
    }
    pub fn context(&self) -> TransactionContext {
        self.session.context()
    }
    // Exact context preflight for a bounded native command planner. It
    // exposes no raw session, mutable model or alternate validation path.
    pub(crate) fn check_context(
        &self,
        context: &TransactionContext,
    ) -> Result<(), TransactionError> {
        self.session.check_context(context)
    }
    pub fn view(&self) -> ConstrainedSnapshotView {
        ConstrainedSnapshotView(self.session.snapshot())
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
    ) -> Result<TransactionOutcome, ConstraintSessionError> {
        self.apply_with_selection(batch, SelectionRequest::Unrequested)
            .map(|result| result.into_parts().0)
    }
    /// Explicit ordinary command intent and semantic selection only. The
    /// compound's actual final candidate is checked once, not intermediate
    /// unpublished stages. A semantic NoChange retains the known-good view.
    pub fn apply_with_selection(
        &mut self,
        batch: TransactionBatch,
        selection: SelectionRequest,
    ) -> Result<SelectionTransactionOutcome, ConstraintSessionError> {
        self.session
            .apply_checked(
                batch,
                selection,
                HistoryIntent::Command,
                None,
                None,
                self.local_constraints.as_ref(),
            )
            .map_err(ConstraintSessionError::from_driver)
    }
    pub fn undo(
        &mut self,
        context: TransactionContext,
    ) -> Result<UndoOutcome, ConstraintSessionError> {
        self.replay(context, HistoryDirection::Undo)
    }
    pub fn redo(
        &mut self,
        context: TransactionContext,
    ) -> Result<UndoOutcome, ConstraintSessionError> {
        self.replay(context, HistoryDirection::Redo)
    }
    fn replay(
        &mut self,
        context: TransactionContext,
        direction: HistoryDirection,
    ) -> Result<UndoOutcome, ConstraintSessionError> {
        self.session
            .replay_checked(
                context,
                direction,
                None,
                None,
                self.local_constraints.as_ref(),
            )
            .map_err(ConstraintSessionError::from_driver)
    }
}

/// Retained immutable local semantic capture. A borrow of the ordinary
/// document data grants no inner schema-bound Arc, session or codec authority.
pub struct ConstrainedSnapshotView(Arc<SchemaBoundSnapshot>);
impl ConstrainedSnapshotView {
    pub fn model(&self) -> &DocumentSnapshot {
        self.0.model()
    }
    pub fn schema_identity(&self) -> &SchemaIdentity {
        self.0.schema_identity()
    }
    pub fn validation_profile(&self) -> &'static str {
        self.0.validation_profile()
    }
}
