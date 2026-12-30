# SDK-002 — Private headless package bootstrap

[SDK-002](https://github.com/Astraive/Solace/issues/168) registers
`solace-sdk@0.0.0` as a private Bun workspace package. The only exported
runtime value is the accepted semantic identity `SDK_SESSION_CONTRACT`
(`sdk-session-v1`); its associated literal type is `SdkSessionContract`.
There is no session, binding selection, portable editing, renderer, UI,
server, persistence or engine operation here. SDK-003 owns the first
actual session lifecycle.

The [package manifest](../../../../packages/sdk/package.json) exposes
the built ESM and declaration. Its [boundary checker](../../../../packages/sdk/scripts/check-headless.ts)
uses Bun's source import scan and the deliberately closed, one-entry
bootstrap grammar, including type-only syntax that runtime import scans
can omit. The manifest and library compiler options are closed to
dependencies and aliases. Tooling/tests are separate. Existing root
Bun check invokes the SDK checker directly when the SDK is present;
build and prepack also refuse the same forbidden source. This narrow
bootstrap fence is not a general TypeScript dependency analyzer.
Future additions need a reviewed change to that fence and its controls.

## Actual local qualification

The measured clean source is `eb1d6616451e3b2c2d84c8f4f3e09968c1bfb375`,
tree `9dd3f68e421c9136bd92cd81b69630ff553cfeba`. Use the pinned
Bun 1.5.0 revision and a clean checkout. Select explicit local tools and
the previously verified local Bun cache:

```sh
python3 packages/sdk/test/verify-packed.py \
  --bun <exact-pinned-bun> --node <actual-node> \
  --bun-cache <verified-existing-bun-cache> \
  --receipt-dir <fresh-absent-directory-outside-checkout>
```

The actual [packed consumer receipt](packed-consumer-receipt.json) and
[declared workspace graph](declared-graph.json) report:

- Root frozen install and checks: Pass; one root lock, only two additive
  SDK registration entries (six lines); previous lock registry pins
  unchanged. Actual manifest graph has five present members, three
  existing Cargo edges, no SDK dependency edge and no violations.
- Scoped Bun boundary tests 15/15 and root bootstrap 17/17; root hook
  checks 19/19, existing test-kit strict type check Pass.
- Actual local ESM tarball: 558 bytes; exactly three regular members
  (`package.json`, 98-byte `dist/index.js`, 123-byte
  `dist/index.d.ts`). Bun declaration build also emits an AOT source
  file and a warning for the unshipped AOT mode; no AOT file, source,
  UI asset, native binary or WASM is in the tarball.
- Separate temporary consumer with a local-only Bun tarball install,
  no source aliases or workspace links: both actual Node 24.24.0 and
  Bun 1.5.0 are DOM-free and resolve the same built JS through
  `node_modules/solace-sdk`. Installed package bytes match the three
  members. Bun's installer-generated `.bun-tag` is separate metadata,
  not a packed member. Consumer's disposable lock is outside the
  repository.
- Strict installed declaration type check Pass, actual wrong literal
  type refusal TS2322; deliberately introduced React import reached
  real prepack/build checker and refused with `headless:source-import`,
  before any tarball or dist output. No React package was installed.

The [qualification record](qualification-v1.json) pins the actual
receipt, graph, retained local log observations and test-first failure
controls, including the original installer metadata inventory refusal.
Logs containing local machine paths are not published. Final
documentation/evidence commits do not change the evaluated source,
lock, package or checker. Browser-target compilation is not a browser
runtime qualification. No public registry package, production release,
SDK session behavior, or broader platform support is claimed.
