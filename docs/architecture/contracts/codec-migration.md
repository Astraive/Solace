# CODEC-007: Explicit portable migration registry and synthetic qualification

[CODEC-007 #115](https://github.com/Astraive/Solace/issues/115) implements
an immutable exact route-description registry, with an **empty production
historical registry**. The current MVP remains `solace.document` version
1, `utf8-json`, with the existing known review schema and compatible
opaque-carrier rules. A normal current-format read/re-export is not a
migration. Real v0, newer and undocumented versions remain unsupported;
there is no historical Solace release, third-party adapter or caller-supplied
converter. See the accepted [compatibility and consent policy](codec-compatibility.md).

The `migration_routes` / `registered_migration` API describes only the
exact registered complete source/target pairs, never dynamically registers
or executes a route. A missing pair remains missing. Complete identities
include format discriminator/version, encoding, schema ID/version,
validation/segmentation profiles, and exact required/optional feature
revisions; no latest, inferred version or wildcard substitution.

## Approved synthetic-only qualification

One deliberately distinct test fixture grammar is compiled only under
`cfg(test)`. It cannot be enabled in the production decoder or registry.
The exact route `fixture-legacy-v0-to-v1`, revision 1, starts from
`solace.synthetic-migration-fixture` format version 0, UTF-8 JSON,
`solace.review-core` schema version 1, `core-validation-v1`,
`uax29-17.0.0-default-egc`, empty required and optional feature declarations.
Its target is the exact current known-only real v1 envelope. Text blocks
use required `legacyText` / `legacyMarkRuns`; groups remain known groups.
Their field-name transformation preserves the actual admitted text, scalar
sequence, semantic mark runs, stable IDs, typed properties and root/child
order. It is not a claim that a real old Solace envelope ever used those
names. Both legacy/current fields are ambiguous even if their values
match; current-only fields do not become an old grammar. Missing route,
unknown source identity, unsupported mandatory/structural meaning, malformed
field, and an invalid known property do not produce a candidate. Optional
opaque declarations or data hold for preservation; nothing unknown is
silently removed.

The single reviewed understood loss is the synthetic envelope
`legacyLayoutHint` value `compact` or `spacious`: a display-layout
preference with no representable target field in this route. Its omission
is a typed `legacy-layout-hint-discarded` item, not an unsupported unknown
field and not a loss of document text, tree or marks. Any other hint shape
or value holds; duplicate fields are invalid. The exact original value
token extent is borrowed from strict decoding and bound to the source
bytes, not located by searching a reconstructed string. Its reviewed loss
must be explicitly acknowledged for the exact candidate. Recovering this
preference requires the untouched original; no reconstruction is promised.

## Candidate preparation and exact consent

The test-only source grammar uses the actual bounded lexical parser,
existing shared typed block materialization, actual core schema admission
and logical quotas. After complete source admission and exact pair lookup,
prepare a separate owned candidate with the actual canonical v1 encoder.
Independently decode the complete target with the normal production decoder;
require editable known content, exact schema/profile, portable document ID,
root/child order, canonical preorder and every block's exact typed
properties and rich text semantics. No private runtime revision, selection,
history, storage or live session mutation is inferred.

The local prepared report is complete only after that validation and
comparison. It retains exact source/candidate byte extents and SHA-256
identities, complete route and transformer revision, portable document ID,
ordered named transformation counts and zero or one exact loss item. Its
versioned length-framed report SHA-256 binds this material and the original
source bytes/candidate identity; it is not a new portable or bridge wire
format. A malformed or over-limit source, held preservation boundary or
failed/inconsistent target returns no complete report or output candidate.
Unknown input values, text and IDs are not copied into a machine error.

Preparation retains an immutable original source borrow and a private
separate target; there is no approved output by default. A candidate can
release separate owned bytes only after an exact local matching decision
for the source/route/target/report binding and, if applicable, a distinct
affirmative acknowledgement of the exact known loss item. Pending, denied,
cancelled, changed binding or mismatched loss discards the candidate.
Approval and output here are test-only copy-on-success controls; they do
not import into a host session or authorize overwrite. The later
[CODEC-008 #116](https://github.com/Astraive/Solace/issues/116) owns broader
structured preview and host cancellation/failed preview evidence, not a
new historical production converter.

## Verification boundary

Original exact source/target and synthetic negative fixtures are under
`tests/fixtures/codec/migration-v1`; the provenance records independent
literal identities and report digests, scoped permission and reviewed
procedures. The native public integration test proves the production
registry is empty and real/fixture noncurrent inputs refuse, while the
normal current envelope still decodes. Native unit tests exercise actual
source/target admission, the exact canonical literal, known loss/declaration
contrasts, explicit unsupported/Hold versus invalid, and exact candidate
binding. The receipt SHA-256 implementation is the pinned reviewed dev-only
`sha2 = 0.11.3`, default features disabled, checked against independently
specified digest answers; production codec/WASM normal dependency graphs
remain free of that test-only hashing dependency. Actual target evidence is
separately scoped native debug/release and product WASM32 compile-only.
No actual browser migration, production legacy route, deployment, user
content or release qualification follows from these synthetic tests.
