//! Expected-only native computational attributed-text candidate (CORE-033 A).
//! The independent fixture provides all output/refusal expectations. No document
//! owner, guarded transaction, history, codec or bridge support is asserted here.
use solace_core::{
    mark_schema::{
        AttributeDescriptor, AttributeKind, AttributeValue, AttributedText, CompiledMarkSchema,
        EdgeInheritance, MarkApplication, MarkDescriptor, MarkInput, MarkSchemaDescriptor,
        MarkSchemaDiagnostic,
    },
    text_offsets::{OffsetError, OffsetUnit, TextOffset, TextOffsets},
};
use std::collections::BTreeMap;

const BANK: &str =
    include_str!("../../../tests/fixtures/core/mark-schema-v1/independent-expectation-v1.tsv");
const A: &str = "fixture.review-priority";
const B: &str = "fixture.source-kind";
const ASCII: &str = "abcdef";
const UNICODE: &str = "a·é·👩‍💻·z";
const ADJACENT: &str = "👩💻";

#[derive(Clone, Copy)]
struct Expected<'a> {
    phase: &'a str,
    status: &'a str,
    text_hex: &'a str,
    runs: &'a str,
    reason: &'a str,
    recipe: &'a str,
}

fn bank() -> BTreeMap<&'static str, Expected<'static>> {
    let mut cases = BTreeMap::new();
    for line in BANK.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() == Some(&"case") {
            assert_eq!(fields.len(), 8);
            assert!(
                cases
                    .insert(
                        fields[1],
                        Expected {
                            phase: fields[2],
                            status: fields[3],
                            text_hex: fields[4],
                            runs: fields[5],
                            reason: fields[6],
                            recipe: fields[7],
                        }
                    )
                    .is_none()
            );
        }
    }
    assert_eq!(cases.len(), 85);
    cases
}

fn descriptor(id: &str) -> MarkDescriptor {
    MarkDescriptor {
        id: id.into(),
        attributes: vec![],
        excludes: vec![],
        edges: EdgeInheritance {
            start: false,
            end: false,
        },
    }
}
fn attr(id: &str, required: bool, kind: AttributeKind) -> AttributeDescriptor {
    AttributeDescriptor {
        id: id.into(),
        required,
        kind,
    }
}
fn tokens(values: &[&str]) -> AttributeKind {
    AttributeKind::Token {
        values: values.iter().map(|s| (*s).into()).collect(),
    }
}
fn policy(marks: Vec<MarkDescriptor>) -> MarkSchemaDescriptor {
    MarkSchemaDescriptor {
        schema_id: "fixture.attributed-marks".into(),
        version: 1,
        marks,
    }
}
fn baseline(exclusive: bool) -> MarkSchemaDescriptor {
    let mut a = descriptor(A);
    a.attributes = vec![
        attr("verified", false, AttributeKind::Boolean),
        attr(
            "level",
            true,
            AttributeKind::Integer {
                minimum: 1,
                maximum: 3,
            },
        ),
    ];
    a.edges = EdgeInheritance {
        start: true,
        end: false,
    };
    let mut b = descriptor(B);
    b.attributes = vec![attr("kind", true, tokens(&["quoted", "derived"]))];
    b.edges = EdgeInheritance {
        start: false,
        end: true,
    };
    if exclusive {
        a.excludes.push(B.into());
        b.excludes.push(A.into());
    }
    // Deliberately shuffled descriptor and attribute input order.
    policy(vec![b, a])
}
fn marker(n: usize) -> String {
    format!("fixture.m{n:02}")
}
fn marker_policy(n: usize) -> MarkSchemaDescriptor {
    policy((0..n).map(|i| descriptor(&marker(i))).collect())
}
fn input(id: &str, attributes: Vec<(&str, AttributeValue)>) -> MarkInput {
    MarkInput {
        id: id.into(),
        attributes: attributes
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
    }
}
fn a(level: i64, verified: Option<bool>) -> MarkInput {
    let mut attrs = vec![("level", AttributeValue::Integer(level))];
    if let Some(v) = verified {
        attrs.push(("verified", AttributeValue::Boolean(v)));
    }
    input(A, attrs)
}
fn b(kind: &str) -> MarkInput {
    input(B, vec![("kind", AttributeValue::Token(kind.into()))])
}
fn span(start_byte: i64, end_byte: i64, mark: MarkInput) -> MarkApplication {
    MarkApplication {
        start_byte,
        end_byte,
        mark,
    }
}
fn base_spans() -> Vec<MarkApplication> {
    vec![span(1, 4, a(2, Some(true))), span(3, 5, b("quoted"))]
}
fn unicode_spans() -> Vec<MarkApplication> {
    vec![span(7, 18, a(2, Some(true))), span(18, 20, b("quoted"))]
}
fn compiled(exclusive: bool) -> CompiledMarkSchema {
    CompiledMarkSchema::compile(baseline(exclusive)).unwrap()
}
fn admitted(
    schema: &CompiledMarkSchema,
    text: &str,
    spans: Vec<MarkApplication>,
) -> AttributedText {
    AttributedText::admit(schema, text.into(), spans).unwrap()
}

fn observed(value: &AttributedText) -> (String, String) {
    let text_hex = value
        .text()
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let runs = value
        .runs()
        .iter()
        .map(|run| {
            let keys = run
                .marks()
                .iter()
                .map(|mark| {
                    let attrs = mark
                        .attributes()
                        .iter()
                        .map(|(id, value)| {
                            let v = match value {
                                AttributeValue::Boolean(b) => format!("boolean:{b}"),
                                AttributeValue::Integer(n) => format!("integer:{n}"),
                                AttributeValue::Token(t) => format!("token:{t}"),
                            };
                            format!("{id}={v}")
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    format!("{}{{{attrs}}}", mark.id())
                })
                .collect::<Vec<_>>()
                .join("+");
            format!("{}:{}@{keys}", run.start_byte(), run.end_byte())
        })
        .collect::<Vec<_>>()
        .join(";");
    (text_hex, if runs.is_empty() { "-".into() } else { runs })
}

// Only these two exact closed deterministic patterns are admitted from the
// independent bank. Expansion derives every ordered expected cell from its
// literal recipe, never from actual run count, actual IDs or output samples.
fn expected_runs(raw: &str) -> String {
    match raw {
        "pattern(total=4096;cell=i:i+1;even=fixture.m00{};odd=fixture.m00{}+fixture.m01{};refs=6144)" =>
        {
            let mut refs = 0;
            let result = (0..4096)
                .map(|i| {
                    refs += 1 + i % 2;
                    let keys = if i % 2 == 0 {
                        "fixture.m00{}"
                    } else {
                        "fixture.m00{}+fixture.m01{}"
                    };
                    format!("{i}:{}@{keys}", i + 1)
                })
                .collect::<Vec<_>>()
                .join(";");
            assert_eq!(refs, 6144);
            result
        }
        "pattern(total=3855;cell=i:i+1;constant=fixture.m00{}+fixture.m01{}+fixture.m02{}+fixture.m03{}+fixture.m04{}+fixture.m05{}+fixture.m06{}+fixture.m07{};odd-extra=fixture.m08{};cell0-extra=fixture.m09{};refs=32768)" =>
        {
            let constant = "fixture.m00{}+fixture.m01{}+fixture.m02{}+fixture.m03{}+fixture.m04{}+fixture.m05{}+fixture.m06{}+fixture.m07{}";
            let mut refs = 0;
            let result = (0..3855)
                .map(|i| {
                    let mut keys = constant.to_owned();
                    refs += 8;
                    if i % 2 == 1 {
                        keys.push_str("+fixture.m08{}");
                        refs += 1;
                    }
                    if i == 0 {
                        keys.push_str("+fixture.m09{}");
                        refs += 1;
                    }
                    format!("{i}:{}@{keys}", i + 1)
                })
                .collect::<Vec<_>>()
                .join(";");
            assert_eq!(refs, 32768);
            result
        }
        literal => {
            assert!(!literal.starts_with("pattern("));
            literal.into()
        }
    }
}
fn expected_text(raw: &str) -> String {
    if let Some(length) = raw
        .strip_prefix("repeat(61,")
        .and_then(|s| s.strip_suffix(')'))
    {
        let count: usize = length.parse().unwrap();
        assert!([4096, 3855, 1_048_576].contains(&count));
        "61".repeat(count)
    } else {
        assert!(!raw.starts_with("repeat("));
        raw.into()
    }
}
fn verify_value(id: &str, row: Expected<'_>, value: &AttributedText) {
    let (text, runs) = observed(value);
    assert_eq!(text, expected_text(row.text_hex), "{id}: exact text");
    assert_eq!(
        runs,
        expected_runs(row.runs),
        "{id}: exact canonical ordered runs"
    );
}
fn verify_error(id: &str, row: Expected<'_>, error: &MarkSchemaDiagnostic) {
    assert_eq!(format!("{:?}", error.phase()), row.phase, "{id}: phase");
    assert_eq!(
        format!("{:?}", error.reason()),
        row.reason,
        "{id}: finite reason"
    );
}
fn verify_compiled(
    id: &str,
    row: Expected<'_>,
    result: Result<CompiledMarkSchema, MarkSchemaDiagnostic>,
) {
    assert_eq!(row.phase, "Compile");
    assert_eq!((row.text_hex, row.runs), ("-", "-"));
    match (row.status, result) {
        ("accepted", Ok(_)) => assert_eq!(row.reason, "-"),
        ("refused", Err(error)) => verify_error(id, row, &error),
        (status, _) => panic!("{id}: result does not match {status}: {}", row.recipe),
    }
}
fn verify_candidate(
    id: &str,
    row: Expected<'_>,
    result: Result<AttributedText, MarkSchemaDiagnostic>,
    held: Option<(&AttributedText, &(String, String))>,
) {
    if let Some((original, before)) = held {
        assert_eq!(&observed(original), before, "{id}: immutable original");
    }
    match (row.status, result) {
        ("accepted", Ok(value)) => {
            assert_eq!(row.reason, "-");
            verify_value(id, row, &value);
        }
        ("refused", Err(error)) => {
            verify_error(id, row, &error);
            if let Some((original, _)) = held {
                verify_value(id, row, original);
            } else {
                assert_eq!((row.text_hex, row.runs), ("-", "-"));
            }
        }
        (status, _) => panic!("{id}: result does not match {status}: {}", row.recipe),
    }
}

fn compile_case(id: &str) -> MarkSchemaDescriptor {
    let mut raw = baseline(false);
    let (b_index, a_index) = (0, 1);
    match id {
        "compile-compatible" => {}
        "compile-exclusive-symmetric" => return baseline(true),
        "invalid-schema-identity" => raw.schema_id = "Fixture.attributed-marks".into(),
        "reserved-schema-identity" => raw.schema_id = "solace.attributed-marks".into(),
        "schema-version" => raw.version = 2,
        "invalid-mark-id" => raw.marks[a_index].id = "fixture.Bad".into(),
        "trailing-hyphen-mark-id" => raw.marks[a_index].id = "fixture.bad-".into(),
        "duplicate-mark-id" => raw.marks.push(baseline(false).marks.remove(a_index)),
        "unknown-exclusion" => raw.marks[a_index]
            .excludes
            .push("fixture.unregistered".into()),
        "self-exclusion" => raw.marks[a_index].excludes.push(A.into()),
        "asymmetric-exclusion" => raw.marks[a_index].excludes.push(B.into()),
        "invalid-attribute-id" => raw.marks[a_index].attributes[1].id = "Level".into(),
        "duplicate-attribute" => raw.marks[a_index].attributes.push(attr(
            "level",
            true,
            AttributeKind::Integer {
                minimum: 1,
                maximum: 3,
            },
        )),
        "invalid-integer-definition" => {
            raw.marks[a_index].attributes[1].kind = AttributeKind::Integer {
                minimum: 3,
                maximum: 1,
            }
        }
        "duplicate-enum-token-definition" => {
            raw.marks[b_index].attributes[0].kind = tokens(&["quoted", "quoted"])
        }
        "empty-enum-definition" => raw.marks[b_index].attributes[0].kind = tokens(&[]),
        "descriptor-max-marks-plus-one" => return marker_policy(17),
        "descriptor-max-attrs-plus-one" => {
            let mut m = descriptor(&marker(0));
            m.attributes = (0..9)
                .map(|i| attr(&format!("k{i}"), false, AttributeKind::Boolean))
                .collect();
            return policy(vec![m]);
        }
        "descriptor-max-tokens-plus-one" => {
            let mut m = descriptor(&marker(0));
            m.attributes = vec![attr(
                "k0",
                false,
                AttributeKind::Token {
                    values: (0..17).map(|i| format!("v{i}")).collect(),
                },
            )];
            return policy(vec![m]);
        }
        "descriptor-maxima" => {
            let mut p = marker_policy(16);
            for m in &mut p.marks {
                m.attributes = (0..8)
                    .map(|i| {
                        attr(
                            &format!("k{i}"),
                            false,
                            if i == 0 {
                                AttributeKind::Token {
                                    values: (0..16).map(|j| format!("v{j}")).collect(),
                                }
                            } else {
                                AttributeKind::Boolean
                            },
                        )
                    })
                    .collect();
            }
            return p;
        }
        _ => panic!("unhandled compile fixture {id}"),
    }
    raw
}

fn admit_case(id: &str) -> Result<AttributedText, MarkSchemaDiagnostic> {
    let mut schema = baseline(false);
    let mut text = ASCII.to_owned();
    let spans = match id {
        "admit-ascii-overlap" => base_spans(),
        "admit-reordered-duplicate-union" => vec![
            span(3, 5, b("quoted")),
            span(
                2,
                4,
                input(
                    A,
                    vec![
                        ("verified", AttributeValue::Boolean(true)),
                        ("level", AttributeValue::Integer(2)),
                    ],
                ),
            ),
            span(1, 3, a(2, Some(true))),
            span(1, 4, a(2, Some(true))),
        ],
        "admit-disjoint-payload-identities" => vec![
            span(0, 1, a(2, None)),
            span(1, 2, a(2, Some(false))),
            span(2, 4, a(2, Some(true))),
        ],
        "admit-compatible-token-other" => vec![span(1, 3, b("derived"))],
        "admit-exclusive-disjoint" => {
            schema = baseline(true);
            vec![span(1, 3, a(2, Some(true))), span(3, 5, b("quoted"))]
        }
        "admit-same-mark-conflicting-payload" => {
            vec![span(1, 4, a(2, Some(true))), span(2, 5, a(3, Some(true)))]
        }
        "admit-excluded-overlap" => {
            schema = baseline(true);
            base_spans()
        }
        "admit-negative-byte" => vec![span(-1, 2, a(2, Some(true)))],
        "admit-after-text" => vec![span(3, 7, a(2, Some(true)))],
        "admit-reversed" => vec![span(4, 1, a(2, Some(true)))],
        "admit-empty" => vec![span(2, 2, a(2, Some(true)))],
        "admit-unicode-exact" => {
            text = UNICODE.into();
            unicode_spans()
        }
        "admit-unicode-scalar-interior" => {
            text = UNICODE.into();
            vec![span(2, 3, a(2, Some(true)))]
        }
        "admit-unicode-EGC-interior" => {
            text = UNICODE.into();
            vec![span(11, 18, a(2, Some(true)))]
        }
        "span-boundary-max4096" | "span-boundary-over4096" => {
            let n = if id == "span-boundary-max4096" {
                4096
            } else {
                4097
            };
            (0..n).map(|_| span(1, 4, a(2, Some(true)))).collect()
        }
        "text-boundary-max1MiB" | "text-boundary-over1MiB" => {
            text = "a".repeat(if id == "text-boundary-max1MiB" {
                1_048_576
            } else {
                1_048_577
            });
            vec![]
        }
        "canonical-run-boundary-max4096" | "canonical-run-boundary-over4096" => {
            let n = if id == "canonical-run-boundary-max4096" {
                4096
            } else {
                4097
            };
            text = "a".repeat(n);
            schema = marker_policy(2);
            let mut spans = vec![span(0, n as i64, input(&marker(0), vec![]))];
            for i in (1..n).step_by(2) {
                spans.push(span(i as i64, i as i64 + 1, input(&marker(1), vec![])));
            }
            assert_eq!(spans.len(), 2049);
            spans
        }
        "reference-boundary-max32768" | "reference-boundary-over32768" => {
            text = "a".repeat(3855);
            schema = marker_policy(10);
            let mut spans: Vec<_> = (0..8)
                .map(|i| span(0, 3855, input(&marker(i), vec![])))
                .collect();
            for i in (1..3855).step_by(2) {
                spans.push(span(i, i + 1, input(&marker(8), vec![])));
            }
            spans.push(span(0, 1, input(&marker(9), vec![])));
            assert_eq!(spans.len(), 1936);
            if id == "reference-boundary-over32768" {
                spans.push(span(3854, 3855, input(&marker(9), vec![])));
            }
            spans
        }
        "attribute-logical-charge-exact-1MiB" | "attribute-logical-charge-one-byte-over" => {
            text = "abc".into();
            let mut m = descriptor("fixture.charge");
            m.attributes = vec![attr(
                "value",
                true,
                AttributeKind::Token {
                    values: vec!["a".repeat(236), "a".repeat(237)],
                },
            )];
            schema = policy(vec![m]);
            let over = id == "attribute-logical-charge-one-byte-over";
            let mut spans: Vec<_> = (0..if over { 4095 } else { 4096 })
                .map(|_| {
                    span(
                        0,
                        1,
                        input(
                            "fixture.charge",
                            vec![("value", AttributeValue::Token("a".repeat(236)))],
                        ),
                    )
                })
                .collect();
            if over {
                spans.push(span(
                    2,
                    3,
                    input(
                        "fixture.charge",
                        vec![("value", AttributeValue::Token("a".repeat(237)))],
                    ),
                ));
            }
            assert_eq!(spans.len(), 4096);
            spans
        }
        _ => panic!("unhandled admission fixture {id}"),
    };
    let schema = CompiledMarkSchema::compile(schema).unwrap();
    AttributedText::admit(&schema, text, spans)
}

fn operation_case(id: &str, phase: &str, row: Expected<'_>) {
    let schema = compiled(id == "exclusive-EGC-merge");
    let original = if id.contains("unicode") {
        admitted(&schema, UNICODE, unicode_spans())
    } else if id.ends_with("EGC-merge") {
        admitted(
            &schema,
            ADJACENT,
            vec![
                span(0, 4, a(2, Some(true))),
                span(
                    4,
                    8,
                    if id == "conflicting-payload-EGC-merge" {
                        a(3, Some(true))
                    } else {
                        b("quoted")
                    },
                ),
            ],
        )
    } else {
        admitted(&schema, ASCII, base_spans())
    };
    let before = observed(&original);
    let result = match phase {
        "Apply" => {
            let (start, end, key) = match id {
                "apply-unknown-mark" => (0, 1, input("fixture.unknown", vec![])),
                "apply-unknown-attribute" => (
                    0,
                    1,
                    input(
                        A,
                        vec![
                            ("level", AttributeValue::Integer(2)),
                            ("unexpected", AttributeValue::Boolean(true)),
                        ],
                    ),
                ),
                "apply-duplicate-attribute-value" => (
                    0,
                    1,
                    input(
                        A,
                        vec![
                            ("level", AttributeValue::Integer(2)),
                            ("level", AttributeValue::Integer(2)),
                        ],
                    ),
                ),
                "apply-missing-required" => (
                    0,
                    1,
                    input(A, vec![("verified", AttributeValue::Boolean(true))]),
                ),
                "apply-wrong-attribute-type" => (
                    0,
                    1,
                    input(A, vec![("level", AttributeValue::Boolean(true))]),
                ),
                "apply-integer-out-of-range" => (0, 1, a(4, None)),
                "apply-optional-wrong-type" => (
                    0,
                    1,
                    input(
                        A,
                        vec![
                            ("level", AttributeValue::Integer(2)),
                            ("verified", AttributeValue::Token("quoted".into())),
                        ],
                    ),
                ),
                "apply-unlisted-token" => (0, 1, b("original")),
                "apply-conflicting-payload" => (2, 3, a(3, Some(true))),
                "apply-empty-range" => (2, 2, a(2, Some(true))),
                "apply-reversed-range" => (4, 2, a(2, Some(true))),
                "apply-outside-range" => (1, 7, a(2, Some(true))),
                "apply-equivalent-extension" => (0, 2, a(2, Some(true))),
                "apply-unicode-EGC-interior" => (14, 18, a(2, Some(true))),
                _ => panic!("unhandled apply fixture {id}"),
            };
            original.apply(start, end, key)
        }
        "Remove" => {
            let (start, end, key) = match id {
                "remove-exact-subrange" => (2, 4, a(2, Some(true))),
                "remove-exact-wrong-payload-noop" => (1, 4, a(2, Some(false))),
                "remove-exact-absent-noop" => (1, 5, b("derived")),
                "remove-only-one-mark-overlap" => (3, 4, b("quoted")),
                "remove-empty-range" => (2, 2, a(2, Some(true))),
                "remove-reversed-range" => (4, 2, a(2, Some(true))),
                "remove-unknown-mark-checked" => (1, 2, input("fixture.unknown", vec![])),
                _ => panic!("unhandled remove fixture {id}"),
            };
            original.remove_exact(start, end, key)
        }
        "Replace" => {
            let (start, end, replacement) = if let Some(pos) = id.strip_prefix("insert-X-byte-") {
                let at: i64 = pos.parse().unwrap();
                assert!((0..=6).contains(&at));
                (at, at, "X")
            } else {
                match id {
                    "replace-partial-B-only-A-cover" => (2, 4, "XY"),
                    "replace-both-cover" => (3, 4, "Q"),
                    "replace-exact-equal-noop" => (3, 4, "d"),
                    "replace-empty-noop" => (3, 3, ""),
                    "replace-delete-interior" => (2, 4, ""),
                    "replace-reversed" => (5, 3, "X"),
                    "replace-outside" => (2, 7, "X"),
                    "replace-unicode-scalar-interior" => (8, 8, "X"),
                    "replace-unicode-EGC-interior" => (11, 11, "X"),
                    "replace-unicode-full-emoji" => (7, 18, "Q"),
                    "compatible-EGC-merge"
                    | "exclusive-EGC-merge"
                    | "conflicting-payload-EGC-merge" => (4, 4, "\u{200d}"),
                    _ => panic!("unhandled replace fixture {id}"),
                }
            };
            original.replace_text(start, end, replacement)
        }
        _ => panic!("unknown operation phase {phase}"),
    };
    verify_candidate(id, row, result, Some((&original, &before)));
}

#[test]
fn independent_exact_finite_schema_and_attributed_candidate_cases() {
    let cases = bank();
    for (id, row) in &cases {
        match row.phase {
            "Compile" => verify_compiled(id, *row, CompiledMarkSchema::compile(compile_case(id))),
            "Admit" => verify_candidate(id, *row, admit_case(id), None),
            "Apply" | "Remove" | "Replace" => operation_case(id, row.phase, *row),
            _ => panic!("unknown independent phase {}", row.phase),
        }
        println!(
            "CORE033A_CASE {} {} {} {}",
            id, row.phase, row.status, row.reason
        );
    }
}

#[test]
fn independent_unicode_boundaries_match_actual_pinned_native_offsets() {
    let table = TextOffsets::try_new(UNICODE).unwrap();
    let mut seen = 0;
    for line in BANK.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"offset") {
            continue;
        }
        assert_eq!((fields.len(), fields[1]), (5, "Unicode"));
        let (byte, utf16, egc) = (
            fields[2].parse::<i64>().unwrap(),
            fields[3].parse::<i64>().unwrap(),
            fields[4].parse::<i64>().unwrap(),
        );
        for (unit, value) in [
            (OffsetUnit::Utf8Byte, byte),
            (OffsetUnit::Utf16CodeUnit, utf16),
            (OffsetUnit::GraphemeOrdinal, egc),
        ] {
            let actual = table.resolve(TextOffset::new(unit, value)).unwrap();
            assert_eq!(
                (
                    actual.utf8_byte() as i64,
                    actual.utf16_code_unit() as i64,
                    actual.grapheme_ordinal() as i64
                ),
                (byte, utf16, egc)
            );
        }
        seen += 1;
    }
    assert_eq!(seen, 8);
    assert_eq!(table.boundary_count(), 8);
    for invalid in [2, 4, 8] {
        assert_eq!(
            table.resolve(TextOffset::new(OffsetUnit::Utf8Byte, invalid)),
            Err(OffsetError::NotScalarBoundary)
        );
    }
    for invalid in [11, 14] {
        assert_eq!(
            table.resolve(TextOffset::new(OffsetUnit::Utf8Byte, invalid)),
            Err(OffsetError::NotGraphemeBoundary)
        );
    }
    assert_eq!(
        table.resolve(TextOffset::new(OffsetUnit::Utf16CodeUnit, 5)),
        Err(OffsetError::NotScalarBoundary)
    );
}
