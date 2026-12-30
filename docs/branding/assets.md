# Brand asset inventory

This inventory starts from the original individually archived artwork, not regenerated approximations. Each listed source size and SHA-256 was read from the authorized original file; dimensions were read from the SVG viewBox / PNG header. Original files are placed at `assets/logo/<original filename>`. Generated raster derivatives and favicon files are recorded in [`assets/branding/asset-manifest.json`](../../assets/branding/asset-manifest.json). The original source and derivative rows have distinct kinds, exact paths, dimensions, byte lengths and SHA-256; derivative rows identify the source.

## Original logo artwork

| Original file | Dimensions / viewBox extent | Bytes | SHA-256 |
| --- | ---: | ---: | --- |
| `solace-logo.svg` | 1273 × 312 | 8,351 | `470921dda760f7c9d30202f1ff6e426d220ff91c010b7737cebefc2417864a87` |
| `solace-symbol.svg` | 340 × 312 | 412 | `bb1af88240ee9b123d8aeb7c46a0f63d4dd21e0241b77ccdab49d775add35e2f` |
| `solace-wordmark.svg` | 852 × 242 | 7,993 | `aa77d934dc44e543c80d7c158cf840b275b848480151ea80ac1d43647d6fe8d1` |
| `solace-sdk.svg` | 1586 × 312 | 9,996 | `21304ea7e71d8dfbef98bdcfe7d24981bc1d95a394461f4579fbbae7edce48a5` |
| `solace-logo.png` | 4096 × 1004 | 149,120 | `d65a03a77d78598d0160d700ce3a6d9872a461f285b984345e10ef16b657530e` |
| `solace-symbol.png` | 2048 × 1879 | 74,615 | `2e956f76270524a5898af157dc9e51491fddb4104b11b9f5db60bab4fb6dcc45` |
| `solace-wordmark.png` | 4096 × 1163 | 170,297 | `e425e738a4c999d86f93343a67d9045199718c9baa88a1924c6c72a077078bb2` |
| `solace-sdk.png` | 4096 × 806 | 139,108 | `ee3bc0c40c9616bd6945f9803140c442d21cb979e796375da98845eb15a70353` |

The four SVGs contain outlined paths using the approved brand colors, not live font text or external image references. The original logo, wordmark and SDK PNGs have a 4096-pixel longest edge; the original symbol PNG is 2048 × 1879. A new 4096-long-edge symbol, scaled display PNG or square favicon is a **derivative rendered from the original vector**, not another original archived raster.

## Derived assets

The scoped raster set contains each of `solace-logo`, `solace-symbol`, `solace-wordmark` and `solace-sdk` at longest-edge sizes 256, 512, 1024, 2048, 3840 and 4096 pixels (`assets/logo/raster/<variant>-<edge>.png`), retaining intrinsic ratio and transparent background. The separate favicon set uses `assets/branding/favicon.svg`, `favicon.ico`, `favicon-{16,32,48,64,128,256}.png` and `favicon.png` (the exact 32 × 32 PNG alias). Favicon variants center the original two unaltered symbol paths on a square 364-unit SVG canvas with transparent padding. The ICO contains six matching embedded raster sizes. Each derivative's path, source digest, renderer/version, dimensions, file size and SHA-256 is recorded in the asset manifest. Use transparent padding for square favicons, no geometry redesign, and check actual dimensions and transparent bounds. Every format included must open/decode successfully. Keep original source bytes available for fidelity comparisons; an alias or repeated archive packaging is not another unique artwork.

The longest-edge 4096 raster dimensions are 4096 × 1004 (logo), 4096 × 3759 (symbol), 4096 × 1163 (wordmark) and 4096 × 806 (SDK). The generated raster set used Inkscape 1.4 (e7c3feb100), with Pillow 13.0.0 for ICO encoding. The current 41 asset records (4 original SVG, 4 original PNG, 24 scaled PNG and 9 favicon outputs including the alias) are 2,335,958 bytes in total. The manifest SHA-256 is `c2f171fc8eb6adf3f75e0511e8e5654f572a48ca055a5bf221949cd79828d0af`. Independent preparation readback verified all 41 exact manifest paths, file lengths and hashes, PNG dimensions and transparency and all six actual ICO sizes. The integrated candidate's 41 file lengths and hashes and exact manifest were independently rechecked.

## Font source and historical archive

The owner archive lists the original `Solace-Serif-Font-Source-Kit.zip` (11,165 bytes) as font-production engineering material, not a complete glyph geometry export or compiled family. Its full archive member extraction has not been independently established in this inventory. Its original source README is 4,883 bytes, SHA-256 `acac73c1e13082de36b9448f702341bff48213d9da446a3920888764082322cd`; the original standalone exporter UI is 932 bytes, SHA-256 `65ded66b085c696b965757132340b76f44074a85d10ff198ff340010782672eb`. Proposed OFL text is 4,328 bytes, SHA-256 `e3e6472fd471686548c7623a0d62a36e66a0c8d68c414d125e9ecd7e9ef51698`; the proposed license remains a draft, not an authorized license grant. The individually accessible original source documentation and exporter UI were read and verified; this does not establish retrieval of every build-script/archive member. See [typography](typography.md) for the source/tooling limitations.

A separate [outline source capture](../../assets/font/solace/README.md) preserves the actual 179 regular and 359 extended glyph cells and 1,130 paths in deterministic gzip JSON. Its [manifest](../../assets/font/solace/source-manifest.json) records both compressed and uncompressed hashes and scope. The exact source-kit ZIP and compiler remain unavailable; the included archival README is explicitly redacted and is not a runnable build. The data-only capture does not add compiled fonts or an operative license.

The old ten-image brand concepts archive is historical exploration only; exclude it from the active approval set and do not add it as production logo/artwork. Native .fig source, board raster exports and full compiled fonts are not among the available originals; use the authorized live Figma source instead. Do not substitute generated approximations to fill missing source assets.

## Acceptance and maintenance

The owner-approved original source and derived output identities must be checked against local repository bytes and exact image decoding. SVG source checks should assert intended geometry/viewBox/fills, no unexpected external references, and actual responsive raster comparison. Verify file inventory, size/dimensions, exact digests and deterministic rendering pipeline; check favicon square sizes and visible original symbol with transparency. Preserve source/derivative distinctions in later revisions. This is branding artifact verification, not a product/target support qualification or broad licensing decision.
