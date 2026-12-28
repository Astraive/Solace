// Private independent fixture helpers for CORE-020. Actual transaction
// tests are assembled only against the owner's exact stable transaction API.
// These admitted fixtures use existing accepted #86/#89/#90 public model APIs.
use solace_core::{
    Revision,
    block_schema::{
        CORE_VALIDATION_PROFILE, SchemaBlockInput, SchemaBoundDocument, SchemaBoundSnapshot,
        SchemaDefinition, SchemaRegistry,
    },
    block_store::Parent,
    model::{BlockId, BlockProperties, BlockType, DocumentId},
    rich_text::{Mark, MarkSpan, RichText},
};
use std::sync::Arc;

fn bid(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}

fn parent(id: &str) -> Parent {
    Parent::Block(bid(id))
}

fn rich(text: &str, spans: &[(usize, usize, Mark)]) -> RichText {
    RichText::try_new(
        text.into(),
        spans
            .iter()
            .map(|&(a, b, m)| MarkSpan::new(a, b, m))
            .collect(),
    )
    .unwrap()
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

fn paragraph(id: &str, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(text),
    }
}

fn admitted(
    revision: Revision,
    roots: &[&str],
    blocks: Vec<SchemaBlockInput>,
) -> Arc<SchemaBoundSnapshot> {
    let definition = SchemaDefinition::review_core();
    let schema_id = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let bound = registry.bind(&schema_id, CORE_VALIDATION_PROFILE).unwrap();
    let doc: SchemaBoundDocument = bound
        .admit_document(
            DocumentId::new("independent-structural-review").unwrap(),
            revision,
            roots.iter().map(|id| bid(id)).collect(),
            blocks,
        )
        .unwrap();
    doc.snapshot()
}

fn reference() -> Arc<SchemaBoundSnapshot> {
    admitted(
        Revision::initial().checked_next().unwrap(),
        &["G", "H"],
        vec![
            paragraph("C", rich("other", &[])),
            group("H", &["C"]),
            paragraph("A", rich("ink", &[(0, 3, Mark::Bold)])),
            group("G", &["A", "B"]),
            paragraph("B", rich("note", &[])),
        ],
    )
}

type Row = (
    BlockId,
    BlockType,
    BlockProperties,
    Option<RichText>,
    Vec<BlockId>,
    Parent,
);
type Projection = (Revision, DocumentId, Vec<BlockId>, Vec<Row>);

fn project(snapshot: &SchemaBoundSnapshot) -> Projection {
    let rows = snapshot
        .blocks()
        .iter()
        .map(|b| {
            (
                b.id().clone(),
                b.block_type(),
                b.properties(),
                b.rich_text().cloned(),
                b.child_ids().to_vec(),
                snapshot.model().parent_of(b.id()).unwrap().clone(),
            )
        })
        .collect();
    (
        snapshot.revision(),
        snapshot.model().document_id().clone(),
        snapshot.root_child_ids().to_vec(),
        rows,
    )
}

use solace_core::{
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::PropertyValue,
    model::{Block, HeadingLevel},
    transactions::{
        AppliedCounts, CommittedTransition, CompatibilityReason, Operation, OperationEffect,
        OutboundGap, TransactionBatch, TransactionContext, TransactionError, TransactionOutcome,
        TransactionSession, ValidationDiagnostic,
    },
};

fn apply(
    s: &mut TransactionSession,
    operations: Vec<Operation>,
) -> Result<TransactionOutcome, TransactionError> {
    s.apply(TransactionBatch {
        context: s.context(),
        operations,
    })
}

fn changed(s: &mut TransactionSession, operations: Vec<Operation>) -> Arc<CommittedTransition> {
    match apply(s, operations) {
        Ok(TransactionOutcome::Changed(t)) => t,
        _ => panic!("expected one accepted transition"),
    }
}

fn moves(id: &str, parent: Parent, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(bid(id)),
        parent,
        index,
    }
}
fn delete(id: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(bid(id)),
    }
}
fn text(id: &str, start_byte: i64, end_byte: i64, text: String) -> Operation {
    Operation::ReplaceText {
        target: bid(id),
        start_byte,
        end_byte,
        text,
    }
}
fn split(id: &str, at: i64, new: &str, kind: BlockType) -> Operation {
    Operation::Split {
        target: bid(id),
        split_byte: at,
        new_id: bid(new),
        second_type: kind,
    }
}
fn join(left: &str, right: &str, survivor: &str) -> Operation {
    Operation::Join {
        left: bid(left),
        right: bid(right),
        survivor: bid(survivor),
    }
}
fn insert(id: &str, parent: Parent, index: usize) -> Operation {
    Operation::Insert {
        parent,
        index,
        block: Block::paragraph(bid(id), "new".into()),
    }
}

fn refusal(
    result: Result<TransactionOutcome, TransactionError>,
    class: &str,
    reason: &str,
    index: usize,
) -> ValidationDiagnostic {
    let Err(TransactionError::Rejected(d)) = result else {
        panic!("expected typed rejection")
    };
    assert_eq!(d.class(), class);
    assert_eq!(d.reason(), reason);
    assert_eq!(d.profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(d.operation_index(), Some(index));
    d
}

struct Checkpoint {
    snapshot: Arc<SchemaBoundSnapshot>,
    projection: Projection,
    context: TransactionContext,
    history_entries: Vec<Arc<CommittedTransition>>,
    history_charge: usize,
    evicted: Option<Revision>,
    barrier: Option<Revision>,
    outbound_entries: Vec<Arc<CommittedTransition>>,
    outbound_charge: usize,
    gap: Option<OutboundGap>,
}
fn checkpoint(s: &TransactionSession) -> Checkpoint {
    let snapshot = s.snapshot();
    Checkpoint {
        projection: project(&snapshot),
        snapshot,
        context: s.context(),
        history_entries: s.history_handoffs().entries().iter().cloned().collect(),
        history_charge: s.history_handoffs().byte_charge(),
        evicted: s.history_handoffs().evicted_through(),
        barrier: s.history_handoffs().barrier(),
        outbound_entries: s.outbound_handoffs().entries().iter().cloned().collect(),
        outbound_charge: s.outbound_handoffs().byte_charge(),
        gap: s.outbound_handoffs().gap(),
    }
}
fn unchanged(s: &TransactionSession, c: &Checkpoint) {
    let now = s.snapshot();
    let context = s.context();
    assert!(Arc::ptr_eq(&now, &c.snapshot));
    assert_eq!(project(&now), c.projection);
    assert!(context.same_lineage(&c.context));
    assert_eq!(context.document_id, c.context.document_id);
    assert_eq!(context.base_revision, c.context.base_revision);
    assert_eq!(context.schema_identity, c.context.schema_identity);
    assert_eq!(context.validation_profile, c.context.validation_profile);
    let h = s.history_handoffs();
    assert_eq!(h.entries().len(), c.history_entries.len());
    assert!(
        h.entries()
            .iter()
            .zip(&c.history_entries)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert_eq!(h.byte_charge(), c.history_charge);
    assert_eq!(h.evicted_through(), c.evicted);
    assert_eq!(h.barrier(), c.barrier);
    let o = s.outbound_handoffs();
    assert_eq!(o.entries().len(), c.outbound_entries.len());
    assert!(
        o.entries()
            .iter()
            .zip(&c.outbound_entries)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert_eq!(o.byte_charge(), c.outbound_charge);
    assert_eq!(o.gap(), c.gap);
}
fn order(s: &SchemaBoundSnapshot) -> Vec<&str> {
    s.blocks().iter().map(|b| b.id().as_str()).collect()
}

#[test]
fn newly_staged_ancestry_cycle_wins_over_position_and_success_keeps_descendants() {
    let mut s = TransactionSession::new(reference());
    let seed = changed(&mut s, vec![text("B", 4, 4, ".".into())]);
    let c = checkpoint(&s);
    let diag = refusal(
        apply(
            &mut s,
            vec![
                moves("H", parent("G"), 0),
                moves("G", parent("H"), usize::MAX),
            ],
        ),
        "invalid-target",
        "cycle",
        1,
    );
    assert_eq!(diag.limit(), None);
    unchanged(&s, &c);
    assert!(!s.is_retired_id(&bid("G")) && !s.is_retired_id(&bid("H")));
    // The second operation would not be cyclic against the original tree.
    // Match invalid-position control where no earlier edit made a cycle.
    refusal(
        apply(&mut s, vec![moves("G", parent("H"), usize::MAX)]),
        "invalid-range",
        "invalid-index",
        0,
    );
    unchanged(&s, &c);

    let t = changed(&mut s, vec![moves("H", parent("G"), 0)]);
    let v = s.snapshot();
    assert_eq!(t.base_revision(), c.snapshot.revision());
    assert_eq!(t.revision(), c.snapshot.revision().checked_next().unwrap());
    assert_eq!(v.root_child_ids(), &[bid("G")]);
    assert_eq!(order(&v), ["G", "H", "C", "A", "B"]);
    assert_eq!(
        v.model().ordered_children(&parent("G")).unwrap(),
        &[bid("H"), bid("A"), bid("B")]
    );
    assert_eq!(v.model().parent_of(&bid("H")).unwrap(), &parent("G"));
    assert_eq!(v.model().parent_of(&bid("C")).unwrap(), &parent("H"));
    let old_c = c.snapshot.model().lookup(&bid("C")).unwrap();
    let new_c = v.model().lookup(&bid("C")).unwrap();
    assert_eq!(new_c.id(), old_c.id());
    assert_eq!(new_c.rich_text(), old_c.rich_text());
    assert_eq!(new_c.properties(), old_c.properties());
    assert_eq!(t.effects().len(), 1);
    assert!(matches!(&t.effects()[0].effect, OperationEffect::Move {
        id,source_parent:Parent::Root,source_index:1,destination_parent,destination_index:0
    } if *id==bid("H") && *destination_parent==parent("G")));
    assert_eq!(c.snapshot.root_child_ids(), &[bid("G"), bid("H")]);
    assert_eq!(project(&c.snapshot), c.projection);
    assert!(Arc::ptr_eq(&seed, &s.history_handoffs().entries()[0]));
    assert!(Arc::ptr_eq(&t, &s.history_handoffs().entries()[1]));
    assert!(Arc::ptr_eq(&t, &s.outbound_handoffs().entries()[1]));
}

#[test]
fn split_join_left_survivor_is_net_noop_but_right_survivor_is_new_identity() {
    let heading = rich("Aé🙂", &[(0, 3, Mark::Bold), (3, 7, Mark::Emphasis)]);
    let base = admitted(
        Revision::initial(),
        &["K", "U"],
        vec![
            paragraph("U", rich("tail", &[])),
            SchemaBlockInput {
                id: bid("K"),
                block_type: "heading".into(),
                properties: vec![("level".into(), PropertyValue::Integer(3))],
                child_ids: vec![],
                text: Some(heading.clone()),
            },
        ],
    );
    let mut s = TransactionSession::new(base);
    let c = checkpoint(&s);
    let r = apply(
        &mut s,
        vec![split("K", 3, "D", BlockType::Heading), join("K", "D", "K")],
    )
    .unwrap();
    assert!(
        matches!(r, TransactionOutcome::NoChange { context, revision }
        if revision == c.snapshot.revision() && context.same_lineage(&c.context)
        && context.document_id == c.context.document_id
        && context.base_revision == c.context.base_revision
        && context.schema_identity == c.context.schema_identity
        && context.validation_profile == c.context.validation_profile)
    );
    unchanged(&s, &c);
    assert!(!s.is_retired_id(&bid("D")));
    assert!(!s.is_retired_id(&bid("K")));

    let t = changed(
        &mut s,
        vec![split("K", 3, "D", BlockType::Heading), join("K", "D", "D")],
    );
    let now = s.snapshot();
    assert_eq!(
        now.revision(),
        c.snapshot.revision().checked_next().unwrap()
    );
    assert_eq!(now.schema_identity(), c.snapshot.schema_identity());
    assert_eq!(now.validation_profile(), c.snapshot.validation_profile());
    assert!(s.context().same_lineage(&c.context));
    assert_eq!(now.root_child_ids(), &[bid("D"), bid("U")]);
    assert_eq!(order(&now), ["D", "U"]);
    let d = now.model().lookup(&bid("D")).unwrap();
    assert_eq!(d.block_type(), BlockType::Heading);
    assert_eq!(
        d.properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(3).unwrap()
        }
    );
    assert_eq!(d.rich_text(), Some(&heading));
    assert!(s.is_retired_id(&bid("K")));
    assert!(!s.is_retired_id(&bid("D")));
    assert_eq!(t.effects().len(), 2);
    assert_eq!(
        t.effects()[0].counts,
        AppliedCounts {
            live_blocks: 3,
            text_bytes: 11,
            property_bytes: 33
        }
    );
    assert_eq!(
        t.effects()[1].counts,
        AppliedCounts {
            live_blocks: 2,
            text_bytes: 11,
            property_bytes: 17
        }
    );
    assert!(matches!(&t.effects()[1].effect,OperationEffect::Join {
        left,right,survivor,parent:Parent::Root,survivor_index:0,old_left_byte_extent:3,removed
    } if *left==bid("K") && *right==bid("D") && *survivor==bid("D")&&*removed==bid("K")));
    assert_eq!(project(&c.snapshot), c.projection);
    let after = checkpoint(&s);
    refusal(
        apply(&mut s, vec![insert("K", Parent::Root, 0)]),
        "invalid-target",
        "duplicate-block-id",
        0,
    );
    unchanged(&s, &after);
    assert!(s.is_retired_id(&bid("K")));
}

#[test]
fn retired_parent_precedes_invalid_position_and_never_known_is_distinct() {
    let mut s = TransactionSession::new(reference());
    let original = checkpoint(&s);
    changed(&mut s, vec![delete("H")]);
    assert!(s.is_retired_id(&bid("H")) && s.is_retired_id(&bid("C")));
    let post = checkpoint(&s);
    for (destination, class, reason) in [
        (parent("H"), "invalid-target", "deleted-block"),
        (parent("never-known"), "invalid-target", "missing-block"),
        (parent("G"), "invalid-range", "invalid-index"),
    ] {
        refusal(
            apply(&mut s, vec![insert("F", destination, usize::MAX)]),
            class,
            reason,
            0,
        );
        unchanged(&s, &post);
        assert!(!s.is_retired_id(&bid("F")));
    }
    changed(&mut s, vec![insert("F", parent("G"), 1)]);
    let now = s.snapshot();
    assert_eq!(
        now.model().ordered_children(&parent("G")).unwrap(),
        &[bid("A"), bid("F"), bid("B")]
    );
    assert_eq!(project(&original.snapshot), original.projection);
    assert_eq!(project(&post.snapshot), post.projection);
}

#[test]
fn late_quota_after_real_move_and_split_cannot_be_legalized_by_later_delete() {
    let mut s = TransactionSession::new(reference());
    changed(&mut s, vec![text("B", 4, 4, ".".into())]);
    let c = checkpoint(&s);
    let diagnostic = refusal(
        apply(
            &mut s,
            vec![
                moves("H", parent("G"), 0),
                split("B", 2, "TEMP", BlockType::Paragraph),
                // Existing A is three UTF-8 bytes. This projects exactly max+1.
                text("A", 3, 3, "x".repeat(1_048_574)),
                delete("A"),
            ],
        ),
        "quota-rejected",
        "limit-exceeded",
        2,
    );
    assert_eq!(diagnostic.limit(), Some(("block-text-bytes", 1_048_576)));
    unchanged(&s, &c);
    assert!(!s.is_retired_id(&bid("TEMP")));
    assert!(!s.is_retired_id(&bid("A")));
    changed(&mut s, vec![insert("TEMP", parent("G"), 0)]);
    assert_eq!(
        s.snapshot().model().ordered_children(&parent("G")).unwrap(),
        &[bid("TEMP"), bid("A"), bid("B")]
    );
    assert_eq!(project(&c.snapshot), c.projection);
}

#[test]
fn known_type_or_sibling_incompatibility_is_distinct_and_rolls_back_prior_stage() {
    let mut s = TransactionSession::new(reference());
    changed(&mut s, vec![text("B", 4, 4, ".".into())]);
    let c = checkpoint(&s);
    let result = apply(
        &mut s,
        vec![
            moves("H", parent("G"), 0),
            // The known wrong second kind must be classified before the invalid
            // split position. It is not unknown-block-type and not invalid-parent.
            split("B", i64::MAX, "F", BlockType::Heading),
        ],
    );
    assert!(matches!(
        result,
        Err(TransactionError::Compatibility {
            operation_index: 1,
            reason: CompatibilityReason::SplitSiblingType
        })
    ));
    unchanged(&s, &c);
    assert!(!s.is_retired_id(&bid("F")));

    let result = apply(
        &mut s,
        vec![
            insert("F", parent("G"), 1),
            // A and B were adjacent in base. A valid staged insert makes them
            // nonadjacent while their actual types and parent remain compatible.
            join("A", "B", "A"),
        ],
    );
    assert!(matches!(
        result,
        Err(TransactionError::Compatibility {
            operation_index: 1,
            reason: CompatibilityReason::JoinNonAdjacent
        })
    ));
    unchanged(&s, &c);
    assert!(!s.is_retired_id(&bid("F")));

    let result = apply(
        &mut s,
        vec![moves("H", parent("G"), 0), join("A", "B", "C")],
    );
    assert!(matches!(
        result,
        Err(TransactionError::Compatibility {
            operation_index: 1,
            reason: CompatibilityReason::JoinInvalidSurvivor
        })
    ));
    unchanged(&s, &c);

    changed(&mut s, vec![insert("F", parent("G"), 1)]);
    assert_eq!(
        s.snapshot().model().ordered_children(&parent("G")).unwrap(),
        &[bid("A"), bid("F"), bid("B")]
    );
}
