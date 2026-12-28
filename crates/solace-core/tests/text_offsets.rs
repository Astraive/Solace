use OffsetUnit::{GraphemeOrdinal, Utf8Byte, Utf16CodeUnit};
use solace_core::{
    rich_text::{Mark, MarkSpan, RichText},
    text_offsets::{
        Affinity, Boundary, LogicalDirection, OffsetError, OffsetUnit, TextOffset, TextOffsets,
    },
};

const UNITS: [OffsetUnit; 3] = [Utf8Byte, Utf16CodeUnit, GraphemeOrdinal];
fn input(unit: OffsetUnit, value: i64) -> TextOffset {
    TextOffset::new(unit, value)
}
fn triple(boundary: Boundary) -> [u32; 3] {
    [
        boundary.utf8_byte(),
        boundary.utf16_code_unit(),
        boundary.grapheme_ordinal(),
    ]
}
fn check_roundtrip(table: &TextOffsets<'_>, values: [u32; 3]) {
    for (unit, value) in UNITS.into_iter().zip(values) {
        let raw = input(unit, i64::from(value));
        let boundary = table.resolve(raw).unwrap();
        assert_eq!(triple(boundary), values);
        for (out, expected) in UNITS.into_iter().zip(values) {
            assert_eq!(table.convert(raw, out).unwrap(), expected);
            assert_eq!(boundary.in_unit(out), expected);
        }
    }
}

#[test]
fn core002_mixed_unicode_fixture_roundtrips_every_named_boundary() {
    let text = "Ae\u{0301}👩\u{200d}💻אבZ";
    let table = TextOffsets::try_new(text).unwrap();
    let triples = [
        [0, 0, 0],
        [1, 1, 1],
        [4, 3, 2],
        [15, 8, 3],
        [17, 9, 4],
        [19, 10, 5],
        [20, 11, 6],
    ];
    assert_eq!(table.text().as_bytes(), text.as_bytes());
    assert_eq!(table.boundary_count(), triples.len());
    assert_eq!(triple(table.end()), [20, 11, 6]);
    for row in triples {
        check_roundtrip(&table, row);
    }
}

#[test]
fn empty_text_has_only_zero_and_ascii_is_exact() {
    let empty = TextOffsets::try_new("").unwrap();
    assert_eq!(empty.boundary_count(), 1);
    check_roundtrip(&empty, [0, 0, 0]);
    for unit in UNITS {
        assert_eq!(
            empty.resolve(input(unit, 1)),
            Err(OffsetError::OffsetOutsideText)
        );
    }
    let ascii = TextOffsets::try_new("abc").unwrap();
    assert_eq!(ascii.boundary_count(), 4);
    for i in 0..=3 {
        check_roundtrip(&ascii, [i, i, i]);
    }
}

#[test]
fn complex_extended_clusters_are_one_logical_boundary_interval() {
    // Exact byte/unit counts, not number of scalars, for one Unicode-17 EGC.
    for (text, bytes, units) in [
        ("e\u{0301}", 3, 2),
        ("👨‍👩‍👧‍👦", 25, 11),
        ("🇮🇳", 8, 4),
        ("\r\n", 2, 2),
        ("क्\u{0937}", 9, 3),
    ] {
        let table = TextOffsets::try_new(text).unwrap();
        assert_eq!(table.boundary_count(), 2);
        check_roundtrip(&table, [0, 0, 0]);
        check_roundtrip(&table, [bytes, units, 1]);
        for byte in 1..bytes {
            let reason = if text.is_char_boundary(byte as usize) {
                OffsetError::NotGraphemeBoundary
            } else {
                OffsetError::NotScalarBoundary
            };
            assert_eq!(table.resolve(input(Utf8Byte, i64::from(byte))), Err(reason));
        }
        let mut scalar_units = vec![0u32];
        for ch in text.chars() {
            scalar_units.push(
                scalar_units
                    .last()
                    .unwrap()
                    .checked_add(ch.len_utf16() as u32)
                    .unwrap(),
            );
        }
        for unit in 1..units {
            let reason = if scalar_units.contains(&unit) {
                OffsetError::NotGraphemeBoundary
            } else {
                OffsetError::NotScalarBoundary
            };
            assert_eq!(
                table.resolve(input(Utf16CodeUnit, i64::from(unit))),
                Err(reason)
            );
        }
    }
    assert_eq!(unicode_segmentation::UNICODE_VERSION, (17, 0, 0));
}

#[test]
fn invalid_scalar_and_grapheme_offsets_refuse_without_rounding() {
    let text = "Ae\u{0301}👩\u{200d}💻אבZ";
    let table = TextOffsets::try_new(text).unwrap();
    for (unit, value, error) in [
        (Utf8Byte, 5, OffsetError::NotScalarBoundary),
        (Utf16CodeUnit, 4, OffsetError::NotScalarBoundary),
        (Utf8Byte, 2, OffsetError::NotGraphemeBoundary),
        (Utf16CodeUnit, 5, OffsetError::NotGraphemeBoundary),
        (Utf8Byte, 21, OffsetError::OffsetOutsideText),
        (Utf16CodeUnit, 12, OffsetError::OffsetOutsideText),
        (GraphemeOrdinal, 7, OffsetError::OffsetOutsideText),
    ] {
        assert_eq!(table.resolve(input(unit, value)), Err(error));
        for target in UNITS {
            assert_eq!(table.convert(input(unit, value), target), Err(error));
        }
    }
    check_roundtrip(&table, [4, 3, 2]);
    assert_eq!(table.text(), text);
}

#[test]
fn negative_and_platform_independently_overflowing_values_are_refused() {
    let table = TextOffsets::try_new("abc").unwrap();
    for unit in UNITS {
        for value in [-1, i64::MIN] {
            assert_eq!(
                table.resolve(input(unit, value)),
                Err(OffsetError::OffsetOutsideText)
            );
        }
        assert_eq!(
            table.resolve(input(unit, i64::from(u32::MAX))),
            Err(OffsetError::OffsetOutsideText)
        );
        for value in [i64::from(u32::MAX) + 1, i64::MAX] {
            assert_eq!(
                table.resolve(input(unit, value)),
                Err(OffsetError::OffsetOverflow)
            );
        }
    }
}

#[test]
fn same_block_logical_direction_keeps_original_roles_and_affinities() {
    let table = TextOffsets::try_new("Ae\u{0301}👩\u{200d}💻אבZ").unwrap();
    let backward = table
        .resolve_range(
            input(Utf16CodeUnit, 10),
            Affinity::After,
            input(GraphemeOrdinal, 2),
            Affinity::Before,
        )
        .unwrap();
    assert_eq!(backward.direction(), LogicalDirection::Backward);
    assert_eq!((backward.start_byte(), backward.end_byte()), (4, 19));
    assert_eq!(triple(backward.anchor().boundary()), [19, 10, 5]);
    assert_eq!(backward.anchor().affinity(), Affinity::After);
    assert_eq!(triple(backward.focus().boundary()), [4, 3, 2]);
    assert_eq!(backward.focus().affinity(), Affinity::Before);
    let forward = table
        .resolve_range(
            input(Utf8Byte, 4),
            Affinity::Before,
            input(Utf8Byte, 19),
            Affinity::After,
        )
        .unwrap();
    assert_eq!(forward.direction(), LogicalDirection::Forward);
    assert_eq!((forward.start_byte(), forward.end_byte()), (4, 19));
    assert_eq!(forward.anchor(), backward.focus());
    assert_eq!(forward.focus(), backward.anchor());
}

#[test]
fn collapsed_nonvisual_affinity_must_agree_and_invalid_endpoint_never_snaps() {
    let table = TextOffsets::try_new("e\u{0301}x").unwrap();
    for affinity in [Affinity::Before, Affinity::After] {
        let caret = table
            .resolve_range(
                input(Utf8Byte, 3),
                affinity,
                input(Utf16CodeUnit, 2),
                affinity,
            )
            .unwrap();
        assert_eq!(caret.direction(), LogicalDirection::Collapsed);
        assert_eq!((caret.start_byte(), caret.end_byte()), (3, 3));
        assert_eq!(caret.anchor(), caret.focus());
        assert_eq!(
            table.resolve_range(
                input(Utf8Byte, 1),
                affinity,
                input(Utf16CodeUnit, 2),
                affinity
            ),
            Err(OffsetError::NotGraphemeBoundary)
        );
    }
    assert_eq!(
        table.resolve_range(
            input(Utf8Byte, 3),
            Affinity::Before,
            input(GraphemeOrdinal, 1),
            Affinity::After
        ),
        Err(OffsetError::ConflictingAffinity)
    );
}

#[test]
fn decomposed_and_precomposed_are_not_normalized_or_interchangeable() {
    let nfc = TextOffsets::try_new("é").unwrap();
    let nfd = TextOffsets::try_new("e\u{0301}").unwrap();
    assert_ne!(nfc.text().as_bytes(), nfd.text().as_bytes());
    check_roundtrip(&nfc, [2, 1, 1]);
    check_roundtrip(&nfd, [3, 2, 1]);
    assert_eq!(
        nfd.resolve(input(Utf8Byte, 2)),
        Err(OffsetError::NotScalarBoundary)
    );
    assert_eq!(
        nfd.resolve(input(Utf16CodeUnit, 1)),
        Err(OffsetError::NotGraphemeBoundary)
    );
}

#[test]
fn conversion_does_not_mutate_existing_rich_text_or_marks() {
    let rich = RichText::try_new("A👩‍💻B".into(), vec![MarkSpan::new(1, 12, Mark::Bold)]).unwrap();
    let before = rich.clone();
    {
        let table = TextOffsets::try_new(rich.text()).unwrap();
        check_roundtrip(&table, [12, 6, 2]);
        assert_eq!(
            table.resolve(input(Utf8Byte, 2)),
            Err(OffsetError::NotScalarBoundary)
        );
        assert_eq!(
            table.resolve(input(Utf16CodeUnit, 3)),
            Err(OffsetError::NotGraphemeBoundary)
        );
    }
    assert_eq!(rich, before);
}

#[test]
fn existing_block_text_bound_is_exact_and_inclusive() {
    let text = "a".repeat(1_048_576);
    let table = TextOffsets::try_new(&text).unwrap();
    assert_eq!(table.boundary_count(), 1_048_577);
    check_roundtrip(&table, [1_048_576, 1_048_576, 1_048_576]);
    let too_large = "a".repeat(1_048_577);
    assert!(matches!(
        TextOffsets::try_new(&too_large),
        Err(OffsetError::BlockTextBytesExceeded)
    ));
}
