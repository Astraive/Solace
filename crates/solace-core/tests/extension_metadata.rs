//! CORE-047 independently specified native extension metadata test-first.
//! Exact original expected-only fixture: 42348 bytes, SHA-256
//! 3148736ecf0b249e4ea00f189fa2bd555a0111462e3625faa151887217680d42.
//! Native explicit bound ownership only, not document format or wire support.
//! This initial test deliberately references the as-yet absent native API.
#![cfg(feature = "native-extension-metadata")]
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_insertion::StructuralStage,
    block_moves::MoveTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, DocumentAdmissionError, PropertyRecord, PropertyValue,
        SchemaBlockInput, SchemaBoundSnapshot, SchemaDefinition, SchemaError, SchemaIdentity,
        SchemaRegistry,
    },
    block_store::{LookupError, Parent},
    change_sets::{ChangeRecord, ChangeSetUnavailable},
    extension_metadata::{
        BooleanField, ExtensionMetadataSchema, MetadataNamespace, MetadataRegistryError,
    },
    mark_edits::MarkEditAction,
    model::{Block, BlockId, BlockProperties, BlockType, DocumentId, HeadingLevel},
    projection_budget::{ProjectedTransactionSession, ProjectionAdmissionError, ProjectionBudget},
    property_edits::PropertyChange,
    rich_text::{Mark, MarkSpan, RichText},
    selection_mapping::{
        AnchorRequest, MappedEndpoint, SelectionMapping, SelectionRequest,
        SelectionTransactionOutcome,
    },
    text_offsets::{Affinity, LogicalDirection, OffsetUnit, TextOffset},
    transactions::{
        AppliedCounts, CommittedTransition, Operation, OperationEffect, OutboundGap,
        TransactionBatch, TransactionContext, TransactionError, TransactionOutcome,
        TransactionSession,
    },
    undo::{HistoryDirection, HistoryGroupInfo, HistorySummary, UndoOutcome},
};
use std::{collections::VecDeque, sync::Arc};

const BANK: &str = include_str!("fixtures/extension-metadata-v1.json");
const NEEDS: &str = "ext/astraive.review/needs-check@v2";
const REVIEWED: &str = "ext/astraive.review/reviewed@v1";
const SCHEMA: &str = "solace.native-extension-metadata/ext/astraive.review/needs-check@v2=1;ext/astraive.review/reviewed@v1=0";
const DEFAULTS: &[(&str, bool)] = &[(NEEDS, true), (REVIEWED, false)];
const REVIEWED_TRUE: &[(&str, bool)] = &[(NEEDS, true), (REVIEWED, true)];
fn id(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn rev(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}
fn doc() -> DocumentId {
    DocumentId::new("doc-extension-qa").unwrap()
}
fn ids(s: &[&str]) -> Vec<BlockId> {
    s.iter().map(|s| id(s)).collect()
}
fn plain(text: &str) -> RichText {
    RichText::try_new(text.into(), vec![]).unwrap()
}
fn p_text() -> RichText {
    RichText::try_new(
        "Aé🙂Z".into(),
        vec![
            MarkSpan::new(0, 3, Mark::Bold),
            MarkSpan::new(3, 7, Mark::Emphasis),
        ],
    )
    .unwrap()
}
fn field(name: &str, version: u16, default: bool) -> BooleanField {
    BooleanField {
        name: name.into(),
        version,
        default,
    }
}
fn namespace(name: &str, fields: Vec<BooleanField>) -> MetadataNamespace {
    MetadataNamespace {
        namespace: name.into(),
        fields,
    }
}
fn schema_with_reviewed(default: bool) -> ExtensionMetadataSchema {
    ExtensionMetadataSchema::compile(vec![namespace(
        "astraive.review",
        vec![field("reviewed", 1, default), field("needs-check", 2, true)],
    )])
    .ok()
    .unwrap()
}
fn schema() -> ExtensionMetadataSchema {
    schema_with_reviewed(false)
}
fn props(key: &str, value: PropertyValue) -> PropertyRecord {
    vec![(key.into(), value)]
}
fn boolean(key: &str, value: bool) -> PropertyRecord {
    props(key, PropertyValue::Boolean(value))
}
fn input(
    name: &str,
    ty: &str,
    props: PropertyRecord,
    children: &[&str],
    text: Option<RichText>,
) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: ty.into(),
        properties: props,
        child_ids: ids(children),
        text,
    }
}
fn rows(
    p: PropertyRecord,
    h: PropertyRecord,
    g: PropertyRecord,
    u: PropertyRecord,
    adjacent: bool,
) -> Vec<SchemaBlockInput> {
    let mut result = vec![
        input("U", "paragraph", u, &[], Some(plain("Side"))),
        input("H", "heading", h, &[], Some(plain("Title"))),
        input("P", "paragraph", p, &[], Some(p_text())),
        input(
            "G",
            "group",
            g,
            if adjacent {
                &["P", "R", "H"]
            } else {
                &["P", "H"]
            },
            None,
        ),
    ];
    if adjacent {
        result.push(input(
            "R",
            "paragraph",
            vec![
                (NEEDS.into(), PropertyValue::Boolean(true)),
                (REVIEWED.into(), PropertyValue::Boolean(false)),
            ],
            &[],
            Some(plain("new")),
        ));
    }
    result
}
fn standard_rows(p: PropertyRecord, adjacent: bool) -> Vec<SchemaBlockInput> {
    rows(
        p,
        props("level", PropertyValue::Integer(2)),
        vec![],
        boolean(REVIEWED, true),
        adjacent,
    )
}
fn native_snapshot(s: &ExtensionMetadataSchema, adjacent: bool) -> Arc<SchemaBoundSnapshot> {
    s.admit_snapshot(
        doc(),
        rev(0),
        ids(&["G", "U"]),
        standard_rows(vec![], adjacent),
    )
    .ok()
    .unwrap()
}
fn native(s: &ExtensionMetadataSchema, adjacent: bool) -> TransactionSession {
    TransactionSession::new(native_snapshot(s, adjacent))
}
fn ordinary(p: PropertyRecord) -> Result<Arc<SchemaBoundSnapshot>, DocumentAdmissionError> {
    let d = SchemaDefinition::review_core();
    let i = d.identity.clone();
    let registry = SchemaRegistry::new(vec![d]).unwrap();
    registry
        .bind(&i, CORE_VALIDATION_PROFILE)
        .unwrap()
        .admit_document(
            doc(),
            rev(0),
            ids(&["G", "U"]),
            rows(
                p,
                props("level", PropertyValue::Integer(2)),
                vec![],
                vec![],
                false,
            ),
        )
        .map(|d| d.snapshot())
}
fn flags(block: &Block) -> Vec<(&str, bool)> {
    block
        .extension_metadata()
        .iter()
        .map(|entry| (entry.key(), entry.value()))
        .collect()
}
fn assert_flags(block: &Block, expected: &[(&str, bool)]) {
    assert_eq!(flags(block), expected);
}
fn registry_refusal(label: &str, input: Vec<MetadataNamespace>, expected: MetadataRegistryError) {
    assert_eq!(
        ExtensionMetadataSchema::compile(input).err(),
        Some(expected),
        "{label}"
    );
    println!("CORE047_REGISTRY {label} refused {expected:?}");
}
fn registry_positive(
    label: &str,
    input: Vec<MetadataNamespace>,
    identity: &str,
    expected: Option<&[(&str, bool)]>,
) {
    let s = ExtensionMetadataSchema::compile(input).ok().unwrap();
    assert_eq!(s.identity().id(), identity);
    assert_eq!(s.identity().version(), 1);
    if let Some(expected) = expected {
        let p = s.paragraph(id("P"), p_text(), vec![]).ok().unwrap();
        assert_flags(&p, expected);
    }
    println!("CORE047_REGISTRY {label} admitted {identity}");
}
#[test]
fn native_registry_exact_finite_identity_and_refusals() {
    assert_eq!(BANK.len(), 42348);
    registry_positive(
        "valid-unsorted",
        vec![namespace(
            "astraive.review",
            vec![field("reviewed", 1, false), field("needs-check", 2, true)],
        )],
        "solace.native-extension-metadata/ext/astraive.review/needs-check@v2=1;ext/astraive.review/reviewed@v1=0",
        Some(&[
            ("ext/astraive.review/needs-check@v2", true),
            ("ext/astraive.review/reviewed@v1", false),
        ]),
    );
    registry_positive(
        "reorder-exact-same",
        vec![namespace(
            "astraive.review",
            vec![field("needs-check", 2, true), field("reviewed", 1, false)],
        )],
        "solace.native-extension-metadata/ext/astraive.review/needs-check@v2=1;ext/astraive.review/reviewed@v1=0",
        Some(&[
            ("ext/astraive.review/needs-check@v2", true),
            ("ext/astraive.review/reviewed@v1", false),
        ]),
    );
    registry_positive(
        "different-default-distinct-identity",
        vec![namespace(
            "astraive.review",
            vec![field("needs-check", 2, true), field("reviewed", 1, true)],
        )],
        "solace.native-extension-metadata/ext/astraive.review/needs-check@v2=1;ext/astraive.review/reviewed@v1=1",
        Some(&[
            ("ext/astraive.review/needs-check@v2", true),
            ("ext/astraive.review/reviewed@v1", true),
        ]),
    );
    registry_positive(
        "different-version-distinct-identity",
        vec![namespace(
            "astraive.review",
            vec![field("needs-check", 2, true), field("reviewed", 3, false)],
        )],
        "solace.native-extension-metadata/ext/astraive.review/needs-check@v2=1;ext/astraive.review/reviewed@v3=0",
        None,
    );
    registry_refusal("empty", vec![], MetadataRegistryError::EmptyRegistry);
    registry_refusal(
        "five-fields",
        vec![namespace(
            "astraive.review",
            vec![
                field("needs-check", 2, true),
                field("reviewed", 1, false),
                field("extra-a", 1, true),
                field("extra-b", 1, false),
                field("extra-c", 1, false),
            ],
        )],
        MetadataRegistryError::FieldLimit,
    );
    registry_refusal(
        "duplicate-namespace",
        vec![
            namespace("astraive.review", vec![field("needs-check", 2, true)]),
            namespace("astraive.review", vec![field("reviewed", 1, false)]),
        ],
        MetadataRegistryError::DuplicateNamespace,
    );
    registry_refusal(
        "duplicate-field",
        vec![namespace(
            "astraive.review",
            vec![field("reviewed", 1, false), field("reviewed", 1, false)],
        )],
        MetadataRegistryError::DuplicateField,
    );
    registry_refusal(
        "same-name-different-version",
        vec![namespace(
            "astraive.review",
            vec![field("reviewed", 1, false), field("reviewed", 2, false)],
        )],
        MetadataRegistryError::DuplicateField,
    );
    registry_refusal(
        "reserved-solace.review",
        vec![namespace(
            "solace.review",
            vec![field("reviewed", 1, false)],
        )],
        MetadataRegistryError::ReservedNamespace,
    );
    registry_refusal(
        "reserved-core.review",
        vec![namespace("core.review", vec![field("reviewed", 1, false)])],
        MetadataRegistryError::ReservedNamespace,
    );
    registry_refusal(
        "reserved-host.review",
        vec![namespace("host.review", vec![field("reviewed", 1, false)])],
        MetadataRegistryError::ReservedNamespace,
    );
    registry_refusal(
        "reserved-system.review",
        vec![namespace(
            "system.review",
            vec![field("reviewed", 1, false)],
        )],
        MetadataRegistryError::ReservedNamespace,
    );
    registry_refusal(
        "invalid-namespace-0",
        vec![namespace(
            "Astraive.review",
            vec![field("reviewed", 1, false)],
        )],
        MetadataRegistryError::InvalidNamespace,
    );
    registry_refusal(
        "invalid-namespace-1",
        vec![namespace(
            "astraive..review",
            vec![field("reviewed", 1, false)],
        )],
        MetadataRegistryError::InvalidNamespace,
    );
    registry_refusal(
        "invalid-namespace-2",
        vec![namespace(
            "astraive/review",
            vec![field("reviewed", 1, false)],
        )],
        MetadataRegistryError::InvalidNamespace,
    );
    registry_refusal(
        "invalid-namespace-3",
        vec![namespace(
            "astraive.review!",
            vec![field("reviewed", 1, false)],
        )],
        MetadataRegistryError::InvalidNamespace,
    );
    registry_refusal(
        "invalid-namespace-4",
        vec![namespace("", vec![field("reviewed", 1, false)])],
        MetadataRegistryError::InvalidNamespace,
    );
    registry_refusal(
        "invalid-field-0",
        vec![namespace(
            "astraive.review",
            vec![field("Reviewed", 1, false)],
        )],
        MetadataRegistryError::InvalidFieldName,
    );
    registry_refusal(
        "invalid-field-1",
        vec![namespace(
            "astraive.review",
            vec![field("review_ed", 1, false)],
        )],
        MetadataRegistryError::InvalidFieldName,
    );
    registry_refusal(
        "invalid-field-2",
        vec![namespace(
            "astraive.review",
            vec![field("review/ed", 1, false)],
        )],
        MetadataRegistryError::InvalidFieldName,
    );
    registry_refusal(
        "invalid-field-3",
        vec![namespace(
            "astraive.review",
            vec![field("review@v1", 1, false)],
        )],
        MetadataRegistryError::InvalidFieldName,
    );
    registry_refusal(
        "invalid-field-4",
        vec![namespace("astraive.review", vec![field("", 1, false)])],
        MetadataRegistryError::InvalidFieldName,
    );
    registry_refusal(
        "zero-version",
        vec![namespace(
            "astraive.review",
            vec![field("reviewed", 0, false)],
        )],
        MetadataRegistryError::InvalidVersion,
    );
    registry_refusal(
        "identity-limit",
        vec![namespace(
            "astraive.review",
            vec![
                field(
                    "flag-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    1,
                    false,
                ),
                field(
                    "flag-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                    1,
                    false,
                ),
                field(
                    "flag-ccccccccccccccccccccccccccccccccccccccccccccc",
                    1,
                    false,
                ),
                field(
                    "flag-ddddddddddddddddddddddddddddddddddddddddddddd",
                    1,
                    false,
                ),
            ],
        )],
        MetadataRegistryError::IdentityLimit,
    );
}

type ParagraphWitness<'a> = (&'a str, u8, &'a [(&'a str, bool)]);

fn assert_model(
    snapshot: &SchemaBoundSnapshot,
    revision: u64,
    roots: &[&str],
    preorder: &[&str],
    group_children: &[&str],
    p: Option<ParagraphWitness<'_>>,
    r: bool,
) {
    assert_eq!(snapshot.revision(), rev(revision));
    assert_eq!(snapshot.model().document_id(), &doc());
    assert_eq!(snapshot.schema_identity().id(), SCHEMA);
    assert_eq!(snapshot.schema_identity().version(), 1);
    assert_eq!(snapshot.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(snapshot.root_child_ids(), ids(roots));
    assert_eq!(
        snapshot
            .blocks()
            .iter()
            .map(|b| b.id().as_str())
            .collect::<Vec<_>>(),
        preorder
    );
    let g = snapshot.model().lookup(&id("G")).unwrap();
    assert_eq!(g.block_type(), BlockType::Group);
    assert_eq!(g.properties(), BlockProperties::Empty);
    assert_eq!(g.child_ids(), ids(group_children));
    assert_eq!(g.text(), None);
    assert_flags(g, &[]);
    let h = snapshot.model().lookup(&id("H")).unwrap();
    assert_eq!(h.block_type(), BlockType::Heading);
    assert_eq!(
        h.properties(),
        BlockProperties::Heading {
            level: HeadingLevel::new(2).unwrap()
        }
    );
    assert_eq!(h.rich_text(), Some(&plain("Title")));
    assert!(h.child_ids().is_empty());
    assert_flags(h, &[]);
    let u = snapshot.model().lookup(&id("U")).unwrap();
    assert_eq!(u.block_type(), BlockType::Paragraph);
    assert_eq!(u.properties(), BlockProperties::Empty);
    assert_eq!(u.rich_text(), Some(&plain("Side")));
    assert!(u.child_ids().is_empty());
    assert_flags(u, REVIEWED_TRUE);
    if let Some((text, mark_case, expected_flags)) = p {
        let p = snapshot.model().lookup(&id("P")).unwrap();
        assert_eq!(p.block_type(), BlockType::Paragraph);
        assert_eq!(p.properties(), BlockProperties::Empty);
        assert_eq!(p.text(), Some(text));
        assert!(p.child_ids().is_empty());
        assert_flags(p, expected_flags);
        let mut expected = vec![(0, 3, vec![Mark::Bold]), (3, 7, vec![Mark::Emphasis])];
        if mark_case == 1 {
            expected[1].2 = vec![Mark::Bold, Mark::Emphasis];
        }
        let actual = p
            .rich_text()
            .unwrap()
            .runs()
            .iter()
            .map(|run| {
                (
                    run.start_byte(),
                    run.end_byte(),
                    run.marks().iter().collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        assert_eq!(
            snapshot.model().parent_of(&id("P")).unwrap(),
            &if roots.contains(&"P") {
                Parent::Root
            } else {
                Parent::Block(id("G"))
            }
        );
    } else {
        assert!(matches!(
            snapshot.model().lookup(&id("P")),
            Err(LookupError::UnknownBlock)
        ));
    }
    if r {
        let b = snapshot.model().lookup(&id("R")).unwrap();
        assert_eq!(b.block_type(), BlockType::Paragraph);
        assert_eq!(b.properties(), BlockProperties::Empty);
        assert_eq!(b.rich_text(), Some(&plain("new")));
        assert_flags(b, DEFAULTS);
        assert!(b.child_ids().is_empty());
        assert_eq!(
            snapshot.model().parent_of(&id("R")).unwrap(),
            &Parent::Block(id("G"))
        );
    } else {
        assert!(matches!(
            snapshot.model().lookup(&id("R")),
            Err(LookupError::UnknownBlock)
        ));
    }
    assert_eq!(snapshot.model().parent_of(&id("G")).unwrap(), &Parent::Root);
    assert_eq!(snapshot.model().parent_of(&id("U")).unwrap(), &Parent::Root);
    assert_eq!(
        snapshot.model().parent_of(&id("H")).unwrap(),
        &Parent::Block(id("G"))
    );
    println!("CORE047_STATE r={revision} roots={roots:?} preorder={preorder:?} P={p:?}");
}
fn standard_model(snapshot: &SchemaBoundSnapshot, revision: u64, expected: &[(&str, bool)]) {
    assert_model(
        snapshot,
        revision,
        &["G", "U"],
        &["G", "P", "H", "U"],
        &["P", "H"],
        Some(("Aé🙂Z", 0, expected)),
        false,
    );
}
fn counts(snapshot: Arc<SchemaBoundSnapshot>, expected: AppliedCounts) {
    let stage = StructuralStage::from_snapshot(snapshot).unwrap();
    assert_eq!(
        AppliedCounts {
            live_blocks: stage.live_block_count(),
            text_bytes: stage.total_text_bytes(),
            property_bytes: stage.total_property_bytes()
        },
        expected
    );
}
fn admission_refusal(
    label: &str,
    s: &ExtensionMetadataSchema,
    input: Vec<SchemaBlockInput>,
    e: SchemaError,
) {
    assert_eq!(
        s.admit_snapshot(doc(), rev(0), ids(&["G", "U"]), input)
            .err(),
        Some(DocumentAdmissionError::Schema(e))
    );
    println!("CORE047_ADMISSION {label} refused {e:?}");
}
#[test]
fn native_admission_defaults_exact_order_and_legacy_boundaries() {
    let s = schema();
    assert_eq!(s.identity().id(), SCHEMA);
    let initial = native_snapshot(&s, false);
    standard_model(&initial, 0, DEFAULTS);
    counts(
        initial.clone(),
        AppliedCounts {
            live_blocks: 4,
            text_bytes: 17,
            property_bytes: 157,
        },
    );
    println!("CORE047_ADMISSION default-materialization propertyBytes=157");
    for (label, p, expected) in [
        (
            "explicit-order-canonical",
            vec![
                (
                    "ext/astraive.review/reviewed@v1".into(),
                    PropertyValue::Boolean(false),
                ),
                (
                    "ext/astraive.review/needs-check@v2".into(),
                    PropertyValue::Boolean(true),
                ),
            ],
            DEFAULTS,
        ),
        (
            "explicit-false-not-missing-default",
            vec![(
                "ext/astraive.review/needs-check@v2".into(),
                PropertyValue::Boolean(false),
            )],
            &[(NEEDS, false), (REVIEWED, false)] as &[(&str, bool)],
        ),
    ] {
        let snapshot = s
            .admit_snapshot(doc(), rev(0), ids(&["G", "U"]), standard_rows(p, false))
            .ok()
            .unwrap();
        standard_model(&snapshot, 0, expected);
        println!("CORE047_ADMISSION {label} {expected:?}");
    }
    admission_refusal(
        "wrong-property-type",
        &s,
        standard_rows(
            vec![(
                "ext/astraive.review/reviewed@v1".into(),
                PropertyValue::Integer(1),
            )],
            false,
        ),
        SchemaError::InvalidProperty,
    );
    admission_refusal(
        "duplicate-property-key",
        &s,
        standard_rows(
            vec![
                (
                    "ext/astraive.review/reviewed@v1".into(),
                    PropertyValue::Boolean(true),
                ),
                (
                    "ext/astraive.review/reviewed@v1".into(),
                    PropertyValue::Boolean(false),
                ),
            ],
            false,
        ),
        SchemaError::DuplicatePropertyKey,
    );
    admission_refusal(
        "unknown-key",
        &s,
        standard_rows(
            vec![(
                "ext/other.review/reviewed@v1".into(),
                PropertyValue::Boolean(true),
            )],
            false,
        ),
        SchemaError::InvalidProperty,
    );
    admission_refusal(
        "group-forbidden",
        &s,
        rows(
            vec![],
            props("level", PropertyValue::Integer(2)),
            boolean(REVIEWED, true),
            boolean(REVIEWED, true),
            false,
        ),
        SchemaError::InvalidProperty,
    );
    admission_refusal(
        "heading-forbidden",
        &s,
        rows(
            vec![],
            vec![
                ("level".into(), PropertyValue::Integer(2)),
                (
                    "ext/astraive.review/reviewed@v1".into(),
                    PropertyValue::Boolean(true),
                ),
            ],
            vec![],
            boolean(REVIEWED, true),
            false,
        ),
        SchemaError::InvalidProperty,
    );
    let legacy = ordinary(vec![]).unwrap();
    assert_eq!(legacy.schema_identity().id(), "solace.review-core");
    assert_eq!(legacy.schema_identity().version(), 1);
    assert_eq!(legacy.model().document_id(), &doc());
    assert_eq!(legacy.revision(), rev(0));
    assert_eq!(legacy.root_child_ids(), ids(&["G", "U"]));
    for (block, name) in legacy.blocks().iter().zip(["G", "P", "H", "U"]) {
        assert_eq!(block.id(), &id(name));
        assert_flags(block, &[]);
    }
    assert_eq!(legacy.blocks()[1].rich_text(), Some(&p_text()));
    counts(
        legacy,
        AppliedCounts {
            live_blocks: 4,
            text_bytes: 17,
            property_bytes: 19,
        },
    );
    println!("CORE047_ADMISSION ordinary-review-core-no-materialization propertyBytes=19");
    assert_eq!(
        ordinary(boolean(REVIEWED, true)).err(),
        Some(DocumentAdmissionError::Schema(SchemaError::InvalidProperty))
    );
    println!("CORE047_ADMISSION ordinary-review-core-does-not-admit-native-keys refused");
    let mut forged = SchemaDefinition::review_core();
    forged.identity = SchemaIdentity::new(SCHEMA, 1).unwrap();
    assert_eq!(
        SchemaRegistry::new(vec![forged]).err(),
        Some(SchemaError::InvalidSchemaRule)
    );
    println!("CORE047_ADMISSION generic-registry-reserved-identity-spoof refused");
    assert_eq!(
        ProjectedTransactionSession::new(initial, ProjectionBudget::new(1_000_000, 1, 1, 1, 1, 1))
            .err(),
        Some(ProjectionAdmissionError::UnsupportedProjection)
    );
    println!("CORE047_ADMISSION legacy-projected-owner refused");
}
fn set(key: &str, value: PropertyValue) -> PropertyChange {
    PropertyChange::Set {
        key: key.into(),
        value,
    }
}
fn update(target: &str, patch: Vec<PropertyChange>) -> Operation {
    Operation::UpdateProperties {
        target: id(target),
        patch,
    }
}
fn reviewed(value: bool) -> Operation {
    update("P", vec![set(REVIEWED, PropertyValue::Boolean(value))])
}
fn range(c: &TransactionContext) -> SelectionRequest {
    let anchor = AnchorRequest::new(
        c.clone(),
        id("P"),
        TextOffset::new(OffsetUnit::Utf8Byte, 7),
        Affinity::Before,
    );
    let focus = AnchorRequest::new(
        c.clone(),
        id("P"),
        TextOffset::new(OffsetUnit::Utf8Byte, 1),
        Affinity::After,
    );
    SelectionRequest::Range { anchor, focus }
}
fn submit(
    owner: &mut TransactionSession,
    operations: Vec<Operation>,
    selection: SelectionRequest,
) -> Result<SelectionTransactionOutcome, TransactionError> {
    let context = owner.context();
    owner.apply_with_selection(
        TransactionBatch {
            context,
            operations,
        },
        selection,
    )
}
fn context_same(a: &TransactionContext, b: &TransactionContext) {
    assert_eq!(a.document_id, b.document_id);
    assert_eq!(a.base_revision, b.base_revision);
    assert_eq!(a.schema_identity, b.schema_identity);
    assert_eq!(a.validation_profile, b.validation_profile);
    assert!(a.same_lineage(b));
}
fn actual_endpoint(ep: &MappedEndpoint, triple: [u32; 3], affinity: Affinity) {
    let b = ep.boundary();
    assert_eq!(
        [b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal()],
        triple
    );
    assert_eq!(ep.block_id(), &id("P"));
    assert_eq!(ep.affinity(), affinity);
    assert!(!ep.adjusted());
    assert_eq!(ep.last_mechanical_byte(), triple[0]);
}
fn actual_selection(result: &SelectionTransactionOutcome, owner: &TransactionSession) {
    context_same(result.selection().context(), &owner.context());
    let SelectionMapping::MappedRange(r) = result.selection().mapping() else {
        panic!("actual mapped range required")
    };
    assert_eq!(r.direction(), LogicalDirection::Backward);
    actual_endpoint(r.anchor(), [7, 4, 3], Affinity::Before);
    actual_endpoint(r.focus(), [1, 1, 1], Affinity::After);
    println!("CORE047_SELECTION backward anchor=7/4/3 before focus=1/1/1 after");
}
fn changed(result: &SelectionTransactionOutcome, n: u64) -> &Arc<CommittedTransition> {
    let TransactionOutcome::Changed(t) = result.transaction() else {
        panic!("expected actual Changed")
    };
    assert_eq!(t.base_revision(), rev(n - 1));
    assert_eq!(t.revision(), rev(n));
    t
}
fn queues(owner: &TransactionSession, transitions: &[&Arc<CommittedTransition>], charge: usize) {
    assert_eq!(owner.history_handoffs().entries().len(), transitions.len());
    assert_eq!(owner.outbound_handoffs().entries().len(), transitions.len());
    for ((i, o), t) in owner
        .history_handoffs()
        .entries()
        .iter()
        .zip(owner.outbound_handoffs().entries())
        .zip(transitions)
    {
        assert!(Arc::ptr_eq(i, t));
        assert!(Arc::ptr_eq(o, t));
    }
    assert_eq!(owner.outbound_handoffs().byte_charge(), charge);
    assert_eq!(owner.history_handoffs().byte_charge(), charge);
    assert!(owner.history_handoffs().barrier().is_none());
    assert!(owner.history_handoffs().evicted_through().is_none());
    assert!(owner.outbound_handoffs().gap().is_none());
}
fn history(owner: &TransactionSession, undo: usize, redo: usize, bytes: usize) {
    assert_eq!(
        owner.history_summary(),
        HistorySummary {
            undo_groups: undo,
            redo_groups: redo,
            logical_bytes: bytes,
            barrier: None,
            evicted_through: None,
            typing_active: false
        }
    );
    let expected = HistoryGroupInfo {
        first_revision: rev(1),
        last_revision: rev(1),
        transactions: 1,
        logical_bytes: 739,
    };
    assert_eq!(owner.undo_top(), (undo == 1).then_some(expected));
    assert_eq!(owner.redo_top(), (redo == 1).then_some(expected));
    println!("CORE047_HISTORY undo={undo} redo={redo} bytes={bytes}");
}
fn retirement(owner: &TransactionSession, expected: &[&str]) {
    for name in ["G", "P", "H", "U", "R"] {
        assert_eq!(owner.is_retired_id(&id(name)), expected.contains(&name));
    }
}
struct Held {
    snapshot: Arc<SchemaBoundSnapshot>,
    context: TransactionContext,
    history: HistorySummary,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    intake: VecDeque<Arc<CommittedTransition>>,
    incoming_charge: usize,
    barrier: Option<Revision>,
    evicted: Option<Revision>,
    outbound: VecDeque<Arc<CommittedTransition>>,
    outgoing_charge: usize,
    gap: Option<OutboundGap>,
    retired: [bool; 5],
}
impl Held {
    fn capture(owner: &TransactionSession) -> Self {
        Self {
            snapshot: owner.snapshot(),
            context: owner.context(),
            history: owner.history_summary(),
            undo: owner.undo_top(),
            redo: owner.redo_top(),
            intake: owner.history_handoffs().entries().clone(),
            incoming_charge: owner.history_handoffs().byte_charge(),
            barrier: owner.history_handoffs().barrier(),
            evicted: owner.history_handoffs().evicted_through(),
            outbound: owner.outbound_handoffs().entries().clone(),
            outgoing_charge: owner.outbound_handoffs().byte_charge(),
            gap: owner.outbound_handoffs().gap(),
            retired: ["G", "P", "H", "U", "R"].map(|name| owner.is_retired_id(&id(name))),
        }
    }
    fn unchanged(&self, owner: &TransactionSession) {
        assert!(Arc::ptr_eq(&self.snapshot, &owner.snapshot()));
        context_same(&self.context, &owner.context());
        assert_eq!(self.history, owner.history_summary());
        assert_eq!(self.undo, owner.undo_top());
        assert_eq!(self.redo, owner.redo_top());
        assert_eq!(self.intake.len(), owner.history_handoffs().entries().len());
        assert_eq!(
            self.outbound.len(),
            owner.outbound_handoffs().entries().len()
        );
        for (a, b) in self.intake.iter().zip(owner.history_handoffs().entries()) {
            assert!(Arc::ptr_eq(a, b));
        }
        for (a, b) in self
            .outbound
            .iter()
            .zip(owner.outbound_handoffs().entries())
        {
            assert!(Arc::ptr_eq(a, b));
        }
        assert_eq!(self.incoming_charge, owner.history_handoffs().byte_charge());
        assert_eq!(self.barrier, owner.history_handoffs().barrier());
        assert_eq!(self.evicted, owner.history_handoffs().evicted_through());
        assert_eq!(
            self.outgoing_charge,
            owner.outbound_handoffs().byte_charge()
        );
        assert_eq!(self.gap, owner.outbound_handoffs().gap());
        assert_eq!(
            self.retired,
            ["G", "P", "H", "U", "R"].map(|name| owner.is_retired_id(&id(name)))
        );
    }
}
fn replay(t: &CommittedTransition, direction: HistoryDirection) {
    let r = t.history_replay().unwrap();
    assert_eq!(r.direction(), direction);
    assert_eq!(r.transaction_count(), 1);
    assert_eq!(r.record_count(), 1);
    assert_eq!(r.affected_ids(), ids(&["P"]));
    assert!(!r.root_touched());
    assert!(t.effects().is_empty());
    assert!(matches!(
        t.change_set(),
        Err(ChangeSetUnavailable::SpecializedMappingRequiresResnapshot)
    ));
    assert_eq!(t.handoff_charge(), Some(207));
    println!("CORE047_REPLAY {direction:?} transactions=1 records=1 affected=P charge=207");
}
#[test]
fn native_primary_checked_property_nochange_and_real_history() {
    let mut o = native(&schema(), false);
    let initial = o.snapshot();
    let context = o.context();
    standard_model(&initial, 0, DEFAULTS);
    counts(
        initial.clone(),
        AppliedCounts {
            live_blocks: 4,
            text_bytes: 17,
            property_bytes: 157,
        },
    );
    history(&o, 0, 0, 0);
    queues(&o, &[], 0);
    retirement(&o, &[]);
    let result = submit(&mut o, vec![reviewed(true)], range(&context)).unwrap();
    let t = changed(&result, 1);
    context_same(t.context(), &context);
    actual_selection(&result, &o);
    assert_eq!(t.effects().len(), 1);
    let effect = &t.effects()[0];
    assert_eq!(effect.operation_index, 0);
    assert_eq!(
        effect.counts,
        AppliedCounts {
            live_blocks: 4,
            text_bytes: 17,
            property_bytes: 157
        }
    );
    assert!(
        matches!(&effect.effect, OperationEffect::Properties{id:actual,entries} if actual==&id("P") && entries==&boolean(REVIEWED,true))
    );
    let compact = t.change_set().ok().unwrap();
    compact.check_continuity(&context).unwrap();
    assert_eq!(compact.affected_block_ids(), ids(&["P"]));
    assert!(!compact.root_list_changed());
    let records = compact.records().collect::<Vec<_>>();
    assert!(
        matches!(records.as_slice(),[ChangeRecord::Properties{id:actual,entries}] if *actual==&id("P") && *entries==boolean(REVIEWED,true).as_slice())
    );
    assert!(t.history_replay().is_none());
    assert_eq!(t.handoff_charge(), Some(267));
    let updated = o.snapshot();
    standard_model(&updated, 1, REVIEWED_TRUE);
    history(&o, 1, 0, 739);
    queues(&o, &[t], 267);
    retirement(&o, &[]);
    println!("CORE047_PRIMARY update ActualProperties one affected=P count=4/17/157 handoff=267");
    for (label, operations) in [
        ("same-value", vec![reviewed(true)]),
        ("net-zero", vec![reviewed(false), reviewed(true)]),
    ] {
        let held = Held::capture(&o);
        let outcome = submit(&mut o, operations, SelectionRequest::Unrequested).unwrap();
        let TransactionOutcome::NoChange {
            context: source,
            revision,
        } = outcome.transaction()
        else {
            panic!("expected actual NoChange")
        };
        context_same(source, &held.context);
        assert_eq!(*revision, rev(1));
        assert_eq!(
            outcome.selection().mapping(),
            &SelectionMapping::Unrequested
        );
        context_same(outcome.selection().context(), &held.context);
        held.unchanged(&o);
        queues(&o, &[t], 267);
        retirement(&o, &[]);
        println!("CORE047_PRIMARY {label} NoChange r1");
    }
    let context = o.context();
    let UndoOutcome::Restored(undo) = o.undo(context).unwrap() else {
        panic!("actual undo required")
    };
    let ut = changed(&undo, 2);
    replay(ut, HistoryDirection::Undo);
    actual_selection(&undo, &o);
    standard_model(&o.snapshot(), 2, DEFAULTS);
    history(&o, 0, 1, 739);
    queues(&o, &[t, ut], 474);
    retirement(&o, &[]);
    let context = o.context();
    let UndoOutcome::Restored(redo) = o.redo(context).unwrap() else {
        panic!("actual redo required")
    };
    let rt = changed(&redo, 3);
    replay(rt, HistoryDirection::Redo);
    actual_selection(&redo, &o);
    standard_model(&o.snapshot(), 3, REVIEWED_TRUE);
    history(&o, 1, 0, 739);
    queues(&o, &[t, ut, rt], 681);
    retirement(&o, &[]);
    standard_model(&initial, 0, DEFAULTS);
    standard_model(&updated, 1, REVIEWED_TRUE);
    // Original caller-held selection remains an exact old revision view.
    assert_eq!(result.selection().context().base_revision, rev(1));
    let SelectionMapping::MappedRange(r) = result.selection().mapping() else {
        panic!("held range lost")
    };
    actual_endpoint(r.anchor(), [7, 4, 3], Affinity::Before);
    actual_endpoint(r.focus(), [1, 1, 1], Affinity::After);
}
fn refusal(
    label: &str,
    operations: Vec<Operation>,
    class: &str,
    reason: &str,
    index: Option<usize>,
) {
    let s = schema();
    let mut o = native(&s, label == "join-metadata-bearing");
    let initial = o.snapshot();
    let foreign_owner = match label {
        "distinct-genuine-same-lexical-lineage" => Some(native(&s, false)),
        "genuine-different-native-schema" => Some(native(&schema_with_reviewed(true), false)),
        _ => None,
    };
    let foreign_held = foreign_owner.as_ref().map(Held::capture);
    let c = match label {
        "stale-owner-context" => {
            let old = o.context();
            let accepted = submit(&mut o, vec![reviewed(true)], range(&old)).unwrap();
            changed(&accepted, 1);
            old
        }
        "distinct-genuine-same-lexical-lineage" => {
            let foreign = foreign_owner.as_ref().unwrap().context();
            assert!(!foreign.same_lineage(&o.context()));
            foreign
        }
        "genuine-different-native-schema" => {
            let foreign = foreign_owner.as_ref().unwrap().context();
            assert_ne!(foreign.schema_identity, o.context().schema_identity);
            foreign
        }
        _ => o.context(),
    };
    let held = Held::capture(&o);
    let err = o
        .apply_with_selection(
            TransactionBatch {
                context: c,
                operations,
            },
            SelectionRequest::Unrequested,
        )
        .err()
        .unwrap();
    let TransactionError::Rejected(d) = err else {
        panic!("{label} actual bounded rejection required: {err:?}")
    };
    assert_eq!(
        (
            d.class(),
            d.reason(),
            d.operation_index(),
            d.profile(),
            d.limit()
        ),
        (class, reason, index, CORE_VALIDATION_PROFILE, None),
        "{label}"
    );
    held.unchanged(&o);
    if let (Some(owner), Some(before)) = (&foreign_owner, &foreign_held) {
        before.unchanged(owner);
    }
    if label == "join-metadata-bearing" {
        assert_model(
            &initial,
            0,
            &["G", "U"],
            &["G", "P", "R", "H", "U"],
            &["P", "R", "H"],
            Some(("Aé🙂Z", 0, DEFAULTS)),
            true,
        );
    } else {
        standard_model(&initial, 0, DEFAULTS);
    }
    if label == "stale-owner-context" {
        standard_model(&o.snapshot(), 1, REVIEWED_TRUE);
        history(&o, 1, 0, 739);
    }
    retirement(&o, &[]);
    println!("CORE047_REFUSAL {label} {class}/{reason} index={index:?}");
}
#[test]
fn native_transaction_refusals_are_atomic() {
    refusal(
        "wrong-type-integer",
        vec![update(
            "P",
            vec![set(
                "ext/astraive.review/reviewed@v1",
                PropertyValue::Integer(1),
            )],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "wrong-type-text",
        vec![update(
            "P",
            vec![set(
                "ext/astraive.review/reviewed@v1",
                PropertyValue::Text("true".into()),
            )],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "wrong-type-null",
        vec![update(
            "P",
            vec![set("ext/astraive.review/reviewed@v1", PropertyValue::Null)],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unset-required",
        vec![update(
            "P",
            vec![PropertyChange::Unset {
                key: "ext/astraive.review/reviewed@v1".into(),
            }],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "duplicate-same-key",
        vec![update(
            "P",
            vec![
                set(
                    "ext/astraive.review/reviewed@v1",
                    PropertyValue::Boolean(true),
                ),
                set(
                    "ext/astraive.review/reviewed@v1",
                    PropertyValue::Boolean(true),
                ),
            ],
        )],
        "malformed-data",
        "duplicate-property-key",
        Some(0),
    );
    refusal(
        "duplicate-set-unset",
        vec![update(
            "P",
            vec![
                set(
                    "ext/astraive.review/reviewed@v1",
                    PropertyValue::Boolean(true),
                ),
                PropertyChange::Unset {
                    key: "ext/astraive.review/reviewed@v1".into(),
                },
            ],
        )],
        "malformed-data",
        "duplicate-property-key",
        Some(0),
    );
    refusal(
        "unknown-namespace",
        vec![update(
            "P",
            vec![set(
                "ext/other.review/reviewed@v1",
                PropertyValue::Boolean(true),
            )],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unknown-version",
        vec![update(
            "P",
            vec![set(
                "ext/astraive.review/reviewed@v2",
                PropertyValue::Boolean(true),
            )],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unknown-field",
        vec![update(
            "P",
            vec![set(
                "ext/astraive.review/unlisted@v1",
                PropertyValue::Boolean(true),
            )],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unqualified-or-reserved-reviewed",
        vec![update(
            "P",
            vec![set("reviewed", PropertyValue::Boolean(true))],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unqualified-or-reserved-id",
        vec![update("P", vec![set("id", PropertyValue::Boolean(true))])],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unqualified-or-reserved-level",
        vec![update(
            "P",
            vec![set("level", PropertyValue::Boolean(true))],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unqualified-or-reserved-author",
        vec![update(
            "P",
            vec![set("author", PropertyValue::Boolean(true))],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unqualified-or-reserved-owner",
        vec![update(
            "P",
            vec![set("owner", PropertyValue::Boolean(true))],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unqualified-or-reserved-document-id",
        vec![update(
            "P",
            vec![set("document-id", PropertyValue::Boolean(true))],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "unqualified-or-reserved-revision",
        vec![update(
            "P",
            vec![set("revision", PropertyValue::Boolean(true))],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "group-metadata",
        vec![update(
            "G",
            vec![set(
                "ext/astraive.review/reviewed@v1",
                PropertyValue::Boolean(true),
            )],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "heading-metadata",
        vec![update(
            "H",
            vec![set(
                "ext/astraive.review/reviewed@v1",
                PropertyValue::Boolean(true),
            )],
        )],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "late-second-invalid",
        vec![
            update(
                "P",
                vec![set(
                    "ext/astraive.review/needs-check@v2",
                    PropertyValue::Boolean(false),
                )],
            ),
            update(
                "U",
                vec![set(
                    "ext/astraive.review/unlisted@v1",
                    PropertyValue::Boolean(true),
                )],
            ),
        ],
        "schema-mismatch",
        "invalid-property",
        Some(1),
    );
    refusal(
        "late-second-duplicate",
        vec![
            update(
                "P",
                vec![set(
                    "ext/astraive.review/needs-check@v2",
                    PropertyValue::Boolean(false),
                )],
            ),
            update(
                "U",
                vec![
                    set(
                        "ext/astraive.review/reviewed@v1",
                        PropertyValue::Boolean(true),
                    ),
                    set(
                        "ext/astraive.review/reviewed@v1",
                        PropertyValue::Boolean(false),
                    ),
                ],
            ),
        ],
        "malformed-data",
        "duplicate-property-key",
        Some(1),
    );
    refusal(
        "bare-insert-missing-defaults",
        vec![Operation::Insert {
            parent: Parent::Block(id("G")),
            index: 2,
            block: Block::paragraph(id("R"), "new".into()),
        }],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "split-metadata-bearing",
        vec![Operation::Split {
            target: id("P"),
            split_byte: 3,
            new_id: id("R"),
            second_type: BlockType::Paragraph,
        }],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "join-metadata-bearing",
        vec![Operation::Join {
            left: id("P"),
            right: id("R"),
            survivor: id("P"),
        }],
        "schema-mismatch",
        "invalid-property",
        Some(0),
    );
    refusal(
        "stale-owner-context",
        vec![update(
            "P",
            vec![set(
                "ext/astraive.review/reviewed@v1",
                PropertyValue::Boolean(false),
            )],
        )],
        "stale-revision",
        "base-revision-mismatch",
        None,
    );
    refusal(
        "distinct-genuine-same-lexical-lineage",
        vec![update(
            "P",
            vec![set(
                "ext/astraive.review/reviewed@v1",
                PropertyValue::Boolean(true),
            )],
        )],
        "invalid-target",
        "wrong-document",
        None,
    );
    refusal(
        "genuine-different-native-schema",
        vec![update(
            "P",
            vec![set(
                "ext/astraive.review/reviewed@v1",
                PropertyValue::Boolean(true),
            )],
        )],
        "schema-mismatch",
        "unsupported-schema",
        None,
    );
}
#[test]
fn native_metadata_preserved_by_existing_typed_operations_and_undo() {
    let s = schema();
    for (label, operation) in [
        (
            "preserve-on-text",
            Operation::ReplaceText {
                target: id("P"),
                start_byte: 8,
                end_byte: 8,
                text: "!".into(),
            },
        ),
        (
            "preserve-on-mark",
            Operation::EditMark {
                target: id("P"),
                start_byte: 3,
                end_byte: 7,
                mark: "bold".into(),
                action: MarkEditAction::Apply,
            },
        ),
        (
            "preserve-on-move",
            Operation::Move {
                target: MoveTarget::Block(id("P")),
                parent: Parent::Root,
                index: 1,
            },
        ),
        (
            "preserve-on-delete-and-actual-undo",
            Operation::Delete {
                target: DeletionTarget::Block(id("P")),
            },
        ),
        (
            "factory-insert-materializes-defaults",
            Operation::Insert {
                parent: Parent::Block(id("G")),
                index: 2,
                block: s.paragraph(id("R"), plain("new"), vec![]).ok().unwrap(),
            },
        ),
    ] {
        let mut o = native(&s, false);
        let initial = o.snapshot();
        let result = submit(&mut o, vec![operation], SelectionRequest::Unrequested).unwrap();
        let t = changed(&result, 1);
        assert_eq!(t.effects().len(), 1);
        let snapshot = o.snapshot();
        match label {
            "preserve-on-text" => {
                assert!(
                    matches!(&t.effects()[0].effect,OperationEffect::TextSplice{id:actual,start_byte:8,end_byte:8,inserted_text} if actual==&id("P") && inserted_text=="!")
                );
                assert_model(
                    &snapshot,
                    1,
                    &["G", "U"],
                    &["G", "P", "H", "U"],
                    &["P", "H"],
                    Some(("Aé🙂Z!", 0, DEFAULTS)),
                    false,
                );
            }
            "preserve-on-mark" => {
                assert!(
                    matches!(&t.effects()[0].effect,OperationEffect::Mark{id:actual,start_byte:3,end_byte:7,mark:Mark::Bold,action:MarkEditAction::Apply} if actual==&id("P"))
                );
                assert_model(
                    &snapshot,
                    1,
                    &["G", "U"],
                    &["G", "P", "H", "U"],
                    &["P", "H"],
                    Some(("Aé🙂Z", 1, DEFAULTS)),
                    false,
                );
            }
            "preserve-on-move" => {
                assert!(
                    matches!(&t.effects()[0].effect,OperationEffect::Move{id:actual,source_parent,source_index:0,destination_parent:Parent::Root,destination_index:1} if actual==&id("P") && source_parent==&Parent::Block(id("G")))
                );
                assert_model(
                    &snapshot,
                    1,
                    &["G", "P", "U"],
                    &["G", "H", "P", "U"],
                    &["H"],
                    Some(("Aé🙂Z", 0, DEFAULTS)),
                    false,
                );
            }
            "preserve-on-delete-and-actual-undo" => {
                assert!(
                    matches!(&t.effects()[0].effect,OperationEffect::Delete{parent,index:0,removed} if parent==&Parent::Block(id("G")) && removed==&ids(&["P"]))
                );
                assert_model(
                    &snapshot,
                    1,
                    &["G", "U"],
                    &["G", "H", "U"],
                    &["H"],
                    None,
                    false,
                );
                retirement(&o, &["P"]);
                let context = o.context();
                let UndoOutcome::Restored(undo) = o.undo(context).unwrap() else {
                    panic!("actual delete undo required")
                };
                let t = changed(&undo, 2);
                assert_eq!(
                    t.history_replay().unwrap().direction(),
                    HistoryDirection::Undo
                );
                standard_model(&o.snapshot(), 2, DEFAULTS);
                retirement(&o, &[]);
                assert_model(
                    &snapshot,
                    1,
                    &["G", "U"],
                    &["G", "H", "U"],
                    &["H"],
                    None,
                    false,
                );
            }
            "factory-insert-materializes-defaults" => {
                assert!(
                    matches!(&t.effects()[0].effect,OperationEffect::Insert{id:actual,parent,index:2} if actual==&id("R") && parent==&Parent::Block(id("G")))
                );
                assert_model(
                    &snapshot,
                    1,
                    &["G", "U"],
                    &["G", "P", "H", "R", "U"],
                    &["P", "H", "R"],
                    Some(("Aé🙂Z", 0, DEFAULTS)),
                    true,
                );
            }
            _ => unreachable!(),
        }
        standard_model(&initial, 0, DEFAULTS);
        retirement(&o, &[]);
        println!("CORE047_PRESERVATION {label} actual Changed");
    }
}
