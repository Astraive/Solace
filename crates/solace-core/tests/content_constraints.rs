//! CORE-032 Stage A and private Stage B local tests. Original independent
//! expected-only bank 29,008 bytes SHA256
//! 69e5b78093d94a6765f2c9df8f7372fd366b15f73d0032cef7476d856f1bc69f
//! pinned accepted a77197d9a1c0f0ea928ca5d4db7549618d6012dd.
//! Stage A cases retain their original literals; Stage B invokes the explicit
//! local native owner. No portable schema, codec, or auto-default authority.

use BlockType::{Group, Heading, Paragraph};
use solace_core::content_constraints::{
    CompiledConstraints, Definition, Diagnostic, Phase, Reason, Role, Slot,
};
use solace_core::{
    Revision,
    block_schema::{
        CORE_VALIDATION_PROFILE, DocumentAdmissionError, SchemaBlockInput, SchemaDefinition,
        SchemaError, SchemaIdentity, SchemaRegistry,
    },
    model::{
        Block, BlockId, BlockType, Document, DocumentId, DocumentSnapshot, HeadingLevel, ModelError,
    },
    rich_text::RichText,
};
use std::sync::Arc;

fn names(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).into()).collect()
}

fn slot(allowed: &[&str], min: usize, max: usize, fallback: &[&str]) -> Slot {
    Slot {
        allowed: names(allowed),
        min,
        max,
        fallback: names(fallback),
    }
}

fn role(name: &str, kind: BlockType, nonempty_text: bool, slots: Vec<Slot>) -> Role {
    Role {
        name: name.into(),
        kind,
        nonempty_text,
        slots,
    }
}

fn base() -> Definition {
    Definition {
        root: "Callout".into(),
        roles: vec![
            role(
                "Callout",
                Group,
                false,
                vec![
                    slot(&["Title"], 1, 1, &["Title"]),
                    slot(&["Body"], 1, 1, &["Body"]),
                ],
            ),
            role("Title", Heading, true, vec![]),
            role(
                "Body",
                Group,
                false,
                vec![
                    slot(&["Paragraph"], 1, 8, &["Paragraph"]),
                    slot(&["Nested"], 0, 4, &[]),
                ],
            ),
            role(
                "Nested",
                Group,
                false,
                vec![slot(&["Paragraph"], 1, 8, &["Paragraph"])],
            ),
            role("Paragraph", Paragraph, false, vec![]),
        ],
    }
}

fn rule<'a>(definition: &'a mut Definition, name: &str) -> &'a mut Role {
    definition
        .roles
        .iter_mut()
        .find(|role| role.name == name)
        .unwrap()
}

fn compile_ok(
    label: &str,
    definition: &Definition,
    expanded: usize,
    depth: usize,
) -> CompiledConstraints {
    let compiled = CompiledConstraints::compile(definition)
        .unwrap_or_else(|error| panic!("{label}: {error:?}"));
    assert_eq!(compiled.expanded_max(), expanded, "{label}");
    assert_eq!(compiled.depth(), depth, "{label}");
    println!("CORE032_COMPILE case={label} result=Accepted expanded={expanded} depth={depth}");
    compiled
}

fn compile_bad(
    label: &str,
    definition: &Definition,
    reason: Reason,
    location: Option<(usize, usize)>,
) {
    let err = CompiledConstraints::compile(definition)
        .err()
        .unwrap_or_else(|| panic!("{label}: accepted invalid descriptor"));
    assert_eq!(err.phase, Phase::Compile, "{label}");
    assert_eq!(err.reason, reason, "{label}");
    if let Some((role, slot)) = location {
        assert_eq!((err.role, err.slot), (Some(role), Some(slot)), "{label}");
    }
    assert_eq!(err.preorder, None);
    assert_eq!(err.next_child, None);
    println!("CORE032_COMPILE case={label} result={err:?}");
}

fn base_ordinals(compiled: &CompiledConstraints) {
    for (name, ordinal) in [
        ("Body", 0),
        ("Callout", 1),
        ("Nested", 2),
        ("Paragraph", 3),
        ("Title", 4),
    ] {
        assert_eq!(compiled.ordinal(name), Some(ordinal));
    }
    assert_eq!(compiled.fallback(1, 0), Some(4));
    assert_eq!(compiled.fallback(1, 1), Some(0));
    assert_eq!(compiled.fallback(0, 0), Some(3));
    assert_eq!(compiled.fallback(0, 1), None);
    assert_eq!(compiled.fallback(2, 0), Some(3));
}

#[test]
fn original_role_selection_is_explicit_and_canonical() {
    let mut definition = base();
    base_ordinals(&compile_ok("compile-base", &definition, 47, 4));
    definition.roles.reverse();
    base_ordinals(&compile_ok("compile-permuted", &definition, 47, 4));
}

#[test]
fn malformed_descriptors_fail_with_bounded_typed_reasons() {
    let mut d = base();
    d.roles.push(role("Paragraph", Paragraph, false, vec![]));
    compile_bad("duplicate-role", &d, Reason::DuplicateRole, None);
    for (name, label) in [
        (String::new(), "invalid-role-name-empty"),
        ("é".into(), "invalid-role-name-non-ascii"),
        ("X".repeat(65), "invalid-role-name-65"),
    ] {
        let mut d = base();
        rule(&mut d, "Paragraph").name = name;
        compile_bad(label, &d, Reason::InvalidRoleName, None);
    }
    let mut d = base();
    d.root = "Missing".into();
    compile_bad("unknown-root", &d, Reason::UnknownRole, None);
    let mut d = base();
    rule(&mut d, "Callout").slots[0] = slot(&["Missing"], 1, 1, &["Missing"]);
    compile_bad("unknown-ref", &d, Reason::UnknownRef, Some((1, 0)));
    let mut d = base();
    d.roles.push(role("OtherTitle", Heading, true, vec![]));
    rule(&mut d, "Callout").slots[0] = slot(&["Title", "OtherTitle"], 1, 1, &["Title"]);
    compile_bad("overlap-alternatives", &d, Reason::OverlappingKind, None);
    let mut d = base();
    rule(&mut d, "Callout").slots[1] = slot(&["Body", "Title"], 1, 1, &["Body"]);
    compile_bad("overlap-slots", &d, Reason::OverlappingKind, Some((1, 1)));
    let mut d = base();
    rule(&mut d, "Body").slots[0].min = 2;
    rule(&mut d, "Body").slots[0].max = 1;
    compile_bad(
        "cardinality-min-greater-max",
        &d,
        Reason::InvalidCardinality,
        Some((0, 0)),
    );
    let mut d = base();
    rule(&mut d, "Body").slots[0].max = 33;
    compile_bad(
        "cardinality-max33",
        &d,
        Reason::InvalidCardinality,
        Some((0, 0)),
    );
    let mut d = base();
    rule(&mut d, "Callout").slots[0].fallback.clear();
    compile_bad(
        "missing-required-fallback",
        &d,
        Reason::MissingFallback,
        Some((1, 0)),
    );
    let mut d = base();
    rule(&mut d, "Callout").slots[0].fallback = names(&["Title", "Title"]);
    compile_bad(
        "duplicate-required-fallback",
        &d,
        Reason::AmbiguousFallback,
        Some((1, 0)),
    );
    let mut d = base();
    rule(&mut d, "Callout").slots[0].fallback = names(&["Paragraph"]);
    compile_bad(
        "foreign-required-fallback",
        &d,
        Reason::InvalidFallback,
        Some((1, 0)),
    );
    let mut d = base();
    rule(&mut d, "Body").slots[1].fallback = names(&["Nested"]);
    compile_bad(
        "optional-must-not-specify-fallback",
        &d,
        Reason::InvalidFallback,
        Some((0, 1)),
    );
    let mut d = base();
    rule(&mut d, "Title")
        .slots
        .push(slot(&["Paragraph"], 1, 1, &["Paragraph"]));
    compile_bad("leaf-slots-not-allowed", &d, Reason::InvalidRoleShape, None);
    let mut d = base();
    rule(&mut d, "Body").nonempty_text = true;
    compile_bad("group-text-not-allowed", &d, Reason::InvalidRoleShape, None);
    let mut d = base();
    rule(&mut d, "Nested").slots[0] = slot(&["Callout"], 1, 1, &["Callout"]);
    compile_bad("cycle-reachable", &d, Reason::Cycle, None);
    let mut d = base();
    d.roles.push(role(
        "AExtra",
        Group,
        false,
        vec![slot(&["BExtra"], 1, 1, &["BExtra"])],
    ));
    d.roles.push(role(
        "BExtra",
        Group,
        false,
        vec![slot(&["AExtra"], 1, 1, &["AExtra"])],
    ));
    compile_bad("cycle-unreachable", &d, Reason::Cycle, None);
}

fn independent_leaves(count: usize) -> Definition {
    Definition {
        root: "R00".into(),
        roles: (0..count)
            .map(|index| role(&format!("R{index:02}"), Paragraph, false, vec![]))
            .collect(),
    }
}

fn chain(count: usize) -> Definition {
    Definition {
        root: "R00".into(),
        roles: (0..count)
            .map(|index| {
                let name = format!("R{index:02}");
                if index + 1 == count {
                    role(&name, Paragraph, false, vec![])
                } else {
                    let next = format!("R{:02}", index + 1);
                    role(&name, Group, false, vec![slot(&[&next], 1, 1, &[&next])])
                }
            })
            .collect(),
    }
}

fn expanded(first_max: usize) -> Definition {
    Definition {
        root: "R".into(),
        roles: vec![
            role("R", Group, false, vec![slot(&["B"], 1, first_max, &["B"])]),
            role("B", Group, false, vec![slot(&["C"], 1, 31, &["C"])]),
            role(
                "C",
                Group,
                false,
                vec![slot(&["P"], 1, 32, &["P"]), slot(&["H"], 0, 11, &[])],
            ),
            role("P", Paragraph, false, vec![]),
            role("H", Heading, false, vec![]),
        ],
    }
}

#[test]
fn raw_bounds_precede_semantics_and_maximal_repetition_is_checked() {
    compile_bad(
        "raw-roles-33",
        &independent_leaves(33),
        Reason::RoleLimitExceeded,
        None,
    );
    let d = Definition {
        root: "G".into(),
        roles: vec![
            role("G", Group, false, vec![slot(&["P"], 0, 1, &[]); 9]),
            role("P", Paragraph, false, vec![]),
        ],
    };
    compile_bad("raw-slots-9", &d, Reason::SlotLimitExceeded, None);
    let all: Vec<String> = (1..=17).map(|i| format!("R{i:02}")).collect();
    let mut slots = vec![Slot {
        allowed: all.clone(),
        min: 0,
        max: 1,
        fallback: vec![],
    }];
    slots.extend((0..7).map(|_| Slot {
        allowed: all[..16].to_vec(),
        min: 0,
        max: 1,
        fallback: vec![],
    }));
    assert_eq!(slots.iter().map(|s| s.allowed.len()).sum::<usize>(), 129);
    let mut roles = vec![role("Root", Group, false, slots)];
    roles.extend(all.iter().map(|name| role(name, Paragraph, false, vec![])));
    compile_bad(
        "raw-refs-129",
        &Definition {
            root: "Root".into(),
            roles,
        },
        Reason::ReferenceLimitExceeded,
        None,
    );
    compile_ok("role-cap-exact", &independent_leaves(32), 1, 1);
    compile_ok("depth16", &chain(16), 16, 16);
    compile_bad("depth17", &chain(17), Reason::DepthLimitExceeded, None);
    compile_ok("expanded4096", &expanded(3), 4096, 4);
    compile_bad(
        "expanded5461",
        &expanded(4),
        Reason::ExpansionLimitExceeded,
        None,
    );
}

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn document_id() -> DocumentId {
    DocumentId::new("original-callout-stage-a").unwrap()
}
fn group(value: &str, children: &[&str]) -> Block {
    Block::group(id(value), children.iter().map(|child| id(child)).collect())
}
fn paragraph(value: &str, text: &str) -> Block {
    Block::paragraph(id(value), text.into())
}
fn heading(value: &str, level: u8, text: &str) -> Block {
    Block::heading(id(value), HeadingLevel::new(level).unwrap(), text.into())
}
fn ordinary(roots: &[&str], blocks: Vec<Block>) -> Result<Document, ModelError> {
    Document::try_new(
        document_id(),
        Revision::initial(),
        roots.iter().map(|r| id(r)).collect(),
        blocks,
    )
}

fn same_snapshot(a: &DocumentSnapshot, b: &DocumentSnapshot) {
    assert_eq!(a.document_id(), b.document_id());
    assert_eq!(a.revision(), b.revision());
    assert_eq!(a.root_child_ids(), b.root_child_ids());
    assert_eq!(a.blocks().len(), b.blocks().len());
    for (left, right) in a.blocks().iter().zip(b.blocks()) {
        assert_eq!(left.id(), right.id());
        assert_eq!(left.block_type(), right.block_type());
        assert_eq!(left.properties(), right.properties());
        assert_eq!(left.child_ids(), right.child_ids());
        assert_eq!(left.rich_text(), right.rich_text());
    }
}

type Location = (
    Reason,
    Option<usize>,
    Option<usize>,
    Option<usize>,
    Option<usize>,
);
fn validate_case(
    compiled: &CompiledConstraints,
    label: &str,
    roots: &[&str],
    blocks: Vec<Block>,
    expected: Option<Location>,
) {
    // Every candidate validation case is first a genuinely admitted ordinary
    // snapshot. Refusal is only the candidate validator, not current schema.
    let document = ordinary(roots, blocks).unwrap();
    let prior = document.snapshot();
    let result = compiled.validate(&prior);
    let after = document.snapshot();
    assert!(Arc::ptr_eq(&prior, &after));
    same_snapshot(&prior, &after);
    match expected {
        None => {
            assert_eq!(result, Ok(()), "{label}");
            println!(
                "CORE032_VALIDATE case={label} result=Accepted ordinary_revision=0 unchanged=true"
            );
        }
        Some((reason, role, slot, preorder, next_child)) => {
            let expected = Diagnostic {
                phase: Phase::Validate,
                reason,
                role,
                slot,
                preorder,
                next_child,
            };
            assert_eq!(result, Err(expected), "{label}");
            println!(
                "CORE032_VALIDATE case={label} result={expected:?} ordinary_revision=0 unchanged=true"
            );
        }
    }
}

#[test]
fn independent_literal_ordinary_snapshots_candidate_accept_or_refuse() {
    let compiled = CompiledConstraints::compile(&base()).unwrap();
    validate_case(
        &compiled,
        "minimum-exact",
        &["X0"],
        vec![
            paragraph("P7", "ordinary body"),
            heading("H7", 2, "Title ink"),
            group("G9", &["P7"]),
            group("X0", &["H7", "G9"]),
        ],
        None,
    );
    validate_case(
        &compiled,
        "row-order-independent",
        &["X0"],
        vec![
            group("X0", &["H7", "G9"]),
            group("G9", &["P7"]),
            heading("H7", 2, "Title ink"),
            paragraph("P7", "ordinary body"),
        ],
        None,
    );
    validate_case(
        &compiled,
        "explicit-empty-body-paragraph",
        &["X0"],
        vec![
            paragraph("P7", ""),
            heading("H7", 2, "Title ink"),
            group("G9", &["P7"]),
            group("X0", &["H7", "G9"]),
        ],
        None,
    );
    validate_case(
        &compiled,
        "nested-positive",
        &["X0"],
        vec![
            paragraph("Q8", "nested second"),
            group("N1", &["Q7", "Q8"]),
            heading("H7", 2, "Title ink"),
            paragraph("Q7", "nested first"),
            paragraph("P8", "second body"),
            group("G9", &["P7", "P8", "N1"]),
            group("X0", &["H7", "G9"]),
            paragraph("P7", "ordinary body"),
        ],
        None,
    );
    validate_case(
        &compiled,
        "missing-title",
        &["X0"],
        vec![
            paragraph("P7", "ordinary body"),
            group("G9", &["P7"]),
            group("X0", &["G9"]),
        ],
        Some((
            Reason::MissingRequiredSlot,
            Some(1),
            Some(0),
            Some(0),
            Some(0),
        )),
    );
    validate_case(
        &compiled,
        "swapped-title-body",
        &["X0"],
        vec![
            paragraph("P7", "ordinary body"),
            heading("H7", 2, "Title ink"),
            group("G9", &["P7"]),
            group("X0", &["G9", "H7"]),
        ],
        Some((
            Reason::MissingRequiredSlot,
            Some(1),
            Some(0),
            Some(0),
            Some(0),
        )),
    );
    validate_case(
        &compiled,
        "missing-body",
        &["X0"],
        vec![heading("H7", 2, "Title ink"), group("X0", &["H7"])],
        Some((
            Reason::MissingRequiredSlot,
            Some(1),
            Some(1),
            Some(0),
            Some(1),
        )),
    );
    validate_case(
        &compiled,
        "empty-title",
        &["X0"],
        vec![
            paragraph("P7", "ordinary body"),
            heading("H7", 2, ""),
            group("G9", &["P7"]),
            group("X0", &["H7", "G9"]),
        ],
        Some((Reason::TitleTextRequired, Some(4), None, Some(1), None)),
    );
    validate_case(
        &compiled,
        "empty-body",
        &["X0"],
        vec![
            heading("H7", 2, "Title ink"),
            group("G9", &[]),
            group("X0", &["H7", "G9"]),
        ],
        Some((
            Reason::MissingRequiredSlot,
            Some(0),
            Some(0),
            Some(2),
            Some(0),
        )),
    );
    validate_case(
        &compiled,
        "nested-without-first-body-paragraph",
        &["X0"],
        vec![
            heading("H7", 2, "Title ink"),
            group("G9", &["N1"]),
            group("N1", &["Q7"]),
            paragraph("Q7", "nested"),
            group("X0", &["H7", "G9"]),
        ],
        Some((
            Reason::MissingRequiredSlot,
            Some(0),
            Some(0),
            Some(2),
            Some(0),
        )),
    );
    validate_case(
        &compiled,
        "nested-heading-illegal",
        &["X0"],
        vec![
            heading("H7", 2, "Title ink"),
            heading("H8", 2, "not paragraph"),
            group("G9", &["P7", "N1"]),
            paragraph("P7", "ordinary body"),
            group("N1", &["H8"]),
            group("X0", &["H7", "G9"]),
        ],
        Some((
            Reason::MissingRequiredSlot,
            Some(2),
            Some(0),
            Some(4),
            Some(0),
        )),
    );
    validate_case(
        &compiled,
        "nested-empty-mandatory",
        &["X0"],
        vec![
            heading("H7", 2, "Title ink"),
            group("G9", &["P7", "N1"]),
            paragraph("P7", "ordinary body"),
            group("N1", &[]),
            group("X0", &["H7", "G9"]),
        ],
        Some((
            Reason::MissingRequiredSlot,
            Some(2),
            Some(0),
            Some(4),
            Some(0),
        )),
    );
    validate_case(
        &compiled,
        "body-over-max",
        &["X0"],
        vec![
            heading("H7", 2, "Title ink"),
            group("X0", &["H7", "G9"]),
            group(
                "G9",
                &["P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9"],
            ),
            paragraph("P1", "line 1"),
            paragraph("P2", "line 2"),
            paragraph("P3", "line 3"),
            paragraph("P4", "line 4"),
            paragraph("P5", "line 5"),
            paragraph("P6", "line 6"),
            paragraph("P7", "line 7"),
            paragraph("P8", "line 8"),
            paragraph("P9", "line 9"),
        ],
        Some((
            Reason::CardinalityExceeded,
            Some(0),
            Some(0),
            Some(2),
            Some(8),
        )),
    );
    validate_case(
        &compiled,
        "extra-unexpected-heading",
        &["X0"],
        vec![
            heading("H7", 2, "Title ink"),
            heading("H8", 2, "unexpected after valid body paragraph"),
            group("G9", &["P7", "H8"]),
            paragraph("P7", "ordinary body"),
            group("X0", &["H7", "G9"]),
        ],
        Some((Reason::UnexpectedChild, Some(0), None, Some(2), Some(1))),
    );
    validate_case(
        &compiled,
        "root-kind-mismatch",
        &["X0"],
        vec![paragraph("X0", "not callout")],
        Some((Reason::RootKindMismatch, Some(1), None, Some(0), None)),
    );
    validate_case(
        &compiled,
        "root-count-two",
        &["X0", "P9"],
        vec![
            paragraph("P9", "outside"),
            paragraph("P7", "ordinary body"),
            heading("H7", 2, "Title ink"),
            group("G9", &["P7"]),
            group("X0", &["H7", "G9"]),
        ],
        Some((Reason::RootCount, None, None, None, None)),
    );
    validate_case(
        &compiled,
        "root-count-zero",
        &[],
        vec![],
        Some((Reason::RootCount, None, None, None, None)),
    );
}

#[test]
fn genuine_baseline_constructor_controls_remain_outside_candidate() {
    let good = ordinary(&["P7"], vec![paragraph("P7", "ordinary retained")]).unwrap();
    let before = good.snapshot();
    assert_eq!(
        ordinary(&["P7"], vec![paragraph("P7", "x"), paragraph("P7", "y")]).err(),
        Some(ModelError::DuplicateBlockId)
    );
    println!(
        "CORE032_ORDINARY case=duplicate-ordinary-id result=DuplicateBlockId candidate=Not_run"
    );
    assert_eq!(
        ordinary(
            &["P7"],
            vec![
                paragraph("P7", "ordinary"),
                group("A", &["B"]),
                group("B", &["A"])
            ]
        )
        .err(),
        Some(ModelError::Cycle)
    );
    println!("CORE032_ORDINARY case=ordinary-cycle result=Cycle candidate=Not_run");
    let schema = SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap();
    let malformed = SchemaBlockInput {
        id: id("G"),
        block_type: "group".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new("not group content".into(), vec![]).unwrap()),
    };
    assert_eq!(
        schema
            .admit_document(
                document_id(),
                Revision::initial(),
                vec![id("G")],
                vec![malformed]
            )
            .err(),
        Some(DocumentAdmissionError::Schema(
            SchemaError::InvalidFieldShape
        ))
    );
    println!(
        "CORE032_ORDINARY case=ordinary-group-text result=InvalidFieldShape candidate=Not_run"
    );
    assert!(Arc::ptr_eq(&before, &good.snapshot()));
    assert_eq!(
        before.lookup(&id("P7")).unwrap().text(),
        Some("ordinary retained")
    );
    assert_eq!(before.revision(), Revision::initial());
}

// CORE-032 Stage B, independent literal bank 31,361 bytes SHA256
// 6427e4363f1c92a18c60eb491456c97f9f622c1534b16abff86b8db6de895e1b.
// Deliberately exercise real admitted native authority, not separate model
// simulation. Public ordinary schema is unchanged; full portable scope Hold.
use solace_core::content_constraints::{
    ConstrainedSnapshotView, ConstrainedTransactionSession, ConstraintSessionError,
};
use solace_core::{
    block_deletion::DeletionTarget,
    block_moves::MoveTarget,
    block_schema::{PropertyValue, SchemaBoundSnapshot},
    block_store::Parent,
    change_sets::ChangeSetUnavailable,
    model::BlockProperties,
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionProjection, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, OperationEffect, OutboundGap, TransactionBatch,
        TransactionContext, TransactionError, TransactionOutcome, TransactionSession,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistorySummary, UndoOutcome},
};

fn sb_group(id_value: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(id_value),
        block_type: "group".into(),
        properties: vec![],
        child_ids: children.iter().map(|c| id(c)).collect(),
        text: None,
    }
}
fn sb_text(id_value: &str, text: &str, heading_level: Option<i64>) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(id_value),
        block_type: if heading_level.is_some() {
            "heading"
        } else {
            "paragraph"
        }
        .into(),
        properties: heading_level
            .map(|level| vec![("level".into(), PropertyValue::Integer(level))])
            .unwrap_or_default(),
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}
fn sb_revision(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}
fn sb_admit(with_title: bool, final_state: bool, revision: u64) -> Arc<SchemaBoundSnapshot> {
    // Original bank initial rows deliberately reverse semantic preorder.
    let mut rows = if final_state {
        vec![
            sb_text("R", "next", None),
            sb_group("N", &["R"]),
            sb_text("Q", "nest", None),
            sb_text("P", "body!", None),
            sb_group("B", &["P", "Q", "N"]),
        ]
    } else {
        vec![
            sb_text("Q", "nest", None),
            sb_group("N", &["Q"]),
            sb_text("P", "body", None),
            sb_group("B", &["P", "N"]),
        ]
    };
    if with_title {
        rows.push(sb_text("T", "Title", Some(2)));
        rows.push(sb_group("C", &["T", "B"]));
    } else {
        rows.push(sb_group("C", &["B"]));
    }
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(
            DocumentId::new("original-callout-stage-b").unwrap(),
            sb_revision(revision),
            vec![id("C")],
            rows,
        )
        .unwrap()
        .snapshot()
}
fn sb_compile() -> CompiledConstraints {
    CompiledConstraints::compile(&base()).unwrap()
}
fn sb_move(target: &str, parent: &str, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(target)),
        parent: Parent::Block(id(parent)),
        index,
    }
}
fn sb_replace(target: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte,
        end_byte,
        text: text.into(),
    }
}
fn sb_append(target: &str, byte: i64, text: &str) -> Operation {
    sb_replace(target, byte, byte, text)
}
fn sb_insert(target: &str, parent: &str, index: usize, text: &str) -> Operation {
    Operation::Insert {
        parent: Parent::Block(id(parent)),
        index,
        block: paragraph(target, text),
    }
}
fn sb_delete(target: &str) -> Operation {
    Operation::Delete {
        target: DeletionTarget::Block(id(target)),
    }
}
fn sb_batch(context: TransactionContext, operations: Vec<Operation>) -> TransactionBatch {
    TransactionBatch {
        context,
        operations,
    }
}

type SbRow = (
    &'static str,
    BlockType,
    Option<&'static str>,
    Option<u8>,
    &'static [&'static str],
);
const SB_INITIAL: &[SbRow] = &[
    ("C", Group, None, None, &["T", "B"]),
    ("T", Heading, Some("Title"), Some(2), &[]),
    ("B", Group, None, None, &["P", "N"]),
    ("P", Paragraph, Some("body"), None, &[]),
    ("N", Group, None, None, &["Q"]),
    ("Q", Paragraph, Some("nest"), None, &[]),
];
const SB_FINAL: &[SbRow] = &[
    ("C", Group, None, None, &["T", "B"]),
    ("T", Heading, Some("Title"), Some(2), &[]),
    ("B", Group, None, None, &["P", "Q", "N"]),
    ("P", Paragraph, Some("body!"), None, &[]),
    ("Q", Paragraph, Some("nest"), None, &[]),
    ("N", Group, None, None, &["R"]),
    ("R", Paragraph, Some("next"), None, &[]),
];
const SB_MISSING_TITLE: &[SbRow] = &[
    ("C", Group, None, None, &["B"]),
    ("B", Group, None, None, &["P", "N"]),
    ("P", Paragraph, Some("body"), None, &[]),
    ("N", Group, None, None, &["Q"]),
    ("Q", Paragraph, Some("nest"), None, &[]),
];
const SB_IDS: [&str; 13] = [
    "C", "T", "B", "P", "Q", "N", "R", "S1", "S2", "S3", "S4", "S5", "S6",
];
// S7 is tested explicitly alongside S1..S6 in the cardinality refusal.
fn sb_model(s: &DocumentSnapshot, revision: u64, expected: &[SbRow]) {
    assert_eq!(
        s.document_id(),
        &DocumentId::new("original-callout-stage-b").unwrap()
    );
    assert_eq!(s.revision(), sb_revision(revision));
    assert_eq!(s.root_child_ids(), &[id("C")]);
    assert_eq!(s.blocks().len(), expected.len());
    for (b, &(name, kind, text, level, children)) in s.blocks().iter().zip(expected) {
        assert_eq!(b.id(), &id(name));
        assert_eq!(b.block_type(), kind);
        assert_eq!(b.text(), text);
        let props = level
            .map(|level| BlockProperties::Heading {
                level: HeadingLevel::new(level).unwrap(),
            })
            .unwrap_or(BlockProperties::Empty);
        assert_eq!(b.properties(), props);
        assert_eq!(
            b.child_ids()
                .iter()
                .map(BlockId::as_str)
                .collect::<Vec<_>>(),
            children
        );
        assert!(b.rich_text().is_none_or(|r| r.runs().is_empty()));
    }
}
fn sb_same_context(a: &TransactionContext, b: &TransactionContext) {
    assert!(a.same_lineage(b));
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
}
fn sb_caret(context: &TransactionContext, byte: i64) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        context.clone(),
        id("P"),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        Affinity::After,
    ))
}
fn sb_assert_caret(projection: &SelectionProjection, context: &TransactionContext, byte: u32) {
    sb_same_context(projection.context(), context);
    let SelectionMapping::MappedCaret(caret) = projection.mapping() else {
        panic!("expected actual mapped caret");
    };
    assert_eq!(caret.block_id(), &id("P"));
    let b = caret.boundary();
    assert_eq!(
        (b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal()),
        (byte, byte, byte)
    );
    assert_eq!(caret.affinity(), Affinity::After);
    assert!(!caret.adjusted());
    assert_eq!(caret.last_mechanical_byte(), byte);
}
fn sb_id_names(ids: &[BlockId]) -> Vec<&str> {
    ids.iter().map(BlockId::as_str).collect()
}

struct SbHeld {
    view: ConstrainedSnapshotView,
    context: TransactionContext,
    history: HistorySummary,
    tops: (Option<HistoryGroupInfo>, Option<HistoryGroupInfo>),
    history_rows: Vec<Arc<CommittedTransition>>,
    outbound_rows: Vec<Arc<CommittedTransition>>,
    history_charge: usize,
    outbound_charge: usize,
    history_limits: (Option<Revision>, Option<Revision>),
    outbound_gap: Option<OutboundGap>,
    retired: Vec<bool>,
}
impl SbHeld {
    fn capture(s: &ConstrainedTransactionSession) -> Self {
        let h = s.history_handoffs();
        let o = s.outbound_handoffs();
        Self {
            view: s.view(),
            context: s.context(),
            history: s.history_summary(),
            tops: (s.undo_top(), s.redo_top()),
            history_rows: h.entries().iter().cloned().collect(),
            outbound_rows: o.entries().iter().cloned().collect(),
            history_charge: h.byte_charge(),
            outbound_charge: o.byte_charge(),
            history_limits: (h.barrier(), h.evicted_through()),
            outbound_gap: o.gap(),
            retired: SB_IDS
                .into_iter()
                .chain(["S7"])
                .map(|n| s.is_retired_id(&id(n)))
                .collect(),
        }
    }
    fn assert_unchanged(&self, s: &ConstrainedTransactionSession) {
        let next = s.view();
        assert!(std::ptr::eq(self.view.model(), next.model()));
        same_snapshot(self.view.model(), next.model());
        sb_same_context(&self.context, &s.context());
        assert_eq!(self.history, s.history_summary());
        assert_eq!(self.tops, (s.undo_top(), s.redo_top()));
        let h = s.history_handoffs();
        let o = s.outbound_handoffs();
        assert_eq!(h.byte_charge(), self.history_charge);
        assert_eq!(o.byte_charge(), self.outbound_charge);
        assert_eq!((h.barrier(), h.evicted_through()), self.history_limits);
        assert_eq!(o.gap(), self.outbound_gap);
        assert_eq!(h.entries().len(), self.history_rows.len());
        assert_eq!(o.entries().len(), self.outbound_rows.len());
        for (actual, held) in h.entries().iter().zip(&self.history_rows) {
            assert!(Arc::ptr_eq(actual, held));
        }
        for (actual, held) in o.entries().iter().zip(&self.outbound_rows) {
            assert!(Arc::ptr_eq(actual, held));
        }
        assert_eq!(
            SB_IDS
                .into_iter()
                .chain(["S7"])
                .map(|n| s.is_retired_id(&id(n)))
                .collect::<Vec<_>>(),
            self.retired
        );
    }
}
fn sb_state(s: &ConstrainedTransactionSession, revision: u64, final_shape: bool) {
    sb_model(
        s.view().model(),
        revision,
        if final_shape { SB_FINAL } else { SB_INITIAL },
    );
    assert_eq!(s.context().base_revision, sb_revision(revision));
    assert_eq!(
        s.context().schema_identity,
        SchemaIdentity::new("solace.review-core", 1).unwrap()
    );
    assert_eq!(s.context().validation_profile, CORE_VALIDATION_PROFILE);
    let h = s.history_summary();
    assert_eq!(
        (h.undo_groups, h.redo_groups),
        match revision {
            0 => (0, 0),
            2 => (0, 1),
            _ => (1, 0),
        }
    );
    assert_eq!(
        (h.barrier, h.evicted_through, h.typing_active),
        (None, None, false)
    );
    let top = if revision == 2 {
        s.redo_top()
    } else {
        s.undo_top()
    };
    if revision == 0 {
        assert!(top.is_none() && s.redo_top().is_none());
        assert_eq!(h.logical_bytes, 0);
    } else {
        let top = top.unwrap();
        assert_eq!(
            (top.first_revision, top.last_revision, top.transactions),
            (sb_revision(1), sb_revision(1), 1)
        );
        assert!(top.logical_bytes > 0);
        assert_eq!(h.logical_bytes, top.logical_bytes);
        assert!(if revision == 2 {
            s.undo_top().is_none()
        } else {
            s.redo_top().is_none()
        });
    }
    assert_eq!(s.history_handoffs().entries().len(), revision as usize);
    assert_eq!(s.outbound_handoffs().entries().len(), revision as usize);
    assert!(s.history_handoffs().barrier().is_none());
    assert!(s.history_handoffs().evicted_through().is_none());
    assert!(s.outbound_handoffs().gap().is_none());
    assert_eq!(s.is_retired_id(&id("R")), revision == 2);
    for n in SB_IDS.into_iter().chain(["S7"]).filter(|n| *n != "R") {
        assert!(!s.is_retired_id(&id(n)));
    }
    println!(
        "CORE032B_STATE actual_revision={} undo={} redo={} history={} outbound={} retireR={}",
        u64::from_le_bytes(s.context().base_revision.bridge_v1_bytes()),
        h.undo_groups,
        h.redo_groups,
        s.history_handoffs().entries().len(),
        s.outbound_handoffs().entries().len(),
        s.is_retired_id(&id("R"))
    );
}
fn sb_transition(
    s: &ConstrainedTransactionSession,
    actual: &Arc<CommittedTransition>,
    before: u64,
) {
    assert_eq!(actual.base_revision(), sb_revision(before));
    assert_eq!(actual.revision(), sb_revision(before + 1));
    assert!(actual.context().same_lineage(&s.context()));
    assert!(Arc::ptr_eq(
        actual,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        actual,
        s.outbound_handoffs().entries().back().unwrap()
    ));
}
fn sb_diagnostic((reason, role, slot, preorder, next_child): Location) -> Diagnostic {
    Diagnostic {
        phase: Phase::Validate,
        reason,
        role,
        slot,
        preorder,
        next_child,
    }
}
fn sb_constraint_refused(
    s: &mut ConstrainedTransactionSession,
    label: &str,
    operations: Vec<Operation>,
    expected: Diagnostic,
) {
    let held = SbHeld::capture(s);
    let actual = s.apply(sb_batch(s.context(), operations)).err().unwrap();
    assert_eq!(
        actual,
        ConstraintSessionError::Constraint(expected),
        "{label}"
    );
    held.assert_unchanged(s);
    println!("CORE032B_CASE {label} actual={actual:?} unchanged=true");
}
fn sb_core_refused(
    s: &mut ConstrainedTransactionSession,
    label: &str,
    context: TransactionContext,
    operations: Vec<Operation>,
    expected: (&str, &str, Option<usize>),
) {
    let held = SbHeld::capture(s);
    let actual = s.apply(sb_batch(context, operations)).err().unwrap();
    let ConstraintSessionError::Core(TransactionError::Rejected(diag)) = actual else {
        panic!("{label}: {actual:?}");
    };
    assert_eq!(
        (diag.class(), diag.reason(), diag.operation_index()),
        expected
    );
    held.assert_unchanged(s);
    println!(
        "CORE032B_CASE {label} actual=Core({},{},{:?}) unchanged=true",
        diag.class(),
        diag.reason(),
        diag.operation_index()
    );
}

#[test]
fn final_constraint_owner_uses_real_atomic_driver_and_history() {
    let ordinary = sb_admit(true, false, 0);
    let mut s = ConstrainedTransactionSession::new(Arc::clone(&ordinary), sb_compile()).unwrap();
    sb_state(&s, 0, false);
    let r0 = s.view();
    assert!(std::ptr::eq(r0.model(), ordinary.model()));
    let c0 = s.context();
    let primary = s
        .apply_with_selection(
            sb_batch(
                c0.clone(),
                vec![
                    sb_move("T", "C", 1),
                    sb_move("T", "C", 0),
                    sb_append("P", 4, "!"),
                    sb_insert("R", "N", 1, "next"),
                    sb_move("Q", "B", 1),
                ],
            ),
            sb_caret(&c0, 4),
        )
        .unwrap();
    let c1 = s.context();
    sb_assert_caret(primary.selection(), &c1, 5);
    let TransactionOutcome::Changed(actual) = primary.transaction() else {
        panic!("expected actual changed");
    };
    sb_transition(&s, actual, 0);
    let effects: Vec<_> = actual
        .effects()
        .iter()
        .map(|e| {
            let (kind, row) = match &e.effect {
                OperationEffect::Move { id, .. } => ("Move", id),
                OperationEffect::TextSplice { id, .. } => ("TextSplice", id),
                OperationEffect::Insert { id, .. } => ("Insert", id),
                _ => panic!("unexpected effect"),
            };
            (e.operation_index, kind, row.as_str())
        })
        .collect();
    assert_eq!(
        effects,
        [
            (0, "Move", "T"),
            (1, "Move", "T"),
            (2, "TextSplice", "P"),
            (3, "Insert", "R"),
            (4, "Move", "Q")
        ]
    );
    let compact = actual.change_set().unwrap();
    assert_eq!(
        sb_id_names(compact.affected_block_ids()),
        ["T", "C", "P", "R", "N", "Q", "B"]
    );
    assert!(!compact.root_list_changed());
    assert_eq!(compact.records().count(), 5);
    assert!(actual.history_replay().is_none());
    sb_state(&s, 1, true);
    let r1 = s.view();
    sb_model(r0.model(), 0, SB_INITIAL);
    let group = s.undo_top().unwrap();
    println!("CORE032B_CASE valid-final-command actual=Changed effects={effects:?} caret=5");
    let held = SbHeld::capture(&s);
    let nochange = s
        .apply(sb_batch(
            c1.clone(),
            vec![sb_move("T", "C", 1), sb_move("T", "C", 0)],
        ))
        .unwrap();
    match nochange {
        TransactionOutcome::NoChange { context, revision } => {
            sb_same_context(&context, &c1);
            assert_eq!(revision, sb_revision(1));
        }
        TransactionOutcome::Changed(_) => panic!("net-zero emitted change"),
    }
    held.assert_unchanged(&s);
    println!("CORE032B_CASE net-zero-structural actual=NoChange unchanged=true");
    let missing_title = sb_diagnostic((
        Reason::MissingRequiredSlot,
        Some(1),
        Some(0),
        Some(0),
        Some(0),
    ));
    sb_constraint_refused(
        &mut s,
        "valid-edit-then-final-delete-title",
        vec![sb_append("P", 5, "?"), sb_delete("T")],
        missing_title,
    );
    sb_constraint_refused(
        &mut s,
        "empty-required-title",
        vec![sb_replace("T", 0, 5, "")],
        sb_diagnostic((Reason::TitleTextRequired, Some(4), None, Some(1), None)),
    );
    sb_constraint_refused(
        &mut s,
        "swap-required-title-body",
        vec![sb_move("T", "C", 1)],
        missing_title,
    );
    sb_constraint_refused(
        &mut s,
        "paragraph-after-nested",
        vec![sb_move("P", "B", 2)],
        sb_diagnostic((Reason::UnexpectedChild, Some(0), None, Some(2), Some(2))),
    );
    let extra_names = ["S1", "S2", "S3", "S4", "S5", "S6", "S7"];
    sb_constraint_refused(
        &mut s,
        "ninth-body-paragraph",
        extra_names
            .iter()
            .enumerate()
            .map(|(i, n)| sb_insert(n, "B", i + 2, "extra"))
            .collect(),
        sb_diagnostic((
            Reason::CardinalityExceeded,
            Some(0),
            Some(0),
            Some(2),
            Some(8),
        )),
    );
    for n in extra_names {
        assert!(s.view().model().lookup(&id(n)).is_err());
        assert!(!s.is_retired_id(&id(n)));
    }
    sb_core_refused(
        &mut s,
        "late-core-offset-outside",
        c1.clone(),
        vec![sb_append("P", 5, "?"), sb_append("P", 999, "x")],
        ("invalid-range", "offset-outside-text", Some(1)),
    );
    sb_core_refused(
        &mut s,
        "stale-original-context",
        c0.clone(),
        vec![sb_append("P", 5, "?")],
        ("stale-revision", "base-revision-mismatch", None),
    );
    let foreign =
        ConstrainedTransactionSession::new(sb_admit(true, true, 1), sb_compile()).unwrap();
    let cf = foreign.context();
    assert!(!cf.same_lineage(&c1));
    assert_eq!(
        (
            cf.document_id.clone(),
            cf.base_revision,
            cf.schema_identity.clone(),
            cf.validation_profile.clone()
        ),
        (
            c1.document_id.clone(),
            c1.base_revision,
            c1.schema_identity.clone(),
            c1.validation_profile.clone()
        )
    );
    sb_core_refused(
        &mut s,
        "foreign-same-lexical-owner",
        cf,
        vec![sb_append("P", 5, "?")],
        ("invalid-target", "wrong-document", None),
    );
    held.assert_unchanged(&s);
    sb_model(r0.model(), 0, SB_INITIAL);
    sb_model(r1.model(), 1, SB_FINAL);
    let prior_queue = SbHeld::capture(&s);
    let UndoOutcome::Restored(undo) = s.undo(c1).unwrap() else {
        panic!("expected real undo");
    };
    sb_assert_caret(undo.selection(), &s.context(), 4);
    let TransactionOutcome::Changed(u) = undo.transaction() else {
        panic!("missing replay");
    };
    sb_transition(&s, u, 1);
    assert!(u.effects().is_empty());
    assert_eq!(
        u.change_set().err(),
        Some(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    );
    let j = u.history_replay().unwrap();
    assert_eq!(
        (
            j.direction(),
            j.transaction_count(),
            j.record_count(),
            j.root_touched()
        ),
        (HistoryDirection::Undo, 1, 5, false)
    );
    assert_eq!(
        sb_id_names(j.affected_ids()),
        ["Q", "N", "B", "R", "P", "T", "C"]
    );
    sb_state(&s, 2, false);
    assert_eq!(s.redo_top(), Some(group));
    assert!(Arc::ptr_eq(
        &prior_queue.history_rows[0],
        &s.history_handoffs().entries()[0]
    ));
    assert!(Arc::ptr_eq(
        &prior_queue.outbound_rows[0],
        &s.outbound_handoffs().entries()[0]
    ));
    let r2 = s.view();
    println!(
        "CORE032B_CASE real-undo replay={:?} count={} affected={:?} caret=4",
        j.direction(),
        j.record_count(),
        sb_id_names(j.affected_ids())
    );
    let UndoOutcome::Restored(redo) = s.redo(s.context()).unwrap() else {
        panic!("expected real redo");
    };
    sb_assert_caret(redo.selection(), &s.context(), 5);
    let TransactionOutcome::Changed(d) = redo.transaction() else {
        panic!("missing replay");
    };
    sb_transition(&s, d, 2);
    assert!(d.effects().is_empty());
    assert_eq!(
        d.change_set().err(),
        Some(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    );
    let j = d.history_replay().unwrap();
    assert_eq!(
        (
            j.direction(),
            j.transaction_count(),
            j.record_count(),
            j.root_touched()
        ),
        (HistoryDirection::Redo, 1, 5, false)
    );
    assert_eq!(
        sb_id_names(j.affected_ids()),
        ["T", "C", "P", "N", "R", "Q", "B"]
    );
    sb_state(&s, 3, true);
    assert_eq!(s.undo_top(), Some(group));
    assert!(Arc::ptr_eq(u, &s.history_handoffs().entries()[1]));
    assert!(Arc::ptr_eq(u, &s.outbound_handoffs().entries()[1]));
    sb_model(r0.model(), 0, SB_INITIAL);
    sb_model(r1.model(), 1, SB_FINAL);
    sb_model(r2.model(), 2, SB_INITIAL);
    println!(
        "CORE032B_CASE real-redo replay={:?} count={} affected={:?} caret=5",
        j.direction(),
        j.record_count(),
        sb_id_names(j.affected_ids())
    );
}

#[test]
fn ordinary_routes_remain_default_off_without_constraint_authority() {
    let invalid_for_candidate = sb_admit(false, false, 0);
    sb_model(invalid_for_candidate.model(), 0, SB_MISSING_TITLE);
    let diag = ConstrainedTransactionSession::new(Arc::clone(&invalid_for_candidate), sb_compile())
        .err()
        .unwrap();
    assert_eq!(
        diag,
        sb_diagnostic((
            Reason::MissingRequiredSlot,
            Some(1),
            Some(0),
            Some(0),
            Some(0)
        ))
    );
    sb_model(invalid_for_candidate.model(), 0, SB_MISSING_TITLE);
    println!("CORE032B_CASE ordinary-constructor-default-off actual_constraint_refused={diag:?}");
    let ordinary = sb_admit(true, false, 0);
    let mut session = TransactionSession::new(Arc::clone(&ordinary));
    let result = session
        .apply(sb_batch(session.context(), vec![sb_delete("T")]))
        .unwrap();
    let TransactionOutcome::Changed(actual) = result else {
        panic!("ordinary route changed");
    };
    assert_eq!(actual.revision(), sb_revision(1));
    sb_model(session.snapshot().model(), 1, SB_MISSING_TITLE);
    sb_model(ordinary.model(), 0, SB_INITIAL);
    assert!(session.is_retired_id(&id("T")));
    assert_eq!(session.history_summary().undo_groups, 1);
    println!(
        "CORE032B_CASE ordinary-operation-default-off actual_revision={} retiredT={} groups={}",
        u64::from_le_bytes(actual.revision().bridge_v1_bytes()),
        session.is_retired_id(&id("T")),
        session.history_summary().undo_groups
    );
}

// CORE-032 Stage C original independent bank 29,402 bytes SHA256
// 6ed901f1fa164612e83ed3435f2e351e0bab44dfe1afc4c68eafb84189b8d109.
// Separate fixed schema authority, same known native model/profile. Prior
// Stage A and local Stage B tests above remain intact and distinct.
use solace_core::content_constraints::{NativeCalloutSchema, NativeConstraintAdmissionError};

fn sc_identity() -> SchemaIdentity {
    SchemaIdentity::new("solace.native-callout", 1).unwrap()
}
fn sc_document() -> DocumentId {
    DocumentId::new("original-callout-stage-c").unwrap()
}
fn sc_rows(with_title: bool, final_shape: bool) -> Vec<SchemaBlockInput> {
    let mut rows = vec![sb_group("C", if with_title { &["T", "B"] } else { &["B"] })];
    if with_title {
        rows.push(sb_text("T", "Title", Some(2)));
    }
    if final_shape {
        rows.extend([
            sb_group("B", &["P", "Q", "N"]),
            sb_text("P", "body!", None),
            sb_text("Q", "nest", None),
            sb_group("N", &["R"]),
            sb_text("R", "next", None),
        ]);
    } else {
        rows.extend([
            sb_group("B", &["P", "N"]),
            sb_text("P", "body", None),
            sb_group("N", &["Q"]),
            sb_text("Q", "nest", None),
        ]);
    }
    rows
}
fn sc_admit_native(
    schema: &NativeCalloutSchema,
    rows: Vec<SchemaBlockInput>,
    revision: u64,
) -> Result<ConstrainedTransactionSession, NativeConstraintAdmissionError> {
    schema.admit_session(sc_document(), sb_revision(revision), vec![id("C")], rows)
}
fn sc_admit_ordinary(rows: Vec<SchemaBlockInput>, revision: u64) -> Arc<SchemaBoundSnapshot> {
    SchemaRegistry::new(vec![SchemaDefinition::review_core()])
        .unwrap()
        .bind(
            &SchemaIdentity::new("solace.review-core", 1).unwrap(),
            CORE_VALIDATION_PROFILE,
        )
        .unwrap()
        .admit_document(sc_document(), sb_revision(revision), vec![id("C")], rows)
        .unwrap()
        .snapshot()
}
fn sc_model(s: &DocumentSnapshot, revision: u64, expected: &[SbRow]) {
    assert_eq!(s.document_id(), &sc_document());
    assert_eq!(s.revision(), sb_revision(revision));
    assert_eq!(s.root_child_ids(), &[id("C")]);
    assert_eq!(s.blocks().len(), expected.len());
    for (b, &(name, kind, text, level, children)) in s.blocks().iter().zip(expected) {
        assert_eq!(b.id(), &id(name));
        assert_eq!(b.block_type(), kind);
        assert_eq!(b.text(), text);
        let props = level
            .map(|level| BlockProperties::Heading {
                level: HeadingLevel::new(level).unwrap(),
            })
            .unwrap_or(BlockProperties::Empty);
        assert_eq!(b.properties(), props);
        assert_eq!(sb_id_names(b.child_ids()), children);
        assert!(b.rich_text().is_none_or(|r| r.runs().is_empty()));
    }
}
fn sc_view(view: &ConstrainedSnapshotView, revision: u64, expected: &[SbRow]) {
    assert_eq!(view.schema_identity(), &sc_identity());
    assert_eq!(view.validation_profile(), CORE_VALIDATION_PROFILE);
    sc_model(view.model(), revision, expected);
}
fn sc_state(
    s: &ConstrainedTransactionSession,
    initial: &TransactionContext,
    revision: u64,
    final_shape: bool,
) {
    sc_view(
        &s.view(),
        revision,
        if final_shape { SB_FINAL } else { SB_INITIAL },
    );
    let c = s.context();
    assert!(c.same_lineage(initial));
    assert_eq!(c.document_id, sc_document());
    assert_eq!(c.schema_identity, sc_identity());
    assert_eq!(c.validation_profile, CORE_VALIDATION_PROFILE);
    assert_eq!(c.base_revision, sb_revision(revision));
    let h = s.history_summary();
    assert_eq!(
        (h.undo_groups, h.redo_groups),
        match revision {
            0 => (0, 0),
            2 => (0, 1),
            _ => (1, 0),
        }
    );
    assert_eq!(
        (h.barrier, h.evicted_through, h.typing_active),
        (None, None, false)
    );
    let top = if revision == 2 {
        s.redo_top()
    } else {
        s.undo_top()
    };
    if revision == 0 {
        assert!(top.is_none() && s.redo_top().is_none());
        assert_eq!(h.logical_bytes, 0);
    } else {
        let actual = top.unwrap();
        assert_eq!(
            (
                actual.first_revision,
                actual.last_revision,
                actual.transactions
            ),
            (sb_revision(1), sb_revision(1), 1)
        );
        assert_eq!(h.logical_bytes, actual.logical_bytes);
        assert!(actual.logical_bytes > 0);
        assert!(if revision == 2 {
            s.undo_top().is_none()
        } else {
            s.redo_top().is_none()
        });
    }
    assert_eq!(s.history_handoffs().entries().len(), revision as usize);
    assert_eq!(s.outbound_handoffs().entries().len(), revision as usize);
    assert!(s.history_handoffs().barrier().is_none());
    assert!(s.history_handoffs().evicted_through().is_none());
    assert!(s.outbound_handoffs().gap().is_none());
    assert_eq!(s.is_retired_id(&id("R")), revision == 2);
    for name in SB_IDS.into_iter().chain(["S7"]).filter(|n| *n != "R") {
        assert!(!s.is_retired_id(&id(name)));
    }
    println!(
        "CORE032C_STATE schema={} version={} profile={} revision={} undo={} redo={} history={} outbound={} retireR={}",
        c.schema_identity.id(),
        c.schema_identity.version(),
        c.validation_profile,
        u64::from_le_bytes(c.base_revision.bridge_v1_bytes()),
        h.undo_groups,
        h.redo_groups,
        s.history_handoffs().entries().len(),
        s.outbound_handoffs().entries().len(),
        s.is_retired_id(&id("R"))
    );
}
fn sc_direct_refused(
    schema: &NativeCalloutSchema,
    label: &str,
    rows: Vec<SchemaBlockInput>,
    expected: NativeConstraintAdmissionError,
) {
    let actual = sc_admit_native(schema, rows, 0).err().unwrap();
    assert_eq!(actual, expected, "{label}");
    println!("CORE032C_DIRECT {label} actual={actual:?}");
}
fn sc_constraint_refused(
    s: &mut ConstrainedTransactionSession,
    label: &str,
    ops: Vec<Operation>,
    expected: Diagnostic,
) {
    let held = SbHeld::capture(s);
    let actual = s.apply(sb_batch(s.context(), ops)).err().unwrap();
    assert_eq!(
        actual,
        ConstraintSessionError::Constraint(expected),
        "{label}"
    );
    held.assert_unchanged(s);
    assert_eq!(s.view().schema_identity(), &sc_identity());
    println!("CORE032C_CASE {label} actual={actual:?} unchanged=true");
}
fn sc_core_refused(
    s: &mut ConstrainedTransactionSession,
    label: &str,
    c: TransactionContext,
    expected: (&str, &str, Option<usize>),
    ops: Vec<Operation>,
) {
    let held = SbHeld::capture(s);
    let actual = s.apply(sb_batch(c, ops)).err().unwrap();
    let ConstraintSessionError::Core(TransactionError::Rejected(diag)) = actual else {
        panic!("{label}: {actual:?}")
    };
    assert_eq!(
        (diag.class(), diag.reason(), diag.operation_index()),
        expected
    );
    assert_eq!(diag.profile(), CORE_VALIDATION_PROFILE);
    held.assert_unchanged(s);
    assert_eq!(s.view().schema_identity(), &sc_identity());
    println!(
        "CORE032C_CASE {label} actual=Core({},{},{:?}) unchanged=true",
        diag.class(),
        diag.reason(),
        diag.operation_index()
    );
}
#[test]
fn fixed_native_schema_direct_admission_and_reserved_registry_controls() {
    let schema = NativeCalloutSchema::new().unwrap();
    let missing = sb_diagnostic((
        Reason::MissingRequiredSlot,
        Some(1),
        Some(0),
        Some(0),
        Some(0),
    ));
    sc_direct_refused(
        &schema,
        "native-fixed-missing-title",
        sc_rows(false, false),
        NativeConstraintAdmissionError::Constraint(missing),
    );
    let mut empty = sc_rows(true, false);
    empty[1] = sb_text("T", "", Some(2));
    sc_direct_refused(
        &schema,
        "native-fixed-empty-title",
        empty,
        NativeConstraintAdmissionError::Constraint(sb_diagnostic((
            Reason::TitleTextRequired,
            Some(4),
            None,
            Some(1),
            None,
        ))),
    );
    let mut swapped = sc_rows(true, false);
    swapped[0] = sb_group("C", &["B", "T"]);
    sc_direct_refused(
        &schema,
        "native-fixed-swapped-title-body",
        swapped,
        NativeConstraintAdmissionError::Constraint(missing),
    );
    let mut cap = sc_rows(true, false);
    cap[2] = sb_group(
        "B",
        &["P", "S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "N"],
    );
    for n in ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8"] {
        cap.push(sb_text(n, "extra", None));
    }
    sc_direct_refused(
        &schema,
        "native-fixed-body-overcap",
        cap,
        NativeConstraintAdmissionError::Constraint(sb_diagnostic((
            Reason::CardinalityExceeded,
            Some(0),
            Some(0),
            Some(2),
            Some(8),
        ))),
    );
    let mut unknown = sc_rows(true, false);
    unknown[3].block_type = "unadmitted-type".into();
    sc_direct_refused(
        &schema,
        "native-fixed-ordinary-unknown-block-type",
        unknown,
        NativeConstraintAdmissionError::Ordinary(DocumentAdmissionError::Schema(
            SchemaError::UnknownBlockType,
        )),
    );
    let mut spoof = SchemaDefinition::review_core();
    spoof.identity = sc_identity();
    assert_eq!(
        SchemaRegistry::new(vec![spoof]).err(),
        Some(SchemaError::InvalidSchemaRule)
    );
    println!("CORE032C_DIRECT generic-registry-reserved-identity-spoof actual=InvalidSchemaRule");
    let review = SchemaRegistry::new(vec![SchemaDefinition::review_core()]).unwrap();
    assert_eq!(
        review.bind(&sc_identity(), CORE_VALIDATION_PROFILE).err(),
        Some(SchemaError::UnsupportedSchema)
    );
    println!(
        "CORE032C_DIRECT review-only-registry-fixed-native-bind-refused actual=UnsupportedSchema"
    );
    let ordinary = sc_admit_ordinary(sc_rows(false, false), 0);
    assert_eq!(
        ordinary.schema_identity(),
        &SchemaIdentity::new("solace.review-core", 1).unwrap()
    );
    assert_eq!(ordinary.validation_profile(), CORE_VALIDATION_PROFILE);
    sc_model(ordinary.model(), 0, SB_MISSING_TITLE);
    assert!(ordinary.model().lookup(&id("T")).is_err());
    println!(
        "CORE032C_DIRECT ordinary-admission-still-default-off actual_schema={} missing_title=true",
        ordinary.schema_identity().id()
    );
}
#[test]
fn fixed_native_bound_policy_retained_across_real_candidate_and_replay_mint() {
    let schema = NativeCalloutSchema::new().unwrap();
    let mut s = sc_admit_native(&schema, sc_rows(true, false), 0).unwrap();
    let c0 = s.context();
    sc_state(&s, &c0, 0, false);
    let r0 = s.view();
    drop(schema);
    println!(
        "CORE032C_DIRECT native-fixed-admit-valid actual_schema={} version={} profile={} revision=0 owner_dropped=true",
        r0.schema_identity().id(),
        r0.schema_identity().version(),
        r0.validation_profile()
    );

    let primary = s
        .apply_with_selection(
            sb_batch(
                c0.clone(),
                vec![
                    sb_move("T", "C", 1),
                    sb_move("T", "C", 0),
                    sb_append("P", 4, "!"),
                    sb_insert("R", "N", 1, "next"),
                    sb_move("Q", "B", 1),
                ],
            ),
            sb_caret(&c0, 4),
        )
        .unwrap();
    let c1 = s.context();
    sb_assert_caret(primary.selection(), &c1, 5);
    let TransactionOutcome::Changed(actual) = primary.transaction() else {
        panic!("expected real changed")
    };
    sb_transition(&s, actual, 0);
    sb_same_context(actual.context(), &c0);
    let effects: Vec<_> = actual
        .effects()
        .iter()
        .map(|e| {
            let (kind, row) = match &e.effect {
                OperationEffect::Move { id, .. } => ("Move", id),
                OperationEffect::TextSplice { id, .. } => ("TextSplice", id),
                OperationEffect::Insert { id, .. } => ("Insert", id),
                _ => panic!("unexpected effect"),
            };
            (e.operation_index, kind, row.as_str())
        })
        .collect();
    assert_eq!(
        effects,
        [
            (0, "Move", "T"),
            (1, "Move", "T"),
            (2, "TextSplice", "P"),
            (3, "Insert", "R"),
            (4, "Move", "Q")
        ]
    );
    let compact = actual.change_set().unwrap();
    assert_eq!(
        sb_id_names(compact.affected_block_ids()),
        ["T", "C", "P", "R", "N", "Q", "B"]
    );
    assert!(!compact.root_list_changed());
    assert_eq!(compact.records().count(), 5);
    sc_state(&s, &c0, 1, true);
    sc_view(&r0, 0, SB_INITIAL);
    let r1 = s.view();
    let group = s.undo_top().unwrap();
    println!("CORE032C_CASE valid-final-command actual=Changed effects={effects:?} caret=5");
    let held = SbHeld::capture(&s);
    let nochange = s
        .apply(sb_batch(
            c1.clone(),
            vec![sb_move("T", "C", 1), sb_move("T", "C", 0)],
        ))
        .unwrap();
    match nochange {
        TransactionOutcome::NoChange { context, revision } => {
            sb_same_context(&context, &c1);
            assert_eq!(revision, sb_revision(1));
        }
        TransactionOutcome::Changed(_) => panic!("net-zero emitted"),
    }
    held.assert_unchanged(&s);
    println!("CORE032C_CASE net-zero-structural actual=NoChange unchanged=true");
    let missing = sb_diagnostic((
        Reason::MissingRequiredSlot,
        Some(1),
        Some(0),
        Some(0),
        Some(0),
    ));
    sc_constraint_refused(
        &mut s,
        "valid-edit-then-final-delete-title",
        vec![sb_append("P", 5, "?"), sb_delete("T")],
        missing,
    );
    sc_constraint_refused(
        &mut s,
        "empty-required-title",
        vec![sb_replace("T", 0, 5, "")],
        sb_diagnostic((Reason::TitleTextRequired, Some(4), None, Some(1), None)),
    );
    sc_constraint_refused(
        &mut s,
        "swap-required-title-body",
        vec![sb_move("T", "C", 1)],
        missing,
    );
    sc_constraint_refused(
        &mut s,
        "paragraph-after-nested",
        vec![sb_move("P", "B", 2)],
        sb_diagnostic((Reason::UnexpectedChild, Some(0), None, Some(2), Some(2))),
    );
    let extra = ["S1", "S2", "S3", "S4", "S5", "S6", "S7"];
    sc_constraint_refused(
        &mut s,
        "ninth-body-paragraph",
        extra
            .iter()
            .enumerate()
            .map(|(i, n)| sb_insert(n, "B", i + 2, "extra"))
            .collect(),
        sb_diagnostic((
            Reason::CardinalityExceeded,
            Some(0),
            Some(0),
            Some(2),
            Some(8),
        )),
    );
    for n in extra {
        assert!(s.view().model().lookup(&id(n)).is_err());
        assert!(!s.is_retired_id(&id(n)));
    }
    sc_core_refused(
        &mut s,
        "late-core-offset-outside",
        c1.clone(),
        ("invalid-range", "offset-outside-text", Some(1)),
        vec![sb_append("P", 5, "?"), sb_append("P", 999, "x")],
    );
    sc_core_refused(
        &mut s,
        "stale-original-context",
        c0.clone(),
        ("stale-revision", "base-revision-mismatch", None),
        vec![sb_append("P", 5, "?")],
    );
    let foreign_schema = NativeCalloutSchema::new().unwrap();
    let foreign = sc_admit_native(&foreign_schema, sc_rows(true, true), 1).unwrap();
    let cf = foreign.context();
    assert!(!cf.same_lineage(&c1));
    assert_eq!(
        (
            cf.document_id.clone(),
            cf.schema_identity.clone(),
            cf.validation_profile.clone(),
            cf.base_revision
        ),
        (
            c1.document_id.clone(),
            c1.schema_identity.clone(),
            c1.validation_profile.clone(),
            c1.base_revision
        )
    );
    sc_core_refused(
        &mut s,
        "foreign-same-lexical-owner",
        cf.clone(),
        ("invalid-target", "wrong-document", None),
        vec![sb_append("P", 5, "?")],
    );
    let ordinary = TransactionSession::new(sc_admit_ordinary(sc_rows(true, true), 1));
    let review = ordinary.context();
    assert_eq!(
        (
            review.document_id.clone(),
            review.base_revision,
            review.validation_profile.clone()
        ),
        (
            c1.document_id.clone(),
            c1.base_revision,
            c1.validation_profile.clone()
        )
    );
    assert_ne!(review.schema_identity, c1.schema_identity);
    sc_core_refused(
        &mut s,
        "native-owner-rejects-review-context",
        review,
        ("schema-mismatch", "unsupported-schema", None),
        vec![sb_append("P", 5, "?")],
    );
    // Separate explicit cross-scope attempts, each gets real native refusal.
    sc_core_refused(
        &mut s,
        "native-owner-rejects-foreign-same-schema",
        cf,
        ("invalid-target", "wrong-document", None),
        vec![sb_append("P", 5, "?")],
    );
    sc_core_refused(
        &mut s,
        "native-owner-rejects-stale-context",
        c0.clone(),
        ("stale-revision", "base-revision-mismatch", None),
        vec![sb_append("P", 5, "?")],
    );
    held.assert_unchanged(&s);
    sc_view(&r0, 0, SB_INITIAL);
    sc_view(&r1, 1, SB_FINAL);
    let before = SbHeld::capture(&s);
    let UndoOutcome::Restored(undo) = s.undo(c1).unwrap() else {
        panic!("expected real undo")
    };
    sb_assert_caret(undo.selection(), &s.context(), 4);
    let TransactionOutcome::Changed(u) = undo.transaction() else {
        panic!("missing undo replay")
    };
    sb_transition(&s, u, 1);
    assert_eq!(u.context().schema_identity, sc_identity());
    assert!(u.effects().is_empty());
    assert_eq!(
        u.change_set().err(),
        Some(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    );
    let j = u.history_replay().unwrap();
    assert_eq!(
        (
            j.direction(),
            j.transaction_count(),
            j.record_count(),
            j.root_touched()
        ),
        (HistoryDirection::Undo, 1, 5, false)
    );
    assert_eq!(
        sb_id_names(j.affected_ids()),
        ["Q", "N", "B", "R", "P", "T", "C"]
    );
    sc_state(&s, &c0, 2, false);
    assert_eq!(s.redo_top(), Some(group));
    assert!(Arc::ptr_eq(
        &before.history_rows[0],
        &s.history_handoffs().entries()[0]
    ));
    assert!(Arc::ptr_eq(
        &before.outbound_rows[0],
        &s.outbound_handoffs().entries()[0]
    ));
    let r2 = s.view();
    println!(
        "CORE032C_CASE real-undo replay={:?} count={} affected={:?} caret=4",
        j.direction(),
        j.record_count(),
        sb_id_names(j.affected_ids())
    );
    let UndoOutcome::Restored(redo) = s.redo(s.context()).unwrap() else {
        panic!("expected real redo")
    };
    sb_assert_caret(redo.selection(), &s.context(), 5);
    let TransactionOutcome::Changed(d) = redo.transaction() else {
        panic!("missing redo replay")
    };
    sb_transition(&s, d, 2);
    assert_eq!(d.context().schema_identity, sc_identity());
    assert!(d.effects().is_empty());
    assert_eq!(
        d.change_set().err(),
        Some(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    );
    let j = d.history_replay().unwrap();
    assert_eq!(
        (
            j.direction(),
            j.transaction_count(),
            j.record_count(),
            j.root_touched()
        ),
        (HistoryDirection::Redo, 1, 5, false)
    );
    assert_eq!(
        sb_id_names(j.affected_ids()),
        ["T", "C", "P", "N", "R", "Q", "B"]
    );
    sc_state(&s, &c0, 3, true);
    assert_eq!(s.undo_top(), Some(group));
    assert!(Arc::ptr_eq(u, &s.history_handoffs().entries()[1]));
    assert!(Arc::ptr_eq(u, &s.outbound_handoffs().entries()[1]));
    sc_view(&r0, 0, SB_INITIAL);
    sc_view(&r1, 1, SB_FINAL);
    sc_view(&r2, 2, SB_INITIAL);
    println!(
        "CORE032C_CASE real-redo replay={:?} count={} affected={:?} caret=5",
        j.direction(),
        j.record_count(),
        sb_id_names(j.affected_ids())
    );
}
