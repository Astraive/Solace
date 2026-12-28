//! Original synthetic join reference and negative paired-stage controls.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_insertion::{InsertionError, StructuralStage},
    block_join::{JoinError, join_rich_text},
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundDocument,
        SchemaDefinition, SchemaRegistry,
    },
    block_split::SplitError,
    block_store::{LookupError, Parent, StoreError},
    model::{Block, BlockId, BlockProperties, BlockType, Document, DocumentId, HeadingLevel},
    rich_text::{
        Mark,
        Mark::{Bold, Emphasis},
        MarkSpan, RichText,
    },
    text_edits::TextEditError,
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
            .map(|&(a, b, mark)| MarkSpan::new(a, b, mark))
            .collect(),
    )
    .unwrap()
}
fn plain(text: &str) -> RichText {
    rich(text, &[])
}
fn runs(value: &RichText) -> Vec<(usize, usize, Vec<Mark>)> {
    value
        .runs()
        .iter()
        .map(|run| {
            (
                run.start_byte(),
                run.end_byte(),
                run.marks().iter().collect(),
            )
        })
        .collect()
}
fn group(id: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|x| bid(x)).collect(),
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
fn heading(id: &str, level: i64, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(text),
    }
}
fn admitted(roots: Vec<BlockId>, blocks: Vec<SchemaBlockInput>) -> SchemaBoundDocument {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let schema = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    schema
        .admit_document(
            DocumentId::new("doc-join").unwrap(),
            Revision::initial().checked_next().unwrap(),
            roots,
            blocks,
        )
        .ok()
        .unwrap()
}
fn reference() -> SchemaBoundDocument {
    let original = rich("Ae\u{301}👩‍💻אבZ", &[(1, 17, Bold), (4, 19, Emphasis)]);
    admitted(
        vec![bid("G"), bid("G2")],
        vec![
            group("G", &["P0", "H1", "P2"]),
            paragraph("P0", plain("before")),
            heading("H1", 2, original),
            paragraph("P2", plain("after")),
            group("G2", &["Pkeep"]),
            paragraph("Pkeep", rich("keep", &[(0, 4, Bold)])),
        ],
    )
}
fn counts(stage: &StructuralStage) -> (usize, usize, usize) {
    (
        stage.live_block_count(),
        stage.total_text_bytes(),
        stage.total_property_bytes(),
    )
}
#[derive(Debug, Eq, PartialEq)]
struct Row {
    id: BlockId,
    parent: Parent,
    kind: BlockType,
    props: BlockProperties,
    children: Vec<BlockId>,
    text: Option<RichText>,
}
#[derive(Debug, Eq, PartialEq)]
struct Image {
    roots: Vec<BlockId>,
    rows: Vec<Row>,
    counts: (usize, usize, usize),
    revision: Revision,
    doc: DocumentId,
}
fn image(stage: &StructuralStage) -> Image {
    Image {
        roots: stage.root_child_ids().to_vec(),
        rows: stage
            .ordered_walk()
            .unwrap()
            .into_iter()
            .map(|block| Row {
                id: block.id().clone(),
                parent: stage.parent_of(block.id()).unwrap().clone(),
                kind: block.block_type(),
                props: block.properties(),
                children: block.child_ids().to_vec(),
                text: block.rich_text().cloned(),
            })
            .collect(),
        counts: counts(stage),
        revision: stage.base_revision(),
        doc: stage.document_id().clone(),
    }
}
fn assert_valid(stage: &StructuralStage) {
    let records = stage
        .ordered_walk()
        .unwrap()
        .into_iter()
        .rev()
        .cloned()
        .collect::<Vec<_>>();
    let snapshot = Document::try_new(
        stage.document_id().clone(),
        stage.base_revision(),
        stage.root_child_ids().to_vec(),
        records,
    )
    .unwrap()
    .snapshot();
    assert_eq!(
        snapshot.blocks().iter().map(Block::id).collect::<Vec<_>>(),
        stage
            .ordered_walk()
            .unwrap()
            .iter()
            .map(|block| block.id())
            .collect::<Vec<_>>()
    );
}

#[test]
fn split_and_join_reference_preserves_exact_unicode_marks_for_both_explicit_survivors() {
    for survivor in ["H1", "H2"] {
        let document = reference();
        let base = document.snapshot();
        let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
        let original_counts = counts(&stage);
        let original = stage
            .lookup(&bid("H1"))
            .unwrap()
            .rich_text()
            .unwrap()
            .clone();
        stage
            .split_text_block(&bid("H1"), 15, bid("H2"), BlockType::Heading)
            .unwrap();
        let split = image(&stage);
        assert_eq!(
            stage.ordered_children(&parent("G")).unwrap(),
            &[bid("P0"), bid("H1"), bid("H2"), bid("P2")]
        );
        assert_eq!(
            counts(&stage),
            (
                original_counts.0 + 1,
                original_counts.1,
                original_counts.2 + 16
            )
        );
        let removed_id = if survivor == "H1" { "H2" } else { "H1" };
        let outcome = stage
            .join_text_blocks(&bid("H1"), &bid("H2"), &bid(survivor))
            .unwrap();
        assert_eq!(outcome.left_id(), &bid("H1"));
        assert_eq!(outcome.right_id(), &bid("H2"));
        assert_eq!(outcome.survivor_id(), &bid(survivor));
        assert_eq!(outcome.parent(), &parent("G"));
        assert_eq!(outcome.survivor_index(), 1);
        assert_eq!(outcome.old_left_byte_extent(), 15);
        assert_eq!(outcome.removed().document_id(), base.model().document_id());
        assert_eq!(outcome.removed().base_revision(), base.revision());
        assert_eq!(outcome.removed().original_parent(), &parent("G"));
        assert_eq!(
            outcome.removed().original_index(),
            if survivor == "H1" { 2 } else { 1 }
        );
        assert_eq!(
            outcome.removed().removed_ids().cloned().collect::<Vec<_>>(),
            [bid(removed_id)]
        );
        assert_eq!(outcome.prior_survivor().id(), &bid(survivor));
        assert_eq!(
            outcome.prior_survivor().rich_text(),
            split
                .rows
                .iter()
                .find(|r| r.id == bid(survivor))
                .unwrap()
                .text
                .as_ref()
        );
        assert_eq!(
            outcome.removed().removed_blocks()[0].rich_text(),
            split
                .rows
                .iter()
                .find(|r| r.id == bid(removed_id))
                .unwrap()
                .text
                .as_ref()
        );
        let result = stage.lookup(&bid(survivor)).unwrap();
        assert_eq!(result.rich_text(), Some(&original));
        assert_eq!(
            result.properties(),
            BlockProperties::Heading {
                level: HeadingLevel::new(2).unwrap()
            }
        );
        assert_eq!(
            runs(result.rich_text().unwrap()),
            vec![
                (1, 4, vec![Bold]),
                (4, 17, vec![Bold, Emphasis]),
                (17, 19, vec![Emphasis])
            ]
        );
        assert_eq!(
            stage.ordered_children(&parent("G")).unwrap(),
            &[bid("P0"), bid(survivor), bid("P2")]
        );
        assert_eq!(counts(&stage), original_counts);
        assert!(matches!(
            stage.lookup(&bid(removed_id)),
            Err(LookupError::UnknownBlock)
        ));
        assert_eq!(
            stage.lookup(&bid("Pkeep")).unwrap().rich_text(),
            Some(&rich("keep", &[(0, 4, Bold)]))
        );
        for row in image(&stage)
            .rows
            .iter()
            .filter(|row| row.id != bid("G") && row.id != bid(survivor))
        {
            assert_eq!(row, split.rows.iter().find(|old| old.id == row.id).unwrap());
        }
        assert!(Arc::ptr_eq(&base, &document.snapshot()));
        assert_eq!(base.blocks().len(), 6);
        assert_valid(&stage);
    }
}

#[test]
fn explicit_marks_union_only_over_actual_new_indivisible_graphemes() {
    for (left, right, expected_text, expected) in [
        (
            rich("a", &[(0, 1, Bold)]),
            rich("\u{301}Z", &[(0, 2, Emphasis)]),
            "a\u{301}Z",
            vec![(0, 3, vec![Bold, Emphasis])],
        ),
        (
            rich("X👩", &[(1, 5, Bold)]),
            rich("\u{200d}💻Y", &[(0, 7, Emphasis)]),
            "X👩‍💻Y",
            vec![(1, 12, vec![Bold, Emphasis])],
        ),
        (
            rich("X\r", &[(1, 2, Bold)]),
            rich("\nY", &[(0, 1, Emphasis)]),
            "X\r\nY",
            vec![(1, 3, vec![Bold, Emphasis])],
        ),
        (
            rich("🇮", &[(0, 4, Bold)]),
            rich("🇳🇺🇸Z", &[(0, 8, Emphasis)]),
            "🇮🇳🇺🇸Z",
            vec![(0, 8, vec![Bold, Emphasis]), (8, 16, vec![Emphasis])],
        ),
    ] {
        let before = (left.clone(), right.clone());
        let joined = join_rich_text(&left, &right).unwrap();
        assert_eq!(joined.text(), expected_text);
        assert_eq!(runs(&joined), expected);
        assert_eq!((left, right), before);
    }
}

#[test]
fn empty_operands_and_equal_mark_seams_are_structural_not_synthetic_typing() {
    let bold = rich("left", &[(0, 4, Bold)]);
    let other = rich("right", &[(0, 5, Bold)]);
    assert_eq!(join_rich_text(&plain(""), &bold).unwrap(), bold);
    assert_eq!(join_rich_text(&bold, &plain("")).unwrap(), bold);
    assert_eq!(join_rich_text(&plain(""), &plain("")).unwrap(), plain(""));
    assert_eq!(
        runs(&join_rich_text(&bold, &other).unwrap()),
        vec![(0, 9, vec![Bold])]
    );
    for (left, right) in [
        (plain(""), bold.clone()),
        (bold.clone(), plain("")),
        (plain(""), plain("")),
    ] {
        let doc = admitted(
            vec![bid("L"), bid("R")],
            vec![paragraph("L", left.clone()), paragraph("R", right.clone())],
        );
        let mut stage = StructuralStage::from_snapshot(doc.snapshot()).unwrap();
        let before = counts(&stage);
        stage
            .join_text_blocks(&bid("L"), &bid("R"), &bid("R"))
            .unwrap();
        assert_eq!(stage.root_child_ids(), &[bid("R")]);
        assert_eq!(counts(&stage), (1, before.1, 1));
        assert_eq!(
            stage.lookup(&bid("R")).unwrap().rich_text(),
            Some(&join_rich_text(&left, &right).unwrap())
        );
        assert_valid(&stage);
    }
}

#[test]
fn right_tail_survivor_remaps_slot_and_retires_only_the_removed_identity() {
    let doc = admitted(
        vec![bid("L"), bid("R")],
        vec![
            paragraph("L", rich("left", &[(0, 4, Bold)])),
            paragraph("R", rich("right", &[(0, 5, Emphasis)])),
        ],
    );
    let mut stage = StructuralStage::from_snapshot(doc.snapshot()).unwrap();
    let outcome = stage
        .join_text_blocks(&bid("L"), &bid("R"), &bid("R"))
        .unwrap();
    assert_eq!(stage.root_child_ids(), &[bid("R")]);
    assert_eq!(stage.parent_of(&bid("R")), Ok(&Parent::Root));
    assert_eq!(stage.lookup(&bid("R")).unwrap().text(), Some("leftright"));
    assert_eq!(
        outcome.removed().removed_ids().cloned().collect::<Vec<_>>(),
        [bid("L")]
    );
    assert_eq!(outcome.prior_survivor().text(), Some("right"));
    assert!(matches!(
        stage.lookup(&bid("L")),
        Err(LookupError::UnknownBlock)
    ));
    let before = image(&stage);
    assert_eq!(
        stage.insert(Parent::Root, 0, Block::paragraph(bid("L"), "reused".into())),
        Err(InsertionError::Store(StoreError::DuplicateBlockId))
    );
    assert_eq!(
        stage.split_text_block(&bid("R"), 4, bid("L"), BlockType::Paragraph),
        Err(SplitError::Store(StoreError::DuplicateBlockId))
    );
    assert_eq!(
        stage
            .join_text_blocks(&bid("L"), &bid("R"), &bid("R"))
            .err(),
        Some(JoinError::DeletedBlock)
    );
    assert_eq!(image(&stage), before);
    stage
        .insert(Parent::Root, 1, Block::paragraph(bid("fresh"), "!".into()))
        .unwrap();
    stage
        .join_text_blocks(&bid("R"), &bid("fresh"), &bid("R"))
        .unwrap();
    assert_eq!(stage.lookup(&bid("R")).unwrap().text(), Some("leftright!"));
    assert_valid(&stage);
}

fn negative_fixture() -> SchemaBoundDocument {
    admitted(
        vec![bid("G1"), bid("G2")],
        vec![
            group("G1", &["P1", "P2", "P3", "H1", "H2", "H3", "owned"]),
            group("G2", &["Other"]),
            paragraph("P1", rich("one", &[(0, 3, Bold)])),
            paragraph("P2", plain("two")),
            paragraph("P3", plain("three")),
            heading("H1", 2, plain("first")),
            heading("H2", 2, plain("second")),
            heading("H3", 3, plain("different")),
            group("owned", &["child"]),
            paragraph("child", plain("protected")),
            paragraph("Other", plain("other")),
        ],
    )
}
#[test]
fn incompatible_or_wrong_order_targets_refuse_both_payloads_and_structures() {
    let document = negative_fixture();
    let base = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
    let before = image(&stage);
    for (left, right, survivor, error) in [
        ("P1", "P1", "P1", JoinError::SameBlock),
        ("P1", "P2", "Other", JoinError::InvalidSurvivor),
        ("P1", "P3", "P1", JoinError::NonAdjacent),
        ("P2", "P1", "P1", JoinError::NonAdjacent),
        ("P1", "Other", "P1", JoinError::DifferentParent),
        ("P3", "H1", "P3", JoinError::IncompatibleType),
        ("H2", "H3", "H2", JoinError::IncompatibleProperties),
        ("H3", "owned", "H3", JoinError::NonTextTarget),
        (
            "missing",
            "P2",
            "P2",
            JoinError::Store(StoreError::Lookup(LookupError::UnknownBlock)),
        ),
    ] {
        assert_eq!(
            stage
                .join_text_blocks(&bid(left), &bid(right), &bid(survivor))
                .err(),
            Some(error)
        );
        assert_eq!(image(&stage), before);
        assert!(Arc::ptr_eq(&base, &document.snapshot()));
    }
    stage
        .delete_subtree(DeletionTarget::Block(bid("P2")))
        .unwrap();
    let after = image(&stage);
    assert_eq!(
        stage
            .join_text_blocks(&bid("P1"), &bid("P2"), &bid("P1"))
            .err(),
        Some(JoinError::DeletedBlock)
    );
    assert_eq!(image(&stage), after);
    assert_valid(&stage);
}

#[test]
fn checked_result_byte_limit_accepts_exact_and_refuses_before_either_edit() {
    let half = 524_288usize;
    for extra in [0, 1] {
        let left = rich(&"a".repeat(half), &[(0, half, Bold)]);
        let right = rich(&"b".repeat(half + extra), &[(0, half + extra, Emphasis)]);
        let doc = admitted(
            vec![bid("L"), bid("R")],
            vec![paragraph("L", left), paragraph("R", right)],
        );
        let base = doc.snapshot();
        let mut stage = StructuralStage::from_snapshot(Arc::clone(&base)).unwrap();
        let before = image(&stage);
        let result = stage.join_text_blocks(&bid("L"), &bid("R"), &bid("L"));
        if extra == 0 {
            assert!(result.is_ok());
            assert_eq!(counts(&stage), (1, 1_048_576, 1));
            let text = stage.lookup(&bid("L")).unwrap().rich_text().unwrap();
            assert_eq!(text.text().len(), 1_048_576);
            assert_eq!(
                runs(text),
                vec![(0, half, vec![Bold]), (half, half * 2, vec![Emphasis])]
            );
            assert_valid(&stage);
        } else {
            assert_eq!(
                result.err(),
                Some(JoinError::Text(TextEditError::BlockTextBytesExceeded))
            );
            assert_eq!(image(&stage), before);
            assert_eq!(stage.root_child_ids(), &[bid("L"), bid("R")]);
            assert!(Arc::ptr_eq(&base, &doc.snapshot()));
        }
    }
}

// Independently authored Unicode-17 cluster edges, not obtained from the
// code under test. Compare coverage at each actual resulting indivisible
// cluster for every authored set combination; compression is test-only.
fn expected_join_runs(
    left_edges: &[usize],
    right_edges: &[usize],
    result_edges: &[usize],
    mask: &[u8],
) -> Vec<(usize, usize, Vec<Mark>)> {
    let shift = *left_edges.last().unwrap();
    let split = left_edges.len() - 1;
    let mut output: Vec<(usize, usize, Vec<Mark>)> = Vec::new();
    for interval in result_edges.windows(2) {
        let (start, end) = (interval[0], interval[1]);
        let mut bits = 0u8;
        for (i, range) in left_edges.windows(2).enumerate() {
            if range[0] < end && range[1] > start {
                bits |= mask[i];
            }
        }
        for (i, range) in right_edges.windows(2).enumerate() {
            if range[0] + shift < end && range[1] + shift > start {
                bits |= mask[split + i];
            }
        }
        let marks = [(1, Bold), (2, Emphasis)]
            .into_iter()
            .filter_map(|(flag, mark)| (bits & flag != 0).then_some(mark))
            .collect::<Vec<_>>();
        if marks.is_empty() {
            continue;
        }
        if let Some(previous) = output.last_mut()
            && previous.1 == start
            && previous.2 == marks
        {
            previous.1 = end;
        } else {
            output.push((start, end, marks));
        }
    }
    output
}
fn marked_by_authored_edges(text: &str, edges: &[usize], mask: &[u8]) -> RichText {
    let mut spans = Vec::new();
    for (range, bits) in edges.windows(2).zip(mask.iter().copied()) {
        for (flag, mark) in [(1, Bold), (2, Emphasis)] {
            if bits & flag != 0 {
                spans.push((range[0], range[1], mark));
            }
        }
    }
    rich(text, &spans)
}
#[test]
fn exhaustive_authored_seam_coverage_oracle_preserves_each_intersected_mark_only() {
    type SeamCase<'a> = (&'a str, &'a [usize], &'a str, &'a [usize], &'a [usize]);
    let cases: [SeamCase<'static>; 4] = [
        ("a", &[0, 1], "\u{301}Z", &[0, 2, 3], &[0, 3, 4]),
        ("X\r", &[0, 1, 2], "\nY", &[0, 1, 2], &[0, 1, 3, 4]),
        (
            "X👩",
            &[0, 1, 5],
            "\u{200d}💻Y",
            &[0, 3, 7, 8],
            &[0, 1, 12, 13],
        ),
        ("🇮", &[0, 4], "🇳🇺🇸Z", &[0, 8, 12, 13], &[0, 8, 16, 17]),
    ];
    let mut count = 0;
    for (left, le, right, re, oe) in cases {
        let split = le.len() - 1;
        let clusters = split + re.len() - 1;
        for pattern in 0..(1usize << (2 * clusters)) {
            let mask = (0..clusters)
                .map(|i| ((pattern >> (2 * i)) & 3) as u8)
                .collect::<Vec<_>>();
            let before_left = marked_by_authored_edges(left, le, &mask[..split]);
            let before_right = marked_by_authored_edges(right, re, &mask[split..]);
            let joined = join_rich_text(&before_left, &before_right).unwrap();
            assert_eq!(joined.text(), format!("{left}{right}"));
            assert_eq!(
                runs(&joined),
                expected_join_runs(le, re, oe, &mask),
                "pattern={pattern} left={left:?} right={right:?}"
            );
            assert_eq!(
                before_left,
                marked_by_authored_edges(left, le, &mask[..split])
            );
            assert_eq!(
                before_right,
                marked_by_authored_edges(right, re, &mask[split..])
            );
            count += 1;
        }
    }
    assert_eq!(count, 1600);
}

#[test]
fn pure_join_refuses_unadmitted_oversized_plain_candidate_even_with_empty_sibling() {
    let oversized = Block::paragraph(bid("oversized"), "x".repeat(1_048_577));
    assert_eq!(
        join_rich_text(oversized.rich_text().unwrap(), &plain("")),
        Err(TextEditError::BlockTextBytesExceeded)
    );
    assert_eq!(oversized.text().unwrap().len(), 1_048_577);
}

#[test]
fn unrelated_tail_relocation_preserves_marked_root_named_block_and_later_edits() {
    let document = admitted(
        vec![bid("G"), bid("root")],
        vec![
            group("G", &["L", "R", "after"]),
            paragraph("L", plain("a")),
            paragraph("R", plain("b")),
            paragraph("after", plain("after")),
            paragraph("root", rich("top", &[(0, 3, Emphasis)])),
        ],
    );
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    let before = image(&stage);
    // R is not the physical tail; the unrelated root-named paragraph's
    // slot is repaired by the shared deletion plan during the paired join.
    let joined = stage
        .join_text_blocks(&bid("L"), &bid("R"), &bid("L"))
        .unwrap();
    assert_eq!(joined.survivor_index(), 0);
    assert_eq!(stage.root_child_ids(), &[bid("G"), bid("root")]);
    assert_eq!(
        stage.ordered_children(&parent("G")).unwrap(),
        &[bid("L"), bid("after")]
    );
    let after = image(&stage);
    for id in ["root", "after"] {
        assert_eq!(
            after.rows.iter().find(|r| r.id == bid(id)),
            before.rows.iter().find(|r| r.id == bid(id))
        );
    }
    assert_eq!(stage.parent_of(&bid("root")), Ok(&Parent::Root));
    assert_valid(&stage);
    stage
        .insert(Parent::Root, 2, Block::paragraph(bid("next"), "!".into()))
        .unwrap();
    let outcome = stage
        .join_text_blocks(&bid("root"), &bid("next"), &bid("next"))
        .unwrap();
    assert_eq!(
        outcome.removed().removed_ids().cloned().collect::<Vec<_>>(),
        [bid("root")]
    );
    assert_eq!(stage.root_child_ids(), &[bid("G"), bid("next")]);
    assert_eq!(
        stage.lookup(&bid("next")).unwrap().rich_text(),
        Some(&rich("top!", &[(0, 3, Emphasis)]))
    );
    assert!(matches!(
        stage.lookup(&bid("root")),
        Err(LookupError::UnknownBlock)
    ));
    assert_valid(&stage);
}
