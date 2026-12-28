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
