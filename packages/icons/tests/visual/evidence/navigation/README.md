# ICON-006: Original navigation and disclosure glyphs

## Exact source and direction

The six new default-only original coordinate sources are `chevron-end`,
`chevron-down`, `close`, `more`, `search`, and `panel-toggle`. They
share the 24 × 24 viewport, inherited currentColor, unfilled two-unit
outline and round caps/joins. The [canonical registry](../../../../glyphs.json)
uses the stable logical `chevron-end` name from the accepted
[ICON-001 grammar](../../../../../../docs/design/icon-grammar.md); the
issue's proposed `chevron-right.svg` is the LTR drawing of precisely
this original, not a second physical-right source or alias. No additional
start/up glyph, external art, font geometry, logo, package entry or
runtime renderer is introduced. All 24 earlier accepted records and SVG
bytes remain exact. The earlier `drag-handle` is a comparison control,
not new source or a more-actions icon.

| Concept | Original source meaning | Fixture host policy |
| --- | --- | --- |
| Chevron end | Open angle towards logical inline end | Mirror only in RTL. Host names next/forward action. |
| Chevron down | Open angle towards physical down | Fixed across reading direction. Host names the disclosure. |
| Close | Centered intersecting strokes, dismiss | Fixed, even though a symmetric shape alone cannot establish the absence of a transform. Host names the actual close action. |
| More | Three horizontal pills, distinct from drag dots | Fixed. Host supplies the more-actions label; not a menu implementation. |
| Search | Lens and lower-right handle | Fixed, including handle orientation. Host names search. |
| Panel toggle | Left pane, divider and collapse-reference arrow | Host explicitly indicates left/right physical placement and expanded state. Opposite placement mirrors the source; changing locale alone does not. The test-only host reverses only the inner arrow for a show versus hide action while keeping pane placement. Host supplies show/hide action and expanded state. |

The final measured source was `81475c8cd006f08b72b34f6ce5d69eacf7d95cdd`,
tree `18bc0485613245a2aea2d2c3e7747e81c0b0658a`, on actual accepted
ICON-005 merge `7883b76143ce27c24ca4d918bc6021fb4a306667`. The exact
source and test inputs, actual tool identity and the later archival
metadata are separately pinned in [qualification-v1.json](qualification-v1.json).
The first actual source `0d9cd5d8f316878392540048a14d16b1713577e6`
ran real Chromium and failed the deliberately strict raw-support equality
criterion; the six drawings, registry and normal shared board did not
change between that attempt and final actual runs. The final thirteen
freshly rendered actual PNGs are byte-identical to the first set that
independent QA optically reviewed.

## Actual visual and host observations

* The unchanged shared normal board passed 336 native-size samples
  and 384 designated shape comparisons, at 16/20/24 CSS px, effective
  DPR 1/2, both monochrome themes and four static normal/hover-color/
  pressed-color/inverse-color samples. Seven actual 240-device-pixel
  geometry diagnostics passed the unchanged two-unit aperture; the
  panel bounds were [25, 35, 214, 204] inclusive device pixels. Optical
  review specifically distinguished more from drag dots, close from
  collapse, the fixed physical down arrow, the search handle and the
  compact pane/arrow layout. The large geometry raster is a diagnostic,
  not a compact-size substitute.
* The focused direction fixture passed eight real sandboxed contexts:
  both themes × DPR 1/2 × regular and active forced-colors. The 1,920
  real PNG-cropped samples include both LTR/RTL, all three sizes and
  all four static palette states; explicit left/right pane placement
  and expanded/collapsed reference controls are separately exercised.
  Actual CSS transforms, direction, expanded attributes, label, size,
  inherited stroke, no fill, decorative hidden/nonfocusable SVG, and
  host colors were checked independently of image relation. The
  1,824 declared image relations passed the bounded review below;
  all 480 deliberately different comparisons exceed its equivalence
  bound and 16 actual wrong-policy comparisons refused. In particular
  changing direction does not flip the fixed close or search glyph.
  No app routing, menu or disclosure state machine is implemented.
* The forced-colors contexts actually report active media, system
  ButtonText/ButtonFace (black on white or white on black, 21:1);
  no forced-color override disables system adjustment. In ordinary
  color samples the minimum observed foreground/background ratio was
  9.363140128570059:1. In all eight contexts actual 160 keyboard Tab
  observations reach named host buttons, not SVG; focus-visible
  outlines and local contrast pass. Actual named closure role/name
  is observed separately from an intentionally unnamed button with
  identical decorative SVG; its finite review disposition is
  `missing-meaningful-host-name`. No browser requests, page errors or
  console messages in this focused fixture. These browser role/name
  queries and focus observations are not assistive-technology speech
  or a complete accessibility qualification. Host labels and
  expanded state are fixture inputs, not implicit meaning from art.

## Calibrated pixel support, not exact raster equality

The first actual [strict comparison failure](prior-strict-direction-receipt.json.gz)
is preserved in full: 48 of 1,824 intended same/mirrored support
relations differ in 82 raw nonbackground-support pixels, only one or
two per differing crop. This is not an asserted pixel-exact pass and
is not hidden by recomputing a thresholded mask. Independent direct
PNG inspection found that the mismatches in this actual run are weak
anti-alias fringe differences adjacent to common painted support; the
greatest background channel distance is 9 of the measured 232
foreground/background channel span (about 3.88%). This observed adjacency
is supplemental independent evidence, not an additional automated or
general spatial guard.

The independent source/optical/raster reviewers approved the narrow
fixture-only calibration for quantization at the visible edge. It
retains the exact binary support relation and every differing count
and signal; a same/mirrored support relation passes only when at most
two symmetric support-XOR device pixels differ and each is at most
1/16 of the actual foreground/background maximum RGB channel distance.
A different control must exceed that equivalence relation. Exact
computed policy, actual colors, compact sizes, shape distinctions,
labels, focus and the strict 240px aperture remain unchanged. No
source geometry or product color behavior was tuned to satisfy the
calibration. Pure test-first controls refuse a strong wrong-direction
relationship, missing or extra core support, three weak support
differences, and a too-strong optional fringe; a weak two-pixel
relationship still records raw exact mismatch.

The freshly recorded final actual receipt reports all 1,824 calibrated
relations accepted and still reports precisely those 48 raw exact
mismatches, not zero. Independent QA recomputed all declared relations
and 16 actual wrong-policy comparisons directly from final PNGs, and
independent Integration reviewed source, directional policy and the
actual raster relation. Each prior/final PNG is retained once, exact
native screenshot bytes (not crops, downsampled or recolored output).
The visual conclusion is scoped original navigation shape and
host-direction recognition in this fixture, not a general optical,
usability, platform or performance guarantee.

## Reproduce the exact scoped fixtures

Use the exact reviewed source with verified Bun 1.5.0+9749a871a,
the exact local Chromium headless shell 156.0.8078.159 executable,
a Python interpreter containing verified Playwright 1.62.0 and
Pillow 13.0.0. Use two absent external receipt directories whose
parents exist. See the [build guide](../../../../../../docs/guides/build-from-source.md).
Do not disable the sandbox or substitute a simulated target.

```sh
"$BUN" packages/icons/scripts/validate-glyphs.ts
"$BUN" test --check packages/icons/tests/navigation-glyphs.test.ts
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/visual/test_navigation_direction.py
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/render-glyph-board.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --suite packages/icons/tests/visual/navigation.json --receipt-dir "$NORMAL_RECEIPT_DIR"
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/render-navigation-direction.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --suite packages/icons/tests/visual/navigation.json --receipt-dir "$DIRECTION_RECEIPT_DIR"
```

The compressed complete raw receipts are deterministic, lossless
gzip archives. From this evidence directory the following recover
the exact original receipt bytes independently pinned in the
qualification record:

```sh
gzip -dc render-receipt.json.gz > "$NORMAL_RAW_RECEIPT"
gzip -dc navigation-receipt.json.gz > "$DIRECTION_RAW_RECEIPT"
gzip -dc prior-strict-direction-receipt.json.gz > "$PRIOR_RAW_RECEIPT"
```

Actual scoped frozen Bun install, unchanged root lock, all 57 icon
tests (437 expect calls), strict 259 files, 17 bootstrap tests
(125 expect calls), 3 pure direction and 2 shared pixel controls,
root workspace, repository and pinned toolchain graph checks passed.
The first separate graph invocation omitted Cargo from its isolated
PATH and was a real Fail/no verified graph; its retained readback
is separate from the corrected pinned offline graph Pass. No lock,
package or export changed in this drawing slice. Desktop/WebView,
other OS/browser/device targets, real assistive technology, product
interactions and broader workspace runtime remain Not run or outside
scope. No asset/package licence, deployment or release decision.
