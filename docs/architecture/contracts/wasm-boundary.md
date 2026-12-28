# WASM-001: Browser engine bridge and handle lifetime

**Status: provisional design, not implementation.** Review in
[WASM-001](https://github.com/Astraive/Solace/issues/57) after the
[workspace boundaries](../decisions/workspace-boundaries.md),
[document semantics](document-semantics.md), [selection offsets](selection-offsets.md),
[validation](validation-contract.md), and [portable envelope](portable-format.md)
decisions are accepted. This describes the browser bridge's internal
semantic contract and proposed limits, not public SDK methods, deployed
bindings, wire/ABI layout, supported browsers, or measured performance.

## Authority and operation outcomes

The browser host supplies an engine binding to the headless SDK.
`solace-wasm` translates bounded inputs/outputs and manages local handles;
the shared Rust core owns document state, revision, transaction validation,
history and selection semantics. The portable codec validates imported
documents and exports supported values. A workspace, browser renderer,
server, network or account is not necessary to dispatch a local edit.

| Operation family | Required input | Result and state rule |
| --- | --- | --- |
| Open | Bridge contract/profile and compatible schema/profile; new-document intent or bounded validated portable document input | One live opaque handle bound to one document/lineage and the core-assigned current revision, only after complete validation and admission. No implicit full-tree response or leaked half-open handle. |
| Dispatch | Live handle; exact document/lineage and base revision; ordered bounded core operations; optional validated source selection and explicit requested history intent | Accepted changed result with exact base/successor revision, compact ordered change records, affected IDs, root-list indicator and requested selection outcome; or explicit no-change at the same revision; or typed rejection with unchanged committed state. Use the core outcome, not a browser-inferred revision. |
| Explicit snapshot | Live handle and intended document/lineage; requested capture of the current authoritative revision (including recovery from stale projection) | One complete consistent semantic projection, stamped with captured revision/context. Bounded sequential chunks, complete/end indication; no engine mutation or revision increment. A snapshot is never a hidden dispatch side effect. |
| Close/dispose | Live handle and current instance context | Explicit acknowledgement after invalidating the handle, canceling its bulk transfers and releasing engine-owned state. Closing creates no edit, export or durable save. Future use of that handle is refused. |

These names are conceptual families, not a fixed set of exported code
signatures. A document's portable ID is not a live runtime handle,
lineage token, account identity or permission. The open/import path
applies the codec compatibility rules: unsupported required data
rejects. Preserve admissible unknown optional feature sidecars as inert,
codec-owned data tied to the same portable identities. Known edits may
proceed only while preservation obligations hold; reject an edit that
would destroy or change an opaque association without the reviewed
compatibility policy (`schema-mismatch / opaque-extension-preservation-required`).
If the bridge and host cannot carry and validate those sidecars through
the applicable edit/export path, do not offer editable open. A sidecar
is neither core schema data nor an executable renderer extension. No document revision, live handle or
history is stored in the portable envelope.

Handle, lineage and revision representations must retain **exact**
identity across Rust and JavaScript. Never round an identity/counter
through an unsafe JavaScript number, use a pointer or memory offset as a
handle, substitute same-looking identifiers from another module instance,
or silently retarget a stale base. The exact serialized discriminators,
counter representation and compatibility negotiation belong to WASM-002
and the binding implementation; see the [ABI and artifact compatibility decision](wasm-versioning.md). Record the selected version in receipts.

## Proposed bridge transfer profile

Select the initial design profile `wasm-bridge-v1`. These are inclusive
transport admission caps, separate from the CORE-003 logical input
quotas and the CODEC-001 portable-format framing caps. A valid logical
operation is not automatically transportable. Each candidate encoding
must specify deterministic byte accounting for *every* accepted field,
including its control metadata, identities, counts, framing/lengths and
payload. For a typed operation account for its actual versioned bridge
representation, including strings' declared encoding and bounded
collection members; object heap size or a guessed JSON string length
is not a byte-accounting rule. Check the selected framing's exact
transfer size and logical quotas; never choose a different encoding
just to evade a rejected limit.

| Bridge limit ID | Maximum | Boundary |
| --- | ---: | --- |
| `bridge-live-handles` | 16 | Simultaneously open editable document handles per module instance; reject additional opens without allocating a partial session. |
| `bridge-identity-bytes` | 256 | Encoded bytes of each supplied semantic identity/discriminator, including handle token and exact revision representation if serialized. |
| `bridge-command-bytes` | 67108864 (64 MiB) | Complete encoded dispatch command, including all ordered operations and metadata. CORE-003's 1024 operation and 8388608 supplied logical payload-byte caps still apply independently. |
| `bridge-delta-bytes` | 16777216 (16 MiB) | Complete ordinary changed response, including revision/context, ordered data and selection result. No partial delta is a successful result. |
| `bridge-bulk-bytes` | 134217728 (128 MiB) | Total body bytes for one explicit semantic snapshot or portable-open transfer, independently of codec limits. Bulk control metadata is separately bounded. |
| `bridge-chunk-bytes` | 1048576 (1 MiB) | Body bytes in one sequential bulk transfer chunk; check cumulative total separately. |
| `bridge-control-bytes` | 4096 | Complete encoded control acknowledgement, recovery or fault notice; CORE-003's 1024-byte encoded diagnostic cap is stricter for typed validation errors. |

Neither these quantities nor an installed compiler establish device
memory capacity or input latency. Do not promise support for all states
allowed by the core or portable format merely because a cap is large.
Observe raw lengths and decoded counts with checked arithmetic, apply
structure/depth limits while reading, and stop before allocating or
recursing from an untrusted count, claimed response capacity, recursive
shape or length. Validate actual bytes against declarations, and
preflight the command before core staging; no silent partial transaction
or automatic split to get around a bound.

### Bounded dispatch and recoverable snapshots

Normal typing transfers only the bounded command and affected semantic
changes, not the unchanged document tree or renderer HTML. Construct
the delta from the actual accepted operation outcome with a bounded
writer or preflighted bounded collection. Localized edits do not scan
or serialize the entire document to determine their response size.
Oversized accepted bulk changes can naturally have a larger delta than
the ordinary transfer cap. **Do not roll back an already committed
edit or label it rejected because encoding the full delta would
exceed the transfer cap.** Instead, deliver a bounded accepted
recovery notice with the exact document/lineage, base and committed
successor revision, and explicit `snapshot-required` disposition.
Reserve bounded control-notice space before committing. This notice is
not a delta and the consumer must not advance its held projection
cursor on the notice alone. A runtime/transport fault can still make
handoff outcome uncertain. Discard partial encodings and stop sending
incremental edits from the stale projection until explicit recovery.
The core's logical accepted event remains distinct from bridge delivery.

A bridge profile must keep an admitted editable document recoverable
via its complete explicit snapshot representation. Before open and
before committing state-changing browser transactions, enforce that the
staged projection remains representable under the bulk cap. A proven
limit breach rejects atomically with the corresponding bridge quota
reason; an unaccounted/unrepresentable projection or inability to prove
fit rejects as `schema-mismatch / unsupported-bridge-projection`.
Do not claim a measured over-limit value from an uncertain bound. This
is a transport admission condition, not a new document-semantic rule. The future encoder must implement exact or
provably conservative, checked incremental accounting for changed
portions, not serializing the tree on every keypress. If the selected
framing cannot establish this invariant, it cannot qualify for the
browser profile. Identity and projection accounting must also cover
history replay and any other state-changing dispatch. Before publishing
an edit affecting an opaque codec association, also enforce the codec's
preservation policy on the staged state; an unknown payload must not be
dropped during recovery, history replay or export. Compare native and
browser parity within the declared common admissible scope.

For admission and bulk upload, bound observed cumulative bytes, lengths
and shapes during reading; decode and validate completely before the
session is published. For capture, record one immutable committed
projection and its exact context/revision. Return an opaque transfer
token distinct from the session handle, then bounded chunks in
identified sequence and a complete/end result for the same token.
Only the active matching transfer token may retrieve the next chunk. The host must validate
sequence, total and context, stage chunks privately and install the
projection atomically only after complete validated capture. Do not
adopt an incomplete/truncated or mixed-revision result. A resnapshot
is an internal semantic projection; portable export is a distinct
codec path, applying its own compatibility/framing limits. Never
serialize the runtime handle in the portable document.

The first bridge profile serializes operations on a module instance;
no reentrant host callbacks while state or buffers are borrowed.
Allow one active bulk transfer per instance. While a snapshot is
streamed, do not dispatch mutations on its handle; the host finishes
or aborts the capture first. A rejected busy request leaves the
document unchanged. Completion, explicit abort, close or failure
releases the capture. Explicit abort/close are allowed at transfer
boundaries; canceling an unfinished open upload releases its staged
input without issuing a handle. Later streaming/concurrent extensions must
establish ordered revision continuity before changing this policy.

## Handle and buffer ownership

| Resource | Lifetime and ownership rule |
| --- | --- |
| Logical session handle | Allocated by the bridge only for a fully opened session. Bound to its module instance, live slot/generation and exact document lineage; opaque to the host. Slot reuse must issue a new logical identity, never revive a closed token. Generation exhaustion retires a slot or fails explicitly; no token wrap. A handle is not security authorization. |
| Input data | Caller retains ownership of host inputs. After validating bounded lengths/shapes, the bridge copies or otherwise materializes an owned stable input before Rust validation; the caller cannot mutate a borrowed request while it runs. Reject shared/concurrently mutable borrowed inputs in this initial non-threaded profile. Rust owns and releases its staging/decoding buffers on completion or rejection. |
| Internal WASM views | Any pointer, linear-memory view or generation is private to the bridge. A memory growth can invalidate the current JavaScript view; reacquire the current memory buffer before internal access where necessary. Never retain a borrowed view across another bridge call, growth, yield, callback or disposal. |
| Output data | Return owned host values/byte buffers copied out of Rust-managed memory within the response/chunk caps. Rust releases temporary result buffers after handoff. No host-owned result is a Rust borrow or reference requiring later reads through the engine handle. A returned change set remains readable after growth or close, but is historical data valid only for its exact lineage/base/revision. |
| Capture context | Owned by the bridge while the bulk operation is active and bound to the originating handle/instance and captured revision. Completing/aborting it or closing the handle cancels unread chunks and releases retained projection/body data. Already-copied host chunks remain owned but an incomplete capture is not a usable snapshot. |

Close invalidates the token before releasing its resources. Reject
unknown, retired, forged or foreign-instance handles before decoding
a dispatch body or allocating large result buffers. Repeated close
uses the same explicit invalid-handle refusal, not a second release.
Do not rely on garbage collection to implement document lifecycle;
instance teardown invalidates all tokens. No one can reconstruct a live
handle from a portable ID, revision, old pointer or a retained output.

## Typed errors and interrupted outcomes

Keep CORE-003 class/reason/profile and bounded numeric diagnostics for
core validation; preserve codec reasons for portable-envelope errors.
Use the following bridge-level extensions where the request is refused
*before* any committed mutation:

| Refusal | Classification |
| --- | --- |
| Unknown, disposed or foreign handle | `invalid-target / invalid-handle` with bridge profile; no sensitive handle value echoed. |
| Unsupported bridge contract/profile, command family or unaccounted projection | `schema-mismatch` with `unsupported-bridge-contract`, `unsupported-bridge-command` or `unsupported-bridge-projection`. |
| Malformed frame/field, wrong lengths or invalid scalar representation | CORE-003 `malformed-data` reasons with appropriate known profile. |
| Transfer or admission cap exceeded | `quota-rejected / limit-exceeded` with bridge profile, named applicable limit and maximum. |
| Busy/reentrant bridge operation or active transfer | Explicit bounded not-dispatched/busy status; no accepted transition, not a core validation outcome. |

For known input failures preserve the full typed rejection within 1024
encoded diagnostic bytes, excluding framing; omit optional details
first, never echo user text/IDs/paths or substitute ambiguous success.
The native core's diagnostic meaning is not overwritten by the bridge.
A successful accepted recovery notice is **not** a quota rejection, and
an interrupted call is not proof of either rejection or commit. A host
observing a trapped/disconnected/failed handoff with uncertain outcome
holds its stale projection, obtains an authoritative snapshot when the
same instance remains usable, and only rebuilds intent explicitly from
that view. An unusable instance requires recovery from independently
known state; no silent retry against a new instance, claim of durable
save, or exactly-once guarantee.

## Candidate transports and tooling

Use `wasm-bindgen` as the proposed bridge generator on the reviewed
Cargo toolchain. Pin the exact crate and matching CLI generator from
the lockfile, target, flags and generated JS/WASM artifact hashes;
record actual browser/runtime identity separately. A compatible tool
download or native compile is not browser evidence. Review pins using
the FND toolchain policy rather than asserting a version floor.

| Candidate | Potential advantage | Must validate / compare |
| --- | --- | --- |
| Small typed command/result values through wasm-bindgen | Inspectable per-operation shapes, potentially fewer framing steps for tiny edits | Bounded arrays/strings and tagged unions, checked conversion before allocation, exact token/revision identity, JS/Rust ownership and copied output; count actual marshalling, allocations and calls. |
| Versioned compact binary framing | Explicit lengths, deterministic byte-level limits, potentially fewer crossings for multi-operation batches | Checked lengths/offsets, malformed/truncated/unknown-version rejection, bounded decode and encode, typed outcomes and matching logical records. Avoid exposing pointers or reusing an outdated memory view. |

The [wasm-bindgen numeric-slice guide](https://wasm-bindgen.github.io/wasm-bindgen/reference/types/boxed-number-slices.html)
distinguishes owned typed-array handoffs from linear-memory views; the
selected implementation must prove the copy/lifetime behavior of its
actual generated bindings. Use the same synthetic edits, rejection
controls, snapshot workload and actor-free document state for both
candidates. Measure JS→WASM/WASM→JS bytes and copies, call count,
boundary time, engine time, memory and actual end-to-end browser
observations separately. Include localized edits, multi-operation
batches, large explicit snapshots, malformed inputs and memory growth.
Neither transport is selected as the measured winner here. No
dependency was installed and no generated bridge or public API exists.

## Browser lifecycle desk-check

Synthetic document `doc-w` has root `[P1]`, paragraph P1 text `ink`,
no marks/children or optional/required extension features. It is
compatible with the CORE-001 review schema and CODEC-001 format-v1.
A browser instance A opens this bounded portable input. The core
assigns illustrative initial revision 7 and new lineage L1; the portable
input itself carries no live revision. H1/H2 name illustrative opaque
handles, not numbers accepted by an API. The exact logical portable
fixture is shown as readable JSON (this is not the bridge command wire):

```json
{
  "format": "solace.document",
  "formatVersion": 1,
  "encoding": "utf8-json",
  "schema": {"id": "solace.review-core", "version": 1},
  "validationProfile": "core-validation-v1",
  "segmentationProfile": "uax29-17.0.0-default-egc",
  "documentId": "doc-w",
  "requiredFeatures": [],
  "optionalFeatures": [],
  "rootChildIds": ["P1"],
  "blocks": [
    {"blockId": "P1", "type": "paragraph", "properties": {},
     "childIds": [], "text": "ink", "markRuns": []}
  ]
}
```

```text
host/SDK         WASM bridge                core + codec
  open  ───────► bounded validation ───────► open L1/r7
        ◄─────── H1/L1/r7 (control only)
  snapshot ────► capture current view ─────► r7, P1 = ink
        ◄─────── complete owned chunks
  dispatch ────► H1 + exact r7 + insert ! ──► accept r8
        ◄─────── owned changed records
  dispatch ────► H1 + exact r8 + insert ? ──► accept r9
                 [controlled memory growth before result copy]
        ◄─────── owned changed records
  snapshot ────► capture same lineage ─────► r9, P1 = ink!?
        ◄─────── complete owned chunks
  close ───────► invalidate H1, release L1
        ◄─────── closed
  reuse H1 ────► invalid-handle; no core edit
```

| Step | Expected state and output |
| --- | --- |
| Open, then explicit initial snapshot | H1/L1/r7 is live; complete projection is root `[P1]`, text `ink`. No snapshot in the open acknowledgement. |
| Dispatch insertion `!` at P1 canonical byte range `[3,3)`, base 7, after-affinity collapsed caret at byte 3 | Revision 8 only; text `ink!`; compact text-splice P1 `[3,3)` + inserted `!`, affected P1, unchanged root list, after-affinity caret byte 4. No other block or whole-tree payload. |
| Dispatch insertion `?` at `[4,4)`, base 8, after-affinity caret byte 4; force growth in a later implementation fixture before returning the result | Revision 9 only; text `ink!?`; compact P1 splice + caret byte 5. The r8 owned output remains readable and unchanged; internal views are refreshed, not exposed as output. |
| Host misses reconciliation of r9; explicit snapshot | Complete snapshot exactly L1/r9, `ink!?`; atomic host adoption, no engine revision change. A stale dispatch using base 8 rejects with CORE-003 stale-revision/base-revision-mismatch, even if the offset is still legal. |
| Close H1, then attempt dispatch, snapshot or close again using H1 | Acknowledged close retires H1 and releases its resources. Each reuse is invalid-target/invalid-handle without dispatch or allocation. Previously copied r8/r9 values remain readable historical data. |
| Reopen the same valid portable data | New opaque H2 and separate live lineage; original H1 still invalid. A token from another instance is also invalid. Do not assume an old revision from equal portable content. |

### Contrasting cases

| Input or proposal | Required disposition |
| --- | --- |
| Send the complete rendered/tree snapshot on every ordinary keypress, or return one instead of an affected record | Reject that design/unsupported command shape; ordinary edit uses bounded operations and changes. Whole-tree capture is explicit, separate and scoped. |
| Reuse H1 after close to read or mutate a live replacement document | Reject invalid-handle before decoding payload or allocating result data, irrespective of memory address or slot reuse. |
| Dispatch with declared byte count 67108865 or a mismatched/overflowing length | Refuse before allocation/staging; applicable bridge quota or malformed-data error, no document transition. |
| Request a response/chunk capacity of 1048577 bytes or unchecked arbitrary caller length | Reject bridge-chunk-bytes limit before allocating. Only bounded copy of actual measured bytes is permitted; no allocation driven by a caller's desired capacity. |
| A valid admitted bulk edit would encode 16777217 change-result bytes | Never allocate/return an unbounded or truncated response. Use bounded accepted snapshot-required notice with exact committed successor, then explicit complete capture; consumer cannot install an incomplete delta. |
| A proposed edit makes its complete snapshot projection unrepresentable under the bulk cap | Reject atomically before commit; do not accept an editable state that cannot be recovered under the selected profile. |
| Capture fails mid-stream or memory grows before handoff | Incomplete capture is not adopted; release it. Growth requires private view refresh and owned bounded copy, not exposing stale references. |

Record the reference trace and limits as design expectations. Later
[QA-001](https://github.com/Astraive/Solace/issues/47) evidence requires
identified browser builds and matching native and real-browser fixture
checkpoints, including rejection and lifecycle controls. This document
ran no product code, WASM runtime, memory-growth execution, benchmark or
browser support check.
