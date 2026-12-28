use Mark::{Bold, Emphasis};
use solace_core::{
    rich_text::{Mark, MarkSpan, RichText},
    text_edits::{TextEditError, replace_rich_text},
    text_offsets::OffsetError,
};

fn rich(text: &str, spans: &[(usize, usize, Mark)]) -> RichText {
    RichText::try_new(
        text.to_owned(),
        spans
            .iter()
            .map(|&(a, b, m)| MarkSpan::new(a, b, m))
            .collect(),
    )
    .expect("valid original text")
}

fn runs(text: &RichText) -> Vec<(usize, usize, Vec<Mark>)> {
    text.runs()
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

const MIXED: &str = "Ae\u{301}👩‍💻אבZ";

#[test]
fn mixed_unicode_replace_shrinks_then_extends_exact_overlapping_marks() {
    let original = rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)]);
    assert_eq!(original.text().len(), 20);
    let shrunk = replace_rich_text(&original, 4, 15, "🦀").unwrap();
    assert_eq!(shrunk.text(), "Ae\u{301}🦀אבZ");
    assert_eq!(shrunk.text().len(), 13);
    assert_eq!(
        runs(&shrunk),
        vec![
            (1, 4, vec![Bold]),
            (4, 10, vec![Bold, Emphasis]),
            (10, 12, vec![Emphasis]),
        ]
    );
    let extended = replace_rich_text(&shrunk, 4, 8, "👩‍💻!").unwrap();
    assert_eq!(extended.text(), "Ae\u{301}👩‍💻!אבZ");
    assert_eq!(extended.text().len(), 21);
    assert_eq!(
        runs(&extended),
        vec![
            (1, 4, vec![Bold]),
            (4, 18, vec![Bold, Emphasis]),
            (18, 20, vec![Emphasis]),
        ]
    );
    assert_eq!(original, rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)]));
}

#[test]
fn replacement_inherits_only_continuous_marks_across_unequal_runs() {
    let original = rich("abcde", &[(0, 4, Bold), (2, 5, Emphasis)]);
    let edited = replace_rich_text(&original, 1, 3, "XY").unwrap();
    assert_eq!(edited.text(), "aXYde");
    assert_eq!(
        runs(&edited),
        vec![
            (0, 3, vec![Bold]),
            (3, 4, vec![Bold, Emphasis]),
            (4, 5, vec![Emphasis]),
        ]
    );
    let across_gap = replace_rich_text(&original, 0, 5, "new").unwrap();
    assert_eq!(across_gap.text(), "new");
    assert!(across_gap.runs().is_empty());
}

#[test]
fn insert_in_strict_interior_only_not_edges_or_mark_boundary() {
    let original = rich("abcde", &[(1, 4, Bold), (2, 5, Emphasis)]);
    let inside = replace_rich_text(&original, 2, 2, "!").unwrap();
    assert_eq!(inside.text(), "ab!cde");
    assert_eq!(
        runs(&inside),
        vec![
            (1, 3, vec![Bold]),
            (3, 5, vec![Bold, Emphasis]),
            (5, 6, vec![Emphasis]),
        ]
    );
    let edge = replace_rich_text(&original, 1, 1, "!").unwrap();
    assert_eq!(
        runs(&edge),
        vec![
            (2, 3, vec![Bold]),
            (3, 5, vec![Bold, Emphasis]),
            (5, 6, vec![Emphasis]),
        ]
    );
    let at_end = replace_rich_text(&original, 5, 5, "!").unwrap();
    assert_eq!(runs(&at_end), runs(&original));
    let at_start = replace_rich_text(&original, 0, 0, "!").unwrap();
    assert_eq!(
        runs(&at_start),
        vec![
            (2, 3, vec![Bold]),
            (3, 5, vec![Bold, Emphasis]),
            (5, 6, vec![Emphasis]),
        ]
    );
}

#[test]
fn deletion_coalesces_survivors_and_whole_deletion_is_empty() {
    let original = rich("abcdef", &[(0, 2, Bold), (4, 6, Bold), (1, 5, Emphasis)]);
    let deleted = replace_rich_text(&original, 2, 4, "").unwrap();
    assert_eq!(deleted.text(), "abef");
    assert_eq!(
        runs(&deleted),
        vec![
            (0, 1, vec![Bold]),
            (1, 3, vec![Bold, Emphasis]),
            (3, 4, vec![Bold]),
        ]
    );
    let whole = replace_rich_text(&original, 0, 6, "").unwrap();
    assert_eq!(whole.text(), "");
    assert!(whole.runs().is_empty());
    assert_eq!(
        replace_rich_text(&whole, 0, 0, "N").unwrap(),
        rich("N", &[])
    );
}

#[test]
fn equal_scalar_replacement_and_empty_insertion_preserve_exact_runs() {
    let original = rich("abcde", &[(0, 3, Bold), (2, 5, Emphasis)]);
    assert_eq!(replace_rich_text(&original, 1, 4, "bcd").unwrap(), original);
    assert_eq!(replace_rich_text(&original, 3, 3, "").unwrap(), original);
}

#[test]
fn combining_insertion_resegments_only_the_joined_cluster() {
    let original = rich("aZ", &[(0, 1, Bold), (1, 2, Emphasis)]);
    let edited = replace_rich_text(&original, 1, 1, "\u{301}").unwrap();
    assert_eq!(edited.text(), "a\u{301}Z");
    assert_eq!(
        runs(&edited),
        vec![(0, 3, vec![Bold]), (3, 4, vec![Emphasis])]
    );
}

#[test]
fn zwj_insertion_unions_divergent_survivor_marks_on_joined_cluster_only() {
    let original = rich("X👩💻Y", &[(1, 5, Bold), (5, 9, Emphasis)]);
    let edited = replace_rich_text(&original, 5, 5, "\u{200d}").unwrap();
    assert_eq!(edited.text(), "X👩‍💻Y");
    assert_eq!(runs(&edited), vec![(1, 12, vec![Bold, Emphasis])]);
}

#[test]
fn crlf_join_preserves_different_neighboring_marks_without_bleed() {
    let original = rich(
        "X\rQ\nY",
        &[
            (0, 1, Emphasis),
            (1, 2, Bold),
            (3, 4, Emphasis),
            (4, 5, Bold),
        ],
    );
    let edited = replace_rich_text(&original, 2, 3, "").unwrap();
    assert_eq!(edited.text(), "X\r\nY");
    assert_eq!(
        runs(&edited),
        vec![
            (0, 1, vec![Emphasis]),
            (1, 3, vec![Bold, Emphasis]),
            (3, 4, vec![Bold]),
        ]
    );
}

#[test]
fn invalid_ranges_distinguish_reversed_outside_scalar_grapheme_and_overflow() {
    let original = rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)]);
    let before = original.clone();
    for (start, end, err) in [
        (15, 4, TextEditError::ReversedRange),
        (-1, 4, TextEditError::Offset(OffsetError::OffsetOutsideText)),
        (0, 21, TextEditError::Offset(OffsetError::OffsetOutsideText)),
        (0, 3, TextEditError::Offset(OffsetError::NotScalarBoundary)),
        (
            0,
            2,
            TextEditError::Offset(OffsetError::NotGraphemeBoundary),
        ),
        (
            0,
            8,
            TextEditError::Offset(OffsetError::NotGraphemeBoundary),
        ),
        (
            0,
            i64::MAX,
            TextEditError::Offset(OffsetError::OffsetOverflow),
        ),
        (
            8,
            8,
            TextEditError::Offset(OffsetError::NotGraphemeBoundary),
        ),
    ] {
        assert_eq!(replace_rich_text(&original, start, end, ""), Err(err));
        assert_eq!(original, before);
    }
}

#[test]
fn block_result_limit_is_utf8_exact_inclusive_and_range_checked_first() {
    const LIMIT: usize = 1_048_576;
    let original = rich("é", &[(0, 2, Bold)]);
    let insertion = "x".repeat(LIMIT - 2);
    let max = replace_rich_text(&original, 2, 2, &insertion).unwrap();
    assert_eq!(max.text().len(), LIMIT);
    assert!(max.text().starts_with("é"));
    assert_eq!(runs(&max), vec![(0, 2, vec![Bold])]);
    let over = "x".repeat(LIMIT - 1);
    assert_eq!(
        replace_rich_text(&original, 2, 2, &over),
        Err(TextEditError::BlockTextBytesExceeded)
    );
    assert_eq!(
        replace_rich_text(&original, 0, 1, &over),
        Err(TextEditError::Offset(OffsetError::NotScalarBoundary))
    );
    assert_eq!(original, rich("é", &[(0, 2, Bold)]));
}

#[test]
fn staged_heading_preserves_identity_properties_and_adjacent_snapshot() {
    use solace_core::{
        Revision,
        model::{Block, BlockId, BlockProperties, BlockType, Document, DocumentId, HeadingLevel},
    };
    let id = |s| BlockId::new(s).unwrap();
    let revision = Revision::initial();
    let heading = Block::heading_with_marks(
        id("H1"),
        HeadingLevel::new(2).unwrap(),
        rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)]),
    );
    let adjacent = Block::paragraph_with_marks(id("P2"), rich("keep", &[(0, 4, Bold)]));
    let document = Document::try_new(
        DocumentId::new("fixture").unwrap(),
        revision,
        vec![id("H1"), id("P2")],
        vec![heading, adjacent],
    )
    .unwrap();
    let before = document.snapshot();
    let head = &before.blocks()[0];
    let next = head.with_replaced_text(4, 15, "🦀").unwrap();
    assert_eq!(next.id(), head.id());
    assert_eq!(next.block_type(), BlockType::Heading);
    assert_eq!(
        next.properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        },
    );
    assert_eq!(next.child_ids(), head.child_ids());
    assert_eq!(next.text(), Some("Ae\u{301}🦀אבZ"));
    assert_eq!(
        runs(next.rich_text().unwrap()),
        vec![
            (1, 4, vec![Bold]),
            (4, 10, vec![Bold, Emphasis]),
            (10, 12, vec![Emphasis])
        ]
    );
    assert_eq!(head.text(), Some(MIXED));
    assert_eq!(
        before.blocks()[1].rich_text(),
        Some(&rich("keep", &[(0, 4, Bold)]))
    );

    // Document assembly is still a caller-owned staging step. This primitive
    // neither mutates the admitted snapshot nor publishes a revision.
    let staged = Document::try_new(
        before.document_id().clone(),
        revision,
        before.root_child_ids().to_vec(),
        vec![next, before.blocks()[1].clone()],
    )
    .unwrap()
    .snapshot();
    assert_eq!(staged.blocks()[0].id(), head.id());
    assert_eq!(
        staged.blocks()[1].rich_text(),
        before.blocks()[1].rich_text()
    );
    assert_eq!(staged.root_child_ids(), before.root_child_ids());
    assert_eq!(staged.revision(), revision);
    assert!(std::sync::Arc::ptr_eq(&before, &document.snapshot()));
}

#[test]
fn invalid_or_oversize_block_splice_has_no_effect_on_target_marks_or_neighbor() {
    use solace_core::{
        Revision,
        model::{Block, BlockId, Document, DocumentId},
    };
    let id = |s| BlockId::new(s).unwrap();
    let block =
        Block::paragraph_with_marks(id("P1"), rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)]));
    let adjacent = Block::paragraph_with_marks(id("P2"), rich("keep", &[(0, 4, Bold)]));
    let document = Document::try_new(
        DocumentId::new("fixture").unwrap(),
        Revision::initial(),
        vec![id("P1"), id("P2")],
        vec![block, adjacent],
    )
    .unwrap();
    let before = document.snapshot();
    let target = &before.blocks()[0];
    assert_eq!(
        target.with_replaced_text(4, 21, "x").err(),
        Some(TextEditError::Offset(OffsetError::OffsetOutsideText))
    );
    assert_eq!(
        target
            .with_replaced_text(4, 15, &"x".repeat(1_048_576))
            .err(),
        Some(TextEditError::BlockTextBytesExceeded)
    );
    let after = document.snapshot();
    assert!(std::sync::Arc::ptr_eq(&before, &after));
    assert_eq!(
        after.blocks()[0].rich_text(),
        Some(&rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)]))
    );
    assert_eq!(
        after.blocks()[1].rich_text(),
        Some(&rich("keep", &[(0, 4, Bold)]))
    );
    assert_eq!(after.revision(), Revision::initial());
}

#[test]
fn group_target_refuses_and_unadmitted_oversize_plain_source_refuses() {
    use solace_core::model::{Block, BlockId};
    let id = |s| BlockId::new(s).unwrap();
    let group = Block::group(id("G1"), vec![id("P1")]);
    assert_eq!(
        group.with_replaced_text(0, 0, "x").err(),
        Some(TextEditError::NonTextTarget)
    );
    assert_eq!(group.child_ids(), &[id("P1")]);
    // CORE-006 plain construction may represent a candidate before document
    // admission. Cannot use this operation to admit an invalid source.
    let over = Block::paragraph(id("P1"), "x".repeat(1_048_577));
    assert_eq!(
        over.with_replaced_text(0, 1, "").err(),
        Some(TextEditError::BlockTextBytesExceeded)
    );
    assert_eq!(over.text().unwrap().len(), 1_048_577);
}

#[test]
fn regional_indicator_regrouping_unions_only_actual_resulting_clusters() {
    // Originally AB and CD are independent two-indicator clusters. Prepend E:
    // EA now joins the unmarked insert with bold A; BC joins two divergent
    // surviving marks; D retains its emphasis mark as the final singleton.
    let original = rich("🇦🇧🇨🇩", &[(0, 8, Bold), (8, 16, Emphasis)]);
    let edited = replace_rich_text(&original, 0, 0, "🇪").unwrap();
    assert_eq!(edited.text(), "🇪🇦🇧🇨🇩");
    assert_eq!(
        runs(&edited),
        vec![
            (0, 8, vec![Bold]),
            (8, 16, vec![Bold, Emphasis]),
            (16, 20, vec![Emphasis]),
        ]
    );
}

#[test]
fn exhaustive_ascii_mark_projection_matches_independent_per_position_oracle() {
    // Independently model 256 possible mark assignments across four old
    // scalar positions, all 15 ordered half-open ranges and three inserted
    // lengths. Compare pointwise bits to actual canonical output; the oracle
    // never calls the production inheritance or span-projection functions.
    let source = "abcd";
    for assignment in 0..256u16 {
        let old_bits: Vec<u16> = (0..4).map(|i| (assignment >> (i * 2)) & 3).collect();
        let mut old_spans = Vec::new();
        for (i, &bits) in old_bits.iter().enumerate() {
            for (bit, mark) in [(1, Bold), (2, Emphasis)] {
                if bits & bit != 0 {
                    old_spans.push((i, i + 1, mark));
                }
            }
        }
        let old = rich(source, &old_spans);
        for start in 0..=4 {
            for end in start..=4 {
                for inserted in ["", "Q", "XY"] {
                    let inheritance = if start == end {
                        if start > 0 && start < 4 {
                            old_bits[start - 1] & old_bits[start]
                        } else {
                            0
                        }
                    } else {
                        old_bits[start..end].iter().copied().fold(3, |a, b| a & b)
                    };
                    let expected: Vec<_> = old_bits[..start]
                        .iter()
                        .copied()
                        .chain(std::iter::repeat_n(inheritance, inserted.len()))
                        .chain(old_bits[end..].iter().copied())
                        .collect();
                    let candidate =
                        replace_rich_text(&old, start as i64, end as i64, inserted).unwrap();
                    let wanted = [&source[..start], inserted, &source[end..]].concat();
                    assert_eq!(candidate.text(), wanted);
                    let mut actual = vec![0u16; wanted.len()];
                    for run in candidate.runs() {
                        let bits = u16::from(run.marks().contains(Bold))
                            | (u16::from(run.marks().contains(Emphasis)) << 1);
                        assert!(bits > 0);
                        for cell in &mut actual[run.start_byte()..run.end_byte()] {
                            assert_eq!(*cell, 0);
                            *cell = bits;
                        }
                    }
                    assert_eq!(
                        actual, expected,
                        "assignment={assignment}, range={start}..{end}, inserted={inserted}"
                    );
                }
            }
        }
    }
}
