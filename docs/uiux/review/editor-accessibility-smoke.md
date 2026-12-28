# Neutral editor accessibility smoke plan

**Status: proposed review procedure.** Run it on the actual editor
candidate when available, independently of whether the brand is finalized.
This document does not attest that the editor exists, implements any
interaction, or passes accessibility tests.

Select a disposable, synthetic document with a few text blocks, a focused
caret, a block selection/format action, movable blocks and the applicable
toolbar/menu or panel. Link the exact fixture and accepted editor behavior
before running. Use the actual browser or host entrypoint, not a static
reconstruction or a shadow editor.

## Reference and negative checks

| Procedure | Required result / contrasting failure |
| --- | --- |
| Inspect foreground/background pairs for text, hints, labels, meaningful state and icon/control boundaries in both themes, including hover, focused, selected and inverse states that apply. Use the actual underlay/composited CSS colors and appropriate text size, not averaged anti-aliased glyph-edge pixels. | Compare the unrounded ratio to the applicable [UI-001 thresholds](../../design/monochrome-token-contract.md). As an arithmetic negative control, ordinary text `#777777` over `#ffffff` gives about 4.478089:1 and does **not** reach 4.5:1. Do not round it up, treat it as an approved role, or use simplified palette checks to certify every composition. |
| Use keyboard traversal from document into the toolbar/menu and back; activate and cancel/dismiss a control, then resume editing. Repeat while the editor's content is scrolled and while sticky controls/panels are present. | Focus is visible, unobscured and restored to the intended control or editor selection according to the accepted contract. The caret/selection and the actual operation are retained or explicitly recovered; a selected or inverse control keeps its indicator, and if a changed state makes the focused control unavailable, focus is explicitly recovered to a suitable operable target. |
| Exercise the same visible action with forced-colors enabled, or a supported browser's equivalent emulation; repeat keyboard traversal and selected/error states. | A real outline/border or other verified persistent focus shape remains visible with system-appropriate colors. A shadow-only focus ring is insufficient: the browser may suppress shadows in forced colors. Do not override the user's system colors for app chrome. |
| If block reordering is present, move the same known synthetic block using a pointer-only non-drag path (for example, open a named **Move** menu by click/tap, then select a valid destination), and separately via keyboard. Compare both with the expected stable-ID order and focus recovery. | Both alternatives complete the supported operation using the same validated command path. Drag-only behavior fails; adding only a keyboard shortcut does not satisfy the single-pointer alternative. Keep invalid destinations and read-only/denied states explicitly guarded without mutating data. |
| Enable reduced motion, repeat typing, palette toggles, menu opening/closing and an applicable cancel/reversal. | Immediate editor content/caret/focus and semantic state; repeated typing and keyboard actions have no ornamental transition. Navigation or feedback must not wait for animation; a reduced-motion alternative remains understandable and operable. |

If a proposed feature (e.g. reordering) is not yet present, mark the
required implementation check Not run and state the relevant prerequisite.
Do not fabricate a control merely to capture a passing screenshot or
prematurely declare an exclusion.

## Evidence boundary

Record the exact source/artifact, fixture, browser or host build, actual
theme/viewport/zoom, commands or steps and observed state in the
[evidence record](evidence-template.md). Simulated forced-colors or
reduced-motion observations are useful smoke evidence for that browser
configuration. They do not qualify actual OS accessibility preferences,
assistive technology, physical devices, OS IME, separate desktop WebViews
or native editor input. Those need independently identified
[target receipts](../../quality/target-matrix.md).

The contrast arithmetic in the first row is a deliberately failing
design example, not a measured editor result. This procedure adds a
testable smoke plan only; all actual editor runtime and accessibility
observations are currently Not run unless identified evidence is
supplied in the owning PR.

## Official web guidance

Use the applicable W3C WCAG 2.2 and CSS guidance alongside Solace's
accepted contracts:

- [WCAG 1.4.3 Contrast (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html):
  thresholds apply without rounding the computed value upward.
- [WCAG 1.4.11 Non-text Contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html):
  inspect necessary visual state and component cues on their actual backgrounds.
- [WCAG 2.4.7 Focus Visible](https://www.w3.org/WAI/WCAG22/Understanding/focus-visible)
  and [2.4.11 Focus Not Obscured (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum):
  ensure keyboard operation has a perceptible focus indication that is
  not hidden by author-created overlays. Solace also seeks a usable,
  unobscured editor caret as part of editing acceptance.
- [CSS Color Adjustment, forced-color properties](https://www.w3.org/TR/css-color-adjust-1/#forced-colors-properties):
  account for browser-adjusted colors and the disappearance of shadows.
- [WCAG 2.5.7 Dragging Movements](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements):
  separately check pointer-only and keyboard alternatives.
