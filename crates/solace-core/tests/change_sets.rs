use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaDefinition, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::{ChangeContinuityError, ChangeRecord, MarkAdjustment, MarkPatchRun},
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockType, DocumentId},
    property_edits::PropertyChange,
    rich_text::{
        Mark::{Bold, Emphasis},
        MarkSpan, RichText,
    },
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, TransactionBatch, TransactionOutcome, TransactionSession,
    },
};
use std::sync::Arc;
fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn parent(s: &str) -> Parent {
    Parent::Block(id(s))
}
fn rich(t: &str, marks: &[(usize, usize, solace_core::rich_text::Mark)]) -> RichText {
    RichText::try_new(
        t.into(),
        marks
            .iter()
            .map(|&(a, b, m)| MarkSpan::new(a, b, m))
            .collect(),
    )
    .unwrap()
}
fn group(s: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(s),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|name| id(name)).collect(),
        text: None,
    }
}
fn para(s: &str, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(s),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(text),
    }
}
fn session(name: &str, roots: Vec<BlockId>, blocks: Vec<SchemaBlockInput>) -> TransactionSession {
    let def = SchemaDefinition::review_core();
    let identity = def.identity.clone();
    let registry = SchemaRegistry::new(vec![def]).unwrap();
    let schema = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    TransactionSession::new(
        schema
            .admit_document(
                DocumentId::new(name).unwrap(),
                Revision::initial().checked_next().unwrap(),
                roots,
                blocks,
            )
            .unwrap()
            .snapshot(),
    )
}
fn docd() -> TransactionSession {
    session(
        "doc-d",
        vec![id("G"), id("H")],
        vec![
            group("G", &["A", "B"]),
            group("H", &["C"]),
            para("A", rich("ink", &[])),
            para("B", rich("note", &[])),
            para("C", rich("other", &[])),
        ],
    )
}
fn one(t: RichText) -> TransactionSession {
    session("one", vec![id("P")], vec![para("P", t)])
}
fn text(who: &str, a: i64, b: i64, t: &str) -> Operation {
    Operation::ReplaceText {
        target: id(who),
        start_byte: a,
        end_byte: b,
        text: t.into(),
    }
}
fn mark(who: &str, a: i64, b: i64, m: &str, action: MarkEditAction) -> Operation {
    Operation::EditMark {
        target: id(who),
        start_byte: a,
        end_byte: b,
        mark: m.into(),
        action,
    }
}
fn move_to(who: &str, p: Parent, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(who)),
        parent: p,
        index,
    }
}
fn delete(who: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(who)),
    }
}
fn changed(s: &mut TransactionSession, operations: Vec<Operation>) -> Arc<CommittedTransition> {
    match s
        .apply(TransactionBatch {
            context: s.context(),
            operations,
        })
        .unwrap()
    {
        TransactionOutcome::Changed(e) => e,
        _ => panic!("expected changed"),
    }
}
#[test]
fn actual_reference_local_splice_then_ordered_structural_batch() {
    let mut s = docd();
    let base = s.context();
    let old = s.snapshot();
    let request = SelectionRequest::Caret(AnchorRequest::new(
        base.clone(),
        id("A"),
        TextOffset::new(OffsetUnit::Utf8Byte, 3),
        Affinity::After,
    ));
    let outcome = s
        .apply_with_selection(
            TransactionBatch {
                context: base.clone(),
                operations: vec![text("A", 3, 3, "!")],
            },
            request,
        )
        .unwrap();
    let TransactionOutcome::Changed(event) = outcome.transaction() else {
        panic!("expected changed")
    };
    let c = event.change_set().unwrap();
    assert_eq!(c.check_continuity(&base), Ok(()));
    assert_eq!(c.base_revision(), old.revision());
    assert_eq!(c.revision(), old.revision().checked_next().unwrap());
    assert_eq!(c.affected_block_ids(), &[id("A")]);
    assert!(!c.root_list_changed());
    let records: Vec<_> = c.records().collect();
    assert!(
        matches!(records.as_slice(),[ChangeRecord::TextSplice{id:block,start_byte:3,end_byte:3,inserted_text:"!",mark_adjustments}] if *block==&id("A")&&mark_adjustments.is_empty())
    );
    let SelectionMapping::MappedCaret(caret) = outcome.selection().mapping() else {
        panic!("actual selection missing")
    };
    assert_eq!(caret.block_id(), &id("A"));
    assert_eq!(caret.byte_offset(), 4);
    assert_eq!(caret.affinity(), Affinity::After);
    assert_eq!(outcome.selection().context().base_revision, c.revision());
    let next = changed(&mut s, vec![move_to("B", parent("H"), 0), delete("C")]);
    let c2 = next.change_set().unwrap();
    assert_eq!(
        c2.affected_block_ids(),
        &[id("B"), id("G"), id("H"), id("C")]
    );
    assert!(!c2.root_list_changed());
    let records: Vec<_> = c2.records().collect();
    assert!(matches!(records.as_slice(),[
        ChangeRecord::Move{id:block,old_parent,old_index:1,new_parent,new_index:0},
        ChangeRecord::Delete{root_id,parent:index_parent,index:1,removed_preorder}
    ] if *block==&id("B")&&*old_parent==&parent("G")&&*new_parent==&parent("H")
      &&*root_id==&id("C")&&*index_parent==&parent("H")&&*removed_preorder==[id("C")]));
    assert_eq!(
        s.snapshot().model().lookup(&id("A")).unwrap().text(),
        Some("ink!")
    );
    assert_eq!(old.model().lookup(&id("A")).unwrap().text(), Some("ink"));
    assert_eq!(
        c2.check_continuity(&base),
        Err(ChangeContinuityError::WrongBase)
    );
    assert_eq!(
        c.check_continuity(&docd().context()),
        Err(ChangeContinuityError::WrongScope)
    );
}
#[test]
fn authoritative_mixed_unicode_and_local_seam_adjustments() {
    let mut s = one(rich("Aé👩‍💻אבZ", &[(1, 17, Bold), (4, 19, Emphasis)]));
    let event = changed(&mut s, vec![text("P", 4, 15, "🦀")]);
    let rs: Vec<_> = event.change_set().unwrap().records().collect();
    let [
        ChangeRecord::TextSplice {
            start_byte: 4,
            end_byte: 15,
            inserted_text: "🦀",
            mark_adjustments,
            ..
        },
    ] = rs.as_slice()
    else {
        panic!("wrong records")
    };
    assert_eq!(
        *mark_adjustments,
        &[MarkAdjustment {
            region: 4..8,
            runs: vec![MarkPatchRun {
                range: 4..8,
                marks: vec![Bold, Emphasis]
            }]
        }]
    );
    assert_eq!(
        s.snapshot().model().lookup(&id("P")).unwrap().text(),
        Some("Aé🦀אבZ")
    );
    let mut s = one(rich("AE", &[(0, 1, Bold), (1, 2, Emphasis)]));
    let event = changed(&mut s, vec![text("P", 1, 1, "́")]);
    let rs: Vec<_> = event.change_set().unwrap().records().collect();
    let [
        ChangeRecord::TextSplice {
            mark_adjustments, ..
        },
    ] = rs.as_slice()
    else {
        panic!("wrong records")
    };
    assert_eq!(
        *mark_adjustments,
        &[MarkAdjustment {
            region: 0..3,
            runs: vec![MarkPatchRun {
                range: 0..3,
                marks: vec![Bold]
            }]
        }]
    );
}
#[test]
fn mark_removal_explicit_empty_and_actual_ordered_formatting() {
    let mut s = one(rich("solar ink", &[]));
    let e = changed(
        &mut s,
        vec![
            text("P", 6, 9, "wind"),
            mark("P", 6, 10, "bold", MarkEditAction::Apply),
            mark("P", 0, 10, "emphasis", MarkEditAction::Apply),
        ],
    );
    let rs: Vec<_> = e.change_set().unwrap().records().collect();
    let [
        ChangeRecord::TextSplice {
            mark_adjustments, ..
        },
        ChangeRecord::MarkRuns { adjustment: a, .. },
        ChangeRecord::MarkRuns { adjustment: b, .. },
    ] = rs.as_slice()
    else {
        panic!("wrong records")
    };
    assert!(mark_adjustments.is_empty());
    assert_eq!(
        **a,
        MarkAdjustment {
            region: 6..10,
            runs: vec![MarkPatchRun {
                range: 6..10,
                marks: vec![Bold]
            }]
        }
    );
    assert_eq!(
        **b,
        MarkAdjustment {
            region: 0..10,
            runs: vec![
                MarkPatchRun {
                    range: 0..6,
                    marks: vec![Emphasis]
                },
                MarkPatchRun {
                    range: 6..10,
                    marks: vec![Bold, Emphasis]
                }
            ]
        }
    );
    let mut s = one(rich("abc", &[(0, 3, Bold)]));
    let e = changed(
        &mut s,
        vec![mark("P", 1, 2, "bold", MarkEditAction::Remove)],
    );
    let rs: Vec<_> = e.change_set().unwrap().records().collect();
    let [ChangeRecord::MarkRuns { adjustment, .. }] = rs.as_slice() else {
        panic!("wrong records")
    };
    assert_eq!(
        **adjustment,
        MarkAdjustment {
            region: 1..2,
            runs: vec![MarkPatchRun {
                range: 1..2,
                marks: vec![]
            }]
        }
    );
}
#[test]
fn insert_payload_is_actual_stage_not_later_snapshot_and_root_flag() {
    let mut s = docd();
    let e = changed(
        &mut s,
        vec![
            Operation::Insert {
                parent: Parent::Root,
                index: 2,
                block: Block::paragraph(id("J"), "old".into()),
            },
            text("J", 0, 3, "new"),
            move_to("B", parent("H"), 0),
            delete("J"),
        ],
    );
    let c = e.change_set().unwrap();
    assert!(c.root_list_changed());
    assert_eq!(
        c.affected_block_ids(),
        &[id("J"), id("B"), id("G"), id("H")]
    );
    let rs: Vec<_> = c.records().collect();
    let [
        ChangeRecord::Insert {
            block,
            parent: Parent::Root,
            index: 2,
        },
        ChangeRecord::TextSplice {
            inserted_text: "new",
            ..
        },
        ChangeRecord::Move { .. },
        ChangeRecord::Delete {
            root_id,
            removed_preorder,
            ..
        },
    ] = rs.as_slice()
    else {
        panic!("wrong records")
    };
    assert_eq!(block.id(), &id("J"));
    assert_eq!(block.text(), Some("old"));
    assert_eq!(*root_id, &id("J"));
    assert_eq!(*removed_preorder, &[id("J")]);
    assert!(s.snapshot().model().lookup(&id("J")).is_err());
}
#[test]
fn actual_changed_heading_entries_only() {
    let mut s = session(
        "h",
        vec![id("H")],
        vec![SchemaBlockInput {
            id: id("H"),
            block_type: "heading".into(),
            properties: vec![("level".into(), PropertyValue::Integer(2))],
            child_ids: vec![],
            text: Some(rich("Notes", &[])),
        }],
    );
    let e = changed(
        &mut s,
        vec![Operation::UpdateProperties {
            target: id("H"),
            patch: vec![PropertyChange::Set {
                key: "level".into(),
                value: PropertyValue::Integer(3),
            }],
        }],
    );
    let rs: Vec<_> = e.change_set().unwrap().records().collect();
    let [ChangeRecord::Properties { id: block, entries }] = rs.as_slice() else {
        panic!("wrong records")
    };
    assert_eq!(*block, &id("H"));
    assert_eq!(*entries, &[("level".into(), PropertyValue::Integer(3))]);
}
#[test]
fn explicit_split_and_join_relationship_with_both_survivors() {
    for survivor in ["P", "R"] {
        let mut s = one(rich("AéZ", &[(0, 4, Bold), (1, 5, Emphasis)]));
        let split = changed(
            &mut s,
            vec![Operation::Split {
                target: id("P"),
                split_byte: 4,
                new_id: id("R"),
                second_type: BlockType::Paragraph,
            }],
        );
        let c = split.change_set().unwrap();
        assert_eq!(c.affected_block_ids(), &[id("P"), id("R")]);
        assert!(c.root_list_changed());
        let rs: Vec<_> = c.records().collect();
        let [
            ChangeRecord::Split {
                first_id,
                second_id,
                second_index: 1,
                split_byte: 4,
                trim_end_byte: 5,
                second,
                first_adjustments,
                ..
            },
        ] = rs.as_slice()
        else {
            panic!("wrong split record")
        };
        assert_eq!(*first_id, &id("P"));
        assert_eq!(*second_id, &id("R"));
        assert_eq!(second.id(), &id("R"));
        assert_eq!(second.text(), Some("Z"));
        assert!(first_adjustments.is_empty());
        let join = changed(
            &mut s,
            vec![Operation::Join {
                left: id("P"),
                right: id("R"),
                survivor: id(survivor),
            }],
        );
        let c = join.change_set().unwrap();
        assert!(c.root_list_changed());
        let removed = if survivor == "P" { "R" } else { "P" };
        assert_eq!(c.affected_block_ids(), &[id(survivor), id(removed)]);
        let rs: Vec<_> = c.records().collect();
        let [
            ChangeRecord::Join {
                left,
                right,
                survivor: sid,
                removed: rid,
                survivor_index: 0,
                old_left_byte_extent: 4,
                removed_index,
                start_byte,
                end_byte,
                inserted_text,
                ..
            },
        ] = rs.as_slice()
        else {
            panic!("wrong join record")
        };
        assert_eq!(*left, &id("P"));
        assert_eq!(*right, &id("R"));
        assert_eq!(*sid, &id(survivor));
        assert_eq!(*rid, &id(removed));
        assert_eq!(
            (*removed_index, *start_byte, *end_byte, *inserted_text),
            if survivor == "P" {
                (1, 4, 4, "Z")
            } else {
                (0, 0, 0, "Aé")
            }
        );
        let current = s.snapshot();
        assert_eq!(
            current.model().lookup(&id(survivor)).unwrap().rich_text(),
            Some(&rich("AéZ", &[(0, 4, Bold), (1, 5, Emphasis)]))
        );
    }
}
#[test]
fn semantic_nochange_and_late_error_publish_no_compact_record() {
    let mut s = docd();
    let seed = changed(&mut s, vec![text("A", 3, 3, "!")]);
    let before = s.snapshot();
    let before_context = s.context();
    let no = s
        .apply(TransactionBatch {
            context: before_context.clone(),
            operations: vec![text("A", 4, 4, "x"), text("A", 4, 5, "")],
        })
        .unwrap();
    assert!(matches!(no, TransactionOutcome::NoChange { .. }));
    assert!(Arc::ptr_eq(&before, &s.snapshot()));
    assert!(
        s.apply(TransactionBatch {
            context: before_context,
            operations: vec![text("A", 4, 4, "x"), delete("missing")]
        })
        .is_err()
    );
    assert!(Arc::ptr_eq(&before, &s.snapshot()));
    assert_eq!(s.history_handoffs().entries().len(), 1);
    assert!(Arc::ptr_eq(&seed, &s.history_handoffs().entries()[0]));
    assert!(Arc::ptr_eq(&seed, &s.outbound_handoffs().entries()[0]));
}

#[test]
fn split_edges_retained_relationship_and_join_seam_authoritative_marks() {
    for p in [0, 3] {
        let mut s = one(rich("abc", &[(0, 3, Bold)]));
        let event = changed(
            &mut s,
            vec![Operation::Split {
                target: id("P"),
                split_byte: p,
                new_id: id("R"),
                second_type: BlockType::Paragraph,
            }],
        );
        let view = event.change_set().unwrap();
        let records: Vec<_> = view.records().collect();
        let [
            ChangeRecord::Split {
                split_byte,
                trim_end_byte: 3,
                first_adjustments,
                second,
                ..
            },
        ] = records.as_slice()
        else {
            panic!("split edge relation missing")
        };
        assert_eq!(*split_byte, p as usize);
        assert!(first_adjustments.is_empty());
        assert_eq!(second.text(), Some(if p == 0 { "abc" } else { "" }));
        assert_eq!(view.affected_block_ids(), &[id("P"), id("R")]);
        assert!(view.root_list_changed());
    }
    for survivor in ["L", "R"] {
        let mut s = session(
            "seam",
            vec![id("L"), id("R")],
            vec![
                para("L", rich("e", &[(0, 1, Bold)])),
                para("R", rich("́x", &[(0, 3, Emphasis)])),
            ],
        );
        let base = s.context();
        let request = SelectionRequest::Caret(AnchorRequest::new(
            base.clone(),
            id("L"),
            TextOffset::new(OffsetUnit::Utf8Byte, 1),
            Affinity::After,
        ));
        let outcome = s
            .apply_with_selection(
                TransactionBatch {
                    context: base.clone(),
                    operations: vec![Operation::Join {
                        left: id("L"),
                        right: id("R"),
                        survivor: id(survivor),
                    }],
                },
                request,
            )
            .unwrap();
        let TransactionOutcome::Changed(event) = outcome.transaction() else {
            panic!("expected join")
        };
        assert!(matches!(
            outcome.selection().mapping(),
            SelectionMapping::Unresolved(_)
        ));
        let c = event.change_set().unwrap();
        let records: Vec<_> = c.records().collect();
        let [
            ChangeRecord::Join {
                survivor: sid,
                inserted_text,
                start_byte,
                end_byte,
                mark_adjustments,
                ..
            },
        ] = records.as_slice()
        else {
            panic!("join compound missing")
        };
        assert_eq!(*sid, &id(survivor));
        if survivor == "L" {
            assert_eq!((*start_byte, *end_byte, *inserted_text), (1, 1, "́x"));
            assert_eq!(
                *mark_adjustments,
                &[MarkAdjustment {
                    region: 0..4,
                    runs: vec![
                        MarkPatchRun {
                            range: 0..3,
                            marks: vec![Bold, Emphasis]
                        },
                        MarkPatchRun {
                            range: 3..4,
                            marks: vec![Emphasis]
                        }
                    ]
                }]
            );
        } else {
            assert_eq!((*start_byte, *end_byte, *inserted_text), (0, 0, "e"));
            assert_eq!(
                *mark_adjustments,
                &[MarkAdjustment {
                    region: 0..3,
                    runs: vec![MarkPatchRun {
                        range: 0..3,
                        marks: vec![Bold, Emphasis]
                    }]
                }]
            );
        }
        assert_eq!(
            s.snapshot()
                .model()
                .lookup(&id(survivor))
                .unwrap()
                .rich_text(),
            Some(&rich("éx", &[(0, 3, Bold), (0, 4, Emphasis)]))
        );
    }
}

#[test]
fn root_move_and_preorder_delete_invalidate_only_actual_ids() {
    let mut s = session(
        "structural",
        vec![id("G"), id("H")],
        vec![
            group("G", &["A", "N"]),
            group("N", &["P"]),
            group("H", &["B"]),
            para("A", rich("a", &[])),
            para("B", rich("b", &[])),
            para("P", rich("p", &[])),
        ],
    );
    let e = changed(&mut s, vec![move_to("G", Parent::Root, 1), delete("G")]);
    let c = e.change_set().unwrap();
    assert!(c.root_list_changed());
    assert_eq!(
        c.affected_block_ids(),
        &[id("G"), id("A"), id("N"), id("P")]
    );
    let records: Vec<_> = c.records().collect();
    assert!(
        matches!(records.as_slice(),[ChangeRecord::Move{old_parent:Parent::Root,old_index:0,new_parent:Parent::Root,new_index:1,..},
        ChangeRecord::Delete{parent:Parent::Root,index:1,removed_preorder,..}] if *removed_preorder==[id("G"),id("A"),id("N"),id("P")])
    );
    assert_eq!(s.snapshot().model().root_child_ids(), &[id("H")]);
}
