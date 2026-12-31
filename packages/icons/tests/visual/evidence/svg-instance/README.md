# ICON-008: Instance-safe original glyph wrappers

## Exact source and scope

The framework-neutral internal instance wrapper consumes an immutable opaque
definition issued by the same bounded flat SVG grammar used by the existing
ICON-002 validator. The original numeric/path/geometry checks and fatal UTF-8
handling are shared, not rewritten or supplemented with a second sanitizer.
Catalog admission still checks source path, exact bytes/digest, variant and
provenance separately; the grammar token does not authenticate provenance.
This is not a general SVG sanitizer or sandbox.

The internal `renderSvg` accepts a trusted host document/factory and a
genuine definition, never a raw SVG string or arbitrary host attributes.
It constructs a fresh root and children with `createElementNS`, using only
admitted attributes. Width and height use one of 16/20/24; the outline
or fill inherits currentColor according to the source. It needs no global
document, React, full catalog import, generated ID, title or innerHTML.

The typed options are a closed union. Decorative mode takes no name and
sets `aria-hidden=true` and `focusable=false`. Meaningful mode requires a
nonblank bounded host label and exposes native `role=img`, literal
`aria-label` and `focusable=false`. No SVG is a Tab stop. Decorative graphics
are for already named controls; meaningful standalone graphics are separately
named, not another control. Invalid options and copied, fabricated or
raw-string tokens refuse before any native node creation. This is a trusted
host interface, not a public arbitrary-document security boundary or a
permanent renderer API. Per-glyph public exports and packing belong to
ICON-009.

The final freshly measured recovery source was
`32c236fed556e5014ffbc19c5e876c841b50c809`, exact tree
`e7b5bcaf6c986496a1810612e547325cf8495c42`, on accepted UI-005 normal
merge `88775e70f9efc6a81a045e1b359f6d3ad3ed9f8d`. The original local
source had been measured on December 30; its workspace and original
raw evidence were lost during the environment reset. All five historical
source trees were reconstructed from exact retained source and independently
matched, including the final tree. The new commit identity is intentionally
different. This guide and evidence use the new actual execution, never
relabel the old receipt. See [qualification](qualification-v1.json) and
[historical observations](historical-observations.json) for the distinct
source mapping, old dispositions and available original digest identities.

The [registry](../../../../glyphs.json) preserves all 30 exact accepted
records and SVG bytes. The independent [original fixture expectations](../../../../../../tests/fixtures/icons/svg-instance-v1/expectations-v1.json)
pin two existing original assets, `undo` and `warning`; no new art, user
document, editor command, external asset or dependency is introduced.
Root Bun/Cargo locks and package manifests are unchanged. Evidence-only
metadata is separate from the measured source.

## Fresh actual local browser evidence

A single actual browser-target Bun bundle built five inputs: two exact
admitted original SVGs, the shared pure grammar, the instance wrapper
and the test-only host fixture. The observed 15,516-byte output is one
module with zero output imports ([actual graph](metafile.json)). Its hash
and the graph hash match the recorded historical artifact identities.
The exact original build stdout is separately retained as lossless gzip
([build log](build.log.gz)).
No framework, vendor UI, complete catalog or engine enters this bundle.
The fixture uses native named host buttons, not a product React
button or editor.

Eight genuine sandboxed Chromium contexts cover light/dark monochrome
themes, DPR 1/2, ordinary and active forced colors, actual zoom 1.
Each has six native SVG instances at 16/20/24 CSS px: three decorative
inside independently named buttons and three meaningful standalone
graphics. The final new receipt records 48 initial real instances and
48 post-update observations, exact original geometry/namespace, inherited
paint, dimensions, role/name and unique host IDs. No SVG has an ID,
title or focusability. All eight PNG files are unmodified screenshots
from this fresh actual run; independent reviewers examined native-size
geometry and the actual paint crop evidence.

Actual exact Playwright role/name counts and full Chromium CDP
accessibility-tree observations expose exactly three named nonignored
images in each context before and after host update (24 + 24); no
decorative graphics are exposed. The literal name `History <before> & draft`
does not create a DOM element. The colon label `Warning: Local review`
likewise remains literal. Actual keyboard Tab produced 40 focused
native-button observations, never an SVG. Enter/Space/pointer produced
24 trusted local synthetic named-host button events; interacting with
a standalone graphic added none. The fixture's inert event ledger is
not a real command or application action. Replacing one selected icon
with a fresh size and explicit host inverse paint leaves all unrelated
instance geometry/name/paint observations unchanged.

The 56 actual runtime option/token refusal cases record zero native
node creations. The strict type project verifies negative contrasts for
missing meaningful labels, decorative names, undeclared sizes and raw
markup. Actual initial shape foreground/background ratio was at least
17.320238625461315:1. Forced contexts report active system
ButtonText/ButtonFace or CanvasText/Canvas at 21:1 and visible native
keyboard focus. No forced-color adjustment is disabled. The browser
made no network requests, no page errors and no console messages.
This is scoped actual accessibility-tree/native interaction evidence,
not physical assistive-technology speech or general accessibility.

## Historical controls, not reconstructed raw evidence

The earlier December 30 real runs exposed three distinct fixture issues:
the pinned Bun CLI separate metafile argument prevented launch (Not run);
the browser did observe the exact three names but a colon made its
Playwright YAML snapshot quote the scalar, defeating a brittle prefix
check (Fail); native default heading margins of 17.43px placed glyphs at
fractional y origins, defeating the strict integral pixel crop (Fail).
The accepted corrections are confined to the test procedure: correct
Bun CLI equals syntax, retain exact snapshots and independently inspect
the actual CDP image inventory, then explicitly integer-align fixture
heading/body line heights and margins. The original glyph geometry,
renderer, role/name requirement, strict crop and catalog never changed.
The historical diagnostic observations and available hashes are retained
as notes only because their raw files are no longer available. No raw
failure receipt or screenshot was invented or reattributed; the fresh
final actual Pass, missing-browser/optimized prerequisite refusals and
source checks measured on the recovered commit are archived exactly.

## Reproduce the scoped fixture

Use the exact reviewed source, pinned Bun 1.5.0+9749a871a, verified
Chromium headless shell 156.0.8078.159, and an interpreter with
Playwright 1.62.0 and Pillow 13.0.0. Use a new absent external receipt
directory with an existing parent. Do not disable the browser sandbox
or substitute a simulator.

```sh
"$BUN" packages/icons/scripts/validate-glyphs.ts
"$BUN" test --check packages/icons/tests/svg-accessibility.test.ts
"$BUN" check --no-script -p packages/icons/tsconfig.json
"$BUN" check --no-script -p tests/browser/icons/tsconfig.svg-instance.json
"$PYTHON_WITH_PLAYWRIGHT" -B tests/browser/icons/run-svg-instance-browser.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_EXTERNAL_RECEIPT_DIR"
```

The final complete actual raw receipt is stored as deterministic lossless
gzip. From this evidence directory:

```sh
gzip -dc svg-instance-receipt.json.gz > "$EXACT_RAW_BROWSER_RECEIPT"
```

Fresh scoped static checks passed: offline frozen Bun/unchanged locks,
60/60 icon tests (492 expect calls), strict ES-only 262 files, separate
DOM fixture compiler 257 files, bootstrap 17/17 (125 expect calls),
canonical registry, root workspace, repository and pinned offline
manifest graph. Actual missing-browser and optimized-Python controls
refused before execution (Not run). Broader workspace runtime, desktop
WebView, device/browser targets other than declared local Chromium and
physical assistive technology remain Not run. No package distribution,
licence, product renderer or release decision.
