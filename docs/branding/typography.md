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

The original engineering kit is intended for the repository's `assets/font/solace/` source catalog (see [asset inventory](assets.md)). The archive description and verified original README identify a local Figma exporter source/UI, build script, requirements and source instructions. Individually accessible documentation/UI and the proposed license text are available; independent extraction of every ZIP member is not established. This catalog is not a claim that every listed or required build file is committed. The original editable geometry must be exported from an authorized Figma account into `solace-glyphs.json`; the complete geometry JSON, native offline .fig file and full compiled font binaries were not available in the approved archive. The kit does not substitute a third-party typeface.

The existing source README documents exporting exactly 538 glyphs with the Figma development-plugin template, installing Python 3.10+ kit dependencies and running the builder. Its default is 18 Standard/Normal combinations in TTF, OTF and WOFF2 (54 files if successfully compiled), and the full `--all` option describes up to 270 combinations / 810 binary format files. These are documented build recipes, not shipped or verified outputs. A local Figma development manifest and plugin ID must be created by the authorized account; no existing ID, credential or unverified binary is included.

The archive reports a limited synthetic three-codepoint smoke build (four style combinations in TTF/OTF/WOFF2, reopened with fontTools for cmap and weight metadata). That historical smoke is not a successful full source build or design validation. Production mark attachment (GPOS), complete kerning, complex-script shaping, small-size legibility, exhaustive language review, accurate optical masters, hinting and variable-font qualification are not complete. The source does not establish Greek/Cyrillic language support or full Unicode coverage. Actual glyph export, full compilation, structural/visual QA and license decision are required before font distribution. Do not add generated output, implicit application web-font dependency, or claim a compiled family as part of this asset import.

## License status

The source archive includes a **proposed** SIL Open Font License 1.1 text with copyright © 2026 Astraive and no declared Reserved Font Name. This is a draft licensing candidate; an explicit owner decision is required before treating it as the operative font-software grant. Label the proposed text clearly and keep its original bytes, separate from the repository's general software license. The draft is for Solace Serif font software and associated production source only, not the logo, wordmark, trademark, unrelated software or historical concept images. Do not infer commercial or redistribution permissions for another asset from that draft.
