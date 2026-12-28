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

// Test-only oracle: use an independently enumerated bit set per known
// grapheme, not the production span-subtraction/normalization machinery.
// The fixed offsets below are authored expected boundaries, not calculated
// by the implementation under test. Compress only the resulting test mask.
fn oracle_runs(edges: &[usize; 5], mask: &[u8; 4]) -> Vec<(usize, usize, Vec<Mark>)> {
    let mut runs: Vec<(usize, usize, Vec<Mark>)> = Vec::new();
    for (index, &bits) in mask.iter().enumerate() {
        let marks: Vec<_> = [(1, Bold), (2, Emphasis)]
            .into_iter()
            .filter_map(|(flag, mark)| (bits & flag != 0).then_some(mark))
            .collect();
        if marks.is_empty() {
            continue;
        }
        let (start, end) = (edges[index], edges[index + 1]);
        if let Some(previous) = runs.last_mut()
            && previous.1 == start
            && previous.2 == marks
        {
            previous.1 = end;
            continue;
        }
        runs.push((start, end, marks));
    }
    runs
}

#[test]
fn independent_grapheme_mask_oracle_checks_every_overlap_and_both_mark_kinds() {
    let text = "A\u{301}👩‍💻\r\né";
    let edges = [0usize, 3, 14, 16, 18];
    assert_eq!(text.len(), edges[4]);
    let mut cases = 0;
    // 4 mark sets per cluster × four clusters. Test every nonempty
    // cluster interval, both mark kinds, and both apply/remove actions.
    for pattern in 0..256u16 {
        let mask: [u8; 4] = std::array::from_fn(|i| ((pattern >> (i * 2)) & 3) as u8);
        let mut declarations = Vec::new();
        for (i, bits) in mask.into_iter().enumerate() {
            for (flag, kind) in [(1, Bold), (2, Emphasis)] {
                if bits & flag != 0 {
                    declarations.push((edges[i], edges[i + 1], kind));
                }
            }
        }
        let before = rich(text, &declarations);
        let original_runs = oracle_runs(&edges, &mask);
        assert_eq!(observed(&before), original_runs);
        for from in 0..4 {
            for to in (from + 1)..=4 {
                for (flag, kind) in [(1, Bold), (2, Emphasis)] {
                    for action in [Apply, Remove] {
                        let mut expected_mask = mask;
                        for bits in &mut expected_mask[from..to] {
                            match action {
                                Apply => *bits |= flag,
                                Remove => *bits &= !flag,
                            }
                        }
                        let candidate = edit_mark(
                            &before,
                            i64::try_from(edges[from]).unwrap(),
                            i64::try_from(edges[to]).unwrap(),
                            kind,
                            action,
                        )
                        .unwrap();
                        assert_eq!(candidate.text(), text);
                        assert_eq!(
                            observed(&candidate),
                            oracle_runs(&edges, &expected_mask),
                            "pattern={pattern:08b} from={from} to={to} {kind:?} {action:?}"
                        );
                        cases += 1;
                    }
                }
            }
        }
        assert_eq!(observed(&before), original_runs);
    }
    assert_eq!(cases, 10_240);
}

#[test]
fn staged_rich_text_preserves_schema_bound_heading_and_other_block_in_distinct_candidate() {
    use solace_core::{
        Revision,
        block_schema::{
            CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaDefinition,
            SchemaIdentity, SchemaRegistry,
        },
        model::{BlockProperties, DocumentId, HeadingLevel},
    };
    use std::sync::Arc;

    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let heading = || BlockId::new("H").unwrap();
    let paragraph = || BlockId::new("P").unwrap();
    let heading_text = rich("Heading", &[(0, 7, Bold)]);
    let unrelated = rich("Other", &[(0, 5, Emphasis)]);
    let rows = |text: &RichText| {
        vec![
            SchemaBlockInput {
                id: heading(),
                block_type: "heading".into(),
                properties: vec![("level".into(), PropertyValue::Integer(3))],
                child_ids: vec![],
                text: Some(text.clone()),
            },
            SchemaBlockInput {
                id: paragraph(),
                block_type: "paragraph".into(),
                properties: vec![],
                child_ids: vec![],
                text: Some(unrelated.clone()),
            },
        ]
    };
    let original = schema
        .admit_document(
            DocumentId::new("original-mark-model").unwrap(),
            Revision::initial(),
            vec![heading(), paragraph()],
            rows(&heading_text),
        )
        .ok()
        .unwrap();
    let before = original.snapshot();
    let old_block = &before.blocks()[0];
    let candidate_text = edit_mark(old_block.rich_text().unwrap(), 1, 4, Emphasis, Apply).unwrap();
    assert_eq!(
        observed(&candidate_text),
        vec![
            (0, 1, vec![Bold]),
            (1, 4, vec![Bold, Emphasis]),
            (4, 7, vec![Bold])
        ]
    );
    // A separate admitted candidate/lineage checks typed payload retention;
    // this is deliberately not a published edit or document transaction.
    let candidate = schema
        .admit_document(
            DocumentId::new("staged-mark-model").unwrap(),
            Revision::initial(),
            vec![heading(), paragraph()],
            rows(&candidate_text),
        )
        .ok()
        .unwrap();
    let staged = candidate.snapshot();
    assert_eq!(staged.schema_identity(), before.schema_identity());
    assert_eq!(staged.validation_profile(), before.validation_profile());
    assert_eq!(staged.root_child_ids(), before.root_child_ids());
    assert_eq!(staged.blocks()[0].id(), old_block.id());
    assert_eq!(
        staged.blocks()[0].properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(3).unwrap()
        }
    );
    assert_eq!(staged.blocks()[0].rich_text(), Some(&candidate_text));
    assert_eq!(staged.blocks()[1].id(), before.blocks()[1].id());
    assert_eq!(staged.blocks()[1].rich_text(), Some(&unrelated));
    assert_eq!(
        edit_mark_by_discriminator(old_block.rich_text().unwrap(), 1, 4, "underline", Remove),
        Err(MarkEditError::UnknownMark)
    );
    assert!(Arc::ptr_eq(&before, &original.snapshot()));
    assert_eq!(before.blocks()[0].rich_text(), Some(&heading_text));
    assert_eq!(before.blocks()[1].rich_text(), Some(&unrelated));
}

#[test]
fn actual_maximum_text_quota_is_inclusive_with_exact_terminal_mark_boundary() {
    let size = 1_048_576usize; // CORE-003 exact UTF-8 byte bound.
    let text = "a".repeat(size);
    let original = rich(&text, &[(0, size, Emphasis)]);
    let candidate = edit_mark(&original, 0, i64::try_from(size).unwrap(), Bold, Apply).unwrap();
    assert_eq!(candidate.text(), text);
    assert_eq!(observed(&candidate), vec![(0, size, vec![Bold, Emphasis])]);
    let clipped = edit_mark(
        &candidate,
        i64::try_from(size - 1).unwrap(),
        i64::try_from(size).unwrap(),
        Bold,
        Remove,
    )
    .unwrap();
    assert_eq!(
        observed(&clipped),
        vec![
            (0, size - 1, vec![Bold, Emphasis]),
            (size - 1, size, vec![Emphasis])
        ]
    );
    assert_eq!(observed(&original), vec![(0, size, vec![Emphasis])]);
}
