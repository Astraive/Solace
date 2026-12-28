# CODEC-001: Portable document envelope

**Status: provisional design specification, not implementation.** Review in
[CODEC-001](https://github.com/Astraive/Solace/issues/41) after the
[document semantics](document-semantics.md) and
[validation](validation-contract.md) contracts are accepted. This defines
a public export candidate independent of Rust memory, WASM or server
representations. It does not publish a format, package or supported-version
window.

## Envelope and representation

Select **strict UTF-8 JSON, version 1** for the initial portable document.
It is inspectable without an editor, unlike an engine snapshot or an
implementation-specific binary encoding. A flat ID-indexed block table with
explicit ordered child lists retains tree meaning without requiring recursive
JSON for every nested block. The representation is not the fast-path
transaction or change-set protocol.

| Required envelope field | Meaning |
| --- | --- |
| `format` | Exact string `solace.document`. |
| `formatVersion` | Positive integer; this design specifies only 1. |
| `encoding` | Exact string `utf8-json` in v1; mandatory, not a hint. |
| `schema` | Exact object with `id` and positive integer `version` identifying the approved block/mark/extension schema. The review example uses a synthetic identity; no registry or shipped schema is implied. |
| `validationProfile` | Exact core profile `core-validation-v1`, distinct from the envelope version. |
| `segmentationProfile` | Exact `uax29-17.0.0-default-egc`, denoting the default extended-grapheme-boundary profile in [CORE-002](selection-offsets.md). |
| `documentId` | Source logical document ID. It does not represent a user, server tenant, workspace page, permission, live handle or synchronization address. |
| `requiredFeatures`, `optionalFeatures` | Two disjoint arrays of unique feature tokens described below, including when empty. |
| `rootChildIds` | Ordered array of top-level block IDs. The virtual root is not a serialized block. |
| `blocks` | Array of block records whose ID membership and tree connectivity are checked before loading into the core. |

The only optional envelope field in v1 is `extensionData`, an inert feature-keyed
record. Absence and an empty bag both denote no extension payload; canonical
export omits an empty bag. Field names are exact camelCase where applicable.
Do not accept aliases such as `document_id`, interpret unknown root or block
fields as optional, or accept duplicate decoded object keys (including
equivalent escaped keys). Missing fields and wrong shapes are errors;
unknown structural fields require an explicitly approved format revision.
Check unknown field names before reporting missing required fields, and
then validate the known shapes, so an unsupported alias is not accepted.

Each block has required `blockId`, `type`, `properties` and `childIds`.
Opaque document and block IDs are nonempty scalar strings, exact
case-sensitive identity, with the framing bound below; do not derive,
normalize or renumber them. The `type` is a recognized schema discriminator.
`properties` is the exact bounded record allowed by that schema, including
empty records. `childIds` is the ordered list of immediate children; IDs
must resolve exactly once with no duplicate membership, orphan, cycle or
incompatible parent. A block may additionally contain `extensionData`.

A text block additionally requires `text` (exact scalar sequence) and
`markRuns` (array, possibly empty); a non-text block must omit both. Schema
validation determines permissible block and child types. A text block's
mark run has precisely `startByte`, `endByte`, and `marks`: a nonempty
half-open range in canonical UTF-8 bytes and a nonempty set of recognized
attribute-free mark discriminators. Both endpoints must be valid scalar and
extended grapheme boundaries. Runs are non-overlapping, with unmarked text
implicit between them. Reject invalid intervals and unknown marks; do not
silently clamp or reinterpret host UTF-16 positions as byte offsets.
An attributed mark or other payload shape requires a separately approved
schema and format capability.

## Deterministic export and admissible JSON

The canonical writer uses [RFC 8785 JSON Canonicalization Scheme](https://www.rfc-editor.org/rfc/rfc8785.html)
for UTF-8 JSON serialization (deterministic object-key sorting by UTF-16
code units, exact string scalar sequence, prescribed escapes, no inter-token
whitespace or final newline). The v1 input is intentionally narrower:
JSON null, booleans, strings, arrays, records, and exact safe-integer numbers.
Accept number tokens only as plain base-ten integers from
−9007199254740991 through 9007199254740991, without a leading zero, fraction,
exponent or negative zero. Validate the original token before numeric
conversion. Exact large integers or decimal values require schema-defined
string representations or a later capability; never round an unknown
extension's number through a host parser. Known field-specific constraints
still apply. Reject malformed UTF-8, unpaired surrogate escapes, BOM and
duplicate decoded names before conversion to semantic values.

A reader may accept ordinary JSON whitespace and arbitrary input object-key
ordering. Tree order is defined only by `rootChildIds` and the ordered
`childIds`, not by lookup-table row position. Canonical output:

- emits block rows in depth-first preorder from the root lists; the rows
  themselves carry no additional ordering semantics;
- leaves sibling and extension-data array order intact;
- sorts the required and optional feature token arrays lexically, and
  sorts each mark set by its exact discriminator;
- emits runs by ascending start offset, coalesces adjacent runs with
  identical mark sets, and omits zero-size/unmarked intervals (a supplied
  empty or invalid run is rejected, not silently repaired);
- preserves exact Unicode scalar data including decomposed accents and
  ZWJ sequences; no Unicode normalization, object-key renaming or
  environment-dependent ordering.

The reader may reorder non-overlapping valid mark runs or mark sets and
coalesce equal adjacent runs, since their logical values are unchanged.
Reject duplicate marks within a supplied set and overlapping runs instead
of making wrapper order determine formatting. Unknown extension arrays are
never sorted by the codec; their order is data. Equivalent supported
semantic content serializes to the same bytes; a noncanonical input need
not have identical original whitespace/escapes. Keep original source bytes
when recovery or review requires them.

## Feature declarations and opaque values

A feature token has the form `namespace.name@revision`: two or more
dot-separated lowercase kebab-case ASCII components (each starts with a
letter and contains letters, digits and internal hyphens), followed by a
positive canonical decimal safe integer. These are compatibility identities,
not registry reservations. Required tokens and schema versions identify
semantics the reader must understand and validate. Unknown version,
required feature or declared schema is a rejection; no "best effort"
semantic load.

Extension bags at document or block scope map declared feature tokens to
bounded JSON values. An undeclared key or duplicate/contradictory feature
declaration is rejected. A recognized feature validates its own declared
shape and schema rules. Optional feature data must not be needed to
interpret the required document semantics; a feature which changes core
meaning cannot be optional.

Preserve an unrecognized optional value as **opaque inert data** in a
codec-owned document/block sidecar, associated with the portable identity.
Do not insert it into a core block's schema properties, invoke a plugin,
render it as executable markup, or resolve an embedded path/URL. Decode
into neutral records rather than assigning untrusted keys into object
prototypes. If the reader cannot retain the entire bag and associate it
with the same portable snapshot, reject rather than discard the payload.

Allow the known content tree to remain editable while carrying opaque
sidecars, as required by [CODEC-006](https://github.com/Astraive/Solace/issues/114).
For a v1 producer, an optional opaque feature is transport-only: its values
do not define core semantics or require updating from the known text,
formatting or order. A consumer cannot infer private feature meanings or
certify plugin behavior. Preserve each opaque value verbatim at the
semantic JSON level, including its canonical bytes, feature token and
document/block association. Validate those obligations on the candidate
snapshot before publishing a transaction or exporting. The edit path may
keep immutable sidecar values and check only affected associations and
limits; it does not require a full JSON serialization or round trip per
keystroke.

| Proposed known-content change | Opaque preservation rule |
| --- | --- |
| Edit the text/marks of a known block, insert a known block, or move/reorder existing blocks | Permit the otherwise valid edit if the exact opaque value and its associated stable document/block ID and feature token remain intact. Do not reinterpret, relocate or rewrite unknown payloads. |
| Delete a block/ancestor carrying an opaque bag, split/join/reidentify its block, change its type or change schema/feature identity | Hold the change when preservation cannot be established from the declared contract. Keep the source and committed snapshot intact; require a reviewed compatible transformation or explicit loss disposition under CODEC-002 before proceeding. |
| Missing sidecar, changed capability declaration, invalidated association or unverified round trip | Reject, rather than publish known edits with missing or changed opaque data. |

A host must not offer editable import if its edit/persistence/export path
cannot carry and validate the sidecars. It may inspect and losslessly
re-export the unchanged document instead. Known compatible feature
transformations require their own validated preservation evidence. An
unknown feature that depends on changing text or position semantics must
not be declared optional by a producer; changes in that meaning require a
recognized and validated feature or migration. No unknown block type becomes
a live block merely because an associated feature is optional. A future
opaque non-editable block representation would need its own schema/feature
decision; v1 rejects unknown block types and never synthesizes a substitute.

## Bounded decode, compatibility and rollback

The core's logical limits from CORE-003 apply independently of the encoded
form. The portable-format-v1 codec additionally sets these initial
inclusive maxima:

| Codec framing limit ID | Maximum | Measurement |
| --- | ---: | --- |
| `portable-envelope-bytes` | 134217728 | Encoded input or output UTF-8 bytes, including syntax/whitespace. |
| `portable-json-depth` | 48 | Maximum nested JSON object/array levels, outer envelope at depth 1. Distinct from actual ordered-tree depth. |
| `portable-identity-bytes` | 256 | UTF-8 bytes per decoded document ID, block ID/reference, schema identity, feature token or type/mark discriminator. |
| `portable-features` | 256 | Total declared required plus optional feature tokens. |
| `portable-mark-runs` | 262144 | Total supplied run records across all blocks; measure before any canonical coalescing. |
| `portable-extension-bag-bytes` | 65536 | Logical accounting bytes per document/block extension bag using the CORE-003 decoded property accounting formula, independent of schema properties. |
| `portable-extension-total-bytes` | 8388608 | Aggregate logical accounting bytes of all supplied extension bags. |

Identity, run and framing budgets constrain the portable representation,
not an engine performance or support promise. Respect bounds on both
import and export; if a core snapshot exceeds a portable bound, report
an explicit rejection and preserve that snapshot, not a shortened export.
Later product work must qualify the supported editable/exportable profile
together rather than silently assume every in-memory state is exportable.
The sidecar budgets are additional, not replacements for core properties'
accounting. Bound observed raw bytes, decoded structure/keys/values,
counts, and arithmetic during reading; do not allocate from declared sizes
or construct an unbounded body/tree before checking quotas. Stop on a
known reached bound. Cap diagnostic output at the CORE-003 1024-byte limit.

Apply validation in stages: recognize bounded grammar and encoding, require
known format/schema/validation/segmentation and mandatory features, then
validate field shapes, IDs/topology, properties, marks/ranges and decoded
core/sidecar budgets. No partially decoded document becomes editable.
Use CORE-003 stable failure classes; additional codec reason/limit
identifiers below identify envelope refusals. For codec-level limit errors
the known profile is `portable-format-v1`, and for core-limits/errors it is
the bound core profile. Never echo unknown caller values in diagnostics.
No operation index is needed for whole-document/envelope failures.

| Compatibility input | Disposition |
| --- | --- |
| Version 1 with matching encoding, schema, validation/segmentation and supported required features | Eligible for full structural and logical validation; not a product compatibility claim. |
| Unsupported format identifier, version or encoding | `schema-mismatch` with `unsupported-format`, `unsupported-format-version` or `unsupported-format-encoding`, respectively; preserve original input, do not attempt guessed decoding. |
| Unsupported required feature, schema, block type or structural field | `schema-mismatch` with respectively `unsupported-required-feature`, `unsupported-schema`, `unknown-block-type`, or `unsupported-format-field`. Unknown validation/segmentation profile rejects with `unsupported-validation-profile` or `unsupported-segmentation-profile`. |
| Malformed JSON/scalar/numeric token, duplicate key or wrong shape | `malformed-data` with reason `invalid-field-shape`, `invalid-scalar-encoding`, `invalid-number-encoding`, or `duplicate-property-key` as applicable. |
| Duplicate ID, orphan/cycle/invalid parent, invalid mark position or quota breach | Use CORE-003 applicable `invalid-target`, `invalid-range` or `quota-rejected / limit-exceeded` and the relevant bounded limit ID. An unreachable row is `invalid-target / invalid-parent`. |
| Unknown optional opaque value | Permit known-content editing and lossless export if the full admissible value, feature token and stable document/block association remain intact. Hold changes which cannot preserve them; never drop or rewrite data silently. |

Migration is an explicitly reviewed source→target version and capability
decision, not a version-string guess. Preserve immutable original bytes and
source identity/digest, decode/validate through the declared source grammar,
prepare a separate target result, compare semantic tree/marks/Unicode and
extension preservation, and only then adopt the validated new snapshot by
the host's accepted import path. On any failure (including incomplete or
incompatible migration), leave source and any existing live document,
selection, history and revision unchanged. No implicit overwrite, silent
lossy retry, unsupported downgrade or successful partial export.
The [codec compatibility and loss-reporting contract](codec-compatibility.md)
([CODEC-002](https://github.com/Astraive/Solace/issues/42)) defines the
migration matrix, exact loss/consent policy and reporting shape.

The format preserves portable logical `documentId` and block identities,
not a live document session revision, history/redo stack, runtime handle,
actor/cursor, CRDT log, access credential, server tenant/account ID or
published storage acknowledgment. Import creates/opens a host-selected
session under applicable authority; a conflict with an existing document's
identity is not permission to replace it. Host lifecycle, synchronization
protocol, backup/restore and migration transactions remain separate,
and no server/account is needed to decode the public document.

## Reference document and desk-check

The following synthetic v1 fixture uses the CORE-001 review schema (group,
paragraph, heading, bold, emphasis) and CORE-002's mixed logical text.
The optional annotation is fixture data, not a registered extension or a
claim of executable support. Pretty JSON is shown for readability.

```json
{
  "format": "solace.document",
  "formatVersion": 1,
  "encoding": "utf8-json",
  "schema": {"id": "solace.review-core", "version": 1},
  "validationProfile": "core-validation-v1",
  "segmentationProfile": "uax29-17.0.0-default-egc",
  "documentId": "doc-u",
  "requiredFeatures": [],
  "optionalFeatures": ["example.fixture-note@1"],
  "rootChildIds": ["H1", "G1"],
  "blocks": [
    {"blockId": "H1", "type": "heading", "properties": {"level": 2}, "childIds": [], "text": "Notes", "markRuns": []},
    {"blockId": "G1", "type": "group", "properties": {}, "childIds": ["P1", "G2"]},
    {
      "blockId": "P1", "type": "paragraph", "properties": {}, "childIds": [],
      "text": "Ae\u0301👩‍💻אבZ",
      "markRuns": [
        {"startByte": 4, "endByte": 15, "marks": ["bold"]},
        {"startByte": 15, "endByte": 19, "marks": ["bold", "emphasis"]}
      ],
      "extensionData": {"example.fixture-note@1": {"note": "Synthetic Δ", "values": [1, true, null]}}
    },
    {"blockId": "G2", "type": "group", "properties": {}, "childIds": ["P2"]},
    {"blockId": "P2", "type": "paragraph", "properties": {}, "childIds": [], "text": "nested", "markRuns": []}
  ]
}
```

Expected logical tree: root `[H1,G1]`, G1 `[P1,G2]`, G2 `[P2]`;
all five IDs survive a round trip. Canonical table order is
`[H1,G1,P1,G2,P2]` even if input rows arrive in reverse order. P1's
UTF-8 bytes are `4165cc81f09f91a9e2808df09f92bbd790d7915a`.
The range [4,15) is the joined emoji with bold; [15,19) is the two
Hebrew letters with bold and emphasis. The combining accent, heading
level, nesting, and exact opaque note and ordered array values survive
unchanged-snapshot export/import. Canonical re-export has the same
deterministic JSON bytes after field/table reordering; it is not promised
to reproduce the pretty source bytes. The design fixture canonical bytes
are 973 bytes with SHA-256
`50606ea736f445d63b3f5f38eda3dac641dc0a5b133064769e884c89e8a4f2e5`
(no final newline), a reproducible expectation for the future writer.

For independent negative controls, alter only one field or relation in
the fixture and retain the original bytes: set `formatVersion` to 2;
set `encoding` to `binary-cbor`; add the unknown required token
`example.required@2`; rename `documentId` to `document_id`; or replace
P1's mark start with byte 5 (interior emoji byte). The respective reasons are `unsupported-format-version`,
`unsupported-format-encoding`, `unsupported-required-feature`,
`unsupported-format-field`, and `not-scalar-boundary`. None produces a
partially loaded or silently shortened document. An extension-number token
`9007199254740993` must be rejected before rounding, even though the
feature is optional. Import followed by a safe unchanged-snapshot export
of the original fixture retains the data rather than reporting a loss.

For an editable known-content contrast, append ASCII `!` to P1 at its
valid trailing byte 20, leave its marks unchanged, and reorder G1 children
to `[G2,P1]`. The portable result has the same P1 scalar sequence with one trailing
`!` (21 UTF-8 bytes, hex `4165cc81f09f91a9e2808df09f92bbd790d7915a21`)
and the prior ranges; preorder is `[H1,G1,G2,P2,P1]`.
P1 still carries exactly the same canonical `example.fixture-note@1`
value and the same block ID. Editing did not require running the feature.
Independently propose deleting P1 or its ancestor G1 without an approved
preservation/loss decision: reject with
`schema-mismatch / opaque-extension-preservation-required`, leaving the
entire committed snapshot, including the opaque bag, unchanged.

Retain this exact fixture and the reviewed reference/negative dispositions.
Future implementation must execute a canonical round trip and independent
bounded malformed-input cases in actual native and WASM/browser targets.
No runtime, migration, release or supported-version claim follows from
this design walkthrough.
