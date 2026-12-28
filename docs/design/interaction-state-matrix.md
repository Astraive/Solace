# UI-001: Accessible interaction state matrix

**Status: design specification and isolated dependency probe.** No
production Solace component is implemented. Review against
[UI-001](https://github.com/Astraive/Solace/issues/55),
[semantic tokens](monochrome-token-contract.md), and
[the design system](../standards/design-system.md).

## Interaction obligations

Apply ordinary labels and visual cues in both themes. A foreground and
background swap is never sufficient by itself. Present the appropriate
role, name, value, state, and description through accessibility
semantics; use native controls/semantics unless composition requires
custom ones. Avoid redundant announcements (for example a checkmark
hidden from assistive technology when the button already reports pressed).

| State | Non-color cue and visual treatment | Web semantics / behavior | Native equivalent and fallback |
| --- | --- | --- | --- |
| Rest | Persistent button shape/boundary where needed, readable action label or meaningful named glyph | Native button, link or input as appropriate; visible label and accessible name | Platform control with accessible name/role |
| Hover | Optional fill, plus underline or visible outline/shape affordance when hover conveys information; no operation available only on hover | Same action on keyboard and pointer; focusable target exposes equivalent supplemental information | No hover requirement on touch; mouse/stylus and focus expose equivalent affordances where present |
| Pressed (transient) | Depressed outline/inset geometry or momentary structural change; label persists, fill may change | Native activation on appropriate pointer/keyboard sequence; cancellation before activation clears state; do not falsely set a momentary button's `aria-pressed` | Native pressed interaction and cancellation; no persistent checked flag for momentary action |
| Selected / toggled (persistent) | Checkmark, underline, distinct indicator shape, or explicit chosen text; selection fill supplements it | Use `aria-pressed` for toggle buttons, `aria-selected` for supported selectable roles, `aria-checked` or native checked state where appropriate; mixed uses a distinct dash/label and corresponding mixed state | Native selected/checked accessibility state, shape marker or explicit label |
| Keyboard focus | Visible outline separate from control boundary/inset; keep focus ring when selected or invalid, not just a new shade | Tab and documented arrow navigation; appropriate visible focus, restored after dismissing transient UI and not obscured by sticky chrome; no arbitrary positive tab order | Native focus indication and expected keyboard/accessibility navigation; preserve focus through state updates |
| Disabled | Inactive appearance plus understandable unavailable reason when needed (e.g. text or lock glyph); no state change | Native `disabled` where supported; otherwise deliberate `aria-disabled`, guarded activation and documented focus policy; never execute through a pointer, shortcut or agent path | Native disabled state; reason discoverable without activating; accessibility and keyboard actions cannot mutate |
| Read-only | Visible read-only text or lock indicator and readable content; no dimming as sole distinction | Native `readonly` or supported `aria-readonly`; keep appropriate focus, selection and copy; reject changes through all paths | Native read-only/selectable presentation, readable at normal contrast; block edits but retain appropriate selection |
| Error | Explicit message explaining affected control and recovery, with meaningful error glyph or distinct outline | Relevant invalid input sets `aria-invalid` and references persistent error description; focus first invalid control when appropriate; urgent alert only if interruption is necessary | Expose invalid state where supported and announce meaningful error text through platform accessibility, retaining recovery action |
| Success | Explicit confirmation such as "Saved" and related check glyph | Persistent confirmation or nonurgent status region; avoid stealing focus or asserting success before action succeeds | Accessible success text/announcement with appropriate priority; no false success indication |
| Destructive | Specific verb and object (e.g. "Delete page"), distinct warning or trash glyph, scope/consequence text where necessary | Named action; confirmation and recovery policy depends on actual operation. Dialog announces title/consequence, keyboard can cancel, and focus returns appropriately | Native labeled destructive action and appropriate confirmation/cancel/recovery; do not use hue as the only warning |
| System forced colors | OS-selected semantic colors, visible outline/border and text or shape state cue remain | Honor browser forced-colors; test focus/selection/error without background fill or shadow; use system foreground/background role pairs | Respect native increased contrast/high-contrast system choices and platform-provided affordance |

Selected/toggled and focus are independent. A focused selected item
must convey both, an error cannot erase keyboard focus, and an invalid
read-only value still keeps readable explanatory text. A disabled
control must not accept changes even if the user or an agent has a
programmatic reference to it. An accessibility state is not a substitute
for a visible non-color cue, and a visual cue is not a substitute for
the programmatic state.

### Contrasting case (negative design audit)

A panel shows two otherwise identical buttons labeled "View" with
unselected background `#ffffff` and selected background `#d4d4d4`.
It has no check, structural indicator, different text, or accessible
selected/pressed state. **Reject** it even if the labels contrast with
either swatch and a screenshot shows the luminance difference. The
state is conveyed only by color, and assistive technology cannot
determine it. Fix by using a stable accessible action name, a visible
check or selection bar and `aria-pressed` for a toggle (or the
proper selection-role equivalent). Verify focus independently of the
selected state; retain the cue in forced colors.

## Web wrapper behavior and dependency boundary

The intended web composition is Vercel UI SDK behavior via
`@ui-sdk/core` and React parts via `@ui-sdk/react`, behind
Solace-owned wrappers and styles. Do not use a default SDK theme as the
Solace design system; map wrapper states to the semantic tokens and
visible cues above. Qualify exact versions separately for each behavior
before adopting it; keep beta API names, slot/data attributes,
controllers and event detail types private to the wrapper. Do not
re-export the UI SDK from the public headless editing contract. Native
mobile/editor surfaces use the platform-native fallback from the
matrix; native adapters never import these DOM primitives.

Select the simplest correct behavior:

- Plain native HTML controls remain preferable when keyboard, role and
  state needs are already met without extra behavior.
- When an action stays toggled, compose the UI SDK `Toggle` and
  optional `ToggleIcon` inside a Solace wrapper, using controlled
  pressed state, a stable accessible name and a visible selected
  marker. The wrapper's public interface is a Solace-defined action
  and accepted state, not the third-party controller.
- For richer widgets (menus, dialogs, list selection and forms), evaluate
  the matching behavior/parts against their installed version docs;
  verify keyboard order, initial/return focus, escape and
  cancellation, accessible names/state, and actual screen-reader
  behavior. If a behavior is not qualified, use a native equivalent
  meeting the same contract or leave that behavior unsupported; do not
  hide a gap behind an untested beta primitive.

Do not apply document mutations directly in an interaction library.
A user action or any authorized agent action invokes the same
application-owned validation and command boundary. Agent integration is
opt-in: permit only an explicitly allowed action on a scoped instance;
deny document mutation, destructive actions, hidden controls and
unapproved action sources by default. The domain authorization and
confirmation checks run in the application command path, not solely on
pointer/keyboard handlers or the UI SDK's allow callback. UI SDK
actions can invoke behavior methods directly and a successful
component-state operation does not prove a document edit. The native
fallback does not require a web-agent bridge.

## Exact-version qualification probe

On 2026-12-28, the npm registry returned matching core and React latest
beta versions `0.1.0-beta.26`. In a disposable directory outside the
Solace checkout, installed both **exact** versions plus React and
React DOM `19.2.0`. React package metadata required React/React DOM
19 or newer and core `^0.1.0-beta.26`; TypeScript declarations require
`@types/react` 19.2.10 or newer. Read the installed React
`docs/llms.txt`, `docs/core.md` (framework testing),
`docs/components/toggle.md` (controlled/disabled/keyboard and
accessibility sections), and `docs/agents.md` (actions and permission
checks), not just the moving [online UI SDK documentation](https://ui-sdk.dev/docs).
Registry metadata/packaged docs and the probe qualify this candidate
only; this is **not** a root Bun dependency pin or support promise.

A synthetic, React-only test wrapper used the unstyled Toggle parts
with a stable named button, controlled pressed state, a text label and
a visible check/circle marker. The fixture had a native button before
and after the three toggles, one normal "Show details" toggle, one
focusable disabled toggle with a reason, and one otherwise enabled
toggle denied by the test agent. No documents, SDK engine, app,
network/model agent, or product package were involved.

| Probe check | Observed result (DOM simulation) |
| --- | --- |
| Tab from surrounding button into normal toggle, then disabled explanation, other toggle and out | Pass; expected active element at each step |
| Space and Enter on normal toggle | Pass; pressed value changed true then false |
| Accessible name and state | Pass; role/name lookup remained a button named "Show details"; `aria-pressed` changed; check/circle text changed |
| Disabled semantics | Pass; `aria-disabled=true`, linked description, focusable by design; Space left pressed false |
| Scoped agent action | Pass; `createAgent` snapshot contained the toggle and `setPressed`; permitted action changed controlled state and callback reported `source="agent"` |
| Forbidden agent action | Pass; other enabled toggle was denied by allow policy, disabled toggle advertised no action, both remained false after attempted action |
| Real browser, forced-colors rendering, actual screen readers, desktop WebView, native targets | Not run; no working Chromium binary in this environment and dependency download returned HTTP 403; native fallback is specified above, not certified |

The run used Node `24.24.0`, jsdom `31.3.0` and Testing Library user
event `14.6.15` with DOM `10.4.2`. jsdom exposes markup and event/focus
semantics; it does not produce a real accessibility tree or validate
a physical keyboard, screen-reader announcements, visual focus ring,
layout, or native controls. The example uses React's synchronous
state flush for an agent callback in the isolated test harness to
avoid waiting for a rerender inside React's enclosing test `act`.
That is not prescribed as a production wrapper strategy. For a
production host, rerun its actual event and commit scheduling path.

A reproduction requires the exact versions above, synthetic fixture,
and checks below; the installed SDK ships guides for testing in a
framework and browser. No third-party documentation source is vendored.

1. In a disposable test directory (not a Solace workspace), install
   those packages exactly and initialize a visual jsdom window before
   importing React DOM and the SDK. Mount native before/after buttons
   with the controlled toggle wrapper between them.
2. Render `Toggle` from `@ui-sdk/react/toggle`, giving it a stable
   `aria-label`, controlled `pressed` and `onPressedChange`. Add a
   `ToggleIcon` with check/circle content; the icon is decorative to
   accessibility APIs because pressed state is exposed. The disabled
   fixture sets `disabled`, `focusableWhenDisabled` and
   `aria-describedby` naming its unavailable reason.
3. Tab across each control using user-event and assert
   `document.activeElement`. Send Space and Enter in the active normal
   toggle and verify stable role/name, marker text and
   `aria-pressed`. Attempt Space on disabled toggle; verify no change.
4. Create an isolated agent using `createAgent` from
   `@ui-sdk/react/agent`. Its allow callback returns true only for
   component type `toggle`, label `Show details`, action
   `setPressed`. Inspect snapshot; call
   `agent.act({steps:[{ref:"Show details",action:"setPressed",args:[true]}]})`,
   assert success and applied value after the controlled callback,
   and verify the callback's agent source. Repeat with other/disabled
   toggles; require failed action and unchanged value.

This demonstrates the selected behavior's semantic contract in an
isolated version-matched probe; it does not qualify shipped components
or claim rendered conformance. The implementation gate must pin its
actual UI SDK/React/Bun versions, retain lockfile and exact host
revisions, test the wrapper with real keyboard, screen reader and
forced-color/high-contrast settings in the browser and applicable
WebView, and verify native equivalents on actual native targets.
