# CODEC-002: Codec compatibility, migration and loss reporting

**Status: provisional design specification, not implementation.**
Review through [CODEC-002](https://github.com/Astraive/Solace/issues/42)
after [CODEC-001](portable-format.md) is accepted. This is a proposed
support matrix and importer decision boundary, not a released
compatibility promise, existing migrator or third-party import claim.
The scoped [CODEC-007 migration registry and synthetic qualification](codec-migration.md)
retains the production v1-only window and does not establish real history.
The scoped [CODEC-008 read-only native import assessment](codec-import-preview.md)
retains that boundary and does not adopt documents or authorize host import.

## Initial format-version support matrix

The starting portable format is CODEC-001's `solace.document`,
`formatVersion: 1`, `encoding: utf8-json`. Compatibility depends on
the entire declared envelope and approved capabilities, not only the
integer version. A v1 envelope is not automatically valid or editable.

| Source format/capability | Initial reader disposition | Initial writer/migration disposition |
| --- | --- | --- |
| v1 with supported encoding, schema, validation and segmentation profiles, all required features and recognized compatible optional features | Eligible for full bounded codec/core validation; only a completely valid snapshot may be offered for an editable session | Lossless v1 export for a validated representable snapshot. Canonical spelling/order can differ without semantic loss. |
| v1 with admissible, unrecognized declared optional feature data | Known content remains editable only when the host can enforce CODEC-001 sidecar carry/validation. Otherwise inspection-only if lossless retention is possible. | Lossless canonical export retains opaque values, token and stable attachment; known edits subject to preservation rule. Risky edits or feature/schema transformations hold pending reviewed disposition. |
| v1 with unsupported required feature, schema, profile, encoding, unknown block type or unknown structural field | Explicit unsupported rejection; no partly loaded editable document | No target output. Do not relabel, drop, reinterpret or downgrade the source. |
| Version below 1 (including zero, negative or malformed version fields) | Invalid or unsupported by the v1 envelope rules | No migration route. |
| Other positive versions (including future v2) | Unsupported version; inspect original artifact separately, not as a successfully decoded v1 document | No automatic upgrade/downgrade; no registered route in this design. |
| A later source→target pair with an explicitly reviewed transformer | Only when both declared identities, capabilities and the source grammar are understood and fully validated | Prepare, report and validate a separate target through that exact route; explicit consent policy below. No implicit fallback route. |
| Third-party formats, undocumented encodings and arbitrary package versions | Outside the initial format contract | Unsupported until a separate format adapter, preservation rules and evidence are reviewed. |

A supported representation may still fail the framing, logical or export
limits; report the applicable typed failure. Compatibility is not a
performance, deployment or product-release assertion. The known format
has no historical migration window in this baseline; do not infer
read/write support for N−1 or N+1 from version numbering.

### Required and optional meaning

Only the explicitly declared feature bag in CODEC-001 supports opaque
retention. An unknown ordinary envelope/block field is a structural
incompatibility, not an optional annotation; a field presented as mandatory
cannot be presumed ignorable. A recognized schema cannot make an unknown
block type into a known paragraph or treat an unknown required feature as
opaque optional data. Unknown mandatory semantics always hard-reject,
even if a caller asks to "ignore unsupported content".

Retained optional data is transport-only and inert: it must not define
core meaning or require updating from known text, marks or order. Carry
its complete canonical JSON value, declared token and attached stable
document/block identity through validated edit, persistence and export.
This preserves unknown bytes/semantic JSON, not a guarantee that an
unavailable plugin understands the edited document. Unknown optional
data never grants permission to execute plugins, resolve URLs, reinterpret
payloads, or drop sidecars to make a snapshot editable.

| Known-content action in a sidecar-carrying snapshot | Required disposition |
| --- | --- |
| Valid text/mark edit, insertion or move/reorder preserving each opaque value, its token and its exact stable identity association | Permit through a host that enforces preservation, with ordinary edit intent; export is valid only if exact opaque values/associations remain intact. |
| Delete/split/join/reidentify a block or ancestor with opaque content, change its type or schema/feature identity where preservation cannot be proven | Hold with `schema-mismatch / opaque-extension-preservation-required`; no change or new output. Require a reviewed compatible transformation or explicit approved loss disposition for understood data. |
| Host cannot maintain sidecars throughout editing, persistence or export | No editable admission on that host. Inspection and lossless unchanged-snapshot re-export are allowed only if the whole original payload and association can be retained. |
| Missing, corrupted, relocated or silently discarded opaque bag | Reject; no truncated import/export or committed change. |

This is the preservation boundary for [CODEC-006](https://github.com/Astraive/Solace/issues/114):
the known tree may remain editable on a qualified path without gaining
any model or execution authority for unknown data. Do not treat unrestricted
destructive editing, unknown-feature semantics, or host qualification as
established by the design.

## Exact migration identity and consent

A registered route names all of the following before a transformer is used:

- Complete source and target format identity: format discriminator,
  format version, encoding, schema ID/version, validation profile,
  segmentation profile, and required/optional feature compatibility
  declarations. Include actual accepted feature revisions rather than
  wildcards or a package version inferred from a registry.
- The reviewed route identity and transformer revision; explicit
  preconditions, expected preservation rules and allowed loss classes;
  whether it is lossless or may change/delete known data. Runtime
  implementation and registry API remain future work.
- The immutable source artifact identity and exact byte digest
  (SHA-256 for the migration receipt), the separate candidate target
  artifact identity and digest when prepared, and the portable
  document identity. Preserve block IDs and document identity when
  performing lossless conversion. A route needing identity remapping or
  irreversible known content changes requires its own reviewed mapping,
  impact report and consent; never infer current host session history,
  tenant identity or overwrite permission from portable IDs.
- The complete transformation/loss preview and evidence for source and
  target validation, supported semantic preservation and rollback.

A receipt stays bound to the exact source and target identities and route,
not merely "converted v1". If the original changes, an earlier receipt
does not apply. A malformed or over-limit source may stop before full
inspection/digest; retain the untouched artifact and mark unexamined
information explicitly, never force an unbounded parse to finish a hash.
An incomplete source identity cannot authorize a migration.

| Proposed operation | Consent and publication rule |
| --- | --- |
| Normal import in the same supported identity, fully validated and semantic-loss-free | The explicit host import/open request is sufficient for that operation; no extra migration consent. Do not implicitly replace an existing live document. |
| Canonical same-identity re-export (including preserved optional opaque data) | Ordinary explicit export intent suffices for the unchanged snapshot or a valid known-content edit with proved opaque retention. Not a migration or extra permission to edit an inspection-only host view. |
| Read/validate/prepare an exact migration candidate and loss preview | May stage separately after the user requests migration/import assessment; no adoption, overwrite, deletion, publication to another service or external disclosure. |
| Lossless registered migration changing any declared compatibility identity | Require explicit migration approval bound to the source digest, exact route/target identity and verified lossless candidate/report before committing the separate converted output or adopting it in a host session. |
| Registered lossy conversion of understood source data | Require separate affirmative approval of the exact complete itemized loss report and the candidate target, not just "import" or a checkbox pre-enabled by an importer. Never permit a generic drop-unknown mode. |
| Unknown mandatory meaning, unrecognized schema/version/encoding, malformed or over-limit input, unregistered route, incomplete report, changed candidate | Reject; permission to import/migrate does not waive decoding, schema, mandatory features or core validation. Do not offer an apparently successful target. |

A migration is copy-on-success: preserve the exact original bytes,
including noncanonical formatting and unknown data, and prepare the
candidate separately. Decode under the declared source identity, validate
its bounds and semantics, apply the reviewed transformer, compare exact
source/target semantic content and declared feature associations, and
independently validate the entire target. A lossy candidate may remove or
transform only *understood* data explicitly listed in its reviewed route,
not hide unapproved mandatory incompatibilities.

When requesting consent, show which fields or features are affected, the
expected meaning lost or changed, whether an editable target exists, and
where the unchanged source remains recoverable. Bind approval to source
digest, route revision, target identity/digest and the complete report;
any change requires new preview/approval. No automatic consent carried
over to a subsequent import, incomplete scan, retry or downgrade. On
failure or denial, discard the candidate and leave source bytes and any
existing live document/revision/selection/history/redo unchanged.
Successful target adoption is a separate authorized host operation; this
decision owns no host storage transaction, account authorization or
collaboration state. Reversal of a lossy migration uses the preserved
source, not a promise to reconstruct discarded information from the target.

## Structured diagnostics: unsupported is not silent loss

Keep the compact machine failure and the user-facing compatibility
assessment distinct. Use CORE-003 and CODEC-001 stable class, reason and
profile, e.g. `schema-mismatch / unsupported-format-field` with profile
`portable-format-v1`. The emitted validation diagnostic retains the
1024-byte bound; never echo arbitrary caller-supplied values, object
keys, block IDs, document text, filesystem paths or stack information
in it. For whole-document failures omit an operation index.

Provide a separate local, access-controlled report referencing the
immutable source artifact. This is a structured compatibility finding
and preview artifact, not an exception message, public telemetry payload
or second wire format. Source documents may be private. Only their
authorized caller may resolve the exact unsupported names or contents
against that source. A report may state counts and reviewed meanings,
not duplicate arbitrary source payloads.

### Report semantics (notation, no wire schema)

| Report field | Meaning |
| --- | --- |
| Source binding | Immutable artifact reference, exact source identity/digest if established, and source framing status. Byte references below apply only to these exact bytes. |
| Outcome | One of rejected-unsupported, rejected-invalid, compatible-preserved-opaque, inspection-only-preserved, migration-preview-lossless, migration-preview-lossy, or completely validated compatible result. A preview is not a successful import. |
| Coverage | Complete or partial (stopped at first known failure, quota or other bounded-read failure), scanned scope, and applicable reason. A partial list never authorizes a loss-producing migration. |
| Candidate binding | When applicable, exact registered route/transformer and target identity/digest, candidate validation status and separate output artifact. None on a hard rejection. |
| Findings (ordered records) | Stable kind, reason, subject, source location/name reference, effect and required disposition as below. |
| Approval state | Not applicable, not requested, pending, denied or granted for the exact bound report/candidate. Default is not granted. No consent enables a rejected source. |

Findings shall identify the specific unsupported content precisely:

| Finding record member | Meaning |
| --- | --- |
| Kind | `unsupported` (cannot interpret), `preserved-opaque` (no loss), or `loss` (an understood data item changed/omitted by an explicitly reviewed route). |
| Reason | Stable codec rejection reason, known opaque-retention reason, or route-specific, validator-owned loss reason. |
| Subject kind | Format/encoding version, schema/profile, required/optional feature, structural field, block type, property or mark as applicable. |
| Source location | Structural locator of known field roles and bounded ordinals (e.g. block row 0, its type value or structural field), and exact bounded half-open source token byte range where identifiable. A location is not a filesystem path or a render selector. |
| Name | Known exact discriminator from the reviewed registry, or a token reference to the exact source key/value for unknown caller names. The caller-local report resolver may decode that token against its unchanged source to display the exact name safely as text. No arbitrary name copies into a bounded error. |
| Effect | Explicit no-target/rejected, retained unchanged opaque, removed known optional item or transformed understood value. Include affected categories and known semantic impact; never imply the import discarded data if it rejected and no target exists. |
| Target disposition | Absent for hard rejection, unchanged inspection preservation, or precise route-defined target treatment and expected loss. State if recovery requires original source. |

An exact source token reference includes its semantic role (key/string
value/number), byte start/end and verified source binding; use byte offsets
in the original UTF-8 envelope, not re-encoded JSON offsets, excerpts or
guessed names. Source-bound name resolution decodes a syntactically valid
token only when authorized, after checking range and source identity.
Render unknown text inertly; no evaluation, HTML, navigation or plugin
loading. For unsafe or malformed names, report the failure and position
rather than inventing a valid discriminator. For long names a presentation
can show a bounded preview with explicit source lookup, never call a
truncated display the exact name. The original source and reference
retain the exact spelling.

Process findings in deterministic source encounter order (or route-defined
stable traversal for prepared loss items) and use distinct records for
distinct affected occurrences, not one generic "some unsupported blocks"
message. Keep bounded incremental scanning and pages; the initial report
design budget is 128 records per page, at most 10000 total records per
preview and at most 8 MiB of report artifact data, separate from the
1024-byte codec validation error. Use checked counters and stop when an
applicable report budget is reached. A report may say coverage partial;
never truncate a loss-producing conversion into an approvable preview.
Over-budget preview is rejected with source intact; a future budget or
pagination policy change needs reviewed evidence. Reporting does not
weaken CODEC-001 source/sidecar limits or CORE-003 logical bounds.
Raw private source bodies and digest/locator reports do not become
public logs by default.

## Independent expected artifacts

Use the following synthetic canonical v1 input A (ASCII, no final newline)
under the review-only schema from CODEC-001:

```json
{"blocks":[{"blockId":"P1","childIds":[],"markRuns":[],"properties":{},"text":"ink","type":"paragraph"}],"documentId":"doc-c","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["P1"],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}
```

Construct each independent input from A, then write canonical JSON
according to CODEC-001. ASCII keys, plain integers and one block make
the following byte expectations independent of any live editor.
Hashes and positions below refer to full exact canonical input bytes;
nothing is assumed about a pretty input's source offsets.

| Fixture | Exact change to A | Bytes | SHA-256 |
| --- | --- | ---: | --- |
| A | None | 399 | `e0a9c48d06b7dd75619035459391b8b55bbf5c4d6b9337e90d4f29a42ad2e66c` |
| B | Insert structural key `mandatoryLayout` with value `"future"` in first block | 426 | `b36aa6e6884ac40d7be0f4ffd3d03e49e4843f3fc066fff8becd2de19c728b75` |
| C | Replace first block's `type` string with `future-widget` | 403 | `1193dbb933790535af06b04869450e6dc167d3356abc44cc7f7afaf17ff7f05a` |
| D | Add `example.required@2` to `requiredFeatures` | 419 | `1a2637b4099ba0c67b42afe69c3dbfe07e2cef585de75340033395714182cae5` |
| E | Set `optionalFeatures` to `["example.fixture-note@1"]`; add block `extensionData` value `{"example.fixture-note@1":{"note":"opaque text"}}` | 489 | `a337cd09f74fc3bc641d86d630e5d91639e9c916a7ff386a848b3323cc910798` |

Expected independent findings (human-local names shown resolved from
these synthetic source references, not included in compact diagnostics):

| Fixture | Disposition and compact failure (if any) | Structured name/effect |
| --- | --- | --- |
| A | Compatible for complete validation using review schema | No unsupported loss report; retained original and same canonical supported semantics. |
| B | Rejected-unsupported; `schema-mismatch / unsupported-format-field` | `kind=unsupported`, subject structural-field, block row 0 key token [41,58), resolves to `mandatoryLayout`; no target. Cannot assume what the required structural field means. |
| C | Rejected-unsupported; `schema-mismatch / unknown-block-type` | `kind=unsupported`, subject block-type, block row 0 `type` value token [91,106), resolves to `future-widget`; no target. |
| D | Rejected-unsupported; `schema-mismatch / unsupported-required-feature` | `kind=unsupported`, subject required-feature, first declaration value token [236,256), resolves to `example.required@2`; no target. |
| E | Compatible-preserved-opaque for a qualifying editable host, otherwise inspection-only-preserved if complete retention possible | `kind=preserved-opaque`, subject optional-feature, block row 0 extension key token [58,82), resolves to `example.fixture-note@1`. Same declared token and exact value retained in unchanged canonical re-export (489 bytes, same above hash); no loss. |

Example B's compact diagnostic does not echo the field name:

```text
profile: portable-format-v1
class: schema-mismatch
reason: unsupported-format-field
```

Its separate local compatibility finding binds B's source digest, states
rejected-unsupported and no candidate, and records the source key byte
range [41,58) with subject structural-field, block row 0. Decoding that
specific original token yields exactly `mandatoryLayout`. There is
no license to normalize this unknown mandatory structural field away.
Deleting it would create A's apparently valid 399-byte output, but this
is **forbidden**: A is not a migration target and cannot be offered as
successful import of B. B's original 426 bytes and hash, plus any
pre-existing host document, remain unchanged after failure. C and D
independently retain their full source bytes for the same reason.
For any stopped scan, coverage is partial rather than an invented
claim that all other data was inspected.

### Unknown optional sidecar and known edit controls

For E, in a host qualified to enforce the preservation invariant, change
only the known text `ink` → `ink!` on P1. Expected valid canonical
result E′ has 490 bytes, SHA-256
`c1fbdc0780638718de2f3fa06b4a6cc7680bd3808b03678f5751d75490d866e2`.
The source-derived optional token, canonical value and P1 association
remain exactly intact, with no loss record. This is a reference
preservation check for an ordinary known-content edit, not actual host
qualification.

Independently attempt deleting P1 or its opaque extension bag when no
reviewed compatible transformation is available. Reject
`schema-mismatch / opaque-extension-preservation-required`; do not
substitute the annotation onto another ID or drop its token. The full
source and committed view remain intact. A generic user approval to
discard unknown extensions cannot convert this ununderstood payload
into an authorized loss. Where a future approved feature/route makes
the data's meaning understood, use the exact consent protocol below.

### Conditional future lossy migration fixture

This example illustrates the consent/report contract only, not an
available route. Hypothetically review an explicit transformer
`example.review-note-drop@1` from v1 `solace.document` /
`utf8-json`, schema `example.review-loss` version 1 with a *known*
optional annotation `example.review-note@1`, to the same format/profile
tuple with schema version 2, no annotation feature. Both schemas/feature
meaning and the route would first need a reviewed project decision; the actual
initial matrix rejects these unregistered identities.

Create synthetic F from A by changing `schema` to
`{"id":"example.review-loss","version":1}`, optional features to
`["example.review-note@1"]`, and the first block's `extensionData`
to `{"example.review-note@1":{"note":"retained in source"}}`.
Its canonical candidate-source extent is 495 bytes,
SHA-256 `d08e9f8d957b5e24cd3c77f19549d8bb27e0d097292ffcd97a5720c7a6c6c681`.
The reviewed hypothetical route's candidate G changes only schema
version to 2, removes that known annotation's extension bag and removes
its declaration. G is 400 bytes, SHA-256
`81bb6c9d676fe90ab59fdea5410173c45606c69b698bb7b87792a73f4a789869`.
Tree, document/block identity, text and marks are unchanged; annotation
meaning is lost, not just re-encoded.

The complete hypothetical loss preview has one precise semantic loss
record (with explicit declaration removal as associated capability change):

```text
kind: loss
reason: registered-route-known-optional-annotation-omission
subject: optional-feature
known name: example.review-note@1
source: block row 0, extension key token [58,81), bound to F digest
effect: known optional annotation omitted from candidate G
target: extension entry and declaration absent; known text retained
recovery: original F required
approval: pending (bound to exact F, route, G and loss report)
```

If denied, keep F byte-for-byte and offer no adopted target. If approved
for this exact hypothetical, fully validated candidate, retain F alongside
G and adopt G only by explicit authorized host intent. Any changed
target/hash, hidden second loss, unknown additional mandatory field or
partial assessment invalidates the approval/route decision; do not use the
example to accept B, C, D or discard E's unknown optional data.

## Review evidence boundary

Retain the exact version matrix, source/target identities, independently
constructed synthetic artifacts, unsupported-name token references and
loss/denial contrasts. Check every source's digest before/after rejection,
candidate content, feature declarations, and record completeness/consent.
Later implementation must run actual bounded malformed/unsupported
ingestion, user-reviewed migration and cancellation, exact source
preservation, deterministic export, native/WASM parity and report-size
fixtures. No third-party import support, runtime result, registered
migration, package or platform certification follows from this design.
