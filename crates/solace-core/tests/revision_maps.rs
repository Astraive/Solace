//! Literal native checks from independent expected-only bank
//! 82b9e09ea404164cc069b987d4bd5be82468cbad5b62531031f4ffd2922c7034
//! and focus-after-range supplement
//! 10dd67b697bd897d8bee2f6f103301733fe40750a59285c9beac223c8e0a4a34.
//! Real checked transactions and genuine held views only; no stale edit.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    model::{BlockId, BlockType, DocumentId},
    rich_text::RichText,
    selection_mapping::{
        AnchorRequest, EndpointRole, MappedEndpoint, SelectionMapping, SelectionProjection,
        SelectionReadView, SelectionRequest, UnresolvedEndpoint, UnresolvedReason,
        revision_maps::RevisionMapError,
    },
    text_offsets::{Affinity, LogicalDirection, OffsetUnit, TextOffset},
    transactions::{
        Operation, TransactionBatch, TransactionContext, TransactionError, TransactionOutcome,
        TransactionSession,
    },
    undo::UndoOutcome,
};
use std::sync::Arc;

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn rev(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}
fn number(r: Revision) -> u64 {
    u64::from_le_bytes(r.bridge_v1_bytes())
}
fn paragraph(name: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}
fn session(doc: &str, roots: &[&str], rows: Vec<SchemaBlockInput>) -> TransactionSession {
    let registry = SchemaRegistry::new(vec![SchemaDefinition::review_core()]).unwrap();
    let schema = registry
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let snapshot = schema
        .admit_document(
            DocumentId::new(doc).unwrap(),
            Revision::initial(),
            roots.iter().map(|s| id(s)).collect(),
            rows,
        )
        .ok()
        .unwrap()
        .snapshot();
    TransactionSession::new(snapshot)
}
fn primary() -> TransactionSession {
    session(
        "qa-revision-map",
        &["P1", "P2", "G1"],
        vec![
            paragraph("P3", "nested"),
            paragraph("P2", "sun"),
            SchemaBlockInput {
                id: id("G1"),
                block_type: "group".into(),
                properties: vec![],
                child_ids: vec![id("P3")],
                text: None,
            },
            paragraph("P1", "Ae\u{301}🙂Z"),
        ],
    )
}
fn single(doc: &str, text: &str) -> TransactionSession {
    session(doc, &["P1"], vec![paragraph("P1", text)])
}
fn splice(name: &str, start: i64, end: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(name),
        start_byte: start,
        end_byte: end,
        text: text.into(),
    }
}
fn deletion(name: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(name)),
    }
}
fn anchor(c: &TransactionContext, name: &str, byte: i64, affinity: Affinity) -> AnchorRequest {
    AnchorRequest::new(
        c.clone(),
        id(name),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        affinity,
    )
}
fn caret(v: &SelectionReadView, name: &str, byte: i64, affinity: Affinity) -> SelectionRequest {
    SelectionRequest::Caret(anchor(v.context(), name, byte, affinity))
}
fn range(
    v: &SelectionReadView,
    a: (&str, i64, Affinity),
    f: (&str, i64, Affinity),
) -> SelectionRequest {
    SelectionRequest::Range {
        anchor: anchor(v.context(), a.0, a.1, a.2),
        focus: anchor(v.context(), f.0, f.1, f.2),
    }
}
fn same_context(a: &TransactionContext, b: &TransactionContext) {
    assert!(a.same_lineage(b));
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
}
fn changed(s: &mut TransactionSession, op: Operation, affected: &[&str], root: bool) {
    let original = s.context();
    let outcome = s
        .apply(TransactionBatch {
            context: original.clone(),
            operations: vec![op],
        })
        .unwrap();
    let TransactionOutcome::Changed(record) = outcome else {
        panic!("expected committed transition")
    };
    assert_eq!(record.base_revision(), original.base_revision);
    assert_eq!(record.revision(), s.context().base_revision);
    assert_eq!(
        record.base_revision().checked_next(),
        Some(record.revision())
    );
    let view = record.change_set().unwrap();
    assert_eq!(
        view.affected_block_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        affected
    );
    assert_eq!(view.root_list_changed(), root);
    assert_eq!(record.effects().len(), 1);
    assert_eq!(record.effects()[0].operation_index, 0);
    println!(
        "CORE041_ACTUAL transition {}->{} affected={:?} rootChanged={}",
        number(record.base_revision()),
        number(record.revision()),
        view.affected_block_ids(),
        view.root_list_changed()
    );
}
fn assert_model(s: &TransactionSession, revision: u64, roots: &[&str], text: &[(&str, &str)]) {
    let snap = s.snapshot();
    let model = snap.model();
    assert_eq!(snap.revision(), rev(revision));
    assert_eq!(
        model
            .root_child_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        roots
    );
    for (name, value) in text {
        assert_eq!(model.lookup(&id(name)).unwrap().text(), Some(*value));
    }
    if roots.contains(&"G1") {
        assert_eq!(model.lookup(&id("G1")).unwrap().child_ids(), &[id("P3")]);
    }
    println!(
        "CORE041_ACTUAL model revision={} roots={:?} text={:?}",
        number(snap.revision()),
        model.root_child_ids(),
        text.iter()
            .map(|(name, _)| (*name, model.lookup(&id(name)).unwrap().text().unwrap()))
            .collect::<Vec<_>>()
    );
}
fn mapped(
    s: &TransactionSession,
    v: &SelectionReadView,
    request: SelectionRequest,
    case: &str,
) -> Result<SelectionProjection, RevisionMapError> {
    let snap = s.snapshot();
    let ctx = s.context();
    let summary = s.history_summary();
    let undo = s.undo_top();
    let redo = s.redo_top();
    let h = s.history_handoffs();
    let history = h.entries().clone();
    let hcharge = h.byte_charge();
    let hbar = h.barrier();
    let hev = h.evicted_through();
    let o = s.outbound_handoffs();
    let outbound = o.entries().clone();
    let ocharge = o.byte_charge();
    let ogap = o.gap();
    let retired = ["P1", "P2", "G1", "P3"].map(|x| s.is_retired_id(&id(x)));
    let result = s.map_selection_from(v, request);
    assert!(Arc::ptr_eq(&snap, &s.snapshot()));
    same_context(&ctx, &s.context());
    assert_eq!(s.history_summary(), summary);
    assert_eq!(s.undo_top(), undo);
    assert_eq!(s.redo_top(), redo);
    let h = s.history_handoffs();
    let o = s.outbound_handoffs();
    assert_eq!(h.entries().len(), history.len());
    assert!(
        h.entries()
            .iter()
            .zip(&history)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert_eq!(o.entries().len(), outbound.len());
    assert!(
        o.entries()
            .iter()
            .zip(&outbound)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert_eq!(
        (h.byte_charge(), h.barrier(), h.evicted_through()),
        (hcharge, hbar, hev)
    );
    assert_eq!((o.byte_charge(), o.gap()), (ocharge, ogap));
    assert_eq!(
        ["P1", "P2", "G1", "P3"].map(|x| s.is_retired_id(&id(x))),
        retired
    );
    match &result {
        Ok(p) => {
            same_context(p.context(), &ctx);
            println!(
                "CORE041_ACTUAL map case={case} source={} current={} result={:?} preserved=true",
                number(v.context().base_revision),
                number(ctx.base_revision),
                p.mapping()
            );
        }
        Err(e) => println!(
            "CORE041_ACTUAL map case={case} source={} current={} error={e:?} preserved=true",
            number(v.context().base_revision),
            number(ctx.base_revision)
        ),
    }
    result
}
type Point<'a> = (&'a str, [u32; 3], Affinity, bool, u32);
fn actual_point(p: &MappedEndpoint) -> Point<'_> {
    let b = p.boundary();
    (
        p.block_id().as_str(),
        [b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal()],
        p.affinity(),
        p.adjusted(),
        p.last_mechanical_byte(),
    )
}
fn expect_caret(result: Result<SelectionProjection, RevisionMapError>, expected: Point<'_>) {
    let result = result.unwrap();
    let SelectionMapping::MappedCaret(p) = result.mapping() else {
        panic!("expected mapped caret")
    };
    assert_eq!(actual_point(p), expected);
}
fn expect_range(
    result: Result<SelectionProjection, RevisionMapError>,
    a: Point<'_>,
    f: Point<'_>,
    d: LogicalDirection,
) {
    let result = result.unwrap();
    let SelectionMapping::MappedRange(p) = result.mapping() else {
        panic!("expected mapped range")
    };
    assert_eq!(actual_point(p.anchor()), a);
    assert_eq!(actual_point(p.focus()), f);
    assert_eq!(p.direction(), d);
}
fn expect_error(result: Result<SelectionProjection, RevisionMapError>, expected: RevisionMapError) {
    match result {
        Err(e) => assert_eq!(e, expected),
        Ok(_) => panic!("unexpected mapped selection"),
    }
}
fn expect_source_error(
    result: Result<SelectionProjection, RevisionMapError>,
    class: &str,
    reason: &str,
) {
    let Err(RevisionMapError::InvalidSource(TransactionError::Rejected(e))) = result else {
        panic!("expected original typed source refusal")
    };
    assert_eq!(
        (
            e.class(),
            e.reason(),
            e.profile(),
            e.operation_index(),
            e.limit()
        ),
        (class, reason, CORE_VALIDATION_PROFILE, None, None)
    );
}
fn lost(revision: u64, role: EndpointRole, reason: UnresolvedReason) -> RevisionMapError {
    RevisionMapError::EndpointLost {
        revision: rev(revision),
        affected: vec![UnresolvedEndpoint { role, reason }],
    }
}
fn cross(v: &SelectionReadView, focus_affinity: Affinity) -> SelectionRequest {
    range(v, ("P2", 3, Affinity::After), ("P1", 4, focus_affinity))
}

#[test]
fn independent_ranges_and_carets_follow_both_affinities_and_stable_move() {
    use Affinity::{After, Before};
    use LogicalDirection::{Backward, Forward};
    let mut s = primary();
    let v0 = s.selection_read_view();
    assert_model(
        &s,
        0,
        &["P1", "P2", "G1"],
        &[("P1", "Ae\u{301}🙂Z"), ("P2", "sun"), ("P3", "nested")],
    );
    let p2 = ("P2", [3, 3, 3], After, false, 3);
    for (r, b, a, d) in [
        (0, [4, 3, 2], [4, 3, 2], Backward),
        (1, [4, 3, 2], [5, 4, 3], Backward),
        (2, [3, 2, 2], [4, 3, 3], Backward),
        (3, [3, 2, 2], [4, 3, 3], Forward),
    ] {
        match r {
            0 => {}
            1 => {
                changed(&mut s, splice("P1", 4, 4, "!"), &["P1"], false);
                assert_model(
                    &s,
                    1,
                    &["P1", "P2", "G1"],
                    &[("P1", "Ae\u{301}!🙂Z"), ("P2", "sun"), ("P3", "nested")],
                );
            }
            2 => {
                changed(&mut s, splice("P1", 1, 4, "é"), &["P1"], false);
                assert_model(
                    &s,
                    2,
                    &["P1", "P2", "G1"],
                    &[("P1", "Aé!🙂Z"), ("P2", "sun"), ("P3", "nested")],
                );
            }
            3 => {
                changed(
                    &mut s,
                    Operation::Move {
                        target: MoveTarget::Block(id("P2")),
                        parent: Parent::Root,
                        index: 0,
                    },
                    &["P2"],
                    true,
                );
                assert_model(
                    &s,
                    3,
                    &["P2", "P1", "G1"],
                    &[("P1", "Aé!🙂Z"), ("P2", "sun"), ("P3", "nested")],
                );
            }
            _ => unreachable!(),
        }
        let bp = ("P1", b, Before, false, b[0]);
        let ap = ("P1", a, After, false, a[0]);
        expect_caret(
            mapped(
                &s,
                &v0,
                caret(&v0, "P1", 4, Before),
                &format!("r0-r{r}-before"),
            ),
            bp,
        );
        expect_caret(
            mapped(
                &s,
                &v0,
                caret(&v0, "P1", 4, After),
                &format!("r0-r{r}-after"),
            ),
            ap,
        );
        expect_range(
            mapped(
                &s,
                &v0,
                cross(&v0, Before),
                &format!("r0-r{r}-range-before"),
            ),
            p2,
            bp,
            d,
        );
        expect_range(
            mapped(&s, &v0, cross(&v0, After), &format!("r0-r{r}-range-after")),
            p2,
            ap,
            d,
        );
    }
    changed(&mut s, deletion("P2"), &["P2"], true);
    assert_model(&s, 4, &["P1", "G1"], &[("P1", "Aé!🙂Z"), ("P3", "nested")]);
    assert!(s.is_retired_id(&id("P2")));
    expect_error(
        mapped(&s, &v0, cross(&v0, Before), "r0-r4-direct-anchor-loss"),
        lost(4, EndpointRole::Anchor, UnresolvedReason::DeletedBlock),
    );
    expect_error(
        mapped(
            &s,
            &v0,
            cross(&v0, After),
            "r0-r4-direct-anchor-loss-focus-after",
        ),
        lost(4, EndpointRole::Anchor, UnresolvedReason::DeletedBlock),
    );
    expect_caret(
        mapped(
            &s,
            &v0,
            caret(&v0, "P1", 4, After),
            "r0-r4-surviving-P1-caret",
        ),
        ("P1", [4, 3, 3], After, false, 4),
    );
    expect_error(
        mapped(
            &s,
            &v0,
            caret(&v0, "P2", 3, After),
            "r0-r4-deleted-P2-caret",
        ),
        lost(4, EndpointRole::Caret, UnresolvedReason::DeletedBlock),
    );
}
#[test]
fn actual_intermediate_view_maps_exact_replacement_boundary() {
    use Affinity::{After, Before};
    let mut s = primary();
    changed(&mut s, splice("P1", 4, 4, "!"), &["P1"], false);
    let v1 = s.selection_read_view();
    changed(&mut s, splice("P1", 1, 4, "é"), &["P1"], false);
    expect_caret(
        mapped(
            &s,
            &v1,
            caret(&v1, "P1", 4, Before),
            "r1-r2-boundary-before",
        ),
        ("P1", [3, 2, 2], Before, false, 3),
    );
    expect_caret(
        mapped(&s, &v1, caret(&v1, "P1", 5, After), "r1-r2-boundary-after"),
        ("P1", [4, 3, 3], After, false, 4),
    );
}
#[test]
fn genuine_view_scope_and_original_checked_request_refusals() {
    use Affinity::{After, Before};
    let mut s = primary();
    let v = s.selection_read_view();
    let f = primary();
    let foreign = f.selection_read_view();
    expect_error(
        mapped(
            &s,
            &foreign,
            caret(&foreign, "P1", 4, Before),
            "foreign-source-held-view",
        ),
        RevisionMapError::WrongScope,
    );
    let mut schema = v.context().clone();
    schema.schema_identity = SchemaIdentity::new("solace.other", 1).unwrap();
    expect_source_error(
        mapped(
            &s,
            &v,
            SelectionRequest::Caret(anchor(&schema, "P1", 4, Before)),
            "source-request-wrong-schema",
        ),
        "schema-mismatch",
        "unsupported-schema",
    );
    let mut profile = v.context().clone();
    profile.validation_profile = "core-validation-v999".into();
    expect_source_error(
        mapped(
            &s,
            &v,
            SelectionRequest::Caret(anchor(&profile, "P1", 4, Before)),
            "source-request-wrong-profile",
        ),
        "schema-mismatch",
        "unsupported-validation-profile",
    );
    expect_source_error(
        mapped(
            &s,
            &v,
            caret(&foreign, "P1", 4, Before),
            "source-request-wrong-lineage",
        ),
        "invalid-target",
        "wrong-document",
    );
    expect_error(
        mapped(
            &s,
            &v,
            SelectionRequest::Unrequested,
            "source-request-unrequested",
        ),
        RevisionMapError::Unrequested,
    );
    expect_source_error(
        mapped(&s, &v, caret(&v, "P1", 3, After), "source-mid-utf8-scalar"),
        "invalid-range",
        "not-scalar-boundary",
    );
    expect_source_error(
        mapped(
            &s,
            &v,
            caret(&v, "P1", 2, After),
            "source-scalar-not-grapheme",
        ),
        "invalid-range",
        "not-grapheme-boundary",
    );
    changed(&mut s, splice("P1", 4, 4, "!"), &["P1"], false);
    expect_source_error(
        mapped(
            &s,
            &v,
            SelectionRequest::Caret(anchor(&s.context(), "P1", 4, Before)),
            "source-request-stale",
        ),
        "stale-revision",
        "base-revision-mismatch",
    );
}
#[test]
fn deletion_of_ancestor_retains_original_lost_role_without_rebind() {
    use Affinity::{After, Before};
    let mut s = primary();
    let v = s.selection_read_view();
    changed(&mut s, deletion("G1"), &["G1", "P3"], true);
    assert_model(
        &s,
        1,
        &["P1", "P2"],
        &[("P1", "Ae\u{301}🙂Z"), ("P2", "sun")],
    );
    assert!(s.is_retired_id(&id("G1")));
    assert!(s.is_retired_id(&id("P3")));
    expect_error(
        mapped(
            &s,
            &v,
            range(&v, ("P3", 6, After), ("P1", 4, Before)),
            "ancestor-loss",
        ),
        lost(1, EndpointRole::Anchor, UnresolvedReason::DeletedAncestor),
    );
}
#[test]
fn range_collapse_refuses_rather_than_guessing_roles() {
    use Affinity::{After, Before};
    let mut s = primary();
    let v = s.selection_read_view();
    changed(&mut s, splice("P1", 1, 4, ""), &["P1"], false);
    assert_model(&s, 1, &["P1", "P2", "G1"], &[("P1", "A🙂Z")]);
    expect_error(
        mapped(
            &s,
            &v,
            range(&v, ("P1", 1, Before), ("P1", 4, After)),
            "range-ambiguous-collapse",
        ),
        RevisionMapError::AmbiguousCollapse { revision: rev(1) },
    );
}
#[test]
fn actual_new_grapheme_uses_shared_existing_affinity_adjustment() {
    use Affinity::{After, Before};
    let mut s = single("qa-revision-map-egc", "aX");
    let v = s.selection_read_view();
    changed(&mut s, splice("P1", 1, 1, "\u{301}"), &["P1"], false);
    assert_model(&s, 1, &["P1"], &[("P1", "a\u{301}X")]);
    expect_caret(
        mapped(&s, &v, caret(&v, "P1", 1, Before), "egc-merge-before"),
        ("P1", [0, 0, 0], Before, true, 1),
    );
    expect_caret(
        mapped(&s, &v, caret(&v, "P1", 1, After), "egc-merge-after"),
        ("P1", [3, 2, 1], After, false, 3),
    );
}
#[test]
fn real_count_eviction_refuses_expired_but_maps_oldest_contiguous_source() {
    use Affinity::After;
    let mut s = single("qa-revision-map-expiry", "x");
    let v0 = s.selection_read_view();
    changed(&mut s, splice("P1", 1, 1, "!"), &["P1"], false);
    let v1 = s.selection_read_view();
    for i in 2..=101 {
        let outcome = s
            .apply(TransactionBatch {
                context: s.context(),
                operations: vec![splice("P1", i, i, "!")],
            })
            .unwrap();
        assert!(matches!(outcome, TransactionOutcome::Changed(_)));
        assert_eq!(s.context().base_revision, rev(i as u64));
    }
    let text = format!("x{}", "!".repeat(101));
    assert_model(&s, 101, &["P1"], &[("P1", &text)]);
    let history = s.history_handoffs();
    assert_eq!(history.entries().len(), 100);
    assert_eq!(history.entries().front().unwrap().base_revision(), rev(1));
    assert_eq!(history.entries().back().unwrap().revision(), rev(101));
    assert_eq!(history.evicted_through(), Some(rev(1)));
    assert_eq!(history.barrier(), None);
    println!(
        "CORE041_ACTUAL expiry entries={} first={} last={} evicted={:?} barrier={:?} charge={}",
        history.entries().len(),
        number(history.entries().front().unwrap().base_revision()),
        number(history.entries().back().unwrap().revision()),
        history.evicted_through(),
        history.barrier(),
        history.byte_charge()
    );
    expect_error(
        mapped(&s, &v0, caret(&v0, "P1", 1, After), "expired-r0"),
        RevisionMapError::HistoryUnavailable {
            source: rev(0),
            current: rev(101),
        },
    );
    expect_caret(
        mapped(&s, &v1, caret(&v1, "P1", 2, After), "oldest-contiguous-r1"),
        ("P1", [102, 102, 102], After, false, 102),
    );
}
#[test]
fn genuine_split_join_and_local_history_replays_require_recovery() {
    use Affinity::{After, Before};
    let mut s = single("qa-revision-map-split", "AB");
    let v = s.selection_read_view();
    changed(
        &mut s,
        Operation::Split {
            target: id("P1"),
            split_byte: 1,
            new_id: id("P2"),
            second_type: BlockType::Paragraph,
        },
        &["P1", "P2"],
        true,
    );
    assert_model(&s, 1, &["P1", "P2"], &[("P1", "A"), ("P2", "B")]);
    expect_error(
        mapped(&s, &v, caret(&v, "P1", 1, Before), "specialized-split"),
        RevisionMapError::UnsupportedTransition {
            base: rev(0),
            revision: rev(1),
        },
    );
    let mut s = session(
        "qa-revision-map-join",
        &["P1", "P2"],
        vec![paragraph("P1", "A"), paragraph("P2", "B")],
    );
    let v = s.selection_read_view();
    changed(
        &mut s,
        Operation::Join {
            left: id("P1"),
            right: id("P2"),
            survivor: id("P1"),
        },
        &["P1", "P2"],
        true,
    );
    assert_model(&s, 1, &["P1"], &[("P1", "AB")]);
    assert!(s.is_retired_id(&id("P2")));
    expect_error(
        mapped(&s, &v, caret(&v, "P1", 1, Before), "specialized-join"),
        RevisionMapError::UnsupportedTransition {
            base: rev(0),
            revision: rev(1),
        },
    );
    let mut s = single("qa-revision-map-replay", "A");
    changed(&mut s, splice("P1", 1, 1, "!"), &["P1"], false);
    let v1 = s.selection_read_view();
    let UndoOutcome::Restored(undo) = s.undo(s.context()).unwrap() else {
        panic!("expected actual undo")
    };
    assert!(
        matches!(undo.transaction(),TransactionOutcome::Changed(t) if t.history_replay().is_some() && t.change_set().is_err())
    );
    assert_model(&s, 2, &["P1"], &[("P1", "A")]);
    let v2 = s.selection_read_view();
    expect_error(
        mapped(&s, &v1, caret(&v1, "P1", 2, After), "undo-unsupported"),
        RevisionMapError::UnsupportedTransition {
            base: rev(1),
            revision: rev(2),
        },
    );
    let UndoOutcome::Restored(redo) = s.redo(s.context()).unwrap() else {
        panic!("expected actual redo")
    };
    assert!(
        matches!(redo.transaction(),TransactionOutcome::Changed(t) if t.history_replay().is_some() && t.change_set().is_err())
    );
    assert_model(&s, 3, &["P1"], &[("P1", "A!")]);
    expect_error(
        mapped(&s, &v2, caret(&v2, "P1", 1, After), "redo-unsupported"),
        RevisionMapError::UnsupportedTransition {
            base: rev(2),
            revision: rev(3),
        },
    );
}
#[test]
fn genuine_no_change_and_rejection_create_no_mapping_revision() {
    use Affinity::Before;
    let mut s = primary();
    let v = s.selection_read_view();
    let snap = s.snapshot();
    let summary = s.history_summary();
    assert!(matches!(
        s.apply(TransactionBatch {
            context: s.context(),
            operations: vec![splice("P1", 0, 0, "")]
        })
        .unwrap(),
        TransactionOutcome::NoChange { .. }
    ));
    let rejection = s.apply(TransactionBatch {
        context: s.context(),
        operations: vec![splice("P1", 3, 3, "X")],
    });
    assert!(
        matches!(rejection,Err(TransactionError::Rejected(e)) if e.class()=="invalid-range" && e.reason()=="not-scalar-boundary" && e.operation_index()==Some(0))
    );
    assert!(Arc::ptr_eq(&snap, &s.snapshot()));
    same_context(v.context(), &s.context());
    assert_eq!(s.history_summary(), summary);
    assert!(s.history_handoffs().entries().is_empty());
    assert!(s.outbound_handoffs().entries().is_empty());
    println!(
        "CORE041_ACTUAL nochange-and-refusal revision={} handoff={} outbound={} snapshotSame=true",
        number(s.context().base_revision),
        s.history_handoffs().entries().len(),
        s.outbound_handoffs().entries().len()
    );
    expect_caret(
        mapped(
            &s,
            &v,
            caret(&v, "P1", 4, Before),
            "nochange-reject-original",
        ),
        ("P1", [4, 3, 2], Before, false, 4),
    );
}
