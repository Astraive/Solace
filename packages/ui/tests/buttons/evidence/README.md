# UI-005 — named native actions

[UI-005](https://github.com/Astraive/Solace/issues/214) provides deliberately
small Solace-owned web primitives, not editor routing. Import
`solace-ui/buttons` and opt into `solace-ui/buttons.css` within the
existing `solace-ui/theme` scope and its stylesheet. The token/data entry
does not import React, a component, CSS, the icon catalog, or the document
engine. No package is published by this work.

```tsx
import { Button, IconButton } from "solace-ui/buttons";
import "solace-ui/theme.css";
import "solace-ui/buttons.css";

<Button label="Save draft" variant="solid" pendingLabel="Saving draft"
  onAction={() => saveDraft()} />
<IconButton name="Insert block" icon={hostProvidedDecorativeIcon}
  onAction={() => openPicker()} />
```

Here the action functions and decorative icon are supplied by the consuming
host. They are not Solace editor or agent commands. The icon slot is hidden
from the accessible tree and inert; do not put interactive children in it.
A visible label or nonblank explicit icon name is mandatory; malformed names,
missing decorative slots and blank pending labels refuse. The typed API does
not expose underlying SDK controllers, polymorphic rendering, submit type,
raw click handlers or the vendor event object.

## Exact web adapter and fallback boundary

Both wrappers render the version-matched native `Button` from
`@ui-sdk/react/button`, with exact `@ui-sdk/core` and
`@ui-sdk/react` **0.1.0-beta.26**. Read the installed
`docs/components/button.md` and `dist/button.d.ts` pins in
[dependency verification](dependency-verification-v1.json). The package
metadata and independent official tarball integrity/installed-byte
comparison include all 848 core and 252 React regular files, repeated
in a separate frozen install with scripts ignored. React 19.3.1 and its
approved peers remain unchanged. Only those two SDK records were added to
the single lock.

A normal action is a real `button type="button"` with native browser
Enter/Space activation. Return the actual Promise from an async action:
the SDK maintains pending, availability and focus, and the wrapper displays
an explicit waiting text cue without hiding the original action label.
The actual selected browser exposed one polite live status "Saving draft"
during each tested slow action; the installed SDK documentation specifies that quick actions stay silent;
Solace adds no second internal pending announcement. Externally controlled `busy` uses the SDK's focusable
disabled behavior, explicit aria-busy, guard and a separate stable native
status element for the host's own busy state. The latter region is source-reviewed;
actual externally busy ARIA, visible cue, focus and activation guards were
observed, not a separate announcement or physical speech. Native disabled takes
precedence and leaves the tab sequence. The application callback receives
no click while disabled/busy; real trusted browser events may still occur.
The action name stays stable. Host-side command authorization, error
messages and confirmation remain host-owned.

The ordinary native-button semantics are used without any agent provider,
agent bridge, WebMCP tool, catalog import or model action. Agent actions are
not exposed or qualified in this Solace wrapper. No untested SDK agent or
render behavior is inferred. Browser accessibility-tree/ARIA and actual
live-region DOM state were observed, **not physical screen-reader speech**.
Desktop WebView, native devices, public package distribution and editor
transactions are Not run/not in scope.

The monochrome styles keep text/outline contrast and a visible separate
focus ring; the destructive variant keeps a meaningful host label and an
explicit non-hue alert cue. In forced colors the browser's system colors
are respected rather than globally overridden. The standalone token
control actually built from exactly the three token consumer/data/entry
modules, not this web entry or either SDK dependency.

## Actual evidence

The clean measured source `ed5dbb59a0221c56b06140a9c0a41a364bc8021b`
(tree `26a9f6da787bebc5bff92ffc08f83bfae9dec8ff`) passed the local,
sandboxed pinned Chromium fixture. Each theme delivered the independently
specified nine actions in order (rename 3, icon 2, Save 2, Refresh 1,
destructive 1), zero unavailable actions, zero form submissions, 47 trusted
input-event rows, and exact Tab order with native disabled skipped.
Repeated pending and externally busy Enter/Space/pointer attempts delivered
no extra callback; releasing the gate admitted the next action. Actual
initial text contrast was at least 7.167, actual normal focus-outline
contrast at least 17.32, with real forced-colors system Highlight and
non-hue cues. The six native screenshots and semantic receipt are retained,
not editor screenshots or proof of all host environments.

Retain the actual scoped test and strict logs, exact original fixtures,
source/lock/tool and compiler graph identities in
[qualification](qualification-v1.json). The real expected-failure type
check refused missing icon names/slots and raw render/type/onClick escapes.
Previous initial missing export, fixture test correction and ES-only
barrel compile failure are retained as separate exact private log pins,
not reclassified as passes.

From a clean source checkout at the measured revision, use the pinned Bun
and browser executables. The actual frozen install ignores all lifecycle
scripts; the separate local fixture server accepts only its four declared
resources. Commands (the receipt directory must be fresh and outside the
checkout):

```sh
bun install --frozen-lockfile --ignore-scripts --prefer-offline
(cd packages/ui && bun run test)
bun run check
bun run test:bootstrap
bun run check:hooks

# Expected non-zero: actual compiler errors for five invalid props.
(cd packages/ui && bun check --no-script -p tests/buttons/tsconfig.negative.json)

python3 packages/ui/tests/buttons/run-buttons-browser.py \
  --bun-executable "$PINNED_BUN" \
  --browser-executable "$PINNED_CHROMIUM" \
  --receipt-dir "$FRESH_EXTERNAL_RECEIPT_DIR"
```

An additional current-main normal-merge-tree projection on accepted
`90fff0a` (#171) preserved all 19 incoming SDK paths and every measured UI
path. Fresh frozen install, actual new root checker, bootstrap and UI suite
passed (see separate qualification pins). This is static/local regression
proof for that exact projection, not a reattribution of the browser run.

Missing browser and optimized-Python controls genuinely refused before
launch (Not run); neither supplies runtime evidence.
