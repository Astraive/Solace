# CODEC-008: Read-only portable import assessment

[CODEC-008 #116](https://github.com/Astraive/Solace/issues/116)
qualifies a bounded local native preview. The production format remains
`solace.document` v1 only. See the accepted [compatibility policy](codec-compatibility.md)
and [synthetic migration qualification](codec-migration.md).

## Native current-format preview

`solace_codec::import_preview::preview_import(&[u8])` uses the same actual
bounded decoder and core admission as `decode_snapshot`, with an optional
observation of actual token positions. Ordinary decode passes no observer.
Preview drops the admitted value before returning and provides no snapshot,
opaque carrier, candidate bytes, session mutation or host import authority.

| Outcome | Coverage and meaning |
| --- | --- |
| `ValidatedCompatible` | Complete, actual known-only current v1 admission. An explicit host import is separate. |
| `InspectionOnlyPreserved` | Complete, actual admissible optional opaque values/declarations; inert preservation, no claim that a host can carry or edit them. |
| `RejectedUnsupported` | Partial, actual unsupported identity/required/structural/type/mark meaning. No target. |
| `RejectedInvalid` | Partial, actual malformed input, invalid known property/range/tree, or decoder quota. No target. |
| `RejectedReportLimit` | Partial, local report budget stopped observation; not an invented decoder failure. No target. |
| `Unavailable` | Partial, actual internal unavailability. No target. |

The actual finite `DecodeError` is retained separately when present
(class/reason/profile and applicable named limit, no fabricated operation
index). A known invalid property and an unknown type can share
`schema-mismatch` while their preview dispositions differ. A core
admission error that does not identify an exact offending field/row has
no invented locator or full affected-field list. Stopped lexical or
semantic validation is explicitly partial. A prior observed opaque
entry is not reported as successfully preserved if any later validation
or report accumulation fails. The report cannot certify unseen content.

Complete identity exposes the known actual current format/schema/profile
and observed feature declaration counts. Every production preview binds
to the exact immutable source borrow, not an invented digest or identity
from caller values; `SourceDigestStatus::NotComputed` is explicit. No
production digest library was introduced by this ticket. This is a local
nonpersisted assessment, not a portable or bridge receipt.

## Source-bound findings and limits

Actual unsupported structural keys, type/mark/feature/identity tokens and
admitted opaque occurrences use finite subject/role, known reason,
disposition, bounded source row/ordinal and exact original half-open byte
range where identifiable. They are recorded from the actual strict parser
and sorted by original source position. Opaque declaration-only entries
receive their declaration locator, not a fabricated block association.
Unknown names and document values are not copied into findings or compact
diagnostics. Debug of the preview exposes finite status/diagnostic/count,
not raw source, names, ranges, opaque values or document text.

Only the holder of the source-bound report can explicitly resolve a name
by its own existing finding index; callers cannot submit arbitrary source
ranges or switch the original borrow. Resolution decodes inert text with
a maximum of 256 UTF-8 bytes and a prechecked raw token bound. An overlong
or unresolvable name retains its exact location when available but is not
returned as truncated exact text. Number tokens are not names. Render local
resolved text inertly; the report is not public telemetry or a wire schema.

The report allows 128 records per page, 10,000 retained findings and
an independent 8 MiB logical report-artifact ceiling. It conservatively
charges 256 bytes for the fixed report header and 128 bytes per finding
with checked arithmetic; no arbitrary copied payload is part of a retained
record. For this fixed finite representation, 10,000 findings charge at
most 1,280,256 logical bytes, so the record ceiling binds first. The byte
meter boundary is an arithmetic calibration, not a claimed 8 MiB admitted
document experiment or process-memory measurement. Actual generated
10,000 and 10,001 opaque occurrences demonstrate the record/page contrast;
ordinary decoder admission is not changed by the local report limit.
Finding count denotes retained safe report rows, not total encountered
content or complete coverage when partial.

A caller must not infer compatibility from a zero finding count, an
inspection result or a preview attempt. An adapter must separately hold
the exact immutable source for an explicit import request and use the
actual decoder/qualified carrier again, with current host authority.
The known-only adapter cannot strip or cast optional opaque data. Preview
offers no direct import handle or authority over an existing document,
revision, selection, history, output queue or storage.

## Test-only migration preview

The `cfg(test)` projection uses the actual CODEC-007 prepared candidate,
not a second transformer. It distinguishes complete lossless migration
preview and known-loss preview, exposing the reviewed field/identity
transformations and, for compact/spacious, the one understood
`legacyLayoutHint` warning. Its exact item is the actual source value
locator and typed known omission, with the original required for recovery.
The existing complete source/route/target/report digest binding covers
the projected transforms and known loss. Pending, denied, cancellation,
incomplete/invalid, changed binding or incorrect loss acknowledgement
never emits an approved candidate. Matching explicit local consent yields
only separate synthetic candidate bytes, never an adopted host session.
The production reader still rejects real v0/newer and the distinct
synthetic fixture label; no test route or loss-preview operation is
exposed in normal builds.

## Verification scope

The original synthetic inputs and independently fixed expectations are
under `tests/fixtures/codec/import-preview-v1`, with provenance and exact
source/procedure pins. Native tests cover original CODEC-002 A–E,
escaped-key offsets after non-ASCII data, exact overlong locator, unknown
mark versus known invalid property, source and report limits, and current
noncurrent refusals. Independent guarded-opaque tests retain actual prior
sidecars, model pointer, revision/lineage, history/redo, selection and
handoff metadata through complete/discarded or failed assessment. The
synthetic migration and cancellation tests separately establish an
actual prior known session and verify its unchanged authority after
approval or refusal. The compile-fail contract checks that no snapshot
can be extracted directly from a preview.

This is a scoped native preview and explicit non-adoption proof. The
product WASM target is compile-only where verified. No browser import,
real historical migration, host persistence or permission qualification,
user data loss, device, hosted workflow success or release support follows.
