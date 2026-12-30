# Identity and logo usage

## Approved design

Solace's original flat identity uses a two-tone symbol and the custom outlined wordmark. Preserve the original geometry and proportions. Use the full lockup where the name needs to be read, the symbol for compact placements, the wordmark for text-led brand placement, and the SDK lockup only when identifying Solace SDK. The approved source does not require a runtime font to render the outlined logo.

| Variant | Use | Figma source |
| --- | --- | --- |
| Logo (symbol + wordmark) | Primary identity and general brand placement | **Logo assets** |
| Symbol | Compact identification and favicon derivation | Same approved source |
| Wordmark | Name-led lockup without the symbol | Same original source |
| SDK | Explicit SDK identity | Same original source |

Use the outlined SVG wherever possible. Raster derivatives should come from the same vector source, not from reconstructing the outline, substituting a font or enlarging a low-resolution raster. Maintain the intrinsic aspect ratio, preserve transparency, and fit a symbol into a square favicon canvas by adding transparent padding rather than stretching or cropping its artwork. Do not add gradients, bevels, shadows, outlines, ornamental borders, or unapproved colors. Do not recolor the source simply to obtain a dark-mode variant; the dark-surface treatment, safe-area system and numeric minimum display size remain separate design review decisions. A light neutral surface can preserve the original colors; verify legibility in the actual destination and use a text label where the symbol alone is not understandable.

## Original brand palette

| Name | Hex | Source role |
| --- | --- | --- |
| Charcoal | `#45423F` | Dark portion of symbol |
| Warm grey | `#9A9691` | Light portion of symbol |
| Wordmark | `#383532` | Outlined wordmark |
| Soft grey | `#E5E1DC` | Present in SDK lockup and approved brand palette |

These are exact brand values, not a replacement for the separate UI theme, interaction, focus, semantic or accessible contrast tokens. Use them without inventing accent colors or automatically substituting them into product text/control roles. For example, the warm grey has a low luminance contrast against white (approximately 2.94:1); do not assume that brand color alone is adequate for readable UI text or control boundaries. Product target, state and accessibility checks remain necessary. This arithmetic observation is not a WCAG qualification or visual approval of an application.

## Asset fidelity

Vector files are the scalable source artwork. Original PNG exports preserve their provided dimensions (see inventory). Raster exports with a longest edge up to 4096 pixels are useful for high-resolution brand collateral; this is an edge bound, not a requirement to distort every lockup into a 4096 × 2160 or 4096 × 4096 frame. Keep generated raster/favicons visibly faithful to the original geometry and distinguish them from originals in the asset inventory.

No earlier exploratory concept is an approved alternate logo. A new lockup, recolor, modified geometry, trademark claim or font license change requires an explicit owner decision.
