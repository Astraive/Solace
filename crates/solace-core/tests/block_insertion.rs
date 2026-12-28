//! Exact structural insertion reference and contrasting controls.
use solace_core::{
    Revision,
    block_insertion::{InsertionError, StructuralStage},
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyRecord, PropertyValue, SchemaBlockInput,
        SchemaBoundDocument, SchemaDefinition, SchemaRegistry,
    },
    block_store::{LookupError, Parent, StoreError},
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel, ModelError},
    rich_text::{Mark, MarkSpan, RichText},
};
use std::sync::Arc;

const COUNT: usize = 100_000;
const DEPTH: usize = 128;
const BLOCK_TEXT: usize = 1_048_576;
const DOCUMENT_TEXT: usize = 67_108_864;

fn bid(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}

fn rich(text: String) -> RichText {
    RichText::try_new(text, vec![]).unwrap()
}

fn raw_group(id: &str, children: Vec<BlockId>) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "group".into(),
        properties: PropertyRecord::new(),
        child_ids: children,
        text: None,
    }
}

fn raw_paragraph(id: BlockId, text: RichText) -> SchemaBlockInput {
    SchemaBlockInput {
        id,
        block_type: "paragraph".into(),
        properties: PropertyRecord::new(),
        child_ids: vec![],
        text: Some(text),
    }
}

fn raw_heading(id: &str, level: i64, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(rich(text.into())),
    }
}

fn admitted(roots: Vec<BlockId>, blocks: Vec<SchemaBlockInput>) -> SchemaBoundDocument {
    let def = SchemaDefinition::review_core();
    let identity = def.identity.clone();
    let registry = SchemaRegistry::new(vec![def]).unwrap();
    let schema = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    let mut revision = Revision::initial();
    for _ in 0..7 {
        revision = revision.checked_next().unwrap();
    }
    schema
        .admit_document(DocumentId::new("doc-a").unwrap(), revision, roots, blocks)
        .unwrap()
}

fn reference() -> SchemaBoundDocument {
    let keep = RichText::try_new("keep".into(), vec![MarkSpan::new(0, 4, Mark::Bold)]).unwrap();
    admitted(
        vec![bid("G1"), bid("G2"), bid("H1")],
        vec![
            raw_paragraph(bid("P2"), keep),
            raw_group("G2", vec![bid("P2")]),
            raw_heading("H1", 2, "Notes"),
            raw_group("G1", vec![bid("P1")]),
            raw_paragraph(bid("P1"), rich("alpha".into())),
        ],
    )
}

fn parent(id: &str) -> Parent {
    Parent::Block(bid(id))
}

fn ordered(stage: &StructuralStage) -> Vec<String> {
    stage
        .ordered_walk()
        .unwrap()
        .iter()
        .map(|block| block.id().as_str().to_owned())
        .collect()
}

fn counts(stage: &StructuralStage) -> (usize, usize, usize) {
    (
        stage.live_block_count(),
        stage.total_text_bytes(),
        stage.total_property_bytes(),
    )
}

#[test]
fn before_between_and_after_preserve_unaffected_identity_order_and_properties() {
    let document = reference();
    let before = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&before)).unwrap();
    assert_eq!(stage.document_id(), before.model().document_id());
    assert_eq!(stage.base_revision(), before.revision());
    assert_eq!(counts(&stage), (5, 14, 20));
    stage
        .insert(
            parent("G1"),
            0,
            Block::paragraph(bid("P0"), "before".into()),
        )
        .unwrap();
    stage
        .insert(
            parent("G1"),
            1,
            Block::heading(bid("H2"), HeadingLevel::new(3).unwrap(), "middle".into()),
        )
        .unwrap();
    stage
        .insert(parent("G1"), 3, Block::paragraph(bid("P9"), "after".into()))
        .unwrap();

    assert_eq!(
        stage.ordered_children(&parent("G1")).unwrap(),
        &[bid("P0"), bid("H2"), bid("P1"), bid("P9")]
    );
    assert_eq!(
        ordered(&stage),
        ["G1", "P0", "H2", "P1", "P9", "G2", "P2", "H1"]
    );
    assert_eq!(stage.root_child_ids(), &[bid("G1"), bid("G2"), bid("H1")]);
    assert_eq!(stage.parent_of(&bid("P0")).unwrap(), &parent("G1"));
    assert_eq!(
        stage.lookup(&bid("H2")).unwrap().block_type(),
        BlockType::Heading
    );
    assert_eq!(
        stage.lookup(&bid("H2")).unwrap().properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(3).unwrap()
        }
    );
    assert_eq!(stage.lookup(&bid("P1")).unwrap().text(), Some("alpha"));
    assert_eq!(
        stage.lookup(&bid("P2")).unwrap().rich_text(),
        before.model().lookup(&bid("P2")).unwrap().rich_text()
    );
    assert_eq!(
        stage.lookup(&bid("H1")).unwrap().properties(),
        before.model().lookup(&bid("H1")).unwrap().properties()
    );
    assert_eq!(counts(&stage), (8, 31, 38));

    assert!(Arc::ptr_eq(&before, &document.snapshot()));
    assert_eq!(before.root_child_ids(), &[bid("G1"), bid("G2"), bid("H1")]);
    assert_eq!(
        before.model().ordered_children(&parent("G1")).unwrap(),
        &[bid("P1")]
    );
    assert_eq!(before.blocks().len(), 5);
    assert_eq!(stage.base_revision(), before.revision());
}

#[test]
fn new_group_can_receive_a_later_staged_child_and_typed_root_is_distinct() {
    let document = reference();
    let mut stage = StructuralStage::from_snapshot(document.snapshot()).unwrap();
    stage
        .insert(Parent::Root, 1, Block::group(bid("G3"), vec![]))
        .unwrap();
    let marked = RichText::try_new(
        "solar ink".into(),
        vec![MarkSpan::new(0, 5, Mark::Emphasis)],
    )
    .unwrap();
    stage
        .insert(
            parent("G3"),
            0,
            Block::paragraph_with_marks(bid("P3"), marked.clone()),
        )
        .unwrap();
    stage
        .insert(
            Parent::Root,
            4,
            Block::paragraph(bid("root"), "literal".into()),
        )
        .unwrap();
    assert_eq!(
        ordered(&stage),
        ["G1", "P1", "G3", "P3", "G2", "P2", "H1", "root"]
    );
    assert_eq!(stage.parent_of(&bid("G3")).unwrap(), &Parent::Root);
    assert_eq!(stage.parent_of(&bid("P3")).unwrap(), &parent("G3"));
    assert_eq!(stage.lookup(&bid("P3")).unwrap().rich_text(), Some(&marked));
    assert_eq!(stage.lookup(&bid("root")).unwrap().text(), Some("literal"));
    assert_eq!(stage.parent_of(&bid("root")).unwrap(), &Parent::Root);
}

type StageRow = (
    String,
    BlockType,
    BlockProperties,
    Option<RichText>,
    Vec<BlockId>,
    Parent,
);

fn projection(stage: &StructuralStage) -> Vec<StageRow> {
    stage
        .ordered_walk()
        .unwrap()
        .into_iter()
        .map(|b| {
            (
                b.id().as_str().to_owned(),
                b.block_type(),
                b.properties(),
                b.rich_text().cloned(),
                b.child_ids().to_vec(),
                stage.parent_of(b.id()).unwrap().clone(),
            )
        })
        .collect()
}

#[test]
fn invalid_identity_parent_position_and_prelinked_children_do_not_mutate() {
    let document = reference();
    let prior = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&prior)).unwrap();
    let old = projection(&stage);
    let old_counts = counts(&stage);
    let old_roots = stage.root_child_ids().to_vec();
    let cases = [
        (
            parent("G1"),
            0,
            Block::paragraph(bid("P2"), "different".into()),
            StoreError::DuplicateBlockId,
        ),
        (
            parent("missing"),
            0,
            Block::paragraph(bid("NEW"), "x".into()),
            StoreError::Lookup(LookupError::UnknownBlock),
        ),
        (
            parent("P1"),
            0,
            Block::group(bid("NEW"), vec![]),
            StoreError::NonGroupParent,
        ),
        (
            parent("G1"),
            2,
            Block::paragraph(bid("NEW"), "x".into()),
            StoreError::InvalidChildIndex,
        ),
        (
            parent("G1"),
            usize::MAX,
            Block::paragraph(bid("NEW"), "x".into()),
            StoreError::InvalidChildIndex,
        ),
        (
            Parent::Root,
            0,
            Block::group(bid("NEW"), vec![bid("P1")]),
            StoreError::NonEmptyChildren,
        ),
    ];
    for (parent, index, block, expected) in cases {
        assert_eq!(
            stage.insert(parent, index, block),
            Err(InsertionError::Store(expected))
        );
        assert_eq!(projection(&stage), old);
        assert_eq!(counts(&stage), old_counts);
        assert_eq!(stage.root_child_ids(), old_roots);
        assert_eq!(
            stage.lookup(&bid("NEW")).err(),
            Some(LookupError::UnknownBlock)
        );
        assert!(Arc::ptr_eq(&prior, &document.snapshot()));
    }
}

#[test]
fn depth_128_is_inclusive_next_child_refuses_without_partial_insert() {
    let blocks = (0..DEPTH - 1)
        .map(|n| {
            raw_group(
                &format!("D{n}"),
                if n + 1 < DEPTH - 1 {
                    vec![bid(&format!("D{}", n + 1))]
                } else {
                    vec![]
                },
            )
        })
        .collect();
    let document = admitted(vec![bid("D0")], blocks);
    let prior = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&prior)).unwrap();
    stage
        .insert(parent("D126"), 0, Block::group(bid("D127"), vec![]))
        .unwrap();
    let checkpoint = projection(&stage);
    let checkpoint_counts = counts(&stage);
    assert_eq!(checkpoint_counts.0, DEPTH);
    assert_eq!(
        stage.insert(
            parent("D127"),
            0,
            Block::paragraph(bid("too-deep"), "x".into())
        ),
        Err(InsertionError::Model(ModelError::TreeDepthExceeded))
    );
    assert_eq!(projection(&stage), checkpoint);
    assert_eq!(counts(&stage), checkpoint_counts);
    assert_eq!(
        stage.lookup(&bid("too-deep")).err(),
        Some(LookupError::UnknownBlock)
    );
    assert!(Arc::ptr_eq(&prior, &document.snapshot()));
}

#[test]
fn count_100000_is_inclusive_next_record_refuses_without_partial_insert() {
    let roots: Vec<_> = (0..COUNT - 1).map(|n| bid(&format!("B{n}"))).collect();
    let blocks = roots
        .iter()
        .cloned()
        .map(|id| raw_paragraph(id, rich(String::new())))
        .collect();
    let document = admitted(roots, blocks);
    let prior = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&prior)).unwrap();
    stage
        .insert(
            Parent::Root,
            COUNT - 1,
            Block::paragraph(bid("last"), String::new()),
        )
        .unwrap();
    assert_eq!(counts(&stage), (COUNT, 0, COUNT));
    assert_eq!(stage.root_child_ids().len(), COUNT);
    assert_eq!(stage.root_child_ids().last(), Some(&bid("last")));
    assert_eq!(
        stage.insert(Parent::Root, 0, Block::group(bid("too-many"), vec![])),
        Err(InsertionError::Model(ModelError::BlockCountExceeded))
    );
    assert_eq!(counts(&stage), (COUNT, 0, COUNT));
    assert_eq!(stage.root_child_ids().first(), Some(&bid("B0")));
    assert_eq!(stage.root_child_ids().last(), Some(&bid("last")));
    assert_eq!(
        stage.lookup(&bid("too-many")).err(),
        Some(LookupError::UnknownBlock)
    );
    assert_eq!(stage.lookup(&bid("last")).unwrap().text(), Some(""));
    assert!(Arc::ptr_eq(&prior, &document.snapshot()));
}

#[test]
fn oversized_block_candidate_refuses_and_exact_utf8_limit_is_inclusive() {
    let document = reference();
    let prior = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&prior)).unwrap();
    let before_counts = counts(&stage);
    let before_order = ordered(&stage);
    assert_eq!(
        stage.insert(
            Parent::Root,
            0,
            Block::paragraph(bid("large"), "x".repeat(BLOCK_TEXT + 1))
        ),
        Err(InsertionError::Model(ModelError::BlockTextBytesExceeded))
    );
    assert_eq!(counts(&stage), before_counts);
    assert_eq!(ordered(&stage), before_order);
    assert_eq!(
        stage.lookup(&bid("large")).err(),
        Some(LookupError::UnknownBlock)
    );
    stage
        .insert(
            Parent::Root,
            0,
            Block::paragraph(bid("max"), "é".repeat(BLOCK_TEXT / 2)),
        )
        .unwrap();
    assert_eq!(
        stage.lookup(&bid("max")).unwrap().text().unwrap().len(),
        BLOCK_TEXT
    );
    assert_eq!(counts(&stage), (6, 14 + BLOCK_TEXT, 21));
    assert!(Arc::ptr_eq(&prior, &document.snapshot()));
}

#[test]
fn aggregate_document_text_guard_is_incremental_exact_and_atomic() {
    assert_eq!(DOCUMENT_TEXT / BLOCK_TEXT, 64);
    let roots: Vec<_> = (0..64).map(|n| bid(&format!("L{n}"))).collect();
    let blocks = roots
        .iter()
        .cloned()
        .map(|id| raw_paragraph(id, rich("x".repeat(BLOCK_TEXT))))
        .collect();
    let document = admitted(roots, blocks);
    let prior = document.snapshot();
    let mut stage = StructuralStage::from_snapshot(Arc::clone(&prior)).unwrap();
    assert_eq!(counts(&stage), (64, DOCUMENT_TEXT, 64));
    stage
        .insert(Parent::Root, 64, Block::group(bid("zero"), vec![]))
        .unwrap();
    assert_eq!(counts(&stage), (65, DOCUMENT_TEXT, 65));
    assert_eq!(
        stage.insert(
            parent("zero"),
            0,
            Block::paragraph(bid("overflow"), "x".into())
        ),
        Err(InsertionError::Model(ModelError::DocumentTextBytesExceeded))
    );
    assert_eq!(stage.ordered_children(&parent("zero")).unwrap(), &[]);
    assert_eq!(
        stage.lookup(&bid("overflow")).err(),
        Some(LookupError::UnknownBlock)
    );
    assert_eq!(counts(&stage), (65, DOCUMENT_TEXT, 65));
    assert_eq!(prior.blocks().len(), 64);
    assert!(Arc::ptr_eq(&prior, &document.snapshot()));
}
