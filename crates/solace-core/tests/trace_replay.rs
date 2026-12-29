//! CORE-026 native-only trace against original synthetic expected checkpoints.
//! The oracle is not a capture of these observations. No mock engine or
//! fabricated compact history delta. Public proof is scoped to native Rust.
#[path = "trace_replay_fixtures/inputs.rs"]
mod trace_inputs;
mod trace_replay_fixtures;
use solace_core::{
    Revision,
    block_schema::{PropertyValue, SchemaBoundSnapshot},
    block_store::Parent,
    change_sets::{ChangeContinuityError, ChangeRecord, ChangeSetUnavailable, MarkAdjustment},
    model::{Block, BlockId, BlockProperties, BlockType},
    rich_text::Mark,
    selection_mapping::{
        AnchorRequest, MappedEndpoint, SelectionMapping, SelectionProjection, SelectionRequest,
    },
    snapshot::RevisionedSnapshot,
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, TransactionBatch, TransactionContext, TransactionError,
        TransactionOutcome, TransactionSession,
    },
    undo::{HistoryGroupInfo, HistoryIntent, UndoOutcome},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Debug,
    sync::Arc,
};
use trace_inputs::{ActualAction, initial_session, replace};
use trace_replay_fixtures as fixture;

type Fields = BTreeMap<String, String>;
#[derive(Debug)]
struct Observation {
    id: &'static str,
    before: Fields,
    result: Fields,
    after: Fields,
}
fn add(fields: &mut Fields, key: &str, value: impl ToString) {
    assert!(
        fields.insert(key.into(), value.to_string()).is_none(),
        "duplicate observed field {key}"
    );
}
fn ids<'a>(iter: impl IntoIterator<Item = &'a BlockId>) -> String {
    let values = iter.into_iter().map(BlockId::as_str).collect::<Vec<_>>();
    if values.is_empty() {
        "-".into()
    } else {
        values.join(",")
    }
}
fn joined(values: Vec<String>, delimiter: &str) -> String {
    if values.is_empty() {
        "-".into()
    } else {
        values.join(delimiter)
    }
}
fn parent(p: &Parent) -> String {
    match p {
        Parent::Root => "root".into(),
        Parent::Block(id) => id.as_str().into(),
    }
}
fn bid(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}
fn revision(n: u8) -> Revision {
    (0..n).fold(Revision::initial(), |r, _| r.checked_next().unwrap())
}
fn revision_label(actual: Revision) -> String {
    // Revision is intentionally opaque. Resolve only through its public
    // successor API, not a wire representation or Debug internals.
    (0..=32)
        .find(|&n| revision(n) == actual)
        .map_or_else(|| "outside-fixture".into(), |n| n.to_string())
}
fn kind(b: &Block) -> &'static str {
    match b.block_type() {
        BlockType::Group => "group",
        BlockType::Paragraph => "paragraph",
        BlockType::Heading => "heading",
    }
}
fn properties(b: &Block) -> String {
    match b.properties() {
        BlockProperties::Empty => "-".into(),
        BlockProperties::Heading { level } => format!("level={}", level.get()),
    }
}
fn marks(marks: impl IntoIterator<Item = Mark>) -> String {
    marks
        .into_iter()
        .map(Mark::discriminator)
        .collect::<Vec<_>>()
        .join(",")
}
fn runs(b: &Block) -> String {
    joined(
        b.rich_text()
            .map(|rich| {
                rich.runs()
                    .iter()
                    .map(|run| {
                        format!(
                            "{}..{}:{}",
                            run.start_byte(),
                            run.end_byte(),
                            marks(run.marks().iter())
                        )
                    })
                    .collect()
            })
            .unwrap_or_default(),
        ";",
    )
}
fn text(b: &Block) -> &str {
    b.text().unwrap_or("-")
}
fn block_body(b: &Block) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}",
        b.id().as_str(),
        kind(b),
        properties(b),
        ids(b.child_ids()),
        text(b),
        runs(b)
    )
}
fn endpoint(e: &MappedEndpoint) -> String {
    format!(
        "{}:{}:{}:{}:{:?}:{}:{}",
        e.block_id().as_str(),
        e.byte_offset(),
        e.boundary().utf16_code_unit(),
        e.boundary().grapheme_ordinal(),
        e.affinity(),
        e.adjusted(),
        e.last_mechanical_byte()
    )
}
fn selection(s: &SelectionProjection) -> String {
    match s.mapping() {
        SelectionMapping::Unrequested => "unrequested".into(),
        SelectionMapping::MappedCaret(e) => format!("caret:{}", endpoint(e)),
        SelectionMapping::MappedRange(r) => format!(
            "range:{:?}|anchor={}|focus={}|start={}|end={}",
            r.direction(),
            endpoint(r.anchor()),
            endpoint(r.focus()),
            endpoint(r.normalized_start()),
            endpoint(r.normalized_end())
        ),
        SelectionMapping::Unresolved(u) => format!(
            "unresolved:{}|surviving={}",
            joined(
                u.affected()
                    .iter()
                    .map(|e| format!("{:?}:{:?}", e.role, e.reason))
                    .collect(),
                ","
            ),
            u.surviving().map_or_else(
                || "-".into(),
                |(role, e)| format!("{role:?}:{}", endpoint(e))
            )
        ),
    }
}
fn context_fields(
    fields: &mut Fields,
    prefix: &str,
    ctx: &TransactionContext,
    origin: &TransactionContext,
) {
    add(
        fields,
        &format!("{prefix}.document"),
        ctx.document_id.as_str(),
    );
    add(
        fields,
        &format!("{prefix}.revision"),
        revision_label(ctx.base_revision),
    );
    add(
        fields,
        &format!("{prefix}.schema"),
        format!(
            "{}@{}",
            ctx.schema_identity.id(),
            ctx.schema_identity.version()
        ),
    );
    add(
        fields,
        &format!("{prefix}.profile"),
        &ctx.validation_profile,
    );
    add(
        fields,
        &format!("{prefix}.same-lineage"),
        ctx.same_lineage(origin),
    );
}
fn expected_context(fields: &mut Fields, prefix: &str, r: u8) {
    add(fields, &format!("{prefix}.document"), fixture::DOCUMENT_ID);
    add(fields, &format!("{prefix}.revision"), r);
    add(fields, &format!("{prefix}.schema"), fixture::SCHEMA);
    add(fields, &format!("{prefix}.profile"), fixture::PROFILE);
    add(fields, &format!("{prefix}.same-lineage"), true);
}
fn top(group: Option<HistoryGroupInfo>) -> String {
    group.map_or_else(
        || "-".into(),
        |g| {
            format!(
                "{}:{}:{}:{}",
                revision_label(g.first_revision),
                revision_label(g.last_revision),
                g.transactions,
                g.logical_bytes
            )
        },
    )
}
fn expected_top(groups: &[fixture::Group]) -> String {
    groups.last().map_or_else(
        || "-".into(),
        |g| format!("{}:{}:1:{}", g.revision, g.revision, g.bytes),
    )
}
fn document_fields(snapshot: &SchemaBoundSnapshot) -> Fields {
    let mut fields = Fields::new();
    add(
        &mut fields,
        "document.revision",
        revision_label(snapshot.revision()),
    );
    add(
        &mut fields,
        "document.id",
        snapshot.model().document_id().as_str(),
    );
    add(
        &mut fields,
        "document.schema",
        format!(
            "{}@{}",
            snapshot.schema_identity().id(),
            snapshot.schema_identity().version()
        ),
    );
    add(
        &mut fields,
        "document.profile",
        snapshot.validation_profile(),
    );
    add(
        &mut fields,
        "document.roots",
        ids(snapshot.root_child_ids()),
    );
    add(
        &mut fields,
        "document.preorder",
        ids(snapshot.blocks().iter().map(Block::id)),
    );
    for b in snapshot.blocks() {
        let base = format!("document.blocks.{}", b.id().as_str());
        add(
            &mut fields,
            &format!("{base}.parent"),
            parent(snapshot.model().parent_of(b.id()).unwrap()),
        );
        add(&mut fields, &format!("{base}.kind"), kind(b));
        add(&mut fields, &format!("{base}.properties"), properties(b));
        add(&mut fields, &format!("{base}.children"), ids(b.child_ids()));
        add(&mut fields, &format!("{base}.text"), text(b));
        add(&mut fields, &format!("{base}.marks"), runs(b));
        assert_eq!(snapshot.model().lookup(b.id()).unwrap().id(), b.id());
        assert_eq!(
            snapshot
                .model()
                .ordered_children(&Parent::Block(b.id().clone()))
                .ok(),
            Some(b.child_ids())
        );
    }
    fields
}
fn checkpoint(
    s: &TransactionSession,
    select: &SelectionProjection,
    origin: &TransactionContext,
) -> Fields {
    let mut fields = Fields::new();
    let snapshot = s.snapshot();
    context_fields(&mut fields, "context", &s.context(), origin);
    context_fields(&mut fields, "selection.context", select.context(), origin);
    fields.extend(document_fields(&snapshot));
    add(
        &mut fields,
        "document.retired",
        joined(
            ["G1", "P1", "G2", "P2", "H1", "G3", "P3"]
                .into_iter()
                .filter(|id| s.is_retired_id(&bid(id)))
                .map(str::to_owned)
                .collect(),
            ",",
        ),
    );
    add(&mut fields, "selection.mapping", selection(select));
    let history = s.history_summary();
    add(&mut fields, "history.undo-depth", history.undo_groups);
    add(&mut fields, "history.redo-depth", history.redo_groups);
    add(&mut fields, "history.bytes", history.logical_bytes);
    add(&mut fields, "history.typing", history.typing_active);
    add(
        &mut fields,
        "history.barrier",
        format!("{:?}", history.barrier),
    );
    add(
        &mut fields,
        "history.evicted-through",
        format!("{:?}", history.evicted_through),
    );
    add(&mut fields, "history.undo-top", top(s.undo_top()));
    add(&mut fields, "history.redo-top", top(s.redo_top()));
    fields
}
fn expected_checkpoint(c: fixture::Checkpoint) -> Fields {
    let mut fields = Fields::new();
    expected_context(&mut fields, "context", c.revision);
    expected_context(&mut fields, "selection.context", c.revision);
    add(&mut fields, "document.revision", c.revision);
    add(&mut fields, "document.id", fixture::DOCUMENT_ID);
    add(&mut fields, "document.schema", fixture::SCHEMA);
    add(&mut fields, "document.profile", fixture::PROFILE);
    add(&mut fields, "document.roots", fixture::ROOTS);
    add(
        &mut fields,
        "document.preorder",
        c.blocks.iter().map(|b| b.id).collect::<Vec<_>>().join(","),
    );
    for b in c.blocks {
        let base = format!("document.blocks.{}", b.id);
        add(&mut fields, &format!("{base}.parent"), b.parent);
        add(&mut fields, &format!("{base}.kind"), b.kind);
        add(&mut fields, &format!("{base}.properties"), b.properties);
        add(&mut fields, &format!("{base}.children"), b.children);
        add(&mut fields, &format!("{base}.text"), b.text);
        add(&mut fields, &format!("{base}.marks"), b.marks);
    }
    add(&mut fields, "document.retired", c.retired);
    add(&mut fields, "selection.mapping", c.selection);
    add(&mut fields, "history.undo-depth", c.undo.len());
    add(&mut fields, "history.redo-depth", c.redo.len());
    add(
        &mut fields,
        "history.bytes",
        c.undo.iter().chain(c.redo).map(|g| g.bytes).sum::<usize>(),
    );
    add(&mut fields, "history.typing", false);
    add(&mut fields, "history.barrier", "None");
    add(&mut fields, "history.evicted-through", "None");
    add(&mut fields, "history.undo-top", expected_top(c.undo));
    add(&mut fields, "history.redo-top", expected_top(c.redo));
    fields
}
fn patch(p: &MarkAdjustment) -> String {
    format!(
        "{}..{}:{}",
        p.region.start,
        p.region.end,
        joined(
            p.runs
                .iter()
                .map(|r| format!(
                    "{}..{}:{}",
                    r.range.start,
                    r.range.end,
                    marks(r.marks.iter().copied())
                ))
                .collect(),
            ";"
        )
    )
}
fn record(r: ChangeRecord<'_>) -> String {
    match r {
        ChangeRecord::Insert {
            block,
            parent: p,
            index,
        } => format!("insert|{}|{}|{}", parent(p), index, block_body(block)),
        ChangeRecord::Move {
            id,
            old_parent,
            old_index,
            new_parent,
            new_index,
        } => format!(
            "move|{}|{}|{}|{}|{}",
            id.as_str(),
            parent(old_parent),
            old_index,
            parent(new_parent),
            new_index
        ),
        ChangeRecord::Delete {
            root_id,
            parent: p,
            index,
            removed_preorder,
        } => format!(
            "delete|{}|{}|{}|{}",
            root_id.as_str(),
            parent(p),
            index,
            ids(removed_preorder)
        ),
        ChangeRecord::TextSplice {
            id,
            start_byte,
            end_byte,
            inserted_text,
            mark_adjustments,
        } => format!(
            "splice|{}|{}..{}|{}|{}",
            id.as_str(),
            start_byte,
            end_byte,
            inserted_text,
            joined(mark_adjustments.iter().map(patch).collect(), ";")
        ),
        ChangeRecord::MarkRuns { id, adjustment } => {
            format!("marks|{}|{}", id.as_str(), patch(adjustment))
        }
        ChangeRecord::Properties { id, entries } => format!(
            "properties|{}|{}",
            id.as_str(),
            joined(
                entries
                    .iter()
                    .map(|(key, value)| match value {
                        PropertyValue::Integer(n) => format!("{key}={n}"),
                        _ => format!("{key}={value:?}"),
                    })
                    .collect(),
                ";"
            )
        ),
        ChangeRecord::Split { .. } => "unexpected-split".into(),
        ChangeRecord::Join { .. } => "unexpected-join".into(),
    }
}
fn changed_result(
    event: &CommittedTransition,
    before: &TransactionContext,
    origin: &TransactionContext,
) -> Fields {
    let mut result = Fields::new();
    add(&mut result, "kind", "changed");
    context_fields(&mut result, "transition.context", event.context(), origin);
    add(
        &mut result,
        "transition.base",
        revision_label(event.base_revision()),
    );
    add(
        &mut result,
        "transition.successor",
        revision_label(event.revision()),
    );
    if let Some(history) = event.history_replay() {
        add(&mut result, "changes.kind", "specialized-replay");
        add(
            &mut result,
            "changes.direction",
            format!("{:?}", history.direction()),
        );
        add(
            &mut result,
            "changes.transactions",
            history.transaction_count(),
        );
        add(&mut result, "changes.records", history.record_count());
        add(&mut result, "changes.affected", ids(history.affected_ids()));
        add(&mut result, "changes.root-list", history.root_touched());
        add(
            &mut result,
            "changes.ordinary-effects",
            event.effects().len(),
        );
        add(
            &mut result,
            "changes.compact-unavailable",
            matches!(
                event.change_set(),
                Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
            ),
        );
    } else {
        let changes = event
            .change_set()
            .expect("ordinary accepted compact projection");
        add(&mut result, "changes.kind", "ordinary");
        add(
            &mut result,
            "changes.affected",
            ids(changes.affected_block_ids()),
        );
        add(
            &mut result,
            "changes.root-list",
            changes.root_list_changed(),
        );
        add(
            &mut result,
            "changes.continuity",
            format!("{:?}", changes.check_continuity(before)),
        );
        assert_eq!(changes.base_revision(), event.base_revision());
        assert_eq!(changes.revision(), event.revision());
        for (i, rec) in changes.records().enumerate() {
            add(&mut result, &format!("changes.record.{i}"), record(rec));
        }
        for (i, effect) in event.effects().iter().enumerate() {
            add(
                &mut result,
                &format!("changes.counts.{i}"),
                format!(
                    "{},{},{},{}",
                    effect.operation_index,
                    effect.counts.live_blocks,
                    effect.counts.text_bytes,
                    effect.counts.property_bytes
                ),
            );
        }
    }
    result
}
fn expected_result(step: fixture::Step, before: fixture::Checkpoint) -> Fields {
    use fixture::ExpectedResult::*;
    let mut result = Fields::new();
    match step.result {
        Empty => {
            add(&mut result, "kind", "empty-history");
            add(&mut result, "barrier", "None");
            expected_context(&mut result, "context", before.revision);
        }
        SelectionOnly => {
            add(&mut result, "kind", "selection-only");
        }
        NoChange => {
            add(&mut result, "kind", "no-change");
            expected_context(&mut result, "context", before.revision);
            add(&mut result, "revision", before.revision);
        }
        Rejected {
            class,
            reason,
            index,
        } => {
            add(&mut result, "kind", "rejected");
            add(&mut result, "error.class", class);
            add(&mut result, "error.reason", reason);
            add(&mut result, "error.operation-index", format!("{index:?}"));
            add(&mut result, "error.profile", fixture::PROFILE);
            add(&mut result, "error.limit", "None");
        }
        Ordinary {
            affected,
            records,
            counts,
        } => {
            add(&mut result, "kind", "changed");
            expected_context(&mut result, "transition.context", before.revision);
            add(&mut result, "transition.base", before.revision);
            add(&mut result, "transition.successor", step.after.revision);
            add(&mut result, "changes.kind", "ordinary");
            add(&mut result, "changes.affected", affected);
            add(&mut result, "changes.root-list", false);
            add(&mut result, "changes.continuity", "Ok(())");
            add(&mut result, "consumer.mode", "ordinary-contiguous");
            add(&mut result, "consumer.before", before.revision);
            add(&mut result, "consumer.after", step.after.revision);
            add(&mut result, "consumer.reapply", "Err(WrongBase)");
            if matches!(step.id, "delete-anchored" | "divergent-property") {
                add(&mut result, "consumer.unrecovered-base", "Err(WrongBase)");
            }
            for (i, rec) in records.iter().enumerate() {
                add(&mut result, &format!("changes.record.{i}"), rec);
            }
            for (i, (op, live, text, props)) in counts.iter().enumerate() {
                add(
                    &mut result,
                    &format!("changes.counts.{i}"),
                    format!("{op},{live},{text},{props}"),
                );
            }
        }
        Replay {
            direction,
            records,
            affected,
        } => {
            add(&mut result, "kind", "changed");
            expected_context(&mut result, "transition.context", before.revision);
            add(&mut result, "transition.base", before.revision);
            add(&mut result, "transition.successor", step.after.revision);
            add(&mut result, "changes.kind", "specialized-replay");
            add(&mut result, "changes.direction", direction);
            add(&mut result, "changes.transactions", 1);
            add(&mut result, "changes.records", records);
            add(&mut result, "changes.affected", affected);
            add(&mut result, "changes.root-list", false);
            add(&mut result, "changes.ordinary-effects", 0);
            add(&mut result, "changes.compact-unavailable", true);
            add(&mut result, "consumer.mode", "explicit-resnapshot");
            add(&mut result, "consumer.before", before.revision);
            add(&mut result, "consumer.after", step.after.revision);
            expected_context(&mut result, "recovery.context", step.after.revision);
            add(&mut result, "recovery.revision", step.after.revision);
            for (key, value) in expected_checkpoint(step.after) {
                if key.starts_with("document.") && key != "document.retired" {
                    add(&mut result, &format!("recovery.{key}"), value);
                }
            }
        }
    }
    result
}
fn anchor(ctx: &TransactionContext, id: &str, byte: i64, affinity: Affinity) -> AnchorRequest {
    AnchorRequest::new(
        ctx.clone(),
        bid(id),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        affinity,
    )
}
fn refused(error: TransactionError) -> Fields {
    let mut result = Fields::new();
    add(&mut result, "kind", "rejected");
    match error {
        TransactionError::Rejected(diag) => {
            add(&mut result, "error.class", diag.class());
            add(&mut result, "error.reason", diag.reason());
            add(
                &mut result,
                "error.operation-index",
                format!("{:?}", diag.operation_index()),
            );
            add(&mut result, "error.profile", diag.profile());
            add(&mut result, "error.limit", format!("{:?}", diag.limit()));
        }
        other => {
            add(&mut result, "error.unexpected", format!("{other:?}"));
        }
    }
    result
}
fn check_queue(s: &TransactionSession, accepted: &[Arc<CommittedTransition>], id: &str) {
    let history = s.history_handoffs();
    let pending = s.outbound_handoffs();
    let charge: usize = accepted
        .iter()
        .map(|e| e.handoff_charge().expect("small retained actual receipt"))
        .sum();
    assert_eq!(
        history.entries().len(),
        accepted.len(),
        "{id}: metadata history count"
    );
    assert_eq!(
        pending.entries().len(),
        accepted.len(),
        "{id}: pending count"
    );
    assert_eq!(
        history.byte_charge(),
        charge,
        "{id}: exact shared history charge"
    );
    assert_eq!(
        pending.byte_charge(),
        charge,
        "{id}: exact shared pending charge"
    );
    assert_eq!(history.barrier(), None, "{id}: history intake barrier");
    assert_eq!(history.evicted_through(), None, "{id}: history eviction");
    assert_eq!(pending.gap(), None, "{id}: outbound intake gap");
    for ((h, p), e) in history
        .entries()
        .iter()
        .zip(pending.entries())
        .zip(accepted)
    {
        assert!(
            Arc::ptr_eq(h, e) && Arc::ptr_eq(p, e),
            "{id}: metadata receipt replaced"
        );
    }
}

// Tracks receipt continuity separately from the authoritative model and
// the caller selection. It is deliberately not a renderer, portable
// consumer/replay implementation, ACK cursor, or production delta API.
// A history transition does not advance the held context until an explicit
// real CORE025 capture is available. Retained old views are checked again.
struct TestConsumer {
    held: TransactionContext,
    captures: Vec<(RevisionedSnapshot, Fields)>,
    unrecovered_base: Option<TransactionContext>,
}
impl TestConsumer {
    fn new(s: &TransactionSession) -> Self {
        let actual = s.revisioned_snapshot();
        assert!(Arc::ptr_eq(actual.view(), &s.snapshot()));
        let held = actual.context().clone();
        let fields = document_fields(actual.view());
        Self {
            held,
            captures: vec![(actual, fields)],
            unrecovered_base: None,
        }
    }
    fn receive(
        &mut self,
        session: &TransactionSession,
        select: &SelectionProjection,
        event: &CommittedTransition,
        fields: &mut Fields,
        accepted: &[Arc<CommittedTransition>],
        step: &str,
    ) {
        let origin = self.captures[0].0.context();
        add(
            fields,
            "consumer.before",
            revision_label(self.held.base_revision),
        );
        assert!(
            self.held.same_lineage(event.context()),
            "{step}: held lineage"
        );
        assert_eq!(
            self.held.base_revision,
            event.base_revision(),
            "{step}: held base"
        );
        match event.change_set() {
            Ok(delta) => {
                add(fields, "consumer.mode", "ordinary-contiguous");
                assert_eq!(
                    delta.check_continuity(&self.held),
                    Ok(()),
                    "{step}: actual reader continuity"
                );
                if let Some(unrecovered) = self.unrecovered_base.take() {
                    let refusal = delta.check_continuity(&unrecovered);
                    assert_eq!(
                        refusal,
                        Err(ChangeContinuityError::WrongBase),
                        "{step}: missing explicit recovery cannot advance"
                    );
                    add(fields, "consumer.unrecovered-base", format!("{refusal:?}"));
                }
                // Direct real records are observed and compared to the
                // independent oracle; only their exact contiguous context
                // is advanced here. No claim of full consumer replay.
                self.held = session.context();
                let refusal = delta.check_continuity(&self.held);
                assert_eq!(
                    refusal,
                    Err(ChangeContinuityError::WrongBase),
                    "{step}: duplicate actual delta"
                );
                add(fields, "consumer.reapply", format!("{refusal:?}"));
            }
            Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot) => {
                add(fields, "consumer.mode", "explicit-resnapshot");
                let stale = self.held.clone();
                let model_before = session.snapshot();
                let before = checkpoint(session, select, origin);
                check_queue(session, accepted, step);
                let actual = session.revisioned_snapshot();
                assert!(
                    Arc::ptr_eq(actual.view(), &model_before),
                    "{step}: exact current immutable view"
                );
                assert_eq!(
                    actual.revision(),
                    event.revision(),
                    "{step}: recovered successor"
                );
                // Capture must not drain either metadata intake, alter
                // authoritative revision/history, retire IDs or selection.
                assert_eq!(
                    checkpoint(session, select, origin),
                    before,
                    "{step}: read changed session"
                );
                check_queue(session, accepted, step);
                assert!(Arc::ptr_eq(&model_before, &session.snapshot()));
                assert_eq!(
                    self.held.base_revision, stale.base_revision,
                    "{step}: capture is not automatic adoption"
                );
                context_fields(fields, "recovery.context", actual.context(), origin);
                add(
                    fields,
                    "recovery.revision",
                    revision_label(actual.revision()),
                );
                let document = document_fields(actual.view());
                for (key, value) in &document {
                    add(fields, &format!("recovery.{key}"), value);
                }
                self.unrecovered_base = Some(stale);
                self.held = actual.context().clone(); // explicit test reader adoption
                self.captures.push((actual, document));
            }
        }
        add(
            fields,
            "consumer.after",
            revision_label(self.held.base_revision),
        );
    }
    fn assert_old_views(&self, step: &str) {
        for (capture, expected) in &self.captures {
            assert_eq!(
                &document_fields(capture.view()),
                expected,
                "{step}: prior recovery view changed"
            );
        }
    }
}

fn observe_trace() -> Vec<Observation> {
    let mut session = initial_session();
    let origin = session.context();
    let mut consumer = TestConsumer::new(&session);
    let mut selected = session
        .resolve_selection(SelectionRequest::Caret(anchor(
            &origin,
            "P1",
            5,
            Affinity::After,
        )))
        .unwrap();
    let mut accepted = Vec::new();
    let mut observations = Vec::new();
    let mut stale = None;
    let mut expected_before = fixture::INITIAL;
    for (index, (step_id, action)) in trace_inputs::commands().enumerate() {
        let expected_step = fixture::STEPS
            .get(index)
            .expect("input without authored checkpoint");
        assert_eq!(
            step_id, expected_step.id,
            "independent input/expected step ordering"
        );
        let before_context = session.context();
        let before_snapshot = session.snapshot();
        let before = checkpoint(&session, &selected, &origin);
        compare_fields(
            step_id,
            "before",
            &expected_checkpoint(expected_before),
            &before,
        )
        .unwrap();
        let mut event = None;
        let mut result = Fields::new();
        if step_id == "replace-and-format" {
            stale = Some(before_context.clone());
        }
        let mapped = match action {
            ActualAction::Select => {
                selected = session
                    .resolve_selection(SelectionRequest::Range {
                        anchor: anchor(&before_context, "P3", 9, Affinity::Before),
                        focus: anchor(&before_context, "P3", 0, Affinity::After),
                    })
                    .unwrap();
                add(&mut result, "kind", "selection-only");
                None
            }
            ActualAction::Undo | ActualAction::Redo => {
                let restored = if matches!(action, ActualAction::Undo) {
                    session.undo(before_context.clone())
                } else {
                    session.redo(before_context.clone())
                }
                .expect("history operation");
                match restored {
                    UndoOutcome::Restored(outcome) => Some(Ok(outcome)),
                    UndoOutcome::EmptyHistory { context, barrier } => {
                        add(&mut result, "kind", "empty-history");
                        context_fields(&mut result, "context", &context, &origin);
                        add(&mut result, "barrier", format!("{barrier:?}"));
                        None
                    }
                }
            }
            ActualAction::Edit(operations) => {
                let request = selected.request_for_context(&before_context).unwrap();
                Some(session.apply_with_history(
                    TransactionBatch {
                        context: before_context.clone(),
                        operations,
                    },
                    request,
                    HistoryIntent::Command,
                ))
            }
            ActualAction::Stale => {
                let old_context = stale.clone().expect("actual saved r9 context");
                let request =
                    SelectionRequest::Caret(anchor(&old_context, "P1", 5, Affinity::After));
                Some(session.apply_with_history(
                    TransactionBatch {
                        context: old_context,
                        operations: vec![replace("P1", 5, 5, "!")],
                    },
                    request,
                    HistoryIntent::Command,
                ))
            }
        };
        if let Some(mapped) = mapped {
            match mapped {
                Ok(actual) => {
                    let (transaction, projection) = actual.into_parts();
                    selected = projection;
                    match transaction {
                        TransactionOutcome::Changed(changed) => {
                            result = changed_result(&changed, &before_context, &origin);
                            assert_eq!(changed.revision(), session.context().base_revision);
                            assert_eq!(
                                changed.base_revision().checked_next(),
                                Some(changed.revision())
                            );
                            event = Some(changed);
                        }
                        TransactionOutcome::NoChange { context, revision } => {
                            add(&mut result, "kind", "no-change");
                            context_fields(&mut result, "context", &context, &origin);
                            add(&mut result, "revision", revision_label(revision));
                        }
                    }
                }
                Err(error) => result = refused(error),
            }
        }
        if let Some(event) = event {
            assert!(
                !Arc::ptr_eq(&before_snapshot, &session.snapshot()),
                "{}: actual successor must have new snapshot",
                step_id
            );
            assert_eq!(before_snapshot.revision(), before_context.base_revision);
            accepted.push(Arc::clone(&event));
            consumer.receive(&session, &selected, &event, &mut result, &accepted, step_id);
        } else {
            assert!(
                Arc::ptr_eq(&before_snapshot, &session.snapshot()),
                "{}: non-changing action replaced snapshot",
                step_id
            );
        }
        check_queue(&session, &accepted, step_id);
        consumer.assert_old_views(step_id);
        assert_eq!(
            consumer.held.base_revision,
            session.context().base_revision,
            "{step_id}: exact attached revision after actual observation"
        );
        let after = checkpoint(&session, &selected, &origin);
        // Stop at the first wrong real boundary before any subsequent
        // operation can obscure it; calibration revisits the captured
        // observations against deliberately altered expectations.
        compare_fields(
            step_id,
            "result",
            &expected_result(*expected_step, expected_before),
            &result,
        )
        .unwrap();
        compare_fields(
            step_id,
            "after",
            &expected_checkpoint(expected_step.after),
            &after,
        )
        .unwrap();
        expected_before = expected_step.after;
        observations.push(Observation {
            id: step_id,
            before,
            result,
            after,
        });
    }
    assert_eq!(
        observations.len(),
        fixture::STEPS.len(),
        "missing actual input operation"
    );
    assert_eq!(accepted.len(), 12);
    assert_eq!(
        accepted
            .iter()
            .filter(|e| e.history_replay().is_some())
            .count(),
        7
    );
    assert_eq!(
        consumer.captures.len(),
        8,
        "initial + seven explicit actual recovery captures"
    );
    observations
}

// Mismatches include the precise operation boundary and field. Neither
// expected nor observed field omission is accepted. No implicit fallback.
#[derive(Debug, PartialEq, Eq)]
struct Mismatch {
    step: String,
    boundary: &'static str,
    field: String,
    expected: Option<String>,
    observed: Option<String>,
}
fn compare_fields(
    step: &str,
    boundary: &'static str,
    expected: &Fields,
    observed: &Fields,
) -> Result<(), Mismatch> {
    let keys: BTreeSet<_> = expected.keys().chain(observed.keys()).collect();
    for key in keys {
        if expected.get(key) != observed.get(key) {
            return Err(Mismatch {
                step: step.into(),
                boundary,
                field: key.clone(),
                expected: expected.get(key).cloned(),
                observed: observed.get(key).cloned(),
            });
        }
    }
    Ok(())
}
fn compare(
    observed: &[Observation],
    mutation: Option<(&str, &str, &str, &str)>,
) -> Result<(), Mismatch> {
    let mut prior = fixture::INITIAL;
    for (i, step) in fixture::STEPS.iter().enumerate() {
        let Some(actual) = observed.get(i) else {
            return Err(Mismatch {
                step: step.id.into(),
                boundary: "trace",
                field: "missing-checkpoint".into(),
                expected: Some(step.id.into()),
                observed: None,
            });
        };
        if actual.id != step.id {
            return Err(Mismatch {
                step: step.id.into(),
                boundary: "trace",
                field: "step-id".into(),
                expected: Some(step.id.into()),
                observed: Some(actual.id.into()),
            });
        }
        for (boundary, mut expected, observed) in [
            ("before", expected_checkpoint(prior), &actual.before),
            ("result", expected_result(*step, prior), &actual.result),
            ("after", expected_checkpoint(step.after), &actual.after),
        ] {
            if let Some((id, b, f, value)) = mutation
                && id == step.id
                && b == boundary
            {
                assert!(
                    expected.insert(f.into(), value.into()).is_some(),
                    "calibration must alter declared field"
                );
            }
            compare_fields(step.id, boundary, &expected, observed)?;
        }
        prior = step.after;
    }
    if observed.len() != fixture::STEPS.len() {
        return Err(Mismatch {
            step: "end".into(),
            boundary: "trace",
            field: "unexpected-checkpoint".into(),
            expected: None,
            observed: Some(observed[fixture::STEPS.len()].id.into()),
        });
    }
    Ok(())
}
#[test]
fn native_mixed_trace_matches_frozen_independent_oracle() {
    let observations = observe_trace();
    compare(&observations, None).unwrap();
    println!(
        "{}@{}: native semantic checkpoints {}/{}; seven specialized replays explicitly recovered by real CORE025 captures; actual ordinary continuity checked",
        fixture::FIXTURE_ID,
        fixture::REVISION,
        observations.len(),
        fixture::STEPS.len()
    );
    println!(
        "declared segmentation {}; mixed ASCII endpoints only",
        fixture::SEGMENTATION
    );
}
#[test]
fn calibrated_oracle_refuses_exact_mismatch_and_incomplete_trace() {
    let actual = observe_trace();
    compare(&actual, None).unwrap();
    for (id, boundary, field, mutated) in [
        (
            "replace-and-format",
            "after",
            "document.blocks.P3.text",
            "solar bind",
        ),
        ("undo-format", "result", "transition.successor", "10"),
        ("redo-retained-refusal", "after", "history.redo-depth", "2"),
        (
            "delete-anchored",
            "after",
            "selection.mapping",
            "unrequested",
        ),
        ("undo-insert", "result", "changes.affected", "G1,G3,P3"),
        (
            "undo-delete",
            "result",
            "changes.compact-unavailable",
            "false",
        ),
        (
            "failed-staged-duplicate",
            "result",
            "error.operation-index",
            "Some(0)",
        ),
        (
            "move-subtree",
            "result",
            "changes.record.0",
            "move|G3|G1|1|G2|1",
        ),
        (
            "redo-format",
            "result",
            "recovery.document.blocks.P3.text",
            "solar bind",
        ),
        (
            "divergent-property",
            "result",
            "consumer.unrecovered-base",
            "Ok(())",
        ),
    ] {
        let mismatch = compare(&actual, Some((id, boundary, field, mutated)))
            .expect_err("calibration must fail");
        assert_eq!(
            (
                mismatch.step.as_str(),
                mismatch.boundary,
                mismatch.field.as_str()
            ),
            (id, boundary, field)
        );
        assert_eq!(mismatch.expected.as_deref(), Some(mutated));
        println!("calibration refused {id} {boundary}.{field}");
    }
    let missing = compare(&actual[..actual.len() - 1], None).expect_err("missing end must fail");
    assert_eq!(
        (missing.step.as_str(), missing.field.as_str()),
        ("redo-empty", "missing-checkpoint")
    );
}
