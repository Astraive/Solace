# Embed the headless SDK with a host-owned binding

Open a known portable document, observe an ordered edit, undo and redo it,
export the result, and import the same bytes as a new session. This exercise
uses the installed **private local** `solace-sdk@0.0.0` ESM package and a
separately injected ordinary history-capable WebAssembly binding. It needs no
editor UI, framework, Solace account, running workspace service, persistence
provider, or network connection to a remote service during the exercise.

Start with the [working standalone consumer](../../examples/headless-editor/README.md).
It is deliberately a finite synthetic integration fixture, not a general
production adapter for arbitrary documents or commands. The fixture exercises
actual checked package APIs and actual ordinary ABI6 Rust/WASM authority in a
real local sandboxed browser. The SDK's installed Node 24.24.0 and Bun 1.5.0
public-entry, type and recording-port checks are separate: **a real Node
engine binding has not been qualified by this example**. The package names
below are the tested local names, not instructions to download from a registry.
There is no public release or release-date claim.

## 1. Choose the boundary

| Layer | Responsibility in this exercise |
| --- | --- |
| `solace-sdk` public root import | Typed session lifecycle, checked command envelope and opaque context gates, ordered read-only view projection, explicit I/O/history calls and disposal. It does not import or construct an engine. |
| Host-owned binding factory and I/O authority | Provision and verify the actual engine artifact; open a distinct scoped port; translate typed operations to the agreed wire; check actual reply, continuity, snapshot receipt, owner identity and cleanup. |
| Injected ordinary ABI6 binding | The existing native Rust/WASM document authority, validation, revision, checked edit, history, portable codec and owned transfer lifetimes. |
| Application | Choose sources, authorization, save/sync, recovery UI, transport, identity/account and resource policy. No delegated storage, collaboration or access service is supplied by the SDK. |

Use [the SDK engine boundary](../architecture/adr/sdk-engine-boundary.md) and
[dependency map](../architecture/sdk-and-adapters.md) to choose an integration,
not to infer that all proposed packages are installed. The DOM, React, full
editor, native/mobile and other adapter paths have distinct qualifications.
There is no need to import any of them for this headless path.

## 2. Prepare the exact independent local setup

This guide is anchored to the normal accepted SDK-011 merge
`8158091a47c361f1b6075fa613fba701b8d19c59`, tree
`7461e361dd79645ff61e5b11b53dffe20637361b`. That merge contains the
accepted consumer and its retained [actual qualification](../../examples/headless-editor/evidence/current-history-v2/qualification.json).
It did not itself emit the previously measured artifacts.

There are three intentionally different identities:

- The accepted product producer revision is
  `f05cff26d74585ec1bc57f9607399b33cc2e315a`, tree
  `8a3f29f07c5cb65f07fc50f9df07dd31d86dd1b9`. Its separately built SDK
  pack/headless and ordinary WASM015 producer are the admitted input.
- The historical measured consumer revision is
  `2d6d70febdd01af7536f32ee622494194dbf41b7`; the actual hosted ancestor
  `1b4f2e17e45f000f7224211051a131d3d56ed628` has the **same** tree
  `200615be10088b14d1c47a4c17c65687e2b02569`. This is the runnable
  consumer source in the accepted history, not a guessed checkout.
- The complete merge and this later guide/evidence differ in tree extent.
  The current runner requires exactly the nine consumer additions relative to
  the producer, so running it directly at the merge or at a later guide-bearing
  HEAD is not admitted. Check out the exact hosted intermediate revision
  separately. Never disable this guard or edit the admission to work around it.

Follow [build from source](build-from-source.md) and
[the toolchain matrix](toolchain-matrix.md) to provision verified tooling.
Use the reviewed Linux x86-64 setup: Bun 1.5.0 revision `9749a871a`, Node
v24.24.0, Python 3.12+ with Playwright 1.62.0, and the real sandbox-capable
Chromium headless shell 156.0.8078.159. The actual runner verifies the pinned
Bun and Chromium bytes and browser executable/version/sandbox arguments.
For a cold producer build also use the exact Rust/Cargo 1.101.0 and
`wasm32-unknown-unknown` std component, wasm-bindgen CLI 0.2.131, verified
host compiler, and locked caches. The linked guides describe toolchain
provenance and the browser prerequisite outside the repository. Never
disable the sandbox or substitute an approximate browser or package version.

Use a fresh clean guide-bearing checkout containing the accepted merge. From
its root, set these absolute paths to verified tooling, the **original
reviewed local output directories**, and a fresh external parent. The
artifact directories must contain all their original receipts, logs, exact
regular package/artifact files, installed copies and required checked cache
archives; a tarball or copied JSON report alone is not sufficient.

```sh
set -eu
: "${PYTHON:?Absolute verified Python with Playwright}"
: "${BUN:?Absolute verified Bun}"
: "${NODE:?Absolute verified Node}"
: "${BROWSER:?Absolute verified Chromium headless shell}"
: "${CURRENT_SDK_PACK:?Original reviewed SDK pack receipt directory}"
: "${CURRENT_SDK_HEADLESS:?Original reviewed SDK headless receipt directory}"
: "${CURRENT_ABI6_PRODUCER:?Original reviewed ABI6 producer receipt directory}"
: "${READER_BASE:?Fresh absolute directory outside the checkout}"
test -z "$(git status --porcelain=v1 --untracked-files=all)"
git merge-base --is-ancestor 8158091a47c361f1b6075fa613fba701b8d19c59 HEAD
test ! -e "$READER_BASE"
mkdir "$READER_BASE"
git worktree add --detach "$READER_BASE/source" 1b4f2e17e45f000f7224211051a131d3d56ed628
(
  cd "$READER_BASE/source"
  test "$(git rev-parse HEAD^{tree})" = 200615be10088b14d1c47a4c17c65687e2b02569
  test -z "$(git status --porcelain=v1 --untracked-files=all)"
)
```

The exact [admission](../../examples/headless-editor/current-admission-v2.json)
has 85 accepted input pins. Selected expected artifact identities:

| Original admitted input | Bytes | SHA-256 |
| --- | ---: | --- |
| SDK pack `receipt.json` | 76101 | `40e6b6f2a4d91ed9ffdd1b0f4fbbd3f452f67134b48e18066cb5d134e398cdd1` |
| SDK headless `receipt.json` | 52566 | `8e02da7f3269c4943c2d35fdf3cb9d3d5244779f029c25d96ad71702be9b25ce` |
| `pack/solace-sdk-0.0.0.tgz` | 35568 | `c3bcf5fe4034db4fc090de38904430233f8f2be22f8164e1683bf9b1082bc9e4` |
| ABI6 `browser-build-receipt.json` | 8979 | `33000effc51d9d047ef3a4e57c80ea3d5b9a1d47ca867a4234cd3cea9385f54a` |
| ABI6 `approved-build-candidate.json` | 5476 | `dcf2253632fce6526efbc6d726eb29e2f1219e955e85918aa1f7697670d16d92` |
| ABI6 `dist/artifact-manifest.json` | 5305 | `32044d3f987e4abd4c5d9cd717ec173f27621b0eff08dad22dbcda2129f07679` |

The producer pair is
`e090c08cb41489ef2e0fa4ad1ea35004a682c2de6924d13b580ed8d8536a5528`,
scope `wasm015-history-replay-v1`, ABI 6, 22 families and eight physical
producer roles, with 20 exact locked Cargo archives. The SDK tar has 11
regular roles: package manifest, one ESM JS and nine declarations. The
headless receipt verifies the same installed bytes and the refusal of
a missing declaration on a disposable copy. The runner independently
rechecks the underlying original artifact, archived input, steps and
installed bytes, not just these six digests.

### If the original local inputs are unavailable

Do not fetch a package by a similar name, enable an instrumented build, or
manufacture the review receipt. The repository evidence retains metadata,
not the complete original binaries/installed directories. Without the
approved physical inputs, the exact reader procedure remains **Not run**.

For a new separately reviewed candidate, the selected local producer can
be built from two fresh detached checkouts of the exact product revision
above. Use the verified contained Bun cache (`BUN_CACHE`) and verified
locked Cargo cache (`CARGO_CACHE`), `RUST_BIN` (the real tool directory)
and `WASM_BINDGEN` (the verified CLI); absolute paths, no ambient
`GIT_*`, `CARGO_*`, `BUN_*` or compiler overrides. This is a separate
cold-build reference, **not** part of the admitted reader replay using
the retained originals.

```sh
# Only for a new reviewed candidate; use a different absent external parent.
: "${NEW_BUILD:?Fresh absolute external candidate directory}"
: "${BUN_CACHE:?Verified contained Bun cache}"
: "${CARGO_CACHE:?Verified locked Cargo home}"
: "${RUST_BIN:?Verified real Rust bin directory}"
: "${WASM_BINDGEN:?Verified wasm-bindgen CLI}"
test ! -e "$NEW_BUILD"
mkdir "$NEW_BUILD"
git worktree add --detach "$NEW_BUILD/sdk-source" f05cff26d74585ec1bc57f9607399b33cc2e315a
git worktree add --detach "$NEW_BUILD/wasm-source" f05cff26d74585ec1bc57f9607399b33cc2e315a
(
  cd "$NEW_BUILD/sdk-source"
  "$PYTHON" -B packages/sdk/test/verify-packed.py \
    --bun "$BUN" --node "$NODE" --bun-cache "$BUN_CACHE" \
    --receipt-dir "$NEW_BUILD/sdk-packed"
  "$PYTHON" -B packages/sdk/test/headless-entry/run_headless_entry.py \
    --bun "$BUN" --node "$NODE" --pack-receipt-dir "$NEW_BUILD/sdk-packed" \
    --receipt-dir "$NEW_BUILD/sdk-headless"
)
(
  cd "$NEW_BUILD/wasm-source"
  "$PYTHON" -B scripts/build-wasm-bootstrap.py --scope wasm015-history-replay-v1 \
    --toolchain-dir "$RUST_BIN" --wasm-bindgen-bin "$WASM_BINDGEN" \
    --bun-bin "$BUN" --cargo-cache-dir "$CARGO_CACHE" \
    --receipt-dir "$NEW_BUILD/ordinary"
  "$PYTHON" -B scripts/verify-wasm-bootstrap-artifacts.py --scope wasm015-history-replay-v1 \
    --artifact-root "$NEW_BUILD/ordinary/dist" \
    --approved-record "$NEW_BUILD/ordinary/approved-build-candidate.json"
)
```

Keep all actual outputs, check the exact build inputs, bytes/roles, frozen
installed dependency closure and every actual step, and obtain independent
approval of the new candidate and its exact consumer admission **before**
runtime. Even if emitted bytes agree, a newly built producer receipt can
differ from the old one. Do not substitute it here or rewrite the historic
admission. This guide does not independently qualify a fresh cold build.

## 3. Run the standalone installed consumer

With the original reviewed inputs and the fresh worktree from section 2,
run the complete fixed exercise. Output must be a new external child:

```sh
(
  cd "$READER_BASE/source"
  "$PYTHON" -B examples/headless-editor/run-packed-headless.py \
    --bun "$BUN" --node "$NODE" --browser-executable "$BROWSER" \
    --abi6-build "$CURRENT_ABI6_PRODUCER" --sdk-pack-dir "$CURRENT_SDK_PACK" \
    --sdk-headless-dir "$CURRENT_SDK_HEADLESS" \
    --receipt-dir "$READER_BASE/actual"
)
```

The runner creates two fresh standalone local consumers, not workspace
aliases: it packs the already verified ordinary wrapper/generated artifacts
as private `solace-wasm-local-fixture@0.0.0` and uses the original SDK
tarball. The first local file-only install seeds a lock. The second fresh
install is offline, frozen, and uses `--ignore-scripts`. Every regular
installed role and each archive/SRI/lock is checked. The consumer resolves
both bare root entries in actual Node and Bun, checks installed types and a
typed negative, builds the local consumer and serves the verified installed
modules/assets only. It admits no runtime source alias, remote service or
second editing engine.

The browser imports the root entries through a local import map. The host
supplies the exact approved record, matching trailing-slash artifact base
URL, and explicit requested family list to `initializeHistory` from the
local WASM package. The harness serves the generated JavaScript as
`text/javascript`, the WASM as `application/wasm`, and the JSON
manifest as `application/json` over loopback. It checks actual local-only
requests and actual sandbox arguments. A refused/missing prerequisite
before browser execution is Not run, not a successful no-op.

## 4. Read the lifecycle in the actual host

Follow [consumer.ts](../../examples/headless-editor/consumer.ts), especially
`HostAuthority`, `HostPort`, and `runPackedHeadless`. Its fixture-specific
wire encoder/decoder and expected-observation checks are not public SDK
APIs or a generic adapter implementation. The host implements the public
`BindingFactory`, `ScopedSessionBinding`, and optional
`DocumentIOAuthority` contracts from the installed SDK. No private
`dist`/source subpath is needed or exposed.

**Provision/open.** Only use the actual verified ready binding returned by
the selected initializer. The factory has `contract: SDK_SESSION_CONTRACT`,
a named profile and `open(request)`, which creates a fresh scoped port.
The port supplies `identity`, `capture()`, `invoke(request)`,
`subscribe(deliver)` (return an unsubscribe function), and `release()`.
The optional `localHistory` capability declares
`SDK_LOCAL_HISTORY_VERSION` and its checked controller. The host retains
its opaque engine owner/lineage and transfer receipts; document labels or
revision strings are not authority tokens. The caller owns the factory and
binding, while an opened SDK session exclusively owns its handed-off port.
A failed factory open before handoff is the factory's cleanup responsibility.

The actual fixture opens using the public root function and attaches a
projection. These lines are an excerpt of the working host sequence,
not a replacement for its full checked adapter:

```ts
const original = await openSession(
  host.factory,
  { kind: "open", documentId: a.documentId, input: host.seed }
);
const stream = await attachChanges(original);
```

The session initially needs a snapshot. `attachChanges` performs the
initial explicit capture and installs a checked immutable view. The
example's port then adopts the exact native snapshot completion only
after verifying the installed SDK view/context. It subscribes to
`snapshot`, `delta` and `resnapshot-required` via the stream. Subscriber
callbacks are synchronous and return void; keep them small, use the
returned unsubscribe when a consumer stops observing, and do not mutate
the returned projection.

**Edit.** Read the actual current ready `stream.context`, and provide it
as part of the typed command. The fixture submits exactly this batch from
revision 0:

```ts
const positive: CommandBatch = {
  context: initialContext,
  history: { kind: "command" },
  selection: {
    kind: "caret",
    endpoint: {
      blockId: "P1",
      offset: { unit: "utf8-byte", position: 5 },
      affinity: "after"
    }
  },
  operations: [
    { kind: "insert", parent: { kind: "block", id: "G1" },
      index: 1, id: "G3", block: { type: "group" } },
    { kind: "insert", parent: { kind: "block", id: "G3" },
      index: 0, id: "P3",
      block: { type: "paragraph", text: "solar ink", markRuns: [] } }
  ]
};
const changed = await submitBatch(original, positive);
```

The port checks the actual live context and encodes the typed request.
The Rust/WASM authority validates and commits it atomically. The port
reads the issued compact response, returns the exact checked result and
a matching ordered notification, and acknowledges/carries the actual
native patch only after the SDK stages and installs the exact projected
successor. The application consumes the affected stable IDs and mapped
selection rather than serializing the whole document or fabricating a
new revision. The example's ordinary success consumes no additional
full snapshot. Check the typed result before displaying committed state.

The context's revision is an opaque exact string; the values `0`, `1`,
`2`, and `3` below describe this binding's observed sequence, not a
general SDK rule for arithmetic or cross-lineage comparison. Use the
actual current context every time and respect a fenced stream.

**Recover/history.** Undo or redo is an optional explicit history
capability, invoked through `readLocalHistory`,
`replayLocalHistory(session, context, "undo" | "redo")` and
`endLocalTypingRun` rather than hidden raw command discriminators.
In this profile an accepted actual undo/redo can return
`projection: "snapshot-required"`. The native authority has advanced,
but the prior SDK view and its context remain held and unready. Do not
invent an inverse compact event, retry a committed command or mutate
the held view. Explicitly `await stream.recover()`, verify the captured
full view and adopt the actual native completion; the fixture does this
with `recordCapture`. If recovery cannot be qualified, leave editing
fenced. Other missed or contradictory compact notifications likewise
require an explicit authoritative capture, not arbitrary revision repair.

**Export/import.** Create the controller with
`createDocumentIO(host)`, which delegates to the same host authority
version `SDK_DOCUMENT_IO_VERSION` and factory. Select an explicit target
`{ format: "solace.document", formatVersion: 1, encoding: "utf8-json" }`.
Call `io.exportPortable(stream, {context, target})` only with the current
ready stream and correct owner. The owned returned bytes are portable
document content, not a serialized session, history, or a save receipt.

The fixture closes the first session, retains its exported bytes,
calls `io.previewImport({documentId, target, bytes})` and explicitly
accepts the returned genuine pending token with `io.acceptImport`.
A validated complete known-compatible preview is not an opened session.
The accepted import returns `kind: "opened"`, a distinct session
lineage initially needing a snapshot. Attach/capture/adopt its own
projection and never transfer stale owner tokens or undo/redo stacks.
If a pending import is abandoned, call `io.cancelImport` with that exact
current token; do not reuse stale tokens or create a second candidate
while a transfer remains unresolved.

**Close.** Stop app-owned observation/effects, dispose the opened
session via `await session.dispose()`, and let that facade detach and
release its own port once. The fixture checks repeated dispose returns
the same cleanup promise and both opened sessions are individually
closed; then the owner tears down the engine binding. Do not double-close
a handed-off handle or blindly retry an uncertain cleanup. For failures
or cancellation before handoff the owner must clean up resources still
under its authority. Reject late work after disposal or a scope change.

## 5. Read and independently check the exact document

The initial original portable fixture A is
[750 bytes](../../examples/portable-exchange/example.solace.json), SHA-256
`36448700a5a6996a1be5fbdb12e5234848593dd581bf94a8575b9b4bcea9a81b`.
The independently frozen expected canonical B
[920 bytes](../../examples/portable-exchange/expected-edited.solace.json)
has SHA-256 `d1e346b888c20dc5b0b188025c1f31ac260f10032a1376bf57f79a3cf7633048`.
Both use the known `solace.review-core` schema revision 1, validation
`core-validation-v1`, pinned Unicode 17 extended grapheme segmentation,
and empty feature declarations. The original independent
[31-stage bank](../../examples/headless-editor/independent-expectation-v1.json)
is 48,822 bytes, SHA-256
`ad59c3c9a8ade070341056d337c218242b00bb59cafe04ac38f96360bd01b9ba`.

| Ready state | Exact expected model and lineage |
| --- | --- |
| A0 | Roots `G1,G2,H1`; G1 child P1 ("alpha"), G2 child P2 ("keep"), H1 heading level 2 ("Notes"). Original lineage, revision 0, empty local history. |
| B1 | Same root order and existing blocks; G1 has P1 then G3, G3 child P3 ("solar ink"). Original lineage, revision 1, one undo group, no redo group. The actual command is 199 bytes and compact response 234 bytes with ordered affected IDs `G3,G1,P3`; mapped P1 caret remains 5 UTF-8 bytes / 5 UTF-16 units / 5 graphemes, After. |
| A2 | Actual undo at revision 2, original lineage. Held B1 stays unchanged while fenced; after explicit capture/adoption the entire projection is A, zero undo and one redo group. |
| B3 | Actual redo at revision 3, original lineage. Held A2 stays unchanged while fenced; after explicit capture/adoption, B, one undo and zero redo groups. |
| B0Fresh | Close original; known preview then accept B into **distinct** native lineage at revision 0. Explicit capture/adoption yields B, empty undo and redo groups. Re-export equals B byte for byte. Close fresh; actual live count 0 and owner teardown complete. |

The runner compares the complete model, compact, actual ordered history
responses and snapshots against that literal bank. It does not reconstruct
a state from a screenshot or an expected output substituted for the engine.
The exact ordinary compact response is SHA-256
`47ac8e61d6bd5f67e2b186653d612d7b90b1a815117cf98e48ade9d67d46a467`.
The actual SHR1 response bytes are retained; the independent SHQ1 request
witnesses are encodings from actual admitted context/action, not
intercepted native call arguments.

Use the real receipt and output files from *your* run:

```sh
(
  cd "$READER_BASE/source"
  cmp examples/portable-exchange/expected-edited.solace.json "$READER_BASE/actual/outputs/exported.json"
  cmp examples/portable-exchange/expected-edited.solace.json "$READER_BASE/actual/outputs/reexported.json"
  cmp examples/portable-exchange/insert-nested.bin "$READER_BASE/actual/outputs/positive.sdp1"
  cmp examples/portable-exchange/evidence/browser-actual-patch.scp1 "$READER_BASE/actual/outputs/actual.scp1"
  test -z "$(git status --porcelain=v1 --untracked-files=all)"
  "$PYTHON" -B - "$READER_BASE/actual" <<'PY'
import json
import sys
from pathlib import Path

p = Path(sys.argv[1])
r = json.loads((p / "receipt.json").read_bytes())
o = json.loads((p / "actual-observation.json").read_bytes())
bank = json.loads(Path("examples/headless-editor/independent-expectation-v1.json").read_bytes())
assert r["actualStatus"] == r["browserRuntimeStatus"] == "Pass"
assert r["browserExecuted"] and r["sandboxActualArgsVerified"]
assert r["allRequestsLocal"] and r["consoleCount"] == r["pageErrorCount"] == 0
assert r["sourceAndInstalledPreserved"] and r["producerPreserved"] and r["currentSdkPackagePreserved"]
assert r["browserClosed"] and r["browserContextClosed"]
assert len(o["trace"]) == 31 and len(o["historyRows"]) == 12
assert [x["key"] for x in o["snapshots"]] == ["A0", "B1", "A2", "B3", "B0Fresh"]
assert o["finalLedger"] == bank["expectedFinal"]["ledger"] == r["actualCalls"]
assert len(r["actualOutputPins"]) == 22 and o["liveAfterClose"] == 0
assert o["distinctFreshLineage"] and o["acceptedRawKind"] == "opened"
assert o["undoRedo"]["undoRevision"] == "2" and o["undoRedo"]["redoRevision"] == "3"
assert o["stale"] == {"kind": "host-refused", "reason": "wrong-revision"}
assert o["unsupported"] == {"kind": "host-refused", "reason": "invalid-envelope"}
assert o["rejected"]["kind"] == "rejected"
assert o["rejected"]["diagnostic"]["operationIndex"] == 1
assert o["rejected"]["diagnostic"]["reason"] == "duplicate-block-id"
print("Pass: B was exported and imported at a new lineage; local live count 0.")
PY
)
```

A scoped successful intent has **31 stages, 12 history responses, 22
output roles, five captures/adoptions, two ordinary binding invocations
(one mutation and one actual atomic rejection), one carry, two opens,
two detaches/closes, two exports, one preview/accept, no cancel,
and final live zero**. Read the actual receipt, including source revision
and terminal step status. The runner's historical "Hold pending
independent/root acceptance" message is not a failed runtime or a new
closure decision.

## 6. Refusal, recovery, and unsupported portable versions

The same real exercise deliberately exercises three negative paths. A
stale resubmission using the old revision 0 context is
`host-refused / wrong-revision` before engine invocation. A fresh
late-invalid batch at revision 1 first stages P3 text replacement, then
attempts to insert already-existing P2. The actual authority rejects with
`invalid-target / duplicate-block-id`, code `dispatch-rejected`,
phase `core`, operation index 1 (zero-based), and retains revision 1.
The SDK keeps the identical held B1 view; a separate explicit full
capture verifies that the staged replacement did not commit. An ordinary
fake undo command is `host-refused / invalid-envelope` before
invocation. While a real history replay requires resnapshot, both old
and new-context follow-ups are `host-refused / not-ready` until
explicit recovery. These assertions are made in the same actual reader
trace, not inferred from the guide.

Keep three distinct failure classes: a pre-entry host refusal (check
current authorization, context, supported intent and busy state); a
definite binding rejection/noncommit (display the typed diagnostic,
retain last checked committed view); and an uncertain authority outcome
or projection fence (do not replay, read back actual owner/capture and
recover before editing). Close or retire an unavailable binding instead
of inventing state. Any UI message should distinguish a saved document
from a known in-memory accepted revision; keep the exact source safe.

The [portable exchange walkthrough](portable-exchange.md) provides the
separately verified native and ordinary ABI5 unsupported-format example.
It uses the exact
[426-byte v2 source](../../examples/portable-exchange/unsupported-version.solace.json),
SHA-256 `953f59c57909bd75c2818d046892b29436dea6df2f77174ef2ea8e02ded35e21`.
The actual codec admission is rejected unsupported, coverage partial,
`schema-mismatch / unsupported-format-version` with profile
`portable-format-v1`. No session is opened, no pending import token is
provided, and the original bytes remain unchanged. That is separate prior
actual evidence; the fixed ABI6 reader here previews the known B export,
not the v2 file. Do not substitute unsupported bytes into the admitted bank.

For an app adapting the current public I/O API, handle `not-admitted`,
`refused`, and `host-refused` distinctly; only a genuine current
`pending` token from a complete, known-compatible assessment permits
the explicit next `acceptImport` step. Render the unsupported diagnostic,
do not overwrite or relabel the source as v1, and offer only a separately
supported conversion or migration. No automatic downgrade or opaque
feature stripping. A report can be partial, and its retained finding
count is not an exhaustive incompatibility list. Unavailable or
inspection-only preserved semantics are not an editable known snapshot.
See [codec compatibility](../architecture/contracts/codec-compatibility.md),
[portable format](../architecture/contracts/portable-format.md),
and [read-only import preview](../architecture/contracts/codec-import-preview.md).

## 7. Where the fast path stops

The [injected authority contract](../architecture/adr/sdk-engine-boundary.md)
and [wasm boundary](../architecture/contracts/wasm-boundary.md) are the
source of truth for ownership and explicit, bounded validation. In the
ordinary success above, the edit path is typed command -> authority ->
checked compact -> immutable SDK view -> relevant synchronous observer.
No full portable encoding or network save is needed for that ordinary
commit. The verified recovery path is a separate bounded full capture;
it is not an optimization to conceal a missed event. This experiment
does not measure latency or promise responsiveness.

- **Save and index:** the app chooses the durable destination, batches
  or saves a specific admitted revision and handles errors, access and
  version conflicts. Export is not durability. Optionally use the
  public `attachHostEffects` with a host-supplied later-turn scheduler
  and persistence/index/telemetry callbacks, outside synchronous compact
  delivery. The [effects evidence](../release/evidence/sdk-008/README.md)
  qualifies a separate controlled-promise recording scope. Each lane
  coalesces latest-only, one active and latest pending, and offers no
  reliable per-revision audit/retry queue. A stalled lane can remain
  stalled; cancellation and `latestAcceptedContext` are advisory for
  the host and never roll back already performed I/O. Telemetry receives
  a token, not the projection. No sender or persistence provider is
  selected by the SDK.
- **Offline and sync:** with verified exact artifacts and a known
  document, this reader executes entirely locally with an external
  offline frozen install and loopback browser traffic. A host can
  choose a local-only workflow, but the app must provide durable
  storage, sync transport, conflict/convergence policy, retries, access
  revalidation and reconnect/recovery. No replicated authority, remote
  sync, offline-first durability or shared-history policy is qualified
  by this fixture.
- **Access:** the host chooses whether it may open, edit, import,
  export, sync or share this document, and enforces that separately
  at every service boundary. The checked command API accepts optional
  `authorize` and `cancelled` callbacks which can refuse before
  authority entry; they are not a permissions service, and cannot
  undo an in-flight commit. Revoke before entry where possible,
  stop queued work upon owner/session change, and handle any committed
  result honestly. Opaque current context and binding owner are
  correctness gates, not a user credential or ACL. A local file or
  remote import is never an instruction to grant different access.
  No PAT/OAuth, agent, permissions server or workspace policy is
  supplied/qualified by this guide.

In short: the host supplies and owns the binding factory and policy;
one checked session owns one handed-off port; the binding owns actual
document authority; the SDK observes its admitted results. Use only
the public local installed roots and explicit contracts. The example is
not a broad SDK stability, other browser/Node engine, physical native
device, generic document format, offline service, collaboration,
security, UI accessibility or product-release qualification.

## Independent reader result

Pending a fresh independent reader on the exact guide-bearing checkout
using the reviewed retained local artifacts. The earlier accepted
[SDK-011 evidence](../../examples/headless-editor/evidence/current-history-v2/README.md)
is a different actual run and is not a substitute for this guide's own
reader acceptance.

### Fresh independent reader evidence (2027-01-01)

The pending reader step above has now been independently executed, **Pass**,
from a fresh clean copy of the guide at
`6f13cc81b2f3227bf4ce479d759ab405fc16d33c`, tree
`d520df5b406e46eab94c50196fbd3291f912506b`. The measured guide was
30,338 bytes, SHA-256
`362f92691191e374da1ee61debe10df057ed275a6072aa6669f70c115561c3ad`.
The independent expected-only reader bank was 20,918 bytes, SHA-256
`c8bb9a3a3deb551145f78fdafd6c12346d12080dcf41885b419f634e1e22757f`,
with 14 accepted source pins. This later appendix does not change the
measured guide instructions.

The reader copied the shell blocks of sections 2 (original-input
route), 3 and 5 verbatim into one 3,320-byte script,
SHA-256 `4a569a3fed7c4c23e3eb878f8c524314b312d7c3145b34748955ae3f0b321031`,
and executed them once. The script exited 0 and its actual combined
output included the runner's terminal Pass and
`Pass: B was exported and imported at a new lineage; local live count 0.`
No optional cold-build block was executed. The detached clean runtime
checkout was the actual hosted `1b4f2e17e45f000f7224211051a131d3d56ed628`,
tree `200615be10088b14d1c47a4c17c65687e2b02569`; all original reviewed
SDK/WASM inputs were from the distinct accepted producer
`f05cff26d74585ec1bc57f9607399b33cc2e315a`, as specified above.
Both clean checkouts, both root locks, the original admitted artifacts,
and the actual standalone installed package roles and local frozen lock
were preserved. The reader performed the actual scoped local pack/frozen
consumer and browser check, not a second build of the admitted SDK/ABI6
producers or a re-attribution of the older runtime.

| Fresh independent reader evidence retained with the local qualification | Bytes | SHA-256 |
| --- | ---: | --- |
| Actual complete runner `receipt.json` | 49778 | `577c61ca57769725640da49532f8c8103d0b3a3d3268a7fc340d5dacd46275b2` |
| Actual `actual-observation.json` | 64680 | `01b34dd1ffab54792921a0693fe32d014619aa648f03fba048d03d0458aba3bb` |
| Reader combined original output | 321 | `cf51e6d2eb74fd02d4f4aade0f7cff0bb4350bfc4364a93de70103c32abc5d73` |
| Reader qualification (role/receipt pin metadata) | 20815 | `6444a9c6795fee5a7c5ef290133208906e1186a3fa29b9bc9ceaaf5f55c50012` |

The full local qualification independently rehashed the 17 runtime
procedure inputs, actual 11 step log identities and exact exits
(including the expected type refusal), both exact package archives
(11 and 8 regular roles), both external installed inventories
(12 and 9 including Bun installer metadata), eight original producer
roles, 20 locked archive inputs and all 22 actual output files.
The reader used the stated Bun/Node/Chromium/Playwright versions and
actual browser sandbox. Browser traffic was 13 allowlisted loopback
requests, with zero console or page errors; context and browser closed.

The independently reproduced trace matched all 31 expected stages,
actual 12 history responses, five exact snapshots, both B920 outputs and
the declared ledger. The current actual observation and all 22 output
files were byte-identical to the earlier independent literal comparison;
the actual receipt is new and identifies the detached hosted reader
revision and this run's step logs. Stale command and fake ordinary undo
were refused before entry, actual late duplicate operation index 1
rejected at revision 1 with unaltered B1, real undo and redo advanced the
authority to 2 and 3 with held prior projections until explicit capture
and adoption, and the fresh import returned a distinct revision-0
lineage with empty history. Final live count was zero.

This result satisfies the scoped standalone local guide reproduction and
its same-run rejection/recovery control. The original pre-provisioned
physical artifacts and raw reader files are retained locally with the
above identities; they are not published packages, vendored binaries or
registry artifacts. The separate prior unsupported-format v2 example
remains a reference, not a newly executed reader test. Host-owned
durable save, sync, access policy and real Node engine support remain
outside this measured scope.
