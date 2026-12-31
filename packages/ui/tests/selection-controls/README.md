# UI-007 controlled selection primitives

The private Solace web package exposes named standalone wrappers through
`solace-ui/selection-controls`. Import `solace-ui/selection-controls.css`
alongside the existing opt-in theme stylesheet if you want the stock appearance.
There is no global reset, vendor stylesheet, toolbar/group ownership or document
command integration.

```tsx
import { Checkbox, ToggleButton, type SelectionState } from "solace-ui/selection-controls";
import "solace-ui/theme.css";
import "solace-ui/selection-controls.css";

// In a component under the existing ThemeProvider:
<ToggleButton label="Bold" state={boldState} onChange={proposal => setBoldState(proposal)} />
<Checkbox label="Show notes" state={notesState} onChange={proposal => setNotesState(proposal)} />
```

`SelectionState` is `false | true | "mixed"`; a user proposes only a boolean
next state. The host owns adoption. Mixed maps to the installed Toggle's mixed
pressed state or Checkbox's indeterminate checked state, and activation proposes
true. Explicit visible **Off**, **On** and **Mixed** text remains meaningful
without color. It is hidden as a separate accessible label because the native
control exposes the corresponding `aria-pressed` or `aria-checked` state.
The visible control label remains stable. Disabled native controls retain their
state but cannot propose changes. Checkbox Space changes state; Enter is not a
checkbox toggle (the SDK documents its form behavior, not exercised here).

The version-pinned `@ui-sdk/react` and `@ui-sdk/core` 0.1.0-beta.26 Toggle and
Checkbox documentation/declarations are checked by the runner against installed
bytes. Only the standalone controlled SDK primitives are used. No raw SDK
controller, group, agent bridge or document authority is exposed. The isolated
original fixture uses a local test-only SDK agent to admit exactly two literal
eligible proposals and refuse three other requests. No external agent or
application integration is qualified.

## Scoped visual brief and proof

The 13-role monochrome contract applies only to Solace controls: stable labels,
plain state text with a distinct enclosing marker, selected luminance as a
secondary cue, and visible focus in ordinary and forced colors. No motion is
necessary. Authored and unrelated colors stay unchanged in normal rendering;
the browser may adapt its paint under forced colors. The fixture, labels, state
and input sequence are original synthetic data. The literal expected input bank
is separate from actual observations. The receipt includes real native browser
role/name/state snapshots, trusted pointer/key events, exact host proposal
ledger, disabled and held-state refusal, equalized-paint cue and forced-color
checks, and actual screenshots. It does not measure physical screen-reader
speech, native/desktop devices, formatting commands, general accessibility or
package distribution. The neutralized paint CSS is test-only, never shipped.

## Reproduce

Use the pinned verification Bun and browser executable, and a verified Python
interpreter with Playwright 1.62.0. Use an isolated locked install and a fresh
external output directory.

```sh
cd packages/ui
"$BUN_EXECUTABLE" run test
"$PYTHON_WITH_PLAYWRIGHT" tests/selection-controls/run-selection-browser.py \
  --bun-executable "$BUN_EXECUTABLE" --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$RECEIPT_DIR"
```

The browser verification refuses missing/mismatched tools and optimized Python
rather than reporting fake runtime success. See the evidence qualification for
the exact measured revisions and scopes.
