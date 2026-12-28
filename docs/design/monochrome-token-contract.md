# UI-001: Monochrome semantic token contract

**Status: design specification; no theme or component implementation.**
Track review in [UI-001](https://github.com/Astraive/Solace/issues/55).
These are proposed opaque sRGB values and minimum pair constraints, not
measurements of the rendered editor. See the
[design system direction](../standards/design-system.md). The [interaction state matrix](interaction-state-matrix.md) supplies complementary state obligations.

## Ownership and representation

`packages/ui` owns a serializable, platform-neutral table of named
semantic roles for light and dark themes. The values and contrast
requirements are data: no DOM node, event, CSSOM, React dependency,
platform-specific unit, document operation, or external UI SDK import.
The web adapter maps these names to Solace CSS custom properties (for
example, `--solace-canvas`, `--solace-text`); a native host maps the same
roles to native colors, semantics, and platform dimensions. Names remain
semantic rather than naming their current luminance.

The React/DOM component entry is separate from token data. The Vercel UI
SDK and browser behavior stay inside the web UI wrapper, never the
token data, document engine, headless SDK, persistence layer, or native
surface. Follow [FND-001](../architecture/decisions/workspace-boundaries.md):
this table does not authorize a new package edge for the mobile app.
Native consumption of shared data requires either reviewed standalone
artifact delivery or an explicit approved dependency edge. No native
host imports web components to reuse these values.

## Role matrix

Use the named pair appropriate to each actual composition. These opaque
colors are grayscale (equal red, green and blue channels). This matrix
is the initial design candidate, not a promise of stable exports.

| Role | Light | Dark | Intended use |
| --- | --- | --- | --- |
| `canvas` | `#ffffff` | `#111111` | App backdrop and ordinary editor chrome |
| `surface` | `#f5f5f5` | `#1d1d1d` | Elevated surface, panel and popover body |
| `surface-raised` | `#ebebeb` | `#2a2a2a` | Further nested or differentiated surface |
| `text` | `#171717` | `#f5f5f5` | Primary UI labels and meaningful icons |
| `text-secondary` | `#525252` | `#c7c7c7` | Secondary labels, hints and placeholders |
| `border` | `#666666` | `#a0a0a0` | Essential control outline and state boundary |
| `focus` | `#171717` | `#f5f5f5` | Visible, spatially distinct focus indicator |
| `hover` | `#e5e5e5` | `#333333` | Optional hover fill (never sole signal) |
| `pressed` | `#d4d4d4` | `#414141` | Transient action fill |
| `selection` | `#d4d4d4` | `#414141` | Author UI item selection fill |
| `selection-mark` | `#171717` | `#f5f5f5` | Check, underline or other meaningful selection shape |
| `solid-surface` | `#171717` | `#f5f5f5` | Inverse action surface |
| `solid-text` | `#ffffff` | `#111111` | Label, icon and meaningful inner stroke on inverse action |

Decorative separators may have a separate, lower contrast token only
where they communicate no necessary component boundary or state. A
disabled appearance may reduce contrast only for a genuinely inactive
control; keep any explanatory text and necessary readable values at
normal text contrast. Read-only controls are not treated as disabled.

## Required pair matrix and thresholds

The baseline adopts WCAG 2.2 AA for web UI; use analogous requirements
as design targets for native hosts, plus applicable platform tests.
Minimum ratios are not rounding targets.

Let **ordinary surfaces** mean `canvas`, `surface`, `surface-raised`,
`hover`, `pressed`, and `selection`.

| Foreground and background (every listed pair) | Minimum | Lowest light / dark candidate ratio |
| --- | --- | --- |
| `text` against each ordinary surface | 4.5:1 normal text (3:1 verified large text) | 12.09 / 9.36 |
| `text-secondary` against each ordinary surface | 4.5:1 normal text, including hints and placeholders | 5.27 / 6.03 |
| `border` against each ordinary surface, also against the adjacent ordinary surface outside the control | 3:1 when outline explains presence, operation or state | 3.87 / 3.90 |
| `focus` against each ordinary surface | 3:1 for the required indicator; visible on keyboard focus | 12.09 / 9.36 |
| `selection-mark` against each ordinary surface | 3:1 for a meaningful non-text selection shape | 12.09 / 9.36 |
| `solid-text` against `solid-surface` | 4.5:1 text; 3:1 meaningful non-text | 17.92 / 17.32 |
| `solid-surface` against each adjacent ordinary surface | 3:1 if the filled shape identifies a control/state | 12.09 / 9.36 |

The light and dark role matrices meet these arithmetic minima as
specified, not necessarily in all future compositions. Selection fill
alone may have insufficient contrast against the canvas, so require
`selection-mark` and the appropriate exposed state. On inverse action
surfaces use `solid-text` for interior cues, and place the outer focus
outline outside that fill with a contrasting ordinary-surface gap.
Never use a same-colored ring directly on an inverse fill; for mixed or
unknown backgrounds, establish a contrasting surface or use a tested
two-stroke ring and verify actual adjacent colors. Aim for a visible
2 CSS pixel outline with a clear offset on web, and keep it unclipped
and unobscured. This is a Solace design choice, not an AA-size claim.

For a numeric audit, convert each sRGB channel normalized to 0..1 to
linear light: divide by 12.92 at or below 0.04045, otherwise raise
`((channel + 0.055) / 1.055)` to 2.4. Relative luminance is
`0.2126*R + 0.7152*G + 0.0722*B`. Contrast is
`(max(L1,L2)+0.05)/(min(L1,L2)+0.05)`; compare the unrounded
number to the threshold. Candidate minima shown above are truncated.
Audit all pairs after every palette change. For transparency,
gradients, imagery or overlays, audit the actual composited colors;
do not infer a pass from these opaque tokens.

## System user preferences and content

App-authored chrome is monochrome across all themes. Accent colors
still chosen by users in documents, highlights, links, media, images
and embedded content belong to the document; theme changes never
rewrite, remove or serialize them differently. A selection overlay or
temporary editor decoration is not an edit to the document. Ensure
selection remains perceptible over arbitrary authored content without
changing the underlying data; verify selection text and actual overlay
contrast where author-controlled.

System high-contrast/forced-colors preference takes precedence over
the app palette. In CSS use the system color roles such as `Canvas`,
`CanvasText`, `ButtonFace`, `ButtonText`, `Highlight`,
`HighlightText`, and `GrayText` in `forced-colors: active` where
needed; honor user-agent default adjustment. Use borders/outlines and
text or shape markers, not a shadow alone (it may be suppressed).
Do not set blanket `forced-color-adjust: none` or lock system colors
to grayscale. Any exceptional media-preservation styling requires
documented, narrow accessibility review. Native hosts honor their
OS accessibility contrast, dynamic sizing and color preferences
without requiring DOM APIs.

## Standards and evidence boundary

- [WCAG 2.2 text contrast (1.4.3)](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum)
- [WCAG 2.2 non-text contrast (1.4.11)](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast)
- [WCAG 2.2 use of color (1.4.1)](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color)
- [WCAG 2.2 focus visible (2.4.7)](https://www.w3.org/WAI/WCAG22/Understanding/focus-visible)
- [CSS Color Adjustment](https://www.w3.org/TR/css-color-adjust-1/#forced-colors-mode)

The design audit establishes palette arithmetic and named obligations.
It does not establish keyboard usability, focus appearance in a real
browser, screen-reader announcements, device accessibility, or WCAG
conformance of a shipped component. Those require rendered-state,
assistive-technology and platform-specific evidence.
