use solace_core::{
    Revision,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyLimit, PropertyValue, SchemaBlockInput,
        SchemaBoundSnapshot, SchemaDefinition, SchemaError, SchemaIdentity, SchemaRegistry,
    },
    block_store::{LookupError, Parent},
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    property_edits::{PropertyChange, PropertyEditError, stage_property_edit},
    rich_text::{Mark, MarkSpan, RichText},
};
use std::{ptr, sync::Arc};

fn bid(id: &str) -> BlockId {
    BlockId::new(id).unwrap()
}
fn set(key: &str, value: PropertyValue) -> PropertyChange {
    PropertyChange::Set {
        key: key.into(),
        value,
    }
}
fn unset(key: &str) -> PropertyChange {
    PropertyChange::Unset { key: key.into() }
}
fn level(n: u8) -> BlockProperties {
    BlockProperties::Heading {
        level: HeadingLevel::new(n).unwrap(),
    }
}

fn rich() -> RichText {
    // The first EGC is e + combining acute; marks include a multi-scalar EGC.
    RichText::try_new(
        "e\u{301} 🙂".into(),
        vec![
            MarkSpan::new(0, 3, Mark::Bold),
            MarkSpan::new(0, 8, Mark::Emphasis),
        ],
    )
    .unwrap()
}

fn heading(id: &str, n: i64) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid(id),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(n))],
        child_ids: vec![],
        text: Some(rich()),
    }
}

fn fixture() -> Arc<SchemaBoundSnapshot> {
    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    schema
        .admit_document(
            DocumentId::new("doc-properties").unwrap(),
            Revision::initial().checked_next().unwrap(),
            vec![bid("G"), bid("H2")],
            vec![
                heading("H2", 6),
                SchemaBlockInput {
                    id: bid("P"),
                    block_type: "paragraph".into(),
                    properties: vec![],
                    child_ids: vec![],
                    text: Some(RichText::try_new("adjacent".into(), vec![]).unwrap()),
                },
                heading("H", 2),
                SchemaBlockInput {
                    id: bid("G"),
                    block_type: "group".into(),
                    properties: vec![],
                    child_ids: vec![bid("H"), bid("P")],
                    text: None,
                },
            ],
        )
        .ok()
        .unwrap()
        .snapshot()
}

fn source_unchanged(source: &SchemaBoundSnapshot) {
    let model = source.model();
    assert_eq!(source.schema_identity().id(), "solace.review-core");
    assert_eq!(source.schema_identity().version(), 1);
    assert_eq!(source.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(
        source.revision(),
        Revision::initial().checked_next().unwrap()
    );
    assert_eq!(model.document_id().as_str(), "doc-properties");
    assert_eq!(source.root_child_ids(), &[bid("G"), bid("H2")]);
    assert_eq!(
        model.ordered_children(&Parent::Block(bid("G"))).unwrap(),
        &[bid("H"), bid("P")]
    );
    assert_eq!(
        model.parent_of(&bid("H")).unwrap(),
        &Parent::Block(bid("G"))
    );
    assert_eq!(model.lookup(&bid("H")).unwrap().properties(), level(2));
    assert_eq!(model.lookup(&bid("H")).unwrap().rich_text(), Some(&rich()));
    assert_eq!(model.lookup(&bid("H2")).unwrap().properties(), level(6));
    assert_eq!(model.lookup(&bid("P")).unwrap().text(), Some("adjacent"));
    assert_eq!(
        source
            .blocks()
            .iter()
            .map(|block| block.id().as_str())
            .collect::<Vec<_>>(),
        ["G", "H", "P", "H2"]
    );
}

#[test]
fn approved_patch_replaces_only_target_property_and_preserves_snapshot_order() {
    let source = fixture();
    let staged = stage_property_edit(
        &source,
        &bid("H"),
        vec![set("level", PropertyValue::Integer(4))],
    )
    .unwrap_or_else(|error| panic!("unexpected refusal: {error:?}"));

    assert!(ptr::eq(staged.source(), source.as_ref()));
    assert!(ptr::eq(
        staged.original(),
        source.model().lookup(&bid("H")).unwrap()
    ));
    assert_eq!(staged.changed_keys(), &["level"]);
    let replacement = staged.proposed_block();
    assert_eq!(replacement.id(), &bid("H"));
    assert_eq!(replacement.block_type(), BlockType::Heading);
    assert_eq!(replacement.properties(), level(4));
    assert_eq!(replacement.rich_text(), staged.original().rich_text());
    assert_eq!(replacement.child_ids(), staged.original().child_ids());
    assert!(!ptr::eq(replacement, staged.original()));
    assert!(ptr::eq(staged.lookup(&bid("H")).unwrap(), replacement));

    // Staged view borrows all untouched records, not reconstructed copies.
    let candidate: Vec<&Block> = staged.blocks().collect();
    assert_eq!(
        candidate
            .iter()
            .map(|block| block.id().as_str())
            .collect::<Vec<_>>(),
        ["G", "H", "P", "H2"]
    );
    assert!(ptr::eq(candidate[1], replacement));
    for (index, id) in [(0, "G"), (2, "P"), (3, "H2")] {
        assert!(ptr::eq(
            candidate[index],
            source.model().lookup(&bid(id)).unwrap()
        ));
        assert!(ptr::eq(staged.lookup(&bid(id)).unwrap(), candidate[index]));
    }
    assert_eq!(candidate[0].child_ids(), &[bid("H"), bid("P")]);
    assert_eq!(staged.source().root_child_ids(), &[bid("G"), bid("H2")]);
    assert!(matches!(
        staged.lookup(&bid("missing")),
        Err(LookupError::UnknownBlock)
    ));
    source_unchanged(&source);
}

#[test]
fn missing_patch_and_explicit_same_value_are_distinct_from_unset_and_no_change() {
    let source = fixture();
    for patch in [vec![], vec![set("level", PropertyValue::Integer(2))]] {
        let staged = stage_property_edit(&source, &bid("H"), patch)
            .unwrap_or_else(|error| panic!("{error:?}"));
        assert!(staged.changed_keys().is_empty());
        assert!(ptr::eq(staged.proposed_block(), staged.original()));
        assert!(ptr::eq(
            staged.lookup(&bid("H")).unwrap(),
            staged.original()
        ));
        source_unchanged(&source);
    }
    // An empty patch is admissible also for a block with no known properties.
    for id in ["G", "P"] {
        let staged = stage_property_edit(&source, &bid(id), vec![])
            .unwrap_or_else(|error| panic!("{error:?}"));
        assert!(staged.changed_keys().is_empty());
        assert!(ptr::eq(staged.original(), staged.proposed_block()));
    }
    rejected(
        &source,
        "H",
        vec![unset("level")],
        SchemaError::InvalidProperty,
    );
}

fn rejected(
    source: &SchemaBoundSnapshot,
    id: &str,
    patch: Vec<PropertyChange>,
    expected: SchemaError,
) {
    let before = source.model().lookup(&bid(id)).unwrap();
    assert!(matches!(
        stage_property_edit(source, &bid(id), patch),
        Err(PropertyEditError::Schema(actual)) if actual == expected
    ));
    assert!(ptr::eq(before, source.model().lookup(&bid(id)).unwrap()));
    source_unchanged(source);
}

#[test]
fn required_unset_and_unknown_keys_on_every_known_type_reject_atomically() {
    let source = fixture();
    rejected(
        &source,
        "H",
        vec![unset("level")],
        SchemaError::InvalidProperty,
    );
    for id in ["H", "G", "P"] {
        rejected(
            &source,
            id,
            vec![set("unknown", PropertyValue::Null)],
            SchemaError::InvalidProperty,
        );
        rejected(
            &source,
            id,
            vec![unset("unknown")],
            SchemaError::InvalidProperty,
        );
    }
    for id in ["G", "P"] {
        rejected(
            &source,
            id,
            vec![set("level", PropertyValue::Integer(3))],
            SchemaError::InvalidProperty,
        );
        rejected(
            &source,
            id,
            vec![unset("level")],
            SchemaError::InvalidProperty,
        );
    }
    rejected(
        &source,
        "H",
        vec![set("level", PropertyValue::Integer(5)), unset("Level")],
        SchemaError::InvalidProperty,
    );
    rejected(
        &source,
        "H",
        vec![
            set("level", PropertyValue::Integer(5)),
            set("unknown", PropertyValue::Null),
        ],
        SchemaError::InvalidProperty,
    );
}

#[test]
fn wrong_kind_invalid_value_and_oversized_property_return_typed_refusal() {
    let source = fixture();
    for value in [
        PropertyValue::Null,
        PropertyValue::Boolean(true),
        PropertyValue::Text("4".into()),
        PropertyValue::Integer(0),
        PropertyValue::Integer(7),
        PropertyValue::Integer(-1),
    ] {
        rejected(
            &source,
            "H",
            vec![set("level", value)],
            SchemaError::InvalidProperty,
        );
    }
    rejected(
        &source,
        "H",
        vec![set("level", PropertyValue::Integer(i64::MAX))],
        SchemaError::InvalidFieldShape,
    );
    rejected(
        &source,
        "H",
        vec![set("level", PropertyValue::Text("x".repeat(65_536)))],
        SchemaError::LimitExceeded(PropertyLimit::BlockPropertyBytes),
    );
}

#[test]
fn duplicate_set_unset_never_last_write_wins() {
    let source = fixture();
    for patch in [
        vec![
            set("level", PropertyValue::Integer(3)),
            set("level", PropertyValue::Integer(4)),
        ],
        vec![set("level", PropertyValue::Integer(3)), unset("level")],
        vec![unset("level"), set("level", PropertyValue::Integer(3))],
        vec![unset("level"), unset("level")],
    ] {
        rejected(&source, "H", patch, SchemaError::DuplicatePropertyKey);
    }
}

#[test]
fn exact_index_miss_returns_typed_lookup_refusal_without_fallback() {
    let source = fixture();
    for id in ["h", "unknown", "ROOT"] {
        assert!(matches!(
            stage_property_edit(
                &source,
                &bid(id),
                vec![set("level", PropertyValue::Integer(3))]
            ),
            Err(PropertyEditError::Lookup(LookupError::UnknownBlock))
        ));
        source_unchanged(&source);
    }
}

#[test]
fn all_approved_levels_preserve_fixed_property_charge_and_independent_proposals() {
    let source = fixture();
    // The review-core heading record costs 16 logical bytes for every
    // accepted integer level. Count empty group/paragraph records too.
    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(source.schema_identity(), source.validation_profile())
        .unwrap();
    let empty = vec![];
    let old = vec![("level".into(), PropertyValue::Integer(2))];
    let adjacent = vec![("level".into(), PropertyValue::Integer(6))];
    assert_eq!(
        schema
            .validate_document_property_total([
                ("group", &empty),
                ("heading", &old),
                ("paragraph", &empty),
                ("heading", &adjacent),
            ])
            .unwrap(),
        34
    );
    // Separate proposals from the same immutable source don't silently
    // adopt each other or advance a revision.
    let first = stage_property_edit(
        &source,
        &bid("H"),
        vec![set("level", PropertyValue::Integer(1))],
    )
    .ok()
    .unwrap();
    for n in 1..=6u8 {
        let staged = stage_property_edit(
            &source,
            &bid("H"),
            vec![set("level", PropertyValue::Integer(i64::from(n)))],
        )
        .ok()
        .unwrap();
        let properties = vec![("level".into(), PropertyValue::Integer(i64::from(n)))];
        assert_eq!(
            schema
                .validate_document_property_total([
                    ("group", &empty),
                    ("heading", &properties),
                    ("paragraph", &empty),
                    ("heading", &adjacent),
                ])
                .unwrap(),
            34
        );
        assert_eq!(staged.proposed_block().properties(), level(n));
        assert_eq!(
            staged.proposed_block().rich_text(),
            source.model().lookup(&bid("H")).unwrap().rich_text()
        );
        assert_eq!(staged.changed_keys().len(), usize::from(n != 2));
        assert_eq!(first.proposed_block().properties(), level(1));
        source_unchanged(&source);
    }
}

#[test]
fn decoded_shape_and_quota_guards_precede_closed_schema_matching() {
    let source = fixture();
    // A record has depth one; 31 nested arrays reach depth 32.
    let nested = |arrays| {
        (0..arrays).fold(PropertyValue::Null, |value, _| {
            PropertyValue::Array(vec![value])
        })
    };
    rejected(
        &source,
        "H",
        vec![set("level", nested(31))],
        SchemaError::InvalidProperty,
    );
    rejected(
        &source,
        "H",
        vec![set("level", nested(32))],
        SchemaError::LimitExceeded(PropertyLimit::PropertyDepth),
    );
    rejected(
        &source,
        "H",
        vec![set(
            "level",
            PropertyValue::Record(vec![
                ("x".into(), PropertyValue::Null),
                ("x".into(), PropertyValue::Null),
            ]),
        )],
        SchemaError::DuplicatePropertyKey,
    );
    rejected(
        &source,
        "H",
        vec![set(&"x".repeat(65_536), PropertyValue::Null)],
        SchemaError::LimitExceeded(PropertyLimit::BlockPropertyBytes),
    );
}
