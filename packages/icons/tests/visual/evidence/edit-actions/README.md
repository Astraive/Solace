# ICON-003: Original edit-action board

## Exact source and rendered witness

The measured clean tip was `037eb0fb25d5eda5c063fb9985c5cf1a8bc6e91b`,
tree `3605fb7f1857475998cc15b55b67c32bec4e8955`. Later evidence-only
commits do not change these measured SVGs, registry, procedure or suite.
The [render receipt](render-receipt.json) pins the five exact source digests,
the registry, suite, procedure, browser identity, actual sandbox arguments
and all PNG bytes. [Qualification](qualification-v1.json) records scoped
test status, actual negative controls and historical log identities. The
actual tool was verified Chromium headless shell 156.0.8078.159 on Linux,
Playwright 1.62.0, Pillow 13.0.0 and Bun 1.5.0+9749a871a. The static local
board requested no external or local network resources and had no page
errors.

| Actual light theme | Actual dark theme |
| --- | --- |
| [DPR 1 board](board-light-dpr1.png) | [DPR 1 board](board-dark-dpr1.png) |
| [DPR 2 board](board-light-dpr2.png) | [DPR 2 board](board-dark-dpr2.png) |

View DPR 1 boards at their actual pixel dimensions (640 × 520); DPR 2 is
an actual separate device-scale-factor 2 capture (1280 × 1040), not a
resized screenshot. Each shows 16, 20 and 24 CSS px samples using exact
UI-001 normal, hover-color, pressed-color and inverse-color role pairs.
These are static state color samples, not a shipped toolbar or interaction
state implementation. Each original SVG inherits its button's foreground;
actual DOM counts check the accessible host button name, and the decorative
SVG is hidden and non-focusable. Comparison labels make the paired intended
actions explicit, including Move block as the drag handle's host cue.

The four boards retain 240 observed size/state/glyph rows and 96 distinct
undo/redo or insert/remove raster-support comparisons. Each row records
the actual device-pixel crop, computed paint, source size, pixel bounds,
non-background pixel count, mask hash and contrast calculated from actual
verified opaque foreground/background pair. Raster support distinctness
does not by itself establish recognizability.

## Geometry and clipping contrast

[Enlarged geometry diagnostic](geometry-240px.png) is **not** a small-size
render. At 240 device px (10 pixels per SVG unit), the five valid sources
have the following observed non-background painted pixel ranges, inclusive.

| Original | Painted bounds x0, y0, x1, y1 | Construction / essential clearance |
| --- | --- | --- |
| Undo | 30, 50, 209, 209 | Three-anchor left arrow plus open curved return, control hull within x4..20 and y6..20 before stroke. Arrow/rail intersection intentional. |
| Redo | 30, 50, 209, 209 | Own history partner reflected about x12, fixed semantic direction; not an external derived asset. |
| Insert block | 20, 40, 219, 199 | Round outlined block with plus; stroke-inclusive interior gaps to top/bottom at least two units. |
| Remove block | 20, 40, 219, 199 | Same original framed block with minus, no trash semantics. |
| Drag handle | 80, 40, 159, 199 | Six capsule grips; horizontal painted gap four units, vertical gap two units. |

The deliberate negative **mutates only the first line of a disposable
rendered drag-handle copy**, x1=x2 from 9 to 0. Its observed pixels extend
to x=0 and the one-unit stroke radius outside the viewport is clipped.
The actual geometry check refuses this copy; it is not a catalog source
or an accepted drawing. Original source bytes remain unchanged. Pixel
support alone has finite raster resolution; source construction and
independent review establish the aperture and gaps.

## Scope of admission

Original editable coordinate geometry and its exact per-glyph provenance
are in the [registry](../../../../glyphs.json). These five outline-only
default variants are independently constructed from action descriptions;
no third-party path, image, font outline, icon dependency or reference
geometry is used. No external source or license is assumed. The project
authorizes original source contribution and this review scope, not a
selected asset license, distributed package or release. Label typography
in the test board is ordinary host text, not glyph art.

Independent QA review inspected the original 16/20/24 CSS px glyphs on
all four actual light/dark DPR 1/2 boards. At 16 CSS px both history arrow
directions remain distinct, the framed addition/subtraction bars remain
clear even in the inverse and pressed color samples, and all six grip
capsules are separate. The outline weight and clearance are consistent
across the neighboring actions. QA independently recomputed every actual
crop's pixel bounds/count/mask digest against the final PNG bytes and
confirmed the 96 pair comparisons and actual clipped negative. This is
a scoped independent original source and optical Pass for issue #163.
Actual browser optical review is separate from static source validation.
The desktop WebView target, other platforms, assistive technology and
live toolbar behavior are Not run. The negative clipping and positive
board qualify these fixed original glyphs as a source-review slice, not
general icon-system or application qualification.
