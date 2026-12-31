# ICON-009: Local per-glyph icon entrypoints

## Private package and build contract

The private dependency-free `solace-icons` workspace member has exactly 30
explicit named per-glyph entrypoints, one for each currently admitted default
original. It has no root export, wildcard, eager barrel, renderer framework,
external icon assets or public arbitrary-markup entry. The generated manifest
and 64 dist roles are deterministic: 30 small individual render modules and
30 individually usable type declarations, plus one shared inert compiled
runtime and its three declaration roles. The original catalog validator admits
the complete source inventory, provenance, exact source bytes/digests and
shared grammar before generation. Each generated module binds only its own
original literal through the same finite grammar and native instance renderer.
It exposes the bound `render` value, never the raw parser or an editable SVG
source. Private package subpaths are refused by the declared export map; this
is not a security sandbox for a host that already controls local files.

The [source manifest](../../../package.json) is exactly the generated package
manifest plus three fixed local build/check/test scripts. There are no package
or peer dependencies and no prepack/install lifecycle script. `build` explicitly
creates a complete external stage, checks the canonical owned source manifest
as a bounded ordinary regular file, verifies the exact generated manifest and
roles, and activates only its ignored, untracked `dist` when absent. An existing
byte-identical complete directory is a no-op. Changed, extra (including empty
dir), missing, linked or tracked output refuses without deleting or replacing
it. Only the build's own temporary stage is cleaned. The actual owner manifest
is checked again across generation. This is a trusted serialized local build,
not a no-clobber guarantee against hostile concurrent filesystem writers.

The root pinned Bun offline registration adds only the icon workspace
name/version record and local workspace link, exactly six lines; every prior
lock byte/resolution, external registry row and root manifest is unchanged.
Expected and actual lock: 3,477 bytes, SHA-256
`cb1ddba46aaff304d3dbb3745d46a9c77dce05c45f6169c374927a7935912934`, from
3,326 bytes `2096a41173fc20fb06d95ad0f93bd9395f64083cf924c82ac18977f74adb8f57`.
No generated dist is tracked. Direct named package-self-reference from the
owning package has actual strict/runtime proof after the explicit build.
A separate root test location without a declared `solace-icons` dependency
actually refused the same import with TS2307 (and secondary inference errors),
correctly: isolated Bun does not create an undeclared root dependency. No alias,
paths mapping or root dependency was fabricated to pass. A standalone external
consumer below explicitly declares the local packed dependency and independently
qualifies the actual entrypoint resolution.

## Actual fresh measured qualification

The final current measured revision is
`33a34025597fb7661cad2619a619061ab08ebe22`, exact tree
`9bb3ac5934b9f2e21b7f0ebd13eb5c162ad53af5`, on actual accepted normal main
`bea21f5239a28506152764409e10ec9093f5b893`. The old four staged source slices
are exactly restacked; staged observations stay separately attributed. The
new source manifest, safe workspace helper, tests and lock are not retroactively
claimed by either earlier staged receipt. The later packet is evidence-only.

- Fresh pinned offline Bun 1.5.0, root freeze, cache inventory 2,822 entries,
  root lock and source unchanged during the run; actual manifest-declared
  workspace graph seven members, three edges, zero violations. This is a
  declared graph, not a full product or runtime dependency qualification.
- Fresh workspace build activated exactly 64 roles; an independent same-byte
  repeat returned unchanged, and the explicit package-context named import
  passed the strict ES-only compiler (257 checked files) and rendered the
  exact two original undo paths with a trusted recording factory. Icon tests
  67/67, 776 expectations; strict icon project 266 files; bootstrap 17/17,
  125 expectations; hook tests 19; scoped pure installer/graph audit 4/4
  and declared workspace contrast tests 7/7. The source manifest path guard
  red/green and disposable no-replace destination contrasts are separate.
- Two fresh external artifact builds produced exactly 65 regular files each,
  and two actual local Bun pack archives were byte-identical, each 8,565 bytes
  SHA-256 `731c02d067f029c5a99f07ad2fed30b915c217799adb2fcba9585924b6bc7acc`.
  Clean standalone offline frozen local archive install has the exact 65
  archive members plus the specific Bun installer-only regular `.bun-tag`
  containing the archive's actual SHA-512 SRI. Its 435-byte consumer lock
  is unchanged. This archive-only consumer has no workspace-source fallback.
- The actual strict standalone named import passed. Six actual type diagnostic
  lines refused omitted meaningful name, decorative name, unknown size, root,
  unknown glyph and private raw implementation imports. Three actual runtime
  named-package import refusals likewise rejected root, unknown and internal
  subpaths. No registry operation is involved.

| Actual minified browser bundle | Bytes | Actual inputs | Glyph inputs | Selected undo audit |
| --- | ---: | ---: | ---: | --- |
| Selected named undo import | 7,519 | 3 | 1 | Pass |
| Disposable deliberately eager all-glyph control | 17,188 | 33 | 30 | Fail: 29 extra glyphs |

Both actual outputs had exactly one output module, nonzero contributions
from all observed inputs, no output imports, and no React, Phosphor or sibling
entry in the selected graph. The selected inputs are the consumer, undo and
shared runtime only. The eager control is a different synthetic fixture which
actually uses and draws all 30 glyphs; the same selected audit refuses it, and
a separate complete-graph audit confirms its intended all-30 materialization.
The reported byte sizes describe these particular local emitted bundles, not
an app-size or performance guarantee. The [actual selected](selected-metafile.json)
and [eager](eager-metafile.json.gz) compiler graphs and bundle digests are pinned.
The local test archives and generated consumer bundles are identified by hash;
they are not distributed here as an independently published package.

In actual sandboxed pinned Chromium 156.0.8078.159, the selected installed
bundle created two independent native undo SVG instances (one decorative
inside an independently named native button, one meaningful standalone);
ordered exact paths, 16/24 dimensions, literal attributes, currentColor,
actual accessibility image inventory (only one named image) and native Tab
focus on the named host were observed. The disposable eager control actually
rendered all 30 named native glyphs/AX images. All 32 actual DOM rows matched
original source geometry. No requests/page/console errors. This scope is
original synthetic isolated host only, not device, desktop WebView, physical
assistive-technology speech, editor product, or release. Missing browser and
optimized Python are genuine actual exit 4 Not run controls with no launch.

## Earlier distinct staged outcomes and retention

The first external staged attempt `0dae025e9f34f37d237c04580003f0dddce7b132`
actually generated and packed the archive and completed standalone frozen
install, then failed the strict installed inventory because it contained the
Bun installer-created SRI tag in addition to the 65 true archive members.
The early actual receipt is kept distinctly as Fail, never relabeled. The
narrow exact-tag correction at `369ca50c5168b32b0b5f281a0154853551a6e844`
actually passed the staged browser/consumer test. The current final revision
separately executed a fresh full local workspace + external packed proof.
Current generated archive/bundle and observed native semantic results match the
prior staged actual bytes/observations; neither previous run is credited as a
current source execution. The private source-workspace registration tests
also retain actual pre-registration missing entry and registered-but-undeclared
root import refusals, actual narrow helper/manifest guard red controls, and
actual corrected green. Existing exact artifact/catalog/renderer source bytes
have not been altered. Earlier raw logs containing incidental local absolute
paths are not published; their exact original hashes and extents remain pinned
with that explicit retention limitation.

Read [qualification-v1.json](qualification-v1.json) for exact measured source,
artifact/role, lock, raw receipt, compiler graph, tool, independent review and
retained observation pins. Current and staged raw receipt gzip files and
verification-log map are lossless deterministic gzip; member raw SHA/extent
remain separate. The later metadata commit changes no measured executable,
fixture, source package manifest or lock.

## Reproduce local scope

Use exact reviewed source, pinned Bun, verified Chromium and an interpreter
with Playwright 1.62.0. Use a fresh isolated checkout with a verified local
frozen cache and new absent external receipt directory. Do not disable the
sandbox, substitute a simulator or publish an archive. The package is private.

```sh
"$BUN" install --frozen-lockfile --offline --ignore-scripts
"$BUN" --cwd packages/icons run build
"$BUN" --cwd packages/icons run build
"$BUN" check --no-script -p packages/icons/consumer-proof/workspace-tsconfig.json
"$BUN" packages/icons/consumer-proof/workspace-consumer.ts
"$BUN" --cwd packages/icons run test
"$PYTHON_WITH_PLAYWRIGHT" -B tests/consumers/icon-single/run-consumer.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_EXTERNAL_RECEIPT_DIR"
```

Extract the exact current raw receipt for an archival audit:

```sh
gzip -dc current-consumer-receipt.json.gz > "$EXACT_RAW_BROWSER_RECEIPT"
```
