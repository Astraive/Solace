//! CORE-032 private Stage A tests only. Original independent expected-only
//! bank 29,008 bytes SHA256
//! 69e5b78093d94a6765f2c9df8f7372fd366b15f73d0032cef7476d856f1bc69f
//! pinned accepted a77197d9a1c0f0ea928ca5d4db7549618d6012dd.
//! Candidate roles are an explicit external selection over an already admitted
//! ordinary immutable snapshot. No custom live model, transaction, codec or
//! auto-default authority; this file alone includes the private candidate.
#[path = "../src/content_constraints.rs"]
mod content_constraints;

use BlockType::{Group, Heading, Paragraph};
use content_constraints::{CompiledConstraints, Definition, Diagnostic, Phase, Reason, Role, Slot};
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
