# Original icon artwork and provenance

**Status: proposed admission policy ([ICON-001](https://github.com/Astraive/Solace/issues/56)).**
No artwork, third-party icon assets, package dependency, or license is
introduced by this policy. Read with the
[geometry grammar](icon-grammar.md) and the
[Solace naming conventions](../standards/naming-conventions.md).

## Inspiration is not reuse

Use broad style goals as inspiration: consistent stroke rhythm, optical
balance, clear silhouettes and harmonized weight, as stated in the
[design system](../standards/design-system.md#icon-package). Phosphor
is a style reference only. **Never copy, trace, transform, vendor, import,
embed or re-export Phosphor glyphs, SVG paths or packages,** including
through transitive dependencies, extracted sprites, screenshots, generated
derivatives or porting them to another coordinate system or platform.
Do not feed external glyph geometry or images into a generative tool to
recreate or disguise them. A permissive upstream license, different stroke
width, flipped shape, changed filename, or conversion to another format
does not override this first-party policy.

Use independently conceived visual solutions for the action concepts in
the grammar. Start from an action description and original sketches or
editable paths using primitive geometry; describe the design reasoning.
For formatting letters, author the shapes independently, not from
third-party font outlines. A common action symbol may suggest a familiar
convention, but comparison to another catalog is not a source or a method
of creating a distinct drawing. Do not add an external icon package,
web-font, image URL, copied path or external-resource reference in stock
glyphs. Host-supplied appearance overrides and their rights belong to
separate host policy; they cannot establish or replace first-party origin.

## Per-asset source attestation

Every admitted glyph, including any approved variant, must have a
provenance record linked to its **exact** version of the source in the
future original-icon source registry ([ICON-002](https://github.com/Astraive/Solace/issues/162)).
Store the record alongside or reference it from the source; the source and
record must be reviewable together. An unlabeled SVG is not eligible.
The stable concept and variant identify the intended asset; changing its
source bytes creates a new immutable revision, not a new semantic concept
or a registry/package name.

| Required record | Meaning |
| --- | --- |
| Stable identity | Lowercase kebab-case concept ID, variant, revision, repository-relative source path and exact file SHA-256; a rendering derivative links its originating revision. Do not substitute a registry name or public import string. |
| Authorship | Responsible actual contributor/author identity, creation date or versioned history, and truthful details of any AI or other assistance. Use the repository's [attribution rules](../../CONTRIBUTING.md); a commit author alone is not proof of original geometry. |
| Authoring evidence | Link reviewable original editable geometry/sketch history or construction decisions showing how the final silhouette and optical adjustments were created from the action concept. Pin any independent source files/steps used; no external icon paths or identifying private source material in public records. |
| Origin and permitted use | Explicit attestation that geometry was independently created for Solace, no external glyph/path/font geometry or icon package was used, and no restricted materials were embedded. Record contribution permission, applicable obligations and unresolved rights. If any field is unknown, hold for review. |
| Review and variants | Applicable grammar revision, actual asset/revision/variant review, linked decision and reviewer/date, deviations or held constraints, RTL policy, and visual-target status. Variant creation and any generated derivative keep a trace back to the exact original asset; use its separate record where appropriate. |

A future registry validator can enforce shape/identity fields, no external
resources, valid viewport/paint and no duplicate concept/variant entries.
It cannot attest human originality or legal rights merely by validating the
file or comparing checksums. The author supplies evidence and an independent
reviewer checks it; a maintainer records the admission decision. Do not
publish a draft with an unverified origin in a public example while waiting
for approval. Use a placeholder **text label**, not borrowed artwork.

The project owner must independently approve applicable contribution/asset
license terms, attribution and distribution rights before any release.
A provenance Pass only permits admission within its reviewed scope; it
does not choose a Solace license, reserve a namespace or authorize
publication of a package. Do not assert compatibility with external
catalogs.

## Review contrasting mock records

These examples deliberately contain no SVG, external geometry, files,
artwork or real approval decisions. They illustrate an admission audit,
not the future registry's executable format.

| Mock record | Disposition |
| --- | --- |
| Proposed concept `insert-block` default, record of original editable construction from the action description, source digest/revision, actual authorship and originality attestation, contribution permission and visual review all available for inspection. | Eligible for independent verification, not automatically admitted or released. Verify evidence and recorded scope; any unresolved permission or review holds final admission. |
| Proposed concept `remove` default, source path present but author, origin or original authoring evidence absent. | **Hold.** Reject unlabeled source for public admission. A digest and valid square viewBox do not establish origin; require the missing original evidence. |
| Proposed concept `undo` heavier variant, mock creator declares externally obtained SVG geometry recolored, resized or hand-traced. | **Reject.** Do not copy those bytes or use the derivative. Begin a new independently authored drawing and review its own origin. Upstream license or changed styling is not a substitute. |
| Proposed concept `check` heavy, default glyph has accepted origin but the new variant has no origin/revision link or separate review. | **Hold.** Provenance and legibility must follow every committed variant; default review does not carry over. |

If a reviewer cannot independently establish origin, keep the asset out
of public source and use named text controls until a compliant original
can be reviewed. An intentionally missing or externally derived mock
receipt must not be accepted to make an icon gate green.
