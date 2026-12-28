use Mark::{Bold, Emphasis};
use solace_core::{
    block_split::{SplitError, split_rich_text},
    rich_text::{Mark, MarkSpan, RichText},
    text_offsets::OffsetError,
};

const MIXED: &str = "Ae\u{301}👩‍💻אבZ";

fn rich(text: &str, spans: &[(usize, usize, Mark)]) -> RichText {
    RichText::try_new(
        text.into(),
        spans
            .iter()
            .map(|&(a, b, m)| MarkSpan::new(a, b, m))
            .collect(),
    )
    .unwrap()
}

fn runs(text: &RichText) -> Vec<(usize, usize, Vec<Mark>)> {
    text.runs()
        .iter()
        .map(|r| (r.start_byte(), r.end_byte(), r.marks().iter().collect()))
        .collect()
}

fn mixed() -> RichText {
    rich(MIXED, &[(1, 17, Bold), (4, 19, Emphasis)])
}

#[test]
fn split_multilingual_fixture_clips_both_overlapping_marks() {
    let original = mixed();
    let (first, second) = split_rich_text(&original, 15).unwrap();
    assert_eq!(first.text(), "Ae\u{301}👩‍💻");
    assert_eq!(second.text(), "אבZ");
    assert_eq!(first.text().len(), 15);
    assert_eq!(second.text().len(), 5);
    assert_eq!(
        runs(&first),
        vec![(1, 4, vec![Bold]), (4, 15, vec![Bold, Emphasis])]
    );
    assert_eq!(
        runs(&second),
        vec![(0, 2, vec![Bold, Emphasis]), (2, 4, vec![Emphasis])]
    );
    assert_eq!([first.text(), second.text()].concat(), MIXED);
    assert_eq!(original, mixed());
}

#[test]
fn split_at_zero_end_and_empty_source_preserves_exact_separate_values() {
    let original = mixed();
    let (a, b) = split_rich_text(&original, 0).unwrap();
    assert_eq!(a, rich("", &[]));
    assert_eq!(b, original);
    let (a, b) = split_rich_text(&original, 20).unwrap();
    assert_eq!(a, original);
    assert_eq!(b, rich("", &[]));
    let empty = rich("", &[]);
    let (a, b) = split_rich_text(&empty, 0).unwrap();
    assert_eq!(a, empty);
    assert_eq!(b, empty);
}

#[test]
fn reject_invalid_utf8_offsets_not_rounding_to_nearby_boundary() {
    let original = mixed();
    for (offset, error) in [
        (-1, OffsetError::OffsetOutsideText),
        (21, OffsetError::OffsetOutsideText),
        (3, OffsetError::NotScalarBoundary),
        (2, OffsetError::NotGraphemeBoundary),
        (8, OffsetError::NotGraphemeBoundary),
        (i64::MAX, OffsetError::OffsetOverflow),
    ] {
        assert_eq!(
            split_rich_text(&original, offset),
            Err(SplitError::Offset(error))
        );
        assert_eq!(original, mixed());
    }
}

#[test]
fn every_valid_mixed_boundary_preserves_exact_pointwise_marks_and_scalars() {
    // The independent byte coverage oracle never calls RichText's mark
    // normalization or split implementation to predict expected contents.
    let original = mixed();
    let expected = |pos: usize| ((1..17).contains(&pos), (4..19).contains(&pos));
    for split in [0usize, 1, 4, 15, 17, 19, 20] {
        let (first, second) = split_rich_text(&original, split as i64).unwrap();
        assert_eq!(first.text(), &MIXED[..split]);
        assert_eq!(second.text(), &MIXED[split..]);
        for (start, part) in [(0usize, &first), (split, &second)] {
            for pos in 0..part.text().len() {
                let marks = part
                    .runs()
                    .iter()
                    .find(|r| r.start_byte() <= pos && pos < r.end_byte())
                    .map(|r| r.marks());
                assert_eq!(
                    (
                        marks.is_some_and(|set| set.contains(Bold)),
                        marks.is_some_and(|set| set.contains(Emphasis))
                    ),
                    expected(start + pos)
                );
            }
        }
    }
}

#[test]
fn other_complex_cluster_boundaries_keep_exact_runs() {
    let source = rich(
        "X\r\n🇦🇧👩‍💻Y",
        &[(0, 3, Bold), (3, 11, Emphasis), (11, 22, Bold)],
    );
    for cut in [0, 1, 3, 11, 22, 23] {
        let (a, b) = split_rich_text(&source, cut).unwrap();
        assert_eq!([a.text(), b.text()].concat(), source.text());
        for r in a.runs().iter().chain(b.runs()) {
            assert!(r.start_byte() < r.end_byte());
        }
    }
    for invalid in [2, 7, 15, 18] {
        assert_eq!(
            split_rich_text(&source, invalid),
            Err(SplitError::Offset(OffsetError::NotGraphemeBoundary))
        );
    }
}

#[test]
fn split_maximum_byte_block_is_exact_without_recounting_text_as_insert() {
    let source = "é".repeat(524_288);
    let original = rich(&source, &[]);
    let (a, b) = split_rich_text(&original, 524_288).unwrap();
    assert_eq!(a.text().len(), 524_288);
    assert_eq!(b.text().len(), 524_288);
    assert_eq!([a.text(), b.text()].concat(), source);
}
