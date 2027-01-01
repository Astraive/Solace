//! CORE-036 independently authored literal bank, expected-only before tests:
//! 47738 bytes, SHA256 a74b74cb60ac6b079bcba2834f3905ba326856ed5ca304e45ef401ab6b431fb0.
//! Accepted e11592639546be44c135a79c6ab6b26ce0d97147/tree84f13d08.
//! Actual native ordinary schema, opaque revisioned captures and one checked
//! batch only. No browser/SDK, portable query wire, visual caret or indexing.
use solace_core::{
    Revision,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaDefinition, SchemaIdentity,
        SchemaRegistry,
    },
    block_store::Parent,
    document_queries::{
        BlockCursor, CursorStep, Filter, Limits, Queries, QueryError, Region, Terminal,
    },
    model::{BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    rich_text::{Mark, MarkSpan, RichText},
    snapshot::RevisionedSnapshot,
    text_offsets::{Boundary, OffsetError, OffsetUnit, TextOffset, TextOffsets},
    transactions::{
        Operation, TransactionBatch, TransactionContext, TransactionOutcome, TransactionSession,
    },
};
use std::sync::Arc;

fn id(x: &str) -> BlockId {
    BlockId::new(x).unwrap()
}

fn group(name: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|n| id(n)).collect(),
        text: None,
    }
}

fn text(name: &str, value: &str, level: Option<u8>, marks: Vec<MarkSpan>) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: if level.is_some() {
            "heading"
        } else {
            "paragraph"
        }
        .into(),
        properties: level
            .map(|level| vec![("level".into(), PropertyValue::Integer(i64::from(level)))])
            .unwrap_or_default(),
        child_ids: vec![],
        text: Some(RichText::try_new(value.into(), marks).unwrap()),
    }
}

fn session(doc: &str, roots: Vec<BlockId>, blocks: Vec<SchemaBlockInput>) -> TransactionSession {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let bound = registry.bind(&identity, CORE_VALIDATION_PROFILE).unwrap();
    let admitted = bound
        .admit_document(
            DocumentId::new(doc).unwrap(),
            Revision::initial(),
            roots,
            blocks,
        )
        .unwrap();
    TransactionSession::new(admitted.snapshot())
}

fn original(doc: &str) -> TransactionSession {
    session(
        doc,
        vec![id("G1"), id("H1"), id("G2")],
        vec![
            text("P2", "plain", None, vec![]),
            text("H1", "Title", Some(2), vec![]),
            group("G2", &["P3"]),
            text("H2", "Nested", Some(3), vec![]),
            group("G1", &["P1", "G3", "P2"]),
            text("P3", "ink", None, vec![MarkSpan::new(0, 3, Mark::Emphasis)]),
            group("G3", &["H2"]),
            text(
                "P1",
                "Aé👩‍💻אבZ",
                None,
                vec![
                    MarkSpan::new(4, 19, Mark::Bold),
                    MarkSpan::new(15, 19, Mark::Emphasis),
                ],
            ),
        ],
    )
}

fn limits(results: usize, visits: usize) -> Limits {
    Limits { results, visits }
}

fn same_context(a: &TransactionContext, b: &TransactionContext) {
    assert!(a.same_lineage(b));
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
}

fn actual_transition(s: &mut TransactionSession) -> (RevisionedSnapshot, RevisionedSnapshot) {
    let old = s.revisioned_snapshot();
    let TransactionOutcome::Changed(change) = s
        .apply(TransactionBatch {
            context: s.context(),
            operations: vec![
                Operation::Move {
                    target: MoveTarget::Block(id("P2")),
                    parent: Parent::Block(id("G2")),
                    index: 1,
                },
                Operation::ReplaceText {
                    target: id("P1"),
                    start_byte: 20,
                    end_byte: 20,
                    text: "!".into(),
                },
            ],
        })
        .unwrap()
    else {
        panic!("actual known move/append must commit")
    };
    assert_eq!(change.effects().len(), 2);
    assert_eq!(change.base_revision(), Revision::initial());
    assert_eq!(
        change.revision(),
        Revision::initial().checked_next().unwrap()
    );
    let fresh = s.revisioned_snapshot();
    assert!(old.context().same_lineage(fresh.context()));
    assert_eq!(old.revision(), Revision::initial());
    assert_eq!(
        fresh.revision(),
        Revision::initial().checked_next().unwrap()
    );
    println!("CORE036_ACTUAL checked_operations=2 revision=0->1 same_lineage=true");
    (old, fresh)
}

fn cursor_case<'a>(
    q: &Queries<'a>,
    label: &str,
    build: impl FnOnce(&Queries<'a>) -> Result<BlockCursor<'a>, QueryError>,
    expected: &[&str],
    visits: usize,
    end: Terminal,
) {
    let mut cursor = build(q).unwrap();
    same_context(cursor.context(), q.context());
    let mut actual = Vec::new();
    loop {
        match cursor.step() {
            CursorStep::Item(info) => {
                same_context(info.context, q.context());
                actual.push(info.id.as_str());
            }
            CursorStep::End(terminal) => {
                assert_eq!(terminal, end, "{label}");
                break;
            }
        }
    }
    assert_eq!(actual, expected, "{label}");
    let stats = cursor.stats();
    assert_eq!(stats.visits, visits, "{label}");
    assert_eq!(stats.results, expected.len(), "{label}");
    for _ in 0..2 {
        assert!(matches!(cursor.step(),CursorStep::End(terminal) if terminal==end));
        assert_eq!(cursor.stats(), stats);
    }
    println!(
        "CORE036_CURSOR case={label} revision={} result={actual:?} visits={} terminal={end:?} sticky=true",
        u64::from_le_bytes(q.context().base_revision.bridge_v1_bytes()),
        stats.visits
    );
}

#[derive(Debug, PartialEq, Eq)]
struct ExpectedRun {
    start: usize,
    end: usize,
    marks: &'static [Mark],
    start_triple: [u32; 3],
    end_triple: [u32; 3],
}

fn triple(b: Boundary) -> [u32; 3] {
    [b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal()]
}

type MarkInput<'a> = (&'a str, TextOffset, TextOffset, usize, Option<Mark>);
type MarkExpectation<'a> = (&'a [ExpectedRun], usize, Terminal);

fn mark_case(
    q: &Queries<'_>,
    label: &str,
    input: MarkInput<'_>,
    limits: Limits,
    expectation: MarkExpectation<'_>,
) {
    let (target, from, to, byte_cap, mark) = input;
    let (expected, visits, end) = expectation;
    let mut cursor = q
        .marks(&id(target), from, to, byte_cap, mark, limits)
        .unwrap();
    same_context(cursor.context(), q.context());
    let mut actual = Vec::new();
    loop {
        match cursor.step() {
            CursorStep::Item(info) => {
                same_context(info.context, q.context());
                assert_eq!(info.block_id.as_str(), target);
                let i = actual.len();
                let selected = &expected[i];
                assert_eq!(info.run.start_byte(), selected.start);
                assert_eq!(info.run.end_byte(), selected.end);
                assert_eq!(info.run.marks().iter().collect::<Vec<_>>(), selected.marks);
                assert_eq!(triple(info.start), selected.start_triple);
                assert_eq!(triple(info.end), selected.end_triple);
                actual.push((
                    info.run.start_byte(),
                    info.run.end_byte(),
                    info.run.marks().iter().collect::<Vec<_>>(),
                ));
            }
            CursorStep::End(terminal) => {
                assert_eq!(terminal, end, "{label}");
                break;
            }
        }
    }
    assert_eq!(actual.len(), expected.len(), "{label}");
    let stats = cursor.stats();
    assert_eq!(stats.visits, visits, "{label}");
    assert_eq!(stats.results, expected.len(), "{label}");
    for _ in 0..2 {
        assert!(matches!(cursor.step(),CursorStep::End(terminal) if terminal==end));
        assert_eq!(cursor.stats(), stats);
    }
    println!(
        "CORE036_MARK case={label} revision={} result={actual:?} visits={} terminal={end:?} sticky=true",
        u64::from_le_bytes(q.context().base_revision.bridge_v1_bytes()),
        stats.visits
    );
}

fn direct_block(
    q: &Queries<'_>,
    target: &str,
    kind: BlockType,
    level: Option<u8>,
    text: &str,
    runs: &[ExpectedRun],
) {
    let info = q.block(&id(target)).unwrap();
    same_context(info.context, q.context());
    assert_eq!(info.id.as_str(), target);
    assert_eq!(info.kind, kind);
    assert_eq!(
        info.properties,
        level
            .map(|x| BlockProperties::Heading {
                level: HeadingLevel::new(x).unwrap()
            })
            .unwrap_or(BlockProperties::Empty)
    );
    assert_eq!(info.text, Some(text));
    assert_eq!(info.text_bytes, Some(text.len()));
    assert_eq!(info.mark_runs.len(), runs.len());
    // Verification-only independent read of the actual borrowed text; this is
    // not charged to a query cursor or represented as a query invocation.
    let offsets = TextOffsets::try_new(text).unwrap();
    for (actual, expected) in info.mark_runs.iter().zip(runs) {
        assert_eq!(actual.start_byte(), expected.start);
        assert_eq!(actual.end_byte(), expected.end);
        assert_eq!(actual.marks().iter().collect::<Vec<_>>(), expected.marks);
        assert_eq!(
            triple(
                offsets
                    .resolve(TextOffset::new(
                        OffsetUnit::Utf8Byte,
                        actual.start_byte() as i64
                    ))
                    .unwrap()
            ),
            expected.start_triple
        );
        assert_eq!(
            triple(
                offsets
                    .resolve(TextOffset::new(
                        OffsetUnit::Utf8Byte,
                        actual.end_byte() as i64
                    ))
                    .unwrap()
            ),
            expected.end_triple
        );
    }
    println!(
        "CORE036_DIRECT revision={} block={target} kind={kind:?} text_bytes={} runs={}",
        u64::from_le_bytes(q.context().base_revision.bridge_v1_bytes()),
        text.len(),
        runs.len()
    );
}

type NeighborExpectation<'a> = (Option<&'a str>, Option<&'a str>, usize, Terminal);

fn neighbor_case(
    q: &Queries<'_>,
    label: &str,
    target: &str,
    max_work: usize,
    expectation: NeighborExpectation<'_>,
) {
    let (previous, next, visits, terminal) = expectation;
    let actual = q.neighbors(&id(target), max_work).unwrap();
    same_context(actual.context, q.context());
    assert_eq!(actual.previous.map(BlockId::as_str), previous, "{label}");
    assert_eq!(actual.next.map(BlockId::as_str), next, "{label}");
    assert_eq!(actual.visits, visits, "{label}");
    assert_eq!(actual.terminal, terminal, "{label}");
    println!(
        "CORE036_NEIGHBOR case={label} previous={previous:?} next={next:?} visits={visits} terminal={terminal:?}"
    );
}

fn refuse<T>(label: &str, result: Result<T, QueryError>, expected: QueryError) {
    assert_eq!(result.err(), Some(expected), "{label}");
    println!("CORE036_REFUSAL case={label} reason={expected:?}");
}

#[test]
fn literal_bank_read_only_current_and_historical_snapshot_queries() {
    let mut s = original("qa-native-query");
    let (old, fresh) = actual_transition(&mut s);
    let old_queries = Queries::bind(&old, old.context()).unwrap();
    let fresh_queries = Queries::bind(&fresh, &s.context()).unwrap();
    let before = s.snapshot();
    let summary = s.history_summary();
    let h = s
        .history_handoffs()
        .entries()
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    let o = s
        .outbound_handoffs()
        .entries()
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    let hc = s.history_handoffs().byte_charge();
    let oc = s.outbound_handoffs().byte_charge();
    let undo = s.undo_top();
    let redo = s.redo_top();
    assert_eq!(old_queries.parent(&id("G1")).unwrap(), &Parent::Root);
    println!("CORE036_DIRECT on=old parent=G1 result=Root");
    assert_eq!(
        old_queries.parent(&id("H2")).unwrap(),
        &Parent::Block(id("G3"))
    );
    println!("CORE036_DIRECT on=old parent=H2 result=G3");
    assert_eq!(
        old_queries.parent(&id("P2")).unwrap(),
        &Parent::Block(id("G1"))
    );
    println!("CORE036_DIRECT on=old parent=P2 result=G1");
    assert_eq!(
        fresh_queries.parent(&id("P2")).unwrap(),
        &Parent::Block(id("G2"))
    );
    println!("CORE036_DIRECT on=fresh parent=P2 result=G2");
    direct_block(
        &old_queries,
        "P1",
        BlockType::Paragraph,
        None,
        "Aé👩‍💻אבZ",
        &[
            ExpectedRun {
                start: 4,
                end: 15,
                marks: &[Mark::Bold],
                start_triple: [4, 3, 2],
                end_triple: [15, 8, 3],
            },
            ExpectedRun {
                start: 15,
                end: 19,
                marks: &[Mark::Bold, Mark::Emphasis],
                start_triple: [15, 8, 3],
                end_triple: [19, 10, 5],
            },
        ],
    );
    direct_block(
        &fresh_queries,
        "P1",
        BlockType::Paragraph,
        None,
        "Aé👩‍💻אבZ!",
        &[
            ExpectedRun {
                start: 4,
                end: 15,
                marks: &[Mark::Bold],
                start_triple: [4, 3, 2],
                end_triple: [15, 8, 3],
            },
            ExpectedRun {
                start: 15,
                end: 19,
                marks: &[Mark::Bold, Mark::Emphasis],
                start_triple: [15, 8, 3],
                end_triple: [19, 10, 5],
            },
        ],
    );
    direct_block(
        &old_queries,
        "H1",
        BlockType::Heading,
        Some(2),
        "Title",
        &[],
    );
    cursor_case(
        &old_queries,
        "root",
        |q| q.children(&Parent::Root, limits(512, 10000)),
        &["G1", "H1", "G2"],
        3,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "g1",
        |q| q.children(&Parent::Block(id("G1")), limits(512, 10000)),
        &["P1", "G3", "P2"],
        3,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "g3",
        |q| q.children(&Parent::Block(id("G3")), limits(512, 10000)),
        &["H2"],
        1,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "g2",
        |q| q.children(&Parent::Block(id("G2")), limits(512, 10000)),
        &["P3"],
        1,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "leaf",
        |q| q.children(&Parent::Block(id("P1")), limits(0, 0)),
        &[],
        0,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "child-result-cap",
        |q| q.children(&Parent::Block(id("G1")), limits(1, 100)),
        &["P1"],
        1,
        Terminal::ResultLimit,
    );
    cursor_case(
        &old_queries,
        "child-work-cap",
        |q| q.children(&Parent::Block(id("G1")), limits(512, 1)),
        &["P1"],
        1,
        Terminal::WorkBudget,
    );
    cursor_case(
        &old_queries,
        "child-cap-priority",
        |q| q.children(&Parent::Block(id("G1")), limits(1, 1)),
        &["P1"],
        1,
        Terminal::ResultLimit,
    );
    cursor_case(
        &old_queries,
        "child-exact-cap",
        |q| q.children(&Parent::Block(id("G1")), limits(3, 3)),
        &["P1", "G3", "P2"],
        3,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "nonempty-results-zero",
        |q| q.children(&Parent::Block(id("G1")), limits(0, 0)),
        &[],
        0,
        Terminal::ResultLimit,
    );
    cursor_case(
        &old_queries,
        "nonempty-work-zero",
        |q| q.children(&Parent::Block(id("G1")), limits(512, 0)),
        &[],
        0,
        Terminal::WorkBudget,
    );
    cursor_case(
        &old_queries,
        "h2-ancestors",
        |q| q.ancestors(&id("H2"), limits(512, 10000)),
        &["G3", "G1"],
        2,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "g1-root-excluded",
        |q| q.ancestors(&id("G1"), limits(0, 0)),
        &[],
        0,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "p3-ancestors",
        |q| q.ancestors(&id("P3"), limits(512, 10000)),
        &["G2"],
        1,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "ancestor-result-cap",
        |q| q.ancestors(&id("H2"), limits(1, 100)),
        &["G3"],
        1,
        Terminal::ResultLimit,
    );
    cursor_case(
        &old_queries,
        "ancestor-work-cap",
        |q| q.ancestors(&id("H2"), limits(512, 1)),
        &["G3"],
        1,
        Terminal::WorkBudget,
    );
    cursor_case(
        &old_queries,
        "old-all",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["G1", "P1", "G3", "H2", "P2", "H1", "G2", "P3"],
        8,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "old-subrange",
        |q| {
            q.region(
                Region::Preorder { start: 2, end: 6 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["G3", "H2", "P2", "H1"],
        4,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "empty-range",
        |q| {
            q.region(
                Region::Preorder { start: 4, end: 4 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(0, 0),
            )
        },
        &[],
        0,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "empty-end",
        |q| {
            q.region(
                Region::Preorder { start: 8, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(0, 0),
            )
        },
        &[],
        0,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "preorder-result-two",
        |q| {
            q.region(
                Region::Preorder { start: 2, end: 6 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(2, 2),
            )
        },
        &["G3", "H2"],
        2,
        Terminal::ResultLimit,
    );
    cursor_case(
        &old_queries,
        "preorder-work-two",
        |q| {
            q.region(
                Region::Preorder { start: 2, end: 6 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(3, 2),
            )
        },
        &["G3", "H2"],
        2,
        Terminal::WorkBudget,
    );
    cursor_case(
        &old_queries,
        "preorder-exact-end",
        |q| {
            q.region(
                Region::Preorder { start: 6, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(2, 2),
            )
        },
        &["G2", "P3"],
        2,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "desc-depth0",
        |q| {
            q.region(
                Region::Descendants {
                    target: &id("G1"),
                    max_depth: 0,
                },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(0, 0),
            )
        },
        &[],
        0,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "desc-depth1",
        |q| {
            q.region(
                Region::Descendants {
                    target: &id("G1"),
                    max_depth: 1,
                },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["P1", "G3", "P2"],
        3,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "desc-depth2",
        |q| {
            q.region(
                Region::Descendants {
                    target: &id("G1"),
                    max_depth: 2,
                },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["P1", "G3", "H2", "P2"],
        4,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "desc-depth128",
        |q| {
            q.region(
                Region::Descendants {
                    target: &id("G1"),
                    max_depth: 128,
                },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["P1", "G3", "H2", "P2"],
        4,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "leaf-none",
        |q| {
            q.region(
                Region::Descendants {
                    target: &id("P1"),
                    max_depth: 128,
                },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(0, 0),
            )
        },
        &[],
        0,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "desc-work-cap",
        |q| {
            q.region(
                Region::Descendants {
                    target: &id("G1"),
                    max_depth: 2,
                },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(512, 1),
            )
        },
        &["P1"],
        1,
        Terminal::WorkBudget,
    );
    cursor_case(
        &old_queries,
        "desc-heading-filter",
        |q| {
            q.region(
                Region::Descendants {
                    target: &id("G1"),
                    max_depth: 2,
                },
                Filter {
                    kind: Some(BlockType::Heading),
                    heading_level: Some(HeadingLevel::new(3).unwrap()),
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["H2"],
        4,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "paragraphs",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: Some(BlockType::Paragraph),
                    heading_level: None,
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["P1", "P2", "P3"],
        8,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "heading2",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: Some(BlockType::Heading),
                    heading_level: Some(HeadingLevel::new(2).unwrap()),
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["H1"],
        8,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "heading3",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: Some(HeadingLevel::new(3).unwrap()),
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["H2"],
        8,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "heading2-cap-remaining",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: Some(BlockType::Heading),
                    heading_level: Some(HeadingLevel::new(2).unwrap()),
                    mark: None,
                },
                limits(1, 100),
            )
        },
        &["H1"],
        6,
        Terminal::ResultLimit,
    );
    cursor_case(
        &old_queries,
        "paragraph-emphasis",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: Some(BlockType::Paragraph),
                    heading_level: None,
                    mark: Some(Mark::Emphasis),
                },
                limits(512, 10000),
            )
        },
        &["P1", "P3"],
        11,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "bold",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: Some(Mark::Bold),
                },
                limits(512, 10000),
            )
        },
        &["P1"],
        10,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "emphasis",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: Some(Mark::Emphasis),
                },
                limits(512, 10000),
            )
        },
        &["P1", "P3"],
        11,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "filter-kind-before-mark",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: Some(BlockType::Heading),
                    heading_level: None,
                    mark: Some(Mark::Emphasis),
                },
                limits(512, 10000),
            )
        },
        &[],
        8,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "work-before-mark1",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: Some(Mark::Emphasis),
                },
                limits(512, 2),
            )
        },
        &[],
        2,
        Terminal::WorkBudget,
    );
    cursor_case(
        &old_queries,
        "work-before-mark2",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: Some(Mark::Emphasis),
                },
                limits(512, 3),
            )
        },
        &[],
        3,
        Terminal::WorkBudget,
    );
    cursor_case(
        &old_queries,
        "result-after-mark2",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: Some(Mark::Emphasis),
                },
                limits(1, 4),
            )
        },
        &["P1"],
        4,
        Terminal::ResultLimit,
    );
    cursor_case(
        &fresh_queries,
        "fresh-all",
        |q| {
            q.region(
                Region::Preorder { start: 0, end: 8 },
                Filter {
                    kind: None,
                    heading_level: None,
                    mark: None,
                },
                limits(512, 10000),
            )
        },
        &["G1", "P1", "G3", "H2", "H1", "G2", "P3", "P2"],
        8,
        Terminal::Complete,
    );
    cursor_case(
        &fresh_queries,
        "fresh-g1",
        |q| q.children(&Parent::Block(id("G1")), limits(512, 10000)),
        &["P1", "G3"],
        2,
        Terminal::Complete,
    );
    cursor_case(
        &fresh_queries,
        "fresh-g2",
        |q| q.children(&Parent::Block(id("G2")), limits(512, 10000)),
        &["P3", "P2"],
        2,
        Terminal::Complete,
    );
    cursor_case(
        &fresh_queries,
        "fresh-p2-ancestors",
        |q| q.ancestors(&id("P2"), limits(512, 10000)),
        &["G2"],
        1,
        Terminal::Complete,
    );
    cursor_case(
        &old_queries,
        "old-p2-ancestors",
        |q| q.ancestors(&id("P2"), limits(512, 10000)),
        &["G1"],
        1,
        Terminal::Complete,
    );
    mark_case(
        &old_queries,
        "full-marks",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf16CodeUnit, 11),
            20,
            None,
        ),
        limits(512, 10000),
        (
            &[
                ExpectedRun {
                    start: 4,
                    end: 15,
                    marks: &[Mark::Bold],
                    start_triple: [4, 3, 2],
                    end_triple: [15, 8, 3],
                },
                ExpectedRun {
                    start: 15,
                    end: 19,
                    marks: &[Mark::Bold, Mark::Emphasis],
                    start_triple: [15, 8, 3],
                    end_triple: [19, 10, 5],
                },
            ],
            2,
            Terminal::Complete,
        ),
    );
    mark_case(
        &old_queries,
        "cross-tag-range",
        (
            "P1",
            TextOffset::new(OffsetUnit::GraphemeOrdinal, 2),
            TextOffset::new(OffsetUnit::Utf16CodeUnit, 9),
            20,
            None,
        ),
        limits(512, 10000),
        (
            &[
                ExpectedRun {
                    start: 4,
                    end: 15,
                    marks: &[Mark::Bold],
                    start_triple: [4, 3, 2],
                    end_triple: [15, 8, 3],
                },
                ExpectedRun {
                    start: 15,
                    end: 19,
                    marks: &[Mark::Bold, Mark::Emphasis],
                    start_triple: [15, 8, 3],
                    end_triple: [19, 10, 5],
                },
            ],
            2,
            Terminal::Complete,
        ),
    );
    mark_case(
        &old_queries,
        "narrow-not-clipped",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 17),
            TextOffset::new(OffsetUnit::GraphemeOrdinal, 5),
            20,
            None,
        ),
        limits(512, 10000),
        (
            &[ExpectedRun {
                start: 15,
                end: 19,
                marks: &[Mark::Bold, Mark::Emphasis],
                start_triple: [15, 8, 3],
                end_triple: [19, 10, 5],
            }],
            2,
            Terminal::Complete,
        ),
    );
    mark_case(
        &old_queries,
        "first-not-clipped",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 4),
            TextOffset::new(OffsetUnit::GraphemeOrdinal, 3),
            20,
            None,
        ),
        limits(512, 10000),
        (
            &[ExpectedRun {
                start: 4,
                end: 15,
                marks: &[Mark::Bold],
                start_triple: [4, 3, 2],
                end_triple: [15, 8, 3],
            }],
            2,
            Terminal::Complete,
        ),
    );
    mark_case(
        &old_queries,
        "filter-emphasis",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            20,
            Some(Mark::Emphasis),
        ),
        limits(512, 10000),
        (
            &[ExpectedRun {
                start: 15,
                end: 19,
                marks: &[Mark::Bold, Mark::Emphasis],
                start_triple: [15, 8, 3],
                end_triple: [19, 10, 5],
            }],
            2,
            Terminal::Complete,
        ),
    );
    mark_case(
        &old_queries,
        "filter-bold",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            20,
            Some(Mark::Bold),
        ),
        limits(512, 10000),
        (
            &[
                ExpectedRun {
                    start: 4,
                    end: 15,
                    marks: &[Mark::Bold],
                    start_triple: [4, 3, 2],
                    end_triple: [15, 8, 3],
                },
                ExpectedRun {
                    start: 15,
                    end: 19,
                    marks: &[Mark::Bold, Mark::Emphasis],
                    start_triple: [15, 8, 3],
                    end_triple: [19, 10, 5],
                },
            ],
            2,
            Terminal::Complete,
        ),
    );
    mark_case(
        &old_queries,
        "suffix-no-match",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 19),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            20,
            None,
        ),
        limits(512, 10000),
        (&[], 2, Terminal::Complete),
    );
    mark_case(
        &old_queries,
        "valid-empty",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 15),
            TextOffset::new(OffsetUnit::Utf16CodeUnit, 8),
            20,
            None,
        ),
        limits(0, 0),
        (&[], 0, Terminal::Complete),
    );
    mark_case(
        &old_queries,
        "mark-result1",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            20,
            None,
        ),
        limits(1, 2),
        (
            &[ExpectedRun {
                start: 4,
                end: 15,
                marks: &[Mark::Bold],
                start_triple: [4, 3, 2],
                end_triple: [15, 8, 3],
            }],
            1,
            Terminal::ResultLimit,
        ),
    );
    mark_case(
        &old_queries,
        "mark-work1",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            20,
            None,
        ),
        limits(2, 1),
        (
            &[ExpectedRun {
                start: 4,
                end: 15,
                marks: &[Mark::Bold],
                start_triple: [4, 3, 2],
                end_triple: [15, 8, 3],
            }],
            1,
            Terminal::WorkBudget,
        ),
    );
    mark_case(
        &old_queries,
        "mark-filter-work1",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            20,
            Some(Mark::Emphasis),
        ),
        limits(2, 1),
        (&[], 1, Terminal::WorkBudget),
    );
    mark_case(
        &old_queries,
        "mark-exact-end",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            20,
            None,
        ),
        limits(2, 2),
        (
            &[
                ExpectedRun {
                    start: 4,
                    end: 15,
                    marks: &[Mark::Bold],
                    start_triple: [4, 3, 2],
                    end_triple: [15, 8, 3],
                },
                ExpectedRun {
                    start: 15,
                    end: 19,
                    marks: &[Mark::Bold, Mark::Emphasis],
                    start_triple: [15, 8, 3],
                    end_triple: [19, 10, 5],
                },
            ],
            2,
            Terminal::Complete,
        ),
    );
    mark_case(
        &fresh_queries,
        "fresh-retained-mark",
        (
            "P1",
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf16CodeUnit, 12),
            21,
            None,
        ),
        limits(512, 10000),
        (
            &[
                ExpectedRun {
                    start: 4,
                    end: 15,
                    marks: &[Mark::Bold],
                    start_triple: [4, 3, 2],
                    end_triple: [15, 8, 3],
                },
                ExpectedRun {
                    start: 15,
                    end: 19,
                    marks: &[Mark::Bold, Mark::Emphasis],
                    start_triple: [15, 8, 3],
                    end_triple: [19, 10, 5],
                },
            ],
            2,
            Terminal::Complete,
        ),
    );
    neighbor_case(
        &old_queries,
        "root-middle",
        "H1",
        2,
        (Some("G1"), Some("G2"), 2, Terminal::Complete),
    );
    neighbor_case(
        &old_queries,
        "root-first",
        "G1",
        1,
        (None, Some("H1"), 1, Terminal::Complete),
    );
    neighbor_case(
        &old_queries,
        "root-last",
        "G2",
        3,
        (Some("H1"), None, 3, Terminal::Complete),
    );
    neighbor_case(
        &old_queries,
        "g3-middle",
        "G3",
        2,
        (Some("P1"), Some("P2"), 2, Terminal::Complete),
    );
    neighbor_case(
        &old_queries,
        "p2-last",
        "P2",
        3,
        (Some("G3"), None, 3, Terminal::Complete),
    );
    neighbor_case(
        &old_queries,
        "single-h2",
        "H2",
        1,
        (None, None, 1, Terminal::Complete),
    );
    neighbor_case(
        &old_queries,
        "exhausted",
        "P2",
        2,
        (None, None, 2, Terminal::WorkBudget),
    );
    neighbor_case(
        &old_queries,
        "zero",
        "G1",
        0,
        (None, None, 0, Terminal::WorkBudget),
    );
    neighbor_case(
        &fresh_queries,
        "fresh-p2",
        "P2",
        2,
        (Some("P3"), None, 2, Terminal::Complete),
    );
    neighbor_case(
        &fresh_queries,
        "fresh-g3",
        "G3",
        2,
        (Some("P1"), None, 2, Terminal::Complete),
    );
    let mut mismatch = old.context().clone();
    mismatch.schema_identity = SchemaIdentity::new("qa.other-schema", 1).unwrap();
    refuse(
        "schema-mismatch",
        Queries::bind(&old, &mismatch),
        QueryError::SchemaMismatch,
    );
    let mut mismatch = old.context().clone();
    mismatch.validation_profile = "qa.other-profile".into();
    refuse(
        "profile-mismatch",
        Queries::bind(&old, &mismatch),
        QueryError::ProfileMismatch,
    );
    let other = original("qa-query-foreign");
    refuse(
        "foreign-doc",
        Queries::bind(&old, &other.context()),
        QueryError::ForeignContext,
    );
    let other = original("qa-native-query");
    refuse(
        "foreign-same-lexical-lineage",
        Queries::bind(&old, &other.context()),
        QueryError::ForeignContext,
    );
    refuse(
        "stale-old-capture-with-new-expected",
        Queries::bind(&old, fresh.context()),
        QueryError::StaleRevision,
    );
    refuse(
        "stale-new-capture-with-old-expected",
        Queries::bind(&fresh, old.context()),
        QueryError::StaleRevision,
    );
    refuse(
        "unknown-block",
        old_queries.block(&id("Missing")),
        QueryError::UnknownBlock,
    );
    refuse(
        "unknown-parent",
        old_queries.parent(&id("Missing")),
        QueryError::UnknownBlock,
    );
    refuse(
        "unknown-children",
        old_queries.children(&Parent::Block(id("Missing")), limits(512, 10000)),
        QueryError::UnknownBlock,
    );
    refuse(
        "unknown-ancestors",
        old_queries.ancestors(&id("Missing"), limits(512, 10000)),
        QueryError::UnknownBlock,
    );
    refuse(
        "unknown-neighbors",
        old_queries.neighbors(&id("Missing"), 10000),
        QueryError::UnknownBlock,
    );
    refuse(
        "unknown-descendants",
        old_queries.region(
            Region::Descendants {
                target: &id("Missing"),
                max_depth: 128,
            },
            Filter::default(),
            limits(512, 10000),
        ),
        QueryError::UnknownBlock,
    );
    refuse(
        "preorder-reversed",
        old_queries.region(
            Region::Preorder { start: 5, end: 4 },
            Filter::default(),
            limits(512, 10000),
        ),
        QueryError::InvalidRange,
    );
    refuse(
        "preorder-over",
        old_queries.region(
            Region::Preorder { start: 0, end: 9 },
            Filter::default(),
            limits(512, 10000),
        ),
        QueryError::InvalidRange,
    );
    refuse(
        "depth-over",
        old_queries.region(
            Region::Descendants {
                target: &id("G1"),
                max_depth: 129,
            },
            Filter::default(),
            limits(512, 10000),
        ),
        QueryError::InvalidBudget,
    );
    refuse(
        "work-over",
        old_queries.region(
            Region::Preorder { start: 0, end: 8 },
            Filter::default(),
            limits(512, 10001),
        ),
        QueryError::InvalidBudget,
    );
    refuse(
        "result-over",
        old_queries.region(
            Region::Preorder { start: 0, end: 8 },
            Filter::default(),
            limits(513, 10000),
        ),
        QueryError::InvalidBudget,
    );
    refuse(
        "mid-utf8-scalar",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 5),
            TextOffset::new(OffsetUnit::Utf8Byte, 15),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::Offset(OffsetError::NotScalarBoundary),
    );
    refuse(
        "mid-utf16-surrogate",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf16CodeUnit, 4),
            TextOffset::new(OffsetUnit::Utf8Byte, 15),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::Offset(OffsetError::NotScalarBoundary),
    );
    refuse(
        "mid-zwj-cluster",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 8),
            TextOffset::new(OffsetUnit::Utf8Byte, 15),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::Offset(OffsetError::NotGraphemeBoundary),
    );
    refuse(
        "mid-combining",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf16CodeUnit, 2),
            TextOffset::new(OffsetUnit::Utf8Byte, 15),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::Offset(OffsetError::NotGraphemeBoundary),
    );
    refuse(
        "outside-egc",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::GraphemeOrdinal, 7),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::Offset(OffsetError::OffsetOutsideText),
    );
    refuse(
        "reverse-marks",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 19),
            TextOffset::new(OffsetUnit::GraphemeOrdinal, 2),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::InvalidRange,
    );
    refuse(
        "group-mark",
        old_queries.marks(
            &id("G1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::UnsupportedBlock,
    );
    refuse(
        "text-budget-under",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            19,
            None,
            limits(512, 10000),
        ),
        QueryError::TextBudget,
    );
    refuse(
        "fresh-text-budget-under",
        fresh_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 21),
            20,
            None,
            limits(512, 10000),
        ),
        QueryError::TextBudget,
    );
    refuse(
        "text-budget-over",
        old_queries.marks(
            &id("P1"),
            TextOffset::new(OffsetUnit::Utf8Byte, 0),
            TextOffset::new(OffsetUnit::Utf8Byte, 20),
            1048577,
            None,
            limits(512, 10000),
        ),
        QueryError::InvalidBudget,
    );
    assert!(Arc::ptr_eq(&before, &s.snapshot()));
    same_context(&s.context(), fresh.context());
    assert_eq!(s.history_summary(), summary);
    assert_eq!(s.undo_top(), undo);
    assert_eq!(s.redo_top(), redo);
    assert_eq!(s.history_handoffs().byte_charge(), hc);
    assert_eq!(s.outbound_handoffs().byte_charge(), oc);
    assert_eq!(s.history_handoffs().entries().len(), h.len());
    assert_eq!(s.outbound_handoffs().entries().len(), o.len());
    assert!(
        s.history_handoffs()
            .entries()
            .iter()
            .zip(h.iter())
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert!(
        s.outbound_handoffs()
            .entries()
            .iter()
            .zip(o.iter())
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    // The original immutable view still has all prior exact identity and text.
    assert_eq!(
        old.view().model().lookup(&id("P1")).unwrap().text(),
        Some("Aé👩‍💻אבZ")
    );
    assert_eq!(
        old.view().model().parent_of(&id("P2")).unwrap(),
        &Parent::Block(id("G1"))
    );
    println!(
        "CORE036_PRESERVATION historical=true current=true context=true history=true queues=true"
    );
}

#[test]
fn real_512_result_limit_and_exact_end_do_not_inspect_extra_rows() {
    for count in [513usize, 512] {
        let names = (0..count).map(|i| format!("P{i:03}")).collect::<Vec<_>>();
        let roots = names.iter().map(|name| id(name)).collect();
        let blocks = names
            .iter()
            .map(|name| text(name, "x", None, vec![]))
            .collect();
        let s = session("qa-query-limit", roots, blocks);
        let capture = s.revisioned_snapshot();
        let q = Queries::bind(&capture, &s.context()).unwrap();
        let expected = names[..512].iter().map(String::as_str).collect::<Vec<_>>();
        cursor_case(
            &q,
            if count == 513 { "flat-513" } else { "flat-512" },
            |q| {
                q.region(
                    Region::Preorder {
                        start: 0,
                        end: count,
                    },
                    Filter::default(),
                    limits(512, 10000),
                )
            },
            &expected,
            512,
            if count == 513 {
                Terminal::ResultLimit
            } else {
                Terminal::Complete
            },
        );
    }
}
