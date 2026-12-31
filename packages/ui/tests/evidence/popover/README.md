# UI-008 anchored popovers

The private UI source package exposes the named nonmodal wrapper and opt-in styles:

```tsx
import { Popover, type PopoverProps } from "solace-ui/popover";
import "solace-ui/theme.css";
import "solace-ui/popover.css";
```

Supply a meaningful native trigger label, panel title and optional description and a named close control. The host owns children. The wrapper does not execute editor or agent actions, expose a raw SDK controller, permit modal mode, or infer selection. The exact pinned beta.26 anchored positioning and nonmodal focus use a concrete Solace-owned portal in the nearest admitted light/dark scope. An alternate connected host must belong to that same scope and not be hidden/inert/aria-hidden. Invalid intervening scope, foreign scope, removed/disabled trigger, owner or portal invalidation close/refuse without fallback. Escape or explicit close restores only the same still-live owned trigger if applicable; subsequent native outside or Tab interaction keeps its actual destination. No document-wide theme or reset.

## Exact evidence and scope

The current joined original local sandbox Chromium case set has 22 actual cases: four corners at two viewports with real scroll and last-control focus/hit; ordinary close and ownership contrasts, both malformed nearest-scope refusals, dark and nested opposite-theme local host, and forced colors/reduced motion. Actual named private source imports and two CSS resolver byte identities are verified separately, not package distribution/registry evidence. Closed SSR/strict source/registration checks and actual root/bootstrap/hook/graph controls are distinct.

Historical original whole20 Pass, malformed nearest-host Fail and subsequent focused two-case Green remain separate exact isolated measurements. Original provenance and independent expectation bank are unchanged. The stale historical admission attempt on the registered checkout and three tool refusals are actual **Not run**, not browser success.

The subsequent accepted #187 SDK-only main and measured UI topic have a separate actual root-check/bootstrap observation on an isolated projected index tree. This is neither a browser rerun nor the final hosted metadata commit. Root lock, external dependencies and prior UI exports are unchanged.

## Reproduce

Use exact admitted source and reviewed installed dependencies, pinned Bun 1.5.0, Chromium 156.0.8078.159, Python Playwright 1.62.0, authorized frozen local cache, a fresh external receipt directory, and sandbox enabled. The runner refuses stale/mismatching source, registration/admission, wrong tools and optimized Python.

```sh
"$BUN_EXECUTABLE" install --frozen-lockfile --offline --ignore-scripts
cd packages/ui
"$BUN_EXECUTABLE" run test
"$PYTHON_WITH_PLAYWRIGHT" -B tests/popover/run-popover-browser.py   --bun-executable "$BUN_EXECUTABLE" --browser-executable "$BROWSER_EXECUTABLE"   --receipt-dir "$RECEIPT_DIR"
```

No general product/editor, device/desktop, physical assistive speech, performance, arbitrary host/security or packed/public registry qualification.
