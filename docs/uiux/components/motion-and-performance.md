# Motion, feedback and visual performance

Animation is optional design behavior, not decoration required by a
reference. The product should stay fast and stable while people edit,
read, navigate and perform repeated operations. Follow the
[benchmark methodology](../../quality/performance-protocol.md) and the
[target inventory](../../guides/toolchain-matrix.md); no animation
choice establishes a performance result.

## Decide when motion helps

| Context | Default decision |
| --- | --- |
| Typing, caret/selection changes, keyboard navigation and repeated palette/toolbar actions | No ornamental entrance or delayed action. Keep input, selection, focus and accepted document feedback immediate. |
| Repeated hover/row selection or lightweight state change | Prefer stable position and a clear state change. Animate only when it improves recognition and remains interruptible. |
| Occasional popover/panel, expanding state or confirmation | A short, purposeful transition can convey where a control opened or what changed. Keep its origin/logical relationship clear and provide equivalent immediate access. |
| Drag, resize, swipe and reversible gesture | Follow the real input and handle cancellation or changed direction. Avoid fixed sequences that fight the user's current action. |
| One-off onboarding or public storytelling | Additional expressive motion can be justified by the brief; it must not obscure content, trap scroll/focus, mimic an editor behavior that is unavailable or repeat unnecessarily. |

Record why the motion exists, trigger/state, expected transition,
reversal/cancellation, reduced-motion behavior and intended frequency.
Choose timing and easing from approved tokens where available, or
propose a local choice based on context; do not copy third-party
curve tables, require a particular spring library, or invent a global
motion system as a side effect.

## Keep the interface stable

- Animate only the property intended. Avoid broad all-property
  transitions, repeated layout-causing read/write loops and costly
  visual effects in the synchronous edit or data path. Transforms or
  opacity may reduce work for suitable visual changes; verify actual
  performance instead of assuming acceleration.
- Reserve space for late content/assets. Keep repeated rows, controls,
  selection and focused elements stable during loading and state
  transitions when reasonably possible.
- On interruption, new state must supersede stale visual feedback;
  canceled gestures do not execute an action, closed elements do not
  retain unwanted focus or intercept interactions, and a background
  animation does not block another task.
- Honor reduced-motion and system input preferences. Remove unnecessary
  spatial motion and keep a clear accessible state change. A functional
  event and its semantic state cannot depend on animation completion.
- Keep dependency size and asset loading in scope. Scale images for their
  actual use, lazy-load appropriate non-critical media, preserve genuine
  product visuals, and avoid shipping external kits, media or a new
  animation dependency merely for ornament. Do not change the editor
  engine or data access boundary to produce a visual effect.

## Observe on the actual target

Exercise the main action under realistic load, retarget it while motion
is in progress, and check focus, cancellation, rapid repeat and
reduced-motion. Inspect layout shifts, dropped frames or slow rendering
on the exact target if a claim requires them. When using a design comp,
label motion as an intention rather than a measured interaction.

A handler timestamp, a successful build, an uninstrumented impression
or a native Rust microbenchmark cannot establish visible
input-to-presentation performance. Use the benchmark protocol's exact
artifact, fixture, runtime, measurement and correctness evidence; if the
required environment or data is missing, say Not run.

Source lessons from Emil Kowalski's skills, affectUI, Impeccable and
Taste Skill are documented in the
[reference index](../references/upstream-index.md).
