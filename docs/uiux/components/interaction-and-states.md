# Component and interaction design

Prefer the existing reviewed component and token system over a new visual
pattern for each screen. Solace's
[semantic roles](../../design/monochrome-token-contract.md),
[interaction state matrix](../../design/interaction-state-matrix.md)
and [icon grammar](../../design/icon-grammar.md) own exact decisions.
This guide describes how to apply them; it does not add a second
component framework or independent palette.

## Choose a component for a real state

| Need | Decision |
| --- | --- |
| Immediate simple action | A named button or link with native semantics appropriate to what it does. |
| Persistent selection, toggle or mode | Include the appropriate exposed state plus a visible non-color marker; do not use transient pressed styling to mean persistent state. |
| Input, form or settings | Stable labels, instructions and associated errors; retain recoverable input and communicate permission, required values and submitted outcome. |
| Menu or disclosure | Clear trigger, applicable expanded state, focus behavior, escape/close and return path. Use the appropriate accepted native or wrapped behavior. |
| Quick local feedback | Keep action responsive. A long-running indicator is not needed for an immediate operation; do not hide useful feedback when completion is uncertain. |
| Longer or staged operation | Show only observed steps, status, cancellation/authorization and useful recovery information. Use a stable space/loading representation only where the user needs it. |
| Destructive or authority-sensitive action | Name the action, target and effects. Follow the actual confirmation, authorization, cancellation and recovery policy. |
| Optional assistant activity | Reflect genuine engine/host/agent events with scoped authority. Display unknown, pending and held states explicitly; don't fabricate steps, progress, cost, sources or successful mutations. |

Do not wrap every component in a card, put a badge on every label, or
repeat a count/progress indication where another element already conveys
the same fact. Do not make a control appear interactive when it has
no available action.

## Component review

Exercise normal, focus, pressed, selected, disabled, read-only, empty,
pending, success and error variants where applicable. Verify correct
keyboard order, activation, dismissal/cancel and restored focus; include
accessibility name, programmatic state and visible cue. For confirmation
or permission controls, test a denied/disabled path as well as the
intended action and verify that unauthorized mutations do not occur.

Keep loading content in the intended layout where possible; avoid
unexpected movement of focused controls, rows and editor selection.
Preserve recognized user actions and consistent terminology across
instances. Visual appearance must not override actual domain authority.

Web behavior/components stay behind Solace-owned wrappers, including the
qualified Vercel UI SDK path defined by UI-001. The wrapper's own
approved semantics and tokens govern the look and behavior. Do not
import affectUI, shadcn alternatives, upstream example scripts,
external icon packs or another competing UI library as a consequence
of this handbook. Native equivalents remain separate.

Apply [a11y and responsive checks](responsive-and-accessibility.md) and
[motion guidance](motion-and-performance.md); consult the
[reference index](../references/upstream-index.md) for the independent
source lessons used here.
