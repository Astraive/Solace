# Standalone portable exchange walkthrough

Open a small synthetic Solace document, make one edit, export it, and import the exported bytes into a fresh in-memory session. The same example also previews an incompatible document without opening it or losing its original bytes.

You need a clean source checkout and the verified build dependencies, not a Solace account, workspace, API key, renderer or running Solace service. The Rust example consumes the current local `solace-core` and `solace-codec` crates. The browser example consumes the existing ordinary ABI5 JavaScript wrapper and its paired, locally emitted WebAssembly. Neither is an installed or published editor SDK. Start with the [example files and source](../../examples/portable-exchange/README.md).

## 1. Know which portable data this example supports

The sample uses the current UTF-8 JSON envelope `solace.document`, format version `1`, encoding `utf8-json`, schema `solace.review-core` revision `1`, validation `core-validation-v1`, segmentation `uax29-17.0.0-default-egc` (Unicode 17 default extended grapheme clusters), and empty required/optional feature declarations. The known schema includes groups, paragraphs, headings with levels 1–6, and sparse bold/emphasis text runs. Offsets are explicit; UTF-8 byte, UTF-16 code-unit and grapheme positions are not interchangeable. See the [portable format](../architecture/contracts/portable-format.md) and [core validation](../architecture/contracts/validation-contract.md).

The portable envelope is not a workspace database, serialized session lineage, history, arbitrary HTML/Markdown/DOCX importer, or a rendering format. Canonical export may change JSON spelling and ordering while preserving represented semantics. Keep original source bytes separately; do not overwrite them with canonical output. Unknown mandatory semantics and unsupported versions are rejected, not silently relabeled or downgraded. Complete unknown optional feature preservation requires its own native guarded carrier or inspection-only path; the example's known-only browser does not strip those features or offer an editable import. There is no real historical migration route in the current production registry. See [codec compatibility](../architecture/contracts/codec-compatibility.md), [migration](../architecture/contracts/codec-migration.md), and [read-only import preview](../architecture/contracts/codec-import-preview.md).

These are bounded interfaces. The current codec maxima include 128 MiB encoded envelope, 48 JSON nesting levels, 256 UTF-8 bytes per identity, 256 feature tokens and 262,144 supplied mark runs. The core has independent maxima including 100,000 live blocks, tree depth 128, 1 MiB UTF-8 text per block and 64 MiB total live text. Ordinary ABI5 has one active bulk transfer per instance, a 128 MiB total transfer/projection bound, exact 1 MiB maximum chunks and at most 16 live handles. Direct known opening still uses the one-chunk limit. Additional limits also apply; these numbers are not guaranteed editable document sizes, performance or device support. Read the [ordinary exchange contract](../architecture/contracts/wasm-exchange.md) and [handle lifetime](../architecture/contracts/wasm-handles.md) before adapting the example.

## 2. Prepare a clean source checkout and locked tools

The exact pinned original fixture bank and product baseline are in [fixture-pins-v1.json](../../examples/portable-exchange/fixture-pins-v1.json). This walkthrough verifies the public product revision `e43d980d8a05007ebe9092ec4a4c1a9841c0880d` (tree `1d190aaaf2e913e652cccf28f121e245867916a2`) and requires the clean consumer checkout to contain that ancestor, the example files, and unchanged product/tool/lock inputs. Use the reviewed example-bearing checkout, not an arbitrary later release or a checkout with unrelated changed lockfiles. The original measurement revisions are retained separately in the [owner qualification](../../examples/portable-exchange/evidence/owner-qualification-v1.json).

Follow [build from source](build-from-source.md) to provision the exact verified local tools and locked public registry seed. For this Linux x86-64 replay use Rust/Cargo 1.101.0; for the browser producer also use the exact `wasm32-unknown-unknown` component, Bun 1.5.0+9749a871a and wasm-bindgen CLI 0.2.131. The actual browser runner requires the reviewed real Chromium headless shell 156.0.8078.159 executable and Playwright 1.62.0; the guide's browser prerequisite section records package/executable provenance, independent verification and sandbox requirements. If any exact prerequisite is unavailable, retain Not run rather than using a mock, a different package or disabling the sandbox.

Use a dedicated clean shell with no ambient build or Git overrides. Set the following absolute paths to the provisioned tools, verified locked cache and an existing external receipt parent (use an empty or uniquely named child per run):

```sh
# Run from the clean example-bearing repository root.
RUST_BIN=/absolute/verified/tools/rust/bin
BUN=/absolute/verified/tools/bun/bin/bun
WASM_BINDGEN=/absolute/verified/tools/wasm-bindgen/bin/wasm-bindgen
CARGO_CACHE=/absolute/verified/locked-cargo-cache
BROWSER_EXECUTABLE=/absolute/verified/chromium-headless-shell
BASE=/absolute/external/walkthrough-receipts
mkdir -p "$BASE"
test -z "$(git status --porcelain=v1 --untracked-files=all)"
```

The linked build guide shows how to acquire the locked Cargo registry cache with `cargo fetch --locked` and verify exact archived dependencies; a cold acquisition requires access to reviewed public package sources. Never update the root lock or substitute a different runtime version for this example.

## 3. Run the standalone Rust consumer

```sh
python3 -B examples/portable-exchange/run-native.py \
  --rust-bin-dir "$RUST_BIN" \
  --cargo-cache-dir "$CARGO_CACHE" \
  --receipt-dir "$BASE/native"
```

The runner creates a temporary external Cargo project, verifies the pinned real tools and the exact cached runtime crate, generates its own external lock offline and checks that closure against the root lock. It runs the tiny program with `cargo run --locked --offline --target x86_64-unknown-linux-gnu`. No root workspace member, package or lock is added or rewritten. In [main.rs](../../examples/portable-exchange/main.rs), the example calls `preview_import` without obtaining a document, explicitly decodes the same known bytes, and creates a real native transaction session. It submits two real ordered typed insert operations in one batch; this is the same semantic command as the browser fixture, not a native decoder of the SDP1 transport file. It explicitly calls the canonical encoder and admits its result into a separate fresh session. No migration or hidden repair is performed.

Read `$BASE/native/native-receipt.json` and `native-example.stdout`. The actual `export/edited.solace.json` and `export/reimported.solace.json` are new files. Both must match the independently frozen expected bytes; the source fixture and the prior session remain unchanged by the subsequent import/refusal. The native receipt also checks the fresh session has empty undo and redo groups.

## 4. Run the ordinary browser consumer

If you already have a genuine independently verified ordinary ABI5 pair built from the exact product baseline above, retain its original producer receipt, authorized expected record and all emitted bytes. Otherwise create a separate clean detached product checkout at that baseline. From the consumer repository root:

```sh
git worktree add --detach "$BASE/product-source" e43d980d8a05007ebe9092ec4a4c1a9841c0880d
(
  cd "$BASE/product-source"
  python3 -B scripts/build-wasm-bootstrap.py \
    --scope wasm007-explicit-exchange-v1 \
    --toolchain-dir "$RUST_BIN" \
    --wasm-bindgen-bin "$WASM_BINDGEN" \
    --bun-bin "$BUN" \
    --cargo-cache-dir "$CARGO_CACHE" \
    --receipt-dir "$BASE/ordinary"
)
```

Review the actual `browser-build-receipt.json`, `approved-build-candidate.json`, emitted manifest and all eight recorded roles. The producer's static verification is not runtime evidence. Select the trusted expected record from that reviewed producer; do not construct an approval by hashing an arbitrary downloaded artifact. This example requires scope `wasm007-explicit-exchange-v1`, ABI revision 5, release build with no verification-only feature, not the default ABI1 build, sealed parity fixture, instrumentation profile, or a previously emitted pair from another product revision. Keep the exact pair and producer record together. A newly built valid pair may have a different build identity; the runner checks the shared product source and exact authorized pair, not a guessed or renamed artifact.

Use the example-bearing checkout again (or substitute an existing reviewed exact pair directory for `ORDINARY`):

```sh
ORDINARY="$BASE/ordinary"
python3 -B examples/portable-exchange/run-browser.py \
  --artifact-root "$ORDINARY/dist" \
  --approved-record "$ORDINARY/approved-build-candidate.json" \
  --producer-receipt "$ORDINARY/browser-build-receipt.json" \
  --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$BASE/browser"
```

The runner independently verifies the exact approved product/build pair, artifact bytes, fixture origins, unchanged relevant source/tool/lock inputs, true browser executable/version and sandbox arguments. It serves only an allowlisted set of static example and artifact bytes over an ephemeral loopback port, starts a fresh genuine sandboxed browser, and collects same-run observations. There is no Solace server, account, upload to a service, or application UI.

[The short browser consumer](../../examples/portable-exchange/browser.mjs) uses the public ordinary `initializeExchange` and its verified binding, opens the exact known portable example, and dispatches the pinned real SDP1 command. It checks the actual returned SCP1 compact records and prospective caret. It explicitly exports to `{format:"solace.document", formatVersion:1, encoding:"utf8-json"}`, reads each exact ordered owned chunk and completes the output transfer. Export completion is not snapshot adoption. Then it begins an import to the same explicit target, uploads the retained export bytes, evaluates the actual preview, and separately accepts only complete known-compatible admission. A successful import creates a new independent lineage/revision; it does not replace the first handle. Browser history is neither exposed nor inferred. Close the fresh handle and explicitly tear down the binding.

Read `$BASE/browser/browser-receipt.json`, `actual-observation.json`, and `export/actual-patch.scp1`. The two actual exported files must match the same independent expected bytes as the Rust example. The actual observed source, artifact and fixtures must remain unchanged. A refusal before the browser runs (missing or stale artifact, wrong source or runtime) is not a successful example.

## 5. Check the result and the unsupported-input behavior

| Fixed input or output | Bytes | SHA-256 |
| --- | ---: | --- |
| `example.solace.json` (A, immutable original) | 750 | `36448700a5a6996a1be5fbdb12e5234848593dd581bf94a8575b9b4bcea9a81b` |
| `insert-nested.bin` (browser command) | 199 | `8fe6baee48ca6b45ab9b0e4d845626c8da160cda91d681693e6d8b4159aa7f75` |
| `expected-edited.solace.json` (B, independent expected canonical output) | 920 | `d1e346b888c20dc5b0b188025c1f31ac260f10032a1376bf57f79a3cf7633048` |
| Actual browser SCP1 compact response | 234 | `47ac8e61d6bd5f67e2b186653d612d7b90b1a815117cf98e48ade9d67d46a467` |
| `unsupported-version.solace.json` (unaltered original v2 input) | 426 | `953f59c57909bd75c2818d046892b29436dea6df2f77174ef2ea8e02ded35e21` |

The one batch inserts `G3` at child index 1 of `G1`, and paragraph `P3` at child index 0 of `G3` with text `solar ink`. The accepted compact response records two inserts; affected order is `G3,G1,P3` and root order is unchanged. The real mapped caret remains at `P1` boundary 5 in UTF-8, UTF-16 and EGC units with After affinity. The original working session changes revision 0 to 1. Explicit fresh import starts at revision 0 on a distinct lineage, with byte-identical canonical export (B). It does not inherit the prior session's history, handles or revisions.

Both examples also give the incompatible input to the actual read-only preview. For this fixed v2 source, the typed diagnostic is `schema-mismatch / unsupported-format-version`, profile `portable-format-v1` (browser diagnostic code `portable-rejected`). It is a rejected unsupported, partial report, with one retained finding, no current validated identity, no report limit and no computed source digest. The browser host has no pending import token or admission and the native example does not create another session. Present the actionable warning, not the raw input or an invented conversion:

> This walkthrough supports v1; keep the original file. Unsupported version; no new document opened.

Retain the exact 426 original bytes, do not edit `formatVersion` to make them fit, and arrange a separately supported format or migration if one becomes available. Both actual runners separately check the two accepted session states and the untouched source/unsupported bytes. The browser live-handle count is 2 before and 2 after the unsupported preview; closing the fresh handle leaves 1 and teardown leaves 0. Partial finding counts are not an exhaustive incompatibility report. The codec does not compute the source digest; the external example runner independently pins the input bytes.

## 6. Retain evidence rather than assuming compatibility

The original [owner qualification](../../examples/portable-exchange/evidence/owner-qualification-v1.json) retains exact actual Rust and browser consumer observations, distinct measured commits/trees, the approved shared product pair/producer projection, the registry and actual stale-product refusal (`Not run`, no browser). A [fresh independent reader](../../examples/portable-exchange/evidence/reader-qualification-v1.json) separately ran both examples from the clean guide-bearing source, using the same approved product pair, and verified the same positive/refusal outcomes, original bytes and source preservation. Both scoped runtime attempts exited 0; their actual observations matched the earlier owner bytes exactly. The later metadata link is not an assertion that the final documentation commit was executed. The four input files are exact copies of accepted synthetic fixtures with a new narrow QA005 target/purpose admission; ordinary application/user input is not covered by this sample and no default fixture policy was widened. The runnable source deliberately binds this fixed original bank, not an arbitrary filename or user upload. Adapt the APIs in your own authorized application rather than mutating these fixed pins or treating a preview as authority.

The example's successful outputs are small known-only semantic round-trips, not general editor compatibility, renderer/IME/accessibility/device support, published SDK distribution, public browser history, production migration, performance, security or release qualification. The prior [S1 scoped engine evidence](../quality/sqa-s1-review-record.md) and [codec round-trip contract](../architecture/contracts/codec-round-trip.md) keep their own exact source/target scope; this practical walkthrough is not their substitute.
