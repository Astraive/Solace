//! Off-default sealed original synthetic verification. It owns its own
//! actual registry, accepts no document bytes, key or arbitrary action from
//! the host, and returns only a bounded complete observation of the fixed
//! registered fixture. Not a production history or import API.
use crate::{
    bridge_errors::{encode_bootstrap, encode_dispatch, encode_exchange},
    bridge_exchange::PreviewSummary,
    bridge_patches::verification_selection,
    build_and_load::BootstrapError,
    handles::{DispatchReceipt, HandleKey, HandleRegistry, VerificationReplay},
};
use solace_codec::{
    decode_error::DecodeError,
    encode::EncodeTarget,
    import_preview::{Coverage, PreviewOutcome, PreviewReportLimit, SourceDigestStatus},
};
use solace_core::{
    Revision,
    model::{BlockId, BlockProperties, BlockType},
    rich_text::Mark,
    selection_mapping::SelectionProjection,
    transactions::{CommittedTransition, TransactionContext, TransactionOutcome},
    undo::{HistoryBarrier, HistoryBarrierReason, HistoryDirection, HistoryGroupInfo, UndoOutcome},
};
use std::{fmt::Write, sync::Arc};

const SEED: &[u8] = include_bytes!("../../../tests/fixtures/wasm/parity-v1/portable-A.json");
const INITIAL: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/parity-v1/initial-selection.bin");
const FRESH_SELECTION: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/parity-v1/fresh-import-selection.bin");
const UNSUPPORTED: &[u8] = include_bytes!(
    "../../../tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json"
);
const MAX_BODY: usize = 16_384;
const MAX_RECEIPT: usize = 1_048_576;
const SCOPE: &str = "wasm010-sealed-parity-fixture-v1";
const ID: &str = "wasm010-core026-portable-history";
type Observed<T> = Result<T, &'static str>;

enum Action {
    Dispatch(&'static [u8]),
    Replay(HistoryDirection),
}
macro_rules! command {
    ($name:literal) => {
        Action::Dispatch(include_bytes!(concat!(
            "../../../tests/fixtures/wasm/parity-v1/",
            $name,
            ".bin"
        )))
    };
}
const STEPS: [(&str, Action); 21] = [
    ("empty-undo", Action::Replay(HistoryDirection::Undo)),
    ("insert-nested", command!("insert-nested")),
    ("select-backward", command!("select-backward")),
    ("move-subtree", command!("move-subtree")),
    ("replace-and-format", command!("replace-and-format")),
    (
        "failed-staged-duplicate",
        command!("failed-staged-duplicate"),
    ),
    ("rejected-cycle", command!("rejected-cycle")),
    ("reject-stale", command!("reject-stale")),
    ("legal-noop", command!("legal-noop")),
    ("undo-format", Action::Replay(HistoryDirection::Undo)),
    ("undo-move", Action::Replay(HistoryDirection::Undo)),
    ("undo-insert", Action::Replay(HistoryDirection::Undo)),
    ("redo-retained-refusal", command!("redo-retained-refusal")),
    ("redo-insert", Action::Replay(HistoryDirection::Redo)),
    ("redo-move", Action::Replay(HistoryDirection::Redo)),
    ("redo-format", Action::Replay(HistoryDirection::Redo)),
    ("delete-anchored", command!("delete-anchored")),
    ("undo-delete", Action::Replay(HistoryDirection::Undo)),
    ("nochange-retains-redo", command!("nochange-retains-redo")),
    ("divergent-property", command!("divergent-property")),
    ("redo-empty", Action::Replay(HistoryDirection::Redo)),
];

fn rev(r: Revision) -> u64 {
    u64::from_le_bytes(r.bridge_v1_bytes())
}
fn hex(data: &[u8]) -> Observed<String> {
    if data.len() > MAX_BODY {
        return Err("parity-observation-limit");
    }
    let mut out = String::new();
    out.try_reserve_exact(
        data.len()
            .checked_mul(2)
            .ok_or("parity-observation-limit")?,
    )
    .map_err(|_| "parity-observation-unavailable")?;
    for b in data {
        write!(&mut out, "{b:02x}").map_err(|_| "parity-observation-unavailable")?;
    }
    Ok(out)
}
// All dynamic labels are finite existing owner codes or fixed original
// ASCII fixture IDs. Never quote arbitrary input or private document text.
fn label(s: &str) -> Observed<String> {
    if s.is_empty()
        || s.len() > 256
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:-|".contains(&b))
    {
        return Err("parity-observation-unavailable");
    }
    Ok(format!("\"{s}\""))
}
fn labels<'a>(values: impl Iterator<Item = &'a str>) -> Observed<String> {
    let rows = values.map(label).collect::<Observed<Vec<_>>>()?;
    Ok(format!("[{}]", rows.join(",")))
}
fn option_rev(r: Option<Revision>) -> String {
    r.map_or_else(|| "null".to_owned(), |r| format!("\"{}\"", rev(r)))
}
fn barrier(b: Option<HistoryBarrier>) -> String {
    b.map_or_else(
        || "null".to_owned(),
        |b| {
            format!(
                "{{\"revision\":\"{}\",\"reason\":\"{}\"}}",
                rev(b.revision),
                match b.reason {
                    HistoryBarrierReason::OverBudget => "over-budget",
                    HistoryBarrierReason::ExternalChange => "external-change",
                }
            )
        },
    )
}
fn groups(gs: &[HistoryGroupInfo]) -> String {
    let rows=gs.iter().map(|g|format!("{{\"firstRevision\":\"{}\",\"lastRevision\":\"{}\",\"transactions\":{},\"logicalBytes\":{}}}",
        rev(g.first_revision), rev(g.last_revision),g.transactions,g.logical_bytes)).collect::<Vec<_>>();
    format!("[{}]", rows.join(","))
}
fn queue<'a>(entries: impl Iterator<Item = &'a Arc<CommittedTransition>>) -> Observed<String> {
    let rows = entries
        .map(|t| {
            let n = t.handoff_charge().ok_or("parity-observation-unavailable")?;
            Ok(format!(
                "{{\"baseRevision\":\"{}\",\"revision\":\"{}\",\"logicalBytes\":{n}}}",
                rev(t.base_revision()),
                rev(t.revision())
            ))
        })
        .collect::<Observed<Vec<_>>>()?;
    Ok(format!("[{}]", rows.join(",")))
}

struct Marker {
    selection_hex: String,
    normalized_hex: Option<String>,
    revision: Revision,
}
impl Marker {
    fn actual(projection: &SelectionProjection) -> Observed<Self> {
        let (selection, normalized) = verification_selection(projection.mapping())
            .map_err(|_| "parity-observation-unavailable")?;
        Ok(Self {
            selection_hex: hex(&selection)?,
            normalized_hex: normalized.as_deref().map(hex).transpose()?,
            revision: projection.context().base_revision,
        })
    }
    fn selection_field(&self) -> String {
        format!("\"{}\"", self.selection_hex)
    }
    fn normalized_field(&self) -> String {
        self.normalized_hex
            .as_ref()
            .map_or_else(|| "null".to_owned(), |s| format!("\"{s}\""))
    }
}
fn same_scope(a: &TransactionContext, b: &TransactionContext) -> bool {
    a.same_lineage(b)
        && a.document_id == b.document_id
        && a.schema_identity == b.schema_identity
        && a.validation_profile == b.validation_profile
}
fn same_context(a: &TransactionContext, b: &TransactionContext) -> bool {
    same_scope(a, b) && a.base_revision == b.base_revision
}

// Reader for the exact, already-captured original synthetic SPS1 only.
// Compare actual complete ordered projection with its same current immutable
// owner before authentic adoption. The independent QA comparator separately
// parses the retained raw bytes and compares independently authored literals.
struct Reader<'a> {
    tail: &'a [u8],
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Observed<&'a [u8]> {
        let (head, tail) = self
            .tail
            .split_at_checked(n)
            .ok_or("parity-capture-incomplete")?;
        self.tail = tail;
        Ok(head)
    }
    fn eq(&mut self, v: &[u8]) -> Observed<()> {
        if self.take(v.len())? != v {
            return Err("parity-capture-mismatch");
        }
        Ok(())
    }
    fn ident(&mut self, s: &str) -> Observed<()> {
        self.eq(&u16::try_from(s.len())
            .map_err(|_| "parity-capture-mismatch")?
            .to_le_bytes())?;
        self.eq(s.as_bytes())
    }
    fn size(&mut self, n: usize) -> Observed<()> {
        self.eq(&u32::try_from(n)
            .map_err(|_| "parity-capture-mismatch")?
            .to_le_bytes())
    }
}
fn validate_projection(r: &HandleRegistry, k: &HandleKey, bytes: &[u8]) -> Observed<()> {
    let dc = r.dispatch_context(k).map_err(|_| "parity-owner")?;
    let session = r
        .document(k)
        .map_err(|_| "parity-owner")?
        .verification_projected()
        .ok_or("parity-owner")?;
    let captured = session.revisioned_snapshot();
    if !same_context(dc.context(), captured.context())
        || session.projection_bytes() != bytes.len() as u64
    {
        return Err("parity-capture-mismatch");
    }
    let mut v = Reader { tail: bytes };
    v.eq(b"SPS1")?;
    v.eq(&1u16.to_le_bytes())?;
    v.eq(&0u16.to_le_bytes())?;
    v.size(bytes.len())?;
    v.eq(&dc.stamp().to_le_bytes())?;
    v.ident(dc.context().document_id.as_str())?;
    v.ident(dc.context().schema_identity.id())?;
    v.eq(&dc.context().schema_identity.version().to_le_bytes())?;
    v.ident(&dc.context().validation_profile)?;
    v.ident("uax29-17.0.0-default-egc")?;
    v.eq(&captured.revision().bridge_v1_bytes())?;
    let m = captured.view();
    v.size(m.root_child_ids().len())?;
    for id in m.root_child_ids() {
        v.ident(id.as_str())?;
    }
    v.size(m.blocks().len())?;
    for row in m.blocks() {
        v.ident(row.id().as_str())?;
        let kind = match (row.block_type(), row.properties()) {
            (BlockType::Group, BlockProperties::Empty) => [0, 0],
            (BlockType::Paragraph, BlockProperties::Empty) => [1, 0],
            (BlockType::Heading, BlockProperties::Heading { level }) => [2, level.get()],
            _ => return Err("parity-capture-mismatch"),
        };
        v.eq(&kind)?;
        v.size(row.child_ids().len())?;
        for id in row.child_ids() {
            v.ident(id.as_str())?;
        }
        let text = row.text().unwrap_or("");
        v.size(text.len())?;
        v.eq(text.as_bytes())?;
        let runs = row.rich_text().map_or(&[][..], |rich| rich.runs());
        v.size(runs.len())?;
        for run in runs {
            v.size(run.start_byte())?;
            v.size(run.end_byte())?;
            let bits = u8::from(run.marks().contains(Mark::Bold))
                | (u8::from(run.marks().contains(Mark::Emphasis)) << 1);
            v.eq(&[bits])?;
        }
    }
    if !v.tail.is_empty() {
        return Err("parity-capture-mismatch");
    }
    Ok(())
}

fn state(
    r: &mut HandleRegistry,
    k: &HandleKey,
    origin: &TransactionContext,
    marker: &Marker,
) -> Observed<String> {
    let before = r.dispatch_context(k).map_err(|_| "parity-owner")?;
    if !same_scope(origin, before.context()) || marker.revision != before.context().base_revision {
        return Err("parity-context-mismatch");
    }
    let snapshot = r.begin_snapshot(k).map_err(|_| "parity-capture")?;
    let info = r.transfer_info(&snapshot).map_err(|_| "parity-capture")?;
    if info.total as usize > MAX_BODY
        || info.stamp != Some(before.stamp())
        || !info
            .context
            .as_ref()
            .is_some_and(|c| same_context(c, before.context()))
    {
        return Err("parity-capture-mismatch");
    }
    let body = r
        .transfer_chunk(&snapshot, 0)
        .map_err(|_| "parity-capture")?;
    if body.len() != info.total as usize {
        return Err("parity-capture-incomplete");
    }
    r.finish_output(&snapshot).map_err(|_| "parity-capture")?;
    // The complete checked owned projection is retained for the actual
    // local capture acknowledgement; no hidden read on ordinary dispatch.
    validate_projection(r, k, &body)?;
    let adopted = r
        .adopt_snapshot(k, &snapshot)
        .map_err(|_| "parity-capture-adoption")?;
    let export = r
        .begin_export(k, Some(EncodeTarget::v1()))
        .map_err(|_| "parity-export")?;
    let export_info = r.transfer_info(&export).map_err(|_| "parity-export")?;
    if export_info.total as usize > MAX_BODY
        || export_info.stamp != Some(before.stamp())
        || !export_info
            .context
            .as_ref()
            .is_some_and(|c| same_context(c, before.context()))
    {
        return Err("parity-export-mismatch");
    }
    let portable = r.transfer_chunk(&export, 0).map_err(|_| "parity-export")?;
    if portable.len() != export_info.total as usize {
        return Err("parity-export-incomplete");
    }
    r.finish_output(&export).map_err(|_| "parity-export")?;
    let s = r
        .document(k)
        .map_err(|_| "parity-owner")?
        .verification_projected()
        .ok_or("parity-owner")?;
    if !same_context(&s.context(), before.context()) {
        return Err("parity-context-mismatch");
    }
    let h = s
        .verification_history()
        .ok_or("parity-history-unavailable")?;
    let actual_retired = ["G3", "P3"]
        .into_iter()
        .filter(|id| s.is_retired_id(&BlockId::new(id).expect("fixed fixture ID")));
    let history = s.history_handoffs();
    let outbound = s.outbound_handoffs();
    let gap = outbound.gap().map_or_else(
        || "null".to_owned(),
        |gap| {
            format!(
                "{{\"fromRevision\":\"{}\",\"latestRevision\":\"{}\"}}",
                rev(gap.from_revision()),
                rev(gap.latest_revision())
            )
        },
    );
    Ok(format!(
        concat!(
            "{{\"snapshotHex\":\"{}\",\"portableHex\":\"{}\",\"selectionHex\":{},\"normalizedHex\":{},\"selectionRevision\":\"{}\",\"revision\":\"{}\",\"sameLineage\":{},",
            "\"history\":{{\"undo\":{},\"redo\":{},\"logicalBytes\":{},\"typingActive\":{},\"activeRun\":{},\"barrier\":{},\"evictedThrough\":{}}},",
            "\"retired\":{},\"projectionBytes\":{},\"adoptionHex\":\"{}\",",
            "\"historyQueue\":{{\"entries\":{},\"logicalBytes\":{},\"barrier\":{},\"evictedThrough\":{}}},",
            "\"outboundQueue\":{{\"entries\":{},\"logicalBytes\":{},\"gap\":{}}}}}"
        ),
        hex(&body)?,
        hex(&portable)?,
        marker.selection_field(),
        marker.normalized_field(),
        rev(marker.revision),
        rev(s.context().base_revision),
        s.context().same_lineage(origin),
        groups(&h.undo),
        groups(&h.redo),
        h.summary.logical_bytes,
        h.summary.typing_active,
        h.active_run
            .map_or_else(|| "null".to_owned(), |n| format!("\"{n}\"")),
        barrier(h.summary.barrier),
        option_rev(h.summary.evicted_through),
        labels(actual_retired)?,
        s.projection_bytes(),
        hex(&adopted)?,
        queue(history.entries().iter())?,
        history.byte_charge(),
        option_rev(history.barrier()),
        option_rev(history.evicted_through()),
        queue(outbound.entries().iter())?,
        outbound.byte_charge(),
        gap
    ))
}

fn preview_json(v: PreviewSummary) -> Observed<String> {
    let outcome = match v.outcome {
        PreviewOutcome::ValidatedCompatible => "validated-compatible",
        PreviewOutcome::InspectionOnlyPreserved => "inspection-only-preserved",
        PreviewOutcome::RejectedUnsupported => "rejected-unsupported",
        PreviewOutcome::RejectedInvalid => "rejected-invalid",
        PreviewOutcome::RejectedReportLimit => "rejected-report-limit",
        PreviewOutcome::Unavailable => "unavailable",
    };
    let coverage = match v.coverage {
        Coverage::Complete => "complete",
        Coverage::Partial => "partial",
    };
    let digest = match v.digest_status {
        SourceDigestStatus::NotComputed => "not-computed",
    };
    let limit = match v.report_limit {
        None => "null",
        Some(PreviewReportLimit::Records) => "\"records\"",
        Some(PreviewReportLimit::Bytes) => "\"bytes\"",
    };
    let diagnostic = match v.diagnostic {
        None => "null".to_owned(),
        Some(DecodeError::Rejected(d)) => {
            label(&encode_bootstrap(BootstrapError::PortableRejected(d)))?
        }
        Some(DecodeError::Internal(_)) => return Err("parity-preview-unavailable"),
    };
    let identity = if let Some(i) = v.identity {
        format!(
            r#"{{"format":{},"formatVersion":{},"encoding":{},"schemaId":{},"schemaVersion":{},"validationProfile":{},"segmentationProfile":{},"requiredFeatures":{},"optionalFeatures":{}}}"#,
            label(i.format)?,
            i.format_version,
            label(i.encoding)?,
            label(i.schema_id)?,
            i.schema_version,
            label(i.validation_profile)?,
            label(i.segmentation_profile)?,
            i.required_features,
            i.optional_features
        )
    } else {
        "null".to_owned()
    };
    Ok(format!(
        r#"{{"outcome":"{outcome}","coverage":"{coverage}","sourceByteLength":{},"digestStatus":"{digest}","findingCount":{},"pendingKnown":{},"diagnostic":{diagnostic},"reportLimit":{limit},"identity":{identity}}}"#,
        v.source_byte_length, v.finding_count, v.pending_known
    ))
}

fn explicit_exchange(
    r: &mut HandleRegistry,
    k: &HandleKey,
    origin: &TransactionContext,
    marker: &Marker,
) -> Observed<String> {
    let before = state(r, k, origin, marker)?;
    let export = r
        .begin_export(k, Some(EncodeTarget::v1()))
        .map_err(|_| "parity-export")?;
    let exported = r.transfer_chunk(&export, 0).map_err(|_| "parity-export")?;
    r.finish_output(&export).map_err(|_| "parity-export")?;
    if exported.len() > MAX_BODY {
        return Err("parity-observation-limit");
    }
    let bad_target = match r.begin_export(
        k,
        Some(EncodeTarget {
            format_version: 2,
            ..EncodeTarget::v1()
        }),
    ) {
        Ok(_) => return Err("parity-incompatible-target-admitted"),
        Err(e) => encode_exchange(e),
    };
    let bad = r
        .begin_import(
            Some(EncodeTarget::v1()),
            u32::try_from(UNSUPPORTED.len()).map_err(|_| "parity-import")?,
        )
        .map_err(|_| "parity-import")?;
    r.push_import_chunk(&bad, 0, UNSUPPORTED)
        .map_err(|_| "parity-import")?;
    let bad_preview = r.preview_import(&bad).map_err(|_| "parity-preview")?;
    let bad_accept = match r.accept_import(&bad) {
        Ok(_) => return Err("parity-incompatible-source-admitted"),
        Err(e) => encode_exchange(e),
    };
    if r.live_count() != 1 || bad_preview.pending_known {
        return Err("parity-incompatible-source-admitted");
    }
    let upload = r
        .begin_import(
            Some(EncodeTarget::v1()),
            u32::try_from(exported.len()).map_err(|_| "parity-import")?,
        )
        .map_err(|_| "parity-import")?;
    r.push_import_chunk(&upload, 0, &exported)
        .map_err(|_| "parity-import")?;
    let known = r.preview_import(&upload).map_err(|_| "parity-preview")?;
    if !known.pending_known || r.live_count() != 1 {
        return Err("parity-preview-not-pending");
    }
    let fresh = r.accept_import(&upload).map_err(|_| "parity-import")?;
    let fresh_context = r.dispatch_context(&fresh).map_err(|_| "parity-owner")?;
    let fresh_distinct = !fresh_context.context().same_lineage(origin);
    let live_after = r.live_count();
    if !fresh_distinct || fresh_context.stamp() != 2 || live_after != 2 {
        return Err("parity-import-lineage");
    }
    let fresh_response = r
        .dispatch(&fresh, &fresh, FRESH_SELECTION)
        .map_err(|_| "parity-fresh-selection")?;
    if !matches!(
        fresh_response.outcome().transaction(),
        TransactionOutcome::NoChange { .. }
    ) {
        return Err("parity-fresh-selection");
    }
    let fresh_marker = Marker::actual(fresh_response.outcome().selection())?;
    let fresh_response = fresh_response
        .into_compact_bytes()
        .map_err(|_| "parity-fresh-selection")?;
    let fresh_state = state(r, &fresh, fresh_context.context(), &fresh_marker)?;
    r.close(&fresh).map_err(|_| "parity-close")?;
    let live_after_close = r.live_count();
    let after = state(r, k, origin, marker)?;
    if before != after || live_after_close != 1 {
        return Err("parity-original-changed");
    }
    Ok(format!(
        r#"{{"originalBefore":{before},"sourceHex":"{}","knownPreview":{},"freshDistinctLineage":{fresh_distinct},"freshSelectionResponseHex":"{}","fresh":{fresh_state},"liveAfterImport":{live_after},"liveAfterCloseFresh":{live_after_close},"badTargetDiagnostic":{},"badSourceHex":"{}","badPreview":{},"badAcceptDiagnostic":{},"originalAfter":{after}}}"#,
        hex(&exported)?,
        preview_json(known)?,
        hex(&fresh_response)?,
        label(&bad_target)?,
        hex(UNSUPPORTED)?,
        preview_json(bad_preview)?,
        label(&bad_accept)?
    ))
}

fn result_receipt(receipt: DispatchReceipt, marker: &mut Marker) -> Observed<String> {
    let actual = receipt.outcome();
    let (source, successor) = match actual.transaction() {
        TransactionOutcome::Changed(t) => (t.context(), t.revision()),
        TransactionOutcome::NoChange { context, revision } => (context, *revision),
    };
    if !same_scope(source, actual.selection().context())
        || actual.selection().context().base_revision != successor
    {
        return Err("parity-selection-context");
    }
    let (kind, replay) = match actual.transaction() {
        TransactionOutcome::Changed(t) => {
            if let Some(h) = t.history_replay() {
                let direction = match h.direction() {
                    HistoryDirection::Undo => "undo",
                    HistoryDirection::Redo => "redo",
                };
                (
                    "replay",
                    format!(
                        "{{\"direction\":\"{direction}\",\"transactionCount\":{},\"recordCount\":{},\"affectedBlockIds\":{},\"rootListChanged\":{}}}",
                        h.transaction_count(),
                        h.record_count(),
                        labels(h.affected_ids().iter().map(BlockId::as_str))?,
                        h.root_touched()
                    ),
                )
            } else {
                ("changed", "null".to_owned())
            }
        }
        TransactionOutcome::NoChange { .. } => ("no-change", "null".to_owned()),
    };
    let counts = match actual.transaction() {
        TransactionOutcome::Changed(t) => t
            .effects()
            .iter()
            .map(|e| {
                format!(
                    r#"{{"operationIndex":{},"liveBlocks":{},"textBytes":{},"propertyBytes":{}}}"#,
                    e.operation_index,
                    e.counts.live_blocks,
                    e.counts.text_bytes,
                    e.counts.property_bytes
                )
            })
            .collect::<Vec<_>>()
            .join(","),
        TransactionOutcome::NoChange { .. } => String::new(),
    };
    *marker = Marker::actual(actual.selection())?;
    let response = receipt
        .into_compact_bytes()
        .map_err(|_| "parity-response-unavailable")?;
    if kind == "replay" && response.get(..4) != Some(b"SCR1") {
        return Err("parity-replay-response");
    }
    if kind != "replay" && response.get(..4) != Some(b"SCP1") {
        return Err("parity-ordinary-response");
    }
    Ok(format!(
        "{{\"kind\":\"{kind}\",\"responseHex\":\"{}\",\"selectionHex\":{},\"normalizedHex\":{},\"diagnostic\":null,\"replay\":{replay},\"operationCounts\":[{counts}],\"revision\":\"{}\",\"barrier\":null}}",
        hex(&response)?,
        marker.selection_field(),
        marker.normalized_field(),
        rev(marker.revision)
    ))
}
fn refusal(error: crate::handles::DispatchHandleError, revision: Revision) -> Observed<String> {
    let raw = encode_dispatch(error);
    // Only actual typed definite rejections count. Internal/uncertain
    // observations abort the fixture rather than fabricate retained state.
    if !raw.starts_with("dispatch-rejected|") {
        return Err("parity-dispatch-unavailable");
    }
    Ok(format!(
        "{{\"kind\":\"rejected\",\"responseHex\":null,\"selectionHex\":null,\"normalizedHex\":null,\"diagnostic\":{},\"replay\":null,\"operationCounts\":[],\"revision\":\"{}\",\"barrier\":null}}",
        label(&raw)?,
        rev(revision)
    ))
}

/// One finite original synthetic procedure. No public caller can provide a
/// model, operation, target, handle, historical coordinate or byte body.
pub fn run_sealed_fixture() -> Observed<Vec<u8>> {
    let mut registry = HandleRegistry::new();
    let key = registry
        .open_dispatch_known_portable(SEED)
        .map_err(|_| "parity-seed")?;
    let origin = registry
        .dispatch_context(&key)
        .map_err(|_| "parity-owner")?;
    let initial = registry
        .dispatch(&key, &key, INITIAL)
        .map_err(|_| "parity-initial-selection")?;
    if !matches!(
        initial.outcome().transaction(),
        TransactionOutcome::NoChange { .. }
    ) {
        return Err("parity-initial-selection");
    }
    let mut marker = Marker::actual(initial.outcome().selection())?;
    // Consume the actual initial no-change receipt, not a predicted caret.
    initial
        .into_compact_bytes()
        .map_err(|_| "parity-response-unavailable")?;
    let mut out = String::new();
    out.try_reserve_exact(MAX_RECEIPT)
        .map_err(|_| "parity-observation-unavailable")?;
    write!(
        &mut out,
        "{{\"scope\":\"{SCOPE}\",\"fixtureId\":\"{ID}\",\"fixtureRevision\":1,\"steps\":["
    )
    .map_err(|_| "parity-observation-unavailable")?;
    for (i, (id, action)) in STEPS.iter().enumerate() {
        let before = state(&mut registry, &key, origin.context(), &marker)?;
        let context = registry
            .dispatch_context(&key)
            .map_err(|_| "parity-owner")?;
        let revision = context.context().base_revision;
        // Record the actual submitted command bytes (or actual direction and
        // checked base) from the very same selected action, not the oracle.
        let submitted = match action {
            Action::Dispatch(bytes) => {
                format!(r#"{{"kind":"dispatch","commandHex":"{}"}}"#, hex(bytes)?)
            }
            Action::Replay(direction) => format!(
                r#"{{"kind":"{}","baseRevision":"{}"}}"#,
                match direction {
                    HistoryDirection::Undo => "undo",
                    HistoryDirection::Redo => "redo",
                },
                rev(revision)
            ),
        };
        let result = match action {
            Action::Dispatch(bytes) => match registry.dispatch(&key, &key, bytes) {
                Ok(receipt) => result_receipt(receipt, &mut marker)?,
                Err(error) => refusal(error, revision)?,
            },
            Action::Replay(direction) => {
                match registry.verification_replay(&key, context.context().clone(), *direction) {
                    Ok(VerificationReplay {
                        outcome: UndoOutcome::Restored(outcome),
                        stamp,
                        control,
                    }) => result_receipt(
                        DispatchReceipt::verification_restored(outcome, stamp, control),
                        &mut marker,
                    )?,
                    Ok(VerificationReplay {
                        outcome:
                            UndoOutcome::EmptyHistory {
                                context,
                                barrier: b,
                            },
                        ..
                    }) => {
                        if !same_scope(&context, origin.context())
                            || context.base_revision != revision
                        {
                            return Err("parity-context-mismatch");
                        }
                        format!(
                            "{{\"kind\":\"empty-history\",\"responseHex\":null,\"selectionHex\":null,\"normalizedHex\":null,\"diagnostic\":null,\"replay\":null,\"operationCounts\":[],\"revision\":\"{}\",\"barrier\":{}}}",
                            rev(context.base_revision),
                            barrier(b)
                        )
                    }
                    Err(error) => refusal(error, revision)?,
                }
            }
        };
        let after = state(&mut registry, &key, origin.context(), &marker)?;
        let row = format!(
            "{}{{\"id\":\"{id}\",\"action\":{submitted},\"before\":{before},\"result\":{result},\"after\":{after}}}",
            if i == 0 { "" } else { "," }
        );
        if out
            .len()
            .checked_add(row.len())
            .and_then(|n| n.checked_add(2))
            .is_none_or(|n| n > MAX_RECEIPT)
        {
            return Err("parity-observation-limit");
        }
        out.push_str(&row);
    }
    let exchange = explicit_exchange(&mut registry, &key, origin.context(), &marker)?;
    if out
        .len()
        .checked_add(exchange.len())
        .and_then(|n| n.checked_add(15))
        .is_none_or(|n| n > MAX_RECEIPT)
    {
        return Err("parity-observation-limit");
    }
    write!(&mut out, "],\"exchange\":{exchange}").map_err(|_| "parity-observation-unavailable")?;
    registry.close(&key).map_err(|_| "parity-close")?;
    if registry.live_count() != 0 {
        return Err("parity-close");
    }
    registry.teardown().map_err(|_| "parity-close")?;
    out.push('}');
    Ok(out.into_bytes())
}

// Distinct test-only metadata and fixed no-argument actual browser call.
// The ordinary product initializers deny this different configured scope.
#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use crate::bootstrap_exports::{PAIR, SCOPE as CONFIGURED_SCOPE, SOURCE, configured_identity};
    use std::cell::Cell;
    use wasm_bindgen::prelude::*;
    thread_local! { static ISSUED: Cell<bool> = const {Cell::new(false)}; }
    #[wasm_bindgen]
    pub fn solace_parity_fixture_build_metadata() -> String {
        format!(
            "{SCOPE}|1|wasm010-synthetic-parity-observation-v1|1|{PAIR}|{SOURCE}|run-sealed-synthetic-parity-v1"
        )
    }
    #[wasm_bindgen]
    pub fn run_sealed_parity_fixture_v1() -> Result<Vec<u8>, JsValue> {
        if !configured_identity()
            || CONFIGURED_SCOPE != SCOPE
            || ISSUED.with(|issued| issued.replace(true))
        {
            return Err(JsValue::from_str("parity-fixture-not-configured"));
        }
        run_sealed_fixture().map_err(JsValue::from_str)
    }
}
