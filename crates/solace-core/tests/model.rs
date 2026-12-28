use solace_core::{
    Revision,
    model::{
        Block, BlockId, BlockProperties, BlockType, Document, DocumentId, HeadingLevel, ModelError,
    },
};

fn bid(value: &str) -> BlockId {
    BlockId::new(value).expect("valid fixture block ID")
}

fn did(value: &str) -> DocumentId {
    DocumentId::new(value).expect("valid fixture document ID")
}

fn rev_seven() -> Revision {
    (0..7).fold(Revision::initial(), |value, _| {
        value.checked_next().unwrap()
    })
}

fn paragraph(id: &str, text: &str) -> Block {
    Block::paragraph(bid(id), text.to_owned())
}

fn fixture() -> Document {
    // CORE-001 initial revision-7 snapshot. Lookup row order is deliberately shuffled.
    Document::try_new(
        did("doc-a"),
        rev_seven(),
        vec![bid("G1"), bid("G2"), bid("H1")],
        vec![
            Block::heading(bid("H1"), HeadingLevel::new(2).unwrap(), "Notes".into()),
            paragraph("P2", "keep"),
            Block::group(bid("G2"), vec![bid("P2")]),
            paragraph("P1", "alpha"),
            Block::group(bid("G1"), vec![bid("P1")]),
        ],
    )
    .expect("complete valid tree is admitted")
}

#[test]
fn materializes_reference_tree_in_semantic_order() {
    let snapshot = fixture().snapshot();
    assert_eq!(snapshot.document_id().as_str(), "doc-a");
    assert_eq!(snapshot.revision(), rev_seven());
    assert_eq!(
        snapshot.root_child_ids(),
        &[bid("G1"), bid("G2"), bid("H1")]
    );
    let blocks = snapshot.blocks();
    let order: Vec<_> = blocks.iter().map(|b| b.id().as_str()).collect();
    assert_eq!(order, ["G1", "P1", "G2", "P2", "H1"]);
    assert_eq!(blocks[0].block_type(), BlockType::Group);
    assert_eq!(blocks[0].properties(), BlockProperties::Empty);
    assert_eq!(blocks[0].child_ids(), &[bid("P1")]);
    assert_eq!(blocks[0].text(), None);
    assert_eq!(blocks[1].block_type(), BlockType::Paragraph);
    assert_eq!(blocks[1].properties(), BlockProperties::Empty);
    assert_eq!(blocks[1].text(), Some("alpha"));
    assert!(blocks[1].child_ids().is_empty());
    assert_eq!(blocks[2].child_ids(), &[bid("P2")]);
    assert_eq!(blocks[3].text(), Some("keep"));
    assert_eq!(blocks[4].block_type(), BlockType::Heading);
    assert_eq!(
        blocks[4].properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        }
    );
    assert_eq!(blocks[4].text(), Some("Notes"));
    assert!(blocks[4].child_ids().is_empty());
}

#[test]
fn empty_document_has_only_virtual_root() {
    let doc = Document::try_new(did("empty"), Revision::initial(), vec![], vec![]).unwrap();
    let snapshot = doc.snapshot();
    assert!(snapshot.root_child_ids().is_empty());
    assert!(snapshot.blocks().is_empty());
    assert_eq!(snapshot.revision(), Revision::initial());
}

#[test]
fn retained_snapshot_survives_document_and_separate_revision() {
    let doc = fixture();
    let prior = doc.snapshot();
    let prior_revision = prior.revision();
    drop(doc);
    let independently_constructed = Document::try_new(
        did("doc-a"),
        prior_revision.checked_next().unwrap(),
        vec![bid("P1")],
        vec![paragraph("P1", "different snapshot")],
    )
    .unwrap()
    .snapshot();
    assert_eq!(prior.revision(), rev_seven());
    assert_eq!(
        prior
            .blocks()
            .iter()
            .find(|b| b.id() == &bid("P1"))
            .unwrap()
            .text(),
        Some("alpha")
    );
    assert_eq!(
        independently_constructed.blocks()[0].text(),
        Some("different snapshot")
    );
    assert_ne!(prior.revision(), independently_constructed.revision());
}

#[test]
fn duplicate_block_records_are_refused_atomically() {
    let prior = fixture().snapshot();
    let result = Document::try_new(
        did("doc-a"),
        prior.revision(),
        vec![bid("P1")],
        vec![paragraph("P1", "a"), paragraph("P1", "b")],
    );
    assert_eq!(result.err(), Some(ModelError::DuplicateBlockId));
    assert_eq!(prior.blocks().len(), 5);
    assert_eq!(prior.revision(), rev_seven());
}

#[test]
fn identifiers_enforce_nonempty_exact_utf8_byte_bounds() {
    assert_eq!(DocumentId::new("").err(), Some(ModelError::EmptyIdentifier));
    assert_eq!(BlockId::new("").err(), Some(ModelError::EmptyIdentifier));
    let max_ascii = "x".repeat(256);
    let too_long_ascii = "x".repeat(257);
    assert_eq!(DocumentId::new(&max_ascii).unwrap().as_str(), max_ascii);
    assert_eq!(BlockId::new(&max_ascii).unwrap().as_str(), max_ascii);
    assert_eq!(
        DocumentId::new(&too_long_ascii).err(),
        Some(ModelError::IdentifierTooLong)
    );
    assert_eq!(
        BlockId::new(&too_long_ascii).err(),
        Some(ModelError::IdentifierTooLong)
    );
    let max_utf8 = "é".repeat(128);
    assert_eq!(BlockId::new(&max_utf8).unwrap().as_str(), max_utf8);
    assert_eq!(
        DocumentId::new(&"é".repeat(129)).err(),
        Some(ModelError::IdentifierTooLong)
    );
    assert_eq!(
        BlockId::new(&"é".repeat(129)).err(),
        Some(ModelError::IdentifierTooLong)
    );
    assert_ne!(bid("P1"), bid("p1"));
    assert_ne!(bid("é"), bid("e\u{301}"));
    assert_eq!(bid("e\u{301}").as_str().as_bytes(), [0x65, 0xcc, 0x81]);
}

#[test]
fn heading_properties_accept_only_known_level_range() {
    assert_eq!(
        HeadingLevel::new(0).err(),
        Some(ModelError::InvalidHeadingLevel)
    );
    assert_eq!(
        HeadingLevel::new(7).err(),
        Some(ModelError::InvalidHeadingLevel)
    );
    assert_eq!(HeadingLevel::new(1).unwrap().get(), 1);
    assert_eq!(HeadingLevel::new(6).unwrap().get(), 6);
}

#[test]
fn dangling_references_are_refused() {
    let result = Document::try_new(
        did("dangling"),
        Revision::initial(),
        vec![bid("G")],
        vec![Block::group(bid("G"), vec![bid("missing")])],
    );
    assert_eq!(result.err(), Some(ModelError::MissingBlock));
}

#[test]
fn duplicate_parentage_and_root_membership_are_refused() {
    let result = Document::try_new(
        did("double"),
        Revision::initial(),
        vec![bid("A"), bid("B")],
        vec![
            Block::group(bid("A"), vec![bid("P")]),
            Block::group(bid("B"), vec![bid("P")]),
            paragraph("P", "x"),
        ],
    );
    assert_eq!(result.err(), Some(ModelError::InvalidParent));
    let result = Document::try_new(
        did("root-repeat"),
        Revision::initial(),
        vec![bid("P"), bid("P")],
        vec![paragraph("P", "x")],
    );
    assert_eq!(result.err(), Some(ModelError::InvalidParent));
}

#[test]
fn reachable_cycle_is_refused() {
    let result = Document::try_new(
        did("cyclic"),
        Revision::initial(),
        vec![bid("A")],
        vec![
            Block::group(bid("A"), vec![bid("B")]),
            Block::group(bid("B"), vec![bid("A")]),
        ],
    );
    assert_eq!(result.err(), Some(ModelError::Cycle));
}

#[test]
fn unreachable_records_are_refused() {
    let result = Document::try_new(
        did("orphan"),
        Revision::initial(),
        vec![bid("P")],
        vec![paragraph("P", "x"), paragraph("Q", "not reachable")],
    );
    assert_eq!(result.err(), Some(ModelError::UnreachableBlock));
}

fn chain(depth: usize) -> Result<Document, ModelError> {
    let ids: Vec<_> = (0..depth).map(|n| bid(&format!("node-{n}"))).collect();
    let blocks = (0..depth)
        .map(|i| {
            if i + 1 == depth {
                Block::paragraph(ids[i].clone(), String::new())
            } else {
                Block::group(ids[i].clone(), vec![ids[i + 1].clone()])
            }
        })
        .collect();
    Document::try_new(
        did("chain"),
        Revision::initial(),
        vec![ids[0].clone()],
        blocks,
    )
}

#[test]
fn initial_model_tree_depth_guard_is_inclusive() {
    assert_eq!(chain(128).unwrap().snapshot().blocks().len(), 128);
    assert_eq!(chain(129).err(), Some(ModelError::TreeDepthExceeded));
}

#[test]
fn initial_model_block_count_guard_refuses_over_limit() {
    // The count guard is independent of duplicate IDs and runs before allocating validation indexes.
    let blocks = vec![paragraph("P", ""); 100_001];
    let result = Document::try_new(did("too-many"), Revision::initial(), vec![], blocks);
    assert_eq!(result.err(), Some(ModelError::BlockCountExceeded));
}

#[test]
fn initial_model_text_byte_guard_is_inclusive() {
    let max = "é".repeat(524_288); // exactly 1,048,576 UTF-8 bytes
    let doc = Document::try_new(
        did("max-text"),
        Revision::initial(),
        vec![bid("P")],
        vec![Block::paragraph(bid("P"), max)],
    )
    .unwrap();
    assert_eq!(doc.snapshot().blocks()[0].text().unwrap().len(), 1_048_576);
    let oversized = "x".repeat(1_048_577);
    let result = Document::try_new(
        did("over-text"),
        Revision::initial(),
        vec![bid("P")],
        vec![Block::paragraph(bid("P"), oversized)],
    );
    assert_eq!(result.err(), Some(ModelError::BlockTextBytesExceeded));
}

#[test]
fn initial_model_document_text_total_guard_refuses_over_limit() {
    let ids: Vec<_> = (0..65).map(|n| bid(&format!("P{n}"))).collect();
    let text = "x".repeat(1_048_576);
    let mut blocks: Vec<_> = ids[..64]
        .iter()
        .map(|id| Block::paragraph(id.clone(), text.clone()))
        .collect();
    blocks.push(Block::paragraph(ids[64].clone(), "!".into()));
    // All per-block lengths valid, total 67,108,865 bytes, exactly one above cap.
    let result = Document::try_new(did("over-total"), Revision::initial(), ids, blocks);
    assert_eq!(result.err(), Some(ModelError::DocumentTextBytesExceeded));
}

#[test]
fn known_block_shapes_keep_semantic_fields_separate() {
    let group = Block::group(bid("G1"), vec![bid("P1")]);
    let paragraph = Block::paragraph(bid("P1"), "alpha".into());
    let heading = Block::heading(bid("H1"), HeadingLevel::new(2).unwrap(), "Notes".into());
    assert_eq!(group.block_type(), BlockType::Group);
    assert_eq!(group.properties(), BlockProperties::Empty);
    assert_eq!(group.child_ids(), &[bid("P1")]);
    assert_eq!(group.text(), None);
    assert_eq!(paragraph.id().as_str(), "P1");
    assert_eq!(paragraph.block_type(), BlockType::Paragraph);
    assert_eq!(paragraph.properties(), BlockProperties::Empty);
    assert_eq!(paragraph.text(), Some("alpha"));
    assert!(paragraph.child_ids().is_empty());
    assert_eq!(heading.block_type(), BlockType::Heading);
    assert_eq!(
        heading.properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        }
    );
    assert_eq!(heading.text(), Some("Notes"));
    assert!(heading.child_ids().is_empty());
}
