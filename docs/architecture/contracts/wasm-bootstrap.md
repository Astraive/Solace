# WASM-003 known-document bootstrap

This narrow initial artifact exercises actual portable v1 known-document
admission and explicit, bounded reads in the selected browser fixture.
It is **not** the full WASM-001/002 bridge ABI: dispatch, general explicit
snapshot exchange, multiple independent handles, full close contract,
opaque extension editing, synchronization, renderer/DOM, and release
distribution remain separate work. The public intentional wrapper uses
`wasm003-bootstrap-v1` / `solace.wasm-bootstrap-artifact.v1`, and a host
requiring the full bridge baseline is refused before a session opens.

## Clean build and identity

Use the reviewed Linux producer scope and the exact Rust 1.101.0
(native and wasm32-unknown-unknown std), Cargo 1.101.0, Bun 1.5.0, and
wasm-bindgen crate plus CLI 0.2.131. The toolchain contract records exact
observed binaries, host linker and installed target std file-set identity;
the separate component installation provenance must still be verified.
Use an isolated verified crate archive/index cache; the script checks
every Cargo lock checksum and does not copy user registry configuration
or credentials. The browser fixture uses the exact sandboxed
Chromium 156.0.8078.159 and Playwright 1.62.0 target only, not a support
minimum. No automatic installation or alternate compiler/runner fallback.

From a clean committed checkout, run the build with explicit real paths:

```sh
python3 scripts/build-wasm-bootstrap.py \
  --receipt-dir "$fresh_external_output" \
  --toolchain-dir "$verified_rust_bin" \
  --wasm-bindgen-bin "$verified_wasm_bindgen" \
  --bun-bin "$verified_bun" \
  --cargo-cache-dir "$verified_cargo_cache"
```

The output directory must not exist and must be outside the source.
The build refuses ambient compiler/linker/config overrides rather than
silently replacing them. It records exact source revision/tree, both
lock digests, producer tools, flags and the actual raw module, generated
WASM/JS/declarations, intentional wrapper and its own narrow TypeScript declaration and manifest byte identities.
Source and contributor Git configuration are unchanged. The producer
descriptor embeds a build-pair hash of exact pinned build inputs in
both intentional wrapper and module; actual artifact file sizes and
digests are recorded afterwards. The compile receipt explicitly states
browser runtime Not run. The static independent verifier checks bounded
canonical metadata and every distribution byte; it does not alone
authorize a build or prove browser behavior.

The consumer must supply a separately approved expected record for the
exact build, verify intentional wrapper bytes before executing it, and
choose the explicit same-origin resource mode. Wrapper validates exact
manifest, roles and expected digests, verifies bounded measured glue and
module bytes before instantiation, then checks actual module-originated
pair/capability metadata; generated glue/raw exports are private.
No partial live document or automatic ABI guess on failure.

## Actual known open/read/cleanup fixture

The wrapper admits one owned bounded compatible v1 input (single chunk
1 MiB, narrower than full bridge bulk), actual codec Editable result and
actual core-assigned initial revision. InspectionOnly does not open;
unknown optional sidecar payload is not silently stripped. Explicit
known root/child/text/heading/mark getters read actual session snapshot
facts, not a duplicate JS model. The bootstrap's minimum cleanup frees
the owned object and invalidates its local reference; this is not the
later independently qualified full handle lifecycle. No edit or whole
snapshot/export method is exposed.

Use the existing actual accepted CODEC003 canonical known fixture
(939 UTF8 bytes) and CODEC004 native InspectionOnly test fixture.
Set the real generated artifact root, independently approved build record,
verified Chromium executable and fresh external receipt directory.

```sh
SOLACE_BROWSER_ARTIFACT_ROOT="$build_output/dist" \
SOLACE_BROWSER_APPROVED_RECORD="$build_output/approved-build-candidate.json" \
SOLACE_BROWSER_EXECUTABLE="$verified_chromium_headless_shell" \
SOLACE_BROWSER_RECEIPT_DIR="$fresh_browser_receipt" \
bun test tests/browser/wasm/build-and-load.test.ts
```

The fixture uses actual sandboxed local browser loading only, exact
literal model/mark/escape expectations and actual codec refusal.
Missing/wrong/mismatched resources, full-host family mismatch, synchronous expected-record ownership and intrinsic typed-array/refusal controls are distinct from the positive known open
and cleanup. A missing prerequisite reports Not run/failure, never
a successful empty product result. Retain exact command/log/artifacts
and browser identity with independent review; no hosted deployment,
browser support matrix, performance or complete WASM phase inference.
