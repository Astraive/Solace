# Isolated local WASM package qualification

[WASM-012 #233](https://github.com/Astraive/Solace/issues/233) exercises the
ordinary known-only ABI5 artifact installed into a separate temporary Bun
consumer, without workspace infrastructure or a source alias. This is a
**local private verification package**, not a registry package name,
publication, general bundler compatibility, public SDK or release
decision. The existing [explicit exchange contract](../architecture/contracts/wasm-exchange.md)
and its bounded owner authority remain unchanged.

## Build and verify the local artifact

Use the exact already reviewed, clean accepted producer source named in
the [qualification record](../../tests/fixtures/wasm/packaged-consumer-v1/qualification-v1.json).
It is distinct from the subsequently committed consumer test procedure.
The test runner refuses a different producer or changed product, loader,
producer procedure, lock/config or unreviewed consumer source paths.
Use the pinned local prerequisites in
[contributor preflight](contributor-preflight.md).

```sh
# From the named clean accepted producer source, with a fresh outside-repo directory:
python3 scripts/build-wasm-bootstrap.py --scope wasm007-explicit-exchange-v1 \
  --receipt-dir "$ARTIFACT_BUILD" --toolchain-dir "$RUST_BIN" \
  --wasm-bindgen-bin "$BINDGEN" --bun-bin "$BUN" --cargo-cache-dir "$CARGO_CACHE"
python3 scripts/verify-wasm-bootstrap-artifacts.py --scope wasm007-explicit-exchange-v1 \
  --artifact-root "$ARTIFACT_BUILD/dist" \
  --approved-record "$ARTIFACT_BUILD/approved-build-candidate.json"
```

The actual qualification used the fresh approved ordinary producer on
accepted S1 source `e43d980d8a05007ebe9092ec4a4c1a9841c0880d`
(tree `1d190aaaf2e913e652cccf28f121e245867916a2`). Its output does not
include the sealed history fixture or measurement-only feature. The later
consumer code was separately measured at
`1ec592b522d088a1a058758c50ec674cb068e65c` (tree
`52efe7097c545b6ac6faa6e55549e9adbeb3157e`), with unchanged producer,
product and root locks. Do not call this a newly built artifact from the
consumer or documentation commit.

## Standalone installed host

The verification procedure stages an ephemeral, private
`solace-wasm-local-fixture@0.0.0` package with exactly the package
metadata and seven served artifact files: ordinary wrapper, declaration,
artifact manifest, generated JS glue, its two generated declaration
files, and WASM module. It exposes only a root ESM import and type
declaration through its local package export map. It includes no
dependencies, lifecycle scripts, source checkout, registry, account,
generated fixture data, or root workspace package changes.

Run the tracked test on the named clean consumer source from the
qualification record using the distinct producer checkout and actual
verified producer output (all output directories must be fresh and
outside both checkouts):

```sh
SOLACE_PACKAGED_PRODUCER_ROOT="$PRODUCER_ROOT" \
SOLACE_PACKAGED_ARTIFACT_BUILD="$ARTIFACT_BUILD" \
SOLACE_PACKAGED_BUN="$BUN" \
SOLACE_BROWSER_EXECUTABLE="$BROWSER" \
SOLACE_BROWSER_RECEIPT_DIR="$ACTUAL_RECEIPT" \
"$BUN" test --no-install tests/browser/wasm/packaged-consumer.test.ts
```

The pinned Bun 1.5.0 pack step uses only `--destination` and
`--ignore-scripts`. The test checks exactly eight archive members and
their bytes, creates a local file-only dependency in an external
consumer, and repeats installation into a second fresh external
consumer with its exact frozen lock and isolated cache. The observed
Bun-installed `.bun-tag` is separately verified against the exact
tarball SHA-512 integrity string; it is not a tar member or a served
artifact role. A missing, changed or additional file is not accepted.

In that installed consumer the bare package root actually resolves and
imports the installed module, an unexported existing generated-file
subpath is refused, and the standalone TypeScript declaration is
checked against that installed root. A deliberate incompatible
assignment is refused with TS2322 (no product edit).

The actual browser imports the package root through a local import map
whose path is backed by that independently verified installed module.
Only the installed package's declared assets are served; use the exact
same-origin explicit trailing-slash artifact base URL and a separately
approved expected record. For static hosting use JavaScript MIME
`text/javascript`, WASM MIME `application/wasm`, and JSON MIME
`application/json`; the real local HTTP observations bind these
routes and actual served bytes. The loader checks expected identity and
bytes, not an implicit remote or unapproved manifest. This is not a
claim that every wrong MIME is rejected by every loader (the bridge
loads verified WASM bytes, not a streaming MIME contract).

The [original synthetic installed-target admission](../../tests/fixtures/wasm/packaged-consumer-v1/fixture-v1.json)
pins the rich 1,000 fixture and independent expected document, command,
compact response, snapshot and canonical export before any actual run.
The genuine browser opens revision 0, accepts its one known edit at
revision 1, observes the exact 205-byte compact response and mapped
caret, completes and validates before/after snapshots and canonical
exports, explicitly acknowledges the complete snapshot, and closes
with no live session.

Two separate disposable copies of the installed package remove or alter
one byte of the actual WASM role respectively. The original approval,
manifest and unrelated assets are unchanged. The real loader returns
`artifact-missing` and `artifact-mismatch` before exposing a binding.
Neither is a second edit or an inferred native session count. Request
inventory proves one initializer, no remote fallback or retry. The
positive install, archive, lock and source are unchanged after both
contrasts. The run uses a sandboxed local Chromium and fresh browser
contexts; no cache hit, latency, general platform or bundler claim.

The qualification record retains actual receipt bytes, exact identities,
the two earlier pre-runtime **Not run** prerequisites (mutually
exclusive pack options and initial installer metadata refusal), and
fresh scoped checks. A new source, manifest, asset, target or procedure
requires reviewed evidence rather than reusing a prior Pass as a new
run. No registry publication is authorized by this fixture.
