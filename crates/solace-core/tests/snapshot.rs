//! Native CORE025 recovery against actual admitted committed transitions.
//! Reference replay here is a test-only ASCII/unmarked subset of CORE005,
//! not a production consumer, portable format or subscriber API.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaDefinition, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::{ChangeContinuityError, ChangeRecord, ChangeSetUnavailable},
    model::{BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    rich_text::{Mark, MarkSpan, RichText},
    snapshot::RevisionedSnapshot,
    transactions::{
        CommittedTransition, Operation, TransactionBatch, TransactionContext, TransactionError,
        TransactionOutcome, TransactionSession,
    },
};
use std::{collections::BTreeMap, sync::Arc};

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn revision(n: usize) -> Revision {
    (0..n).fold(Revision::initial(), |r, _| r.checked_next().unwrap())
}
fn ids(values: &[&str]) -> Vec<BlockId> {
    values.iter().map(|value| id(value)).collect()
}
fn group(name: &str, child_ids: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: ids(child_ids),
        text: None,
    }
}
fn para(name: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}
fn session(
    name: &str,
    n: usize,
    roots: &[&str],
    blocks: Vec<SchemaBlockInput>,
) -> TransactionSession {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let admitted = registry
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap()
        .admit_document(
            DocumentId::new(name).unwrap(),
            revision(n),
            ids(roots),
            blocks,
        )
        .unwrap()
        .snapshot();
    TransactionSession::new(admitted)
}
fn doc_d() -> TransactionSession {
    session(
        "doc-d",
        12,
        &["G", "H"],
        vec![
            para("C", "other"),
            group("H", &["C"]),
            para("B", "note"),
            group("G", &["A", "B"]),
            para("A", "ink"),
        ],
    )
}
fn replace(target: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte,
        end_byte,
        text: text.into(),
    }
}
fn move_to(target: &str, parent: &str, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(target)),
        parent: Parent::Block(id(parent)),
        index,
    }
}
fn changed(s: &mut TransactionSession, operations: Vec<Operation>) -> Arc<CommittedTransition> {
    let TransactionOutcome::Changed(event) = s
        .apply(TransactionBatch {
            context: s.context(),
            operations,
        })
        .unwrap()
    else {
        panic!("expected accepted actual transition");
    };
    event
}

// Independent plain fixture consumer. Holds an explicit read revision and
// isolated copied semantic model, and never derives continuity from IDs alone.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Record {
    children: Vec<String>,
    text: Option<String>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Projection {
    roots: Vec<String>,
    rows: BTreeMap<String, Record>,
}
impl Projection {
    fn capture(snapshot: &RevisionedSnapshot) -> Self {
        let view = snapshot.view();
        let rows = view
            .blocks()
            .iter()
            .map(|block| {
                assert_eq!(block.properties(), BlockProperties::Empty);
                assert!(
                    block
                        .rich_text()
                        .is_none_or(|text| text.runs().is_empty() && text.text().is_ascii())
                );
                (
                    block.id().as_str().to_owned(),
                    Record {
                        children: block
                            .child_ids()
                            .iter()
                            .map(|child| child.as_str().to_owned())
                            .collect(),
                        text: block.text().map(str::to_owned),
                    },
                )
            })
            .collect();
        Self {
            roots: view
                .root_child_ids()
                .iter()
                .map(|root| root.as_str().to_owned())
                .collect(),
            rows,
        }
    }
    fn children_mut(&mut self, parent: &Parent) -> Result<&mut Vec<String>, ReplayError> {
        match parent {
            Parent::Root => Ok(&mut self.roots),
            Parent::Block(id) => self
                .rows
                .get_mut(id.as_str())
                .filter(|row| row.text.is_none())
                .map(|row| &mut row.children)
                .ok_or(ReplayError::Mismatch),
        }
    }
    fn children(&self, parent: &Parent) -> Result<&[String], ReplayError> {
        match parent {
            Parent::Root => Ok(&self.roots),
            Parent::Block(id) => self
                .rows
                .get(id.as_str())
                .filter(|row| row.text.is_none())
                .map(|row| row.children.as_slice())
                .ok_or(ReplayError::Mismatch),
        }
    }
    fn subtree(&self, root: &BlockId) -> Result<Vec<String>, ReplayError> {
        let mut todo = vec![root.as_str().to_owned()];
        let mut seen = Vec::new();
        while let Some(next) = todo.pop() {
            if seen.contains(&next) {
                return Err(ReplayError::Mismatch);
            }
            let record = self.rows.get(&next).ok_or(ReplayError::Mismatch)?;
            todo.extend(record.children.iter().rev().cloned());
            seen.push(next);
        }
        Ok(seen)
    }
    fn record(&mut self, change: ChangeRecord<'_>) -> Result<(), ReplayError> {
        match change {
            ChangeRecord::TextSplice {
                id,
                start_byte,
                end_byte,
                inserted_text,
                mark_adjustments,
            } => {
                let text = self
                    .rows
                    .get_mut(id.as_str())
                    .and_then(|row| row.text.as_mut())
                    .ok_or(ReplayError::Mismatch)?;
                if !mark_adjustments.is_empty()
                    || !text.is_ascii()
                    || !inserted_text.is_ascii()
                    || text.get(start_byte..end_byte).is_none()
                {
                    return Err(ReplayError::Mismatch);
                }
                text.replace_range(start_byte..end_byte, inserted_text);
            }
            ChangeRecord::Move {
                id,
                old_parent,
                old_index,
                new_parent,
                new_index,
            } => {
                if self
                    .children(old_parent)?
                    .get(old_index)
                    .map(String::as_str)
                    != Some(id.as_str())
                    || !self.rows.contains_key(id.as_str())
                {
                    return Err(ReplayError::Mismatch);
                }
                if let Parent::Block(parent) = new_parent
                    && self
                        .subtree(id)?
                        .iter()
                        .any(|descendant| descendant == parent.as_str())
                {
                    return Err(ReplayError::Mismatch);
                }
                self.children_mut(old_parent)?.remove(old_index);
                let destination = self.children_mut(new_parent)?;
                if new_index > destination.len() {
                    return Err(ReplayError::Mismatch);
                }
                destination.insert(new_index, id.as_str().to_owned());
            }
            ChangeRecord::Delete {
                root_id,
                parent,
                index,
                removed_preorder,
            } => {
                if self.children(parent)?.get(index).map(String::as_str) != Some(root_id.as_str()) {
                    return Err(ReplayError::Mismatch);
                }
                let removed = self.subtree(root_id)?;
                if !removed
                    .iter()
                    .map(String::as_str)
                    .eq(removed_preorder.iter().map(BlockId::as_str))
                {
                    return Err(ReplayError::Mismatch);
                }
                self.children_mut(parent)?.remove(index);
                for id in removed {
                    self.rows.remove(&id);
                }
            }
            _ => return Err(ReplayError::Mismatch), // outside this test-only subset
        }
        Ok(())
    }
}
#[derive(Debug, Eq, PartialEq)]
enum ReplayError {
    Continuity(ChangeContinuityError),
    Mismatch,
    Stale,
    Resnapshot,
}
struct ReferenceConsumer {
    held: TransactionContext,
    model: Projection,
    stale: bool,
}
impl ReferenceConsumer {
    fn from_capture(snapshot: &RevisionedSnapshot) -> Self {
        Self {
            held: snapshot.context().clone(),
            model: Projection::capture(snapshot),
            stale: false,
        }
    }
    fn adopt(&mut self, snapshot: &RevisionedSnapshot) {
        *self = Self::from_capture(snapshot);
    }
    fn observe(&mut self, event: &CommittedTransition) -> Result<(), ReplayError> {
        let result = (|| {
            let changes = event.change_set().map_err(
                |ChangeSetUnavailable::SpecializedMappingRequiresResnapshot| {
                    ReplayError::Resnapshot
                },
            )?;
            changes
                .check_continuity(&self.held)
                .map_err(ReplayError::Continuity)?;
            if self.stale {
                return Err(ReplayError::Stale);
            }
            let mut staged = self.model.clone();
            for record in changes.records() {
                staged.record(record)?;
            }
            let mut next = changes.context().clone();
            next.base_revision = changes.revision();
            self.held = next;
            self.model = staged;
            Ok(())
        })();
        if result.is_err() {
            self.stale = true;
        }
        result
    }
}

// Test-only synthetic ASCII projection witness. Every value is observed
// from the actual immutable captured model. Revision and fixture lineage
// labels are emitted only after checking actual revision and opaque scope.
// This is deliberately not a general JSON writer or portable encoding.
fn trace_fixture(name: &str, n: usize, initial: &RevisionedSnapshot, capture: &RevisionedSnapshot) {
    fn quote(value: &str) -> String {
        assert!(
            value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-_!? ".contains(&byte))
        );
        format!("\"{value}\"")
    }
    fn list(values: &[BlockId]) -> String {
        format!(
            "[{}]",
            values
                .iter()
                .map(|id| quote(id.as_str()))
                .collect::<Vec<_>>()
                .join(",")
        )
    }
    assert_eq!(capture.revision(), revision(n));
    assert_eq!(capture.context().base_revision, capture.view().revision());
    assert!(capture.context().same_lineage(initial.context()));
    let ctx = capture.context();
    let view = capture.view();
    assert_eq!(&ctx.document_id, view.model().document_id());
    assert_eq!(&ctx.schema_identity, view.schema_identity());
    assert_eq!(ctx.validation_profile, view.validation_profile());
    let rows = view.blocks().iter().map(|block| {
        assert_eq!(block.properties(), BlockProperties::Empty);
        assert!(block.rich_text().is_none_or(|text| text.runs().is_empty()));
        let kind = match block.block_type() {
            BlockType::Group => "group",
            BlockType::Paragraph => "paragraph",
            BlockType::Heading => panic!("outside doc-d fixture"),
        };
        let parent = match view.model().parent_of(block.id()).unwrap() {
            Parent::Root => "{\"virtual_root\":true}".into(),
            Parent::Block(id) => format!("{{\"block\":{}}}", quote(id.as_str())),
        };
        format!(
            "{{\"id\":{},\"type\":{},\"parent\":{},\"children\":{},\"text\":{},\"properties\":{{}},\"marks\":[]}}",
            quote(block.id().as_str()), quote(kind), parent, list(block.child_ids()),
            block.text().map_or_else(|| "null".into(), quote),
        )
    }).collect::<Vec<_>>().join(",");
    println!(
        "CORE025 {name} {{\"document\":{},\"lineage\":\"fixture-lineage-d\",\"revision\":{n},\"schema\":{{\"id\":{},\"version\":{}}},\"profile\":{},\"root_children\":{},\"preorder\":[{}]}}",
        quote(ctx.document_id.as_str()),
        quote(ctx.schema_identity.id()),
        ctx.schema_identity.version(),
        quote(&ctx.validation_profile),
        list(view.root_child_ids()),
        rows,
    );
}

#[test]
fn actual_doc_d_recovers_missed_revision_then_applies_next_current_delta() {
    let mut s = doc_d();
    let base = s.revisioned_snapshot();
    assert_eq!(base.revision(), revision(12));
    assert!(Arc::ptr_eq(base.view(), &s.snapshot()));
    trace_fixture("base12", 12, &base, &base);
    let mut contiguous = ReferenceConsumer::from_capture(&base);
    let mut lagging = ReferenceConsumer::from_capture(&base);
    let d13 = changed(&mut s, vec![replace("A", 3, 3, "!")]);
    let r13 = s.revisioned_snapshot();
    trace_fixture("accepted13", 13, &base, &r13);
    contiguous.observe(&d13).unwrap();
    assert_eq!(contiguous.model, Projection::capture(&r13));
    assert_eq!(contiguous.model.rows["A"].text.as_deref(), Some("ink!"));
    let d14 = changed(
        &mut s,
        vec![
            move_to("B", "H", 0),
            Operation::Delete {
                target: DeletionTarget::Block(id("C")),
            },
        ],
    );
    let r14 = s.revisioned_snapshot();
    trace_fixture("authoritative14", 14, &base, &r14);
    contiguous.observe(&d14).unwrap();
    assert_eq!(contiguous.model, Projection::capture(&r14));
    assert_eq!(contiguous.model.roots, ["G", "H"]);
    assert_eq!(contiguous.model.rows["G"].children, ["A"]);
    assert_eq!(contiguous.model.rows["H"].children, ["B"]);
    assert_eq!(contiguous.model.rows["A"].text.as_deref(), Some("ink!"));
    assert!(!contiguous.model.rows.contains_key("C"));
    assert_eq!(
        lagging.observe(&d14),
        Err(ReplayError::Continuity(ChangeContinuityError::WrongBase))
    );
    assert_eq!(lagging.held.base_revision, revision(12));
    assert_eq!(lagging.model, Projection::capture(&base));
    assert!(lagging.stale);
    assert_eq!(lagging.model.rows["A"].text.as_deref(), Some("ink"));

    // Even where the revision matches, reject a late replay mismatch after
    // an earlier staged move. Never publish partially replayed contents.
    let mut mismatch = ReferenceConsumer::from_capture(&r13);
    let c = mismatch.model.rows.remove("C").unwrap();
    mismatch.model.rows.insert("D".into(), c);
    mismatch.model.rows.get_mut("H").unwrap().children = vec!["D".into()];
    let held = mismatch.model.clone();
    assert_eq!(mismatch.observe(&d14), Err(ReplayError::Mismatch));
    assert_eq!(mismatch.model, held);
    assert_eq!(mismatch.held.base_revision, revision(13));
    assert!(mismatch.stale);

    lagging.adopt(&r14);
    assert_eq!(lagging.model, contiguous.model);
    let d15 = changed(&mut s, vec![replace("B", 4, 4, "?")]);
    let r15 = s.revisioned_snapshot();
    trace_fixture("next15", 15, &base, &r15);
    lagging.observe(&d15).unwrap();
    assert_eq!(lagging.held.base_revision, revision(15));
    assert_eq!(lagging.model, Projection::capture(&r15));
    assert_eq!(lagging.model.rows["B"].text.as_deref(), Some("note?"));
    assert_eq!(
        lagging.observe(&d15),
        Err(ReplayError::Continuity(ChangeContinuityError::WrongBase))
    );
    assert_eq!(lagging.held.base_revision, revision(15));
    assert_eq!(lagging.model, Projection::capture(&r15));
    assert_eq!(
        base.view().model().lookup(&id("A")).unwrap().text(),
        Some("ink")
    );
    assert_eq!(
        r14.view().model().lookup(&id("B")).unwrap().text(),
        Some("note")
    );
}

#[test]
fn failed_late_quota_never_exposes_staged_view_or_changes_history() {
    let mut s = doc_d();
    let base = s.revisioned_snapshot();
    changed(&mut s, vec![replace("A", 3, 3, "!")]);
    changed(
        &mut s,
        vec![
            move_to("B", "H", 0),
            Operation::Delete {
                target: DeletionTarget::Block(id("C")),
            },
        ],
    );
    let before = s.revisioned_snapshot();
    let state = Projection::capture(&before);
    let history = s.history_summary();
    let undo = s.undo_top();
    let redo = s.redo_top();
    let history_entries = s.history_handoffs().entries().clone();
    let outbound_entries = s.outbound_handoffs().entries().clone();
    let history_charge = s.history_handoffs().byte_charge();
    let outbound_charge = s.outbound_handoffs().byte_charge();
    let barrier = s.history_handoffs().barrier();
    let evicted = s.history_handoffs().evicted_through();
    let gap = s.outbound_handoffs().gap();
    let payload = "x".repeat(1_048_573);
    let result = s.apply(TransactionBatch {
        context: s.context(),
        operations: vec![move_to("B", "G", 0), replace("A", 4, 4, &payload)],
    });
    let Err(TransactionError::Rejected(error)) = result else {
        panic!("expected late typed quota rejection");
    };
    assert_eq!(error.class(), "quota-rejected");
    assert_eq!(error.reason(), "limit-exceeded");
    assert_eq!(error.operation_index(), Some(1));
    assert_eq!(error.limit(), Some(("block-text-bytes", 1_048_576)));
    let after = s.revisioned_snapshot();
    assert_eq!(after.revision(), revision(14));
    assert!(before.context().same_lineage(after.context()));
    assert!(Arc::ptr_eq(before.view(), after.view()));
    assert_eq!(Projection::capture(&after), state);
    assert_eq!(s.history_summary(), history);
    assert_eq!(s.undo_top(), undo);
    assert_eq!(s.redo_top(), redo);
    assert_eq!(s.history_handoffs().byte_charge(), history_charge);
    assert_eq!(s.outbound_handoffs().byte_charge(), outbound_charge);
    assert_eq!(s.history_handoffs().barrier(), barrier);
    assert_eq!(s.history_handoffs().evicted_through(), evicted);
    assert_eq!(s.outbound_handoffs().gap(), gap);
    assert_eq!(s.history_handoffs().entries().len(), history_entries.len());
    assert_eq!(
        s.outbound_handoffs().entries().len(),
        outbound_entries.len()
    );
    assert!(
        s.history_handoffs()
            .entries()
            .iter()
            .zip(&history_entries)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert!(
        s.outbound_handoffs()
            .entries()
            .iter()
            .zip(&outbound_entries)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert!(s.is_retired_id(&id("C")));
    trace_fixture("rejected14", 14, &base, &after);
}

#[test]
fn real_pending_gap_capture_preserves_intake_and_replays_direct_next_event() {
    let mut s = session("gap", 0, &["P"], vec![para("P", "a")]);
    let base = s.revisioned_snapshot();
    let mut held = ReferenceConsumer::from_capture(&base);
    for n in 0..101 {
        changed(
            &mut s,
            vec![replace("P", 0, 1, if n % 2 == 0 { "b" } else { "a" })],
        );
    }
    let gap = s.outbound_handoffs().gap().expect("real retention gap");
    assert_eq!(gap.from_revision(), revision(0));
    assert_eq!(gap.latest_revision(), revision(101));
    assert!(s.outbound_handoffs().entries().is_empty());
    let history = s.history_summary();
    let undo = s.undo_top();
    let redo = s.redo_top();
    let entries = s.history_handoffs().entries().clone();
    let charge = s.history_handoffs().byte_charge();
    let capture = s.revisioned_snapshot();
    assert_eq!(capture.revision(), revision(101));
    assert_eq!(s.outbound_handoffs().gap(), Some(gap));
    assert_eq!(s.history_summary(), history);
    assert_eq!(s.undo_top(), undo);
    assert_eq!(s.redo_top(), redo);
    assert_eq!(s.history_handoffs().byte_charge(), charge);
    assert_eq!(s.history_handoffs().entries().len(), entries.len());
    assert!(
        s.history_handoffs()
            .entries()
            .iter()
            .zip(&entries)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    held.adopt(&capture);
    let next = changed(&mut s, vec![replace("P", 0, 1, "c")]);
    held.observe(&next).unwrap();
    assert_eq!(held.held.base_revision, revision(102));
    assert_eq!(held.model, Projection::capture(&s.revisioned_snapshot()));
    assert_eq!(
        capture.view().model().lookup(&id("P")).unwrap().text(),
        Some("b")
    );
    assert_eq!(
        s.outbound_handoffs().gap().unwrap().latest_revision(),
        revision(102)
    );
}

#[test]
fn captures_exact_typing_schema_lineage_and_deterministic_preorder() {
    let rich = "e\u{301}👩‍💻";
    let len = rich.len();
    let heading = SchemaBlockInput {
        id: id("H"),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(2))],
        child_ids: vec![],
        text: Some(
            RichText::try_new(
                rich.into(),
                vec![
                    MarkSpan::new(0, 3, Mark::Bold),
                    MarkSpan::new(3, len, Mark::Emphasis),
                ],
            )
            .unwrap(),
        ),
    };
    let mut s = session(
        "typed",
        3,
        &["root", "P"],
        vec![para("P", "plain"), heading, group("root", &["H"])],
    );
    let initial = s.revisioned_snapshot();
    assert_eq!(initial.context().document_id.as_str(), "typed");
    assert_eq!(initial.context().base_revision, revision(3));
    assert_eq!(
        initial.context().schema_identity,
        *initial.view().schema_identity()
    );
    assert_eq!(
        initial.context().validation_profile,
        initial.view().validation_profile()
    );
    assert!(Arc::ptr_eq(initial.view(), &s.snapshot()));
    assert_eq!(initial.view().root_child_ids(), ids(&["root", "P"]));
    assert_eq!(
        initial
            .view()
            .blocks()
            .iter()
            .map(|block| block.id().as_str())
            .collect::<Vec<_>>(),
        ["root", "H", "P"]
    );
    let h = initial.view().model().lookup(&id("H")).unwrap();
    assert_eq!(h.block_type(), BlockType::Heading);
    assert_eq!(
        h.properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        }
    );
    assert_eq!(h.text(), Some(rich));
    assert_eq!(h.rich_text().unwrap().runs().len(), 2);
    assert_eq!(h.rich_text().unwrap().runs()[0].start_byte(), 0);
    assert_eq!(h.rich_text().unwrap().runs()[0].end_byte(), 3);
    assert_eq!(h.rich_text().unwrap().runs()[1].start_byte(), 3);
    assert_eq!(h.rich_text().unwrap().runs()[1].end_byte(), len);
    assert_eq!(
        h.rich_text().unwrap().runs()[0]
            .marks()
            .iter()
            .collect::<Vec<_>>(),
        [Mark::Bold]
    );
    assert_eq!(
        h.rich_text().unwrap().runs()[1]
            .marks()
            .iter()
            .collect::<Vec<_>>(),
        [Mark::Emphasis]
    );
    assert_eq!(
        initial.view().model().parent_of(&id("root")),
        Ok(&Parent::Root)
    );
    assert_eq!(
        initial.view().model().parent_of(&id("H")),
        Ok(&Parent::Block(id("root")))
    );
    let foreign = TransactionSession::new(Arc::clone(initial.view())).revisioned_snapshot();
    let delta = changed(&mut s, vec![replace("P", 5, 5, "!")]);
    assert_eq!(
        delta
            .change_set()
            .unwrap()
            .check_continuity(initial.context()),
        Ok(())
    );
    assert_eq!(
        delta
            .change_set()
            .unwrap()
            .check_continuity(foreign.context()),
        Err(ChangeContinuityError::WrongScope)
    );
    assert_eq!(
        initial.view().model().lookup(&id("P")).unwrap().text(),
        Some("plain")
    );
    assert_eq!(
        s.revisioned_snapshot()
            .view()
            .model()
            .lookup(&id("P"))
            .unwrap()
            .text(),
        Some("plain!")
    );
}
