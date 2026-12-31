# UI-011 controlled modal confirmation

The private web package offers `Dialog`, `DialogProps` and `DialogRequest`
from the named `solace-ui/dialog` entrypoint. Styles are opt-in:

```tsx
import { Dialog, type DialogRequest } from "solace-ui/dialog";
import "solace-ui/theme.css";
import "solace-ui/dialog.css";
```

The host supplies a controlled `open` boolean, a meaningful title and
description, distinct cancel/confirm labels, an optional invocation (`triggerLabel`
may be null), intent (`neutral` or `destructive`), and a `cancellable` policy.
`onRequest` proposes one local UI choice; the host owns adoption and any actual
operation. No workspace deletion, account action, editor operation, generic SDK
controller or external agent action is exposed. Destructive intent has explicit
text and a separate decorative warning cue, not hue alone.

Use the host's existing scope/theme; the Solace-owned portal mounts inside it.
The exact pinned `@ui-sdk/core` and `@ui-sdk/react` 0.1.0-beta.26 Dialog and
AlertDialog composition owns native dialog roles, labels, backdrop, modal
keyboard containment and nested stack behavior. Initial focus chooses the named
cancel action. Escape may propose cancel only for a cancellable dialog; explicit
cancel is always offered. Outside clicks, unknown imperative changes and an
untrusted scripted confirmation are not converted into a host choice. A real
human interaction with the named confirm action proposes confirm; this is a UI
interaction rule, not an authorization boundary against hostile host code.

The host must keep a usable, connected declared `fallbackFocus` destination
available when its original invoker is removed or becomes unavailable. The
wrapper chooses the usable live invoker first, then that fallback; connected
CSS-hidden or hidden-ancestor invokers are declined. This is intentionally
scoped to an ordinary valid host fallback and does not claim behavior when both
destinations are unavailable, or replace the underlying SDK's default focus
resolution outside that admitted scope. Temporary SDK-owned modal inert is
not a generic refusal of a valid closing target. Parent-close is a distinct
nonconfirmation dismissal for a nested modal.

## Original local proof

The original synthetic fixture declares literal action, focus and semantic
expectations separately from actual observations. The browser runner checks
exact current Git/procedure/fixture/lock and installed version-matched SDK
docs/types. The intended scoped cases include:

- Tab and Shift+Tab cycle within neutral and nested alert dialogs; nested
  backdrop and Escape policy, cancel-first focus, and restoration to the
  exact live invocation. The noncancellable-policy contrast keeps explicit
  cancel but does not convert Escape/backdrop/background presses into choices.
- Actual named pointer and keyboard choices; a scripted untrusted click and
  locally refused SDK agent request have no confirmation authority. Host
  parent-close with a nested child must not create an implicit confirmation.
- Removed invoker and connected CSS-hidden invoker with actual nonzero rects,
  valid connected declared fallback, and exact restoration evidence.
- Native role/name/description, actual focus and trusted event trace, local
  scoped theme and unchanged authored content in normal mode, ordinary paint
  contrast and forced-color/reduced-motion visual cues.

The older isolated browser evidence remains attributed to its actual prior
source; additional later actor, screenshot, parent-close, keyboard, and
CSS-hidden contrasts are not credited to that prior run. The qualification
receipt records actual current source and outcome. This original closed local
host is not a product/device, general accessibility, physical assistive
speech, or external agent qualification. Do not claim a runtime from the
SSR and source checks alone.

## Reproduce

Use a fresh isolated checkout, exact pinned Bun and a verified Chromium binary
and Python interpreter with Playwright 1.62.0. Install the exact frozen local
cache (no scripts), do not disable the sandbox, and use a new external receipt
directory. From the repository root:

```sh
"$BUN_EXECUTABLE" install --frozen-lockfile --offline --ignore-scripts
cd packages/ui
"$BUN_EXECUTABLE" run test
"$PYTHON_WITH_PLAYWRIGHT" -B tests/dialog-focus/run-dialog-browser.py \
  --bun-executable "$BUN_EXECUTABLE" --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$RECEIPT_DIR"
```

Missing/mismatched tools or optimized Python are explicit Not run controls, not
simulated product/browser success.
