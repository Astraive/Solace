# CORE-047: Explicit native namespaced Boolean metadata

**Decision: qualify a finite, opt-in native semantic metadata candidate.**
The default known document model, ordinary codec, existing binding profiles
and release gates are not expanded by this decision. This qualifies the
two native acceptance criteria of [CORE-047](https://github.com/Astraive/Solace/issues/156);
it does not qualify portable metadata, [CODEC-013](https://github.com/Astraive/Solace/issues/157),
[SDK-015](https://github.com/Astraive/Solace/issues/302), a complete extension
system or all-platform support. The feature is off by default.

## Data and authority

The optional `solace-core` feature `native-extension-metadata` admits a
finite immutable declarative compiler for versioned Boolean fields on
ordinary paragraphs. It is an explicit native caller choice, not a
generic schema, JS plugin, host credential or execution mechanism.
This narrow candidate does not add a block kind, replace the stable
block ID, add a portable key format or change ordinary `BlockProperties`.
The exact current bound schema retains the compiled policy, and only an
actual transaction owner with its genuine current document, schema,
profile, revision and opaque lineage can commit an edit.

- At most four fields across the supplied nonempty namespace declarations.
  Namespace names are bounded lowercase ASCII dotted segments (32 bytes
  maximum); field names are bounded lowercase ASCII segments (64 bytes
  maximum), with a positive u16 version. The canonical key
  `ext/<namespace>/<field>@v<version>` is bounded to 128 bytes. Segments
  start with a lowercase letter, contain only lowercase letters, digits
  and hyphens, and do not end in a hyphen. No normalization or coercion.
- The root segments `solace`, `core`, `host` and `system` are reserved.
  Repeated namespaces, repeated field names (including a different
  version under the same name), and invalid names, versions or extents
  are rejected. The bounded canonical schema ID is the exact ordered
  key/default pairs under the reserved `solace.native-extension-metadata/`
  family, version 1. Different defaults or field versions bind a distinct
  schema. The ordinary generic registry cannot impersonate this native
  family when the feature is enabled; existing generic declarations
  cannot mint a supported native metadata snapshot in the feature-off
  core either.
- Only explicit initial native snapshot admission and the native typed
  paragraph factory materialize omitted declared Boolean defaults.
  Explicit false is a real value, not omission. All admitted fields are
  required in the complete typed row; a patch that omits a field retains
  its old value, and explicit unset, duplicate, unknown or wrong-typed
  keys refuse. Groups and headings cannot carry these fields. An
  unqualified core property, author, owner, identity or document
  authority is not an extension field. Namespace labels are not proof
  of publisher identity or host authorization.
- The typed paragraph factory supplies a candidate value only. The
  real native owner still checks current schema, freshness, actual
  topology, input bounds and staged totals on insertion. An ordinary
  bare paragraph missing required fields does not acquire metadata
  implicitly on insert or patch.

This extends the principles in the
[extension boundary](../adr/extension-contract.md) and
[validation contract](../contracts/validation-contract.md) without
creating a new ambient authority or source dependency.

## Checked semantic behavior

The native table is part of the immutable typed Block record, not a
sidecar or transient plugin state. The exact approved fields are
returned by the feature-gated read-only `Block::extension_metadata()`
accessor on an admitted native snapshot. The legacy `BlockProperties`
and `Queries::BlockInfo` view retain their existing narrower known
property projection; they are not a complete metadata query API.
No caller receives a writable metadata table or raw owner through this
feature.

A native `UpdateProperties` goes through the existing shared
borrowed input and property validation, actual staged replacement and
fixed-charge guard. Complete row equality includes metadata: a same-value
patch or a net-zero successful batch does not publish a revision or
handoff. The actual ordinary `OperationEffect::Properties` and
`ChangeRecord::Properties` expose the exact changed key and Boolean.
Stable ID, kind, text, marks and ordered attachment remain unchanged.
Local undo/redo uses its original actual captured before/after typed
row, checked complete equality and charged reversible record, not a
caller-built history trace. The independent ordinary metadata handoff
contains the actual effect or specialized replay receipt; it is not
the inverse record, a network receipt or a durable acknowledgement.

The native proof also exercises preservation by existing text and mark
updates and moves, typed insertion with defaults, and deletion followed
by actual undo restoring the same identity and complete row. Split/join
of a metadata-bearing paragraph refuses before mutation, even when two
adjacent tables match: no metadata duplication/loss/merge policy has
been admitted. These are finite actual cases, not an assertion that all
future structural transformations automatically preserve metadata.

## Unknown data and the portable boundary

An unknown native namespace, key, version or wrong value is refused; it
is not silently mapped to a known field/default or retained as a live
semantic value. No arbitrary extra data is admitted by this schema.
For portable input, the existing
[codec compatibility contract](../contracts/codec-compatibility.md)
continues to govern explicitly declared unknown optional data. Such data
must be retained as inert opaque transport material with its exact
declared token, value and stable association only on a previously
qualified carrier and preservation-capable route; unsupported required
meaning, unknown ordinary fields or inability to retain that association
refuses editable admission. Destructive/replacement transformations that
cannot prove preservation require an explicitly reviewed disposition.
Inspection-only/lossless unchanged re-export exists only where the
existing contract can preserve the entire admitted payload. This
decision does not implement a new carrier, opaque-native migration,
native metadata encoder/decoder or portable re-export.

The ordinary portable encoder still gates exact review schema identity,
the explicit native callout codec gates its own fixed identity, and
ordinary projected owner admission rejects this new non-review schema.
The new schema is known only by explicit native caller selection. No
codec, SDK, binding ABI, browser distribution, package admission,
default profile, external dependency, root manifest or root lock change.

## Exact native qualification

Current accepted source: `1d12ce00aef0961841fce2a369f9ed85081b123e`
(tree `dc0f01eebdd641349eb3c97518ef40256b0c8e8b`).
Actual corrected measured source:
`21b2ff0ecec93434bdc4e4ec24dee18c02ae76c7`
(tree `d194112d834b26a85ccae38eba14bee00043e256`). The final decision
and evidence are metadata-only and are not an attribution of tests to
their later commit.

The independent 25 registry, 12 admission, six primary, 26 transaction
refusal and five preservation cases were sealed before the original
missing-API RED. The native fixture uses a genuine ordinary paragraph P
under G, immutable UTF-8 text `Aé🙂Z`, two canonical mark runs, native
heading H and independent sibling U. It materializes reviewed=false and
needs-check=true, accepts the reviewed=true patch as a genuine
Properties transition at r1, retains exact backward anchor/focus
coordinates, and preserves each held original view. Actual same-value
and net-zero transactions return NoChange at r1. Actual local undo at r2
and redo at r3 restore the flag and original row identity with one
physical replay record each. The native type remains Paragraph. Actual
logical staged counts are 4 live blocks, 17 UTF-8 text bytes and 157
property bytes. The retained one-group logical history charge is 739;
actual ordinary and specialized handoff charges are 267, 207 and 207.
These are the existing bounded logical accounting measures, not wire
size, allocation telemetry or performance results.

Duplicate namespace/field, wrong Boolean type, attempted reserved or
unknown property, missing field, unsupported split/join and late mixed
invalid patch controls refuse atomically. Separate genuine same-lexical
and different-schema owners remain unchanged on a foreign-context
refusal; the actual native stale-context control retains recipient
snapshot, queues and history. This meets the finite native acceptance
criterion without claiming permission, portable or cross-process support.

Measured with pinned offline Rust/Cargo tools:

| Actual scope | Result |
| --- | --- |
| Historical test-first ordinary missing API | genuine RED, exit 101, no named tests executed |
| First current feature-on named test | 5/5, then genuine strict test-helper type-complexity failure, remaining checks not run |
| Corrected current named feature-on test | 5/5, all 129 selected actual equality-witness lines equal the prior named run |
| Corrected feature-on strict Clippy and format | exit 0, exit 0 |
| Feature-on existing focused native adjacent | 110/110 across 14 targets, including existing wrap/lift cases (not a new cross-feature wrap/lift contract) |
| Default-off complete core test | 302/302 across 44 targets, new optional named test target runs zero cases |
| Default-off workspace and wasm32 compile checks | both exit 0; compile-only, no emitted Wasm artifact or binding/browser runtime |

The lint correction is test-only; measured product implementation is
unchanged. The historical RED, current first named pass/strict failure
and corrected complete run remain distinct. A selected output label
printed after exact actual assertions is an equality witness, not a
raw serialization of the model or independently observed portable bytes.

- [Independent expected-only fixture](../../../crates/solace-core/tests/fixtures/extension-metadata-v1.json)
- [Current independent source admission](../../../crates/solace-core/tests/evidence/extension-metadata-v1/current-source-admission-v1.json)
- [Actual native qualification](../../../crates/solace-core/tests/evidence/extension-metadata-v1/qualification.json)

No performance, durability, synchronization, SDK, WASM artifact, browser,
device, general metadata query, renderer or release qualification.
