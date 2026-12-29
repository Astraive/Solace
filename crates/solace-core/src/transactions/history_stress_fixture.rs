//! CORE-031 native history stress witness, freshly reconstructed from an
//! independently authored fixed TSV. This unit is child of transactions
//! solely to see actual private retirement/retention metadata without new
//! production API. No alternate engine, fake history, timing or durability.
use super::{
    CommittedTransition, HistoryDirection, HistoryGroupInfo, HistoryIntent, HistorySummary,
    Operation, OutboundGap, TransactionBatch, TransactionContext, TransactionError,
    TransactionOutcome, TransactionSession, UndoOutcome,
};
use crate::{
    Revision,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::ChangeSetUnavailable,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    property_edits::PropertyChange,
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionProjection, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    undo::FixtureRetainedGroup,
};
use std::{collections::BTreeMap, sync::Arc};

const LITERALS: &str =
    include_str!("../../../../tests/fixtures/core/history-stress/history-stress-literals-v1.tsv");
const HEADER: &str = "step\tphase\toutcome\tinput\trevision\tchar\tbold\theading_level\tparent\tselection_block\tselection_byte\tselection_affinity\tundo_count\tredo_count\tcombined_count\tundo_oldest\tundo_top\tredo_oldest\tredo_top\tevicted_through\tcreated\ttransferred\tredo_cleared\twhole_groups_evicted\tdiagnostic_class\tdiagnostic_reason\tdiagnostic_index\taccepted_transitions\tunchanged_checkpoint\tsame_group_and_charge_required\tprefix_stop_ids\tobserver_stop_after_accept";
const MAX_GROUPS: usize = 100;
const MAX_BYTES: usize = 8_388_608;
const ROWS: usize = 610;
const FINAL_REVISION: usize = 536;
const FINAL_GROUPS_CREATED: usize = 224;

fn bid(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn parent(s: &str) -> Parent {
    Parent::Block(bid(s))
}
fn plain(s: &str) -> RichText {
    RichText::try_new(s.into(), vec![]).unwrap()
}
fn emphasized(s: &str) -> RichText {
    RichText::try_new(s.into(), vec![MarkSpan::new(0, s.len(), Mark::Emphasis)]).unwrap()
}
fn group(id: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|id| bid(id)).collect(),
        text: None,
    }
}
fn text(id: &str, kind: &str, data: RichText, level: Option<i64>) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: kind.into(),
        child_ids: vec![],
        properties: level.map_or_else(Vec::new, |n| {
            vec![("level".into(), PropertyValue::Integer(n))]
        }),
        text: Some(data),
    }
}
fn expected_revision(order: usize) -> Revision {
    (0..order).fold(Revision::initial(), |r, _| r.checked_next().unwrap())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct State<'a> {
    glyph: &'a str,
    bold: bool,
    level: u8,
    parent: &'a str,
}
const INITIAL: State<'static> = State {
    glyph: "a",
    bold: false,
    level: 2,
    parent: "G1",
};
fn fixture() -> Arc<SchemaBoundSnapshot> {
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new("qa-history-long-doc").unwrap(),
            Revision::initial(),
            ["G1", "G2", "H1"].iter().map(|id| bid(id)).collect(),
            vec![
                text("P2", "paragraph", emphasized("keep"), None),
                group("G2", &["P2"]),
                text("H1", "heading", plain("heading"), Some(2)),
                group("G1", &["P1"]),
                text("P1", "paragraph", emphasized("a"), None),
            ],
        )
        .unwrap()
        .snapshot()
}
struct Row<'a> {
    c: [&'a str; 32],
}
impl<'a> Row<'a> {
    fn parse(line: &'a str) -> Self {
        Self {
            c: line.split('\t').collect::<Vec<_>>().try_into().unwrap(),
        }
    }
    fn n(&self, i: usize) -> usize {
        self.c[i].parse().unwrap()
    }
    fn list(&self, i: usize) -> Vec<&'a str> {
        if self.c[i] == "-" {
            vec![]
        } else {
            self.c[i].split(',').collect()
        }
    }
    fn state(&self) -> State<'a> {
        State {
            glyph: self.c[5],
            bold: self.n(6) == 1,
            level: self.c[7].parse().unwrap(),
            parent: self.c[8],
        }
    }
    fn orders(&self, values: &[&str], oldest: usize, top: usize) {
        assert_eq!(values.first().copied().unwrap_or("-"), self.c[oldest]);
        assert_eq!(values.last().copied().unwrap_or("-"), self.c[top]);
    }
}
fn assert_context(got: &TransactionContext, want: &TransactionContext) {
    assert!(got.same_lineage(want));
    assert_eq!(got.document_id, want.document_id);
    assert_eq!(got.schema_identity, want.schema_identity);
    assert_eq!(got.validation_profile, want.validation_profile);
    assert_eq!(got.base_revision, want.base_revision);
}
fn caret(ctx: &TransactionContext) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        ctx.clone(),
        bid("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, 1),
        Affinity::After,
    ))
}
fn assert_selection(projection: &SelectionProjection, current: &TransactionContext) {
    assert_context(projection.context(), current);
    let SelectionMapping::MappedCaret(endpoint) = projection.mapping() else {
        panic!("expected exact stable mapped caret");
    };
    assert_eq!(endpoint.block_id().as_str(), "P1");
    assert_eq!(endpoint.byte_offset(), 1);
    assert_eq!(endpoint.boundary().utf16_code_unit(), 1);
    assert_eq!(endpoint.boundary().grapheme_ordinal(), 1);
    assert_eq!(endpoint.affinity(), Affinity::After);
    assert!(!endpoint.adjusted());
    assert_eq!(endpoint.last_mechanical_byte(), 1);
}
fn assert_runs(block: &Block, expected: &[(usize, usize, &[Mark])]) {
    let rich = block.rich_text().expect("known text block");
    let actual: Vec<_> = rich
        .runs()
        .iter()
        .map(|r| {
            (
                r.start_byte(),
                r.end_byte(),
                r.marks().iter().collect::<Vec<_>>(),
            )
        })
        .collect();
    let want: Vec<_> = expected
        .iter()
        .map(|(a, b, m)| (*a, *b, m.to_vec()))
        .collect();
    assert_eq!(actual, want);
}
fn assert_model(s: &SchemaBoundSnapshot, want: State<'_>, rev: usize) {
    assert_eq!(s.revision(), expected_revision(rev));
    assert_eq!(s.model().document_id().as_str(), "qa-history-long-doc");
    assert_eq!(
        s.schema_identity(),
        &SchemaIdentity::new("solace.review-core", 1).unwrap()
    );
    assert_eq!(s.validation_profile(), CORE_VALIDATION_PROFILE);
    let roots: Vec<_> = s.root_child_ids().iter().map(BlockId::as_str).collect();
    assert_eq!(roots, ["G1", "G2", "H1"]);
    let ids: Vec<_> = s.blocks().iter().map(|b| b.id().as_str()).collect();
    let expected_order = if want.parent == "G1" {
        ["G1", "P1", "G2", "P2", "H1"]
    } else {
        assert_eq!(want.parent, "G2");
        ["G1", "G2", "P1", "P2", "H1"]
    };
    assert_eq!(ids, expected_order);
    use Mark::{Bold, Emphasis};
    for block in s.blocks() {
        let id = block.id().as_str();
        let children: Vec<_> = block.child_ids().iter().map(BlockId::as_str).collect();
        let p = s.model().parent_of(block.id()).unwrap();
        match id {
            "G1" | "G2" => {
                assert_eq!(p, &Parent::Root);
                assert_eq!(block.block_type(), BlockType::Group);
                assert_eq!(block.properties(), BlockProperties::Empty);
                assert!(block.text().is_none() && block.rich_text().is_none());
                let expected = match (id, want.parent) {
                    ("G1", "G1") => vec!["P1"],
                    ("G1", "G2") => vec![],
                    ("G2", "G1") => vec!["P2"],
                    ("G2", "G2") => vec!["P1", "P2"],
                    _ => unreachable!(),
                };
                assert_eq!(children, expected);
            }
            "P1" => {
                assert_eq!(p, &parent(want.parent));
                assert_eq!(block.block_type(), BlockType::Paragraph);
                assert_eq!(block.properties(), BlockProperties::Empty);
                assert!(children.is_empty());
                assert_eq!(block.text(), Some(want.glyph));
                if want.bold {
                    assert_runs(block, &[(0, 1, &[Bold, Emphasis])]);
                } else {
                    assert_runs(block, &[(0, 1, &[Emphasis])]);
                }
            }
            "P2" => {
                assert_eq!(p, &parent("G2"));
                assert_eq!(block.block_type(), BlockType::Paragraph);
                assert_eq!(block.properties(), BlockProperties::Empty);
                assert!(children.is_empty());
                assert_eq!(block.text(), Some("keep"));
                assert_runs(block, &[(0, 4, &[Emphasis])]);
            }
            "H1" => {
                assert_eq!(p, &Parent::Root);
                assert_eq!(block.block_type(), BlockType::Heading);
                assert_eq!(
                    block.properties(),
                    BlockProperties::Heading {
                        level: HeadingLevel::new(want.level).unwrap()
                    }
                );
                assert!(children.is_empty());
                assert_eq!(block.text(), Some("heading"));
                assert_runs(block, &[]);
            }
            _ => panic!("unexpected block"),
        }
    }
}
fn operations(input: &str) -> Vec<Operation> {
    input
        .split(';')
        .map(|token| {
            let f: Vec<_> = token.split(':').collect();
            match f.as_slice() {
                ["text", id, a, b, g] => Operation::ReplaceText {
                    target: bid(id),
                    start_byte: a.parse().unwrap(),
                    end_byte: b.parse().unwrap(),
                    text: (*g).into(),
                },
                ["mark", id, a, b, mark, action] => Operation::EditMark {
                    target: bid(id),
                    start_byte: a.parse().unwrap(),
                    end_byte: b.parse().unwrap(),
                    mark: (*mark).into(),
                    action: match *action {
                        "apply" => MarkEditAction::Apply,
                        "remove" => MarkEditAction::Remove,
                        _ => panic!("invalid fixture mark action"),
                    },
                },
                ["prop", id, key, value] => Operation::UpdateProperties {
                    target: bid(id),
                    patch: vec![PropertyChange::Set {
                        key: (*key).into(),
                        value: PropertyValue::Integer(value.parse().unwrap()),
                    }],
                },
                ["move", id, p, index] => Operation::Move {
                    target: MoveTarget::Block(bid(id)),
                    parent: parent(p),
                    index: index.parse().unwrap(),
                },
                ["insert", p, index, id, "paragraph", value] => Operation::Insert {
                    parent: parent(p),
                    index: index.parse().unwrap(),
                    block: Block::paragraph(bid(id), (*value).into()),
                },
                _ => panic!("unknown fixture operation"),
            }
        })
        .collect()
}

// Independent arithmetic from accepted history-record-accounting.md,
// restricted to the literal fixture's known five rows, no engine values.
// Stable ID length 2: 6 bytes; before+after optional-row pair adds 8.
// P1 block = ID6 + tags2 + child list4 + rich option1 + text5 + run
// count4 + interval16 + mark-set count1 + one/two marks => 40/41.
// H1 block = 6+2+1(level)+4+1+11(text)+4 = 29.
// Group = ID6+tags2+list4+6 per child+rich option1.
fn p1_charge(s: State<'_>) -> usize {
    40 + usize::from(s.bold)
}
fn group_charge(id: &str, s: State<'_>) -> usize {
    13 + 6 * if id == "G1" {
        usize::from(s.parent == "G1")
    } else {
        1 + usize::from(s.parent == "G2")
    }
}
fn independently_charge_group<'a>(before: State<'a>, row: &Row<'a>) -> usize {
    let mut state = before;
    let mut charge = 15 + 2 * (1 + 6 + 18) + 28; // group header, both carets, original tx header
    for token in row.c[3].split(';') {
        let f: Vec<_> = token.split(':').collect();
        let mut next = state;
        let directional = match f.as_slice() {
            ["text", "P1", "0", "1", glyph] => {
                next.glyph = glyph;
                assert_ne!(state.glyph, next.glyph);
                5 + 8 + p1_charge(state) + p1_charge(next)
            }
            ["mark", "P1", "0", "1", "bold", action] => {
                next.bold = *action == "apply";
                assert_ne!(state.bold, next.bold);
                5 + 8 + p1_charge(state) + p1_charge(next)
            }
            ["prop", "H1", "level", level] => {
                next.level = level.parse().unwrap();
                assert_ne!(state.level, next.level);
                5 + 8 + 29 + 29
            }
            ["move", "P1", p, "0"] => {
                next.parent = p;
                assert_ne!(state.parent, next.parent);
                5 + 8
                    + p1_charge(state)
                    + p1_charge(next)
                    + 8
                    + group_charge("G1", state)
                    + group_charge("G1", next)
                    + 8
                    + group_charge("G2", state)
                    + group_charge("G2", next)
            }
            _ => panic!("unexpected accepted fixture command"),
        };
        charge += 2 * directional;
        state = next;
    }
    assert_eq!(state, row.state());
    charge
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Meta {
    rev: Revision,
    charge: usize,
    identity: usize,
}
fn metadata(queue: &std::collections::VecDeque<Arc<CommittedTransition>>) -> Vec<Meta> {
    queue
        .iter()
        .map(|r| Meta {
            rev: r.revision(),
            charge: r.handoff_charge().expect("bounded retained record"),
            identity: Arc::as_ptr(r) as usize,
        })
        .collect()
}
#[derive(Debug, Eq, PartialEq)]
struct Memory {
    groups: (Vec<FixtureRetainedGroup>, Vec<FixtureRetainedGroup>),
    summary: HistorySummary,
    intake: Vec<Meta>,
    intake_charge: usize,
    intake_barrier: Option<Revision>,
    intake_eviction: Option<Revision>,
    outbound: Vec<Meta>,
    outbound_charge: usize,
    gap: Option<OutboundGap>,
}
fn memory(s: &TransactionSession) -> Memory {
    Memory {
        groups: s.undo_history.fixture_retained_views(),
        summary: s.history_summary(),
        intake: metadata(s.history_handoffs().entries()),
        intake_charge: s.history_handoffs().byte_charge(),
        intake_barrier: s.history_handoffs().barrier(),
        intake_eviction: s.history_handoffs().evicted_through(),
        outbound: metadata(s.outbound_handoffs().entries()),
        outbound_charge: s.outbound_handoffs().byte_charge(),
        gap: s.outbound_handoffs().gap(),
    }
}
fn check_metadata(m: &Memory, revision: usize) {
    let count = revision.min(MAX_GROUPS);
    assert_eq!(m.intake.len(), count);
    assert_eq!(
        m.intake_charge,
        m.intake.iter().map(|x| x.charge).sum::<usize>()
    );
    assert!(m.intake_charge <= MAX_BYTES);
    assert_eq!(m.intake_barrier, None);
    assert_eq!(
        m.intake_eviction,
        (revision > MAX_GROUPS).then(|| expected_revision(revision - MAX_GROUPS))
    );
    for (i, actual) in m.intake.iter().enumerate() {
        assert_eq!(actual.rev, expected_revision(revision - count + i + 1));
    }
    if revision <= MAX_GROUPS {
        assert_eq!(m.outbound, m.intake);
        assert_eq!(m.outbound_charge, m.intake_charge);
        assert_eq!(m.gap, None);
    } else {
        assert!(m.outbound.is_empty());
        assert_eq!(m.outbound_charge, 0);
        let gap = m.gap.expect("actual unacknowledged transition gap");
        assert_eq!(gap.from_revision(), Revision::initial());
        assert_eq!(gap.latest_revision(), expected_revision(revision));
    }
}

#[derive(Clone, Copy, Debug)]
struct GroupWitness {
    actual: FixtureRetainedGroup,
    rev: usize,
    charge: usize,
}
#[derive(Default)]
struct Expected<'a> {
    undo: Vec<&'a str>,
    redo: Vec<&'a str>,
    witnesses: BTreeMap<&'a str, GroupWitness>,
    evicted: Option<Revision>,
}
impl<'a> Expected<'a> {
    fn advance(&mut self, row: &Row<'a>, before: State<'a>, actual: &Memory) {
        if row.c[20] != "-" {
            assert_eq!(self.redo, row.list(22));
            self.redo.clear();
            let id = row.c[20];
            assert_eq!(id, format!("C{:04}", self.witnesses.len() + 1));
            let charge = independently_charge_group(before, row);
            let info = HistoryGroupInfo {
                first_revision: expected_revision(row.n(4)),
                last_revision: expected_revision(row.n(4)),
                transactions: 1,
                logical_bytes: charge,
            };
            let newest = *actual.groups.0.last().expect("actual new group");
            assert_eq!(newest.info, info);
            assert!(
                self.witnesses
                    .insert(
                        id,
                        GroupWitness {
                            actual: newest,
                            rev: row.n(4),
                            charge
                        }
                    )
                    .is_none()
            );
            self.undo.push(id);
            let evicted = row.list(23);
            for retired in evicted {
                assert_eq!(self.undo.len(), MAX_GROUPS + 1);
                assert_eq!(self.undo.remove(0), retired);
                self.evicted = Some(expected_revision(self.witnesses[retired].rev));
            }
        } else if row.c[21] != "-" {
            let id = row.c[21];
            assert_eq!(row.n(29), 1);
            let (source, dest) = match row.c[3] {
                "undo" => (&mut self.undo, &mut self.redo),
                "redo" => (&mut self.redo, &mut self.undo),
                _ => panic!("transfer input"),
            };
            assert_eq!(source.pop(), Some(id));
            dest.push(id);
        }
        assert_eq!((self.undo.len(), self.redo.len()), (row.n(12), row.n(13)));
        assert_eq!(self.undo.len() + self.redo.len(), row.n(14));
        row.orders(&self.undo, 15, 16);
        row.orders(&self.redo, 17, 18);
        assert_eq!(
            actual
                .groups
                .0
                .iter()
                .map(|g| g.nonowning_identity)
                .collect::<Vec<_>>(),
            self.undo
                .iter()
                .map(|id| self.witnesses[id].actual.nonowning_identity)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            actual
                .groups
                .1
                .iter()
                .map(|g| g.nonowning_identity)
                .collect::<Vec<_>>(),
            self.redo
                .iter()
                .map(|id| self.witnesses[id].actual.nonowning_identity)
                .collect::<Vec<_>>()
        );
        for (list, got) in [
            (&self.undo, &actual.groups.0),
            (&self.redo, &actual.groups.1),
        ] {
            assert_eq!(list.len(), got.len());
            for (id, actual_group) in list.iter().zip(got) {
                let expected = self.witnesses[id];
                assert_eq!(*actual_group, expected.actual);
                assert_eq!(actual_group.info.logical_bytes, expected.charge);
            }
        }
        let expected_charge = self
            .undo
            .iter()
            .chain(&self.redo)
            .map(|id| self.witnesses[id].charge)
            .sum::<usize>();
        assert_eq!(actual.summary.logical_bytes, expected_charge);
        assert_eq!(
            (actual.summary.undo_groups, actual.summary.redo_groups),
            (self.undo.len(), self.redo.len())
        );
        assert_eq!(actual.summary.evicted_through, self.evicted);
        assert_eq!(
            self.evicted,
            row.list(19)
                .first()
                .map(|id| expected_revision(self.witnesses[id].rev))
        );
        assert_eq!(actual.summary.barrier, None);
        assert!(!actual.summary.typing_active);
        assert!(row.n(14) <= MAX_GROUPS && expected_charge <= MAX_BYTES);
    }
}

fn apply(
    s: &mut TransactionSession,
    selection: &SelectionProjection,
    ops: Vec<Operation>,
) -> Result<crate::selection_mapping::SelectionTransactionOutcome, TransactionError> {
    let context = s.context();
    let request = selection
        .request_for_context(&context)
        .expect("exact current mapped caret");
    s.apply_with_history(
        TransactionBatch {
            context,
            operations: ops,
        },
        request,
        HistoryIntent::Command,
    )
}

// Observation progress (test harness only): prefix never qualifies as
// Complete merely because a command was accepted, even when all raw rows
// were seen. The manifest's complete assertion is logically separate.
struct Progress {
    steps: usize,
    complete: bool,
    prefix_stops: usize,
    final_validated: bool,
}
impl Progress {
    fn finish(&mut self) -> Result<(), &'static str> {
        if self.steps != ROWS || self.prefix_stops != 20 || !self.final_validated {
            return Err("incomplete fixture");
        }
        self.complete = true;
        Ok(())
    }
    fn prefix(&mut self, label: &str) {
        assert!(!self.complete);
        self.prefix_stops += 1;
        // Even the stop after all rows remains incomplete until the
        // separate final acceptance assertions below are sealed.
        assert_eq!(self.finish(), Err("incomplete fixture"));
        assert!(!self.complete);
        println!("CORE031 PrefixNotComplete {} steps={}", label, self.steps);
    }
}

#[test]
fn native_long_history_exact_fixture() {
    let mut lines = LITERALS.lines();
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<_> = lines.map(Row::parse).collect();
    assert_eq!(rows.len(), ROWS);
    let mut session = TransactionSession::new(fixture());
    let origin = session.context();
    let mut selection = session.resolve_selection(caret(&origin)).unwrap();
    assert_model(&session.snapshot(), INITIAL, 0);
    assert_selection(&selection, &origin);
    let mut state = INITIAL;
    let mut order = Expected::default();
    let mut progress = Progress {
        steps: 0,
        complete: false,
        prefix_stops: 0,
        final_validated: false,
    };
    let mut counters = [0usize; 5]; // changed, reject, nochange, empty, not submitted
    let mut old_views = vec![(session.revisioned_snapshot(), INITIAL, 0usize)];
    let mut peak = (0usize, 0usize, 0usize);
    let memory0 = memory(&session);
    progress.prefix("prefix-before-first");
    assert_eq!(memory0, memory(&session));
    for row in &rows {
        let step = row.n(0);
        assert_eq!(step, progress.steps);
        assert_eq!((row.c[9], row.n(10), row.c[11]), ("P1", 1, "after"));
        let previous = session.snapshot();
        let pre_context = session.context();
        let pre_memory = memory(&session);
        let retired_before = Arc::clone(&session.retired_ids);
        let previous_selection = selection.mapping().clone();
        let mut accepted = None;
        match row.c[2] {
            "Changed" => {
                let result = if matches!(row.c[3], "undo" | "redo") {
                    let direction = if row.c[3] == "undo" {
                        HistoryDirection::Undo
                    } else {
                        HistoryDirection::Redo
                    };
                    let outcome = if direction == HistoryDirection::Undo {
                        session.undo(pre_context.clone())
                    } else {
                        session.redo(pre_context.clone())
                    }
                    .unwrap();
                    let UndoOutcome::Restored(result) = outcome else {
                        panic!("actual retained group expected")
                    };
                    let TransactionOutcome::Changed(t) = result.transaction() else {
                        panic!("actual replay changed receipt")
                    };
                    let replay = t.history_replay().expect("specialized real replay");
                    assert_eq!(replay.direction(), direction);
                    assert_eq!(replay.transaction_count(), 1);
                    assert!(replay.record_count() >= 1 && replay.record_count() <= 2);
                    assert!(t.effects().is_empty());
                    assert!(matches!(
                        t.change_set(),
                        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
                    ));
                    result
                } else {
                    let ops = operations(row.c[3]);
                    let count = ops.len();
                    let result = apply(&mut session, &selection, ops).unwrap();
                    let TransactionOutcome::Changed(t) = result.transaction() else {
                        panic!("actual ordinary accepted")
                    };
                    assert_eq!(t.effects().len(), count);
                    assert!(t.change_set().is_ok());
                    assert!(t.history_replay().is_none());
                    for (i, effect) in t.effects().iter().enumerate() {
                        assert_eq!(effect.operation_index, i);
                    }
                    result
                };
                let (actual, new_selection) = result.into_parts();
                let TransactionOutcome::Changed(t) = actual else {
                    panic!("expected actual changed")
                };
                assert_context(t.context(), &pre_context);
                assert_eq!(t.base_revision(), pre_context.base_revision);
                assert_eq!(
                    t.revision(),
                    pre_context.base_revision.checked_next().unwrap()
                );
                assert_eq!(t.revision(), expected_revision(row.n(4)));
                assert!(!Arc::ptr_eq(&previous, &session.snapshot()));
                let latest = session.history_handoffs().entries().back().unwrap();
                assert!(Arc::ptr_eq(latest, &t));
                if row.n(4) <= MAX_GROUPS {
                    assert!(Arc::ptr_eq(
                        session.outbound_handoffs().entries().back().unwrap(),
                        &t
                    ));
                }
                selection = new_selection;
                accepted = Some(t);
                counters[0] += 1;
            }
            "Rejected" => {
                let result = apply(&mut session, &selection, operations(row.c[3]));
                let Err(TransactionError::Rejected(d)) = result else {
                    panic!("actual typed late rejection")
                };
                assert_eq!(
                    (d.class(), d.reason(), d.profile()),
                    (row.c[24], row.c[25], CORE_VALIDATION_PROFILE)
                );
                assert_eq!(d.operation_index(), Some(row.n(26)));
                assert_eq!(d.limit(), None);
                counters[1] += 1;
            }
            "NoChange" => {
                let result = apply(&mut session, &selection, operations(row.c[3])).unwrap();
                let TransactionOutcome::NoChange { context, revision } = result.transaction()
                else {
                    panic!("actual nochange")
                };
                assert_context(context, &pre_context);
                assert_eq!(*revision, pre_context.base_revision);
                assert_eq!(result.selection().mapping(), selection.mapping());
                selection = result.into_parts().1;
                counters[2] += 1;
            }
            "EmptyHistory" => {
                let result = match row.c[3] {
                    "undo" => session.undo(pre_context.clone()),
                    "redo" => session.redo(pre_context.clone()),
                    _ => panic!("empty direction"),
                }
                .unwrap();
                let UndoOutcome::EmptyHistory { context, barrier } = result else {
                    panic!("actual exhausted history")
                };
                assert_context(&context, &pre_context);
                assert_eq!(barrier, None);
                counters[3] += 1;
            }
            "InterruptedBeforeSubmit" => {
                let candidate = operations(row.c[3].strip_prefix("unsubmitted;").unwrap());
                assert!(!candidate.is_empty());
                drop(candidate); // deliberately no submission
                counters[4] += 1;
            }
            _ => panic!("unknown fixture outcome"),
        }
        assert_eq!(usize::from(accepted.is_some()), row.n(27));
        assert_eq!(usize::from(accepted.is_none()), row.n(28));
        if accepted.is_none() {
            assert!(Arc::ptr_eq(&previous, &session.snapshot()));
            assert_context(&session.context(), &pre_context);
            assert_eq!(pre_memory, memory(&session));
            assert!(Arc::ptr_eq(&retired_before, &session.retired_ids));
            assert_eq!(&previous_selection, selection.mapping());
        }
        // The fixture creates no accepted deletion; a rejected duplicate never
        // retires a live or unsubmitted identity. Direct actual membership.
        assert_eq!(*retired_before, *session.retired_ids);
        assert!(session.retired_ids.is_empty());
        assert!(session.context().same_lineage(&origin));
        assert_model(&session.snapshot(), row.state(), row.n(4));
        assert_selection(&selection, &session.context());
        let post = memory(&session);
        check_metadata(&post, row.n(4));
        order.advance(row, state, &post);
        assert_eq!(session.undo_top(), post.groups.0.last().map(|x| x.info));
        assert_eq!(session.redo_top(), post.groups.1.last().map(|x| x.info));
        peak.0 = peak.0.max(row.n(14));
        peak.1 = peak.1.max(post.summary.logical_bytes);
        if let Some(receipt) = accepted.as_ref() {
            peak.2 = peak.2.max(receipt.handoff_charge().unwrap());
        }
        state = row.state();
        progress.steps += 1;
        if matches!(step, 0 | 99 | 111 | 311) {
            old_views.push((session.revisioned_snapshot(), row.state(), row.n(4)));
        }
        for (old, old_state, rev) in &old_views {
            assert_model(old.view(), *old_state, *rev);
            assert_eq!(old.revision(), expected_revision(*rev));
            assert!(old.context().same_lineage(&origin));
        }
        for label in row.list(30) {
            // Genuine current capture re-read, exactly same known authority;
            // not a process-crash or unknown-outcome recovery claim.
            let capture = session.revisioned_snapshot();
            assert!(Arc::ptr_eq(capture.view(), &session.snapshot()));
            assert_context(capture.context(), &session.context());
            assert_model(capture.view(), row.state(), row.n(4));
            let stable = memory(&session);
            progress.prefix(label);
            assert_eq!(stable, memory(&session));
            assert_selection(&selection, capture.context());
        }
        if row.n(31) == 1 {
            assert_eq!(step, 111);
            assert!(accepted.is_some());
            let saved = session.revisioned_snapshot();
            let stable = memory(&session);
            // Observer interruption after known commit: re-read same current
            // authority while withholding following submission.
            let reread = session.revisioned_snapshot();
            assert!(Arc::ptr_eq(saved.view(), reread.view()));
            assert_context(saved.context(), reread.context());
            assert_eq!(stable, memory(&session));
            assert_model(reread.view(), row.state(), row.n(4));
        }
        println!(
            "CORE031 row={} phase={} result={} rev={} groups={} charge={}",
            step,
            row.c[1],
            row.c[2],
            row.n(4),
            row.n(14),
            post.summary.logical_bytes
        );
    }
    assert!(!progress.complete);
    assert_eq!(progress.prefix_stops, 20);
    assert_eq!(counters, [536, 32, 32, 2, 8]);
    assert_eq!(
        session.context().base_revision,
        expected_revision(FINAL_REVISION)
    );
    assert_eq!(order.witnesses.len(), FINAL_GROUPS_CREATED);
    assert_eq!(order.undo.len(), 100);
    assert!(order.redo.is_empty());
    assert_eq!(peak.0, MAX_GROUPS);
    assert_eq!(peak.1, 30_492);
    assert_eq!(session.history_summary().logical_bytes, 30_300);
    assert_eq!(progress.finish(), Err("incomplete fixture"));
    progress.final_validated = true;
    progress.finish().unwrap();
    assert!(progress.complete);
    println!(
        "CORE031 Complete actual_rows={} accepted={} groups_created={} prefixes={} peak_groups={} peak_logical_bytes={} max_actual_metadata_charge={}",
        progress.steps,
        counters[0],
        order.witnesses.len(),
        progress.prefix_stops,
        peak.0,
        peak.1,
        peak.2
    );
}
