use solace_core::{
    Revision,
    block_schema::{
        BlockRule, BoundSchema, CORE_VALIDATION_PROFILE, DocumentAdmissionError, FieldRule,
        PropertyLimit, PropertyRecord, PropertyRule, PropertyValue, SchemaBlockInput,
        SchemaDefinition, SchemaError, SchemaIdentity, SchemaRegistry,
    },
    model::{BlockId, BlockProperties, DocumentId, HeadingLevel, ModelError},
};
use std::sync::Arc;

fn plain(value: &str) -> solace_core::rich_text::RichText {
    solace_core::rich_text::RichText::try_new(value.into(), vec![]).unwrap()
}
fn bid(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn did(value: &str) -> DocumentId {
    DocumentId::new(value).unwrap()
}
fn record(entries: &[(&str, PropertyValue)]) -> PropertyRecord {
    entries
        .iter()
        .map(|(key, value)| ((*key).into(), value.clone()))
        .collect()
}
fn field(name: &str, required: bool, rule: PropertyRule) -> FieldRule {
    FieldRule {
        name: name.into(),
        required,
        rule,
    }
}
fn block_rule(name: &str, properties: Vec<FieldRule>) -> BlockRule {
    BlockRule {
        block_type: name.into(),
        properties,
    }
}
fn schema_identity(name: &str, version: u32) -> SchemaIdentity {
    SchemaIdentity::new(name, version).unwrap()
}
fn review() -> BoundSchema {
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &schema_identity("solace.review-core", 1),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
}
fn heading(properties: PropertyRecord) -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid("H"),
        block_type: "heading".into(),
        properties,
        child_ids: vec![],
        text: Some(plain("Notes e\u{301}")),
    }
}
fn group() -> SchemaBlockInput {
    SchemaBlockInput {
        id: bid("G"),
        block_type: "group".into(),
        properties: vec![],
        child_ids: vec![bid("H")],
        text: None,
    }
}
fn schema_error(error: DocumentAdmissionError, expected: SchemaError) {
    assert!(matches!(error, DocumentAdmissionError::Schema(actual) if actual == expected));
}

#[test]
fn registered_review_schema_binds_exact_identity_and_preserves_actual_heading_snapshot() {
    let schema = review();
    let input = record(&[("level", PropertyValue::Integer(2))]);
    let checked = schema.validate_properties("heading", &input).unwrap();
    assert_eq!(checked.properties(), input.as_slice());
    assert_eq!(checked.accounted_bytes(), 16); // 1 record + 6 key + 9 integer
    let document = schema
        .admit_document(
            did("doc-schema"),
            Revision::initial(),
            vec![bid("G")],
            vec![heading(input), group()],
        )
        .ok()
        .unwrap();
    assert_eq!(
        document.schema_identity(),
        &schema_identity("solace.review-core", 1)
    );
    assert_eq!(document.validation_profile(), CORE_VALIDATION_PROFILE);
    let snapshot = document.snapshot();
    assert_eq!(
        snapshot.schema_identity(),
        &schema_identity("solace.review-core", 1)
    );
    assert_eq!(snapshot.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(snapshot.model().document_id(), &did("doc-schema"));
    assert_eq!(snapshot.root_child_ids(), &[bid("G")]);
    assert_eq!(snapshot.revision(), Revision::initial());
    assert_eq!(snapshot.blocks()[0].id(), &bid("G"));
    assert_eq!(
        snapshot.blocks()[1].properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        }
    );
    assert_eq!(snapshot.blocks()[1].text(), Some("Notes e\u{301}"));
}

#[test]
fn typed_property_refusals_leave_prior_model_snapshot_untouched() {
    let schema = review();
    let document = schema
        .admit_document(
            did("doc-schema"),
            Revision::initial(),
            vec![bid("H")],
            vec![heading(record(&[("level", PropertyValue::Integer(2))]))],
        )
        .ok()
        .unwrap();
    let before = document.snapshot();
    for (payload, expected) in [
        (
            record(&[("level", PropertyValue::Text("2".into()))]),
            SchemaError::InvalidProperty,
        ),
        (vec![], SchemaError::InvalidProperty),
        (
            record(&[("level", PropertyValue::Integer(7))]),
            SchemaError::InvalidProperty,
        ),
        (
            record(&[
                ("level", PropertyValue::Integer(2)),
                ("unknown", PropertyValue::Boolean(true)),
            ]),
            SchemaError::InvalidProperty,
        ),
        (
            record(&[
                ("level", PropertyValue::Integer(2)),
                ("level", PropertyValue::Integer(2)),
            ]),
            SchemaError::DuplicatePropertyKey,
        ),
    ] {
        let failure = schema
            .admit_document(
                did("doc-schema"),
                before.revision(),
                vec![bid("H")],
                vec![heading(payload)],
            )
            .err()
            .unwrap();
        schema_error(failure, expected);
        let after = document.snapshot();
        assert!(Arc::ptr_eq(&before, &after));
        assert_eq!(
            after.blocks()[0].properties(),
            BlockProperties::Heading {
                level: HeadingLevel::new(2).unwrap()
            }
        );
        assert_eq!(after.revision(), Revision::initial());
    }
    assert_eq!(SchemaError::InvalidProperty.class(), "schema-mismatch");
    assert_eq!(SchemaError::InvalidProperty.reason(), "invalid-property");
    assert_eq!(SchemaError::DuplicatePropertyKey.class(), "malformed-data");
    assert_eq!(
        SchemaError::DuplicatePropertyKey.reason(),
        "duplicate-property-key"
    );
    assert_eq!(
        SchemaError::InvalidProperty.profile(),
        CORE_VALIDATION_PROFILE
    );
}

#[test]
fn unknown_schema_version_profile_and_type_have_no_fallback() {
    let registry = SchemaRegistry::new(vec![SchemaDefinition::review_core()]).unwrap();
    for identity in [
        schema_identity("solace.review-core", 2),
        schema_identity("Solace.review-core", 1),
    ] {
        assert_eq!(
            registry.bind(&identity, CORE_VALIDATION_PROFILE).err(),
            Some(SchemaError::UnsupportedSchema)
        );
    }
    assert_eq!(
        registry
            .bind(
                &schema_identity("solace.review-core", 1),
                "core-validation-v2"
            )
            .err(),
        Some(SchemaError::UnsupportedValidationProfile)
    );
    let bound = review();
    assert_eq!(
        bound.validate_properties("unknown-type", &vec![]).err(),
        Some(SchemaError::UnknownBlockType)
    );
    assert_eq!(SchemaError::UnknownBlockType.class(), "schema-mismatch");
    assert_eq!(SchemaError::UnknownBlockType.reason(), "unknown-block-type");
    assert_eq!(
        SchemaError::UnsupportedSchema.reason(),
        "unsupported-schema"
    );
}

fn custom_rule() -> SchemaDefinition {
    SchemaDefinition {
        identity: schema_identity("example.notice-schema", 1),
        blocks: vec![block_rule(
            "example.notice",
            vec![
                field(
                    "kind",
                    true,
                    PropertyRule::Text {
                        max_utf8_bytes: 8,
                        values: Some(vec!["note".into(), "warning".into()]),
                    },
                ),
                field("enabled", false, PropertyRule::Boolean),
                field(
                    "payload",
                    true,
                    PropertyRule::Record {
                        fields: vec![field(
                            "a",
                            true,
                            PropertyRule::Array {
                                max_items: 2,
                                item: Box::new(PropertyRule::Record {
                                    fields: vec![
                                        field(
                                            "count",
                                            true,
                                            PropertyRule::Integer {
                                                minimum: 0,
                                                maximum: 10,
                                            },
                                        ),
                                        field("empty", false, PropertyRule::Null),
                                    ],
                                }),
                            },
                        )],
                    },
                ),
            ],
        )],
    }
}
fn custom_payload() -> PropertyRecord {
    record(&[
        (
            "payload",
            PropertyValue::Record(record(&[(
                "a",
                PropertyValue::Array(vec![
                    PropertyValue::Record(record(&[
                        ("count", PropertyValue::Integer(3)),
                        ("empty", PropertyValue::Null),
                    ])),
                    PropertyValue::Record(record(&[("count", PropertyValue::Integer(4))])),
                ]),
            )])),
        ),
        ("kind", PropertyValue::Text("warning".into())),
    ])
}
#[test]
fn registered_typed_rules_validate_required_optional_nested_records_and_array_order() {
    let registry =
        SchemaRegistry::new(vec![SchemaDefinition::review_core(), custom_rule()]).unwrap();
    let bound = registry
        .bind(
            &schema_identity("example.notice-schema", 1),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let input = custom_payload();
    let validated = bound.validate_properties("example.notice", &input).unwrap();
    assert_eq!(validated.properties(), input.as_slice()); // exact values/order; no defaults
    assert_eq!(validated.accounted_bytes(), 65);
    let mut bad = input.clone();
    bad.push(("enabled".into(), PropertyValue::Integer(1)));
    assert_eq!(
        bound.validate_properties("example.notice", &bad).err(),
        Some(SchemaError::InvalidProperty)
    );
    let mut missing = input.clone();
    missing.retain(|(name, _)| name != "kind");
    assert_eq!(
        bound.validate_properties("example.notice", &missing).err(),
        Some(SchemaError::InvalidProperty)
    );
    let mut wrong_enum = input.clone();
    wrong_enum[1].1 = PropertyValue::Text("WARNING".into());
    assert_eq!(
        bound
            .validate_properties("example.notice", &wrong_enum)
            .err(),
        Some(SchemaError::InvalidProperty)
    );
    let mut duplicates = input.clone();
    duplicates.push(("kind".into(), PropertyValue::Text("note".into())));
    assert_eq!(
        bound
            .validate_properties("example.notice", &duplicates)
            .err(),
        Some(SchemaError::DuplicatePropertyKey)
    );
}
#[test]
fn validation_only_custom_schema_cannot_become_unsupported_live_document() {
    let bound = SchemaRegistry::new(vec![custom_rule()])
        .unwrap()
        .bind(
            &schema_identity("example.notice-schema", 1),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let input = custom_payload();
    assert!(bound.validate_properties("example.notice", &input).is_ok());
    let failure = bound
        .admit_document(
            did("unsupported"),
            Revision::initial(),
            vec![bid("N")],
            vec![SchemaBlockInput {
                id: bid("N"),
                block_type: "example.notice".into(),
                properties: input,
                child_ids: vec![],
                text: Some(plain("cannot enter fixed model")),
            }],
        )
        .err()
        .unwrap();
    schema_error(failure, SchemaError::UnsupportedSchema);
}
#[test]
fn reviewed_schema_cannot_be_redefined_and_duplicates_are_refused() {
    assert!(
        SchemaRegistry::new(vec![
            SchemaDefinition::review_core(),
            SchemaDefinition::review_core()
        ])
        .is_err()
    );
    let mut forged = SchemaDefinition::review_core();
    forged
        .blocks
        .iter_mut()
        .find(|b| b.block_type == "heading")
        .unwrap()
        .properties[0]
        .rule = PropertyRule::Integer {
        minimum: 0,
        maximum: 10,
    };
    assert!(SchemaRegistry::new(vec![forged]).is_err());
    let mut duplicate_field = custom_rule();
    let rule = duplicate_field.blocks[0].properties[0].clone();
    duplicate_field.blocks[0].properties.push(rule);
    assert_eq!(
        SchemaRegistry::new(vec![duplicate_field]).err(),
        Some(SchemaError::InvalidSchemaRule)
    );
}

fn large_schema() -> BoundSchema {
    let definition = SchemaDefinition {
        identity: schema_identity("example.large-schema", 1),
        blocks: vec![
            block_rule(
                "example.large",
                vec![field(
                    "label",
                    true,
                    PropertyRule::Text {
                        max_utf8_bytes: 65_536,
                        values: None,
                    },
                )],
            ),
            block_rule("example.empty", vec![]),
        ],
    };
    SchemaRegistry::new(vec![definition])
        .unwrap()
        .bind(
            &schema_identity("example.large-schema", 1),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
}
#[test]
fn block_property_byte_limit_is_inclusive_and_requires_typed_quota_failure() {
    let schema = large_schema();
    let exact = record(&[("label", PropertyValue::Text("é".repeat(32_764)))]);
    assert_eq!(
        schema
            .validate_properties("example.large", &exact)
            .unwrap()
            .accounted_bytes(),
        65_536
    );
    let over = record(&[("label", PropertyValue::Text("x".repeat(65_529)))]);
    let refusal = schema
        .validate_properties("example.large", &over)
        .err()
        .unwrap();
    assert_eq!(
        refusal,
        SchemaError::LimitExceeded(PropertyLimit::BlockPropertyBytes)
    );
    assert_eq!(refusal.class(), "quota-rejected");
    assert_eq!(refusal.reason(), "limit-exceeded");
    assert_eq!(
        refusal.limit(),
        Some((PropertyLimit::BlockPropertyBytes, 65_536))
    );
}
#[test]
fn document_property_budget_counts_all_records_and_preserves_inclusive_boundary() {
    let schema = large_schema();
    let exact = record(&[("label", PropertyValue::Text("x".repeat(65_528)))]);
    let empty: PropertyRecord = vec![];
    let copies = (0..256).map(|_| ("example.large", &exact));
    assert_eq!(
        schema
            .validate_document_property_total(copies.clone())
            .unwrap(),
        16_777_216
    );
    let error = schema
        .validate_document_property_total(copies.chain(std::iter::once(("example.empty", &empty))))
        .err()
        .unwrap();
    assert_eq!(
        error,
        SchemaError::LimitExceeded(PropertyLimit::DocumentPropertyBytes)
    );
    assert_eq!(
        error.limit(),
        Some((PropertyLimit::DocumentPropertyBytes, 16_777_216))
    );
}

fn nested_rule(n: usize) -> PropertyRule {
    (0..n).fold(PropertyRule::Boolean, |item, _| PropertyRule::Array {
        item: Box::new(item),
        max_items: 1,
    })
}
fn nested_value(n: usize) -> PropertyValue {
    (0..n).fold(PropertyValue::Boolean(true), |item, _| {
        PropertyValue::Array(vec![item])
    })
}
#[test]
fn property_depth_counts_root_record_and_nested_containers_not_scalars() {
    let definition = SchemaDefinition {
        identity: schema_identity("example.depth-schema", 1),
        blocks: vec![block_rule(
            "example.depth",
            vec![field("nested", true, nested_rule(31))],
        )],
    };
    let schema = SchemaRegistry::new(vec![definition])
        .unwrap()
        .bind(
            &schema_identity("example.depth-schema", 1),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    assert!(
        schema
            .validate_properties("example.depth", &record(&[("nested", nested_value(31))]))
            .is_ok()
    );
    let error = schema
        .validate_properties("example.depth", &record(&[("nested", nested_value(32))]))
        .err()
        .unwrap();
    assert_eq!(
        error,
        SchemaError::LimitExceeded(PropertyLimit::PropertyDepth)
    );
    assert_eq!(error.limit(), Some((PropertyLimit::PropertyDepth, 32)));
}

#[test]
fn unsafe_number_and_nested_duplicate_refuse_without_coercion() {
    let bound = SchemaRegistry::new(vec![custom_rule()])
        .unwrap()
        .bind(
            &schema_identity("example.notice-schema", 1),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let mut invalid_number = custom_payload();
    invalid_number.push((
        "enabled".into(),
        PropertyValue::Integer(9_007_199_254_740_992),
    ));
    assert_eq!(
        bound
            .validate_properties("example.notice", &invalid_number)
            .err(),
        Some(SchemaError::InvalidFieldShape)
    );
    let nested_duplicate = record(&[
        ("kind", PropertyValue::Text("note".into())),
        (
            "payload",
            PropertyValue::Record(record(&[(
                "a",
                PropertyValue::Array(vec![PropertyValue::Record(record(&[
                    ("count", PropertyValue::Integer(1)),
                    ("count", PropertyValue::Integer(2)),
                ]))]),
            )])),
        ),
    ]);
    assert_eq!(
        bound
            .validate_properties("example.notice", &nested_duplicate)
            .err(),
        Some(SchemaError::DuplicatePropertyKey)
    );
}

#[test]
fn unknown_opaque_metadata_is_not_a_core_property_and_known_shape_cannot_drop_text() {
    let bound = review();
    assert_eq!(
        bound
            .validate_properties(
                "paragraph",
                &record(&[("extensionData", PropertyValue::Text("opaque".into()))])
            )
            .err(),
        Some(SchemaError::InvalidProperty)
    );
    let mut malformed = group();
    malformed.text = Some(plain("must not drop this"));
    let error = bound
        .admit_document(
            did("shape"),
            Revision::initial(),
            vec![bid("G")],
            vec![malformed],
        )
        .err()
        .unwrap();
    schema_error(error, SchemaError::InvalidFieldShape);
}

#[test]
fn known_oversized_candidate_cannot_replace_accepted_snapshot() {
    let schema = review();
    let accepted = schema
        .admit_document(
            did("doc"),
            Revision::initial(),
            vec![bid("H")],
            vec![heading(record(&[("level", PropertyValue::Integer(2))]))],
        )
        .ok()
        .unwrap();
    let before = accepted.snapshot();
    let error = schema
        .admit_document(
            did("doc"),
            before.revision(),
            vec![bid("H")],
            vec![heading(record(&[(
                "level",
                PropertyValue::Text("x".repeat(65_529)),
            )]))],
        )
        .err()
        .unwrap();
    schema_error(
        error,
        SchemaError::LimitExceeded(PropertyLimit::BlockPropertyBytes),
    );
    assert!(Arc::ptr_eq(&before, &accepted.snapshot()));
}

#[test]
fn early_block_and_reference_count_refusal_precedes_model_materialization() {
    let schema = review();
    // Every candidate has an intentionally unknown type: a known exceeded
    // cardinality is refused before allocating a second block collection.
    let over = (0..100_001)
        .map(|_| SchemaBlockInput {
            id: bid("H"),
            block_type: "unknown".into(),
            properties: vec![],
            child_ids: vec![],
            text: None,
        })
        .collect();
    let err = schema
        .admit_document(did("many"), Revision::initial(), vec![], over)
        .err()
        .unwrap();
    assert_eq!(
        err,
        DocumentAdmissionError::Model(ModelError::BlockCountExceeded)
    );
    let mut block = group();
    block.block_type = "unknown".into();
    block.child_ids = vec![bid("G"); 100_000]; // with the root reference: 100001
    let err = schema
        .admit_document(
            did("refs"),
            Revision::initial(),
            vec![bid("G")],
            vec![block],
        )
        .err()
        .unwrap();
    assert_eq!(
        err,
        DocumentAdmissionError::Model(ModelError::InvalidParent)
    );
}

#[test]
fn bound_schema_outlives_registry_and_canonicalizes_only_rule_order() {
    let bound = {
        let mut definition = SchemaDefinition::review_core();
        definition.blocks.reverse();
        let registry = SchemaRegistry::new(vec![definition]).unwrap();
        registry
            .bind(
                &schema_identity("solace.review-core", 1),
                CORE_VALIDATION_PROFILE,
            )
            .unwrap()
    };
    let document = bound
        .admit_document(
            did("retained-schema"),
            Revision::initial(),
            vec![bid("H")],
            vec![heading(record(&[("level", PropertyValue::Integer(6))]))],
        )
        .ok()
        .unwrap();
    let snapshot = document.snapshot();
    drop(bound);
    drop(document);
    assert_eq!(
        snapshot.schema_identity(),
        &schema_identity("solace.review-core", 1)
    );
    assert_eq!(
        snapshot.blocks()[0].properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(6).unwrap()
        }
    );
}

#[test]
fn nested_required_range_array_and_null_rules_do_not_coerce() {
    let schema = SchemaRegistry::new(vec![custom_rule()])
        .unwrap()
        .bind(
            &schema_identity("example.notice-schema", 1),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    for item in [
        record(&[("count", PropertyValue::Integer(11))]),
        record(&[("empty", PropertyValue::Null)]),
        record(&[
            ("count", PropertyValue::Integer(1)),
            ("empty", PropertyValue::Boolean(false)),
        ]),
    ] {
        let input = record(&[
            ("kind", PropertyValue::Text("note".into())),
            (
                "payload",
                PropertyValue::Record(record(&[(
                    "a",
                    PropertyValue::Array(vec![PropertyValue::Record(item)]),
                )])),
            ),
        ]);
        assert_eq!(
            schema.validate_properties("example.notice", &input).err(),
            Some(SchemaError::InvalidProperty)
        );
    }
    let item = PropertyValue::Record(record(&[("count", PropertyValue::Integer(0))]));
    let input = record(&[
        ("kind", PropertyValue::Text("note".into())),
        (
            "payload",
            PropertyValue::Record(record(&[("a", PropertyValue::Array(vec![item; 3]))])),
        ),
    ]);
    assert_eq!(
        schema.validate_properties("example.notice", &input).err(),
        Some(SchemaError::InvalidProperty)
    );
}

#[test]
fn invalid_rule_depth_ranges_and_duplicate_type_are_refused_at_registration() {
    let mut excessive_depth = custom_rule();
    excessive_depth.blocks[0].properties[0].rule = nested_rule(32);
    assert_eq!(
        SchemaRegistry::new(vec![excessive_depth]).err(),
        Some(SchemaError::InvalidSchemaRule)
    );
    let mut unsafe_declaration = custom_rule();
    unsafe_declaration.blocks[0].properties[0].rule = PropertyRule::Integer {
        minimum: -9_007_199_254_740_992,
        maximum: 0,
    };
    assert_eq!(
        SchemaRegistry::new(vec![unsafe_declaration]).err(),
        Some(SchemaError::InvalidSchemaRule)
    );
    let mut bad_range = custom_rule();
    bad_range.blocks[0].properties[0].rule = PropertyRule::Integer {
        minimum: 1,
        maximum: 0,
    };
    assert_eq!(
        SchemaRegistry::new(vec![bad_range]).err(),
        Some(SchemaError::InvalidSchemaRule)
    );
    let mut duplicate_type = custom_rule();
    duplicate_type.blocks.push(duplicate_type.blocks[0].clone());
    assert_eq!(
        SchemaRegistry::new(vec![duplicate_type]).err(),
        Some(SchemaError::InvalidSchemaRule)
    );
}

#[test]
fn registered_schema_snapshot_retains_exact_checked_rich_text_and_heading_payload() {
    use solace_core::rich_text::{Mark, MarkSpan, RichText};
    let schema = review();
    let text = "Notes e\u{301}";
    let rich = RichText::try_new(
        text.into(),
        vec![
            MarkSpan::new(0, 5, Mark::Bold),
            MarkSpan::new(6, 9, Mark::Emphasis),
        ],
    )
    .unwrap();
    let mut candidate = heading(record(&[("level", PropertyValue::Integer(3))]));
    candidate.text = Some(rich.clone());
    let accepted = schema
        .admit_document(
            did("marked-heading"),
            Revision::initial(),
            vec![bid("H")],
            vec![candidate],
        )
        .ok()
        .unwrap();
    let before = accepted.snapshot();
    assert_eq!(
        before.schema_identity(),
        &schema_identity("solace.review-core", 1)
    );
    assert_eq!(
        before.blocks()[0].properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(3).unwrap()
        }
    );
    assert_eq!(before.blocks()[0].rich_text(), Some(&rich));
    assert_eq!(before.blocks()[0].text(), Some(text));
    let mut invalid = heading(record(&[("level", PropertyValue::Integer(0))]));
    invalid.text = Some(rich.clone());
    let refusal = schema
        .admit_document(
            did("marked-heading"),
            before.revision(),
            vec![bid("H")],
            vec![invalid],
        )
        .err()
        .unwrap();
    schema_error(refusal, SchemaError::InvalidProperty);
    assert!(Arc::ptr_eq(&before, &accepted.snapshot()));
    assert_eq!(accepted.snapshot().blocks()[0].rich_text(), Some(&rich));
}
