//! CORE028 deterministic original synthetic rich fixture and literal edits.
//! Matches the accepted SQA-S0 rich recipe; no engine output is an expectation.
use super::engine::{
    Revision,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::ChangeRecord,
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId},
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, TransactionBatch, TransactionContext, TransactionSession,
    },
};
use std::{collections::HashMap, sync::Arc};

pub const SIZES: [usize; 3] = [1_000, 10_000, 50_000];
pub const SCENARIOS: [Scenario; 3] = [Scenario::LocalText, Scenario::Move, Scenario::BulkText];
pub const SEED: u64 = 20_261_228;
pub const BULK_COUNT: usize = 32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    LocalText,
    Move,
    BulkText,
}
impl Scenario {
    pub fn label(self) -> &'static str {
        match self {
            Self::LocalText => "local-text",
            Self::Move => "deep-subtree-move",
            Self::BulkText => "bulk-32-text",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        SCENARIOS.into_iter().find(|v| v.label() == s)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Compact,
    FullCopy,
}
impl Arm {
    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::FullCopy => "full-copy",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        [Self::Compact, Self::FullCopy]
            .into_iter()
            .find(|v| v.label() == s)
    }
}
pub fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn gid(i: usize) -> String {
    format!("g{i:02}")
}
fn pid(i: usize) -> String {
    format!("p{i:06}")
}
fn labels(ids: &[BlockId]) -> Vec<&str> {
    ids.iter().map(BlockId::as_str).collect()
}
#[derive(Clone)]
struct Row {
    id: String,
    parent: Option<String>,
    children: Vec<String>,
    text: Option<String>,
    heading: bool,
    bold: Option<(usize, usize)>,
}
#[derive(Clone)]
pub struct Fixture {
    n: usize,
    rows: Vec<Row>,
    roots: Vec<String>,
    anchor: usize,
}
const KNOWN_STATS: [(usize, usize, usize); 3] = [
    (86, 882, 89_628),
    (906, 9_062, 313_800),
    (4_542, 45_426, 1_310_168),
];
impl Fixture {
    pub fn new(n: usize) -> Self {
        let pos = SIZES.iter().position(|x| *x == n).expect("registered size");
        let anchor = (n - 32) / 2;
        let mut rows = vec![];
        for i in 0..32 {
            rows.push(Row {
                id: gid(i),
                parent: if (1..16).contains(&i) {
                    Some(gid(i - 1))
                } else {
                    None
                },
                children: if i < 15 { vec![gid(i + 1)] } else { vec![] },
                text: None,
                heading: false,
                bold: None,
            });
        }
        let roots = std::iter::once(gid(0)).chain((16..32).map(gid)).collect();
        for i in 0..n - 32 {
            let text = match i {
                0 => "x".repeat(65_536),
                1 => "Ae\u{301}👩‍💻אבZ".to_owned(),
                i if i % 11 == 0 => format!("Heading {i:06}"),
                _ => format!("Entry {i:06} seed {SEED}"),
            };
            let heading = i > 1 && i != anchor && i % 11 == 0;
            let bold = if i == 1 {
                Some((4, 15))
            } else if i > 1 && i != anchor && !heading && i % 3 == 0 {
                Some((0, 5))
            } else {
                None
            };
            let name = pid(i);
            rows[i % 32].children.push(name.clone());
            rows.push(Row {
                id: name,
                parent: Some(gid(i % 32)),
                children: vec![],
                text: Some(text),
                heading,
                bold,
            });
        }
        let f = Self {
            n,
            rows,
            roots,
            anchor,
        };
        let stats = (
            f.rows.iter().filter(|r| r.heading).count(),
            f.rows
                .iter()
                .filter(|r| r.text.is_some() && !r.heading)
                .count(),
            f.text_bytes(),
        );
        assert_eq!(
            stats, KNOWN_STATS[pos],
            "exact accepted rich recipe counts/bytes"
        );
        assert_eq!(f.rows[33].text.as_ref().unwrap().len(), 20);
        assert_eq!(f.rows[32].text.as_ref().unwrap().len(), 65_536);
        assert_eq!(f.preorder().iter().map(|(_, depth)| *depth).max(), Some(17));
        f
    }
    pub fn text_bytes(&self) -> usize {
        self.rows
            .iter()
            .filter_map(|r| r.text.as_ref())
            .map(String::len)
            .sum()
    }
    fn preorder(&self) -> Vec<(&Row, usize)> {
        let by_id: HashMap<_, _> = self.rows.iter().map(|r| (r.id.as_str(), r)).collect();
        fn visit<'a>(
            id: &str,
            depth: usize,
            by_id: &HashMap<&str, &'a Row>,
            out: &mut Vec<(&'a Row, usize)>,
        ) {
            let r = by_id[id];
            out.push((r, depth));
            for ch in &r.children {
                visit(ch, depth + 1, by_id, out);
            }
        }
        let mut out = Vec::with_capacity(self.n);
        for root in &self.roots {
            visit(root, 1, &by_id, &mut out);
        }
        assert_eq!(out.len(), self.n);
        out
    }
    pub fn admit(&self) -> Arc<SchemaBoundSnapshot> {
        let rows = self
            .rows
            .iter()
            .map(|r| {
                let text = r.text.as_ref().map(|s| {
                    RichText::try_new(
                        s.clone(),
                        r.bold
                            .map(|(a, b)| vec![MarkSpan::new(a, b, Mark::Bold)])
                            .unwrap_or_default(),
                    )
                    .unwrap()
                });
                SchemaBlockInput {
                    id: id(&r.id),
                    block_type: if text.is_none() {
                        "group"
                    } else if r.heading {
                        "heading"
                    } else {
                        "paragraph"
                    }
                    .into(),
                    properties: if r.heading {
                        vec![("level".into(), PropertyValue::Integer(2))]
                    } else {
                        vec![]
                    },
                    child_ids: r.children.iter().map(|x| id(x)).collect(),
                    text,
                }
            })
            .collect();
        SchemaRegistry::new(vec![SchemaDefinition::review_core()])
            .unwrap()
            .bind(
                &SchemaIdentity::new("solace.review-core", 1).unwrap(),
                CORE_VALIDATION_PROFILE,
            )
            .unwrap()
            .admit_document(
                DocumentId::new(&format!("doc-bench-rich-{}", self.n)).unwrap(),
                Revision::initial().checked_next().unwrap(),
                self.roots.iter().map(|r| id(r)).collect(),
                rows,
            )
            .ok()
            .unwrap()
            .snapshot()
    }
    pub fn verify(&self, s: &SchemaBoundSnapshot, r: Revision) {
        assert_eq!(
            s.model().document_id().as_str(),
            format!("doc-bench-rich-{}", self.n)
        );
        assert_eq!(s.schema_identity().id(), "solace.review-core");
        assert_eq!(s.schema_identity().version(), 1);
        assert_eq!(s.validation_profile(), CORE_VALIDATION_PROFILE);
        assert_eq!(s.revision(), r);
        self.verify_blocks(s.root_child_ids(), s.blocks());
        for (actual, (expected, _)) in s.blocks().iter().zip(self.preorder()) {
            assert_eq!(
                s.model().parent_of(actual.id()).unwrap(),
                &expected
                    .parent
                    .as_ref()
                    .map(|p| Parent::Block(id(p)))
                    .unwrap_or(Parent::Root)
            );
        }
    }
    pub fn verify_blocks(&self, roots: &[BlockId], blocks: &[Block]) {
        assert_eq!(labels(roots), self.roots);
        assert_eq!(blocks.len(), self.n);
        for (actual, (want, _)) in blocks.iter().zip(self.preorder()) {
            assert_eq!(actual.id().as_str(), want.id);
            let kind = if want.text.is_none() {
                BlockType::Group
            } else if want.heading {
                BlockType::Heading
            } else {
                BlockType::Paragraph
            };
            assert_eq!(actual.block_type(), kind, "kind {}", want.id);
            match (want.heading, actual.properties()) {
                (false, BlockProperties::Empty) => {}
                (true, BlockProperties::Heading { level }) => assert_eq!(level.get(), 2),
                _ => panic!("wrong property {}", want.id),
            }
            assert_eq!(
                labels(actual.child_ids()),
                want.children,
                "children {}",
                want.id
            );
            assert_eq!(actual.text(), want.text.as_deref(), "text {}", want.id);
            let runs = actual.rich_text().map(|v| v.runs()).unwrap_or(&[]);
            if let Some((a, b)) = want.bold {
                assert_eq!(runs.len(), 1, "mark count {}", want.id);
                assert_eq!(
                    (
                        runs[0].start_byte(),
                        runs[0].end_byte(),
                        runs[0].marks().iter().collect::<Vec<_>>()
                    ),
                    (a, b, vec![Mark::Bold]),
                    "marks {}",
                    want.id
                );
            } else {
                assert!(runs.is_empty(), "unexpected marks {}", want.id);
            }
        }
    }
    fn edit_indices(&self, scenario: Scenario) -> Vec<usize> {
        match scenario {
            Scenario::LocalText => vec![self.anchor],
            Scenario::Move => vec![],
            Scenario::BulkText => (2..2 + BULK_COUNT).collect(),
        }
    }
    pub fn expected_after(&self, scenario: Scenario) -> Self {
        let mut reference = self.clone();
        match scenario {
            Scenario::Move => {
                assert_eq!(reference.rows[14].children.remove(0), gid(15));
                reference.rows[16].children.insert(0, gid(15));
                reference.rows[15].parent = Some(gid(16));
            }
            _ => {
                for i in self.edit_indices(scenario) {
                    reference.rows[32 + i].text.as_mut().unwrap().push('!');
                }
            }
        }
        reference
    }
    pub fn make_batch(
        &self,
        s: &TransactionSession,
        scenario: Scenario,
    ) -> (TransactionBatch, SelectionRequest) {
        let context = s.context();
        let ops = match scenario {
            Scenario::Move => vec![Operation::Move {
                target: MoveTarget::Block(id("g15")),
                parent: Parent::Block(id("g16")),
                index: 0,
            }],
            _ => self
                .edit_indices(scenario)
                .into_iter()
                .map(|i| {
                    let r = &self.rows[32 + i];
                    let end = r.text.as_ref().unwrap().len() as i64;
                    Operation::ReplaceText {
                        target: id(&r.id),
                        start_byte: end,
                        end_byte: end,
                        text: "!".into(),
                    }
                })
                .collect(),
        };
        let selection = if scenario == Scenario::LocalText {
            let r = &self.rows[32 + self.anchor];
            SelectionRequest::Caret(AnchorRequest::new(
                context.clone(),
                id(&r.id),
                TextOffset::new(OffsetUnit::Utf8Byte, r.text.as_ref().unwrap().len() as i64),
                Affinity::After,
            ))
        } else {
            SelectionRequest::Unrequested
        };
        (
            TransactionBatch {
                context,
                operations: ops,
            },
            selection,
        )
    }
    pub fn verify_selection(&self, scenario: Scenario, mapping: &SelectionMapping) {
        if scenario == Scenario::LocalText {
            let SelectionMapping::MappedCaret(endpoint) = mapping else {
                panic!("missing actual mapped caret");
            };
            let r = &self.rows[32 + self.anchor];
            let expected = (r.text.as_ref().unwrap().len() + 1) as u32;
            assert_eq!(endpoint.block_id().as_str(), r.id);
            assert_eq!(endpoint.byte_offset(), expected);
            assert_eq!(endpoint.boundary().utf16_code_unit(), expected);
            assert_eq!(endpoint.boundary().grapheme_ordinal(), expected);
            assert_eq!(endpoint.affinity(), Affinity::After);
            assert!(!endpoint.adjusted());
        } else {
            assert!(matches!(mapping, SelectionMapping::Unrequested));
        }
    }
    /// Actual compact payload/affected IDs and ordered fact correctness.
    /// Return the observed counters, not an input-derived charge estimate.
    pub fn verify_changes(
        &self,
        scenario: Scenario,
        event: &CommittedTransition,
        base: &TransactionContext,
    ) -> (usize, usize, usize, usize) {
        let view = event.change_set().expect("complete actual compact view");
        assert_eq!(view.check_continuity(base), Ok(()));
        assert_eq!(view.base_revision(), base.base_revision);
        assert_eq!(view.revision(), base.base_revision.checked_next().unwrap());
        assert!(!view.root_list_changed());
        let records: Vec<_> = view.records().collect();
        let affected = labels(view.affected_block_ids());
        let (supplied, patches) = match scenario {
            Scenario::Move => {
                assert_eq!(affected, ["g15", "g14", "g16"]);
                let [
                    ChangeRecord::Move {
                        id: target,
                        old_parent,
                        old_index,
                        new_parent,
                        new_index,
                    },
                ] = records.as_slice()
                else {
                    panic!("wrong move records")
                };
                assert_eq!(target.as_str(), "g15");
                assert_eq!(*old_parent, &Parent::Block(id("g14")));
                assert_eq!(*new_parent, &Parent::Block(id("g16")));
                assert_eq!((*old_index, *new_index), (0, 0));
                (0, 0)
            }
            _ => {
                let edit_indices = self.edit_indices(scenario);
                let expected = edit_indices.iter().map(|i| pid(*i)).collect::<Vec<_>>();
                assert_eq!(affected, expected);
                assert_eq!(records.len(), edit_indices.len());
                let mut bytes = 0;
                let mut runs = 0;
                for (rec, i) in records.iter().zip(edit_indices) {
                    let ChangeRecord::TextSplice {
                        id: target,
                        start_byte,
                        end_byte,
                        inserted_text,
                        mark_adjustments,
                    } = rec
                    else {
                        panic!("wrong text record")
                    };
                    let r = &self.rows[32 + i];
                    let len = r.text.as_ref().unwrap().len();
                    assert_eq!(target.as_str(), r.id);
                    assert_eq!((*start_byte, *end_byte), (len, len));
                    assert_eq!(*inserted_text, "!");
                    assert!(mark_adjustments.is_empty());
                    bytes += inserted_text.len();
                    runs += mark_adjustments.iter().map(|a| a.runs.len()).sum::<usize>();
                }
                (bytes, runs)
            }
        };
        (records.len(), affected.len(), supplied, patches)
    }
}

/// Independently count actual semantic changed rows, including parent
/// relations, not emitted affected-list length. These scenarios preserve
/// total membership; the fixture's full-model checks separately guard it.
pub fn observed_changed_blocks(before: &SchemaBoundSnapshot, after: &SchemaBoundSnapshot) -> usize {
    assert_eq!(before.blocks().len(), after.blocks().len());
    after
        .blocks()
        .iter()
        .filter(|row| {
            let old = before
                .model()
                .lookup(row.id())
                .expect("preserved actual row identity");
            old.block_type() != row.block_type()
                || old.properties() != row.properties()
                || old.child_ids() != row.child_ids()
                || old.rich_text() != row.rich_text()
                || before.model().parent_of(row.id()).unwrap()
                    != after.model().parent_of(row.id()).unwrap()
        })
        .count()
}
pub struct FullCopy {
    pub roots: Vec<BlockId>,
    pub blocks: Vec<Block>,
}
impl FullCopy {
    /// Intentional test-only full-document copy, kept alive for the
    /// measurement. This is not the production compact emitter.
    pub fn take(snapshot: &SchemaBoundSnapshot) -> Self {
        Self {
            roots: snapshot.root_child_ids().to_vec(),
            blocks: snapshot.blocks().to_vec(),
        }
    }
    pub fn payload(&self) -> (usize, usize, usize) {
        (
            self.blocks.len(),
            self.blocks
                .iter()
                .filter_map(Block::text)
                .map(str::len)
                .sum(),
            self.roots.len(),
        )
    }
}
