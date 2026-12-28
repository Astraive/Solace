use solace_core::model::{
    Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel, ModelError,
};

fn bid(value: &str) -> BlockId {
    BlockId::new(value).expect("valid fixture block ID")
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
