# UI-004 isolated media preference qualification

This scoped source-only web provider retains the accepted UI-001 token data,
UI-002 stylesheet and UI-003 native-compatible data entry. The exact official
registry pins are in the [dependency review](../dependency-pins-v1.json).
React 19.3.1 is a pinned peer and development dependency; ReactDOM 19.3.1
and the matching @types packages are development-host dependencies, not
imports of the provider. The six recorded dependencies (including transitive
scheduler and csstype) have exact official registry integrity and MIT license
metadata. The field `installLifecycleScripts` records only preinstall,
install and postinstall. Other author scripts may exist (csstype actually
has eleven installed manifest script keys); we make no no-scripts claim.
The actual Bun invocation used `--ignore-scripts`; the trusted dependency
allowlist is still empty. No Vercel UI SDK, separate lock, product binding
or changed root workspace manifest was introduced.

## Actual bounded verification

Measured local source `e3ffb4810497fa2bb064c549a362bcba85469555`, tree
`401b69a56cc1a8c4aeee8077dac64ea2e6590b8d`, on the accepted UI-003 source,
not this later evidence-only commit. The browser receipt binds all 20
procedure/source/lock pins, installed six package manifests and the actual
Bun/Chromium identities. The consumer bundle is an actual production-mode
React/ReactDOM test-host build (213,657 bytes); only its digest and actual
compiler metadata are retained. The single built JS was not published or
vendored. Actual SSR output (2,557 bytes), emitted by a separate DOM-free
Bun process with ReactDOM server rendering, is served as-is before the
browser loads the local client module. All three screenshots are actual
900 × 600 CSS-pixel DPR1 Chromium output from the same execution.

The 11 actual observation stages cover opposite independent explicit
roots, an explicit nested light boundary, initial deterministic system
light SSR markup under dark browser media, first actual hydration with
same live DOM nodes and zero recoverable hydration errors, transitions
only on the system root, explicit override/return to system and root
disposal. The actual theme probe observes existing native event method
calls, preserving call arguments/returns, and restores the original
descriptors. Two adds and two matching removes produce a final active
count of zero. There is no global HTML/body theme attribute. The outside
root receives no theme variables. Actual 13-role values and computed UI
foreground/background are checked against an independently literal UI-001
oracle. Original inline authored text/color/background and the exact two
actual image RGBA samples remain unchanged across every surviving root.
The authored swatch is an original synthetic color-preservation contrast,
not an accessible UI color pair. No real user data is used.

Actual final source: frozen install Pass (scope exact local copied cache,
not new registry-package qualification), UI strict data and separate web
checks 13/13 tests (151 expectations, includes prior native entry 2/2),
root check, bootstrap 17/17, hooks 19/19, repository and declared graph
Pass. The graph has no internal dependency violations and unchanged three
Cargo edges; external admission was separately reviewed. No console,
page or recoverable hydration error and only local loopback requests.
Independent Foundation reviewed all 47 extant scope observations/611
values, actual SSR/bundle/metadata and three actual rendered PNGs.
Independent Integration verified official dependency metadata, installed
manifest pins and exact additive root lock. The observed colors and
listener lifecycle qualify only this synthetic fixture.

Two earlier genuine attempts are retained, not overwritten:
the first server render succeeded but the Bun metafile CLI form failed
before browser launch (Not run, exit 4); the next actual browser ran all
11 checks but the no-console gate failed on 47 warnings (Fail, exit 2).
Their earlier exact measured source identities differ. A separate actual
sandbox Chromium image-only calibration (no React/provider runtime)
observed the browser's two-read Canvas2D advisory and identical two RGBA
values with a single row read and zero warnings. The earlier warning
texts were not retained, so the matching count and separate calibration
are evidence of the harness correction, not a claim about earlier exact
warning text. The final runner uses one actual image pixel row read;
it does not filter or suppress warnings. The unchanged product provider
was retested in the final actual source. Genuine missing browser and
optimized Python checks each refuse before execution, exit 4 Not run.

The exact root lock adds only the UI peer and dev records and six new
registry rows, preserving every old lock record and trustedDependencies.
No generalized browser, SSR framework, accessibility, performance,
desktop WebView, native device, or package publication qualification.

## Reproduce

Select the reviewed clean source-bearing commit with the measured tree;
later evidence-only commits do not reattribute these runs. Use the exact
pinned Bun, verified browser and Python interpreter with Playwright 1.62.0,
an external fresh receipt directory and verified populated cache. The
source runner refuses a dirty checkout or missing tools.

```sh
bun install --frozen-lockfile --ignore-scripts --offline
bun run --cwd packages/ui test
bun run check
bun run test:bootstrap
bun run check:hooks
python3 scripts/check-workspace-boundaries.py
python3 scripts/check-repository.py
"$PYTHON_WITH_PLAYWRIGHT" -B packages/ui/tests/theme-provider/run-theme-provider.py \
  --bun-executable "$BUN_EXECUTABLE" \
  --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_EXTERNAL_RECEIPT_DIR"
```

See [qualification-v1.json](qualification-v1.json) for exact measured
receipts, final evidence identities, prior distinct failures, and boundaries.
