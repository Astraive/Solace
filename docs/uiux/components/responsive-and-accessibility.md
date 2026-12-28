# Responsive and accessibility acceptance

Accessibility and ability to complete the task are blocking design
considerations, not polish. Follow Solace's accepted
[monochrome roles](../../design/monochrome-token-contract.md) and
[interaction obligations](../../design/interaction-state-matrix.md).
Choose actual supported target rows from the
[verification matrix](../../quality/target-matrix.md); never infer a
platform or release promise from an illustrative viewport.

## Planned review coverage

For web and SDK demonstrations, record a narrow, intermediate and wide
viewport/configuration appropriate to the task; include a narrow
landscape window when relevant. Suggested *review samples*, not
approved breakpoints or support declarations, are 320–375 CSS px
narrow, a tablet-sized intermediate layout, and representative
desktop widths. Inspect the actual transitions between layouts, not
only arbitrary sample points. Include zoom or increased text size,
long values and strings, RTL where in scope, and real input/viewport
changes that affect the document.

For native and desktop hosts, follow
[platform-specific guidance](../surfaces/native-and-desktop.md).
Keyboard, system bars, screen readers, DPI/scale, orientation and
physical-device behavior each require their own evidence.

| Check | Required observation |
| --- | --- |
| Reflow and content | Primary task remains available. Text, focus, selected content and control labels are not clipped or obscured, including long/mixed-direction input. Intentionally scrollable document/table/code regions remain usable; avoid page-wide accidental overflow or disabling zoom. |
| Focus | Visible keyboard focus at all relevant states, sensible traversal and escape/return from a transient surface. Sticky regions do not cover focused controls. |
| Semantics | Correct control roles, accessible name/description/value/state, native semantics where possible; form labels and linked errors; selected, disabled and read-only states accurately exposed. |
| Contrast | Check actual rendered/composited pairings, both themes and relevant forced-colors/system preferences. Follow approved WCAG-target thresholds in UI-001; meaningful icons need non-text contrast and explicit state cues, not color alone. |
| Target size and input | Hit area suits real keyboard, pointer and touch contexts. Icon-only controls are named; gestures have suitable alternatives, cancellation and safe recovery. Confirm platform-specific sizing guidance rather than sharing fixed pixel values across native and web. |
| Text and media | Readable text, understandable copy, useful alternatives to meaningful graphics, and hidden decorative artwork where equivalent semantics already exist. Preserve author content. |
| Motion preferences | Reduced motion retains meaning and access without requiring a moving or animated transition. Never delay task completion or feedback to finish an effect. |

## Separate observations

A static comp may establish an intended layout. A CSS/source check may
identify a missing focus rule. An actual browser render can establish
its visible state at the recorded configuration. These are not the
same as real keyboard interaction, assistive-technology, physical touch
or device accessibility evidence. Test each required mode; report Not
run for an unavailable target and do not promote the scope.

If a tool cannot produce screenshots or run an applicable test, report
the actual artifact and limitation. Do not recreate evidence from a
mock, stale screenshot or simulated accessibility tree and call it a
current rendered Pass.

These priorities incorporate the applicable UX and audit lessons from
UI UX Pro Max, No Slop UI, Impeccable and frontend-design (see the
[reference index](../references/upstream-index.md)).
