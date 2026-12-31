# UI-010 grouped toolbar

Use the private named source entry and explicit opt-in styles:

```tsx
import { Toolbar, type ToolbarProps } from "solace-ui/toolbar";
import "solace-ui/theme.css";
import "solace-ui/toolbar.css";
```

A named toolbar contains stable, distinct named groups and stable tool IDs. Roving mode uses the exact pinned beta.26 toolbar/group/button/separator primitives with orientation, LTR/RTL, Home/End and optional wrap; ordinary tab mode instead exposes named native groups and eligible native buttons. Disabled tools are native-disabled and not focusable. A controlled selection tool retains false/true/mixed until the host chooses to adopt a proposal; its explicit Off/On/Mixed cue is presentation, not engine state. No raw controller, editor or agent authority is supplied.

Focus recovery is conditional on an actually focused owned tool becoming removed or disabled: prefer a surviving next tool, then previous, then a declared valid same-document fallback if none remain. Stable keyed controls keep the same live DOM node; outside focus is not stolen. Empty/all-disabled have no tool tab stop. The composition contrast uses scripted composing/229/default-prevented events distinct from ordinary trusted keyboard input, not an actual IME qualification.

## Exact evidence and scope

The current joined original local sandbox Chromium execution observes all 79 rows over eight independent trace families. It verifies actual named imports, two resolved/served exact stylesheet bytes, trusted traversal and enabled/disabled controls, four controlled proposals, dynamic focus recovery and native tab mode, with no engine supplied. The corrected forced-color states retain readable label and explicit cue raster ink in both Off/Mixed and On/Mixed observations while preserving system ButtonFace/ButtonText, solid 2px focus, and zero reduced-motion animation/transition. The finite screenshot crop predicate checks actual system-color text and face pixels, not OCR or all visual conditions.

Historical isolated whole79 semantic Pass is a visual qualification **HOLD**: selected text disappeared on native forced-color backplates. A separate actual focused RED reproduced absent text ink; the corrected focused GREEN retained visible labels and cues. The current fresh whole79 with corrected visible raster is distinct, not a reattribution of those prior results. Original expectation/provenance remain immutable; the joined admission binds current accepted upstream, three precise registration transforms and exact test procedure. Four prelaunch finite controls are actual **Not run**, not browser success. Static SSR/type, root/bootstrap/hook, frozen and graph observations are separate from browser evidence.

## Reproduce

Use the exact admitted measured source, pinned Bun 1.5.0, Chromium 156.0.8078.159, Python Playwright 1.62.0 and Pillow 13.0.0, authorized copied local cache and a fresh external receipt directory with actual sandbox enabled.

```sh
"$BUN_EXECUTABLE" install --frozen-lockfile --offline --ignore-scripts
cd packages/ui
"$BUN_EXECUTABLE" run test
"$PYTHON_WITH_PLAYWRIGHT" -B tests/toolbar-focus/run-toolbar-browser.py   --bun-executable "$BUN_EXECUTABLE" --browser-executable "$BROWSER_EXECUTABLE"   --receipt-dir "$RECEIPT_DIR"
```

`--forced-only` is a focused correction control, not full-bank qualification. No packed/public registry or external bundler support, actual editor/engine/agent actions, physical AT, deployment, performance or broad security/device claim.
