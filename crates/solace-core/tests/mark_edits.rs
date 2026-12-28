use Mark::{Bold, Emphasis};
use MarkEditAction::{Apply, Remove};
use solace_core::{
    mark_edits::{MarkEditAction, MarkEditError, edit_mark, edit_mark_by_discriminator},
    model::{Block, BlockId},
    rich_text::{Mark, MarkSpan, RichText},
    text_offsets::OffsetError,
};

fn rich(text: &str, spans: &[(usize, usize, Mark)]) -> RichText {
    RichText::try_new(
        text.into(),
        spans
            .iter()
            .map(|&(a, b, mark)| MarkSpan::new(a, b, mark))
            .collect(),
    )
    .unwrap()
}

fn observed(value: &RichText) -> Vec<(usize, usize, Vec<Mark>)> {
    value
        .runs()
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

#[test]
fn overlapping_bold_and_emphasis_split_and_coalesce_after_add_and_remove() {
    let original = rich("abcdefghij", &[(1, 5, Bold), (3, 8, Emphasis)]);
    let before = observed(&original);
    assert_eq!(
        before,
        vec![
            (1, 3, vec![Bold]),
            (3, 5, vec![Bold, Emphasis]),
            (5, 8, vec![Emphasis])
        ]
    );
    let applied = edit_mark(&original, 4, 7, Bold, Apply).unwrap();
    assert_eq!(
        observed(&applied),
        vec![
            (1, 3, vec![Bold]),
            (3, 7, vec![Bold, Emphasis]),
            (7, 8, vec![Emphasis])
        ]
    );
    let removed = edit_mark(&applied, 2, 6, Emphasis, Remove).unwrap();
    assert_eq!(
        observed(&removed),
        vec![
            (1, 6, vec![Bold]),
            (6, 7, vec![Bold, Emphasis]),
            (7, 8, vec![Emphasis])
        ]
    );
    let clipped = edit_mark(&removed, 2, 5, Bold, Remove).unwrap();
    assert_eq!(
        observed(&clipped),
        vec![
            (1, 2, vec![Bold]),
            (5, 6, vec![Bold]),
            (6, 7, vec![Bold, Emphasis]),
            (7, 8, vec![Emphasis])
        ]
    );
    assert_eq!(clipped.text(), original.text());
    assert_eq!(observed(&original), before);
}

#[test]
fn repeat_application_and_removal_are_semantically_idempotent_even_across_runs() {
    let original = rich("abcdef", &[(1, 5, Bold), (3, 4, Emphasis)]);
    let first = edit_mark(&original, 2, 5, Bold, Apply).unwrap();
    assert_eq!(first, original);
    let rest = edit_mark(&first, 0, 6, Bold, Apply).unwrap();
    assert_eq!(edit_mark(&rest, 0, 6, Bold, Apply).unwrap(), rest);
    let stripped = edit_mark(&rest, 0, 6, Bold, Remove).unwrap();
    assert_eq!(observed(&stripped), vec![(3, 4, vec![Emphasis])]);
    assert_eq!(edit_mark(&stripped, 0, 6, Bold, Remove).unwrap(), stripped);
    assert_eq!(
        edit_mark(&stripped, 0, 2, Emphasis, Remove).unwrap(),
        stripped
    );
    assert_eq!(stripped.text(), original.text());
}

#[test]
fn exact_known_discriminator_is_a_narrow_adapter_and_unknown_is_typed() {
    let original = rich("abcd", &[(0, 2, Bold), (2, 4, Emphasis)]);
    let before = original.clone();
    assert_eq!(
        edit_mark_by_discriminator(&original, 1, 3, "emphasis", Apply).unwrap(),
        edit_mark(&original, 1, 3, Emphasis, Apply).unwrap()
    );
    for invalid in ["strong", "Bold", "bold ", "", "synthetic-private-value"] {
        let error = edit_mark_by_discriminator(&original, 1, 3, invalid, Remove).unwrap_err();
        assert_eq!(error, MarkEditError::UnknownMark);
        assert_eq!(format!("{error:?}"), "UnknownMark");
        assert_eq!(original, before);
    }
}

#[test]
fn exact_utf8_grapheme_boundaries_are_used_without_clamping_or_normalizing() {
    // a | é | space | e + acute | CRLF | woman ZWJ laptop | z
    let original = rich("aé e\u{301}\r\n👩‍💻z", &[(1, 3, Emphasis), (9, 20, Bold)]);
    assert_eq!(original.text().len(), 21);
    let result = edit_mark(&original, 4, 7, Bold, Apply).unwrap();
    assert_eq!(
        observed(&result),
        vec![
            (1, 3, vec![Emphasis]),
            (4, 7, vec![Bold]),
            (9, 20, vec![Bold])
        ]
    );
    for (start, end, expected) in [
        (2, 3, OffsetError::NotScalarBoundary),
        (4, 5, OffsetError::NotGraphemeBoundary),
        (7, 8, OffsetError::NotGraphemeBoundary),
        (13, 20, OffsetError::NotGraphemeBoundary),
        (-1, 1, OffsetError::OffsetOutsideText),
        (0, 22, OffsetError::OffsetOutsideText),
        (0, i64::MAX, OffsetError::OffsetOverflow),
    ] {
        let before = original.clone();
        for action in [Apply, Remove] {
            assert_eq!(
                edit_mark(&original, start, end, Bold, action),
                Err(MarkEditError::Offset(expected))
            );
        }
        assert_eq!(original, before);
    }
    assert_eq!(result.text(), original.text());
}

#[test]
fn nonempty_forward_range_is_required_even_for_would_be_noop() {
    let unstylized = rich("ab", &[]);
    assert_eq!(
        edit_mark(&unstylized, 1, 1, Bold, Remove),
        Err(MarkEditError::EmptyRange)
    );
    assert_eq!(
        edit_mark(&unstylized, 2, 1, Bold, Apply),
        Err(MarkEditError::ReversedRange)
    );
    let empty = rich("", &[]);
    assert_eq!(
        edit_mark(&empty, 0, 0, Emphasis, Apply),
        Err(MarkEditError::EmptyRange)
    );
    assert_eq!(unstylized.runs().len(), 0);
    assert_eq!(empty.text(), "");
}

#[test]
fn unchecked_over_budget_plain_block_cannot_stage_mark_changes() {
    // A plain block candidate precedes document admission; edits may not
    // bypass the same known block text quota before allocating mark spans.
    let block = Block::paragraph(BlockId::new("P").unwrap(), "a".repeat(1_048_577));
    let text = block.rich_text().unwrap();
    assert_eq!(
        edit_mark(text, 0, 1, Bold, Apply),
        Err(MarkEditError::Offset(OffsetError::BlockTextBytesExceeded))
    );
    assert!(text.runs().is_empty());
    assert_eq!(text.text().len(), 1_048_577);
}
