//! Actual native driver against authored CORE-021 synthetic selection literals.
//! Guarded split/join candidate arithmetic is intentionally not an oracle.
mod selection_fixtures;

use selection_fixtures::{
    AnchorLit, BASES, BaseLit, CaseLit, GUARDED, ORDINARY, OpLit, SelectionLit,
};
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaBoundSnapshot, SchemaDefinition,
        SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockType, DocumentId, DocumentSnapshot},
    rich_text::RichText,
    selection_mapping::{
        AnchorRequest, EndpointRole, MappedEndpoint, SelectionCarryError, SelectionMapping,
        SelectionProjection, SelectionReadView, SelectionRequest, UnresolvedReason,
    },
    text_offsets::{Affinity, LogicalDirection, OffsetUnit, TextOffset, TextOffsets},
    transactions::TransactionError,
    transactions::{
        CommittedTransition, Operation, TransactionBatch, TransactionContext, TransactionOutcome,
        TransactionSession,
    },
};
use std::sync::Arc;

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn parent(value: Option<&str>) -> Parent {
    value.map_or(Parent::Root, |v| Parent::Block(id(v)))
}
fn affinity(after: bool) -> Affinity {
    if after {
        Affinity::After
    } else {
        Affinity::Before
    }
}
fn direction(value: &str) -> LogicalDirection {
    match value {
        "forward" => LogicalDirection::Forward,
        "backward" => LogicalDirection::Backward,
        "collapsed" => LogicalDirection::Collapsed,
        _ => panic!("invalid fixture direction {value}"),
    }
}
fn role(value: &str) -> EndpointRole {
    match value {
        "caret" => EndpointRole::Caret,
        "anchor" => EndpointRole::Anchor,
        "focus" => EndpointRole::Focus,
        _ => panic!("invalid fixture role {value}"),
    }
}
fn operation(value: &OpLit) -> Operation {
    match *value {
        OpLit::Text {
            target,
            start,
            end,
            text,
        } => Operation::ReplaceText {
            target: id(target),
            start_byte: start,
            end_byte: end,
            text: text.into(),
        },
        OpLit::Move {
            target,
            parent: p,
            index,
        } => Operation::Move {
            target: MoveTarget::Block(id(target)),
            parent: parent(p),
            index,
        },
        OpLit::Insert {
            parent: p,
            index,
            id: value,
            text,
        } => Operation::Insert {
            parent: parent(p),
            index,
            block: Block::paragraph(id(value), text.into()),
        },
        OpLit::Delete(value) => Operation::Delete {
            target: DeletionTarget::Block(id(value)),
        },
        OpLit::Mark {
            target,
            start,
            end,
            mark,
        } => Operation::EditMark {
            target: id(target),
            start_byte: start,
            end_byte: end,
            mark: mark.into(),
            action: MarkEditAction::Apply,
        },
        OpLit::Split {
            target,
            byte,
            new_id,
        } => Operation::Split {
            target: id(target),
            split_byte: byte,
            new_id: id(new_id),
            second_type: BlockType::Paragraph,
        },
        OpLit::Join {
            left,
            right,
            survivor,
        } => Operation::Join {
            left: id(left),
            right: id(right),
            survivor: id(survivor),
        },
    }
}
fn batch(context: TransactionContext, ops: &[OpLit]) -> TransactionBatch {
    TransactionBatch {
        context,
        operations: ops.iter().map(operation).collect(),
    }
}
fn assert_context(actual: &TransactionContext, expected: &TransactionContext) {
    assert_eq!(actual.document_id, expected.document_id);
    assert_eq!(actual.base_revision, expected.base_revision);
    assert_eq!(actual.schema_identity, expected.schema_identity);
    assert_eq!(actual.validation_profile, expected.validation_profile);
    assert!(actual.same_lineage(expected));
}
fn boundaries(text: &str) -> Vec<u32> {
    let table = TextOffsets::try_new(text).unwrap();
    (0..table.boundary_count())
        .map(|i| {
            table
                .resolve(TextOffset::new(
                    OffsetUnit::GraphemeOrdinal,
                    i64::try_from(i).unwrap(),
                ))
                .unwrap()
                .utf8_byte()
        })
        .collect()
}
fn admit(base: &BaseLit) -> TransactionSession {
    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let blocks = base
        .blocks
        .iter()
        .rev()
        .map(|block| SchemaBlockInput {
            id: id(block.id),
            block_type: block.kind.into(),
            properties: vec![],
            child_ids: block.children.iter().map(|x| id(x)).collect(),
            text: block.text.map(|text| {
                assert_eq!(boundaries(text), block.authored_boundaries);
                RichText::try_new(text.into(), vec![]).unwrap()
            }),
        })
        .collect();
    let snapshot = schema
        .admit_document(
            DocumentId::new(base.document).unwrap(),
            Revision::initial(),
            base.roots.iter().map(|x| id(x)).collect(),
            blocks,
        )
        .ok()
        .unwrap()
        .snapshot();
    TransactionSession::new(snapshot)
}
struct Seed {
    session: TransactionSession,
    prior: TransactionContext,
    historical: SelectionReadView,
}
fn seed(base: &BaseLit) -> Seed {
    let mut session = admit(base);
    let historical = session.selection_read_view();
    let block = base
        .blocks
        .iter()
        .find(|block| block.text.is_some())
        .unwrap();
    let end = i64::try_from(block.text.unwrap().len()).unwrap();
    // Two *actual accepted* revisions with matching restored semantic source,
    // for stale and missing-continuity controls, not fabricated revision stamps.
    let ctx = session.context();
    assert!(matches!(
        session
            .apply(batch(
                ctx,
                &[OpLit::Text {
                    target: block.id,
                    start: end,
                    end,
                    text: "!"
                }]
            ))
            .unwrap(),
        TransactionOutcome::Changed(_)
    ));
    let prior = session.context();
    assert_eq!(session.history_handoffs().entries().len(), 1);
    assert!(matches!(
        session
            .apply(batch(
                prior.clone(),
                &[OpLit::Text {
                    target: block.id,
                    start: end,
                    end: end + 1,
                    text: ""
                }]
            ))
            .unwrap(),
        TransactionOutcome::Changed(_)
    ));
    assert_eq!(session.history_handoffs().entries().len(), 2);
    for b in base.blocks {
        let snapshot = session.snapshot();
        assert_eq!(snapshot.model().lookup(&id(b.id)).unwrap().text(), b.text);
    }
    Seed {
        session,
        prior,
        historical,
    }
}
fn requested_anchor(seed: &Seed, lit: AnchorLit) -> AnchorRequest {
    let mut ctx = match lit.revision {
        "R" => seed.session.context(),
        "previous(R)" => seed.prior.clone(),
        "previous(previous(R))" => seed.historical.context().clone(),
        other => panic!("not a source revision {other}"),
    };
    ctx.document_id = DocumentId::new(lit.document).unwrap();
    AnchorRequest::new(
        ctx,
        id(lit.block),
        TextOffset::new(OffsetUnit::Utf8Byte, lit.byte),
        affinity(lit.after),
    )
}
fn requested(seed: &Seed, lit: SelectionLit) -> SelectionRequest {
    match lit {
        SelectionLit::Unrequested => SelectionRequest::Unrequested,
        SelectionLit::Caret(a) => SelectionRequest::Caret(requested_anchor(seed, a)),
        SelectionLit::Range { anchor, focus } => SelectionRequest::Range {
            anchor: requested_anchor(seed, anchor),
            focus: requested_anchor(seed, focus),
        },
    }
}
fn endpoint(actual: &MappedEndpoint, expected: AnchorLit, model: &DocumentSnapshot) {
    assert_eq!(actual.block_id(), &id(expected.block));
    assert_eq!(i64::from(actual.byte_offset()), expected.byte);
    assert_eq!(actual.affinity(), affinity(expected.after));
    let table =
        TextOffsets::try_new(model.lookup(actual.block_id()).unwrap().text().unwrap()).unwrap();
    assert_eq!(
        actual.boundary(),
        table
            .resolve(TextOffset::new(OffsetUnit::Utf8Byte, expected.byte))
            .unwrap()
    );
}
fn refusal(error: TransactionError, case: &CaseLit) {
    let TransactionError::Rejected(error) = error else {
        panic!("expected validation refusal, got {error:?}")
    };
    assert_eq!(Some(error.class()), case.expected.class);
    assert_eq!(Some(error.reason()), case.expected.reason);
    assert_eq!(error.operation_index(), case.expected.operation_index);
    assert_eq!(error.profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(error.limit(), None);
}
fn result_error<T>(result: Result<T, TransactionError>) -> TransactionError {
    match result {
        Ok(_) => panic!("unexpected admission"),
        Err(error) => error,
    }
}
struct Handoffs {
    history: Vec<Arc<CommittedTransition>>,
    outbound: Vec<Arc<CommittedTransition>>,
    history_charge: usize,
    outbound_charge: usize,
    barrier: Option<Revision>,
    evicted: Option<Revision>,
    gap: Option<solace_core::transactions::OutboundGap>,
}
impl Handoffs {
    fn capture(s: &TransactionSession) -> Self {
        Self {
            history: s.history_handoffs().entries().iter().cloned().collect(),
            outbound: s.outbound_handoffs().entries().iter().cloned().collect(),
            history_charge: s.history_handoffs().byte_charge(),
            outbound_charge: s.outbound_handoffs().byte_charge(),
            barrier: s.history_handoffs().barrier(),
            evicted: s.history_handoffs().evicted_through(),
            gap: s.outbound_handoffs().gap(),
        }
    }
    fn assert_delta(&self, s: &TransactionSession, transition: Option<&Arc<CommittedTransition>>) {
        let h = s.history_handoffs();
        let o = s.outbound_handoffs();
        let extra = usize::from(transition.is_some());
        assert_eq!(h.entries().len(), self.history.len() + extra);
        assert_eq!(o.entries().len(), self.outbound.len() + extra);
        for (a, b) in self.history.iter().zip(h.entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (a, b) in self.outbound.iter().zip(o.entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        assert_eq!(h.barrier(), self.barrier);
        assert_eq!(h.evicted_through(), self.evicted);
        assert_eq!(o.gap(), self.gap);
        let charge = transition.map_or(0, |t| {
            assert!(Arc::ptr_eq(t, h.entries().back().unwrap()));
            assert!(Arc::ptr_eq(t, o.entries().back().unwrap()));
            t.handoff_charge().unwrap()
        });
        assert_eq!(h.byte_charge(), self.history_charge + charge);
        assert_eq!(o.byte_charge(), self.outbound_charge + charge);
    }
}
fn assert_unchanged(seed: &Seed, before: &Arc<SchemaBoundSnapshot>, handoffs: &Handoffs) {
    assert!(Arc::ptr_eq(before, &seed.session.snapshot()));
    handoffs.assert_delta(&seed.session, None);
    // Every old live identity is still live; newly proposed IDs remain unretired on refusal / nochange.
    for b in before.model().blocks() {
        assert!(!seed.session.is_retired_id(b.id()));
    }
    for candidate in ["Pnew", "P1b", "not-live"] {
        assert!(!seed.session.is_retired_id(&id(candidate)));
    }
}
fn text_preorder(model: &DocumentSnapshot) -> Vec<String> {
    fn visit(model: &DocumentSnapshot, ids: &[BlockId], out: &mut Vec<String>) {
        for id in ids {
            let b = model.lookup(id).unwrap();
            if b.text().is_some() {
                out.push(id.as_str().into());
            }
            visit(model, b.child_ids(), out);
        }
    }
    let mut out = vec![];
    visit(model, model.root_child_ids(), &mut out);
    out
}
fn assert_selection(case: &CaseLit, projection: &SelectionProjection, model: &DocumentSnapshot) {
    let exp = case.expected;
    match (exp.kind, projection.mapping()) {
        ("MappedCaret", SelectionMapping::MappedCaret(actual)) => {
            endpoint(actual, exp.anchor.unwrap(), model);
            assert_eq!(actual.adjusted(), exp.caret_adjusted.unwrap());
            if let Some(byte) = exp.mechanical_byte {
                assert_eq!(i64::from(actual.last_mechanical_byte()), byte);
            }
        }
        ("MappedRange", SelectionMapping::MappedRange(actual)) => {
            endpoint(actual.anchor(), exp.anchor.unwrap(), model);
            endpoint(actual.focus(), exp.focus.unwrap(), model);
            endpoint(
                actual.normalized_start(),
                exp.normalized_start.unwrap(),
                model,
            );
            endpoint(actual.normalized_end(), exp.normalized_end.unwrap(), model);
            assert_eq!(actual.direction(), direction(exp.direction.unwrap()));
            if let Some(adjusted) = exp.anchor_adjusted {
                assert_eq!(actual.anchor().adjusted(), adjusted);
            }
            if let Some(adjusted) = exp.focus_adjusted {
                assert_eq!(actual.focus().adjusted(), adjusted);
            }
        }
        ("Unrequested", SelectionMapping::Unrequested) => {}
        ("Unresolved", SelectionMapping::Unresolved(actual)) => {
            assert!(exp.no_fallback);
            let meaning = exp.reason_meaning.unwrap();
            let expected_reason = if meaning.contains("specialized") {
                UnresolvedReason::SpecializedMappingUnavailable
            } else if meaning.contains("ancestor") {
                UnresolvedReason::DeletedAncestor
            } else {
                UnresolvedReason::DeletedBlock
            };
            let roles = if exp.affected_roles.is_empty() {
                vec![EndpointRole::Caret]
            } else {
                exp.affected_roles.iter().map(|r| role(r)).collect()
            };
            assert_eq!(actual.affected().len(), roles.len());
            for (a, r) in actual.affected().iter().zip(&roles) {
                assert_eq!(a.role, *r);
                assert_eq!(a.reason, expected_reason);
            }
            match (actual.surviving(), exp.surviving_endpoint) {
                (Some((r, a)), Some(lit)) => {
                    assert!(!roles.contains(&r));
                    endpoint(a, lit, model)
                }
                (None, None) => {}
                _ => panic!("unexpected survivor evidence"),
            }
            assert!(matches!(
                projection.request_for_context(projection.context()),
                Err(SelectionCarryError::Unresolved)
            ));
        }
        _ => panic!("expected {}, got {:?}", exp.kind, projection.mapping()),
    }
}
fn run(case: &CaseLit) {
    eprintln!("actual fixture {}", case.id);
    let base = BASES.iter().find(|b| b.id == case.base).unwrap();
    let mut seed = seed(base);
    let before = seed.session.snapshot();
    let context = seed.session.context();
    let handoffs = Handoffs::capture(&seed.session);
    let exp = case.expected;
    if case.guard_note.is_some() && exp.kind == "Unresolved" {
        // Guarded coordinates are deliberately *not* compared with output.
        assert!(case.unapproved_candidate.is_some());
    }
    if let Some(direction_expected) = case.source_direction {
        let source = seed
            .session
            .resolve_selection(requested(&seed, case.source))
            .unwrap();
        let SelectionMapping::MappedRange(range) = source.mapping() else {
            panic!("missing source range")
        };
        assert_eq!(range.direction(), direction(direction_expected));
    }
    if exp.kind == "MappingUnavailable" {
        let source = seed
            .historical
            .resolve(requested(&seed, case.source))
            .unwrap();
        assert!(matches!(
            source.request_for_context(&context),
            Err(SelectionCarryError::MappingUnavailable)
        ));
        assert!(
            matches!(seed.session.resolve_selection(requested(&seed,case.source)),Err(TransactionError::Rejected(d)) if d.class()=="stale-revision")
        );
        assert_unchanged(&seed, &before, &handoffs);
        return;
    }
    if exp.kind == "RejectedResolution" {
        refusal(
            result_error(
                seed.session
                    .resolve_selection(requested(&seed, case.source)),
            ),
            case,
        );
        let request = requested(&seed, case.source);
        refusal(
            result_error(
                seed.session
                    .apply_with_selection(batch(context.clone(), case.ops), request),
            ),
            case,
        );
        assert_unchanged(&seed, &before, &handoffs);
        assert_context(&seed.session.context(), &context);
        return;
    }
    let prior = exp.source_selection.or(exp.prior_selection).map(|lit| {
        seed.session
            .resolve_selection(requested(&seed, lit))
            .unwrap()
    });
    let request = requested(&seed, case.source);
    let result = seed
        .session
        .apply_with_selection(batch(context.clone(), case.ops), request);
    if exp.kind == "Rejected" {
        refusal(result_error(result), case);
        assert_unchanged(&seed, &before, &handoffs);
        let old = prior.unwrap();
        let again = seed
            .session
            .resolve_selection(requested(&seed, case.source))
            .unwrap();
        assert_eq!(old.mapping(), again.mapping());
        assert_context(old.context(), again.context());
        assert_eq!(exp.accepted_transitions, Some(0));
        return;
    }
    let result = result.unwrap_or_else(|error| panic!("{}: {error:?}", case.id));
    let projection = result.selection();
    assert_context(projection.context(), &seed.session.context());
    if exp.kind == "NoChange" {
        let TransactionOutcome::NoChange {
            context: declared,
            revision,
        } = result.transaction()
        else {
            panic!("wrong outcome")
        };
        assert_context(declared, &context);
        assert_eq!(*revision, context.base_revision);
        assert_eq!(projection.mapping(), prior.unwrap().mapping());
        assert_unchanged(&seed, &before, &handoffs);
        assert_eq!(exp.accepted_transitions, Some(0));
        return;
    }
    assert_eq!(exp.revision, Some("successor(R)"));
    let TransactionOutcome::Changed(transition) = result.transaction() else {
        panic!("not Changed")
    };
    assert_context(transition.context(), &context);
    assert_eq!(
        transition.revision(),
        context.base_revision.checked_next().unwrap()
    );
    assert_eq!(projection.context().base_revision, transition.revision());
    handoffs.assert_delta(&seed.session, Some(transition));
    let current = seed.session.snapshot();
    assert!(!Arc::ptr_eq(&current, &before));
    assert_eq!(before.revision(), context.base_revision);
    let model = current.model();
    assert_selection(case, projection, model);
    for (target, text) in case.expected_text {
        assert_eq!(model.lookup(&id(target)).unwrap().text(), Some(*text));
    }
    for (target, expected) in case.expected_boundaries {
        assert_eq!(
            boundaries(model.lookup(&id(target)).unwrap().text().unwrap()),
            *expected
        );
    }
    if let Some(roots) = case.expected_root {
        assert_eq!(
            model
                .root_child_ids()
                .iter()
                .map(BlockId::as_str)
                .collect::<Vec<_>>(),
            roots
        );
    }
    for (target, children) in case.expected_children {
        assert_eq!(
            model
                .lookup(&id(target))
                .unwrap()
                .child_ids()
                .iter()
                .map(BlockId::as_str)
                .collect::<Vec<_>>(),
            *children
        );
    }
    if let Some(walk) = case.expected_text_preorder {
        assert_eq!(text_preorder(model), walk);
    }
    if let Some(intermediate) = case.intermediate {
        // Companion independent first-op dispatch establishes the authored
        // local checkpoint. The original two-op batch above accepted only
        // one transition; the companion is not an intermediate publication.
        let mut companion = seed_fixture(base);
        let req = requested(&companion, case.source);
        let ctx = companion.session.context();
        let one = companion
            .session
            .apply_with_selection(batch(ctx, &case.ops[..1]), req)
            .unwrap();
        let SelectionMapping::MappedCaret(mapped) = one.selection().mapping() else {
            panic!("missing intermediate caret")
        };
        let s = companion.session.snapshot();
        let actual = s.model().lookup(mapped.block_id()).unwrap().text().unwrap();
        assert_eq!(actual, intermediate.first_text);
        assert_eq!(boundaries(actual), intermediate.first_boundaries);
        assert_eq!(
            i64::from(mapped.last_mechanical_byte()),
            intermediate.first_mechanical_byte
        );
        assert_eq!(
            i64::from(mapped.byte_offset()),
            intermediate.first_mapped_byte
        );
        assert_eq!(mapped.adjusted(), intermediate.first_adjusted);
        let SelectionMapping::MappedCaret(final_caret) = projection.mapping() else {
            panic!("missing final caret")
        };
        assert_eq!(
            i64::from(final_caret.byte_offset()),
            intermediate.second_mapped_byte
        );
        assert_eq!(
            model.lookup(final_caret.block_id()).unwrap().text(),
            Some(intermediate.second_text)
        );
        assert_eq!(
            seed.session.history_handoffs().entries().len() - handoffs.history.len(),
            intermediate.published_transitions
        );
    }
}
fn seed_fixture(base: &BaseLit) -> Seed {
    seed(base)
}

#[test]
fn actual_driver_matches_42_independent_ordinary_cases() {
    assert_eq!(ORDINARY.len(), 42);
    for case in ORDINARY {
        run(case);
    }
}
#[test]
fn actual_driver_matches_nine_guarded_cases_without_specialized_guesses() {
    assert_eq!(GUARDED.len(), 9);
    for case in GUARDED {
        run(case);
    }
}
