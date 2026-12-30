//! Fixed original synthetic known-only walkthrough, not an installed SDK.
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::DecodeError,
    encode::{EncodeTarget, encode_snapshot},
    import_preview::{Coverage, PreviewOutcome, SourceDigestStatus, preview_import},
};
use solace_core::{
    Revision,
    block_store::Parent,
    model::{Block, BlockId},
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        Operation, OperationEffect, TransactionBatch, TransactionOutcome, TransactionSession,
    },
};
use std::{
    fs,
    fs::OpenOptions,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

fn read_fixture(path: &Path, bytes: usize) -> Vec<u8> {
    let mut data = Vec::new();
    fs::File::open(path)
        .expect("example file")
        .take((bytes + 1) as u64)
        .read_to_end(&mut data)
        .expect("read example");
    assert_eq!(data.len(), bytes, "exact bounded fixture extent");
    data
}

fn save_new(path: &Path, bytes: &[u8]) {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .expect("fresh external export")
        .write_all(bytes)
        .expect("write actual export");
}

fn id(value: &str) -> BlockId {
    BlockId::new(value).expect("fixture block ID")
}
fn revision(value: Revision) -> u64 {
    u64::from_le_bytes(value.bridge_v1_bytes())
}

fn open_known(bytes: &[u8]) -> TransactionSession {
    // A preview is not an editable object or an automatic open decision.
    let preview = preview_import(bytes);
    assert_eq!(preview.outcome(), PreviewOutcome::ValidatedCompatible);
    assert_eq!(preview.coverage(), Coverage::Complete);
    assert_eq!(
        preview.source_digest_status(),
        SourceDigestStatus::NotComputed
    );
    assert_eq!(preview.source_byte_length(), bytes.len());
    assert_eq!(preview.finding_count(), 0);
    assert!(preview.report_limit().is_none() && preview.diagnostic().is_none());
    let identity = preview
        .validated_current_identity()
        .expect("known current identity");
    assert_eq!(
        (identity.format, identity.format_version, identity.encoding),
        ("solace.document", 1, "utf8-json")
    );
    assert_eq!(
        (identity.schema_id, identity.schema_version),
        ("solace.review-core", 1)
    );
    assert_eq!(
        (identity.validation_profile, identity.segmentation_profile),
        ("core-validation-v1", "uax29-17.0.0-default-egc")
    );
    assert_eq!(
        (identity.required_features, identity.optional_features),
        (0, 0)
    );
    // Explicit example host decision: admit the very same retained bytes.
    let DecodedEnvelope::Editable(admitted) = decode_snapshot(bytes).expect("known decode") else {
        panic!("inspection-only cannot open as known editable")
    };
    assert_eq!(admitted.source_bytes(), bytes);
    TransactionSession::new(admitted.into_snapshot())
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let input = PathBuf::from(args.next().expect("fixture directory"));
    let output = PathBuf::from(args.next().expect("fresh export directory"));
    assert!(args.next().is_none(), "fixed example arguments");
    let source_path = input.join("example.solace.json");
    let bad_path = input.join("unsupported-version.solace.json");
    let source = read_fixture(&source_path, 750);
    let expected = read_fixture(&input.join("expected-edited.solace.json"), 920);
    let bad = read_fixture(&bad_path, 426);

    let mut session = open_known(&source);
    let initial = session.snapshot();
    let initial_context = session.context();
    assert_eq!(initial_context.base_revision, Revision::initial());
    assert_eq!(
        encode_snapshot(&initial, EncodeTarget::v1()).expect("canonical source"),
        source
    );
    let initial_history = session.history_summary();
    assert_eq!(
        (initial_history.undo_groups, initial_history.redo_groups),
        (0, 0)
    );

    // Real single atomic batch, with a caller's explicit logical caret.
    let requested = SelectionRequest::Caret(AnchorRequest::new(
        initial_context.clone(),
        id("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, 5),
        Affinity::After,
    ));
    let outcome = session
        .apply_with_selection(
            TransactionBatch {
                context: initial_context.clone(),
                operations: vec![
                    Operation::Insert {
                        parent: Parent::Block(id("G1")),
                        index: 1,
                        block: Block::group(id("G3"), vec![]),
                    },
                    Operation::Insert {
                        parent: Parent::Block(id("G3")),
                        index: 0,
                        block: Block::paragraph(id("P3"), "solar ink".into()),
                    },
                ],
            },
            requested,
        )
        .expect("actual transaction");
    let TransactionOutcome::Changed(transition) = outcome.transaction() else {
        panic!("expected actual Changed");
    };
    assert_eq!(transition.base_revision(), initial_context.base_revision);
    assert_eq!(
        transition.revision(),
        Revision::initial().checked_next().unwrap()
    );
    assert!(transition.context().same_lineage(&initial_context));
    let effects = transition.effects();
    assert_eq!(effects.len(), 2);
    for (effect, (index, block, parent, position)) in
        effects.iter().zip([(0, "G3", "G1", 1), (1, "P3", "G3", 0)])
    {
        assert_eq!(effect.operation_index, index);
        let OperationEffect::Insert {
            id,
            parent: Parent::Block(actual_parent),
            index,
        } = &effect.effect
        else {
            panic!("actual ordered insert");
        };
        assert_eq!(
            (id.as_str(), actual_parent.as_str(), *index),
            (block, parent, position)
        );
    }
    let changes = transition.change_set().expect("ordinary compact facts");
    let affected = changes
        .affected_block_ids()
        .iter()
        .map(BlockId::as_str)
        .collect::<Vec<_>>();
    assert_eq!(affected, ["G3", "G1", "P3"]);
    assert!(!changes.root_list_changed());
    let SelectionMapping::MappedCaret(caret) = outcome.selection().mapping() else {
        panic!("actual mapped caret");
    };
    let boundary = caret.boundary();
    assert_eq!(caret.block_id().as_str(), "P1");
    assert_eq!(
        (
            boundary.utf8_byte(),
            boundary.utf16_code_unit(),
            boundary.grapheme_ordinal()
        ),
        (5, 5, 5)
    );
    assert_eq!(caret.affinity(), Affinity::After);
    assert!(!caret.adjusted());
    assert_eq!(caret.last_mechanical_byte(), 5);
    let edited_context = session.context();
    assert!(edited_context.same_lineage(&initial_context));
    assert_eq!(edited_context.base_revision, transition.revision());
    assert!(outcome.selection().context().same_lineage(&edited_context));
    assert_eq!(
        outcome.selection().context().base_revision,
        edited_context.base_revision
    );

    // Write only a newly created external file, never overwrite imported bytes.
    let edited = encode_snapshot(&session.snapshot(), EncodeTarget::v1()).expect("v1 export");
    assert_eq!(edited, expected);
    save_new(&output.join("edited.solace.json"), &edited);
    let retained_snapshot = session.snapshot();
    let retained_history = session.history_summary();
    let fresh = open_known(&edited);
    let fresh_context = fresh.context();
    assert_eq!(fresh_context.document_id, edited_context.document_id);
    assert!(!fresh_context.same_lineage(&edited_context));
    assert_eq!(fresh_context.base_revision, Revision::initial());
    let fresh_history = fresh.history_summary();
    assert_eq!(
        (fresh_history.undo_groups, fresh_history.redo_groups),
        (0, 0)
    );
    let reexport = encode_snapshot(&fresh.snapshot(), EncodeTarget::v1()).expect("fresh v1 export");
    assert_eq!(reexport, edited);
    save_new(&output.join("reimported.solace.json"), &reexport);

    // Negative: a read-only assessment of the *unchanged* unsupported source,
    // before any attempted opening of that source. No downgrade or adoption.
    let refused = preview_import(&bad);
    assert_eq!(refused.outcome(), PreviewOutcome::RejectedUnsupported);
    assert_eq!(refused.coverage(), Coverage::Partial);
    assert_eq!(refused.source_byte_length(), 426);
    assert_eq!(
        refused.source_digest_status(),
        SourceDigestStatus::NotComputed
    );
    assert_eq!(refused.finding_count(), 1);
    assert!(refused.validated_current_identity().is_none() && refused.report_limit().is_none());
    let Some(DecodeError::Rejected(diagnostic)) = refused.diagnostic() else {
        panic!("typed portable refusal");
    };
    assert_eq!(
        (
            diagnostic.class().id(),
            diagnostic.reason(),
            diagnostic.profile()
        ),
        (
            "schema-mismatch",
            "unsupported-format-version",
            "portable-format-v1"
        )
    );
    assert!(diagnostic.limit().is_none());
    // No decode/open is invoked for this source; prior working authority is unchanged.
    let after_refusal = session.context();
    let original_retained = Arc::ptr_eq(&retained_snapshot, &session.snapshot())
        && after_refusal.same_lineage(&edited_context)
        && after_refusal.base_revision == edited_context.base_revision
        && session.history_summary() == retained_history
        && encode_snapshot(&session.snapshot(), EncodeTarget::v1()).expect("retained export")
            == edited;
    assert!(original_retained);
    let source_preserved = read_fixture(&source_path, 750) == source
        && encode_snapshot(&initial, EncodeTarget::v1()).expect("retained initial") == source;
    let unsupported_preserved = read_fixture(&bad_path, 426) == bad;
    assert!(source_preserved && unsupported_preserved);

    // Fixed fixture values are finite; report actual observed values, not raw imported content.
    println!(
        "{{\"initialRevision\":\"{}\",\"editedRevision\":\"{}\",\"freshRevision\":\"{}\",\"distinctFreshLineage\":{},\"actualOrderedInserts\":{},\"caret\":{{\"blockId\":\"{}\",\"utf8Byte\":{},\"utf16CodeUnit\":{},\"graphemeOrdinal\":{},\"affinity\":\"after\",\"adjusted\":{},\"lastMechanicalByte\":{}}},\"editedBytes\":{},\"reimportedBytes\":{},\"freshUndoGroups\":{},\"freshRedoGroups\":{},\"priorHistoryPreserved\":{},\"sourcePreserved\":{},\"unsupportedPreserved\":{},\"unsupported\":{{\"outcome\":\"rejected-unsupported\",\"coverage\":\"partial\",\"sourceByteLength\":{},\"digestStatus\":\"not-computed\",\"findingCount\":{},\"identity\":null,\"reportLimit\":null,\"diagnostic\":{{\"class\":\"{}\",\"reason\":\"{}\",\"profile\":\"{}\"}},\"newSessionOpened\":false}},\"warning\":\"This walkthrough supports v1; keep the original file. Unsupported version; no new document opened.\"}}",
        revision(initial_context.base_revision),
        revision(edited_context.base_revision),
        revision(fresh_context.base_revision),
        !fresh_context.same_lineage(&edited_context),
        effects.len(),
        caret.block_id().as_str(),
        boundary.utf8_byte(),
        boundary.utf16_code_unit(),
        boundary.grapheme_ordinal(),
        caret.adjusted(),
        caret.last_mechanical_byte(),
        edited.len(),
        reexport.len(),
        fresh_history.undo_groups,
        fresh_history.redo_groups,
        original_retained,
        source_preserved,
        unsupported_preserved,
        refused.source_byte_length(),
        refused.finding_count(),
        diagnostic.class().id(),
        diagnostic.reason(),
        diagnostic.profile()
    );
}
