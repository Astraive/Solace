//! Test-only finite native research candidate, not a production codec or authority.
use solace_core::{
    Revision,
    block_schema::{CORE_VALIDATION_PROFILE, PropertyValue},
    guarded_session::{GuardedError, GuardedSnapshotView, GuardedTransactionSession},
    model::{BlockId, BlockProperties},
    property_edits::PropertyChange,
    transactions::{
        CommittedTransition, Operation, OperationEffect, TransactionBatch, TransactionOutcome,
    },
};
use std::{collections::BTreeSet, fmt::Write, sync::Arc};

const VERSION: &str = "solace-trace-candidate-v1";
const SCHEMA: &str = "solace.review-core@1";
const MAX_FRAME: usize = 8192;
const MAX_STEPS: usize = 4;
const MAX_ID: usize = 32;
const MAX_TEXT: usize = 256;
const MAX_VIEW_BLOCKS: usize = 16;
const MAX_VIEW_TEXT: usize = 4096;
const MAX_VIEW_RUNS: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    FrameExtent,
    InvalidFrame,
    UnsupportedVersion,
    UnsupportedSchema,
    UnsupportedProfile,
    InvalidIdentity,
    RevisionRange,
    OperationLimit,
    UnsupportedOperation,
    InvalidText,
    InvalidLevel,
    DuplicateTarget,
    NoChange,
    IncompleteInverse,
    WrongBase,
    WitnessMismatch,
    ViewLimit,
    TargetMissing,
    TargetKind,
    MarkedTarget,
    TargetMismatch,
    Native(GuardedError),
    UnexpectedNativeOutcome,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Step {
    Text {
        id: String,
        old: String,
        new: String,
    },
    Heading {
        id: String,
        old: u8,
        new: u8,
    },
}
impl Step {
    fn id(&self) -> &str {
        match self {
            Self::Text { id, .. } | Self::Heading { id, .. } => id,
        }
    }
    fn validate(&self) -> Result<(), Refusal> {
        if !valid_id(self.id()) {
            return Err(Refusal::InvalidIdentity);
        }
        match self {
            Self::Text { old, new, .. } => {
                if old.len() > MAX_TEXT || new.len() > MAX_TEXT {
                    return Err(Refusal::InvalidText);
                }
                if old == new {
                    return Err(Refusal::NoChange);
                }
            }
            Self::Heading { old, new, .. } => {
                if !(1..=6).contains(old) || !(1..=6).contains(new) {
                    return Err(Refusal::InvalidLevel);
                }
                if old == new {
                    return Err(Refusal::NoChange);
                }
            }
        }
        Ok(())
    }
    fn reverses(&self, reverse: &Self) -> bool {
        match (self, reverse) {
            (
                Self::Text { id, old, new },
                Self::Text {
                    id: rid,
                    old: rold,
                    new: rnew,
                },
            ) => id == rid && old == rnew && new == rold,
            (
                Self::Heading { id, old, new },
                Self::Heading {
                    id: rid,
                    old: rold,
                    new: rnew,
                },
            ) => id == rid && old == rnew && new == rold,
            _ => false,
        }
    }
    fn encode(&self, out: &mut String) {
        match self {
            Self::Text { id, old, new } => {
                write!(out, "T|{id}|").unwrap();
                write_hex(out, old.as_bytes());
                out.push('|');
                write_hex(out, new.as_bytes());
                out.push('\n');
            }
            Self::Heading { id, old, new } => writeln!(out, "H|{id}|{old}|{new}").unwrap(),
        }
    }
}
fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_ID
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}
fn validate_revisions(base: u64, successor: u64) -> Result<(), Refusal> {
    if base.checked_add(1) != Some(successor) || successor.checked_add(1).is_none() {
        Err(Refusal::RevisionRange)
    } else {
        Ok(())
    }
}
fn validate_forward(steps: &[Step]) -> Result<(), Refusal> {
    if !(1..=MAX_STEPS).contains(&steps.len()) {
        return Err(Refusal::OperationLimit);
    }
    let mut ids = BTreeSet::new();
    for step in steps {
        step.validate()?;
        if !ids.insert(step.id()) {
            return Err(Refusal::DuplicateTarget);
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Trace {
    document: String,
    base: u64,
    successor: u64,
    forward: Vec<Step>,
    inverse: Vec<Step>,
}
impl Trace {
    pub fn new(
        document: &str,
        base: u64,
        successor: u64,
        forward: Vec<Step>,
        inverse: Vec<Step>,
    ) -> Result<Self, Refusal> {
        if !valid_id(document) {
            return Err(Refusal::InvalidIdentity);
        }
        validate_revisions(base, successor)?;
        validate_forward(&forward)?;
        if inverse.len() != forward.len() {
            return Err(Refusal::IncompleteInverse);
        }
        for (f, i) in forward.iter().rev().zip(&inverse) {
            if !f.reverses(i) {
                return Err(Refusal::IncompleteInverse);
            }
        }
        // Every inverse value is exactly the already validated old/new
        // forward fields in reverse order, not inferred from local history.
        let candidate = Self {
            document: document.into(),
            base,
            successor,
            forward,
            inverse,
        };
        if candidate.canonical_bytes().len() > MAX_FRAME {
            return Err(Refusal::FrameExtent);
        }
        Ok(candidate)
    }
    pub const fn base(&self) -> u64 {
        self.base
    }
    pub const fn successor(&self) -> u64 {
        self.successor
    }
    /// Candidate data only. Accepted export is explicitly capture_forward.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = format!(
            "{VERSION}\ndoc={}\nschema={SCHEMA}\nprofile={CORE_VALIDATION_PROFILE}\nbase={}\nsuccessor={}\nforward={}\n",
            self.document,
            self.base,
            self.successor,
            self.forward.len()
        );
        for step in &self.forward {
            step.encode(&mut out);
        }
        writeln!(&mut out, "inverse={}", self.inverse.len()).unwrap();
        for step in &self.inverse {
            step.encode(&mut out);
        }
        out.into_bytes()
    }
    pub fn decode(raw: &[u8]) -> Result<Self, Refusal> {
        if raw.is_empty() || raw.len() > MAX_FRAME {
            return Err(Refusal::FrameExtent);
        }
        if !raw.is_ascii()
            || raw.contains(&b'\r')
            || !raw.ends_with(b"\n")
            || raw.ends_with(b"\n\n")
        {
            return Err(Refusal::InvalidFrame);
        }
        let text = std::str::from_utf8(raw).map_err(|_| Refusal::InvalidFrame)?;
        let mut lines = text
            .strip_suffix('\n')
            .ok_or(Refusal::InvalidFrame)?
            .split('\n');
        if lines.next() != Some(VERSION) {
            return Err(Refusal::UnsupportedVersion);
        }
        let document = field(&mut lines, "doc=")?;
        if !valid_id(document) {
            return Err(Refusal::InvalidIdentity);
        }
        if field(&mut lines, "schema=")? != SCHEMA {
            return Err(Refusal::UnsupportedSchema);
        }
        if field(&mut lines, "profile=")? != CORE_VALIDATION_PROFILE {
            return Err(Refusal::UnsupportedProfile);
        }
        let base = decimal(field(&mut lines, "base=")?, Refusal::RevisionRange)?;
        let successor = decimal(field(&mut lines, "successor=")?, Refusal::RevisionRange)?;
        validate_revisions(base, successor)?;
        let amount = decimal(field(&mut lines, "forward=")?, Refusal::OperationLimit)?;
        if !(1..=MAX_STEPS as u64).contains(&amount) {
            return Err(Refusal::OperationLimit);
        }
        let mut forward = Vec::with_capacity(amount as usize);
        for _ in 0..amount {
            forward.push(parse_step(lines.next().ok_or(Refusal::InvalidFrame)?)?);
        }
        validate_forward(&forward)?;
        let inverse_amount = decimal(
            field(&mut lines, "inverse=").map_err(|_| Refusal::IncompleteInverse)?,
            Refusal::IncompleteInverse,
        )
        .map_err(|_| Refusal::IncompleteInverse)?;
        if inverse_amount != amount {
            return Err(Refusal::IncompleteInverse);
        }
        let mut inverse = Vec::with_capacity(amount as usize);
        for _ in 0..amount {
            inverse.push(
                parse_step(lines.next().ok_or(Refusal::IncompleteInverse)?)
                    .map_err(|_| Refusal::IncompleteInverse)?,
            );
        }
        if lines.next().is_some() {
            return Err(Refusal::InvalidFrame);
        }
        let plan = Self::new(document, base, successor, forward, inverse)?;
        if plan.canonical_bytes() != raw {
            return Err(Refusal::InvalidFrame);
        }
        Ok(plan)
    }
    /// An ordinary proposal from the explicitly present pair. No old owner
    /// lineage or private history. The new frame has its own complete reverse
    /// revision feasibility requirement.
    pub fn inverse_as_ordinary(&self) -> Result<Self, Refusal> {
        let successor = self
            .successor
            .checked_add(1)
            .ok_or(Refusal::RevisionRange)?;
        Self::new(
            &self.document,
            self.successor,
            successor,
            self.inverse.clone(),
            self.forward.clone(),
        )
    }
}
fn field<'a>(lines: &mut impl Iterator<Item = &'a str>, prefix: &str) -> Result<&'a str, Refusal> {
    lines
        .next()
        .and_then(|s| s.strip_prefix(prefix))
        .ok_or(Refusal::InvalidFrame)
}
fn decimal(s: &str, overflow: Refusal) -> Result<u64, Refusal> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(Refusal::InvalidFrame);
    }
    s.parse().map_err(|_| overflow)
}
fn write_hex(out: &mut String, raw: &[u8]) {
    for b in raw {
        write!(out, "{b:02x}").unwrap();
    }
}
fn parse_hex(s: &str) -> Result<String, Refusal> {
    if s.len() > MAX_TEXT * 2 || !s.len().is_multiple_of(2) {
        return Err(Refusal::InvalidText);
    }
    fn nibble(b: u8) -> Result<u8, Refusal> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            _ => Err(Refusal::InvalidText),
        }
    }
    let mut raw = Vec::with_capacity(s.len() / 2);
    for chunk in s.as_bytes().as_chunks::<2>().0 {
        raw.push(nibble(chunk[0])? * 16 + nibble(chunk[1])?);
    }
    String::from_utf8(raw).map_err(|_| Refusal::InvalidText)
}
fn parse_level(s: &str) -> Result<u8, Refusal> {
    if s.len() != 1 {
        return Err(Refusal::InvalidLevel);
    }
    match s.as_bytes()[0] {
        b'1'..=b'6' => Ok(s.as_bytes()[0] - b'0'),
        _ => Err(Refusal::InvalidLevel),
    }
}
fn parse_step(line: &str) -> Result<Step, Refusal> {
    let mut fields = line.split('|');
    let kind = fields.next().ok_or(Refusal::InvalidFrame)?;
    if kind != "T" && kind != "H" {
        return Err(Refusal::UnsupportedOperation);
    }
    let id = fields.next().ok_or(Refusal::InvalidFrame)?;
    let old = fields.next().ok_or(Refusal::InvalidFrame)?;
    let new = fields.next().ok_or(Refusal::InvalidFrame)?;
    if fields.next().is_some() {
        return Err(Refusal::InvalidFrame);
    }
    if !valid_id(id) {
        return Err(Refusal::InvalidIdentity);
    }
    let step = if kind == "T" {
        Step::Text {
            id: id.into(),
            old: parse_hex(old)?,
            new: parse_hex(new)?,
        }
    } else {
        Step::Heading {
            id: id.into(),
            old: parse_level(old)?,
            new: parse_level(new)?,
        }
    };
    step.validate()?;
    Ok(step)
}

fn view_bound(v: &GuardedSnapshotView) -> Result<(), Refusal> {
    if v.blocks().len() > MAX_VIEW_BLOCKS || v.root_child_ids().len() > MAX_VIEW_BLOCKS {
        return Err(Refusal::ViewLimit);
    }
    let mut total = 0usize;
    for b in v.blocks() {
        if b.child_ids().len() > MAX_VIEW_BLOCKS {
            return Err(Refusal::ViewLimit);
        }
        if let Some(r) = b.rich_text() {
            if r.text().len() > MAX_TEXT || r.runs().len() > MAX_VIEW_RUNS {
                return Err(Refusal::ViewLimit);
            }
            total = total
                .checked_add(r.text().len())
                .filter(|x| *x <= MAX_VIEW_TEXT)
                .ok_or(Refusal::ViewLimit)?;
        }
    }
    Ok(())
}
fn same_identity(v: &GuardedSnapshotView, t: &Trace) -> bool {
    v.model().document_id().as_str() == t.document
        && v.schema_identity().id() == "solace.review-core"
        && v.schema_identity().version() == 1
        && v.validation_profile() == CORE_VALIDATION_PROFILE
        && v.revision() == Revision::from_bridge_v1_bytes(t.base.to_le_bytes())
}
fn exact_model(a: &GuardedSnapshotView, b: &GuardedSnapshotView) -> bool {
    a.root_child_ids()==b.root_child_ids()&&a.blocks().len()==b.blocks().len()
    &&a.blocks().iter().zip(b.blocks()).all(|(x,y)|{
        x.id()==y.id()&&x.block_type()==y.block_type()&&x.properties()==y.properties()
        &&x.child_ids()==y.child_ids()&&x.rich_text()==y.rich_text()
        &&matches!((a.model().parent_of(x.id()),b.model().parent_of(y.id())),(Ok(pa),Ok(pb)) if pa==pb)
    })
}
fn prepare(
    owner: &GuardedTransactionSession,
    witness: &GuardedSnapshotView,
    trace: &Trace,
) -> Result<Vec<Operation>, Refusal> {
    let view = owner.view();
    // Only caller-selected actual owner and independently admitted witness.
    if !same_identity(&view, trace) || !same_identity(witness, trace) {
        return Err(Refusal::WrongBase);
    }
    view_bound(&view)?;
    view_bound(witness)?;
    if !exact_model(&view, witness) {
        return Err(Refusal::WitnessMismatch);
    }
    owner.verify_associations().map_err(Refusal::Native)?;
    // Distinct targets make a complete preflight possible without emulating edits.
    let mut operations = Vec::with_capacity(trace.forward.len());
    for step in &trace.forward {
        let target = BlockId::new(step.id()).map_err(|_| Refusal::InvalidIdentity)?;
        let b = view
            .model()
            .lookup(&target)
            .map_err(|_| Refusal::TargetMissing)?;
        match step {
            Step::Text { old, new, .. } => {
                let r = b.rich_text().ok_or(Refusal::TargetKind)?;
                if !r.runs().is_empty() {
                    return Err(Refusal::MarkedTarget);
                }
                if r.text() != old {
                    return Err(Refusal::TargetMismatch);
                }
                operations.push(Operation::ReplaceText {
                    target,
                    start_byte: 0,
                    end_byte: old.len() as i64,
                    text: new.clone(),
                });
            }
            Step::Heading { old, new, .. } => {
                let BlockProperties::Heading { level } = b.properties() else {
                    return Err(Refusal::TargetKind);
                };
                if level.get() != *old {
                    return Err(Refusal::TargetMismatch);
                }
                operations.push(Operation::UpdateProperties {
                    target,
                    patch: vec![PropertyChange::Set {
                        key: "level".into(),
                        value: PropertyValue::Integer(i64::from(*new)),
                    }],
                });
            }
        }
    }
    Ok(operations)
}
fn exact_effects(t: &CommittedTransition, trace: &Trace) -> bool {
    t.document_id().as_str() == trace.document
        && t.base_revision() == Revision::from_bridge_v1_bytes(trace.base.to_le_bytes())
        && t.revision() == Revision::from_bridge_v1_bytes(trace.successor.to_le_bytes())
        && t.history_replay().is_none()
        && t.effects().len() == trace.forward.len()
        && t.effects()
            .iter()
            .zip(&trace.forward)
            .enumerate()
            .all(|(index, (a, s))| {
                a.operation_index == index
                    && match (&a.effect, s) {
                        (
                            OperationEffect::TextSplice {
                                id,
                                start_byte,
                                end_byte,
                                inserted_text,
                            },
                            Step::Text {
                                id: target,
                                old,
                                new,
                            },
                        ) => {
                            id.as_str() == target
                                && *start_byte == 0
                                && *end_byte == old.len() as i64
                                && inserted_text == new
                        }
                        (
                            OperationEffect::Properties { id, entries },
                            Step::Heading {
                                id: target, new, ..
                            },
                        ) => {
                            id.as_str() == target
                                && entries.as_slice()
                                    == [("level".into(), PropertyValue::Integer(i64::from(*new)))]
                        }
                        _ => false,
                    }
            })
}
fn apply_candidate(
    owner: &mut GuardedTransactionSession,
    witness: &GuardedSnapshotView,
    trace: &Trace,
) -> Result<Arc<CommittedTransition>, Refusal> {
    let operations = prepare(owner, witness, trace)?;
    let batch = TransactionBatch {
        context: owner.context(),
        operations,
    };
    // Exactly one genuine existing guarded native dispatch. No private
    // history export, arbitrary context reconstruction, simulation or repair.
    match owner.apply(batch).map_err(Refusal::Native)? {
        TransactionOutcome::Changed(actual) => {
            // A research invariant assertion, not a recoverable post-commit
            // refusal or rollback promise.
            assert!(
                exact_effects(&actual, trace),
                "actual native transition differs from the admitted paired descriptor"
            );
            Ok(actual)
        }
        TransactionOutcome::NoChange { .. } => Err(Refusal::UnexpectedNativeOutcome),
    }
}
pub struct AcceptedTrace {
    pub frame: Vec<u8>,
    pub transition: Arc<CommittedTransition>,
}
/// Export only the bounded descriptor proven by this actual Changed result.
pub fn capture_forward(
    owner: &mut GuardedTransactionSession,
    witness: &GuardedSnapshotView,
    trace: &Trace,
) -> Result<AcceptedTrace, Refusal> {
    let transition = apply_candidate(owner, witness, trace)?;
    Ok(AcceptedTrace {
        frame: trace.canonical_bytes(),
        transition,
    })
}
pub fn replay(
    owner: &mut GuardedTransactionSession,
    witness: &GuardedSnapshotView,
    raw: &[u8],
) -> Result<Arc<CommittedTransition>, Refusal> {
    let trace = Trace::decode(raw)?;
    apply_candidate(owner, witness, &trace)
}
