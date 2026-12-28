# ICON-001: First-party icon grammar and action inventory

**Status: proposed design specification.** [ICON-001](https://github.com/Astraive/Solace/issues/56)
defines planning constraints, not delivered artwork, a working package, or
supported exports. Follow
[the design system](../standards/design-system.md),
[UI-001 semantic tokens](monochrome-token-contract.md) and the
[interaction state matrix](interaction-state-matrix.md). For every future
asset follow the separate [originality policy](icon-provenance.md).

## Shared geometry

The goal is a calm, legible family with consistent stroke rhythm, not
compatibility with somebody else's catalog. Draw each concept independently
on this coordinate system. Geometry, not the surrounding control, is owned
by the icon package; the host controls rendered size, color and semantics.

| Property | Initial design constraint |
| --- | --- |
| Coordinate system | One square SVG viewport, `viewBox="0 0 24 24"`, with equal scale on both axes. No per-glyph viewBox tricks, nonuniform resizing or independent scaling of stroke. |
| Construction grid | 1-unit base grid. Prefer integer alignment for straight forms; half-unit anchors and fractional curve controls are allowed for observed optical alignment. Avoid snapping every curve to a box at the expense of its silhouette. |
| Default stroke | 2 units at the 24-unit viewport. Prefer round caps and joins, consistent open ends, and an unfilled outline. Use deliberately sharp joins only where the action meaning requires them and no sharp miter crosses the aperture. |
| Safe aperture | All painted geometry, including stroke caps, joins and curve extrema, stays inside the inclusive bounds x=2..22 and y=2..22. A default stroked straight edge can therefore use a centerline at x=3, not x=2. Outer clearance is shared, never achieved by clipping. |
| Interior clearance | Keep at least 2 units of clear space between unrelated painted elements or within a cavity essential to the silhouette, measured between their painted edges. Intentional intersections/touching are allowed when needed for meaning; they are not hidden white gaps. Simplify over-detailed strokes rather than allowing essential space to vanish. |
| Optical balance | Start near the visual center (12,12). Tune the apparent weight, baseline, overhangs and left/right or top/bottom negative space next to neighboring glyphs. Circular, angled and sparse silhouettes can have unequal physical extents; documented grid offsets stay within the safe aperture. |
| Host paint | Use inherited `currentColor` with paint from the host; outline glyphs use no fill, filled elements inherit foreground. No hardcoded theme color, background, gradient, opacity trick, source text/font dependency, network asset or filter is needed to communicate the glyph. |

At the proposed compact 16 CSS px rendering, a 2-unit stroke scales to
1.33 CSS px and each 2-unit clear aperture to 1.33 CSS px. These geometric
ratios are design checks, not a guarantee of rasterized crispness. Avoid
one-off stroke-width, offset or aspect changes between hosts. If the
small-size rendition fails, simplify the shape and repeat optical review
at the regular size as well.

A numeric review of a purely hypothetical straight edge illustrates the
bounds rule: a default 2-unit stroke centered at x=3 has painted minimum
x=2 and meets the outer clearance on that side. At x=2, its painted
minimum is x=1 and must be rejected. Two unrelated parallel default
centerlines separated by 4 units retain the required 2 clear units;
3 units separation leaves only 1 clear unit and fails. Actual curves,
caps and joins must be checked on the finished shape. These are geometry
checks, not drawings or rendered results.

Default outlined geometry is the only variant implied for the initial
inventory. A **heavy** candidate uses a consistent 2.5-unit stroke only
if a named control context actually needs stronger optical emphasis; it
must meet the same painted bounds, clearance and contrast requirements.
A **filled** candidate uses intentional solid shapes only if the approved
context needs a silhouette or distinct active marker that cannot be conveyed
clearly through an outline alone. Neither heavier nor filled geometry
substitutes for the accessible input/control name or exposed state.
A variant needs its own original-artwork record, paired default/variant
small-size review and explicit consumer need. Do not create weight families,
copy another catalog, or imply every glyph has a heavy/filled counterpart.

## Initial workflow inventory

The following are candidate concept IDs for the first local editing journey:
insert, compose, format, select, navigate, and correct actions. They are
names in the design, not files that exist or commands that currently work.
Each source asset will use a stable lowercase kebab-case concept identifier
and a future source path (e.g. `insert-block.svg`); wrappers may use
PascalCase names. Registry names, package versions, and public export
approval are separate.

| Scope and owning drawing issue | Proposed concepts | Differentiation and host cues |
| --- | --- | --- |
| [Editing actions: ICON-003](https://github.com/Astraive/Solace/issues/163) | `undo`, `redo`, `insert-block`, `remove`, `drag-handle` | Distinguish history directions and insert vs remove; keep block removal distinct from trash. Drag affordance is not the only way to reorder; name an equivalent keyboard action. |
| [Formatting: ICON-004](https://github.com/Astraive/Solace/issues/164) | `bold`, `italic`, `underline`, `strike`, `code`, `link` | Independently construct simple lettering and shapes, not copied font outlines. Text labels and toggle state distinguish familiar similar marks; inline code is not code block. |
| [Block picker: ICON-005](https://github.com/Astraive/Solace/issues/165) | `paragraph`, `heading`, `unordered-list`, `ordered-list`, `quote`, `code-block`, `table`, `image` | Keep aligned row baselines and recognizable apertures in dense menus. Pair each choice with its block name; this inventory does not implement media, tables or other block types. |
| [Navigation and disclosure: ICON-006](https://github.com/Astraive/Solace/issues/166) | `chevron-start`, `chevron-end`, `chevron-up`, `chevron-down`, `close`, `more`, `search`, `panel-toggle` | Distinguish dismiss vs collapse and show vs hide; the host names the current panel action and exposes expanded state. |
| [Status and confirmation: ICON-007](https://github.com/Astraive/Solace/issues/167) | `check`, `warning`, `error`, `lock`, `trash` | Different silhouettes plus explicit state or consequence text. Distinguish warning from error and read-only lock from unavailable control; trash names the destructive action and object. |

Keep logical inline navigation distinct from physical direction.
`chevron-start` and `chevron-end` follow the host's inline reading order;
review LTR and RTL explicitly. Up/down remain physical vertical directions.
The panel-control indicator maps to the host-declared logical panel side
and open state rather than mirroring its entire contents. Undo/redo represent
editing history, not inline movement: this proposal keeps their own stable
semantic mapping until a locale-specific review establishes another policy.
Never apply blanket RTL transforms to labels, lettering, status, search,
close, list or image glyphs. Record per-concept direction policy, preserve
meaningful labels, and review the control rather than guessing from shape.

## Visual review procedure

The drawing issues and [ICON-010](https://github.com/Astraive/Solace/issues/228)
supply artifacts and target evidence later. Before accepting a glyph:

1. Check the source and provenance record for its exact revision. Measure
   the common viewport, stroke, actual painted outer bounds and essential
   interior gaps; fail any clipped geometry, hardcoded paint or inconsistent
   variant. Inspect in vector form to locate defects, not to establish
   toolbar readability.
2. In a disposable actual consumer, render at 16 and 20 CSS px (compact
   toolbar/menu) and 24 CSS px (regular/reference) without enlarging the
   captured samples. Cover actual browser and desktop WebView targets when
   in scope, at ordinary zoom and effective DPR 1 and 2. Record renderer,
   versions, DPR, visual size and any untested configurations. An emulator
   or resized screenshot is not another target.
3. Assemble comparable neighboring actions in the toolbar and picker; view
   the examples in light and dark UI-001 color pairs including normal,
   hover, pressed, selected, read-only and inverse surfaces where applicable.
   Check silhouette, optical center and common baseline, stroke/gap
   survival, legibility, and distinction from the closest competing action
   (undo/redo, insert/remove, code/code-block, warning/error, close/collapse).
   View the intended labels and interaction cues as well as the isolated
   shape. A failure at either compact size holds that candidate pending
   redraw or an explicitly labeled fallback.
4. Inherit the actual selected UI foreground (`text`, `text-secondary`,
   `selection-mark` or `solid-text` as appropriate). Check UI-001
   non-text contrast against the *actual adjacent* surface for meaningful
   icon cues (minimum 3:1 where required), plus normal text contrast for
   accompanying labels. Respect forced-colors and system foreground roles;
   verify distinct shapes/state cues when color or fill alone is unavailable.
   The tokens' arithmetic is not a rendered icon result.
5. When a control already has an accessible name and exposed state, its
   decorative graphic stays hidden from assistive technology and never
   takes focus. An icon-only button requires the host's accessible action
   name; meaningful standalone graphics need the host's appropriate
   accessible name/semantics. Text or a distinct shape/state cue remains
   available for errors, selection and destructive actions, including
   actual keyboard focus. Repeated instances must not create ID collisions.
6. Retain pinning, reviewed comparison samples and actual observations for
   each candidate and variant, including failed checks. Independent visual
   and provenance review is required before admission. Label untouched
   targets Not run. There are no rendered glyphs, host accessibility
   observations or release results in this specification.

Native projection and any extra concepts are separate decisions; do not
introduce platform wrappers or new workspace edges here.
