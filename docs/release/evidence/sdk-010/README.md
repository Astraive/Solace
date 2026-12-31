# SDK-010 — Headless built and installed ESM entry

[SDK-010](https://github.com/Astraive/Solace/issues/206) makes the existing
private, dependency-free SDK's generated declaration closure a required
build check, and qualifies its local installed root import **before** any
host binding is supplied. The SDK's public ESM export names, root-only
export map, injected binding contract, selection/extension behaviors and
root lock are unchanged. No package is published.

The existing semantic boundary checker now requires its exact build
script to run `scripts/check-built-entry.ts` after Bun emits the bundle.
The verifier requires the named ESM and type roots, the declared local
`.d.ts` roles and their transitive references; an unexpected, nonregular,
missing, external-reference or unreachable declaration refuses. This is
an intentionally narrow emitted-profile check, not an arbitrary
TypeScript parser. A separate real installed compiler checks the types.
Pinned Bun's `--dts` also emits `dist/index.aot.ts`. It must be a single
bounded regular auxiliary in build mode and is **not** exported, packed
or allowed by the installed-output inventory. The build check does not
silently remove an unexpected file.

## Actual measured source and artifact

Accepted base: normal SDK-006 merge
`44a21e498035b96b3890314065129a6f86e1e985`, tree
`2199ed98183a52e0261931a75db99b4775b6b8e3`. The measured clean source is
`f5cde5b55a1cd825d14b9139184417f8c3c186be`, tree
`f7ed5de8fdd74a3714b4ecf8f1218b0d513c124d`; the root Bun lock SHA-256 is
`2096a41173fc20fb06d95ad0f93bd9395f64083cf924c82ac18977f74adb8f57`.
The later evidence-only commit is not the measured checkout. The earlier
isolated synthetic tests were reconstructed after a managed workspace
reset, separately attributed and never used to qualify this current
installed artifact. All six reviewed isolated source files were
restacked byte-for-byte. An actual omission regression failed before
the manifest/build registration (27 pass, 1 fail), then passed with the
other focused controls (39 pass). The actual clean pack's complete SDK
suite passed 120/120 (750 expectations), strict source/test checks
(100/270 files), root check and 17/17 bootstrap tests (125 expectations).

The single actual private tarball contained eight regular roles (the
manifest, one runtime JS, six declaration files), 25,149 bytes,
SHA-256 `def711e1a89510d5253102b52bddee5c1d2ee7e9bca877afcf92caa933c6125d`.
Two separate seed/frozen external installs used only its local file
reference and matching archive SRI, without installer scripts. Both
411-byte consumer locks and every regular role matched; the separately
observed `.bun-tag` is installer metadata, not a tar or public role.
All existing recording extension, stream and selection package tests
remain in that actual [pack receipt](packed-receipt.json).

## Actual import-before-factory and output closure

The [headless receipt](headless-receipt.json) verifies the exact current
source/tree, tool binaries, procedure pins, pack logs, archive SHA/SRI,
seed and frozen regular files, and their local locks. It copies just
the already verified frozen install into a disposable separate consumer;
there is **no second install or build**. Each test is a fresh process of
Node v24.24.0 or Bun 1.5.0 revision `9749a871a`. The local resolver
actually imports `node_modules/solace-sdk/dist/index.js`. No binding
factory is supplied or invoked by this procedure.

Calibration separately reads all 15 installed named traps (global DOM,
network, worker, WebAssembly, storage and two process native/builtin
access paths) and verifies restoration without importing the SDK or
calling the underlying capabilities. Each actual package import sees
all 15 traps installed, zero observed accesses, and intact/restored
property descriptors. A swallowed attempted access still fails the
probe. These are selected named access observations in a DOM-free host,
not an OS networking or native-loading monitor, a security sandbox or
proof about arbitrary APIs. The SDK source/import boundary is checked
separately. Both runtimes observe the exact 16 public runtime exports
from the source entry and refuse resolve **and** import of all three
private subpaths; even physically present `dist/index.js` and
`dist/index.d.ts` cannot be imported as package subpaths. Node reports
`ERR_PACKAGE_PATH_NOT_EXPORTED`; Bun reports `ERR_MODULE_NOT_FOUND`.
The separately generated ESNext/no-DOM strict consumer imports all 71
public named types and the 16 values from the installed root (101
compiler files, no errors).

The actual build and installed closures agree on six declaration roles
and 13 local edges; only the build observation reports its auxiliary
AOT file. The direct **missing declaration** contrast deletes the real
`dist/extensions.d.ts` from a second disposable copy of the installed
package. Without a rebuild, the output checker exits 1 with exactly
`built-entry:missing-declaration:dist/extensions.d.ts`; the installed
strict compiler independently exits 1 with `TS2307` for `./extensions.js`.
The missing file remains absent, all other roles remain byte-identical,
and the original archive, both seed/frozen installs, the intact
consumer and the measured source remain unchanged. The exact current
[headless step observations](headless-observations-v1.json) preserve raw
merged stdout/stderr UTF-8 and hashes, including the two negative steps.
[Qualification](qualification-v1.json) separately records the actual
measured source, source pins, prior synthetic controls, current receipts
and evidence-file identities.

## Reproduce the selected scope

From a fresh clean checkout of the **exact measured revision**, set `BUN`
and `NODE` to the verified pinned binaries, `CACHE` to the verified
contained Bun cache, and `PACK_RECEIPT_DIR` / `HEADLESS_RECEIPT_DIR` to
separate fresh absent directories outside the checkout. The second
command consumes the first command's already verified pack/install; it
does not perform another build or install.

```sh
python3 -B packages/sdk/test/headless-entry/test_runner.py
python3 -B packages/sdk/test/verify-packed.py \
  --bun "$BUN" --node "$NODE" --bun-cache "$CACHE" \
  --receipt-dir "$PACK_RECEIPT_DIR"
python3 -B packages/sdk/test/headless-entry/run_headless_entry.py \
  --bun "$BUN" --node "$NODE" \
  --pack-receipt-dir "$PACK_RECEIPT_DIR" \
  --receipt-dir "$HEADLESS_RECEIPT_DIR"
```

This proves a scoped private Node/Bun ESM package boundary with no
supplied engine factory. Real engine behavior, native/desktop/browser
runtime, CJS and other bundlers, registry publication, OS security and
network isolation, dependency claims beyond the exact locked/installed
profile, and performance are **not** qualified by this evidence.
