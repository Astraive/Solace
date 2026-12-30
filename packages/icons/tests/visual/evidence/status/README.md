# ICON-007: Original monochrome status and confirmation glyphs

## Scope and exact source

The five new default-only sources are original coordinate constructions under the accepted ICON-001 grammar. The stable concepts are `check`, `warning`, `error`, `lock`, and `trash`. All use the same 24 × 24 viewport, inherited `currentColor`, unfilled 2-unit outline and round caps/joins. No third-party glyph, font path, trace, screenshot, logo, external library or brand geometry informed these sources. The host supplies names, state and consequences; no status transition, destructive command, renderer or application behavior is implemented here. The previous original `remove-block` is included only as a neighboring distinction, not modified or treated as trash.

The final clean measured source was `2189a0db55ae09f20b86370b3ded91e025cf074a`, tree `d13e95f162860ae9f4985dd1406ffaa3b11307db`, on actual accepted #164 base `1192b09a0c78e34d3f8f12d77f4e7dad7ae81b53`. The [canonical registry](../../../../glyphs.json) retains all eleven prior accepted records and exact sources; only five new status rows are added. The separate [qualification](qualification-v1.json) pins the actual source, both full raw receipts, screenshots and earlier genuine failures. The actual normal and forced-colors runs on that exact final source both passed. The private preliminary boards were separate actual runtime executions, not substituted for the final measurements; all nine freshly rendered final PNGs match the independently reviewed earlier actual images byte for byte.

## Host meaning and naming

| Concept | Distinct neutral silhouette | Required host cue |
| --- | --- | --- |
| Check | Open unequal-arm completion stroke | Explicit success/completion text, or meaningful action name for a confirmation control. A check is not itself a programmatic checked state. |
| Warning | Broad-apex outlined triangle with alert rail and dot | State/meaning and actionable caution text. Do not communicate severity only by color or punctuation. |
| Error | Eight-sided outline with crossed diagonals | Explicit error text and corrective information, rather than reusing warning color alone. |
| Lock | Closed shackle above an outlined body and short key rail | Name the actual restriction (e.g. Read-only). Do not substitute a lock shape for disabled/unavailable or permissions state. |
| Trash | Separate lid, handle and tapered bin | Name the destructive action and affected object (e.g. Move page to Trash); not the existing remove-block affordance. No operation is executed by this fixture. |

Pair host labels with the graphic. A visual icon in an already named control is decorative with `aria-hidden="true"`, `focusable="false"`, no embedded source accessible name and no separate focus. The ordinary comparison uses named controls with labels; the forced-colors fixture uses visible text inside each button and checks actual accessible trees/real Tab focus. A meaningful standalone graphic must instead obtain its accessible name on the host: two actual otherwise identical warning-graphic examples use `role="img"`, one named Warning and one left deliberately unnamed. The real accessibility snapshot differs, and the independent fixture review **rejects the unnamed sample**. The refusal is a fixture review disposition, not an implemented production component or browser rejection. No screen-reader/assistive-technology or shipped accessibility conformance claim is made.

## Visual and geometric procedure

The actual board fixture compares original outlines in the same foreground/background color roles at 16, 20 and 24 CSS px, light/dark, effective DPR 1 and 2, static normal/hover/pressed/inverse color samples. The six entries include the previously admitted remove-block neighbor solely for comparison. All 11 registered pair comparisons check distinct actual masks rather than relying on hue. Image masks alone do not prove recognizability; independently inspect each native-scale PNG.

| Actual normal boards | Actual forced-colors boards |
| --- | --- |
| [Light DPR 1](board-light-dpr1.png) | [Light DPR 1](forced-light-dpr1.png) |
| [Light DPR 2](board-light-dpr2.png) | [Light DPR 2](forced-light-dpr2.png) |
| [Dark DPR 1](board-dark-dpr1.png) | [Dark DPR 1](forced-dark-dpr1.png) |
| [Dark DPR 2](board-dark-dpr2.png) | [Dark DPR 2](forced-dark-dpr2.png) |

See the actual PNGs at their captured dimensions, not enlarged for apparent compact legibility. Normal boards are 744 × 520 and 1488 × 1040 device px; forced-color boards are 744 × 350 and 1488 × 700 device px. The four normal boards contain 288 sampled icons (6 neighboring concepts × 3 sizes × 4 static state colors × 4 theme/DPR contexts), 528 paired mask differences, with minimum verified adjacent-pair contrast 9.36314:1. Four forced-color contexts contain 72 samples and 132 distinct paired masks. Genuine system colors were observed as black on white for light and white on black for dark, contrast 21:1; these actual system choices are not prescribed for other platform palettes. All 72 actual Tab focus transitions in the isolated hosts reached the expected named buttons; the decorative source SVGs were hidden and non-focusable. In each forced context the actual browser accessibility snapshot of the named meaningful host was `- img "Warning"`, versus `- img` for the otherwise equivalent unnamed host. The fixture review rejected the latter with `missing-meaningful-host-name`. No network requests/page errors in the local normal boards or forced hosts, and no console errors in the forced hosts.

The [enlarged geometry diagnostic](geometry-240px.png) is **not** a compact-size witness. At 240 device px (10 pixels per source unit), the exact inclusive observed non-background bounds of all six are:

| Concept | x0, y0, x1, y1 |
| --- | --- |
| Check | 35, 50, 209, 184 |
| Warning revision 2 | 22, 20, 217, 219 |
| Error | 30, 30, 209, 209 |
| Lock | 40, 25, 199, 219 |
| Trash | 30, 20, 209, 219 |
| Accepted remove-block neighbor | 20, 40, 219, 199 |

The five original sources use these clearance constructions:

- Check: open single continuous line, no unrelated painted elements; stroke envelope within x/y2..22.
- Warning revision 2: broad 2-unit apex and symmetrically inset feet x3.2/20.8, base y21. Rail ends y13 and dot y17, and dot-to-base spacing is 4 centerline units → 2 painted clearance. Distance from nearest sloped side to top rail is 80.4/√384.84 ≈ 4.0985 centerline units, >2 painted clearance. Original revision 1 actually failed strict raster aperture on two faint right edge pixels at x220; no tolerance relaxed. Retain that rejected source/receipt/geometry diagnostic separately.
- Error: octagonal clipped corners and two intentionally crossed diagonals; nearest bevel-to-mark centerline distance 6/√2 ≈ 4.243, >2 painted clearance. Its perimeter meaning and mark also differ from the open check and warning triangle.
- Lock: deliberately joined shackle/body with symmetric closed silhouette and inner clear cavity; center rail y15..17 has four centerline units to body y11/21, two painted clear units. It is not an unavailable-control indicator by itself.
- Trash: lid and handle/body deliberate contacts; coherent open bin with inward-leaning sides and inner rail y12..17; four centerline units to lid y8/bottom21, two painted clear units. Visually and semantically separate from boxed minus/remove-block.

In genuine forced-colors browser contexts the host uses system `ButtonText` / `ButtonFace`, `Canvas` / `CanvasText` and the user agent's default adjustment. The actual system colors/ratio are observed, not prescribed grayscale choices. The SVG's user-agent default `preserve-parent-color` inherits the already adjusted parent (auto), not a disabled adjustment; the initial actual verifier requiring SVG auto was wrong and was corrected narrowly. Both root and every actual drawable are still required to paint inherited observed system foreground with fill none, stroke width 2, and no disabled adjustment. All samples use equal system foreground/background within each context; actual contrast, rendered support, labels and genuine Tab order are separately observed. The deliberate missing meaningful name remains a rejection in every forced context. This is a static isolated host test, not a general accessibility qualification or device platform claim.

## Genuine earlier refusals and independent disposition

The [first actual normal aperture failure](prior-warning-aperture-failure.json) from source `8b321da` used the [rejected original warning revision 1](rejected-warning-r1.svg), not an admitted catalog source. Its [actual geometric PNG](rejected-warning-r1-geometry.png) contained two faint painted pixels (RGB 253 gray against white) at x=220, y=209/210, beyond the strict inclusive x/y 20..219 aperture. The rejected warning support measured [20,20,220,219]. Inset revision 2 passed without relaxation; no other shape was changed. Preserve that true refusal and its source version rather than pretending the first candidate passed.

The [first actual forced-color verifier failure](prior-forced-adjustment-failure.json) from source `9cde0c1` underreported `browserExecuted` in its old failure receipt because evaluation of the context list occurred before recording that field. The browser did run; the actual failure was an incorrect fixture assertion that SVG UA adjustment must compute to `auto`. A real diagnostic showed `preserve-parent-color` on SVG with actual adjusted system foreground inherited from its parent. The corrected source requires the parent `auto`, accepts only the UA defaults `auto`/`preserve-parent-color` in SVG, checks every actual drawable and rejects disabling adjustment. This is not a browser/tool prerequisite refusal. Both corrected current raw receipts are separate real executions with exact scope.

Independent QA source geometry review and independent Integration optical review considered the original paths and actual native-size normal/forced samples. The prior optical review observed that the compact outlines and their intended concepts remain distinct on monochrome/inverse/system color surfaces: open check, distinct triangular alert, enclosed octagonal cross, closed lock, and tapered lidded bin versus framed minus. The fresh final current nine PNGs were independently byte-compared to that reviewed set, with exact actual current receipts, so no prior runtime was relabeled. Independent QA also recomputed all six strict geometry bounds/pixel counts from the actual final PNG, verified each genuine named/unnamed role observation and actual Tab row, and confirmed canonical registry and source preservation. Actual per-sample pixel differences support that scoped visual disposition, not a general recognition guarantee.

## Reproduce exact scoped fixtures

From the exact reviewed source, frozen pinned Bun and verified genuine local Chromium/Playwright/Pillow environment, set `BUN`, `BROWSER_EXECUTABLE`, `PYTHON_WITH_PLAYWRIGHT`, and two fresh external receipt directories. Then run:

```sh
"$BUN" packages/icons/scripts/validate-glyphs.ts
"$BUN" test --check packages/icons/tests/status-glyphs.test.ts
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/visual/test_status_forced_colors.py
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/render-glyph-board.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --suite packages/icons/tests/visual/status.json --receipt-dir "$NORMAL_RECEIPT_DIR"
"$PYTHON_WITH_PLAYWRIGHT" -B packages/icons/tests/run-status-forced-colors.py \
  --bun-executable "$BUN" --browser-executable "$BROWSER_EXECUTABLE" \
  --suite packages/icons/tests/visual/status.json --receipt-dir "$FORCED_RECEIPT_DIR"
```

Use the exact reviewed tool versions and local artifact prerequisites in the source guide; the system Python is not assumed to have the required verified modules. Never disable the browser sandbox or substitute a simulated target. Missing or mismatched exact browser prerequisite is Not run, distinct from actual runtime refusal. Desktop WebView and assistive technology are Not run. No public release/package support or asset license decision is claimed by this drawing issue.

The two full actual receipt JSON files are stored as deterministic, lossless gzip archives to keep the exact observations compact. From this directory they decompress to the original complete bytes, independently pinned in `qualification-v1.json`:

```sh
gzip -dc render-receipt.json.gz > "$NORMAL_RAW_RECEIPT"
gzip -dc status-forced-colors-receipt.json.gz > "$FORCED_RAW_RECEIPT"
```

Actual scoped strict icon tests (55/55, 332 expect calls), separately pure review-guard tests (3/3), frozen install, strict icon types and repository checks passed. The broader workspace/browser product suite was not run for this drawing slice. Actual browser identity was the verified Chromium headless shell 156.0.8078.159 executable, real sandbox, Playwright 1.62.0, Pillow 13.0.0 and pinned Bun 1.5.0+9749a871a on Linux. These are observed tools/targets, not a supported-device or release list.
