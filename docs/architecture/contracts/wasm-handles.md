# WASM-004: independent known-document handles

This is the scoped local lifetime profile for [WASM-004 #130](https://github.com/Astraive/Solace/issues/130), building on the actual narrow WASM-003 artifact and accepted WASM-001/002 design. The default bootstrap build remains the original one-live **wasm003-bootstrap-v1** scope, ABI revision 1. The explicitly selected **wasm004-handles-v1** scope uses ABI revision 2, wire kind `wasm004-known-handle-read-close-v1`, wire revision 1, and distinct approved-build/manifest schema. Neither declares the complete wasm-bridge-v1 dispatch or explicit snapshot families.

## Actual authority and lifetime

The selected profile has exactly four actual families, in declared order:

- `open-known-portable-handles-v1`
- `read-known-handle-state-v1`
- `close-handle-v1`
- `teardown-handles-v1`

A clean build emits the intentional paired wrapper, matching generated glue/module and corresponding type declarations. The caller authorizes the exact expected build record and verifies wrapper bytes. Initialize with `initializeHandles`, exact families and the module's matching recorded identity. No implicit fallback or guessing old/full capabilities. Each separately verified instantiated module permits one private Rust registry. A live registry owns at most **16** actual admitted sessions. Checked owner identity, private slot and non-wrapping generation are not caller fields, pointers, portable IDs or serializable host values. The wrapper issues an opaque object token whose exact identity indexes only that binding's live private key. The actual Rust registry independently validates key authority and owns the session.

Open validates capacity before copying input or decoding; the independently bounded known-only portable open is still a single 1 MiB chunk. Unknown opaque features remain inspection-only at this bridge boundary even though the distinct native CODEC-006 path has a guarded carrier. The same portable document/block IDs and initial revision on separate opens do not establish equal live lineages. Failed open allocates no live slot. Generation exhaustion retires its slot and eventually fails explicitly if none remain available without wrapping.

The public read methods require the exact live handle token before inspecting an ID/index or calling generated data getters. They return owned bounded JS values; no retained WASM view, key, raw glue or session. Metadata reports the actual document ID, initial-revision predicate and root count. The separate revisioned dispatch/context and complete snapshot protocol are future tickets; no numeric live revision encoding or context supplied by a caller is inferred by this read-only scope.

`close(handle)` invalidates the host token before the Rust registry invalidates the generation and releases its session, then frees the private key. Repeated close/read or foreign/forged/retired token returns a bounded diagnostic `invalid-target / invalid-handle` with bridge profile `wasm-bridge-v1`. Full capacity independently returns `quota-rejected / limit-exceeded`, limit `bridge-live-handles`, maximum 16. `teardown()` invalidates all tokens first, then explicitly releases the native sessions, private generated keys and owning registry; no GC dependence. Successful teardown reports zero live sessions, all further operations except the zero count refuse. Unexpected generated/local faults poison the binding; no successful disposal or zero-state claim after an uncertain release. Abandon/recover independently rather than assuming a failed trap released state. The approved wrapper and its same-realm host environment must be trusted; no claim of adversarial JS realm isolation.

This is not an edit, export, durable save, revision advance or authorization system. No streaming captures exist in this scope. Already copied text/metadata/mark values can remain readable after close and are not a live handle. The native generation-exhaustion calibration directly sets a private fixture near the final counter, not a public setter or billions of iterations. Native/browsers are separate actual evidence; no allocator/heap performance, memory-growth, device/browser support matrix, edit parity or deployment qualification.

## Reproducible scoped verification

Use the pinned existing producer and exact verified tools/cache as documented in the contributor preflight. Select the new profile explicitly:

```sh
python3 scripts/build-wasm-bootstrap.py --scope wasm004-handles-v1 \
  --receipt-dir <fresh-external-directory> --toolchain-dir <verified-rust-wasm-bin-directory> \
  --wasm-bindgen-bin <verified-cli> --bun-bin <verified-bun> --cargo-cache-dir <verified-pinned-cache>
python3 scripts/verify-wasm-bootstrap-artifacts.py --scope wasm004-handles-v1 \
  --artifact-root <receipt>/dist --approved-record <receipt>/approved-build-candidate.json
cargo test -p solace-wasm --locked --offline
SOLACE_BROWSER_ARTIFACT_ROOT=<receipt>/dist \
SOLACE_BROWSER_APPROVED_RECORD=<receipt>/approved-build-candidate.json \
SOLACE_BROWSER_EXECUTABLE=<verified-sandbox-browser> \
SOLACE_BROWSER_RECEIPT_DIR=<fresh-external-browser-receipt> \
  bun test --check tests/browser/wasm/handles.test.ts
```

The independent verifier defaults to the old scope, so a new-scope expected record submitted without explicit selection refuses rather than being inferred. The actual browser fixture verifies artifact bytes, source identity and sandboxed browser, then the 20 original fixture inputs by exact digest and real scoped outcomes. Existing default bootstrap static and actual browser checks remain separate; build/compile does not establish runtime. Preserve source/target/manifest/artifact receipts with actual observations and bounded typed negative results. No hosted or release claim.
