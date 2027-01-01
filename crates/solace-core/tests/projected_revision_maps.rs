//! Native projected authority delegation support for SDK-024, independent
//! original expected-only bank 487a9f17bc1108e8bd2df78763cdde5e34d3fe247fa334c2ed1b0e35c9b72d77.
//! Actual projected commits and genuine held read views; no WASM/SDK bridge,
//! wire projection measurement, new retention, or stale edit authority.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaBoundSnapshot, SchemaDefinition,
        SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    model::{BlockId, BlockType, DocumentId},
    projection_budget::{
        ProjectedTransactionError, ProjectedTransactionSession, ProjectionAdmissionError,
        ProjectionBudget,
    },
    rich_text::RichText,
    selection_mapping::{
        AnchorRequest, EndpointRole, MappedEndpoint, SelectionMapping, SelectionProjection,
        SelectionReadView, SelectionRequest, UnresolvedEndpoint, UnresolvedReason,
        revision_maps::RevisionMapError,
    },
    snapshot::RevisionedSnapshot,
    text_offsets::{Affinity, LogicalDirection, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, OutboundGap, TransactionBatch, TransactionContext,
        TransactionOutcome,
    },
    undo::{HistoryGroupInfo, HistorySummary, UndoOutcome},
};
use std::sync::Arc;

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn rev(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}
fn num(r: Revision) -> u64 {
    u64::from_le_bytes(r.bridge_v1_bytes())
}
fn p(name: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}
fn snapshot(doc: &str, roots: &[&str], rows: Vec<SchemaBlockInput>) -> Arc<SchemaBoundSnapshot> {
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new(doc).unwrap(),
            Revision::initial(),
            roots.iter().map(|s| id(s)).collect(),
            rows,
        )
        .ok()
        .unwrap()
        .snapshot()
}
fn primary_snapshot() -> Arc<SchemaBoundSnapshot> {
    snapshot(
        "qa-projected-ref-map",
        &["P", "Q", "G"],
        vec![
            p("N", "nest"),
            p("Q", "sun"),
            SchemaBlockInput {
                id: id("G"),
                block_type: "group".into(),
                properties: vec![],
                child_ids: vec![id("N")],
                text: None,
            },
            p("P", "Aé🙂Z"),
        ],
    )
}
fn projected(snap: Arc<SchemaBoundSnapshot>, maximum: u64) -> ProjectedTransactionSession {
    // Synthetic text-only footprint, not a wire or allocated-memory cost.
    ProjectedTransactionSession::new(snap, ProjectionBudget::new(maximum, 0, 0, 0, 1, 0)).unwrap()
}
fn single(doc: &str, text: &str, maximum: u64) -> ProjectedTransactionSession {
    projected(snapshot(doc, &["P"], vec![p("P", text)]), maximum)
}
fn splice(name: &str, start: i64, end: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(name),
        start_byte: start,
        end_byte: end,
        text: text.into(),
    }
}
fn delete(name: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(name)),
    }
}
fn anchor(v: &SelectionReadView, name: &str, offset: i64, affinity: Affinity) -> AnchorRequest {
    AnchorRequest::new(
        v.context().clone(),
        id(name),
        TextOffset::new(OffsetUnit::Utf8Byte, offset),
        affinity,
    )
}
fn caret(v: &SelectionReadView, name: &str, offset: i64, affinity: Affinity) -> SelectionRequest {
    SelectionRequest::Caret(anchor(v, name, offset, affinity))
}
fn range(
    v: &SelectionReadView,
    a: (&str, i64, Affinity),
    f: (&str, i64, Affinity),
) -> SelectionRequest {
    SelectionRequest::Range {
        anchor: anchor(v, a.0, a.1, a.2),
        focus: anchor(v, f.0, f.1, f.2),
    }
}
fn same_context(a: &TransactionContext, b: &TransactionContext) {
    assert!(a.same_lineage(b));
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
    assert_eq!(a.base_revision, b.base_revision);
}
struct Witness {
    snap: RevisionedSnapshot,
    cost: u64,
    summary: HistorySummary,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    history: Vec<Arc<CommittedTransition>>,
    outbound: Vec<Arc<CommittedTransition>>,
    history_charge: usize,
    barrier: Option<Revision>,
    evicted: Option<Revision>,
    out_charge: usize,
    gap: Option<OutboundGap>,
    retired: [bool; 4],
}
impl Witness {
    fn take(s: &ProjectedTransactionSession) -> Self {
        let h = s.history_handoffs();
        let o = s.outbound_handoffs();
        Self {
            snap: s.revisioned_snapshot(),
            cost: s.projection_bytes(),
            summary: s.history_summary(),
            undo: s.undo_top(),
            redo: s.redo_top(),
            history: h.entries().iter().cloned().collect(),
            outbound: o.entries().iter().cloned().collect(),
            history_charge: h.byte_charge(),
            barrier: h.barrier(),
            evicted: h.evicted_through(),
            out_charge: o.byte_charge(),
            gap: o.gap(),
            retired: ["P", "Q", "G", "N"].map(|name| s.is_retired_id(&id(name))),
        }
    }
    fn verify(self, s: &ProjectedTransactionSession) {
        let now = s.revisioned_snapshot();
        assert!(Arc::ptr_eq(self.snap.view(), now.view()));
        same_context(self.snap.context(), now.context());
        assert_eq!(s.projection_bytes(), self.cost);
        assert_eq!(s.history_summary(), self.summary);
        assert_eq!(s.undo_top(), self.undo);
        assert_eq!(s.redo_top(), self.redo);
        let h = s.history_handoffs();
        let o = s.outbound_handoffs();
        assert_eq!(h.entries().len(), self.history.len());
        assert!(
            h.entries()
                .iter()
                .zip(&self.history)
                .all(|(a, b)| Arc::ptr_eq(a, b))
        );
        assert_eq!(o.entries().len(), self.outbound.len());
        assert!(
            o.entries()
                .iter()
                .zip(&self.outbound)
                .all(|(a, b)| Arc::ptr_eq(a, b))
        );
        assert_eq!(
            (h.byte_charge(), h.barrier(), h.evicted_through()),
            (self.history_charge, self.barrier, self.evicted)
        );
        assert_eq!((o.byte_charge(), o.gap()), (self.out_charge, self.gap));
        assert_eq!(
            ["P", "Q", "G", "N"].map(|name| s.is_retired_id(&id(name))),
            self.retired
        );
    }
}
fn mapped(
    s: &ProjectedTransactionSession,
    v: &SelectionReadView,
    r: SelectionRequest,
    case: &str,
) -> Result<SelectionProjection, RevisionMapError> {
    let before = Witness::take(s);
    let result = s.map_selection_from(v, r);
    before.verify(s);
    match &result {
        Ok(p) => {
            same_context(p.context(), &s.context());
            println!(
                "SDK024_PROJECTED_ACTUAL map case={case} source={} current={} value={:?} preserved=true",
                num(v.context().base_revision),
                num(s.context().base_revision),
                p.mapping()
            );
        }
        Err(e) => println!(
            "SDK024_PROJECTED_ACTUAL map case={case} source={} current={} error={e:?} preserved=true",
            num(v.context().base_revision),
            num(s.context().base_revision)
        ),
    }
    result
}
type Point<'a> = (&'a str, [u32; 3], Affinity, bool, u32);
fn point(p: &MappedEndpoint) -> Point<'_> {
    let b = p.boundary();
    (
        p.block_id().as_str(),
        [b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal()],
        p.affinity(),
        p.adjusted(),
        p.last_mechanical_byte(),
    )
}
fn expect_caret(result: Result<SelectionProjection, RevisionMapError>, want: Point<'_>) {
    let actual = result.unwrap();
    let SelectionMapping::MappedCaret(p) = actual.mapping() else {
        panic!("expected mapped caret")
    };
    assert_eq!(point(p), want);
}
fn expect_range(
    result: Result<SelectionProjection, RevisionMapError>,
    a: Point<'_>,
    f: Point<'_>,
    direction: LogicalDirection,
) {
    let actual = result.unwrap();
    let SelectionMapping::MappedRange(p) = actual.mapping() else {
        panic!("expected mapped range")
    };
    assert_eq!(point(p.anchor()), a);
    assert_eq!(point(p.focus()), f);
    assert_eq!(p.direction(), direction);
}
fn expect_error(result: Result<SelectionProjection, RevisionMapError>, want: RevisionMapError) {
    match result {
        Err(e) => assert_eq!(e, want),
        Ok(_) => panic!("unexpected map"),
    }
}
fn lost(revision: u64, reason: UnresolvedReason) -> RevisionMapError {
    RevisionMapError::EndpointLost {
        revision: rev(revision),
        affected: vec![UnresolvedEndpoint {
            role: EndpointRole::Anchor,
            reason,
        }],
    }
}
fn changed(
    s: &mut ProjectedTransactionSession,
    op: Operation,
    affected: &[&str],
    root_change: bool,
) {
    let before = s.context();
    let result = s
        .apply(TransactionBatch {
            context: before.clone(),
            operations: vec![op],
        })
        .unwrap();
    let TransactionOutcome::Changed(t) = result else {
        panic!("expected actual projected commit")
    };
    let c = t.change_set().unwrap();
    assert_eq!(t.base_revision(), before.base_revision);
    assert_eq!(t.revision(), s.context().base_revision);
    assert_eq!(t.base_revision().checked_next(), Some(t.revision()));
    assert_eq!(
        c.affected_block_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        affected
    );
    assert_eq!(c.root_list_changed(), root_change);
    println!(
        "SDK024_PROJECTED_ACTUAL transition {}->{} affected={:?} rootChanged={}",
        num(t.base_revision()),
        num(t.revision()),
        c.affected_block_ids(),
        c.root_list_changed()
    );
}
type ModelRow<'a> = (&'a str, BlockType, Option<&'a str>, &'a [&'a str]);
fn model_state(
    s: &ProjectedTransactionSession,
    revision: u64,
    cost: u64,
    roots: &[&str],
    rows: &[ModelRow<'_>],
    retired: &[&str],
) {
    let snap = s.revisioned_snapshot();
    let m = snap.view().model();
    assert_eq!(snap.revision(), rev(revision));
    assert_eq!(s.projection_bytes(), cost);
    assert_eq!(
        m.root_child_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        roots
    );
    assert_eq!(m.blocks().len(), rows.len());
    for (b, want) in m.blocks().iter().zip(rows) {
        assert_eq!(b.id().as_str(), want.0);
        assert_eq!(b.block_type(), want.1);
        assert_eq!(b.text(), want.2);
        assert_eq!(
            b.child_ids()
                .iter()
                .map(BlockId::as_str)
                .collect::<Vec<_>>(),
            want.3
        );
        if let Some(text) = b.rich_text() {
            assert!(text.runs().is_empty());
        }
    }
    for name in ["P", "Q", "G", "N"] {
        assert_eq!(s.is_retired_id(&id(name)), retired.contains(&name));
    }
    println!(
        "SDK024_PROJECTED_ACTUAL model r={} projectedBytes={} roots={:?} rows={:?} retired={:?} history={:?} undo={:?} redo={:?} historyEntries={} outboundEntries={} gap={:?}",
        num(s.context().base_revision),
        s.projection_bytes(),
        m.root_child_ids(),
        m.blocks()
            .iter()
            .map(|b| (b.id().as_str(), b.block_type(), b.text(), b.child_ids()))
            .collect::<Vec<_>>(),
        ["P", "Q", "G", "N"]
            .into_iter()
            .filter(|name| s.is_retired_id(&id(name)))
            .collect::<Vec<_>>(),
        s.history_summary(),
        s.undo_top(),
        s.redo_top(),
        s.history_handoffs().entries().len(),
        s.outbound_handoffs().entries().len(),
        s.outbound_handoffs().gap()
    );
}
fn primary_state(s: &ProjectedTransactionSession, r: u64) {
    use BlockType::{Group, Paragraph};
    let paragraph = |name, text| (name, Paragraph, Some(text), &[][..]);
    let g = ("G", Group, None, &["N"][..]);
    let q = paragraph("Q", "sun");
    let n = paragraph("N", "nest");
    let p = paragraph("P", if r == 0 { "Aé🙂Z" } else { "Aé!🙂Z" });
    match r {
        0 => model_state(s, 0, 15, &["P", "Q", "G"], &[p, q, g, n], &[]),
        1 => model_state(s, 1, 16, &["P", "Q", "G"], &[p, q, g, n], &[]),
        2 => model_state(s, 2, 16, &["Q", "P", "G"], &[q, p, g, n], &[]),
        3 => model_state(s, 3, 12, &["Q", "P"], &[q, p], &["G", "N"]),
        4 => model_state(s, 4, 9, &["P"], &[p], &["G", "N", "Q"]),
        _ => unreachable!(),
    }
    let h = s.history_summary();
    assert_eq!(h.undo_groups, r as usize);
    assert_eq!(h.redo_groups, 0);
    assert!(!h.typing_active);
    assert_eq!(h.barrier, None);
    assert_eq!(h.evicted_through, None);
    assert_eq!(s.redo_top(), None);
    if r == 0 {
        assert_eq!(s.undo_top(), None);
    } else {
        let top = s.undo_top().unwrap();
        assert_eq!(
            (top.first_revision, top.last_revision, top.transactions),
            (rev(r), rev(r), 1)
        );
    }
    assert_eq!(s.history_handoffs().entries().len(), r as usize);
    assert_eq!(s.outbound_handoffs().entries().len(), r as usize);
    assert_eq!(s.outbound_handoffs().gap(), None);
}
fn map_all(s: &ProjectedTransactionSession, v: &SelectionReadView, r: u64, label: &str) {
    use Affinity::{After, Before};
    use LogicalDirection::{Backward, Forward};
    let before = ("P", [3, 2, 2], Before, false, 3);
    let after = (
        "P",
        if r == 0 { [3, 2, 2] } else { [4, 3, 3] },
        After,
        false,
        if r == 0 { 3 } else { 4 },
    );
    expect_caret(
        mapped(
            s,
            v,
            caret(v, "P", 3, Before),
            &format!("{label}-pointBefore"),
        ),
        before,
    );
    expect_caret(
        mapped(
            s,
            v,
            caret(v, "P", 3, After),
            &format!("{label}-pointAfter"),
        ),
        after,
    );
    let q = ("Q", [3, 3, 3], After, false, 3);
    let n = ("N", [4, 4, 4], After, false, 4);
    let qb = mapped(
        s,
        v,
        range(v, ("Q", 3, After), ("P", 3, Before)),
        &format!("{label}-rangeBefore"),
    );
    let qa = mapped(
        s,
        v,
        range(v, ("Q", 3, After), ("P", 3, After)),
        &format!("{label}-rangeAfter"),
    );
    if r < 4 {
        let direction = if r < 2 { Backward } else { Forward };
        expect_range(qb, q, before, direction);
        expect_range(qa, q, after, direction);
    } else {
        expect_error(qb, lost(4, UnresolvedReason::DeletedBlock));
        expect_error(qa, lost(4, UnresolvedReason::DeletedBlock));
    }
    let ancestor = mapped(
        s,
        v,
        range(v, ("N", 4, After), ("P", 3, Before)),
        &format!("{label}-ancestorRange"),
    );
    if r < 3 {
        expect_range(ancestor, n, before, Backward);
    } else {
        expect_error(ancestor, lost(3, UnresolvedReason::DeletedAncestor));
    }
}
#[test]
fn projected_ordinary_map_preserves_budget_authority_and_original_roles() {
    use Affinity::After;
    let mut s = projected(primary_snapshot(), 16);
    let v = s.selection_read_view();
    same_context(v.context(), &s.context());
    primary_state(&s, 0);
    map_all(&s, &v, 0, "r0");
    changed(&mut s, splice("P", 3, 3, "!"), &["P"], false);
    primary_state(&s, 1);
    map_all(&s, &v, 1, "r1");
    let witness = Witness::take(&s);
    let refused = s.apply(TransactionBatch {
        context: s.context(),
        operations: vec![splice("N", 4, 4, "XX")],
    });
    assert!(matches!(
        refused,
        Err(ProjectedTransactionError::Projection(
            ProjectionAdmissionError::LimitExceeded { maximum: 16 }
        ))
    ));
    witness.verify(&s);
    primary_state(&s, 1);
    println!(
        "SDK024_PROJECTED_ACTUAL rejected projected LimitExceeded maximum=16 actualRevision={} cost={} preserved=true",
        num(s.context().base_revision),
        s.projection_bytes()
    );
    map_all(&s, &v, 1, "after-r1-refused");
    changed(
        &mut s,
        Operation::Move {
            target: MoveTarget::Block(id("Q")),
            parent: Parent::Root,
            index: 0,
        },
        &["Q"],
        true,
    );
    primary_state(&s, 2);
    map_all(&s, &v, 2, "r2");
    changed(&mut s, delete("G"), &["G", "N"], true);
    primary_state(&s, 3);
    map_all(&s, &v, 3, "r3");
    changed(&mut s, delete("Q"), &["Q"], true);
    primary_state(&s, 4);
    map_all(&s, &v, 4, "r4");
    let witness = Witness::take(&s);
    let old = v.resolve(caret(&v, "P", 3, After)).unwrap();
    same_context(old.context(), v.context());
    assert_eq!(v.context().base_revision, rev(0));
    let SelectionMapping::MappedCaret(endpoint) = old.mapping() else {
        panic!("expected original source caret")
    };
    assert_eq!(point(endpoint), ("P", [3, 2, 2], After, false, 3));
    witness.verify(&s);
    println!(
        "SDK024_PROJECTED_ACTUAL old-source current={} source={} old={:?} preserved=true",
        num(s.context().base_revision),
        num(v.context().base_revision),
        old.mapping()
    );
}
#[test]
fn actual_projected_count_expiry_and_outbound_gap_are_distinct() {
    use Affinity::After;
    use BlockType::Paragraph;
    let mut s = single("qa-projected-ref-expiry", "x", 256);
    let v0 = s.selection_read_view();
    changed(&mut s, splice("P", 1, 1, "!"), &["P"], false);
    let v1 = s.selection_read_view();
    for i in 2..=101 {
        let result = s
            .apply(TransactionBatch {
                context: s.context(),
                operations: vec![splice("P", i, i, "!")],
            })
            .unwrap();
        assert!(matches!(result, TransactionOutcome::Changed(_)));
        assert_eq!(s.context().base_revision, rev(i as u64));
        assert_eq!(s.projection_bytes(), i as u64 + 1);
    }
    let text = format!("x{}", "!".repeat(101));
    model_state(
        &s,
        101,
        102,
        &["P"],
        &[("P", Paragraph, Some(&text), &[])],
        &[],
    );
    let h = s.history_handoffs();
    let o = s.outbound_handoffs();
    assert_eq!(h.entries().len(), 100);
    assert_eq!(h.entries().front().unwrap().base_revision(), rev(1));
    assert_eq!(h.entries().back().unwrap().revision(), rev(101));
    assert_eq!(h.evicted_through(), Some(rev(1)));
    assert_eq!(h.barrier(), None);
    assert!(o.entries().is_empty());
    let gap = o.gap().unwrap();
    assert_eq!(
        (gap.from_revision(), gap.latest_revision()),
        (rev(0), rev(101))
    );
    println!(
        "SDK024_PROJECTED_ACTUAL expiry historyEntries={} first={} last={} evicted={:?} barrier={:?} outboundEntries={} gapFrom={} gapLatest={} cost={}",
        h.entries().len(),
        num(h.entries().front().unwrap().base_revision()),
        num(h.entries().back().unwrap().revision()),
        h.evicted_through(),
        h.barrier(),
        o.entries().len(),
        num(gap.from_revision()),
        num(gap.latest_revision()),
        s.projection_bytes()
    );
    expect_error(
        mapped(&s, &v0, caret(&v0, "P", 1, After), "expired-original-view"),
        RevisionMapError::HistoryUnavailable {
            source: rev(0),
            current: rev(101),
        },
    );
    expect_caret(
        mapped(
            &s,
            &v1,
            caret(&v1, "P", 2, After),
            "oldest-retained-projected",
        ),
        ("P", [102, 102, 102], After, false, 102),
    );
}
#[test]
fn projected_specialized_split_and_join_are_explicit_unsupported() {
    use Affinity::Before;
    use BlockType::Paragraph;
    let mut s = single("qa-projected-ref-split", "AB", 16);
    let v = s.selection_read_view();
    changed(
        &mut s,
        Operation::Split {
            target: id("P"),
            split_byte: 1,
            new_id: id("Q"),
            second_type: Paragraph,
        },
        &["P", "Q"],
        true,
    );
    model_state(
        &s,
        1,
        2,
        &["P", "Q"],
        &[
            ("P", Paragraph, Some("A"), &[]),
            ("Q", Paragraph, Some("B"), &[]),
        ],
        &[],
    );
    expect_error(
        mapped(
            &s,
            &v,
            caret(&v, "P", 1, Before),
            "actual-specialized-projected-split",
        ),
        RevisionMapError::UnsupportedTransition {
            base: rev(0),
            revision: rev(1),
        },
    );
    let mut s = projected(
        snapshot(
            "qa-projected-ref-join",
            &["P", "Q"],
            vec![p("P", "A"), p("Q", "B")],
        ),
        16,
    );
    let v = s.selection_read_view();
    changed(
        &mut s,
        Operation::Join {
            left: id("P"),
            right: id("Q"),
            survivor: id("P"),
        },
        &["P", "Q"],
        true,
    );
    model_state(
        &s,
        1,
        2,
        &["P"],
        &[("P", Paragraph, Some("AB"), &[])],
        &["Q"],
    );
    expect_error(
        mapped(
            &s,
            &v,
            caret(&v, "P", 1, Before),
            "actual-specialized-projected-join",
        ),
        RevisionMapError::UnsupportedTransition {
            base: rev(0),
            revision: rev(1),
        },
    );
}
#[test]
fn actual_projected_undo_redo_have_no_ordinary_map() {
    use Affinity::After;
    use BlockType::Paragraph;
    let mut s = single("qa-projected-ref-history", "A", 16);
    changed(&mut s, splice("P", 1, 1, "!"), &["P"], false);
    model_state(&s, 1, 2, &["P"], &[("P", Paragraph, Some("A!"), &[])], &[]);
    let v1 = s.selection_read_view();
    let UndoOutcome::Restored(undo) = s.undo(s.context()).unwrap() else {
        panic!("actual projected undo expected")
    };
    assert!(
        matches!(undo.transaction(),TransactionOutcome::Changed(t) if t.history_replay().is_some()&&t.change_set().is_err())
    );
    model_state(&s, 2, 1, &["P"], &[("P", Paragraph, Some("A"), &[])], &[]);
    let v2 = s.selection_read_view();
    expect_error(
        mapped(&s, &v1, caret(&v1, "P", 2, After), "actual-projected-undo"),
        RevisionMapError::UnsupportedTransition {
            base: rev(1),
            revision: rev(2),
        },
    );
    let UndoOutcome::Restored(redo) = s.redo(s.context()).unwrap() else {
        panic!("actual projected redo expected")
    };
    assert!(
        matches!(redo.transaction(),TransactionOutcome::Changed(t) if t.history_replay().is_some()&&t.change_set().is_err())
    );
    model_state(&s, 3, 2, &["P"], &[("P", Paragraph, Some("A!"), &[])], &[]);
    expect_error(
        mapped(&s, &v2, caret(&v2, "P", 1, After), "actual-projected-redo"),
        RevisionMapError::UnsupportedTransition {
            base: rev(2),
            revision: rev(3),
        },
    );
}
#[test]
fn same_actual_initial_snapshot_does_not_make_foreign_projected_lineage() {
    use Affinity::After;
    let snap = primary_snapshot();
    let a = projected(Arc::clone(&snap), 16);
    let b = projected(snap, 16);
    let wa = Witness::take(&a);
    let wb = Witness::take(&b);
    let av = a.selection_read_view();
    let ca = a.context();
    let cb = b.context();
    assert!(Arc::ptr_eq(
        a.revisioned_snapshot().view(),
        b.revisioned_snapshot().view()
    ));
    assert_eq!(ca.document_id, cb.document_id);
    assert_eq!(ca.schema_identity, cb.schema_identity);
    assert_eq!(ca.validation_profile, cb.validation_profile);
    assert_eq!(ca.base_revision, cb.base_revision);
    assert!(!ca.same_lineage(&cb));
    expect_error(
        mapped(
            &b,
            &av,
            caret(&av, "P", 3, After),
            "foreign-projected-lineage-same-admitted-snapshot",
        ),
        RevisionMapError::WrongScope,
    );
    let old = av.resolve(caret(&av, "P", 3, After)).unwrap();
    let SelectionMapping::MappedCaret(endpoint) = old.mapping() else {
        panic!("original actual view")
    };
    assert_eq!(point(endpoint), ("P", [3, 2, 2], After, false, 3));
    wa.verify(&a);
    wb.verify(&b);
    println!(
        "SDK024_PROJECTED_ACTUAL foreign sameLexical=true sameInitialArc=true distinctLineage=true original={:?} bothPreserved=true",
        old.mapping()
    );
}
