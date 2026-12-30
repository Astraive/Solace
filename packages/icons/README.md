# First-party icon source registry

[ICON-002](https://github.com/Astraive/Solace/issues/162) implements
**static source admission**. Its initial catalog was intentionally
empty. Drawing issues independently create and review source revisions;
neither original brand assets nor any external catalog are glyph inputs.
[ICON-003](https://github.com/Astraive/Solace/issues/163) admits the five
default edit-action sources and separate sandboxed browser-board evidence
below. No package export, product renderer, complete target support,
licence selection or package publication is implied.

## Registry

`glyphs.json` is an immutable-review-friendly registry with schema version
1 and scope `catalog`. `glyphs` is a map keyed by stable lowercase
kebab-case concept. Each concept maps to its existing `default` and
optionally individually approved `heavy` or `filled` variants. A
variant has:

- `source`: exact case-sensitive package-relative `glyphs/<concept>.svg`
  (or `glyphs/<concept>-<variant>.svg` for a non-default variant),
  `revision` (positive safe integer), `bytes` and lowercase `sha256`;
- `provenance`: independently authored origin, responsible actual author,
  creation date, truthful assistance, reviewable construction decisions,
  permitted-use statement, applicable obligations and unresolved rights,
  grammar revision `ICON-001@1`, and concept RTL direction policy;
- a scoped provenance review record. A catalog record requires
  `source-reviewed`, with actual review evidence in `record`. The
  separate `synthetic-fixture` registry accepts `synthetic-source-only`.
  Visual target status stays explicit, including `not-run`.

Source shape validation does not authenticate provenance, infer asset
rights, qualify optical clearance or approve a new drawing. The author
and independent reviewer establish those facts under
[ICON-001 grammar](../../docs/design/icon-grammar.md) and
[originality and provenance](../../docs/design/icon-provenance.md).
Do not add an unreviewed catalog source; unresolved rights hold admission.
The registry output is deterministic, sorted, UTF-8 JSON with a final LF.
Input ordering has no semantic significance; duplicate decoded keys,
concept/variant collisions, and an unregistered source path refuse.

## Deliberately constrained SVG source grammar

Use a single unprefixed SVG root, explicit namespace
`http://www.w3.org/2000/svg`, exact `viewBox="0 0 24 24"` and flat
drawable `path`, `line`, `polyline`, `polygon`, `rect`, `circle`
or `ellipse` elements. Drawables have only their literal finite
geometry attributes. Path commands must be one of M/L/H/V/C/S/Q/T/A/Z
(also lowercase), complete numeric groups with valid arc radii/flags,
and an actual drawing command. Separate numeric values with whitespace
or commas (or a sign for consecutive signed values). This is a constrained
authored-source grammar, not a general SVG parser.

Default and heavy outlines use root `fill="none"`,
`stroke="currentColor"`, respective stroke widths 2 or 2.5, and explicit
standard caps/joins. The filled variant instead uses
`fill="currentColor"` and `stroke="none"` without outline parameters.
Drawables inherit these root values. Source is instance-safe by
construction: no IDs, per-instance/host references, namespace aliases,
CSS/style/classes, URLs, external resources, scripts, filters, text/font
dependencies, groups or nested markup. Reject declarations, entities,
duplicate attributes, unknown elements/attributes and malformed syntax
rather than trying to repair them.

Exact case and regular non-linked files are required under an inspected
local package root. Bounds are 1 MiB manifest, 64 KiB source per variant,
512 concepts, 128 drawables per source and 4,096 numeric/command tokens
per geometry value. There is no evaluation, network request, renderer
or resource resolution. This is not a filesystem sandbox for concurrent
attacker-controlled directories. Passing static syntax/paint checks
does not establish painted aperture, actual legibility, visual clearance
or optical comparability; later drawing and browser/device review owns
those observations.

## Reproduce

From the workspace with pinned Bun and frozen root dependencies:

```sh
bun packages/icons/scripts/validate-glyphs.ts
bun test --check packages/icons/tests/glyph-source.test.ts
bun check --no-script -p packages/icons/tsconfig.json
```

The CLI emits the complete validated manifest to stdout only on success;
a glyph-specific finite refusal exits nonzero and writes no manifest.
The positive original test-only registry under `tests/fixtures` contains
an independently constructed elbow path and circle. Tests compare its
exact static manifest, permuted source order, and separately disposable
synthetic negative inputs. Tests never fetch any referenced resource or
claim actual drawing/readability approval. They cover decoded duplicate
keys, path/case/linked-file and digest/size refusal, missing provenance,
viewport, finite geometry/commands, inherited paint, instance-unsafe or
external/unsupported markup and unregistered files. Do not use the
synthetic fixture as a stock editor glyph.

## Original editing actions (ICON-003)

The five catalog names are `undo`, `redo`, `insert-block`, `remove-block`
and `drag-handle`. The concrete ICON-003 task uses `remove-block` for the
earlier grammar's proposed `remove` shorthand; it is not the distinct
destructive trash action. Paths follow the accepted ICON-002 registry
`glyphs/<concept>.svg`, not the planning-only source layout. The two history
directions are fixed semantics, not blanket RTL navigation mirroring.

Each geometry is independently constructed from its action description on
the 24-unit grammar grid, with the exact source digest, construction notes,
assistance and author recorded in the manifest. The verification fixture
pairs every graphic with a named host button; drag-handle denotes **Move
block**, a meaningful equivalent host action rather than an unlabeled
mouse-only affordance. The fixture doesn't implement editing or keyboard
reordering and no labels are encoded into stock SVG paths.

The shared test-only board consumes only exact validated original default
sources, at actual 16/20/24 CSS px, DPR 1 and 2, normal zoom 1, both UI-001
light/dark colors. It compares static normal, hover-color, pressed-color
and inverse-color host samples, not interactive editor state machines.
The separate 240 px geometry diagnostic checks visible painted support in
the protected two-unit inset, and mutates a disposable copy of the first
drag-handle line to x=0 to prove the clipping refusal. No deliberately bad
source is admitted. Pixel comparison and contrast arithmetic complement
rather than replace independent optical/source review. See
[the exact evidence](tests/visual/evidence/edit-actions/README.md).

Run with the previously verified pinned Bun 1.5.0+9749a871a, the exact reviewed
Chromium headless shell 156.0.8078.159 executable (see the
[build guide](../../docs/guides/build-from-source.md)), Python Playwright
1.62.0 and Pillow 13.0.0. Use a fresh external receipt directory whose
parent exists. No network resources are requested by the board:

```sh
python3 -B packages/icons/tests/visual/test_render_glyph_board.py
bun test --check packages/icons/tests
python3 -B packages/icons/tests/render-glyph-board.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --suite packages/icons/tests/visual/edit-actions.json \
  --receipt-dir "$EXTERNAL_RECEIPT"
```

The visual review records actual Linux Chromium only. Desktop WebView,
other browser/OS/assistive-technology targets and product interaction
remain Not run. Static palette samples are not a shipped accessibility
or complete optical/platform qualification.
