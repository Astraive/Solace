# Known portable engine parity (WASM-010)

This original synthetic fixture transports the accepted CORE-026
[native mixed trace](../../../../crates/solace-core/tests/trace_replay_fixtures/README.md)
into an explicitly admitted portable v1 document. The initial native
CORE-026 oracle started at revision 7; portable decoding creates a fresh
revision-0 lineage. The independent expected table translates only the
reference revision labels, not observed results. The actual engine supplies
the revisions, selection mapping, history and every accepted/refused effect.

The fixture is **verification only**. The off-default Cargo feature
`parity-verification` enables the actual projected-owner history test
seam and the sealed no-argument fixture. It exposes no product history
handle or command parser, raw memory, persistent document, arbitrary
caller bytes, or replay authorization. The ordinary ABI5 browser artifact
does not contain the sealed export and still does not expose public
undo/redo. The actual separately emitted test artifact executes the same
production core and admitted projected registry in a real browser. See
[the scoped verification contract](../../../../docs/architecture/contracts/wasm-parity-verification.md).

## Exact fixture and evidence

- `portable-A.json` is the authored canonical synthetic seed, including
  ordered nested groups. `input_recipe.py` reproduces the fixed original
  SDP1 frames, including a separate validated initial marker and a separate
  unrequested fresh-import marker. `inputs-v1.json` pins length and SHA-256,
  and names an accepted incompatible input.
- [Independent QA companion](../../../editor/wasm010-parity/README.md):
  fixed independently authored canonical expectations, 21 exact steps,
  actual shared QA007 comparison of 14 representable rows, and a typed
  companion for the seven specialized, compact-unavailable replays.
  It checks actual model/selection/history/queues/canonical export,
  ordinary effect facts, actual restored anchors and fresh import. The
  actual shared QA005 registry admits the scoped authored/command records;
  the already-measured uppercase seed is verified by the exact separately
  pinned input manifest, not silently admitted through a renamed alias.
- [Qualification inventory](evidence/qualification-v1.json) distinguishes
  the actual measured source tree from the later comparator/evidence
  commits. The original raw sealed observations from independent
  native debug, native optimized, and actual browser are byte-identical.
  Retain one deterministic gzip copy (`sealed-actual-observation.json.gz`)
  with its exact uncompressed SHA-256 and size, not three duplicate files.
  The separately measured ordinary ABI5 overlapping-prefix observation is
  `ordinary-actual-observation.json.gz`. The browser and native receipts
  remain distinct; equality does not substitute for actual execution.

Run from a clean checkout with the exact locked Rust/Bun/native/browser
prerequisites selected by the
[contributor preflight](../../../../docs/guides/contributor-preflight.md).
The scope-specific browser producer and verifier select the sealed fixture
separately; the ordinary producer remains the explicit ABI5 profile.

```sh
# Verification-only native run: independently execute both actual profiles.
cargo test --locked --offline -p solace-wasm --features parity-verification --test parity_fixture -- --nocapture
cargo test --locked --offline --release -p solace-wasm --features parity-verification --test parity_fixture -- --nocapture
# Each log's PARITY_ACTUAL_V1 line contains the actual raw observation JSON.
```

The genuine browser procedure requires the two freshly emitted, separately
verified artifact pairs, an explicitly selected sandboxed browser, and a
new receipt directory outside the checkout:

```sh
python3 scripts/build-wasm-parity-fixture.py --receipt-dir "$SEALED" \
  --toolchain-dir "$RUST" --wasm-bindgen-bin "$BINDGEN" --bun-bin "$BUN" \
  --cargo-cache-dir "$CARGO_CACHE"
python3 scripts/build-wasm-bootstrap.py --scope wasm007-explicit-exchange-v1 \
  --receipt-dir "$ORDINARY" --toolchain-dir "$RUST" --wasm-bindgen-bin "$BINDGEN" \
  --bun-bin "$BUN" --cargo-cache-dir "$CARGO_CACHE"
python3 tests/browser/wasm/run-parity-browser.py \
  --sealed-artifact-root "$SEALED/dist" --sealed-approved-record "$SEALED/approved-build-candidate.json" \
  --ordinary-artifact-root "$ORDINARY/dist" --ordinary-approved-record "$ORDINARY/approved-build-candidate.json" \
  --browser-executable "$BROWSER" --receipt-dir "$ACTUAL_BROWSER"
```

The runner verifies each artifact pair and records actual sandboxed browser
observations. It does not infer native or browser success from compilation.
Compare the independently obtained native JSON and browser JSON through
the companion commands, preserving their execution receipts. For a
read-only audit of the retained raw observations, decompress in a new
directory and verify the lengths and SHA-256 in the qualification inventory.

```sh
gzip -dc tests/fixtures/wasm/parity-v1/evidence/sealed-actual-observation.json.gz > "$AUDIT/sealed-actual-observation.json"
gzip -dc tests/fixtures/wasm/parity-v1/evidence/ordinary-actual-observation.json.gz > "$AUDIT/ordinary-actual-observation.json"
cp tests/fixtures/wasm/parity-v1/evidence/browser-run-receipt.json "$AUDIT/browser-run-receipt.json"
bun --check tests/editor/wasm010-parity/registry.ts
bun --check tests/editor/wasm010-parity/compare.ts "$AUDIT/sealed-actual-observation.json" \
  "$AUDIT/sealed-actual-observation.json" "$AUDIT/browser-run-receipt.json"
bun --check tests/editor/wasm010-parity/calibrate.ts "$AUDIT/sealed-actual-observation.json"
```

The shared compressed raw file is only for reviewing three previously
independent byte-equal captured results, not a command to perform
independent target executions. For a new qualification use separate actual
native and browser output files and exact new artifact receipts.
Missing/mismatched runtime identity is Not run/Hold; intentional mismatch
calibrations operate only on disposable copies and are not product runs.
