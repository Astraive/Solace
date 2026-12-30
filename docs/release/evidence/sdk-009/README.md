# SDK-009 — Explicit versioned extension registration

[SDK-009](https://github.com/Astraive/Solace/issues/192) adds opt-in,
dependency-free registration to the existing headless SDK entry, not a
second editing authority. It negotiates reviewed, host-declared known-only
capabilities. There is no plugin discovery or automatic renderer, codec
or engine initialization.

## Scoped contract

- The registerExtensions function selects supported extension API major 1/minor 0,
  checks finite own-data descriptors, namespace ownership and binding
  compatibility, and preserves declared host order. Duplicate extension or
  descriptor IDs, overlapping namespaces, duplicate role mappings,
  unsupported capabilities and incompatible ranges refuse before an editing
  session is opened or any proposal/presentation is invoked. The solace.*
  namespace is reserved; caller-provided source metadata is not authentication.
- Registration exposes immutable data-only block, command, renderer and
  codec descriptors. The registry privately retains explicitly supplied
  trusted host callbacks. Codec/block descriptors declare existing capability,
  not custom schema or executable codec support. The resolveRegisteredRenderer function
  requires the exact host owner and descriptor and returns an explicit
  host-only presentation callback; registration and editing never auto-execute
  it. This capability-scoped API is not a third-party security sandbox.
- The openRegisteredSession function delegates to the checked open/cancellation/cleanup
  lifecycle. The invokeRegisteredCommand function checks actual caller-held context,
  registry owner, scope, revision, allowed operation kinds, controls and
  current factory at proposal and checked entry; the proposal cannot retarget
  the context. Existing submitBatch owns full shape validation, the sole
  binding invocation, diagnostics and accepted/uncertain outcomes. The opt-in
  change stream uses the same authority, not another editing engine.
- The package root now has explicit extension values/types and the required
  extension declaration. The ES-only compiler, exact public entry, module/
  import inventory, workspace checker and private package fence remain.
  The module admits exactly the local session/command edges. Its one quoted
  accepted portable codec identity, solace.document, is permitted only in the
  exact policy clause. The conservative browser/global token fence is
  unchanged elsewhere; negative tests still refuse presentation imports,
  ambient syntax, duplicate/missing identity and unrelated edges.

## Actual measured targets

The accepted product/SDK base was 90fff0adb5f009001be57eb6a08988ca27a73e1d,
tree 0ccec638f9fcea1dde622879a97702ca91490f37 (normal SDK-005 merge).
The actual joined consumer source was
47311c45cf0951aa77a8d0b6641e663e0fecc67a,
tree faf1ca3cc3e82f8d809409cbf0527782be666bfd.
The final root lock SHA-256 was
5829aa1bd3599f12338aa7f7a71fbb013d55442993e9793a59caf2a9cbe50317.
The joined consumer did not change that lock or any Rust/producer inputs.
This archival metadata is not an executed source revision.

### Recording and installed local SDK package

Full SDK strict ES/test compilers, 94/94 actual tests (597 expectations),
root bootstrap 17/17 (125 expectations), hooks 19/19, strict existing
test-kit (265 files), repository and pinned offline manifest graph pass.
The public recording integration observes a registry-owned proposal, one
checked authority invocation, matching notification/result deduplicated
to one compact delta, one initial capture, unchanged row reference,
stale context refusal before another proposal, and detach/release once.
The original lifecycle/command/stream tests remain. The synthetic recording
test's repeated 'a' source SHA shape is a deliberate metadata marker,
not attestation.

The actual 21,048 B private tarball has seven regular roles: manifest,
built ESM and five necessary declarations. Separate offline seed and
fresh frozen local consumer installs reproduce the exact local tar
integrity/411 B lock. Actual Node v24.24.0 and Bun 1.5.0+9749a871a import
by the public package name and run the recording extension/stream
case. Duplicate/version refusal occurs before a registry-owned opening
or invocation; a private subpath refuses. Strict installed declarations
accept the public interfaces; two wrong-version identities produce
actual TS2322, and all six raw/private names refuse (four TS2305, two
TS2724). A forbidden presentation prepack refuses before dist/tar. The
root frozen install includes accepted UI004 workspace dependencies; the
SDK package itself is dependency-free. No packed real-engine editing
is inferred from this recording proof.

### Actual sandboxed ordinary ABI5 browser: public entry source fixture

A fresh accepted-base ordinary producer, wasm007-explicit-exchange-v1,
ABI 5, pair b46f838aedb29338972b81f62b48a135ff918d034d146ff4effa7ed243f9b1bd,
passes eight emitted role checks, twenty locked archive identities, two
tool steps and canonical manifest/approved-record linkage. Its producer
BrowserRuntime status is Not run; the separate actual Chromium
156.0.8078.159/Playwright 1.62.0 consumer loaded that emitted artifact with
verified sandbox, eleven exact local responses, no console/page errors.
The independent [joined admission](../../../../tests/fixtures/sdk/extensions-v1/joined-admission-v1.json)
pins the original descriptor bank plus exact accepted current source,
fresh product and actual-current pin deltas. No historical lock exception.

Five actual pre-open negative registrations (duplicate extension ID,
incompatible API major, incompatible API minor, unsupported custom block,
duplicate descriptor ID) each have zero factory opens, native live handles,
proposals, invokes and presentations. The two original declared descriptors
remain in host order fixture.structure, fixture.text; exact owner resolution
checks renderer metadata only. One actual registered command encodes the
independent 199 B input and follows the existing checked SDK binding into
the actual engine. Accepted r0→1 yields the exact 234 B compact frame,
ordered G3 under G1 then P3 under G3, affected G3/G1/P3, and actual P1
caret 5/5/5 After. Complete baselines A248/B301, canonical B920 and
post-stale B920 match the independent literal. Stale context refusal
precedes another proposal or authority call. Actual open/proposal/invoke/
release/detach one each, host notification one, unprojected SDK
notification zero, native live count zero after cleanup.

This particular actual browser fixture uses the existing explicit test-only
baseline seam and the newly public extension entry. It does not attach the
SDK projection or install a packed SDK inside Chromium. The actual
installed recording and source-browser targets must not be relabeled as a
standalone installed real-engine consumer.

## Retained failures and attribution

The original isolated dc4f9a5 browser receipt is retained verbatim as
[prior-isolated-browser-receipt.json](prior-isolated-browser-receipt.json).
Its true successful semantic observation validated both original admission
and descriptor inputs, but its top fixtureManifest mistakenly names the
3181 B descriptor instead of the 7732 B admission. The prior receipt
disposition is **Hold for attribution**, not current-source qualification.
Its actual raw observation is byte-identical to the separately measured
final raw observation retained here. The old receipt is not rewritten.
The isolated fix captures the fixture pin before reading the descriptor;
the final actual joined receipt correctly distinguishes the 12196 B joined
admission, original historical admission and descriptor input.

An initial joined pack preflight refused external cache links before tests.
A new closed local cache copy retains exact previously verified regular
dependency bytes and remaps ten links to byte-identical local directories
(four formerly external); the unchanged containment guard passed. No
guard bypass, new registry download, root lock or product change.
The first contained-cache actual trial passed SDK tests, installed
Node/Bun recording and six genuine private type refusals, but the verifier
stopped because private registeredSessions emitted actual TS2724 rather
than expected TS2305. A narrow test-only correction matches that observed
code, retains all six checks, and a separately measured final pack passes.
Earlier initial missing public-entry, owner, checked-entry, compiler
harness and child executable PATH refusals are retained as distinct
check pins rather than counted as final passes.

The [qualification](qualification-v1.json) binds all actual output,
receipt, source and check identities. The public-safe producer projection
omits absolute local tool/output paths, not role/log identity. No registry
publication, new semantic schema, opaque codec adoption, product renderer
execution, public history/replay, distributed synchronization, physical
memory, broad platform support or release qualification is claimed.

## Replay the exact scope

Use independently verified local pinned tooling, the exact accepted product
source for the ordinary producer, the exact measured consumer source for
both joined tests, a closed Bun cache, and fresh external receipt
directories. Do not substitute a newer source/lock into these receipts.

    python3 -B scripts/build-wasm-bootstrap.py \
      --scope wasm007-explicit-exchange-v1 --receipt-dir "$ARTIFACT" \
      --toolchain-dir "$RUST_BIN_DIR" --wasm-bindgen-bin "$WASM_BINDGEN" \
      --bun-bin "$BUN" --cargo-cache-dir "$VERIFIED_CARGO_CACHE"
    python3 -B packages/sdk/test/verify-packed.py \
      --bun "$BUN" --node "$NODE" --bun-cache "$CLOSED_BUN_CACHE" \
      --receipt-dir "$PACK_RECEIPT"
    python3 -B tests/browser/sdk/run-extensions-browser.py \
      --artifact-root "$ARTIFACT/dist" \
      --approved-record "$ARTIFACT/approved-build-candidate.json" \
      --producer-receipt "$ARTIFACT/browser-build-receipt.json" \
      --browser-executable "$BROWSER" --bun-bin "$BUN" \
      --receipt-dir "$BROWSER_RECEIPT"

Keep the accepted ambient-override, artifact, source and cache guards active.
