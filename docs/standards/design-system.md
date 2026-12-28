# Monochrome UI and original icons

**Status: agreed direction, not implemented.** The [monorepo plan](../architecture/monorepo-layout.md)
reserves `packages/ui` and `packages/icons`. It does not provide a working
theme, component library, or set of icons yet.

## UI package

See the [semantic token contract](../design/monochrome-token-contract.md)
and [interaction state matrix](../design/interaction-state-matrix.md) for
reviewed design obligations and an isolated version-matched UI SDK probe.

`packages/ui` owns grayscale design tokens and reusable visual and
interaction primitives. Map semantic roles such as canvas, surface, text,
border, focus, and selection to distinct luminance values in light and dark
themes. Keep every Solace-authored UI surface monochrome, including hover,
pressed, error, success, and destructive states. Preserve the colors in
user documents and media; they are content, not app chrome.

Do not rely on a lighter or darker shade to convey meaning by itself. Pair
state with an explicit cue: error text and an error glyph, a visible focus
ring, or a checkmark and accessible selected state. Keep icon-only controls
named, support system forced-colors rather than overriding it, and provide
keyboard and screen-reader behavior for shared primitives.

Use WCAG 2.2 AA [text contrast](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html),
[non-text contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html),
and [non-color state cues](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html)
as acceptance targets. Check token pairs and rendered states in both
themes: 4.5:1 for normal text, 3:1 for large text, and 3:1 against adjacent
colors for meaningful non-text indicators where required. Validate focus,
disabled and read-only behavior, and keyboard navigation in the intended
platform, not just a palette preview.

The workspace and playground use the same UI primitives where appropriate.
The headless SDK and document engine do not import them. Native apps may
share the semantic token model but must not depend on DOM components.

## Icon package

`packages/icons` owns Solace's first-party SVG artwork and lean exports
for individual glyphs. Use [Phosphor Icons](https://phosphoricons.com/) as
a visual reference for consistent stroke rhythm, optical balance, clear
silhouettes, and harmonized weights. Draw Solace's geometry independently:
do not copy, trace, transform, vendor, or import Phosphor glyphs, SVG paths,
or packages. Record the origin of each committed asset.

- Start with a shared square viewBox, a common grid, and one default stroke
  weight. Add heavier or filled variants only where the interface needs
  them. Tune optical alignment rather than forcing identical bounds.
- Inherit the host foreground color instead of hardcoding colors. Keep
  source glyphs framework-independent and use thin renderer bindings
  where a platform needs them.
- Give each concept a stable kebab-case source name and any component
  wrapper an idiomatic PascalCase name. Use instance-safe SVG markup, and
  keep decorative glyphs out of the accessibility tree. Meaningful glyphs
  need an accessible name supplied by the control or host.
- Review new glyphs at actual toolbar and menu sizes in both themes:
  silhouette, stroke weight, blank space, crispness, and recognizability
  next to similar actions. Verify theme contrast and single-glyph imports;
  do not load an entire icon set for one command.

Start with the icons needed by the first editor workflow. See
[ICON-001 geometry and workflow inventory](../design/icon-grammar.md) and
[per-asset originality policy](../design/icon-provenance.md) for the proposed
review constraints; no artwork is implied. Expanding the catalog and
supporting more renderer bindings are separate, testable work.
