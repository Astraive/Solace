# EDT-031: whiteboard and freeform canvas scope decision

**Status: optional S7 architecture decision; separate board candidate
deferred, embedded live canvas excluded from the current text-editor
scope.** This is a scoped design decision, not a new product, package,
renderer, storage format, external dependency, license, compatibility
claim, runtime observation, collaboration implementation, or release.
Track this in [EDT-031](https://github.com/Astraive/Solace/issues/76);
the two hard prerequisites [EDT-001](https://github.com/Astraive/Solace/issues/61)
and [CORE-001](https://github.com/Astraive/Solace/issues/5) are
closed/completed at the reviewed source. Keep the existing initial text
editor and S0–S5 gate requirements intact.

## Decision: defer separated optional workspace/product resource

Prefer an independently evaluated **board resource owned by a separate
workspace host or explicitly approved product** for a possible later
whiteboard/freeform canvas experience, rather than putting arbitrary
drawing state in the canonical text document. Do not admit an embedded
live canvas block, create a new package/app, choose a commercial or
open-source library, assume any vendor offering or license, or enable
board rendering in the first-party editor today. No board or embedded
canvas candidate is supported or required for the current text-editor
baseline. This is a specific defer/exclude rationale, not an
implementation plan swapped for accepted runtime evidence.

The [embeddable editor contract](composed-editor-boundary.md) makes
the standard document surface, optional chrome and independently
admitted descriptors consume the same checked host-owned SDK session.
The [canonical document semantics](../contracts/document-semantics.md)
bind a session to a known schema, stable document/block identity,
ordered tree, text/mark semantics, bounded operations and one
authoritative revision/history path. The initial review schema names
group, paragraph and heading with the exact admitted properties and
marks. A visual coordinate, drawing shape, board item ID or file is
not a core block or text offset; an absent descriptor or arbitrary
geometry is not a request to expand that schema.

The [workspace product scope](../decisions/workspace-product-scope.md)
and [expanded workspace profile](../decisions/expanded-workspace-profile.md)
distinguish workspace identity/navigation/storage and optional future
profiles from portable document authority. A future host might offer a
separate board alongside a document, subject to an explicit owner
decision and independent board capability. This does not authorize a
new workspace feature or require the editor SDK, DOM/React adapters,
core, codec or native surfaces to depend on that host or a canvas
renderer. Keep [workspace import boundaries](../decisions/workspace-boundaries.md),
[monorepo layout](../monorepo-layout.md) and
[SDK direction](../sdk-and-adapters.md) intact; no new source/package
edge, identity, registry name or product dependency follows here.

The optional pure [layout scope](../layout-package.md) concerns neutral
presentation regions and canonical document references, not an
independent editable drawing/tree or tool. A layout panel cannot make
canvas shapes document blocks or grant access to a different board.
A board's content authority would need its own later reviewed boundary.
Do not extend the current layout, themes or editor packages by analogy.

## Options compared

| Option | Benefit / possible user workflow | Boundary and risk | Disposition |
| --- | --- | --- | --- |
| Embed a live editable freeform canvas as a new document block | A note may visually contain sticky notes, drawn shapes, link edges and editable drawing content in-line. | Requires a reviewed block/extension type, exact schema and codec compatibility, resource ownership, geometry and selection/input responsibilities, stable IDs, independent host qualification and a bounded nontext data model; cannot introduce arbitrary drawing into paragraph fields or replace canonical text authority. Risk of per-edit large serialization, two undo/selection models, accessibility/unsupported-rendering gaps and irreversible loss on import. | **Defer/exclude** from current first-party text editor, baseline dependency graph and supported targets. No current live canvas block, renderer, or compatible import. |
| Independent board resource in a separately approved workspace/product host | Sticky notes, shapes, links or strokes may use their own appropriate board-local representation and interactions while a text editor remains standalone. A host could provide separate navigation or an explicitly reviewed reference in a future release. | Requires its own actor/resource authorization, board file/version, geometry/model/renderer, history, asset/backup, collaboration and accessibility decisions. Host arrangement/reference does not grant board access or alter the document's core semantics. Cross-resource operations have independent authority/failure and no assumed atomicity. | **Preferred direction for future investigation only; Hold all actual board capability** until separate scope and exact evidence. No new product member or dependency selected. |
| Put raw canvas blobs/coordinates into existing text, known schema fields or unknown live blocks, or require a canvas vendor/runtime across all editors | Appears quicker but makes ordinary editing depend on drawing state. | Violates bounded schema/portable compatibility or misinterprets inert text/sidecars; grants no renderer or resource authority; risks hidden cross-model mutation, dependency and unsupported data loss. | **Reject the architecture**; preserve the existing approved text path without any board requirement. |

A future admission may choose an opaque, bounded, explicitly reviewed
resource reference/presentation capability under the
[extension contract](extension-contract.md). This decision does **not**
create a `boardRef` property, canvas block type, canonical board file
grammar, resource ID schema, URL convention, live link, plugin,
executable payload or renderer. Even a currently valid ordinary text
link or raw text string is not a new embed capability. The host must
explicitly resolve a separately admitted reference to the exact current
authorized board/resource context; unavailable, stale, deleted or
unauthorized resources cannot silently create a new board, trigger a
network fetch, invent a reference, duplicate content, or acquire a
renderer. Preserve the original text and source data. Any future
accessible read-only unavailable representation has its own actual
qualification before support is claimed.

## Responsibilities a separate board would need to qualify

These are prospective criteria and open choices, not selected
implementations, concrete APIs, physical-device claims or target
benchmarks. Until qualified, leave the feature unavailable rather than
silently reinterpret document content.

| Domain | Separate board candidate | Text editor / portable boundary and qualification gap |
| --- | --- | --- |
| File, identity and interoperability | Separate resource identity, owning scope/authorization and immutable versioned file/snapshot grammar; decide asset closure, original bytes, checked bounded import/export and loss reporting, recovery, backup, migration and exact supported external formats independently. | A portable document is not a board file, workspace asset inventory, permission, storage handle or complete backup. An unknown board format must not become an editable text-model block by parsing or dropping fields. Never silently simplify, re-ID or lose required/opaque data. |
| Geometry and input | Independently decide board-local coordinate units, transforms, viewport/hit tests, stable item/group/link IDs, ordering/layers, bounds on shape count/stroke points/extents and finite numeric values. Sticky text and edges are distinct from document selections. | Document caret/selection positions are checked text offsets and stable block references, not pointer coordinates or geometry. Board interactions must not create guessed text commands or renderer-ahead model state. No canvas/drawing coordinate handling in core text fast path. |
| Undo, redo, command and recovery | Independent board history and revision, non-color visible selected state and focus, explicit operation authorization, cancellation and recovery. Any cross-resource action needs a separately reviewed authority/order/completion contract. | Preserve [text history](../contracts/history-contract.md), [change-set](../contracts/change-sets.md) semantics and the checked document lineage. An independent board move never consumes a text undo entry, advances text revision or emits a text delta. Do not combine undo stacks or guess a caret/history mapping. |
| Accessibility and presentation | Plan actual keyboard navigation, logical focus order, named roles/actions, non-color interaction cues, movement/resize/delete alternatives and nonvisual/readable item/link summaries. Preserve users' own content/colors independent of monochrome chrome. | Raster proximity, drawn labels or a mouse/pointer trace do not establish screen-reader behavior or accessible keyboard interaction. Need actual independently qualified browser and assistive/physical target evidence for each claimed capability, including empty/unavailable board and return focus. No assumed current canvas renderer. |
| Resource use and lifecycle | Independent caps on decoded/imported content, assets, item counts/geometry, memory/CPU/draw scheduling, lazy admitted loading, cancellation/disposal and error/offline behavior. Explicit host-controlled resource read/file consent; no automatic external URLs/scripts. Independent measured workloads and resource/failure controls. | No geometry, drawing serialization, rendering or large media copy on ordinary text-input path; no hidden mandatory visual dependency, whole-board snapshot during text typing, or board serialization in core compact change records. No generalized performance conclusion from architecture. |
| Collaboration, sharing and security | Separate identity/resource capabilities, authorized collaboration membership, version/conflict/merge and undo policy, presence/selection, offline buffering, revocation and independent snapshots/asset recovery. Decide and qualify actual concurrency and failure model. | [Existing document collaboration authority](../decisions/collaboration-authority.md) and [workspace sync scope](../workspace-and-sync.md) do not select or qualify a board CRDT, transport, shared room, authority, history or cross-resource commit. No credential, role, grant or shared-state resurrection from a portable board/text reference. |

Use the existing [accessibility smoke policy](../../uiux/review/editor-accessibility-smoke.md)
and [benchmark methods](../../guides/benchmarking.md) when/if an actual
separate target is later admitted; actual board-specific keyboard,
focus, accessibility and performance evidence remains Not run.
Design comparison does not claim browser, native/mobile, desktop,
rendering engine, vector editor, file interoperability, collaboration
or whiteboard parity. No external code/assets, vendor package,
licensing assertions or provider account were selected or used.

## Portable document and core fast-path seam

The [portable-format v1 contract](../contracts/portable-format.md)
has exact UTF-8 JSON envelope and block fields, known schema/feature
identities, checked types/props/children/text/marks, canonical export
and bounded validation. The [codec compatibility contract](../contracts/codec-compatibility.md)
and [migration contract](../contracts/codec-migration.md) preserve
unknown/unsupported input and require a compatible or explicitly
approved loss path; no guessed format or partial editable adoption.
Do not amend them for whiteboard here.

* Introducing raw drawing state into the root envelope or known
  block structural fields is unsupported. Current v1 contract
  refuses unknown structural fields even when other required fields
  are missing; a known paragraph's properties are the exact
  schema-approved record. Arbitrary geometry is not implied by SDK
  extensibility or JSON's general expressiveness.
* A new live canvas/shape block or unknown required board feature is
  not recognized by the present reviewed schema. Optional declaration
  cannot grant unknown block semantics or load a plugin. Neither
  an untrusted field nor a guessed renderer bypasses the checked core.
* A serialized drawing string placed in a valid plain-text value is
  only text. Do not reinterpret it as a live drawing or special
  renderer, nor fabricate a codec rejection for ordinary valid text.
* The existing unknown optional feature rule is a bounded
  transport-only sidecar at exact stable document/block association,
  declared feature identity and admissible canonical value. It is
  inert and cannot define document text semantics, board content
  authority, layout or renderer behavior. Preserve its exact value
  when the existing qualified host/codec path can; Hold/reject loss,
  identity/type change or association break without explicit
  compatible transformation or approved loss. A sidecar is not
  an admitted canvas feature and does not grant a live board block,
  resource resolution or execution. Do not create one in ordinary
  text input just because the codec may preserve transport-only data.

A new board file or reference would therefore need its own
reviewed bounded schema/version and actual compatible producer/consumer
and preservation evidence, separate renderer/host scope, explicit
reference/asset authorization and fail-closed import/export/rollback.
Do not promise portable board round-trip from a text-document receipt.
If a future reference cannot be preserved exactly, hold any unsupported
operation and retain original source/committed snapshot rather than
silently lose content. The original known text-only path stays
independent of the board, and ordinary core validation, change
publication, history, selection and typed failure semantics remain
unchanged.

## Original synthetic decision review: independent board and untouched text

The independently predeclared expected-only source bank is 10,894
bytes, SHA-256
`8d5048eee8723cfd3538da5e94080f84d4726921736fb0d49dc8a06b01a87222`.
Its text witness is the **existing unchanged original**
[A-ink portable fixture](../../../tests/fixtures/wasm/handles-v1/A-ink.json)
(399 bytes, SHA-256
`22a529776a71a814633a94cc53b9bf53ef3b43dd506e9718e98869049dd82937`).
Actual owner desk readback parsed that exact literal ASCII JSON and
compared its canonical-shape sorted-key/no-whitespace serialization
to the same original bytes. This narrow desk check is **not** a Solace
codec execution, browser round trip or engine mutation, and the
existing historical fixture's actual qualification is not
reattributed here. It gives the precise original untouched witness
for a design comparison, with no new text model or data loss.

The witness contains `solace.document` v1, `utf8-json`,
`solace.review-core` v1, `core-validation-v1` and
`uax29-17.0.0-default-egc`, document `doc-w`, ordered root
`[P1]`, one `paragraph` P1 with literal text `ink`, empty
properties/children/marks and no required/optional features.
Illustrative held revision `hypothetical-r0`, selection P1
UTF-8 byte / UTF-16 / grapheme 3, after affinity, and ordinary existing
text history are **expected-only** model facts; no actual revision,
selection or history was read. All three indices are independently
valid ends of the three ASCII characters. Preserve every original byte
and ID.

The following independent board data is a conceptual original synthetic
host-only review example, not a canonical wire schema, renderer,
board permission, file, resource capability or product prototype:

| Separate host resource | Original illustrative values |
| --- | --- |
| Board identity | `board-fixture-1`, owner scope `workspace-fixture-1`, illustrative `board-r0`, board-local integer units (not browser or text offsets). |
| `sticky-1` | sticky, text `Quiet note`, x=10 y=20 width=80 height=40 |
| `shape-1` | rectangle, x=110 y=20 width=40 height=30 |
| `link-1` | link from sticky-1 to shape-1 |
| `stroke-1` | stroke, points (5,5), (7,8), (9,5) |

Hypothesize a board-local update of sticky-1 x=10 to x=11 and
board-r0 to board-r1. The independent fixture explicitly grants
**no actual mutation authority**. The owner performed only a disposable
in-memory copy of the conceptual metadata, verified the original board
and exact original document bytes were unchanged, and contrasted the
separate resource with invalid proposals against the actual accepted
portable-format/schema rules. No SDK/core, codec, UI, renderer,
storage, workspace, network, provider or collaboration call ran.
The separate model changes neither held conceptual text revision,
selection nor history. This is the accepted design boundary, not a
simulation of a real board implementation.

### Decision-level positive and negative contrasts

For the desk negative copies, independently add a proposed root
`canvasState`, an unknown block structural `x`, an unknown live
`canvas` type, unapproved paragraph `properties.x`, and an invented
required feature; compare the exact shape/type/feature against the
accepted source. The copies are not admitted documents or executed
codec inputs. The sidecar contrast is distinct hypothetical input
with optional undeclared-semantics token `example.fixture-board@1`
**declared** in the copy's optionalFeatures and inert bounded value
associated with P1. It is not a modification/admission of original A,
not a new extension and not a runtime preservation claim. For example,
the desk copy uses inert `{"fixture":"inert"}` only. A raw value is
data, not a plugin or board instance. Retain the original exact witness
rather than converting or dropping anything.

All 12 independently predeclared rows were reviewed under the
existing authority/compatibility contracts and the specific deferred
scope. The following are **owner observed desk dispositions for the
proposals**, not actual product/runtime rejection receipts.
Every runtime row remains Not run.

| Independent synthetic case | Owner desk disposition |
| --- | --- |
| `host-separate` | Accept separate optional host/product boundary as design direction only; held doc-w/P1 ink and exact original bytes unchanged. |
| `future-embedding` | Hold any embedded live canvas or guessed board link/ref until explicitly approved schema/codec/resource/host/accessibility and target evidence. |
| `independent-board-edit` | Hypothetical board-local x10→11, board-r0→board-r1 only if later authorized and implemented; held text document, selection/history unchanged; no real mutation authorized. |
| `raw-envelope` | Reject proposed unknown top-level canvasState under current portable v1 (schema-mismatch / unsupported-format-field expected); no partial adoption. |
| `raw-block-field` | Reject raw x/drawingState structural addition to P1 (schema-mismatch / unsupported-format-field expected); no partial adoption. |
| `unknown-block` | Reject unknown live canvas/shape block (schema-mismatch / unknown-block-type expected), regardless of optional token; no substitute block. |
| `known-schema-property` | Reject/Hold unapproved geometry/property within known paragraph schema; do not widen shape or guess loss handling. |
| `misusing-text` | Design Hold as a live canvas approach; an ordinary literal serialized string remains text, not a renderer/evaluation instruction. Do not fabricate codec refusal for valid plain text. |
| `required-feature` | Reject invented unsupported required feature (schema-mismatch / unsupported-required-feature expected); preserve original, no partial adoption. |
| `optional-sidecar` | Conditional existing opaque transport-only rule, exact declared bounded canonical value and doc/block/token association; no current board capability, render, authority or modification of original A. |
| `sidecar-association-loss` | Hold/reject any association break, dropping, rewriting or reinterpretation absent compatible preservation or explicit approved loss/migration; source retained. |
| `release-scope` | Hold any mandatory S5 text parity or supported target claim for these optional board candidates; independent future scope/gate/evidence only. |

The desk check independently established exact original file/shape
and immutable original bytes before/after all proposed in-memory
copies; no accepted document was modified or exported, and no actual
core rejection/selection/history result was fabricated. Real new
canvas/reference/opaque transformation, engine/host/renderer parity,
accessibility, resource, geometry and collaboration cases are
explicitly Not run; current supported targets are empty.

## Explicit scope exclusion and re-entry conditions

Treat whiteboard/freeform canvas as a later optional parity candidate,
not an S5 initial text-editor requirement or a promise of competitor
parity. Preserve the existing
[release surface](../../release/public-surface.md),
[target matrix](../../quality/target-matrix.md) and
[acceptance gates](../../project/management/delivery/acceptance-gates.md).
No mandated baseline criterion, target or hard prerequisite is added,
waived or passed; retain all existing support/release exclusions.
The distinct [SQA-S7 #819](https://github.com/Astraive/Solace/issues/819)
gate must review the exact decision outcome or independently qualified
in-scope later capabilities, together with its actual hard predecessors.

Reopen only after (1) applicable owner-approved product/host scope and
dependency decision, (2) exact board schema/geometry/version/resource,
history/collaboration and loss/recovery boundary, and any approved
embedded reference's checked core/codec/SDK/host responsibilities,
(3) actual independently reviewed artifact/target-specific positive
and negative authority, accessibility, import/export, resource and
optional collaboration receipts, and (4) separate explicit release and
licensing/provenance review for any selected dependencies/assets.
No actual external package, license grant, asset or renderer admitted
by this decision. Default text editing remains the already agreed
separate path, not a newly certified runtime.

## Exact source identities and performed desk checks

Reviewed accepted normal main `6e726cb1323258887b377b869023e93bd16088a3`,
tree `b21e8a8a5234b610d37ad40df4c04c834e87351a`. The owner compared all 13 independently
predeclared accepted source pins plus 13 additional architecture/
release/lock anchors against actual Git and working bytes. Exact
399-byte original witness round-trip **desk serialization only**,
all 12 expected cases and original preservation were checked as above.
Only this one decision document is proposed; no implementation,
baseline source, fixture, manifest or lock was changed.

| Accepted anchor | Bytes | SHA-256 |
| --- | ---: | --- |
| `docs/architecture/contracts/portable-format.md` | 20417 | `30436c46233b162e5c8d470c920c2a9718e0cc26459ec5623b38adde373b6e1d` |
| `docs/architecture/contracts/codec-compatibility.md` | 24589 | `a88235534398a59ac795d3f8e9fff94fce3d85184a4ed843b19fa49ee95c01a1` |
| `docs/architecture/contracts/document-semantics.md` | 9729 | `2430bffd61866fc5003bb01600a932370ae3aac5336b392dbab97ef62d3e056d` |
| `docs/architecture/contracts/change-sets.md` | 19976 | `f7b77dc5917676b84a750aaa019428c4d74656f82262615ba34e154676c603f6` |
| `docs/architecture/contracts/history-contract.md` | 15740 | `5ea116ae41a0e93fb74cf8316b0ca2f1352577c77aa25a40eefadafdb1596bc0` |
| `docs/architecture/sdk-and-adapters.md` | 8867 | `beb921578bfa1b62509b3da6f1b709411f24d972db5c56376279da5d5268f023` |
| `docs/architecture/monorepo-layout.md` | 5481 | `a8d0361e6b80be4168399404cdd0b187afce03bf9b422b8f08d54d04e29fab85` |
| `docs/architecture/workspace-and-sync.md` | 3355 | `d785370c788d0606e804211f56c641147349aa1fc2e0e21d571a1070222af69d` |
| `docs/quality/target-matrix.md` | 15051 | `30dbde6e39948ad06051631a32376998bdbc23c78f449f8ac0afb91faf4bcbbe` |
| `docs/project/management/delivery/acceptance-gates.md` | 3436 | `7763406a5f14180cc001d1465fca8bafc161d314ce80eeb2c8e3c417b3309ee1` |
| `tests/fixtures/wasm/handles-v1/A-ink.json` | 399 | `22a529776a71a814633a94cc53b9bf53ef3b43dd506e9718e98869049dd82937` |
| `bun.lock` | 3477 | `cb1ddba46aaff304d3dbb3745d46a9c77dce05c45f6169c374927a7935912934` |
| `Cargo.lock` | 4996 | `c24bade51d1e32018bf4493ce0e9be1c0fd07d5997799660869ac2b8c4fc9ef6` |
| `docs/architecture/adr/composed-editor-boundary.md` | 23262 | `734251ea8b4f2f2b5ad53958b07269b4cbdceb6c79b21b176439c62168a53af7` |
| `docs/architecture/adr/extension-contract.md` | 18230 | `a7e2b0b4c31410ad04447583d03707ed8fc78632ec7bd2978c6adfc6bb9f771a` |
| `docs/architecture/decisions/workspace-boundaries.md` | 12459 | `e88f24225bf401c11944c4b6641ab94fefe9ba372580d911993b1a68a8fa7ae8` |
| `docs/architecture/decisions/workspace-product-scope.md` | 16460 | `dc32c024969e95f1cf1da49d95edf99804479794caa9aa0d27ca3830bc6fedd1` |
| `docs/architecture/decisions/expanded-workspace-profile.md` | 21429 | `ce0eeb50ba962eab8a3e8a4612df043ae22809eb7a0c49ea9088197f8c37fdf3` |
| `docs/architecture/layout-package.md` | 18821 | `ae727d992d63ae3884fa2c215b875df23b80c8e312c7bd58dbf87d5958c5df32` |
| `docs/architecture/contracts/codec-migration.md` | 6243 | `7fac0097418c757db7c9cee18bae294f954651f9add28a68821c89e1e435b1e3` |
| `docs/architecture/decisions/collaboration-authority.md` | 24062 | `cd472124380fd9747bf01171561018886238c3a430707bfe37ecb23663b91052` |
| `docs/guides/benchmarking.md` | 4833 | `3b6a9bb4046201c447916d00c9c513004fcf8a0da013e0ebf7cc1e6760adac62` |
| `docs/uiux/review/editor-accessibility-smoke.md` | 5694 | `94a79f8fc7a27bb884a2bdeedf4ad9a1d802722ee7c3434d3e027e9e34c4c174` |
| `docs/release/public-surface.md` | 10419 | `3822ab26fa6007186c5be163f21781f9ae6a5ebbcf0ff10abc5c295e7627e1d1` |
| `package.json` | 471 | `b62eedfeae0c0d2e07451f95c03d032855b1f6277f70fedeab037d93dba2e454` |
| `Cargo.toml` | 143 | `ab967e4171c6210fd2047e963292946ed910f9edcb5e3839f24263801033c46d` |

Independent design reviewer disposition and owner decision belong to
the issue/PR record. No actual whiteboard, canvas, rendering,
interoperability, device, deployment, release, license or mandatory
gate support follows from this document.
