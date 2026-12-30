# WASM-009: scoped owned-buffer lifetime verification

[WASM-009 #135](https://github.com/Astraive/Solace/issues/135) qualifies the
existing explicit known-only ABI5 exchange profile against its documented
[handle](wasm-handles.md), [compact response](wasm-patches.md),
[exchange](wasm-exchange.md), and [buffer boundary](wasm-boundary.md)
contracts. No new product interface, borrowed-output family, raw memory
export, or growth setter is introduced by this verification.

The generated native bindings' private views are temporary implementation
details. The intentional public wrapper returns owned host values and
bytes, including copies of genuine issued patch results and actual
snapshot/export transfer chunks. Retained bytes are historical data, not
an editable handle or authority for a different lineage or revision.
Completing, aborting, closing, or tearing down releases the native transfer
or session; it does not invalidate already-owned host output. Detached or
otherwise invalid caller input is not admitted as a dispatch.

## Actual scoped evidence

The separately reviewed [fixture reference](../../../tests/fixtures/wasm/buffer-lifetime-v1/reference-v1.json)
pins the original synthetic 1,000-row known document and two real compact
edits from WASM-006, and the known 20,000-row explicit exchange fixture from
WASM-007. Expected portable/SPS1/SCP1 bytes are independently defined and
reproduced before product execution. No generated large fixture is tracked.

Actual clean measured source revision `78a36419e1c18aa0c7a06ccc5543bac4e960ac99`,
tree `c660e54e2a7aeca367840d492b1606f5d31a14e4`: pinned emitted ABI5
artifact (eight producer roles), source/lock/approved-pair verified, in
sandboxed Chromium 156.0.8078.159 with Playwright 1.62.0. The [scoped qualification
packet](../../../tests/fixtures/wasm/buffer-lifetime-v1/qualification-v1.json)
retains the actual producer and actual runtime evidence separately, and the
static post-run source/tree/lock/approved-record binding. Native or other
runtime results are not inferred from this single actual browser case.

- Real matched module memory naturally grew from **2,228,224 (34 pages) to
  9,895,936 bytes (151 pages)** during the selected valid bulk workflow. The
  trusted isolated fixture transparently forwards the actual verified
  instantiation, returns its original native promise unchanged, restores the
  original primitive immediately, and records only actual memory lengths
  and buffer/view identity/invalidation. The old private temporary one-byte
  view and old buffer both became zero-length; reuse was observably invalid.
  The authorized one-page test-only fallback was not needed. This is not
  per-operation allocator attribution or a public borrowed-view feature.
- Genuine actual patch (199 bytes), snapshot (58,122 bytes) and portable
  export (131,310 bytes) retained independently owned exact digests before
  and after actual growth, successive edit, close, reopen, and teardown.
  The later valid edit produced its own exact historical outputs. Mutation
  and transfer-detachment of one caller patch copy did not alter the
  privately issued genuine result.
- Early transfer-detachment of the first caller-owned 1 MiB upload view
  during an actual 20,000-row staged upload did not alter the remaining
  native upload. Actual explicit preview/accept, full 1,160,120-byte
  snapshot (two chunks) and 2,620,308-byte export (three chunks) matched
  independent exact bytes. An actual earlier returned partial chunk stays
  historical after close cancels the remaining transfer and after teardown.
- A second actual same-lexical document in the same module has separate
  live authority. Reusing a detached valid command view produced the actual
  bounded `dispatch-rejected / malformed-data / invalid-field-shape /
  wasm-bridge-v1` wire diagnosis without mutation or operation index. The
  correctly moved, owned valid command actually edits only that second
  document; the first remains unchanged. Cross-lineage result continuity
  refused; retired handle and lineage did not target a newly opened same
  lexical identity (stamp 4, revision 0). Final actual live count is zero.
  No forced GC, physical-memory reclamation, or cross-instance generalization.

The actual checked Bun test passed 1/1 (12 assertions); independently
computed fixture/tamper checks 4/4. Separate actual missing-artifact and
missing-runtime-prerequisite attempts remain Not run; an ambient override
producer refusal is retained separately. These are not runtime passes.

## Reproduce

Use the [pinned source preflight](../../guides/build-from-source.md) and
clean dedicated shell (no ambient compiler/Git overrides), independently
approved emitted production-equivalent ABI5 artifact from the exact clean
test source, pinned Bun/Rust/wasm-bindgen and installed pinned Playwright
Python runtime, and a real sandboxed verified browser:

```sh
python3 tests/fixtures/wasm/buffer-lifetime-v1/test_reference.py
python3 scripts/build-wasm-bootstrap.py --scope wasm007-explicit-exchange-v1 \
  --receipt-dir <fresh-external-build-dir> \
  --toolchain-dir <verified-rust-tool-directory> \
  --wasm-bindgen-bin <verified-cli> --bun-bin <verified-bun> \
  --cargo-cache-dir <verified-locked-cache>
SOLACE_BROWSER_ARTIFACT_ROOT=<build>/dist \
SOLACE_BROWSER_APPROVED_RECORD=<build>/approved-build-candidate.json \
SOLACE_BROWSER_EXECUTABLE=<verified-sandbox-browser> \
SOLACE_BROWSER_RECEIPT_DIR=<fresh-external-runtime-receipt-dir> \
  bun test --check tests/browser/wasm/buffer-lifetime.test.ts
python3 tests/fixtures/wasm/buffer-lifetime-v1/verify_qualification.py \
  --producer-dir <build> --browser-receipt <runtime>/browser-run-receipt.json \
  --browser-executable <verified-sandbox-browser> \
  --source-commit <actual-measured-commit-or-exact-reviewed-tree-equivalent>
```

Keep actual returned historical bytes and actual observations distinct from
expected fixture data. If the matched real module memory cannot be
observed or actual growth is unavailable, the required memory-growth row
is Hold/Not run; no mock memory, private content read/write, or unrelated
runtime substitutes. A changed source, artifact, approved pair, profile,
fixture, procedure or target requires appropriate review and new
applicable evidence. This limited result is not general browser conformance,
heap/latency/device capacity, native mobile verification or S1 acceptance.
