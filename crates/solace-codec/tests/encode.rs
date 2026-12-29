//! Native known-model portable encoder calibration. The canonical reference
//! is independently authored, not regenerated from the implementation.
use solace_codec::encode::{EncodeTarget, encode_snapshot};
use solace_core::{
    Revision,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaRegistry,
    },
    model::{BlockId, DocumentId},
    rich_text::{Mark, MarkSpan, RichText},
};
use std::sync::Arc;
const EXPECTED: &[u8] = include_bytes!("../../../tests/fixtures/codec/canonical-v1-expected.json");

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn revision(n: usize) -> Revision {
    (0..n).fold(Revision::initial(), |r, _| r.checked_next().unwrap())
}
fn row(
    name: &str,
    kind: &str,
    children: &[&str],
    text: Option<RichText>,
    properties: Vec<(String, PropertyValue)>,
) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: kind.into(),
        properties,
        child_ids: children.iter().map(|name| id(name)).collect(),
        text,
    }
}
fn plain(text: String) -> RichText {
    RichText::try_new(text, vec![]).unwrap()
}
fn admit(
    name: &str,
    n: usize,
    roots: &[&str],
    blocks: Vec<SchemaBlockInput>,
) -> Arc<SchemaBoundSnapshot> {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    SchemaRegistry::new(vec![definition])
        .unwrap()
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap()
        .admit_document(
            DocumentId::new(name).unwrap(),
            revision(n),
            roots.iter().map(|name| id(name)).collect(),
            blocks,
        )
        .unwrap()
        .snapshot()
}
fn sample(n: usize, reversed: bool) -> Arc<SchemaBoundSnapshot> {
    let mut marks = vec![
        MarkSpan::new(4, 19, Mark::Bold),
        MarkSpan::new(15, 19, Mark::Emphasis),
    ];
    if reversed {
        marks.reverse();
    }
    let mut blocks = vec![
        row(
            "P2",
            "paragraph",
            &[],
            Some(
                RichText::try_new("solar".into(), vec![MarkSpan::new(0, 5, Mark::Emphasis)])
                    .unwrap(),
            ),
            vec![],
        ),
        row("G2", "group", &["P2"], None, vec![]),
        row(
            "P1",
            "paragraph",
            &[],
            Some(RichText::try_new("Ae\u{301}👩‍💻אבZ".into(), marks).unwrap()),
            vec![],
        ),
        row(
            "H1",
            "heading",
            &[],
            Some(plain("Notes \"Q\" \\ line\nΔ".into())),
            vec![("level".into(), PropertyValue::Integer(2))],
        ),
        row("G1", "group", &["P1", "G2"], None, vec![]),
    ];
    if reversed {
        blocks.reverse();
    }
    admit("doc-encoder-recovery", n, &["H1", "G1"], blocks)
}
#[test]
fn repeated_nested_known_exact_literal_and_revision_independence() {
    let first = sample(7, false);
    let second = sample(27, true);
    assert_ne!(first.revision(), second.revision());
    assert_eq!(EXPECTED.len(), 939);
    assert!(!EXPECTED.ends_with(b"\n"));
    for model in [&first, &second, &first] {
        assert_eq!(
            encode_snapshot(model, EncodeTarget::v1()).unwrap(),
            EXPECTED
        );
    }
}
