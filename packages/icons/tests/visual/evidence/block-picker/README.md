# ICON-005: Original block picker board and selected consumer

## Fixed scoped actual evidence

The measured clean source is `995fc1a9c17fb6afbb2e2df2867993b3fb47c368`,
tree `9277a746e20075a5616d7502d41772641f8b8c3f`, on accepted main
`662c464b857d91cf712d838ab7ee4f79d23a8b51`. Later evidence does not
change that measured source. The [qualification](qualification-v1.json)
pins the eight original sources, all 16 already accepted entries and exact
source bytes preserved, all captured artifacts and prior actual test results.
The registry is at [glyphs.json](../../../../glyphs.json).

The eight default-only concepts are paragraph, heading, list-bulleted,
list-numbered, quote, code-block, table and image. The concrete task leaf
names list-bulleted/list-numbered resolve the earlier inventory's proposed
unordered-list/ordered-list shorthand. No underlying block support or
feature behavior is implied by a menu glyph. Each original shape has exact
construction reasoning, assistance, author, digest, scope and fixed
direction policy in the source record. No external paths/font outlines
or icon family were imported or traced.

## Actual visual comparison

| Light actual browser | Dark actual browser |
| --- | --- |
| [DPR 1](board-light-dpr1.png) | [DPR 1](board-dark-dpr1.png) |
| [DPR 2](board-light-dpr2.png) | [DPR 2](board-dark-dpr2.png) |

Real sandboxed Chromium 156.0.8078.159, Playwright 1.62.0, Pillow 13.0.0
and pinned Bun 1.5.0+9749a871a. Actual 16, 20, 24 CSS px and DPR1/2, two
themes and four static normal/hover-color/pressed-color/inverse-color
samples, 384 observed rows and 288 designated pair comparisons. These
are native-size original SVG samples in named host buttons with the SVG
decorative/hidden and non-focusable, not a shipped menu or app selection
implementation. Read the [exact losslessly compressed browser receipt](render-receipt.json.gz)
for actual computed paint, contrast, physical crop, bounds/counts and
mask identities, no network and no page errors. The enlarged diagnostic
[geometry image](geometry-240px.png) is for bounds only, not native-size
readability.

| Original concept | Actual inclusive painted geometry support x0, y0, x1, y1 |
| --- | --- |
| Paragraph | 30, 40, 209, 209 |
| Heading | 50, 40, 189, 199 |
| Bulleted list | 25, 30, 209, 209 |
| Numbered list | 30, 25, 209, 209 |
| Quote | 30, 60, 210, 179 |
| Code block | 20, 30, 219, 209 |
| Table | 20, 30, 219, 209 |
| Image | 20, 20, 219, 219 |

The actual stroke style and safe two-unit outer aperture match the
original grammar. Paragraph's offset rails and open H contrast with
the framed code angle and grid; numbered hand-drawn 1/2 shapes
with two rails differ from the three separate bullet discs. A paired
open quote hook differs from the cell grid; the compact sun and
mountain ridge differ from both code and table. Review with explicit
host control labels, not color alone. Independent DOC (doc_status)
inspected all four actual light/dark/DPR boards and the enlarged geometry;
compact distinctions persist in each static state. DOC independently
recomputed all 384 actual crop masks, bounds and counts, verified the eight
strict geometry apertures, all five final PNG byte pins and all 16 prior
immutable registry entries/assets. This is scoped actual original source
and optical review, not general recognition certification. Source and browser comparison
do not establish device/screen-reader or full editor behavior.

## Actual individual-import output contrast

The test-only procedure builds a private external synthetic consumer
from the eight exact admitted source files. Only two are explicitly
imported using the pinned Bun text loader, paragraph and quote, and
the actual bundle is packed into a private local tarball with the
package manifest and one JS output. The exact archived JS is executed
to observe the original source strings. No source package registration,
export map, distributed package, actual icon runtime renderer or
production tree-shaking qualification is introduced. The production
per-glyph entrypoint task is [ICON-009](https://github.com/Astraive/Solace/issues/216).

| Actual run | Bundle | Tarball | Selected-only audit |
| --- | ---: | ---: | --- |
| Selected paragraph/quote | 727 B | 534 B | Pass: only the two required source imports |
| Eager calibration of all eight | 3037 B | 919 B | Refused: `unused-source-in-output` |

The [actual pack receipt](pack-receipt.json) contains the raw compiler
graphs, exact artifact hashes, observed runtime source digests and
actual exit results for each build, pack and execution. The
[actual selected graph](selected-graph.json) and
[actual selected output](selected-observed.json) confirm that the other
six glyphs are absent, not just unreferenced at a public API. The
[eager graph](eager-calibration-graph.json) and
[eager output](eager-calibration-observed.json) deliberately load all
eight and prove that this verifier detects extra assets. The negative
is not a product artifact or an accepted source output. Both use
`--ignore-scripts`, no external package dependency or installation
and no shared lock alteration. The reproducible fixture's actual
tarball hashes are recorded, not published as a distribution.

The [earlier actual pack failure](prior-pack-failure.json) is retained:
the pinned Bun rejects a pack attempt with destination and filename
simultaneously. The successful earlier build also demonstrated
the actual metafile's output basename `./index.js`. Correct the command
to destination-only and inspect the physical dist/index.js separately;
do not replace the failed receipt. After correction the final actual
selected and eager bundle/graph/archive bytes match the separately
recorded earlier actual successful preview. Independent DOC rechecked
the complete actual graph, archive regular-file inventory, exact executed
original source bytes and selected-only eager refusal, and found no source
or scope drift.

## Reproduce

With the verified exact Bun/Chromium/Python environment and clean
reviewed source checkout, use fresh external output directories:

```sh
python3 -B packages/icons/tests/visual/test_pack_picker_consumer.py
bun test --check packages/icons/tests
python3 -B packages/icons/tests/pack-picker-consumer.py \
  --bun-executable "$BUN" --receipt-dir "$PACK_RECEIPT"
python3 -B packages/icons/tests/render-glyph-board.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --suite packages/icons/tests/visual/block-picker.json \
  --receipt-dir "$BROWSER_RECEIPT"
```

This proves the eight new original fixed glyphs and scoped actual
browser/selected-import contrasts; desktop WebView, other browsers and
native/device accessibility, underlying block features, general public
individual exports, package release/licensing and any product rendering
or editing operation are not qualified.
