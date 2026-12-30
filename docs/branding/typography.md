# Solace Serif — source and qualification

Solace Serif v0.2 is the original experimental type-design and font-production source, not a released or fully compiled font family.

## Editable design

The live **Solace — Brand Identity** Figma master in the approved owner archive is authoritative. No public sharing status is asserted; named boards below are the source references.

- **Regular glyph master**: 179 glyph designs.
- **Unicode source atlas** and **spacing proof**.
- **Extended Unicode master**: 359 additional designs, total 538 distinct Unicode codepoints counted in the original editable file.
- **Family styles and optical cuts**: nine weights (100–900), upright and geometric oblique, Standard/Display/Heading/Text/Caption cuts and Condensed/Normal/Expanded widths.

The 9 × 2 × 5 × 3 = 270 potential static style combinations are build options, not 270 individually designed, optically mastered or tested fonts. Multiple output file formats do not increase the number of designed families. Greek and Cyrillic are draft design prototypes. Oblique is an approximately 10.8-degree geometric slant, not an independently redrawn cursive italic master.

## Engineering source

The [outline source capture](../../assets/font/solace/README.md) preserves
all 538 actual original editable glyph cells, 1,130 vector paths and their
nested relative transforms as two lossless deterministic gzip JSON files.
The [source manifest](../../assets/font/solace/source-manifest.json)
records compressed and uncompressed SHA-256 identities, observed outline
counts and intentionally empty space glyphs. The original read-only Figma
capture and separate source inventory agree. This data-only snapshot
does not substitute a third-party typeface, infer final advances, or
represent the compiler-specific `solace-glyphs.json` export.

The original engineering ZIP remains unavailable to the repository
import. Its independently verified README is included as an
[archival copy](../../assets/font/solace/source-kit-README.archival.md)
with the private source link explicitly removed. Its referenced exporter
code, builder, dependencies and native offline Figma file are not
included. The separately available exporter UI is not a working plugin
without those source files. No compiled TTF, OTF, WOFF2 or variable font
has been delivered.

The existing source README documents exporting exactly 538 glyphs with the Figma development-plugin template, installing Python 3.10+ kit dependencies and running the builder. Its default is 18 Standard/Normal combinations in TTF, OTF and WOFF2 (54 files if successfully compiled), and the full `--all` option describes up to 270 combinations / 810 binary format files. These are documented build recipes, not shipped or verified outputs. A local Figma development manifest and plugin ID must be created by the authorized account; no existing ID, credential or unverified binary is included.

The archive reports a limited synthetic three-codepoint smoke build (four style combinations in TTF/OTF/WOFF2, reopened with fontTools for cmap and weight metadata). That historical smoke is not a successful full source build or design validation. Production mark attachment (GPOS), complete kerning, complex-script shaping, small-size legibility, exhaustive language review, accurate optical masters, hinting and variable-font qualification are not complete. The source does not establish Greek/Cyrillic language support or full Unicode coverage. A compiler-compatible glyph export, full compilation, structural/visual QA and license decision are required before font distribution. Do not add generated output, implicit application web-font dependency, or claim a compiled family as part of this asset import.

## License status

The source archive includes a **proposed** SIL Open Font License 1.1 text with copyright © 2026 Astraive and no declared Reserved Font Name. This is a draft licensing candidate; an explicit owner decision is required before treating it as the operative font-software grant. The proposed text remains privately preserved and is not included as an operative grant. The draft is for Solace Serif font software and associated production source only, not the logo, wordmark, trademark, unrelated software or historical concept images. Do not infer commercial or redistribution permissions for another asset from that draft.
