# ICON-004: Original formatting glyphs

[ICON-004](https://github.com/Astraive/Solace/issues/164) adds six independently
constructed default outlined glyphs: bold, italic, underline, strikethrough,
inline code and link. The catalog uses the exact existing package-relative
`glyphs/` path convention, not a new package export. The six new registry rows
and SVGs retain all five original ICON-003 editing-action rows and source
bytes unchanged. There are no heavy or filled variants, third-party icon
paths, font outlines, artwork imports, or new package dependencies. Host text
labels remain separate from the source. These concepts denote appearance, not
implemented formatting behavior, model marks or link/inline-code semantics.

## Exact actual board

The measured clean source was `4c48294b174b285a9080cd784a630f5704af2975`, tree
`d2888dc17a7557df0054a9940bea2f6160e494b9`, composed on accepted ICON-003
normal merge `d36b9a25e0818c150841bfda8a7b71e38efc42ca`. Later evidence-only
commits do not change these measured SVGs, registry, procedure or suite.
The [qualification](qualification-v1.json), [actual render receipt](render-receipt.json)
and [supplemental raster report](raster-review.json) bind actual source,
exact artifact bytes and scoped independent verification. Chromium headless
shell 156.0.8078.159 (sandbox enabled), Playwright 1.62.0, Pillow 13.0.0 and
Bun 1.5.0+9749a871a executed the existing shared board harness.

| Actual light theme | Actual dark theme |
| --- | --- |
| [DPR 1](board-light-dpr1.png) | [DPR 1](board-dark-dpr1.png) |
| [DPR 2](board-light-dpr2.png) | [DPR 2](board-dark-dpr2.png) |

View native pixel dimensions: DPR 1 = 744 × 520; DPR 2 = 1488 × 1040.
These are separate actual device-scale-factor captures at 16, 20 and 24 CSS
px, not resized images or an extra platform. The static colors represent
normal, hover, pressed and inverse UI-001 pairs. They do not simulate or
implement a live toolbar. In each real DOM sample the separate host button
has its concept label and the decorative original SVG inherits foreground,
is hidden from the accessibility tree and is not independently focusable.
Actual source verification, computed inherited stroke, opaque adjacent color
contrast (minimum 9.363140128570059), 288 device-pixel crops and 144 declared
pair comparisons passed. Browser requests and page errors were zero.

Independent Integration review examined the six actual native-size source
shapes on all four earlier private original boards and independently verified
that these five final PNG files are **byte-identical** to the earlier reviewed
actual images. The final clean source execution is separate from that earlier
dirty-preview execution. At compact 16 and 20 CSS px, italic's connected
slanted serifs remain distinct from underline's broad U plus a separate lower
bar and strikethrough's midline through the S. Code's opposed open angle
brackets and slash cannot be confused with link's two horizontal partial
capsules and central connector. Bold retains its two white cavities, with a
slightly larger lower lobe. The differences survive both theme tones and
inverse samples. This is independent scoped optical review, not a general
readability, assistive-technology or recognition benchmark.

## Geometry and contrasting refusal

Each glyph uses exact 24-unit square viewBox, two-unit round stroke and
`currentColor` with no fill. All painted geometry is within the inclusive
source aperture x/y 2..22. [Actual diagnostic at 240 device px](geometry-240px.png)
uses ten pixels per source unit, expressly **not** toolbar-size evidence.

| Glyph | Actual inclusive painted pixel bounds | Independent original geometry |
| --- | --- | --- |
| Bold | 60, 30, 194, 209 | Upright stem and shared upper/middle/lower rows; independent curved upper and wider lower lobes, two visible cavities. |
| Italic | 40, 30, 199, 209 | Lean from x15 at y4 to x9 at y20, horizontal caps intentionally joined to the diagonal. |
| Underline | 40, 30, 199, 209 | Rounded U depth 15.5, independent bar centered on y20; stroke-inclusive gap 2.5 units. |
| Strikethrough | 25, 30, 214, 209 | Flowing S with intentional midline crossing at y12, not a lower bar. |
| Inline code | 24, 30, 215, 209 | Opposed open angles and separate slash. Nearest centerline separation 68/√272 ≈ 4.1231 units; clear painted gap >2 units. |
| Link | 20, 65, 219, 174 | Two facing rounded partial capsules with deliberate open ends and a separate central connector; parallel painted rail gap 2.5 units. |

The independent supplemental PNG diagnostic recomputes all 288 crops and
checks eight-connected pixels at half the foreground/background shade
difference: one component each for bold, italic and strikethrough, two for
underline, three each for inline code and link. This relative shade threshold
is deliberately a raster diagnostic, not an accessibility or readability
threshold. It avoids treating very weak antialias fringes as joined strokes.
For each of the three closest comparison pairs and all 48 matching sample
conditions the ordinary painted support is distinct; minimum differing
physical pixels 76 (italic/underline), 62 (strikethrough/underline) and 64
(inline-code/link). Neither pixel comparison replaces the scoped independent
optical review above.

The actual test-first missing-concept check failed as intended before the
new sources existed. A separate disposable negative derived from the actual
inline-code SVG changes only the default stroke width from 2 to 3 and
recomputes the exact input digest. The real source validator returns
`inline-code/default: invalid-paint`, not a digest mismatch; the original
source remains exact. The supplemental read-only checker also rejects the
real earlier dirty-preview receipt rather than qualifying it as clean
measurement. The final source checks passed 54/54 across current and existing
icon tests, strict types, root bootstrap, root check and repository/graph
checks. Root locks and measured source remain unchanged.

## Reproduce and scope

With a clean reviewed source, the pinned Bun on `PATH`, and the verified
Python interpreter with Playwright/Pillow, set `BUN`, `PYTHON_WITH_PLAYWRIGHT`,
`BROWSER_EXECUTABLE`, and `RECEIPT_DIR` to their respective absolute verified
paths and a new external receipt directory. Run from the repository root:

```sh
"$BUN" test --check packages/icons/tests/glyph-source.test.ts \
  packages/icons/tests/edit-actions.test.ts packages/icons/tests/formatting-glyphs.test.ts
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/render-glyph-board.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --suite packages/icons/tests/visual/formatting.json --receipt-dir "$RECEIPT_DIR"
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/visual/review-formatting-board.py \
  --receipt-dir "$RECEIPT_DIR"
```

The [registry](../../../../glyphs.json) contains exact source/version/digest
and independent creation/provenance records. Owner-approved original source
contribution and this scoped verification are distinct from setting asset
license terms or approving package distribution. Desktop WebView, native
hosts, forced-colors formatting board, production editor behavior,
accessibility-device testing and release qualification remain Not run.
