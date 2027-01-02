# WASM-015: explicit verified browser capability negotiation

This is a finite opt-in host-side admission helper for the existing ordinary ABI5 exchange and explicitly selected ABI6 history artifacts. It does not replace the actual registry or introduce a new native export, default profile, package, schema, wire, or engine authority.

The helper verifies a bounded own-data request, chooses the exact known review-core schema and portable format, requires all 19 common declared families, and handles local history as an explicit optional capability. Neither version is inferred from private generated function names. The detached capability declaration is deeply frozen before any existing actual initializer can allocate its registry. A separately approved canonical expected record, exact local wrapper bytes and pair identity are verified before the intentional wrapper is imported. The unchanged designated existing initializer checks the actual canonical manifest, physical generated glue and module, and actual native metadata before creating the binding. Approval is trusted host input: hashes are integrity identities, not a signature or sandbox against a malicious approved provider.

## Observed qualification

The exact measured candidate source was `59198da8815d990c331dfb2d3b61539a88b7e844` (tree `28c03ff86f9306f3831e823eb68fa3b924a44de2`); the two actual independent emitted products came from the identical, separately clean accepted `bd23cff5ed2cf3736d3dc037832fedc1deedcbc4` (tree `7001917748183cea1249ef3c783ad33e607e0b58`). At qualification scope readback, accepted main `4387fd455eb32dedd494766de38b1a48c2929c2f` retained all 192 admitted product roles and the 28 current basis pins exactly; the actual producer is still attributed to its original accepted source. Do not reattribute the actual runtime to this later revision.

The [original expected-only bank](../independent-expectation-v1.json) and [separate current admission](../current-source-admission-v1.json) are unchanged. The genuine missing-module RED and initial TypeScript cast-refusal are distinct actual observations. The final corrected source passed 19 named tests (115 expectations) and a strict check of three files. The one isolated frozen offline install was unchanged after checking.

Both genuine existing producers passed and have independent exact output roles: [ABI5 approved record](abi5-approved-v1.json), [manifest](abi5-artifact-manifest-v1.json) and [physical admission](abi5-physical-admission-v1.json); [ABI6 approved record](abi6-approved-v1.json), [manifest](abi6-artifact-manifest-v1.json) and [physical admission](abi6-physical-admission-v1.json). They expose the same 19 accepted required families. The ABI5 declaration says local history is not emitted, without probing; the ABI6 declaration adds three designated methods and the 4096-byte history-control limit.

The exact [actual browser receipt](browser-run-receipt-v1.json) passed all eight local sandboxed Chromium contexts with no page or console errors or nonlocal requests. Both actual native owners started at live count 0, opened the known review-core 399-byte `doc-w` fixture at revision zero, read the admitted text and metadata, and exported exact original canonical bytes. Both closed the real handle once, observed native zero before teardown, then disposed their own registry; the final closed-facade count is not another native query. Only the explicitly selected ABI6 owner performed one real empty history-state read. No edit, replay, memory release, full method-by-method parity, or durable history claim is made.

Three representative refused preflight controls use the genuine fresh ABI5 expected record (unsupported manifest version, unsupported required family, history required with ABI5); the wider 17 pure preflight variants use static historical metadata only, no older binary was fetched. The physical other-wrapper control refused before any Blob import; the other-module bytes refused the actual integrity check. A separate explicitly synthetic incompatible record retains the genuine ABI5 build inputs and pair but substitutes exactly the two fresh ABI6 generated module and glue pins and recomputes its canonical manifest. The real unchanged ABI5 initializer admitted their physical hashes, then refused the actual designated native module metadata mismatch. No binding/document handle was published in any refusal case. Where no binding exists there is no manufactured native live-count observation.

The verification is browser-local and known-only; no arbitrary schema, generated-symbol discovery, generic custom provider security, package/registry publication, default profile change, browser performance, optional feature attestation, or product-wide platform support is claimed.

## Reproduce the scoped proof

Use the exact separately accepted producer checkout above with pinned verified toolchain and locked offline cache. The test consumer must use the exact measured source tree above, with only the seven reviewed added source/test/fixture paths relative to the admitted producer ancestry; do not execute from a later qualification-only tree without explicitly selecting the measured source tree. A hosted reminted commit may have a different commit identity but must retain the exact measured tree and procedure.

Use the existing producer script separately once for each explicit scope (each output location must be fresh and outside either source checkout):

```sh
python -B scripts/build-wasm-bootstrap.py --scope wasm007-explicit-exchange-v1 --receipt-dir <ordinary-out> --toolchain-dir <verified-rust-bin> --wasm-bindgen-bin <verified-bindgen> --bun-bin <verified-bun> --cargo-cache-dir <verified-cargo-cache>
python -B scripts/build-wasm-bootstrap.py --scope wasm015-history-replay-v1 --receipt-dir <history-out> --toolchain-dir <verified-rust-bin> --wasm-bindgen-bin <verified-bindgen> --bun-bin <verified-bun> --cargo-cache-dir <verified-cargo-cache>
```

In the isolated consumer, with the same pinned Bun and root's existing frozen offline dependencies where needed:

```sh
bun --no-install test tests/browser/wasm/wasm-capabilities.test.ts
bun check --no-script --target ESNext --module Preserve --moduleResolution bundler --types bun --strict --noUncheckedIndexedAccess --noEmit --skipLibCheck=false tests/browser/wasm/wasm-capabilities.test.ts crates/solace-wasm/browser/wasm-capabilities.d.mts
python -B tests/browser/wasm/run-wasm-capabilities-browser.py --product-source <accepted-producer-source> --abi5-build <ordinary-out> --abi6-build <history-out> --browser-executable <verified-chromium> --receipt-dir <fresh-browser-receipt>
```

See [qualification](qualification-v1.json) and [safe verification log records](verification-logs-v1.json). No generated binaries, vendor archives, native artifacts, or path-bearing original log text are distributed in this evidence packet.
