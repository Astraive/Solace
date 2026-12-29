//! Original deterministic typed native CORE027 corpus. Test actual admitted
//! snapshots and authoritative transaction dispatch, including prior real
//! committed retirement and recovery. Raw malformed UTF-8/JSON, encoded
//! diagnostics and WASM/browser/resource qualification are separate lanes.
use solace_core::{
    Revision,
    block_deletion::DeletionTarget,
    block_schema::{
        CORE_VALIDATION_PROFILE, DocumentAdmissionError, PropertyValue, SchemaBlockInput,
        SchemaDefinition, SchemaError, SchemaIdentity, SchemaRegistry,
    },
    block_store::Parent,
    change_sets::ChangeContinuityError,
    mark_edits::MarkEditAction,
    model::{Block, BlockId, DocumentId, ModelError},
    property_edits::PropertyChange,
    public_errors::{PublicError, PublicValidationError},
    rich_text::RichText,
    selection_mapping::{AnchorRequest, SelectionRequest},
    snapshot::RevisionedSnapshot,
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, OutboundGap, TransactionBatch, TransactionContext,
        TransactionOutcome, TransactionSession,
    },
    undo::{HistoryGroupInfo, HistorySummary, UndoOutcome},
};
use std::{collections::HashSet, sync::Arc};

const BANK: &str = include_str!("../../../tests/fixtures/core/core027/seed-bank-v1.tsv");
const TEXT: &str = "Ae\u{301}👩‍💻Z";

#[derive(Clone, Copy)]
struct Case<'a> {
    id: &'a str,
    seed: &'a str,
    template: &'a str,
    nonce: u16,
    class: &'a str,
    reason: &'a str,
    index: Option<usize>,
    limit: Option<(&'a str, usize)>,
}
fn parse_bank() -> Vec<Case<'static>> {
    let mut lines = BANK.lines();
    assert_eq!(
        lines.next(),
        Some("case_id\tseed_hex\ttemplate\tnonce\tclass\treason\tindex\tlimit\tmaximum")
    );
    let mut unique = HashSet::new();
    let cases = lines
        .map(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            let [
                id,
                seed,
                template,
                nonce,
                class,
                reason,
                index,
                limit,
                maximum,
            ] = fields.as_slice()
            else {
                panic!("invalid fixed case row");
            };
            assert!(unique.insert(*id));
            assert_eq!(seed.len(), 16);
            assert!(u64::from_str_radix(seed, 16).is_ok());
            assert_eq!(*limit == "-", *maximum == "-");
            Case {
                id,
                seed,
                template,
                nonce: nonce.parse().unwrap(),
                class,
                reason,
                index: (*index != "-").then(|| index.parse().unwrap()),
                limit: (*limit != "-").then(|| (*limit, maximum.parse().unwrap())),
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 75);
    cases
}

fn id(value: &str) -> BlockId {
    BlockId::new(value).unwrap()
}
fn ids(values: &[&str]) -> Vec<BlockId> {
    values.iter().map(|value| id(value)).collect()
}
fn parent(value: &str) -> Parent {
    Parent::Block(id(value))
}
fn group(name: &str, children: &[&str]) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "group".into(),
        properties: vec![],
        child_ids: ids(children),
        text: None,
    }
}
fn para(name: &str, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(RichText::try_new(text.into(), vec![]).unwrap()),
    }
}
fn heading(name: &str, level: i64) -> SchemaBlockInput {
    SchemaBlockInput {
        id: id(name),
        block_type: "heading".into(),
        properties: vec![("level".into(), PropertyValue::Integer(level))],
        child_ids: vec![],
        text: Some(RichText::try_new("heading".into(), vec![]).unwrap()),
    }
}
fn admit(
    name: &str,
    roots: &[&str],
    blocks: Vec<SchemaBlockInput>,
) -> Result<TransactionSession, DocumentAdmissionError> {
    let definition = SchemaDefinition::review_core();
    let identity = definition.identity.clone();
    let registry = SchemaRegistry::new(vec![definition]).unwrap();
    let snapshot = registry
        .bind(&identity, CORE_VALIDATION_PROFILE)
        .unwrap()
        .admit_document(
            DocumentId::new(name).unwrap(),
            Revision::initial(),
            ids(roots),
            blocks,
        )?
        .snapshot();
    Ok(TransactionSession::new(snapshot))
}
fn replace(target: &str, start_byte: i64, end_byte: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: id(target),
        start_byte,
        end_byte,
        text: text.into(),
    }
}
fn insert(name: &str, parent: Parent) -> Operation {
    Operation::Insert {
        parent,
        index: 0,
        block: Block::paragraph(id(name), "new".into()),
    }
}
fn patch(value: Vec<PropertyChange>) -> Operation {
    Operation::UpdateProperties {
        target: id("H1"),
        patch: value,
    }
}
fn set(key: &str, value: PropertyValue) -> PropertyChange {
    PropertyChange::Set {
        key: key.into(),
        value,
    }
}
fn changed(s: &mut TransactionSession, operations: Vec<Operation>) -> Arc<CommittedTransition> {
    let TransactionOutcome::Changed(event) = s
        .apply_public(TransactionBatch {
            context: s.context(),
            operations,
        })
        .unwrap()
    else {
        panic!("expected real accepted transition");
    };
    event
}
fn seeded(nonce: u16) -> TransactionSession {
    let mut s = admit(
        "core027-native",
        &["G1", "G2", "H1"],
        vec![
            para("D1", "retired"),
            group("G2", &["P3", "D"]),
            para("P2", "keep"),
            group("D", &["D1"]),
            para("P1", TEXT),
            heading("H1", 2),
            group("G1", &["P1", "P2"]),
            para("P3", ""),
        ],
    )
    .ok()
    .unwrap();
    let prior = changed(
        &mut s,
        vec![
            replace("P2", 0, 4, &format!("seed-{nonce}")),
            Operation::Delete {
                target: DeletionTarget::Block(id("D")),
            },
        ],
    );
    assert!(s.is_retired_id(&id("D")) && s.is_retired_id(&id("D1")));
    assert!(Arc::ptr_eq(
        s.history_handoffs().entries().back().unwrap(),
        &prior
    ));
    assert!(Arc::ptr_eq(
        s.outbound_handoffs().entries().back().unwrap(),
        &prior
    ));
    s
}

struct Held {
    capture: RevisionedSnapshot,
    history: HistorySummary,
    undo: Option<HistoryGroupInfo>,
    redo: Option<HistoryGroupInfo>,
    history_entries: Vec<Arc<CommittedTransition>>,
    outbound_entries: Vec<Arc<CommittedTransition>>,
    history_charge: usize,
    outbound_charge: usize,
    barrier: Option<Revision>,
    evicted: Option<Revision>,
    gap: Option<OutboundGap>,
}
impl Held {
    fn take(s: &TransactionSession) -> Self {
        Self {
            capture: s.revisioned_snapshot(),
            history: s.history_summary(),
            undo: s.undo_top(),
            redo: s.redo_top(),
            history_entries: s.history_handoffs().entries().iter().cloned().collect(),
            outbound_entries: s.outbound_handoffs().entries().iter().cloned().collect(),
            history_charge: s.history_handoffs().byte_charge(),
            outbound_charge: s.outbound_handoffs().byte_charge(),
            barrier: s.history_handoffs().barrier(),
            evicted: s.history_handoffs().evicted_through(),
            gap: s.outbound_handoffs().gap(),
        }
    }
    fn assert_unchanged(&self, s: &TransactionSession) {
        let after = s.revisioned_snapshot();
        let context = after.context();
        let before = self.capture.context();
        assert!(Arc::ptr_eq(self.capture.view(), after.view()));
        assert_eq!(context.base_revision, before.base_revision);
        assert!(context.same_lineage(before));
        assert_eq!(context.document_id, before.document_id);
        assert_eq!(context.schema_identity, before.schema_identity);
        assert_eq!(context.validation_profile, before.validation_profile);
        assert_eq!(s.history_summary(), self.history);
        assert_eq!(s.undo_top(), self.undo);
        assert_eq!(s.redo_top(), self.redo);
        assert_eq!(s.history_handoffs().byte_charge(), self.history_charge);
        assert_eq!(s.outbound_handoffs().byte_charge(), self.outbound_charge);
        assert_eq!(s.history_handoffs().barrier(), self.barrier);
        assert_eq!(s.history_handoffs().evicted_through(), self.evicted);
        assert_eq!(s.outbound_handoffs().gap(), self.gap);
        assert_eq!(
            s.history_handoffs().entries().len(),
            self.history_entries.len()
        );
        assert_eq!(
            s.outbound_handoffs().entries().len(),
            self.outbound_entries.len()
        );
        assert!(
            s.history_handoffs()
                .entries()
                .iter()
                .zip(&self.history_entries)
                .all(|(a, b)| Arc::ptr_eq(a, b))
        );
        assert!(
            s.outbound_handoffs()
                .entries()
                .iter()
                .zip(&self.outbound_entries)
                .all(|(a, b)| Arc::ptr_eq(a, b))
        );
        assert!(s.is_retired_id(&id("D")) && s.is_retired_id(&id("D1")));
        for live in ["G1", "G2", "P1", "P2", "P3", "H1", "never-known"] {
            assert!(!s.is_retired_id(&id(live)));
        }
    }
}
struct Observed {
    class: &'static str,
    reason: &'static str,
    index: Option<usize>,
    limit: Option<(&'static str, usize)>,
}
fn check_diagnostic(error: PublicValidationError, case: Case<'_>) -> Observed {
    assert_eq!(error.class(), case.class, "{}", case.id);
    assert_eq!(error.reason(), case.reason, "{}", case.id);
    assert_eq!(error.profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(error.operation_index(), case.index);
    assert_eq!(
        error
            .limit()
            .map(|limit| (limit.id(), limit.maximum() as usize)),
        case.limit
    );
    // Finite native Display/Debug, never an assertion of encoded transport
    // diagnostic-byte qualification. These synthetic probe markers must not
    // echo in either native diagnostic representation.
    let display = PublicError::Rejected(error).to_string();
    let detail = format!("{error:?}");
    for value in [&display, &detail] {
        assert!(value.len() <= 1024);
        assert!(
            !value.contains("staged-probe-")
                && !value.contains("unknown-probe-")
                && !value.contains("missing-probe-")
        );
    }
    Observed {
        class: error.class(),
        reason: error.reason(),
        index: error.operation_index(),
        limit: error
            .limit()
            .map(|limit| (limit.id(), limit.maximum() as usize)),
    }
}
fn refuse(
    s: &mut TransactionSession,
    context: TransactionContext,
    operations: Vec<Operation>,
    case: Case<'_>,
    held: &Held,
) -> Observed {
    let Err(PublicError::Rejected(error)) = s.apply_public(TransactionBatch {
        context,
        operations,
    }) else {
        panic!("{}: expected typed rejection, not commit/fault", case.id);
    };
    let observed = check_diagnostic(error, case);
    held.assert_unchanged(s);
    observed
}
fn admission(case: Case<'_>, s: &TransactionSession, held: &Held) -> Observed {
    let name = format!("candidate-{}", case.nonce);
    let (roots, blocks) = match case.template {
        "admit-duplicate-record" => (vec!["P"], vec![para("P", "a"), para("P", "b")]),
        "admit-dangling" => (vec!["G"], vec![group("G", &["missing-probe"])]),
        "admit-cycle" => (vec!["G"], vec![group("G", &["G"])]),
        "admit-orphan-cycle" => (
            vec!["P"],
            vec![para("P", "a"), group("G", &["H"]), group("H", &["G"])],
        ),
        "admit-conflicting-parent" => (
            vec!["G", "H"],
            vec![group("G", &["P"]), group("H", &["P"]), para("P", "a")],
        ),
        "admit-unknown-type" => {
            let mut p = para("P", "a");
            p.block_type = format!("unknown-probe-{}", case.nonce);
            (vec!["P"], vec![p])
        }
        "admit-invalid-property" => (vec!["H"], vec![heading("H", 7 + i64::from(case.nonce))]),
        _ => panic!("not an admission template"),
    };
    let Err(error) = admit(&name, &roots, blocks) else {
        panic!("{}: malformed candidate unexpectedly admitted", case.id);
    };
    let (class, reason) = match error {
        DocumentAdmissionError::Model(error) => (
            "admission-model",
            match error {
                ModelError::DuplicateBlockId => "DuplicateBlockId",
                ModelError::MissingBlock => "MissingBlock",
                ModelError::Cycle => "Cycle",
                ModelError::InvalidParent => "InvalidParent",
                _ => panic!("unexpected candidate model error"),
            },
        ),
        DocumentAdmissionError::Schema(error) => (
            "admission-schema",
            match error {
                SchemaError::UnknownBlockType => "UnknownBlockType",
                SchemaError::InvalidProperty => "InvalidProperty",
                _ => panic!("unexpected candidate schema error"),
            },
        ),
    };
    assert_eq!((class, reason), (case.class, case.reason));
    assert!(case.index.is_none() && case.limit.is_none());
    // Candidate admission is separate: there is no replacement/import API.
    held.assert_unchanged(s);
    Observed {
        class,
        reason,
        index: None,
        limit: None,
    }
}

fn nested(depth: usize) -> PropertyValue {
    (0..depth).fold(PropertyValue::Null, |value, _| {
        PropertyValue::Array(vec![value])
    })
}
fn run_case(case: Case<'_>) {
    let mut s = seeded(case.nonce);
    let held = Held::take(&s);
    let mut context = s.context();
    let probe = format!("staged-probe-{}", case.nonce);
    let observed = if case.template.starts_with("admit-") {
        admission(case, &s, &held)
    } else if case.template == "unicode-valid-boundary" {
        let edit = format!("x{}", case.nonce);
        let event = changed(&mut s, vec![replace("P1", 4, 4, &edit)]);
        assert_eq!(
            event
                .change_set()
                .unwrap()
                .check_continuity(held.capture.context()),
            Ok(())
        );
        let expected = format!("Ae\u{301}{edit}👩‍💻Z");
        assert_eq!(
            s.revisioned_snapshot()
                .view()
                .model()
                .lookup(&id("P1"))
                .unwrap()
                .text(),
            Some(expected.as_str())
        );
        assert_eq!(
            held.capture
                .view()
                .model()
                .lookup(&id("P1"))
                .unwrap()
                .text(),
            Some(TEXT)
        );
        // An actual Changed plus verified semantic predicate, not a
        // fabricated public diagnostic.
        Observed {
            class: "changed",
            reason: "exact-scalar-sequence",
            index: None,
            limit: None,
        }
    } else if case.template == "quota-multibyte-block-at-bound" {
        let input = "é".repeat(524_288);
        let event = changed(&mut s, vec![replace("P3", 0, 0, &input)]);
        assert_eq!(
            event
                .change_set()
                .unwrap()
                .check_continuity(held.capture.context()),
            Ok(())
        );
        assert_eq!(
            s.snapshot().model().lookup(&id("P3")).unwrap().text(),
            Some(input.as_str())
        );
        let after = Held::take(&s);
        let exec = Case {
            class: "quota-rejected",
            reason: "limit-exceeded",
            index: Some(0),
            ..case
        };
        let context = s.context();
        let rejected = refuse(
            &mut s,
            context,
            vec![replace("P3", 1_048_576, 1_048_576, "x")],
            exec,
            &after,
        );
        let capture = s.revisioned_snapshot();
        let next = changed(&mut s, vec![replace("P2", 0, 0, "next-")]);
        let delta = next.change_set().unwrap();
        assert_eq!(
            delta.check_continuity(held.capture.context()),
            Err(ChangeContinuityError::WrongBase)
        );
        assert_eq!(delta.check_continuity(capture.context()), Ok(()));
        assert_eq!(s.revisioned_snapshot().revision(), delta.revision());
        assert_eq!(
            capture.view().model().lookup(&id("P3")).unwrap().text(),
            Some(input.as_str())
        );
        assert_eq!(
            held.capture
                .view()
                .model()
                .lookup(&id("P3"))
                .unwrap()
                .text(),
            Some("")
        );
        Observed {
            class: "changed",
            reason: "block-at-bound-then-plus-one-refused",
            index: None,
            limit: rejected.limit,
        }
    } else {
        let mut ops = vec![replace("P2", 0, 0, &probe)];
        let invalid = match case.template {
            "tree-nonempty-insert" => Operation::Insert {
                parent: Parent::Root,
                index: 0,
                block: Block::group(id("new-group"), vec![id("P1")]),
            },
            "tree-missing-parent" => {
                insert("new", parent(&format!("missing-probe-{}", case.nonce)))
            }
            "tree-text-parent" => insert("new", parent("P1")),
            "tree-duplicate-id" => insert("P1", Parent::Root),
            "schema-duplicate-key" => patch(vec![
                set("level", PropertyValue::Integer(4)),
                PropertyChange::Unset {
                    key: "level".into(),
                },
            ]),
            "schema-unsafe-number" => patch(vec![set(
                "level",
                PropertyValue::Integer(9_007_199_254_740_992 + i64::from(case.nonce)),
            )]),
            "schema-unknown-mark" => Operation::EditMark {
                target: id("P1"),
                start_byte: 1,
                end_byte: 4,
                mark: format!("unknown-probe-{}", case.nonce),
                action: MarkEditAction::Apply,
            },
            "schema-version" => {
                context.schema_identity =
                    SchemaIdentity::new("solace.review-core", 2 + u32::from(case.nonce)).unwrap();
                replace("P1", 0, 0, "x")
            }
            "schema-profile" => {
                context.validation_profile = format!("unknown-probe-{}", case.nonce);
                replace("P1", 0, 0, "x")
            }
            "unicode-scalar-interior" => replace("P1", 3, 3, "x"),
            "unicode-egc-interior" => replace("P1", 2, 2, "x"),
            "unicode-negative" => replace("P1", -1 - i64::from(case.nonce), 0, "x"),
            "unicode-overflow" => replace("P1", i64::MAX - i64::from(case.nonce), i64::MAX, "x"),
            "unicode-reversed" => replace("P1", 4, 1, "x"),
            "property-depth-plus-one" => patch(vec![set("level", nested(32))]),
            "property-depth-at-bound-incompatible" => patch(vec![set("level", nested(31))]),
            "quota-operation-count-precedence" => {
                ops.clear();
                ops.push(patch(vec![
                    set("level", PropertyValue::Integer(4)),
                    PropertyChange::Unset {
                        key: "level".into(),
                    },
                ]));
                ops.extend((0..1023).map(|_| replace("P3", 0, 0, "")));
                replace("P3", 0, 0, "")
            }
            "quota-batch-payload-plus-one" => {
                ops = (0..8)
                    .map(|_| replace("P3", 0, 0, &"é".repeat(524_288)))
                    .collect();
                replace("P3", 0, 0, "x")
            }
            _ => panic!("unknown corpus template {}", case.template),
        };
        ops.push(invalid);
        refuse(&mut s, context, ops, case, &held)
    };
    assert_eq!(
        (
            observed.class,
            observed.reason,
            observed.index,
            observed.limit
        ),
        (case.class, case.reason, case.index, case.limit)
    );
    let (limit, maximum) = observed
        .limit
        .map_or(("-".to_owned(), "-".to_owned()), |(limit, n)| {
            (limit.into(), n.to_string())
        });
    let index = observed.index.map_or("-".to_owned(), |n| n.to_string());
    println!(
        "CORE027\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        case.id, case.seed, case.nonce, observed.class, observed.reason, index, limit, maximum
    );
}

#[test]
fn deterministic_seed_bank_case() {
    let cases = parse_bank();
    match std::env::var("SOLACE_CORE027_CASE") {
        Ok(selected) => {
            let case = cases
                .into_iter()
                .find(|case| case.id == selected)
                .expect("unknown requested fixed seed case");
            run_case(case);
        }
        Err(std::env::VarError::NotPresent) => {
            for case in cases {
                run_case(case)
            }
        }
        Err(error) => panic!("invalid corpus selection: {error}"),
    }
}

#[test]
fn precommitted_retirement_and_unknown_controls() {
    let mut s = seeded(9);
    changed(&mut s, vec![replace("P2", 0, 0, "undo-me")]);
    let UndoOutcome::Restored(_) = s.undo(s.context()).unwrap() else {
        panic!("expected actual undo");
    };
    assert!(s.redo_top().is_some());
    assert!(s.is_retired_id(&id("D1")));
    let held = Held::take(&s);
    for (op, reason) in [
        (insert("D1", Parent::Root), "duplicate-block-id"),
        (replace("D1", 0, 0, "x"), "deleted-block"),
        (replace("never-known", 0, 0, "x"), "missing-block"),
        (insert("fresh", parent("D")), "deleted-block"),
    ] {
        let case = Case {
            id: "retirement-control",
            seed: "",
            template: "",
            nonce: 0,
            class: "invalid-target",
            reason,
            index: Some(1),
            limit: None,
        };
        let context = s.context();
        refuse(
            &mut s,
            context,
            vec![replace("P2", 0, 0, "staged-probe-9"), op],
            case,
            &held,
        );
    }
    // Selection belongs to this actual dispatch, not a global cursor.
    // Valid caret and a staged valid edit precede the late refusal; no
    // returned destination mapping and real redo remains retained.
    let context = s.context();
    let caret = SelectionRequest::Caret(AnchorRequest::new(
        context.clone(),
        id("P2"),
        TextOffset::new(OffsetUnit::Utf8Byte, 0),
        Affinity::After,
    ));
    let case = Case {
        id: "selection-reject",
        seed: "",
        template: "",
        nonce: 0,
        class: "invalid-target",
        reason: "deleted-block",
        index: Some(1),
        limit: None,
    };
    let Err(PublicError::Rejected(error)) = s.apply_public_with_selection(
        TransactionBatch {
            context,
            operations: vec![
                replace("P2", 0, 0, "staged-probe-9"),
                replace("D1", 0, 0, "x"),
            ],
        },
        caret,
    ) else {
        panic!("expected actual late selected-dispatch refusal");
    };
    check_diagnostic(error, case);
    held.assert_unchanged(&s);
    assert!(s.redo_top().is_some());
    let next = changed(&mut s, vec![insert("fresh", Parent::Root)]);
    assert_eq!(
        next.change_set()
            .unwrap()
            .check_continuity(held.capture.context()),
        Ok(())
    );
    assert!(s.snapshot().model().lookup(&id("fresh")).is_ok());
    assert!(s.is_retired_id(&id("D1")));
    println!("CORE027-CONTROL retirement-and-recovery");
}

#[test]
fn operation_count_valid_exact_boundary() {
    let mut s = seeded(0);
    let prior = s.revisioned_snapshot();
    let mut ops = (0..1023)
        .map(|_| replace("P3", 0, 0, ""))
        .collect::<Vec<_>>();
    ops.push(replace("P3", 0, 0, "accepted"));
    let event = changed(&mut s, ops);
    assert_eq!(
        event
            .change_set()
            .unwrap()
            .check_continuity(prior.context()),
        Ok(())
    );
    assert_eq!(
        s.snapshot().model().lookup(&id("P3")).unwrap().text(),
        Some("accepted")
    );
    assert_eq!(
        prior.view().model().lookup(&id("P3")).unwrap().text(),
        Some("")
    );
    println!("CORE027-CONTROL operations-at-bound");
}

#[test]
fn supplied_payload_valid_exact_boundary() {
    let names = ["P0", "P1", "P2", "P3", "P4", "P5", "P6", "P7"];
    let mut s = admit(
        "payload-at-bound",
        &names,
        names.iter().map(|name| para(name, "")).collect(),
    )
    .ok()
    .unwrap();
    let prior = s.revisioned_snapshot();
    let payload = "é".repeat(524_288);
    let event = changed(
        &mut s,
        names
            .iter()
            .map(|name| replace(name, 0, 0, &payload))
            .collect(),
    );
    assert_eq!(
        event
            .change_set()
            .unwrap()
            .check_continuity(prior.context()),
        Ok(())
    );
    for block in s.snapshot().blocks() {
        assert_eq!(block.text(), Some(payload.as_str()));
    }
    for block in prior.view().blocks() {
        assert_eq!(block.text(), Some(""));
    }
    println!("CORE027-CONTROL payload-at-bound");
}
