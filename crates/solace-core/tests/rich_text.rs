use Mark::{Bold, Emphasis};
use solace_core::rich_text::{Mark, MarkSpan, RichText, RichTextError};

fn span(start: usize, end: usize, mark: Mark) -> MarkSpan {
    MarkSpan::new(start, end, mark)
}

fn runs(text: &RichText) -> Vec<(usize, usize, Vec<Mark>)> {
    text.runs()
        .iter()
        .map(|r| (r.start_byte(), r.end_byte(), r.marks().iter().collect()))
        .collect()
}

fn rich(text: &str, spans: Vec<MarkSpan>) -> RichText {
    RichText::try_new(text.to_owned(), spans).expect("valid fixture text and marks")
}

#[test]
fn normalizes_core001_formatted_solar_wind_reference() {
    let spans = vec![
        span(6, 10, Bold),
        span(0, 10, Emphasis),
        span(6, 8, Bold),
        span(8, 10, Bold),
        span(6, 10, Bold),
    ];
    let expected = vec![(0, 6, vec![Emphasis]), (6, 10, vec![Bold, Emphasis])];
    for n in 0..spans.len() {
        let mut order = spans.clone();
        order.rotate_left(n);
        for order in [order.clone(), order.into_iter().rev().collect()] {
            let t = rich("solar wind", order);
            assert_eq!(t.text(), "solar wind");
            assert_eq!(runs(&t), expected);
        }
    }
}

#[test]
fn overlaps_union_nested_and_adjacent_marks_without_losing_semantics() {
    let t = rich(
        "abcdefghij",
        vec![
            span(5, 9, Emphasis),
            span(2, 6, Bold),
            span(6, 8, Bold),
            span(0, 4, Bold),
            span(3, 5, Emphasis),
            span(3, 4, Bold),
        ],
    );
    assert_eq!(
        runs(&t),
        vec![
            (0, 3, vec![Bold]),
            (3, 8, vec![Bold, Emphasis]),
            (8, 9, vec![Emphasis])
        ]
    );
    assert_eq!(t.text(), "abcdefghij");
    assert_eq!(
        [Bold.discriminator(), Emphasis.discriminator()],
        ["bold", "emphasis"]
    );
}

#[test]
fn equal_mark_sets_are_coalesced_only_when_adjacent() {
    let t = rich(
        "abcdef",
        vec![
            span(0, 1, Bold),
            span(1, 2, Bold),
            span(3, 4, Bold),
            span(4, 5, Bold),
        ],
    );
    assert_eq!(runs(&t), vec![(0, 2, vec![Bold]), (3, 5, vec![Bold])]);
    assert!(t.runs()[0].marks().contains(Bold));
    assert!(!t.runs()[0].marks().contains(Emphasis));
}

#[test]
fn duplicate_marks_do_not_multiply_or_change_runs() {
    let t = rich("one", vec![span(0, 3, Bold); 4096]);
    assert_eq!(runs(&t), vec![(0, 3, vec![Bold])]);
    assert_eq!(t, rich("one", vec![span(0, 3, Bold)]));
}

#[test]
fn ascii_two_span_permutations_match_independent_position_oracle() {
    // ASCII makes each byte a grapheme in this fixture. Enumerate every pair
    // of positive ranges for two independent known marks, including ties.
    let mut inputs = Vec::new();
    for a in 0..5 {
        for b in a + 1..=5 {
            for m in [Bold, Emphasis] {
                inputs.push(span(a, b, m));
            }
        }
    }
    for a in &inputs {
        for b in &inputs {
            let t = rich("abcde", vec![*a, *b]);
            assert_eq!(t, rich("abcde", vec![*b, *a]));
            let oracle: Vec<Vec<Mark>> = (0..5)
                .map(|p| {
                    [Bold, Emphasis]
                        .into_iter()
                        .filter(|m| {
                            [a, b]
                                .iter()
                                .any(|s| s.mark() == *m && s.start_byte() <= p && p < s.end_byte())
                        })
                        .collect()
                })
                .collect();
            let mut actual = vec![Vec::new(); 5];
            for (start, end, marks) in runs(&t) {
                for item in &mut actual[start..end] {
                    assert!(item.is_empty());
                    *item = marks.clone();
                }
            }
            assert_eq!(actual, oracle);
            for pair in t.runs().windows(2) {
                assert!(pair[0].end_byte() <= pair[1].start_byte());
                assert!(
                    pair[0].end_byte() != pair[1].start_byte()
                        || pair[0].marks() != pair[1].marks()
                );
            }
        }
    }
}

#[test]
fn rejects_empty_reversed_outside_and_unrepresentably_large_input_intervals() {
    for (a, b, error) in [
        (2, 2, RichTextError::InvalidInterval),
        (3, 1, RichTextError::InvalidInterval),
        (0, 5, RichTextError::OffsetOutsideText),
        (0, usize::MAX, RichTextError::OffsetOutsideText),
    ] {
        assert_eq!(
            RichText::try_new("test".into(), vec![span(0, 1, Emphasis), span(a, b, Bold)]),
            Err(error)
        );
    }
    assert_eq!(
        RichText::try_new("".into(), vec![span(0, 0, Bold)]),
        Err(RichTextError::InvalidInterval)
    );
    assert_eq!(
        RichText::try_new("".into(), vec![span(0, 1, Bold)]),
        Err(RichTextError::OffsetOutsideText)
    );
}

#[test]
fn preserves_exact_unicode_and_rejects_scalar_and_grapheme_interior_endpoints() {
    let text = "Ae\u{0301}👩\u{200d}💻אבZ";
    assert_eq!(text.len(), 20);
    let t = rich(
        text,
        vec![span(1, 4, Bold), span(4, 15, Emphasis), span(15, 20, Bold)],
    );
    assert_eq!(t.text().as_bytes(), text.as_bytes());
    assert_eq!(
        runs(&t),
        vec![
            (1, 4, vec![Bold]),
            (4, 15, vec![Emphasis]),
            (15, 20, vec![Bold])
        ]
    );
    for (a, b, error) in [
        (2, 4, RichTextError::NotGraphemeBoundary),
        (5, 15, RichTextError::NotScalarBoundary),
        (8, 15, RichTextError::NotGraphemeBoundary),
        (4, 11, RichTextError::NotGraphemeBoundary),
        (17, 18, RichTextError::NotScalarBoundary),
    ] {
        assert_eq!(
            RichText::try_new(text.into(), vec![span(a, b, Bold)]),
            Err(error)
        );
    }
    assert_eq!(unicode_segmentation::UNICODE_VERSION, (17, 0, 0));
}

#[test]
fn extended_clusters_include_crlf_flags_and_joined_family() {
    for text in ["\r\n", "🇮🇳", "👨‍👩‍👧‍👦", "क्\u{0937}"] {
        let first = text.chars().next().unwrap().len_utf8();
        let t = rich(text, vec![span(0, text.len(), Emphasis)]);
        assert_eq!(runs(&t), vec![(0, text.len(), vec![Emphasis])]);
        assert!(first < text.len());
        assert_eq!(
            RichText::try_new(text.into(), vec![span(0, first, Bold)]),
            Err(RichTextError::NotGraphemeBoundary)
        );
    }
}

#[test]
fn empty_and_unformatted_text_have_no_mark_runs() {
    for text in ["", "unchanged", "e\u{0301}"] {
        let t = rich(text, vec![]);
        assert_eq!(t.text(), text);
        assert!(t.runs().is_empty());
    }
}

#[test]
fn exact_block_text_byte_limit_is_inclusive_without_normalizing() {
    let text = "é".repeat(524_288);
    assert_eq!(text.len(), 1_048_576);
    let t = RichText::try_new(text, vec![span(0, 1_048_576, Bold)]).unwrap();
    assert_eq!(runs(&t), vec![(0, 1_048_576, vec![Bold])]);
    let mut oversized = "é".repeat(524_288);
    oversized.push('x');
    assert_eq!(
        RichText::try_new(oversized, vec![]),
        Err(RichTextError::BlockTextBytesExceeded)
    );
}
