//! Test-only scoped operation trace candidate; actual native guarded owner, independent literal fixtures.
//! No production protocol, history export or portable authority.
#[path = "support/operation_replay_candidate.rs"]
mod candidate;
use candidate::{Refusal, Step, Trace, capture_forward, replay};
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaDefinition, SchemaRegistry,
    },
    block_store::Parent,
    guarded_session::{GuardedError, GuardedSnapshotView, GuardedTransactionSession},
    model::{BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    rich_text::{Mark, MarkSpan, RichText},
    transactions::{
        CommittedTransition, Operation, OperationEffect, OutboundGap, TransactionBatch,
        TransactionContext, TransactionOutcome,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistorySummary, UndoOutcome},
};
use std::{collections::VecDeque, sync::Arc};

const FORWARD: &[u8] = b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n";
const INVERSE: &[u8] = b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=1\nsuccessor=2\nforward=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\ninverse=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\n";
const NEAR_MAX: &[u8] = b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=18446744073709551613\nsuccessor=18446744073709551614\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n";
const DOC: &str = "qa-trace-046";
const OLD: &str = "Aé🙂Z";
const NEW: &str = "Aé🙂Z!";

fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn rev(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}
fn n(r: Revision) -> u64 {
    u64::from_le_bytes(r.bridge_v1_bytes())
}

#[derive(Clone, Copy)]
enum Variation {
    Initial,
    Final,
    QContent,
    QMark,
    Reorder,
    Missing,
    Group,
    Marked,
    OldMismatch,
    HLevel,
    TooMany,
    LongQ,
}

fn group(name: &str, children: Vec<BlockId>) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children,
        text: None,
    }
}
fn paragraph(name: &str, text: &str, marks: Vec<MarkSpan>) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), marks).unwrap()),
    }
}
fn heading(level: i64) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id("H"),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(RichText::try_new("title".into(), vec![]).unwrap()),
    }
}
fn owner(doc: &str, revision: u64, variant: Variation) -> GuardedTransactionSession {
    let def = SchemaDefinition::review_core();
    let identity = def.identity.clone();
    let reg = SchemaRegistry::new(vec![def]).unwrap();
    let schema = reg.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    let text = match variant {
        Variation::Final => NEW,
        Variation::OldMismatch => "Aé🙂Y",
        _ => OLD,
    };
    let level = match variant {
        Variation::Final => 5,
        Variation::HLevel => 3,
        _ => 2,
    };
    let qtext = match variant {
        Variation::QContent => "salt".into(),
        Variation::LongQ => "s".repeat(257),
        _ => "side".into(),
    };
    let qmark = if matches!(variant, Variation::QMark) {
        Mark::Emphasis
    } else {
        Mark::Bold
    };
    let children = match variant {
        Variation::Missing => vec![id("H")],
        Variation::Reorder => vec![id("H"), id("P")],
        _ => vec![id("P"), id("H")],
    };
    let mut roots = vec![id("G"), id("Q")];
    // Deliberately non-preorder admission input. The actual snapshot canonicalizes it.
    let mut rows = vec![
        paragraph("Q", &qtext, vec![MarkSpan::new(0, 4, qmark)]),
        heading(level),
        group("G", children),
    ];
    if !matches!(variant, Variation::Missing) {
        rows.push(if matches!(variant, Variation::Group) {
            group("P", vec![])
        } else {
            paragraph(
                "P",
                text,
                if matches!(variant, Variation::Marked) {
                    vec![MarkSpan::new(0, 1, Mark::Bold)]
                } else {
                    vec![]
                },
            )
        });
    }
    if matches!(variant, Variation::TooMany) {
        for k in 0..13 {
            let name = format!("R{k}");
            roots.push(id(&name));
            rows.push(paragraph(&name, "", vec![]));
        }
    }
    let snap = schema
        .admit_document(DocumentId::new(doc).unwrap(), rev(revision), roots, rows)
        .unwrap()
        .snapshot();
    GuardedTransactionSession::new(snap, vec![id("Q")]).unwrap()
}
fn initial() -> GuardedTransactionSession {
    owner(DOC, 0, Variation::Initial)
}

fn text_step(old: &str, new: &str) -> Step {
    Step::Text {
        id: "P".into(),
        old: old.into(),
        new: new.into(),
    }
}
fn heading_step(old: u8, new: u8) -> Step {
    Step::Heading {
        id: "H".into(),
        old,
        new,
    }
}
fn primary_trace() -> Trace {
    Trace::new(
        DOC,
        0,
        1,
        vec![text_step(OLD, NEW), heading_step(2, 5)],
        vec![heading_step(5, 2), text_step(NEW, OLD)],
    )
    .unwrap()
}

fn same_context(a: &TransactionContext, b: &TransactionContext) {
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
    assert!(a.same_lineage(b));
}
struct Before {
    view: GuardedSnapshotView,
    context: TransactionContext,
    history: HistorySummary,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    intake: VecDeque<Arc<CommittedTransition>>,
    outgoing: VecDeque<Arc<CommittedTransition>>,
    intake_charge: usize,
    intake_barrier: Option<Revision>,
    intake_evicted: Option<Revision>,
    outgoing_charge: usize,
    outgoing_gap: Option<OutboundGap>,
    retirement: Vec<(BlockId, bool)>,
}
impl Before {
    fn capture(o: &GuardedTransactionSession) -> Self {
        let view = o.view();
        let mut retirement: Vec<_> = view
            .blocks()
            .iter()
            .map(|b| (b.id().clone(), o.is_retired_id(b.id())))
            .collect();
        for name in ["P", "H", "Q", "absent"] {
            let i = id(name);
            retirement.push((i.clone(), o.is_retired_id(&i)));
        }
        Self {
            view,
            context: o.context(),
            history: o.history_summary(),
            undo: o.undo_top(),
            redo: o.redo_top(),
            intake: o.history_handoffs().entries().clone(),
            outgoing: o.outbound_handoffs().entries().clone(),
            intake_charge: o.history_handoffs().byte_charge(),
            intake_barrier: o.history_handoffs().barrier(),
            intake_evicted: o.history_handoffs().evicted_through(),
            outgoing_charge: o.outbound_handoffs().byte_charge(),
            outgoing_gap: o.outbound_handoffs().gap(),
            retirement,
        }
    }
    fn unchanged(&self, o: &GuardedTransactionSession) {
        assert!(std::ptr::eq(self.view.model(), o.view().model()));
        same_context(&self.context, &o.context());
        assert_eq!(self.history, o.history_summary());
        assert_eq!(self.undo, o.undo_top());
        assert_eq!(self.redo, o.redo_top());
        assert_eq!(self.intake.len(), o.history_handoffs().entries().len());
        assert_eq!(self.outgoing.len(), o.outbound_handoffs().entries().len());
        for (a, b) in self.intake.iter().zip(o.history_handoffs().entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (a, b) in self.outgoing.iter().zip(o.outbound_handoffs().entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        assert_eq!(self.intake_charge, o.history_handoffs().byte_charge());
        assert_eq!(self.intake_barrier, o.history_handoffs().barrier());
        assert_eq!(self.intake_evicted, o.history_handoffs().evicted_through());
        assert_eq!(self.outgoing_charge, o.outbound_handoffs().byte_charge());
        assert_eq!(self.outgoing_gap, o.outbound_handoffs().gap());
        for (i, v) in &self.retirement {
            assert_eq!(o.is_retired_id(i), *v);
        }
        assert!(o.verify_associations().is_ok());
    }
}

fn assert_model(v: &GuardedSnapshotView, revision: u64, changed: bool) {
    assert_eq!(v.model().document_id().as_str(), DOC);
    assert_eq!(n(v.revision()), revision);
    assert_eq!(v.schema_identity().id(), "solace.review-core");
    assert_eq!(v.schema_identity().version(), 1);
    assert_eq!(v.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(v.root_child_ids(), [id("G"), id("Q")]);
    let blocks = v.blocks();
    assert_eq!(
        blocks.iter().map(|b| b.id().as_str()).collect::<Vec<_>>(),
        ["G", "P", "H", "Q"]
    );
    let [g, p, h, q] = blocks else {
        panic!("four exact rows");
    };
    assert_eq!(g.block_type(), BlockType::Group);
    assert_eq!(g.properties(), BlockProperties::Empty);
    assert_eq!(g.child_ids(), [id("P"), id("H")]);
    assert!(g.rich_text().is_none());
    for (b, kind, parent) in [
        (p, BlockType::Paragraph, Parent::Block(id("G"))),
        (h, BlockType::Heading, Parent::Block(id("G"))),
        (q, BlockType::Paragraph, Parent::Root),
    ] {
        assert_eq!(b.block_type(), kind);
        assert!(b.child_ids().is_empty());
        assert_eq!(v.model().parent_of(b.id()).unwrap(), &parent);
    }
    assert_eq!(v.model().parent_of(g.id()).unwrap(), &Parent::Root);
    assert_eq!(p.properties(), BlockProperties::Empty);
    assert_eq!(q.properties(), BlockProperties::Empty);
    assert_eq!(p.text(), Some(if changed { NEW } else { OLD }));
    assert!(p.rich_text().unwrap().runs().is_empty());
    assert_eq!(
        h.properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(if changed { 5 } else { 2 }).unwrap()
        }
    );
    assert_eq!(h.text(), Some("title"));
    assert!(h.rich_text().unwrap().runs().is_empty());
    assert_eq!(q.text(), Some("side"));
    let qr = q.rich_text().unwrap().runs();
    assert_eq!(qr.len(), 1);
    assert_eq!((qr[0].start_byte(), qr[0].end_byte()), (0, 4));
    assert_eq!(qr[0].marks().iter().collect::<Vec<_>>(), [Mark::Bold]);
}
fn state(
    o: &GuardedTransactionSession,
    label: &str,
    revision: u64,
    changed: bool,
    undo: usize,
    redo: usize,
    queues: usize,
) {
    let v = o.view();
    assert_model(&v, revision, changed);
    let hs = o.history_summary();
    assert_eq!(
        (hs.undo_groups, hs.redo_groups, hs.typing_active),
        (undo, redo, false)
    );
    assert!(hs.barrier.is_none() && hs.evicted_through.is_none());
    assert_eq!(o.history_handoffs().entries().len(), queues);
    assert_eq!(o.outbound_handoffs().entries().len(), queues);
    for b in v.blocks() {
        assert!(!o.is_retired_id(b.id()));
    }
    o.verify_associations().unwrap();
    println!(
        "CORE046_STATE {label} revision={} P={:?} H={} Q=side:bold0..4 undo={} redo={} history={} outbound={}",
        n(v.revision()),
        v.blocks()[1].text().unwrap(),
        if let BlockProperties::Heading { level } = v.blocks()[2].properties() {
            level.get()
        } else {
            0
        },
        hs.undo_groups,
        hs.redo_groups,
        o.history_handoffs().entries().len(),
        o.outbound_handoffs().entries().len()
    );
}
fn top(o: &GuardedTransactionSession, redo: bool, r: u64) {
    let g = if redo { o.redo_top() } else { o.undo_top() }.unwrap();
    assert_eq!(
        (n(g.first_revision), n(g.last_revision), g.transactions),
        (r, r, 1)
    );
    assert!(g.logical_bytes > 0);
}
fn effects(
    t: &Arc<CommittedTransition>,
    o: &GuardedTransactionSession,
    label: &str,
    inverse: bool,
    base: u64,
) {
    assert_eq!((n(t.base_revision()), n(t.revision())), (base, base + 1));
    assert!(t.context().same_lineage(&o.context()));
    let e = t.effects();
    assert_eq!(e.len(), 2);
    assert!(t.history_replay().is_none());
    let (ti, hi, text, end, level, affected) = if inverse {
        (1, 0, OLD, 9, 2, [id("H"), id("P")])
    } else {
        (0, 1, NEW, 8, 5, [id("P"), id("H")])
    };
    assert_eq!(e[ti].operation_index, ti);
    assert_eq!(e[hi].operation_index, hi);
    match &e[ti].effect {
        OperationEffect::TextSplice {
            id: target,
            start_byte,
            end_byte,
            inserted_text,
        } => {
            assert_eq!(target, &id("P"));
            assert_eq!(
                (*start_byte, *end_byte, inserted_text.as_str()),
                (0, end, text)
            );
            println!(
                "CORE046_EFFECT {label} index={ti} text target={} start={} end={} insert={:?}",
                target.as_str(),
                start_byte,
                end_byte,
                inserted_text
            );
        }
        _ => panic!("actual TextSplice expected"),
    }
    match &e[hi].effect {
        OperationEffect::Properties {
            id: target,
            entries,
        } => {
            assert_eq!(target, &id("H"));
            assert_eq!(
                entries,
                &vec![("level".into(), PropertyValue::Integer(level))]
            );
            println!(
                "CORE046_EFFECT {label} index={hi} heading target={} level={}",
                target.as_str(),
                level
            );
        }
        _ => panic!("actual Properties expected"),
    }
    let cs = t.change_set().unwrap();
    assert_eq!(cs.affected_block_ids(), affected);
    assert!(!cs.root_list_changed());
    assert_eq!(cs.records().count(), 2);
    assert!(Arc::ptr_eq(
        t,
        o.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        t,
        o.outbound_handoffs().entries().back().unwrap()
    ));
}
fn restored(out: UndoOutcome) -> Arc<CommittedTransition> {
    match out {
        UndoOutcome::Restored(x) => match x.into_parts().0 {
            TransactionOutcome::Changed(t) => t,
            _ => panic!("actual history changed required"),
        },
        _ => panic!("history must restore"),
    }
}
fn replay_effect(
    t: &Arc<CommittedTransition>,
    direction: HistoryDirection,
    affected: [BlockId; 2],
    label: &str,
) {
    assert!(t.effects().is_empty());
    assert!(t.change_set().is_err());
    let x = t.history_replay().unwrap();
    assert_eq!(x.direction(), direction);
    assert_eq!(
        (x.transaction_count(), x.record_count(), x.root_touched()),
        (1, 2, false)
    );
    assert_eq!(x.affected_ids(), affected);
    println!(
        "CORE046_HISTORY {label} direction={:?} transactions={} records={} affected={:?} root={}",
        x.direction(),
        x.transaction_count(),
        x.record_count(),
        x.affected_ids()
            .iter()
            .map(BlockId::as_str)
            .collect::<Vec<_>>(),
        x.root_touched()
    );
}

// Independent checked accepted typed descriptor capture; byte-exact canonical frame;
// independent fresh owner replay and inverse are actual ordinary transactions.
#[test]
fn real_export_and_independent_forward_inverse_match_literal_semantics() {
    let plan = primary_trace();
    assert_eq!(plan.canonical_bytes(), FORWARD);
    let parsed = Trace::decode(FORWARD).unwrap();
    assert_eq!(parsed, plan);
    assert_eq!(parsed.canonical_bytes(), FORWARD);
    assert_eq!((parsed.base(), parsed.successor()), (0, 1));
    let mut original = initial();
    let base = original.view();
    state(&original, "original-initial", 0, false, 0, 0, 0);
    let accepted = capture_forward(&mut original, &base, &plan).unwrap();
    assert_eq!(accepted.frame, FORWARD);
    effects(
        &accepted.transition,
        &original,
        "original-forward",
        false,
        0,
    );
    state(&original, "original-forward", 1, true, 1, 0, 1);
    top(&original, false, 1);
    assert_model(&base, 0, false);
    let forward_view = original.view();
    let forward_owner = Before::capture(&original);
    let mut independent = initial();
    assert!(!original.context().same_lineage(&independent.context()));
    let ft = replay(&mut independent, &base, &accepted.frame).unwrap();
    effects(&ft, &independent, "independent-forward", false, 0);
    state(&independent, "independent-forward", 1, true, 1, 0, 1);
    top(&independent, false, 1);
    let inverse_plan = Trace::decode(&accepted.frame)
        .unwrap()
        .inverse_as_ordinary()
        .unwrap();
    let inverse_bytes = inverse_plan.canonical_bytes();
    assert_eq!(inverse_bytes, INVERSE);
    assert_eq!(Trace::decode(INVERSE).unwrap(), inverse_plan);
    let mut separate = owner(DOC, 1, Variation::Final);
    assert!(!separate.context().same_lineage(&original.context()));
    assert!(!separate.context().same_lineage(&independent.context()));
    state(&separate, "inverse-initial", 1, true, 0, 0, 0);
    let it = replay(&mut separate, &forward_view, &inverse_bytes).unwrap();
    effects(&it, &separate, "independent-inverse", true, 1);
    state(&separate, "independent-inverse", 2, false, 1, 0, 1);
    top(&separate, false, 2);
    forward_owner.unchanged(&original);
    assert_model(&forward_view, 1, true);
    assert_model(&base, 0, false);
    println!(
        "CORE046_FRAME forward-bytes={} inverse-bytes={} canonical=true",
        accepted.frame.len(),
        inverse_bytes.len()
    );
    // Native local private history is separately exercised, not serialized.
    let charge = original.history_summary().logical_bytes;
    let t = restored(original.undo(original.context()).unwrap());
    replay_effect(
        &t,
        HistoryDirection::Undo,
        [id("H"), id("P")],
        "original-undo",
    );
    state(&original, "original-undo", 2, false, 0, 1, 2);
    top(&original, true, 1);
    assert_eq!(original.history_summary().logical_bytes, charge);
    let t = restored(original.redo(original.context()).unwrap());
    replay_effect(
        &t,
        HistoryDirection::Redo,
        [id("P"), id("H")],
        "original-redo",
    );
    state(&original, "original-redo", 3, true, 1, 0, 3);
    top(&original, false, 1);
    assert_eq!(original.history_summary().logical_bytes, charge);
    assert_model(&base, 0, false);
    assert_model(&forward_view, 1, true);
}

#[test]
fn canonical_frame_parser_refuses_35_independent_inputs_atomically() {
    let cases: [(&str,Vec<u8>,Refusal);35]=[
       ("empty-frame", b"".to_vec(), Refusal::FrameExtent),
       ("missing-final-lf", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a".to_vec(), Refusal::InvalidFrame),
       ("crlf", b"solace-trace-candidate-v1\r\ndoc=qa-trace-046\r\nschema=solace.review-core@1\r\nprofile=core-validation-v1\r\nbase=0\r\nsuccessor=1\r\nforward=2\r\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\r\nH|H|2|5\r\ninverse=2\r\nH|H|5|2\r\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\r\n".to_vec(), Refusal::InvalidFrame),
       ("extra-trailing-lf", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n\n".to_vec(), Refusal::InvalidFrame),
       ("version2", b"solace-trace-candidate-v2\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::UnsupportedVersion),
       ("unknown-field", b"solace-trace-candidate-v1\ndocument=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidFrame),
       ("wrong-schema", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=fixture.unadmitted@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::UnsupportedSchema),
       ("wrong-profile", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=fixture.other-profile\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::UnsupportedProfile),
       ("empty-document", b"solace-trace-candidate-v1\ndoc=\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidIdentity),
       ("document-forbidden-delimiter", b"solace-trace-candidate-v1\ndoc=qa|trace\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidIdentity),
       ("document-33-ascii", b"solace-trace-candidate-v1\ndoc=DDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidIdentity),
       ("target-id-empty", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT||41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT||41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidIdentity),
       ("target-id-too-long", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|PPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPP|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|PPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPPP|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidIdentity),
       ("base-leading-zero", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=00\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidFrame),
       ("revision-not-successor", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=2\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::RevisionRange),
       ("revision-overflow", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=18446744073709551615\nsuccessor=0\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::RevisionRange),
       ("inverse-successor-overflow", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=18446744073709551614\nsuccessor=18446744073709551615\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::RevisionRange),
       ("forward-empty", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=0\ninverse=0\n".to_vec(), Refusal::OperationLimit),
       ("forward-count-five", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=5\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\nH|H2|2|5\nH|H3|2|5\nH|H4|2|5\ninverse=5\nH|H4|5|2\nH|H3|5|2\nH|H2|5|2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::OperationLimit),
       ("unknown-op", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nM|P|G|1\nH|H|2|5\ninverse=2\nH|H|5|2\nM|P|G|0\n".to_vec(), Refusal::UnsupportedOperation),
       ("hex-odd", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|a|21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|21|a\n".to_vec(), Refusal::InvalidText),
       ("hex-uppercase", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41C3A9F09F99825A|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a21|41C3A9F09F99825A\n".to_vec(), Refusal::InvalidText),
       ("hex-nonhex", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|zz|21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|21|zz\n".to_vec(), Refusal::InvalidText),
       ("invalid-utf8", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|c0af|21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|21|c0af\n".to_vec(), Refusal::InvalidText),
       ("text-257-bytes", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|6161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161|21\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|21|6161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161\n".to_vec(), Refusal::InvalidText),
       ("heading-level-zero", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|0\ninverse=2\nH|H|0|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidLevel),
       ("heading-level-seven", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|7\ninverse=2\nH|H|7|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::InvalidLevel),
       ("duplicate-target", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nT|P|41c3a9f09f99825a21|21\ninverse=2\nT|P|21|41c3a9f09f99825a21\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::DuplicateTarget),
       ("declared-nochange-text", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a\nH|H|2|5\ninverse=2\nH|H|5|2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a\n".to_vec(), Refusal::NoChange),
       ("declared-nochange-heading", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|2\ninverse=2\nH|H|2|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::NoChange),
       ("missing-inverse-row", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=1\nH|H|5|2\n".to_vec(), Refusal::IncompleteInverse),
       ("inverse-order-wrong", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\nH|H|5|2\n".to_vec(), Refusal::IncompleteInverse),
       ("inverse-old-new-conflict", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|H|5|3\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::IncompleteInverse),
       ("inverse-target-conflict", b"solace-trace-candidate-v1\ndoc=qa-trace-046\nschema=solace.review-core@1\nprofile=core-validation-v1\nbase=0\nsuccessor=1\nforward=2\nT|P|41c3a9f09f99825a|41c3a9f09f99825a21\nH|H|2|5\ninverse=2\nH|X|5|2\nT|P|41c3a9f09f99825a21|41c3a9f09f99825a\n".to_vec(), Refusal::IncompleteInverse),
       ("frame-8193", vec![b'A'; 8193], Refusal::FrameExtent),
    ];
    for (label, input, expected) in cases {
        let mut o = initial();
        let witness = o.view();
        let before = Before::capture(&o);
        assert_eq!(
            Trace::decode(&input).err(),
            Some(expected),
            "{label}: parse"
        );
        assert_eq!(
            replay(&mut o, &witness, &input).err(),
            Some(expected),
            "{label}: replay"
        );
        before.unchanged(&o);
        println!("CORE046_REFUSAL {label} reason={expected:?} unchanged=true");
    }
}

fn reject(
    label: &str,
    mut o: GuardedTransactionSession,
    witness: GuardedSnapshotView,
    expected: Refusal,
) {
    let before = Before::capture(&o);
    assert_eq!(
        replay(&mut o, &witness, FORWARD).err(),
        Some(expected),
        "{label}"
    );
    before.unchanged(&o);
    println!("CORE046_REFUSAL {label} reason={expected:?} unchanged=true");
}
#[test]
fn exact_scope_witness_and_late_target_refusal_are_atomic() {
    let source = initial();
    let other = owner("qa-other-trace", 0, Variation::Initial);
    reject(
        "wrong-actual-document",
        owner("qa-other-trace", 0, Variation::Initial),
        source.view(),
        Refusal::WrongBase,
    );
    let mut at_one = initial();
    let v = at_one.view();
    replay(&mut at_one, &v, FORWARD).unwrap();
    reject(
        "wrong-actual-revision",
        at_one,
        source.view(),
        Refusal::WrongBase,
    );
    reject(
        "wrong-witness-binding",
        initial(),
        other.view(),
        Refusal::WrongBase,
    );
    reject(
        "same-identity-witness-content-differs",
        owner(DOC, 0, Variation::QContent),
        source.view(),
        Refusal::WitnessMismatch,
    );
    reject(
        "same-identity-witness-mark-differs",
        owner(DOC, 0, Variation::QMark),
        source.view(),
        Refusal::WitnessMismatch,
    );
    reject(
        "same-identity-witness-order-differs",
        owner(DOC, 0, Variation::Reorder),
        source.view(),
        Refusal::WitnessMismatch,
    );
    for (label, variant, error) in [
        ("missing-target", Variation::Missing, Refusal::TargetMissing),
        ("wrong-kind", Variation::Group, Refusal::TargetKind),
        ("marked-target", Variation::Marked, Refusal::MarkedTarget),
        (
            "old-text-mismatch",
            Variation::OldMismatch,
            Refusal::TargetMismatch,
        ),
        (
            "late-heading-level-mismatch",
            Variation::HLevel,
            Refusal::TargetMismatch,
        ),
        (
            "view-block-count-limit",
            Variation::TooMany,
            Refusal::ViewLimit,
        ),
        ("view-text-leaf-limit", Variation::LongQ, Refusal::ViewLimit),
    ] {
        let o = owner(DOC, 0, variant);
        let witness = o.view();
        reject(label, o, witness, error);
    }
}

#[test]
fn protected_native_delete_and_local_move_inverse_are_not_portable_trace() {
    let mut guarded = initial();
    let before = Before::capture(&guarded);
    let batch = TransactionBatch {
        context: guarded.context(),
        operations: vec![Operation::Delete {
            target: DeletionTarget::Block(id("Q")),
        }],
    };
    assert_eq!(
        guarded.apply(batch).err(),
        Some(GuardedError::PreservationRequired {
            operation_index: Some(0)
        })
    );
    before.unchanged(&guarded);
    println!(
        "CORE046_NATIVE_REFUSAL protected-delete reason=PreservationRequired op=0 unchanged=true"
    );
    let mut local = initial();
    let old = local.view();
    let batch = TransactionBatch {
        context: local.context(),
        operations: vec![Operation::Move {
            target: MoveTarget::Block(id("P")),
            parent: Parent::Block(id("G")),
            index: 1,
        }],
    };
    let TransactionOutcome::Changed(t) = local.apply(batch).unwrap() else {
        panic!("actual move");
    };
    assert_eq!(t.effects().len(), 1);
    assert!(
        matches!(&t.effects()[0].effect,OperationEffect::Move{id:target,source_parent,source_index,destination_parent,destination_index} if target==&id("P") && source_parent==&Parent::Block(id("G")) && *source_index==0 && destination_parent==&Parent::Block(id("G")) && *destination_index==1)
    );
    assert_eq!(n(local.context().base_revision), 1);
    assert_eq!(
        local
            .view()
            .model()
            .ordered_children(&Parent::Block(id("G")))
            .unwrap(),
        [id("H"), id("P")]
    );
    let t = restored(local.undo(local.context()).unwrap());
    assert_eq!(
        t.history_replay().unwrap().direction(),
        HistoryDirection::Undo
    );
    assert_model(&local.view(), 2, false);
    assert_model(&old, 0, false);
    println!(
        "CORE046_LOCAL_MOVE changed=1 order=H,P undo=2 order=P,H portable=UnsupportedOperation"
    );
}

#[test]
fn finite_typed_extent_and_revision_calibration_not_native_application() {
    let parsed = Trace::decode(NEAR_MAX).unwrap();
    assert_eq!(
        (parsed.base(), parsed.successor()),
        (u64::MAX - 2, u64::MAX - 1)
    );
    assert_eq!(parsed.canonical_bytes(), NEAR_MAX);
    assert_eq!(
        Trace::new(
            DOC,
            u64::MAX - 1,
            u64::MAX,
            vec![heading_step(2, 5)],
            vec![heading_step(5, 2)]
        )
        .err(),
        Some(Refusal::RevisionRange)
    );
    let mut f = Vec::new();
    let mut i = Vec::new();
    for k in 0..4 {
        let id = format!("P{k}");
        f.push(Step::Text {
            id: id.clone(),
            old: "a".repeat(256),
            new: "b".repeat(256),
        });
        i.insert(
            0,
            Step::Text {
                id,
                old: "b".repeat(256),
                new: "a".repeat(256),
            },
        );
    }
    assert_eq!(
        Trace::new(DOC, 0, 1, f, i).err(),
        Some(Refusal::FrameExtent)
    );
    println!(
        "CORE046_PARSE near-max-base={} successor={} actual-native=NotRun typed-frame-extent=Refused",
        parsed.base(),
        parsed.successor()
    );
}
