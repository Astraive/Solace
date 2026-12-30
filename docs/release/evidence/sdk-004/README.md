# SDK-004 — Checked typed command submission

[SDK-004](https://github.com/Astraive/Solace/issues/170) adds the public
headless `submitBatch` and `submitCommand` entry points on a caller-injected
SDK lifecycle. They admit an explicit document/lineage/revision context,
ordered semantic operations, tagged selection and history intent. The
semantic types cover the currently reviewed operation categories; actual
engine and browser qualification below is the particular nested edit
and its contrasts, not exhaustive operation or transport coverage.

The [command boundary](../../../../packages/sdk/src/commands.ts) copies
checked caller-owned envelope values before queued engine entry, rejects
wrong scope/base, admits authorization/cancellation again before the
one scoped binding call and does not coerce numeric revisions. It
checks data shape and finite structural copy limits, **not** the Rust
document model, Unicode boundaries, schema rules or native byte quota.
The root headless boundary remains explicitly dependency-free, with
only reviewed local TypeScript module edges.

The actual binding supplies authoritative compact ordered records and
structured diagnostics. The SDK checks result envelope/identity without
replaying those records. A Changed reply requires a new validated
baseline; it does not claim an installed successor. NoChange or
definite same-context non-stale rejection preserves an admitted
baseline unless an inconsistent delivery requires fencing. A true
stale-authority rejection retains its diagnostic and fences; a
definite non-stale refusal purportedly changing authority revision
becomes uncertain, as do malformed/unknown handoffs. Accepted
snapshot-required and uncertainty fence, never auto-retry or guess a
rollback. SDK-005 and subsequent work own actual checked projection
and document observer installation. No optimistic change, selection
or history notification is emitted.

## Actual scoped evidence

The independently admitted original [fixture bank](../../../../tests/fixtures/sdk/commands-v1/fixture-v1.json)
uses the reviewed original nested semantic trace and the exact new
independent late-duplicate contrast. A recording binding is a literal
trace authority for this test, not a JS clone of the core. The actual
recording tests show one call for the ordered nested insert; explicit
stale host revision refuses before a new call. Actual late duplicate
returns the structured rejection, leaving B, prior history,
selection marker and observers unchanged. There are also actual
host-envelope, one-command/NoChange, uncertain handoff, recovery,
authorization race, owned request, invalid diagnostic and inconsistent
revision controls.

- Actual product ordinary ABI5 build: accepted
  `8fde20e62154df3f7b58678d5c9e877722c5633d`,
  tree `4cf917b000f2088984ac591e807fd5f3c1925323`, exact
  [manifest](artifact-manifest.json),
  [approved record](approved-build-candidate.json) and
  [producer projection](producer-projection.json) with actual original
  receipt digest and eight roles. Build-alone runtime **Not run**.
- Actual [browser consumer](browser-receipt.json) source
  `1d36525f81511a2da01c2c4b25f06281b12d3b0b`,
  tree `bb041fd29464a1f342df6dd18d598e16f0e40b68`. The **test-only**
  injected ordinary port compiled the real SDK source, independently
  validated the two actual full known SPS1 captures (248 B r0,
  301 B r1), then explicitly adopted their genuine completions.
  Typed nested command fields reconstructed exactly the original
  199 B positive SDP1 and independent 200 B late-invalid frame.
  Actual sandboxed Chromium 156.0.8078.159 with Playwright 1.62.0
  executed the positive and negative, all requests local, no console
  or page errors.
- Actual accepted transition r0→1, independent current read base1,
  two nested inserts G3/P3 in order; 234 B actual SCP1 equals
  independently retained fixture, affected order G3,G1,P3 and
  unchanged root list; mapped P1 caret UTF8/UTF16/EGC5. Host stale
  r0 against admitted r1 made **zero additional binding calls**.
  The real late semantic duplicate staged operation 1 returns
  `dispatch-rejected/core/invalid-target/duplicate-block-id`,
  profile `core-validation-v1` and operationIndex 1. All three actual
  post-edit/stale/rejected canonical exports equal B920 exactly.
  There were 2 actual authority calls total, 1 real close/1 detach,
  zero live handles and zero SDK projected notifications. The one
  test host result note was not published by the SDK. Browser
  authoritative history is **not exposed**. See the
  [actual observation](browser-actual-observation.json).
- Actual [packed/recording receipt](packed-command-receipt.json),
  source `139e39dab79eccd30b2cc2250d2ebd73d6b67562`, tree
  `f9e3e2b40a09441f4fa31b65e9ee33a32d1413fe`. The only change
  relative to the browser-measured consumer is the private packed
  test procedure; actual evaluating SDK/browser source bytes are
  unchanged. 54/54 strict actual tests (14 checked commands,
  16 lifecycle, 24 fence), root bootstrap 17/17, hooks 19/19,
  existing test-kit strict check; [declared graph](declared-graph.json)
  six members, three prior Cargo edges, zero SDK edges. No SDK-004 lock
  change. Exact private tarball 9,027 B, five regular members (manifest,
  one built JS, three necessary declarations), no source/AOT/UI/WASM
  or private runtime module; real separate Node/Bun DOM-free package
  imports and public declaration checks, actual TS2322 wrong identity
  and TS2305 private gate refusals, forbidden presentation prepack
  exit1 before dist/tar. This packed test is a compatibility smoke,
  not a second real engine execution.

## Reproduce the narrow trace

Use a fresh source checkout and explicitly verified pinned local tool
paths; `ARTIFACT` is the output of the independently reviewed ordinary
ABI5 producer from the exact accepted product basis above, not an
arbitrary artifact. Set `BUN`, `NODE`, `CACHE`, `BROWSER`,
`ARTIFACT`, `PACK_RECEIPT` and `BROWSER_RECEIPT` explicitly to the
verified binary/cache/artifact paths and two fresh absent directories
outside the checkout. The evidence record keeps the two distinct
measured consumer revisions precise; replay the matching immutable
source for exact historical identity.

```sh
(cd packages/sdk && bun run test)
python3 packages/sdk/test/verify-packed.py \
  --bun "$BUN" --node "$NODE" --bun-cache "$CACHE" \
  --receipt-dir "$PACK_RECEIPT"
python3 -B tests/browser/sdk/run-commands-browser.py \
  --artifact-root "$ARTIFACT/dist" \
  --approved-record "$ARTIFACT/approved-build-candidate.json" \
  --producer-receipt "$ARTIFACT/browser-build-receipt.json" \
  --browser-executable "$BROWSER" --bun-bin "$BUN" \
  --receipt-dir "$BROWSER_RECEIPT"
```

The [qualification](qualification-v1.json) retains precise original
producer/actual source/fixture/log/output identities and two actual
earlier browser Fail receipts: a test assertion mistook the old
transition base for current-read base. Both genuine failures are
preserved; the corrected actual run independently distinguishes those
roles. No unauthorized output paths or logs containing private machine
paths are included. This is a scoped recording and actual emitted
ordinary browser command verification, **not** a published SDK, full
projected observer/history, renderer, broad hardware/platform support,
performance, production deployment or release qualification.
