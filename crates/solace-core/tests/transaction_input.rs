use solace_core::{
    block_schema::{PropertyLimit, PropertyValue, SchemaError},
    model::{Block, BlockId, HeadingLevel},
    property_edits::PropertyChange,
    transaction_input::{
        BatchInputError, BatchInputLimit, SuppliedInput, preflight_supplied_inputs,
    },
};

fn set(key: &str, value: PropertyValue) -> PropertyChange {
    PropertyChange::Set {
        key: key.into(),
        value,
    }
}
fn unset(key: &str) -> PropertyChange {
    PropertyChange::Unset { key: key.into() }
}
fn measure(inputs: &[SuppliedInput<'_>], count: usize, payload: usize) {
    let actual = preflight_supplied_inputs(inputs).unwrap();
    assert_eq!(actual.operations(), count);
    assert_eq!(actual.payload_bytes(), payload);
}
fn batch_limit(inputs: &[SuppliedInput<'_>], limit: BatchInputLimit) {
    let error = preflight_supplied_inputs(inputs).unwrap_err();
    assert_eq!(error, BatchInputError::LimitExceeded(limit));
    assert_eq!(error.class(), "quota-rejected");
    assert_eq!(error.reason(), "limit-exceeded");
    assert_eq!(error.profile(), "core-validation-v1");
    assert_eq!(error.operation_index(), None);
    assert_eq!(error.limit(), Some((limit.id(), limit.maximum())));
}
fn property_error(inputs: &[SuppliedInput<'_>], index: usize, expected: SchemaError) {
    let error = preflight_supplied_inputs(inputs).unwrap_err();
    assert_eq!(
        error,
        BatchInputError::Property {
            operation_index: index,
            error: expected
        }
    );
    assert_eq!(error.class(), expected.class());
    assert_eq!(error.reason(), expected.reason());
    assert_eq!(error.profile(), "core-validation-v1");
    assert_eq!(error.operation_index(), Some(index));
    assert_eq!(
        error.limit(),
        expected.limit().map(|(limit, max)| (limit.id(), max))
    );
}

#[test]
fn whole_operation_count_is_inclusive_before_any_payload_inspection() {
    let limit = BatchInputLimit::Operations;
    assert_eq!(limit.id(), "batch-operations");
    assert_eq!(limit.maximum(), 1024);
    measure(&[], 0, 0);
    measure(&vec![SuppliedInput::None; 1024], 1024, 0);
    batch_limit(&vec![SuppliedInput::None; 1025], limit);

    // Malformed first property does not supersede the whole count guard.
    let duplicate = vec![set("level", PropertyValue::Integer(1)), unset("level")];
    let mut too_many = vec![SuppliedInput::None; 1025];
    too_many[0] = SuppliedInput::Properties(&duplicate);
    batch_limit(&too_many, limit);
}

#[test]
fn repeated_supplied_text_counts_every_operand_and_utf8_byte() {
    let limit = BatchInputLimit::PayloadBytes;
    assert_eq!(limit.id(), "batch-payload-bytes");
    assert_eq!(limit.maximum(), 8_388_608);
    let repeated = "é".repeat(524_288);
    assert_eq!(repeated.len(), 1_048_576);
    let mut inputs = vec![SuppliedInput::Text(&repeated); 8];
    measure(&inputs, 8, 8_388_608);
    // Repeated source is borrowed, not deduplicated or netted.
    inputs.push(SuppliedInput::Text("x"));
    batch_limit(&inputs, limit);
    measure(
        &[SuppliedInput::Text("e\u{301}"), SuppliedInput::Text("🙂")],
        2,
        7,
    );
}

#[test]
fn complete_insert_charges_known_property_record_even_when_empty() {
    let g = Block::group(BlockId::new("G").unwrap(), vec![]);
    let p = Block::paragraph(BlockId::new("P").unwrap(), "é".into());
    let h = Block::heading(
        BlockId::new("H").unwrap(),
        HeadingLevel::new(4).unwrap(),
        "note".into(),
    );
    measure(
        &[
            SuppliedInput::Insert(&g),
            SuppliedInput::Insert(&p),
            SuppliedInput::Insert(&h),
        ],
        3,
        1 + (1 + 2) + (16 + 4),
    );
    let large = Block::paragraph(BlockId::new("L").unwrap(), "x".repeat(1_048_576));
    // 8MiB supplied text alone would fit, but all eight empty property
    // records still cost a byte. The batch payload guard is not net state.
    batch_limit(
        &[SuppliedInput::Insert(&large); 8],
        BatchInputLimit::PayloadBytes,
    );
}

#[test]
fn supplied_patch_charges_explicit_keys_values_and_record_overhead() {
    let empty = vec![];
    let level = vec![set("level", PropertyValue::Integer(2))];
    let null = vec![set("level", PropertyValue::Null)];
    let removal = vec![unset("level")];
    let structured = vec![set(
        "x",
        PropertyValue::Array(vec![
            PropertyValue::Null,
            PropertyValue::Record(vec![("é".into(), PropertyValue::Boolean(true))]),
        ]),
    )];
    // This validates the decoded *supplied input*, not field permissions:
    // current live schema rejects null, required unset and custom field x.
    measure(&[SuppliedInput::Properties(&empty)], 1, 1);
    measure(&[SuppliedInput::Properties(&level)], 1, 16);
    measure(&[SuppliedInput::Properties(&null)], 1, 8);
    measure(&[SuppliedInput::Properties(&removal)], 1, 7);
    // 1 record + 2 key + 1 array + 1 null + 1 nested record + 3 key + 1 bool
    measure(&[SuppliedInput::Properties(&structured)], 1, 10);
    measure(
        &[
            SuppliedInput::Properties(&level),
            SuppliedInput::Properties(&level),
        ],
        2,
        32,
    );
}

#[test]
fn whole_batch_payload_budget_is_distinct_from_projected_block_property_limit() {
    // This wrong-kind candidate is below the batch cap but above the
    // per-block property quota. Preflight measures it; the local staged
    // schema separately refuses it at the actual operation.
    let too_large_for_block = vec![set("level", PropertyValue::Text("x".repeat(65_536)))];
    measure(
        &[SuppliedInput::Properties(&too_large_for_block)],
        1,
        65_544,
    );

    let at_cap = vec![set("level", PropertyValue::Text("x".repeat(8_388_600)))];
    measure(&[SuppliedInput::Properties(&at_cap)], 1, 8_388_608);
    batch_limit(
        &[SuppliedInput::Properties(&at_cap), SuppliedInput::Text("x")],
        BatchInputLimit::PayloadBytes,
    );
    let too_large_key = vec![unset(&"x".repeat(8_388_608))];
    batch_limit(
        &[SuppliedInput::Properties(&too_large_key)],
        BatchInputLimit::PayloadBytes,
    );
}

#[test]
fn shape_duplicate_depth_and_numeric_refusals_report_exact_operation_index() {
    let duplicate = vec![set("level", PropertyValue::Integer(2)), unset("level")];
    property_error(
        &[
            SuppliedInput::Text("ok"),
            SuppliedInput::Properties(&duplicate),
        ],
        1,
        SchemaError::DuplicatePropertyKey,
    );
    let nested_duplicate = vec![set(
        "x",
        PropertyValue::Record(vec![
            ("same".into(), PropertyValue::Null),
            ("same".into(), PropertyValue::Null),
        ]),
    )];
    property_error(
        &[
            SuppliedInput::None,
            SuppliedInput::Text("y"),
            SuppliedInput::Properties(&nested_duplicate),
        ],
        2,
        SchemaError::DuplicatePropertyKey,
    );
    let nested = |depth| {
        (0..depth).fold(PropertyValue::Null, |value, _| {
            PropertyValue::Array(vec![value])
        })
    };
    let at_depth = vec![set("x", nested(31))];
    measure(&[SuppliedInput::Properties(&at_depth)], 1, 35);
    let excessive_depth = vec![set("x", nested(32))];
    property_error(
        &[
            SuppliedInput::Properties(&at_depth),
            SuppliedInput::Properties(&excessive_depth),
        ],
        1,
        SchemaError::LimitExceeded(PropertyLimit::PropertyDepth),
    );
    let bad_number = vec![set("level", PropertyValue::Integer(i64::MAX))];
    property_error(
        &[SuppliedInput::None, SuppliedInput::Properties(&bad_number)],
        1,
        SchemaError::InvalidFieldShape,
    );
}

#[test]
fn known_batch_payload_breach_stops_before_later_malformed_operand() {
    let max = "x".repeat(1_048_576);
    let malformed = vec![set("level", PropertyValue::Integer(1)), unset("level")];
    let mut inputs = vec![SuppliedInput::Text(&max); 8];
    inputs.push(SuppliedInput::Text("x"));
    inputs.push(SuppliedInput::Properties(&malformed));
    batch_limit(&inputs, BatchInputLimit::PayloadBytes);
}

#[test]
fn independent_mixed_operation_payload_and_exact_mixed_limit_contrast() {
    // QA's independently authored nine-op accounting witness:
    // replace, insert, mark, split, move, join, properties, delete, unmark.
    let inserted = Block::paragraph(BlockId::new("P4").unwrap(), "X".into());
    let level = vec![set("level", PropertyValue::Integer(4))];
    measure(
        &[
            SuppliedInput::Text("lunar"),
            SuppliedInput::Insert(&inserted),
            SuppliedInput::None,
            SuppliedInput::None,
            SuppliedInput::None,
            SuppliedInput::None,
            SuppliedInput::Properties(&level),
            SuppliedInput::None,
            SuppliedInput::None,
        ],
        9,
        23,
    );

    // Seven 1MiB operands, an insertion whose empty property record
    // charges one, and a 16-byte heading level patch exactly fill 8MiB.
    let million = "x".repeat(1_048_576);
    let at_max = Block::paragraph(BlockId::new("N").unwrap(), "y".repeat(1_048_559));
    let over_max = Block::paragraph(BlockId::new("N").unwrap(), "y".repeat(1_048_560));
    let mut inputs = vec![SuppliedInput::Text(&million); 7];
    inputs.push(SuppliedInput::Insert(&at_max));
    inputs.push(SuppliedInput::Properties(&level));
    measure(&inputs, 9, 8_388_608);
    inputs[7] = SuppliedInput::Insert(&over_max);
    batch_limit(&inputs, BatchInputLimit::PayloadBytes);
}
