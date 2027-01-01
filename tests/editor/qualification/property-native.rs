//! QA-025 fixed original synthetic native replay driver. Test-only external
//! consumer of the actual pinned source APIs; no engine/state implementation.
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::DecodeError,
    encode::{EncodeTarget, encode_snapshot},
};
use solace_core::{
    Revision,
    block_moves::MoveTarget,
    block_store::Parent,
    mark_edits::MarkEditAction,
    model::{Block, BlockId},
    selection_mapping::{
        AnchorRequest, SelectionMapping, SelectionProjection, SelectionRequest,
        SelectionTransactionOutcome,
    },
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{
        CommittedTransition, Operation, OperationEffect, TransactionBatch, TransactionContext,
        TransactionError, TransactionOutcome, TransactionSession,
    },
    undo::{HistoryDirection, HistoryGroupInfo, UndoOutcome},
};
use std::{
    fmt::Write as _,
    fs::{self, File},
    io::Read,
    path::Path,
    sync::Arc,
};

const SEEDS: [u32; 8] = [
    1, 2654435769, 608135816, 3735928559, 2, 4, 16909060, 1831565813,
];
const GROUPS: [&str; 4] = ["structure", "append", "refusals", "history"];
fn bid(value: &str) -> BlockId {
    BlockId::new(value).expect("finite fixture ID")
}
fn rev(value: Revision) -> u64 {
    u64::from_le_bytes(value.bridge_v1_bytes())
}
fn q(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < '\u{20}' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(out, "{b:02x}").unwrap();
    }
    out
}
fn arr(rows: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", rows.into_iter().collect::<Vec<_>>().join(","))
}
fn ids<'a>(rows: impl IntoIterator<Item = &'a BlockId>) -> String {
    arr(rows.into_iter().map(|id| q(id.as_str())))
}
fn opt_revision(value: Option<Revision>) -> String {
    value.map_or_else(|| "null".to_owned(), |r| rev(r).to_string())
}
fn opt_number(value: Option<usize>) -> String {
    value.map_or_else(|| "null".to_owned(), |n| n.to_string())
}
fn known(source: &[u8]) -> TransactionSession {
    let DecodedEnvelope::Editable(decoded) =
        decode_snapshot(source).expect("admitted original synthetic input")
    else {
        panic!("noneditable-original");
    };
    assert_eq!(decoded.source_bytes(), source);
    TransactionSession::new(decoded.into_snapshot())
}
fn read_input(dir: &Path, name: &str) -> Vec<u8> {
    let path = dir.join(name);
    let meta = fs::symlink_metadata(&path).expect("original input metadata");
    assert!(
        meta.is_file() && !meta.file_type().is_symlink() && meta.len() <= 8192,
        "bounded original input"
    );
    let mut data = Vec::new();
    File::open(path)
        .expect("original input")
        .take(8193)
        .read_to_end(&mut data)
        .unwrap();
    assert_eq!(data.len() as u64, meta.len());
    data
}
fn canonical(session: &TransactionSession) -> Vec<u8> {
    let bytes =
        encode_snapshot(&session.snapshot(), EncodeTarget::v1()).expect("actual canonical encode");
    assert!(bytes.len() <= 8192, "bounded synthetic canonical output");
    bytes
}
fn top(info: Option<HistoryGroupInfo>) -> String {
    info.map_or_else(||"null".into(),|g|format!(
        "{{\"firstRevision\":{},\"lastRevision\":{},\"transactions\":{},\"logicalBytes\":{}}}",
        rev(g.first_revision),rev(g.last_revision),g.transactions,g.logical_bytes))
}
fn queue<'a>(entries: impl Iterator<Item = &'a Arc<CommittedTransition>>) -> String {
    arr(entries.map(|e| {
        format!(
            "{{\"baseRevision\":{},\"revision\":{},\"logicalBytes\":{}}}",
            rev(e.base_revision()),
            rev(e.revision()),
            opt_number(e.handoff_charge())
        )
    }))
}
fn state(session: &TransactionSession, origin: &TransactionContext) -> String {
    let snap = session.snapshot();
    let ctx = session.context();
    let history = session.history_summary();
    let intake = session.history_handoffs();
    let outbound = session.outbound_handoffs();
    let bytes = canonical(session);
    let barrier = history.barrier.map_or_else(
        || "null".to_owned(),
        |b| {
            format!(
                "{{\"revision\":{},\"reason\":{}}}",
                rev(b.revision),
                q(&format!("{:?}", b.reason))
            )
        },
    );
    let gap = outbound.gap().map_or_else(
        || "null".to_owned(),
        |g| {
            format!(
                "{{\"fromRevision\":{},\"latestRevision\":{}}}",
                rev(g.from_revision()),
                rev(g.latest_revision())
            )
        },
    );
    let retired = arr(["G1", "G2", "H1", "P1", "P2", "G3", "P3"]
        .into_iter()
        .filter(|id| session.is_retired_id(&bid(id)))
        .map(q));
    format!(
        concat!(
            "{{\"document\":{},\"canonicalHex\":{},\"documentId\":{},\"revision\":{},\"sameLineage\":{},",
            "\"orderedIds\":{},\"rootChildIds\":{},\"retiredIds\":{},",
            "\"history\":{{\"undo\":{},\"redo\":{},\"logicalBytes\":{},\"barrier\":{},\"evictedThrough\":{},\"typingActive\":{},\"undoTop\":{},\"redoTop\":{}}},",
            "\"intake\":{{\"entries\":{},\"logicalBytes\":{},\"barrier\":{},\"evictedThrough\":{}}},",
            "\"outbound\":{{\"entries\":{},\"logicalBytes\":{},\"gap\":{}}}}}"
        ),
        std::str::from_utf8(&bytes).unwrap(),
        q(&hex(&bytes)),
        q(ctx.document_id.as_str()),
        rev(ctx.base_revision),
        ctx.same_lineage(origin),
        ids(snap.blocks().iter().map(|b| b.id())),
        ids(snap.root_child_ids()),
        retired,
        history.undo_groups,
        history.redo_groups,
        history.logical_bytes,
        barrier,
        opt_revision(history.evicted_through),
        history.typing_active,
        top(session.undo_top()),
        top(session.redo_top()),
        queue(intake.entries().iter()),
        intake.byte_charge(),
        opt_revision(intake.barrier()),
        opt_revision(intake.evicted_through()),
        queue(outbound.entries().iter()),
        outbound.byte_charge(),
        gap
    )
}
fn selection(projection: &SelectionProjection) -> String {
    match projection.mapping() {
        SelectionMapping::Unrequested => "{\"kind\":\"unrequested\"}".into(),
        SelectionMapping::MappedCaret(e) => format!(
            "{{\"kind\":\"caret\",\"id\":{},\"affinity\":{},\"units\":[{},{},{}],\"adjusted\":{},\"lastMechanicalByte\":{},\"revision\":{}}}",
            q(e.block_id().as_str()),
            q(match e.affinity() {
                Affinity::Before => "before",
                Affinity::After => "after",
            }),
            e.byte_offset(),
            e.boundary().utf16_code_unit(),
            e.boundary().grapheme_ordinal(),
            e.adjusted(),
            e.last_mechanical_byte(),
            rev(projection.context().base_revision)
        ),
        _ => "{\"kind\":\"other-observed-selection\"}".into(),
    }
}
fn parent(p: &Parent) -> String {
    match p {
        Parent::Root => "null".into(),
        Parent::Block(id) => q(id.as_str()),
    }
}
fn effects(transition: &CommittedTransition) -> String {
    arr(transition.effects().iter().map(|e| {
        let x=match &e.effect {
            OperationEffect::Insert{id,parent:p,index}=>format!(
                "{{\"kind\":\"insert\",\"id\":{},\"parent\":{},\"index\":{}}}",q(id.as_str()),parent(p),index),
            OperationEffect::Move{id,source_parent,source_index,destination_parent,destination_index}=>format!(
                "{{\"kind\":\"move\",\"id\":{},\"fromParent\":{},\"fromIndex\":{},\"toParent\":{},\"toIndex\":{}}}",
                q(id.as_str()),parent(source_parent),source_index,parent(destination_parent),destination_index),
            OperationEffect::TextSplice{id,start_byte,end_byte,inserted_text}=>format!(
                "{{\"kind\":\"text-splice\",\"id\":{},\"fromByte\":{},\"toByte\":{},\"text\":{}}}",q(id.as_str()),start_byte,end_byte,q(inserted_text)),
            OperationEffect::Mark{id,start_byte,end_byte,mark,action}=>format!(
                "{{\"kind\":\"mark\",\"id\":{},\"fromByte\":{},\"toByte\":{},\"mark\":{},\"action\":{}}}",q(id.as_str()),start_byte,end_byte,q(mark.discriminator()),q(&format!("{action:?}"))),
            _=>"{\"kind\":\"other-observed-effect\"}".into(),
        };
        format!("{{\"operationIndex\":{},\"effect\":{}}}",e.operation_index,x)
    }))
}
fn result_json(
    outcome: Result<SelectionTransactionOutcome, TransactionError>,
    requested: Option<String>,
) -> String {
    match outcome {
        Ok(result) => {
            let selected = selection(result.selection());
            match result.transaction() {
                TransactionOutcome::Changed(t) => {
                    let replay=t.history_replay().map_or_else(||"null".to_owned(),|h|format!(
                        "{{\"direction\":{},\"transactions\":{},\"records\":{},\"affectedIds\":{},\"rootTouched\":{}}}",
                        q(match h.direction(){HistoryDirection::Undo=>"undo",HistoryDirection::Redo=>"redo"}),
                        h.transaction_count(),h.record_count(),ids(h.affected_ids()),h.root_touched()));
                    format!(
                        concat!(
                            "{{\"kind\":\"changed\",\"baseRevision\":{},\"revision\":{},",
                            "\"effects\":{},\"replay\":{},\"requested\":{},\"selection\":{}}}"
                        ),
                        rev(t.base_revision()),
                        rev(t.revision()),
                        effects(t),
                        replay,
                        requested.unwrap_or_else(|| "null".into()),
                        selected
                    )
                }
                TransactionOutcome::NoChange { revision, .. } => format!(
                    "{{\"kind\":\"no-change\",\"revision\":{},\"selection\":{}}}",
                    rev(*revision),
                    selected
                ),
            }
        }
        Err(TransactionError::Rejected(d)) => format!(
            "{{\"kind\":\"rejected\",\"class\":{},\"reason\":{},\"profile\":{},\"operationIndex\":{}}}",
            q(d.class()),
            q(d.reason()),
            q(d.profile()),
            opt_number(d.operation_index())
        ),
        Err(e) => format!(
            "{{\"kind\":\"other-native-error\",\"actual\":{}}}",
            q(&format!("{e:?}"))
        ),
    }
}
fn same_entries<'a>(
    before: &[Arc<CommittedTransition>],
    after: impl Iterator<Item = &'a Arc<CommittedTransition>>,
) -> bool {
    let after = after.collect::<Vec<_>>();
    before.len() == after.len() && before.iter().zip(after).all(|(a, b)| Arc::ptr_eq(a, b))
}
fn stage(
    rows: &mut Vec<String>,
    name: &str,
    session: &mut TransactionSession,
    origin: &TransactionContext,
    apply: impl FnOnce(&mut TransactionSession) -> String,
) {
    let before_snap = session.snapshot();
    let before_intake = session
        .history_handoffs()
        .entries()
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    let before_outbound = session
        .outbound_handoffs()
        .entries()
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    let before = state(session, origin);
    let result = apply(session);
    let after = state(session, origin);
    let same_snapshot = Arc::ptr_eq(&before_snap, &session.snapshot());
    let same_handoff = same_entries(&before_intake, session.history_handoffs().entries().iter())
        && same_entries(
            &before_outbound,
            session.outbound_handoffs().entries().iter(),
        );
    rows.push(format!("{{\"stage\":{},\"before\":{},\"result\":{},\"after\":{},\"sameSnapshot\":{},\"sameHandoffIdentity\":{}}}",
      q(name),before,result,after,same_snapshot,same_handoff));
}
fn edit(
    session: &mut TransactionSession,
    context: TransactionContext,
    operations: Vec<Operation>,
    request: SelectionRequest,
    requested: Option<String>,
) -> String {
    result_json(
        session.apply_with_selection(
            TransactionBatch {
                context,
                operations,
            },
            request,
        ),
        requested,
    )
}
fn replace(id: &str, start: i64, end: i64, text: &str) -> Operation {
    Operation::ReplaceText {
        target: bid(id),
        start_byte: start,
        end_byte: end,
        text: text.into(),
    }
}
fn insert(parent: &str, index: usize, block: Block) -> Operation {
    Operation::Insert {
        parent: Parent::Block(bid(parent)),
        index,
        block,
    }
}
fn caret(context: &TransactionContext, byte: i64) -> SelectionRequest {
    SelectionRequest::Caret(AnchorRequest::new(
        context.clone(),
        bid("P1"),
        TextOffset::new(OffsetUnit::Utf8Byte, byte),
        Affinity::After,
    ))
}
fn refused_decode(bytes: &[u8]) -> String {
    match decode_snapshot(bytes) {
        Err(DecodeError::Rejected(d)) => format!(
            "{{\"kind\":\"rejected\",\"class\":{},\"reason\":{},\"profile\":{},\"opened\":false}}",
            q(d.class().id()),
            q(d.reason()),
            q(d.profile())
        ),
        Err(e) => format!(
            "{{\"kind\":\"other-native-error\",\"actual\":{},\"opened\":false}}",
            q(&format!("{e:?}"))
        ),
        Ok(_) => "{\"kind\":\"unexpected-decode\",\"opened\":false}".into(),
    }
}
fn main() {
    // Only the owner runner supplies exact generated files and finite options.
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(args.len(), 7, "fixed synthetic argument roles");
    let seed = args[0].parse::<u32>().unwrap();
    assert!(SEEDS.contains(&seed));
    let end = args[1].parse::<i64>().unwrap();
    let bad = args[2].parse::<i64>().unwrap();
    assert!([4, 5, 6, 13].contains(&end) && [2, 3].contains(&bad));
    let suffix = &args[3];
    let p3 = &args[4];
    assert!(matches!(suffix.as_str(), "!" | "?") && matches!(p3.as_str(), "side" | "note"));
    let groups = args[5].split(',').collect::<Vec<_>>();
    let positions = groups
        .iter()
        .map(|g| {
            GROUPS
                .iter()
                .position(|v| v == g)
                .expect("registered group")
        })
        .collect::<Vec<_>>();
    assert!(!positions.is_empty() && positions.windows(2).all(|p| p[0] < p[1]));
    assert!(groups.contains(&"append"), "target group required");
    let dir = Path::new(&args[6]);
    let original = read_input(dir, "original.json");
    let alternate = read_input(dir, "alternate.json");
    let unsupported = read_input(dir, "unsupported-version.json");
    let unknown = read_input(dir, "unknown-shape.json");
    let mut session = known(&original);
    let origin = session.context();
    let alt = known(&alternate);
    let original_canonical = canonical(&session);
    let alt_canonical = canonical(&alt);
    let alt_equal = original_canonical == alt_canonical;
    let mut rows = vec![format!(
        "{{\"stage\":\"initial\",\"after\":{}}}",
        state(&session, &origin)
    )];
    let unsupported_result = refused_decode(&unsupported);
    let unknown_result = refused_decode(&unknown);
    let input_controls = format!(
        "{{\"alternateCanonicalHex\":{},\"sameCanonical\":{},\"distinctAlternateLineage\":{},\"alternateRevision\":{},\"unsupportedVersion\":{},\"unknownShape\":{}}}",
        q(&hex(&alt_canonical)),
        alt_equal,
        !alt.context().same_lineage(&origin),
        rev(alt.context().base_revision),
        unsupported_result,
        unknown_result
    );
    for group in &groups {
        match *group {
            "structure" => {
                stage(
                    &mut rows,
                    "insert-group-and-paragraph",
                    &mut session,
                    &origin,
                    |s| {
                        edit(
                            s,
                            s.context(),
                            vec![
                                insert("G1", 1, Block::group(bid("G3"), vec![])),
                                insert("G3", 0, Block::paragraph(bid("P3"), p3.clone())),
                            ],
                            SelectionRequest::Unrequested,
                            None,
                        )
                    },
                );
                stage(&mut rows, "move-group", &mut session, &origin, |s| {
                    edit(
                        s,
                        s.context(),
                        vec![Operation::Move {
                            target: MoveTarget::Block(bid("G3")),
                            parent: Parent::Block(bid("G2")),
                            index: 1,
                        }],
                        SelectionRequest::Unrequested,
                        None,
                    )
                });
            }
            "append" => stage(&mut rows, "append-mark", &mut session, &origin, |s| {
                let ctx = s.context();
                let original = s
                    .selection_read_view()
                    .resolve(caret(&ctx, end))
                    .expect("actual original caret");
                edit(
                    s,
                    ctx.clone(),
                    vec![
                        replace("P1", end, end, suffix),
                        Operation::EditMark {
                            target: bid("P1"),
                            start_byte: 0,
                            end_byte: 1,
                            mark: "bold".into(),
                            action: MarkEditAction::Apply,
                        },
                    ],
                    caret(&ctx, end),
                    Some(selection(&original)),
                )
            }),
            "refusals" => {
                stage(
                    &mut rows,
                    "reject-late-invalid-scalar",
                    &mut session,
                    &origin,
                    |s| {
                        edit(
                            s,
                            s.context(),
                            vec![replace("P2", 0, 1, "K"), replace("P1", bad, bad, "X")],
                            SelectionRequest::Unrequested,
                            None,
                        )
                    },
                );
                stage(
                    &mut rows,
                    "reject-late-duplicate-id",
                    &mut session,
                    &origin,
                    |s| {
                        edit(
                            s,
                            s.context(),
                            vec![
                                replace("P2", 0, 1, "K"),
                                insert("G1", 1, Block::paragraph(bid("P2"), "duplicate".into())),
                            ],
                            SelectionRequest::Unrequested,
                            None,
                        )
                    },
                );
                stage(
                    &mut rows,
                    "reject-stale-original-context",
                    &mut session,
                    &origin,
                    |s| {
                        edit(
                            s,
                            origin.clone(),
                            vec![replace("P2", 0, 1, "K")],
                            SelectionRequest::Unrequested,
                            None,
                        )
                    },
                );
            }
            "history" => {
                for (name, direction) in [
                    ("undo-append-mark", HistoryDirection::Undo),
                    ("redo-append-mark", HistoryDirection::Redo),
                ] {
                    stage(&mut rows, name, &mut session, &origin, |s| {
                        let actual = match direction {
                            HistoryDirection::Undo => s.undo(s.context()),
                            HistoryDirection::Redo => s.redo(s.context()),
                        };
                        match actual {
                            Ok(UndoOutcome::Restored(r)) => result_json(Ok(r), None),
                            Ok(UndoOutcome::EmptyHistory { context, .. }) => format!(
                                "{{\"kind\":\"empty-history\",\"revision\":{}}}",
                                rev(context.base_revision)
                            ),
                            Err(e) => result_json(Err(e), None),
                        }
                    });
                }
            }
            _ => unreachable!("finite groups"),
        }
    }
    let before = state(&session, &origin);
    let bytes = canonical(&session);
    let original_ptr = session.snapshot();
    let fresh = known(&bytes);
    let fresh_bytes = canonical(&fresh);
    rows.push(format!("{{\"stage\":\"fresh-import-canonical\",\"before\":{},\"result\":{{\"kind\":\"fresh-import\",\"sameCanonical\":{},\"distinctLineage\":{},\"originalPreserved\":{}}},\"after\":{}}}",
        before,bytes==fresh_bytes,!fresh.context().same_lineage(&origin),
        Arc::ptr_eq(&original_ptr,&session.snapshot())&&state(&session,&origin)==before,state(&fresh,&origin)));
    println!(
        "{{\"schema\":\"qa025-native-observation-v1\",\"seed\":{},\"groups\":{},\"inputControls\":{},\"rows\":{}}}",
        seed,
        arr(groups.iter().map(|g| q(g))),
        input_controls,
        arr(rows)
    );
}
