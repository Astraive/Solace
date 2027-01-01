# CORE-034: decide inline entity identity before expanding the model

**Decision: prefer a separately identified, bounded inline atom with explicit
entity edges as the research direction.** This is the decision-only scope of
[CORE-034 #142](https://github.com/Astraive/Solace/issues/142), not a
canonical schema, storage, command, codec or public API change. A typed
text annotation is an alternative only if it proves the same stable
occurrence identity and protected two-edge behavior. All implementation
and runtime claims remain **Hold / Not run**; this decision can inform the
separate review in [#143](https://github.com/Astraive/Solace/issues/143).

## Accepted model and the boundary of this decision

The accepted [document semantics](../contracts/document-semantics.md)
(CORE-001 [#5](https://github.com/Astraive/Solace/issues/5)),
[selection offsets](../contracts/selection-offsets.md)
(CORE-002 [#39](https://github.com/Astraive/Solace/issues/39)), and
CORE-009 [#89](https://github.com/Astraive/Solace/issues/89) remain the
baseline. At the pinned source below, the core represents known
Group/Paragraph/Heading blocks with stable document and block identity;
rich text contains an exact string and normalized half-open mark runs
for the known attribute-free Bold and Emphasis marks. The reviewed
block schema validates the recognized types and property rules. It
does not grant an arbitrary extension a new live model shape.

The existing canonical endpoint is a block ID and UTF-8 byte boundary
in the exact document/revision (with affinity). Host UTF-16 units and
grapheme ordinals are explicitly converted, not approximated. The
current text path preserves scalar sequences and uses the pinned
Unicode 17 extended-grapheme-cluster profile; a malformed input is not
rounded, normalized or accepted merely because it looks like a caret.
The SDK and DOM selection paths consume that existing checked
coordinate contract. No current numeric block offset can be assumed to
encode the interior or edges of a new entity.

The [portable v1 format](../contracts/portable-format.md) has exact
recognized structural fields, text and mark runs, schema/validation/
segmentation identity and feature declarations. The
[extension contract](../adr/extension-contract.md) requires engine
recognition for model-defining extensions; an unknown optional
transport-only value is not an editable entity. An unknown required
feature or structural meaning is not permission to infer a model,
install an extension or silently strip data.

## Choices and why

| Candidate | Semantic benefit | Required work and failure risk | Decision |
| --- | --- | --- | --- |
| Separately identified inline atom between exact text segments | The occurrence ID, reference, label and two logical entity edges are independent of ordinary label text. No fake text interior. Whole occurrence editing and copy versus restore identity can be specified explicitly. | Requires a reviewed logical ordering and segment/edge coordinate contract, recognized bounded entity data shape, checked edit/mark/history/selection behavior, new schema/codec feature negotiation and adapter mappings. Cannot assume segment-local EGC counts compose across edited seams. | Preferred research direction only. |
| Typed, identity-bearing protected text annotation over a complete ordinary label range | Ordinary label bytes remain in the string and its text coordinate space. Can express a distinct occurrence if both edges are protected, its identity is independently stored and it participates atomically in every edit/move/copy/history path. | Ordinary text accepts some boundaries inside the label that the protected entity must refuse. Partial replacements, resegmentation, range splits/joins, overlapping annotations and identity/range drift can leave orphaned metadata or lose occurrence semantics. Existing mark-run normalization and scalar offset mapping are insufficient. Requires the same recognition and versioned codec/validation discipline. | Alternative only with independently proved identity plus complete two-edge behavior. |
| Ordinary mark, recognized-looking text, reserved sentinel such as U+FFFC, or opaque optional transport sidecar | Might merely display similar text or attach data. | No proven independent occurrence ID and checked edge behavior; can alter text bytes, invent offsets, infer from a label or make opaque transport data wrongly editable. | Reject as equivalent semantics. Existing ordinary labels and literal scalars, including U+FFFC if admitted as ordinary text, must not become magic entity tokens. |

This is a semantic preference, not a choice of physical array/rope/
string layout, integer encoding, property schema, API name or wire
field. Before implementation, specify bounded occurrence ID, versioned
type/feature, label and reference/property shape, deterministic identity
scope and uniqueness, canonical ordering, allowed values and checked
resource/accounting limits including history and codec representations.
Neither an arbitrary JSON/code value nor membership in a named extension
registry implies authority. A resource reference does not grant
permission to disclose, resolve or mutate that resource; an inert label
must not cause execution, lookup or a network request.

## Reviewed original synthetic comparison

The independent expectation bank was authored before this decision,
13,560 UTF-8 bytes, SHA-256
`5c2618e6c0ee53b5f125471bc701979ba087b15d539f9ce521bff9934bee8ab1`,
with 14 pinned accepted inputs. The complete literal cases and outcomes
are transcribed below. These are desk expectations, not executable
fixtures, observed engine results or a general Unicode conformance
test. The literal scalar/UTF-16/explicit-cluster arithmetic and all
14 accepted file pins were independently checked.

Synthetic document `qa-inline-decision`, candidate-only lineage
`candidate-only-a`, stable paragraph `P1`. Hypothetical entity
`inline-E1` of type `example.mention`, inert admitted reference
`subject-17`, display label `@Ada`. The left string is `Aé` (precomposed
U+00E9); the right is `👩‍💻Z` (woman, ZWJ, laptop, Z).
Triples are **UTF-8 bytes / UTF-16 code units / EGC boundary ordinal**.

| Exact ordinary text | Explicit EGC sequence | Length triple | All boundary triples |
| --- | --- | --- | --- |
| `Aé@Ada👩‍💻Z` | `A`, `é`, `@`, `A`, `d`, `a`, `👩‍💻`, `Z` | 19/12/8 | 0/0/0, 1/1/1, 3/2/2, 4/3/3, 5/4/4, 6/5/5, 7/6/6, 18/11/7, 19/12/8 |
| `Aé` | `A`, `é` | 3/2/2 | 0/0/0, 1/1/1, 3/2/2 |
| `👩‍💻Z` | `👩‍💻`, `Z` | 12/6/2 | 0/0/0, 11/5/1, 12/6/2 |
| `Aé👩‍💻Z` | `A`, `é`, `👩‍💻`, `Z` | 15/8/4 | 0/0/0, 1/1/1, 3/2/2, 14/7/3, 15/8/4 |

In the ordinary baseline, byte 2 splits `é`, byte 8 splits the first
emoji scalar, bytes 11/14 (UTF-16 units 8/9) are scalar boundaries inside
the joined emoji, and UTF-16 unit 7 splits a surrogate pair. The right
segment alone has scalar-only interior positions byte/unit 4/2 and
7/3 and a mid-surrogate unit 1. None is a valid EGC endpoint. These
specific bytes and clusters are fixed, not platform inferred.

### Two proposed representations

- Atom: ordered `left("Aé")`, `inline-E1(example.mention, subject-17,
  "@Ada")`, `right("👩‍💻Z")` in P1. Text triples above are segment-local
  only. The two opaque anchor tokens `entity-before:inline-E1` and
  `entity-after:inline-E1` represent separate logical edges. No admitted
  numeric entity interior, fallback-label-length offset, global
  block-byte encoding or U+FFFC slot is specified.
- Protected annotation: the complete ordinary label span
  [3,7) bytes / [2,6) UTF-16 units / [2,6) grapheme ordinals carries E1,
  the same versioned type and reference, and protected start/end.
  Byte 5/unit 4/grapheme 4 is a valid ordinary boundary, but must not
  become a valid interior entity point under this candidate. A pure
  style annotation without occurrence identity is not this alternative.

The text labels displayed by both candidates are identical. Visual
equality alone is not a lossless result.

### Fifteen desk cases and exact prospective dispositions

| Case | Required observation or refusal in a future qualified model | Disposition now |
| --- | --- | --- |
| `plain-baseline` | Exact 19/12/8 ordinary text and all listed boundaries remain unchanged; no recognition from mention-like spelling. | Comparison only; existing model unchanged |
| `atom-identity-edge` | E1 distinct from P1; exact segment boundaries and opaque before/after edges. No numeric entity interior. | Preferred candidate; actual support Hold |
| `annotation-identity-edge` | Exact full label range, separately stable E1/type/ref and protected edges. No ordinary-mark substitute. | Alternative; actual support Hold |
| `invalid-atom-split` | Proposed interior offset 2 of E1 refuses; unchanged text/IDs/edges, no guessed anchor. | Hold |
| `invalid-annotation-split` | 5/4/4 is a valid ordinary EGC boundary but protected interior, so proposed partial replacement refuses without mutation. | Hold |
| `invalid-unicode-boundaries` | Mid-scalar byte 2/8, interior ZWJ byte 11/14 and mid-surrogate unit 7 refuse; no rounding, normalization or guessed offset. | Hold |
| `copy-entity` | Explicit authorized document-local copy retains original E1 and creates `inline-E2`, with the same admitted reference `subject-17` and label. Duplicate E1 as two occurrences refuses; no identity merge or inferred cross-resource permission. | Prospective only |
| `delete-from-left` | From before E1 delete toward right, removing the whole E1; preserve P1 and adjacent exact bytes `Aé👩‍💻Z` 15/8/4; no automatic caret promise. | Prospective only |
| `delete-from-right` | From after E1 delete toward left, with exactly the same whole deletion and retained identities/bytes. | Prospective only |
| `delete-undo-redo` | Hypothetical qualified local undo restores exact E1/type/ref/label/edges and original text in a checked successor revision, not E2; redo removes E1 again. Plain-label substitution is not restoration. | Prospective only; actual history Hold |
| `selection-crossing` | Forward left 1/1/1 through all E1 to right 11/5/1; backward exchanges the endpoints without losing original anchor/focus roles or each affinity. Existing block-byte-only form cannot infer this candidate range. | Hold pending explicit coordinate contract |
| `mark-overlap` | Candidate explicit text-only Bold partition left bytes [1,3) (é) and right [0,11) (complete emoji), leaving E1 unchanged. No hidden style on the entity or current cross-edge API claim. | Hold pending qualified mark policy |
| `lossy-text-export` | Proposed explicit inert-label fallback ordinary `Aé@Ada👩‍💻Z` exactly 19 bytes, with typed itemized E1/type/reference/protected-edge and selection-semantic losses. Exact source/route/target and reviewed report before consent; do not silently export. | Hold pending qualified typed fallback |
| `unsupported-required-feature` | Unknown required entity meaning refuses target admission, retains original source; no stripping, flattening or unknown-field passthrough success. | Hold |
| `identity-or-plain-text-drift` | Changed label absent explicit entity update, missing E1/type/ref, duplicated E1, replacement characters or changed ordinary UTF bytes all fail comparison; never report this as lossless. | Hold |

Mutation and translation must use exact live lineage/revision/identity
and reviewed edge semantics. A stale, foreign or removed endpoint
cannot be rebound to a plausible adjacent byte or reinterpreted as the
label. The exact deletion trace above does not establish a general
join rule: combining characters and ZWJ sequences can interact across
newly adjacent text. Future qualified changes must recalculate exact
surviving segmentation and explicitly report accepted anchor mapping
or refusal under a reviewed rule. Distinguish invalid caller input
from legitimate checked mapping through an accepted edit. Retain
original anchor/focus direction and affinities, including at both
entity edges; no unreviewed collapse or nearest-entity rule. Define
whole-entity crossing, deletion, selection and any inline style
partition before exposing editing commands.

Candidate command validation, allocation budget, identity collisions,
adjacent text/marks, selection mapping, history and all required
projections must be checked before publishing an atomic change; refusal
cannot change live document, revision, marks, usable selection or
history. Entity restoration under [history](../contracts/history-contract.md)
must retain the exact original occurrence identity; an intentional
copy must allocate a distinct identity. Retirement/restore semantics,
property budgets and history accounting need review under the
[validation contract](../contracts/validation-contract.md) and existing
history record accounting. This document is not an implemented rule for
new edit ranges, history or adapter intent.

## Portable features, custom properties and fallback

Both identified candidates need a reviewed recognized schema/feature
identity and versioned codec mapping. A descriptor alone cannot teach
the current engine a new entity or a new attributed mark. Pin the
model/codec/validation/segmentation and required feature identities,
exact bounded canonical label/ref/type/properties, occurrence identity,
protected boundaries and exact validation rules. Define actual
portable encode/decode, native and WASM acceptance, export/reimport,
canonical repeatability, collision/refusal rollback and upgrade routes
before any extension of portable v1 or SDK/bridge coordinates. Do not
invent a reserved sentinel, reinterpret ordinary literal text, assign
an existing mark an arbitrary custom property bag, or treat optional
opaque transport sidecars as entity authority.

The only suggested lossy output for the understood example is the
explicit inert label text listed in the case table. A future
target-qualified preview must report the exact occurrence identity
`inline-E1`, type `example.mention`, reference `subject-17`,
lost protected edges and atomic selection/edit semantics separately;
it does not report equivalent round trip merely from exact displayed
bytes. Authorize loss only after the exact current source digest and
context, recognized route/source/target version, destination and
complete loss entries are bound to explicit informed approval. Keep
original source intact; stale source, changed target/report, unknown
required entity meaning, invalid offset or any unexplained identity,
plain-text or normalization drift is **Hold/refusal**, not an implicit
migration. Current [codec compatibility](../contracts/codec-compatibility.md),
[import preview](../contracts/codec-import-preview.md) and
[explicit migration](../contracts/codec-migration.md) rules remain
unchanged. Unknown required input receives no compatible editable
target; do not flatten unknown data under the understood-label fallback.
No remote resolution, mention search, external identity disclosure,
cross-document permission, clipboard capability, or overwrite is granted
by this decision.

## Gates before implementation or support

1. Review explicit occurrence/type and reference/property rules,
   coordinate order/limits, recognized schema/feature/codec versions and
   compatible baseline; settle atom layout or prove the protected
   annotation alternative. No existing format/version is reinterpreted.
2. Require independent expected and actual traces for the cases above,
   plus boundary-conformance, combining/ZWJ seam, checked quota, identity
   collision, stale/foreign context, overlapping marks, copy and
   history rollback/selection projection. Ordinary baseline bytes,
   offsets, marks, history and compatible import/export stay exact.
3. Qualify independently on native Rust and production browser WASM,
   then exact SDK/DOM/React ownership, focused selection/renderer and
   explicitly authorized clipboard/export paths. Distinguish synthetic
   browser input, actual native surfaces and actual assistive behavior;
   no device, desktop, OS IME, physical screen reader or all-target
   coverage from desk arithmetic. Follow the
   [target matrix](../../quality/target-matrix.md) and separate S6
   acceptance. Unknown required support, data/identity loss,
   invalid/ambiguous endpoints or ordinary text drift holds the affected
   candidate, route or target; prefer keeping current ordinary text
   support rather than lowering its contract.

This ADR is the sole decision artifact. No schema/model/codec/runtime,
dependency, lock or acceptance-matrix changes; tests, builds, import/
export, history and actual renderer/device behavior **Not run**.

## Pinned evidence basis

Accepted source `f05cff26d74585ec1bc57f9607399b33cc2e315a`, tree
`8a3f29f07c5cb65f07fc50f9df07dd31d86dd1b9`. Independently
rehash-verified 14 exact input files (both Git and clean working bytes)
from the predeclared bank. Relevant source anchors include
[ordinary text replacement](../../../crates/solace-core/src/text_edits.rs),
[ordinary mark edits](../../../crates/solace-core/src/mark_edits.rs)
and the [SDK command coordinates](../../../packages/sdk/src/commands.ts);
those existing implementations are evidence of baseline shape, not
entity support.

| Accepted bank input | Bytes | SHA-256 |
| --- | ---: | --- |
| [`crates/solace-core/src/model.rs`](../../../crates/solace-core/src/model.rs) | 12743 | `8f277186ec6fe2b4a93d131d6962cc8ec85f78cd3ea97dec95827380f49490ee` |
| [`crates/solace-core/src/rich_text.rs`](../../../crates/solace-core/src/rich_text.rs) | 9692 | `9ef00382229206a21fe88d4b92eea6bd29cf3ee822c24f46d6fcac545579e17d` |
| [`crates/solace-core/src/block_schema.rs`](../../../crates/solace-core/src/block_schema.rs) | 27908 | `ce127cf862ded7cd1f9a4f4bb14b549c474ac4cb9eaac9d91fa4bee018bd0e70` |
| [`crates/solace-core/src/text_offsets.rs`](../../../crates/solace-core/src/text_offsets.rs) | 12803 | `ded8b2b922944608da139746b0a59d3e50e5c91393cce80820e71ef611533d3b` |
| [`crates/solace-core/src/selection_mapping.rs`](../../../crates/solace-core/src/selection_mapping.rs) | 31016 | `57751266b46fa75ee36aeb454e167945efdf45e21fb9dfccd9ac06a243dd6848` |
| [`crates/solace-core/src/transaction_input.rs`](../../../crates/solace-core/src/transaction_input.rs) | 7836 | `e5704bddc146934dc393d6b3a2bfc32a91c884eebc0e335e59f397384bd568c0` |
| [`crates/solace-codec/tests/import_preview.rs`](../../../crates/solace-codec/tests/import_preview.rs) | 14739 | `94c500e1d0ebefe78d70091d2f088374521d2354e7d37e3008d734cd54a064cb` |
| [`crates/solace-codec/tests/opaque_extensions.rs`](../../../crates/solace-codec/tests/opaque_extensions.rs) | 12416 | `b28efbe285a193df9ca13c7df44693b89920ad89936acb69a9c46600cf4b90be` |
| [`docs/architecture/adr/extension-contract.md`](../../../docs/architecture/adr/extension-contract.md) | 18230 | `a7e2b0b4c31410ad04447583d03707ed8fc78632ec7bd2978c6adfc6bb9f771a` |
| [`docs/architecture/contracts/portable-format.md`](../../../docs/architecture/contracts/portable-format.md) | 20417 | `30436c46233b162e5c8d470c920c2a9718e0cc26459ec5623b38adde373b6e1d` |
| [`docs/architecture/contracts/selection-offsets.md`](../../../docs/architecture/contracts/selection-offsets.md) | 13676 | `532d7f432e17ccb675c2b211d955d90d589b6248508fe962546c2f1583c10a17` |
| [`docs/quality/target-matrix.md`](../../../docs/quality/target-matrix.md) | 15051 | `30dbde6e39948ad06051631a32376998bdbc23c78f449f8ac0afb91faf4bcbbe` |
| [`packages/sdk/src/selection.ts`](../../../packages/sdk/src/selection.ts) | 21413 | `e27a4111d20518d2636b73aa9a4898435254b260beab6c45340ed1efac43655a` |
| [`packages/dom/src/selection-map.ts`](../../../packages/dom/src/selection-map.ts) | 17179 | `4cff40894e2a717d638829a5ecbdb673a03e09f13580a7b9ba02324b1f71c7ef` |
