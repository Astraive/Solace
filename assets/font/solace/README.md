# Solace Serif: outline source capture

This directory preserves the **actual original editable Solace Serif glyph outline geometry**, separate from the brand logo exports and from any compiled font. The design source is the Regular glyph master v0.1 and Extended Unicode master v0.2 in the project archive. The raw read-only capture was taken from the two masters without changing the design. Source-file links and connector-specific node identifiers are retained privately and omitted here.

## Contents

- `regular.glyph-outline-source.json.gz`: 179 distinct glyph cells, 353 vector paths; U+0020 SPACE has an intentionally empty outline.
- `extended.glyph-outline-source.json.gz`: 359 additional distinct glyph cells, 777 vector paths; U+00A0 NO-BREAK SPACE has an intentionally empty outline.
- `source-manifest.json`: compressed and uncompressed byte lengths and SHA-256 digests, capture counts and disposition. The 538 codepoints are distinct; glyph presence is not a claim of validated language support.
- `source-kit-README.archival.md`: historical original source-kit README, explicitly marked archival, with its private source link removed. The referenced ZIP and compiler were not available for this capture.

Each compressed file is a deterministic gzip stream of UTF-8 JSON (zero timestamp, no filename). Its schema is `solace.raw-glyph-outline-capture.v1`. The `glyphs` array retains the observed master order; each row contains the original glyph name, Unicode codepoint hex label, cell dimensions, relative transform, direct outline subtree, baseline-guide rectangles where present and source labels. The outline subtree retains nested frame/group/vector order, size, relative transform, visibility, opacity, and vector path strings with the source winding rule. A transform is the two-row, three-column affine matrix relative to the parent; coordinates are original Figma-local pixels. No flattening, curve sampling, inferred bearings, scaling, or generated contours were added. The source outline-frame width is not asserted to be the final glyph advance.

The actual source capture and separate read-only inventory agreed on each cell's identity, path count and source path string length. The snapshot was checked for 538 unique Unicode scalar values, complete nested transforms, 1,130 actual vector paths, two intentionally empty outline frames, finite geometry and lossless gzip round-trip. These are source-structure checks, not rendering or font-shaping qualification.

## Status and rights

This is **not** the original font-source ZIP, `solace-glyphs.json` exporter result, a native `.fig` file, a compiler, a variable font, or TTF/OTF/WOFF2 binaries. The original exporter code, build script and dependencies remain unavailable. No executable plugin is included. Do not treat this capture as a runnable font build. The family style combinations are design/build studies, not delivered font binaries, and Greek/Cyrillic coverage, kerning, mark attachment, optical masters, hinting and rendering remain unqualified.

The separate proposed SIL OFL 1.1 text is not included as an operative license; an authorized owner must settle font-specific licensing before distribution. The repository's software license does not by itself resolve font or trademark rights. Nothing here changes the accepted logo or monochrome brand policy.
