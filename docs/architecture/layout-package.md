# LAYOUT-001: presentation layout ownership and package boundary

**Status: optional S7 architecture decision, not implementation.**
This specification proposes the layout ownership and host contract
for later reviewable implementation. It does not create a package,
register a dependency, modify a document, enable a layout API,
or qualify an initial release, runtime, device, or S2 gate.
Track this decision in [LAYOUT-001](https://github.com/Astraive/Solace/issues/78).
The accepted prerequisites at the reviewed source are
[FND-001](https://github.com/Astraive/Solace/issues/4),
[WORK-001](https://github.com/Astraive/Solace/issues/64),
[EDT-001](https://github.com/Astraive/Solace/issues/61), and
[THEMES-001](https://github.com/Astraive/Solace/issues/77).
The existing workspace boundaries and initial baseline decisions
remain intact; this is a separate proposed architecture amendment.

## Decision

Reserve the singular **`packages/layout`** boundary for pure TypeScript
presentation trees, constraints, page/shell layout presets, bounded
layout operations, and a neutral adapter contract. It owns the
semantics of arranging presentation regions, not document content or
the application that renders the arrangement. It consumes the
canonical neutral theme values from the separately reviewed
[theme decision](theme-package.md) and must never import React, DOM,
UI components, a concrete document renderer, editor internals,
workspace apps, engine authority, persistence, or server.
A later reviewed implementation may use neutral effective viewport
and geometry inputs; reading a browser/native view or host environment
is the adapter's responsibility, not part of the pure layout core.

The Rust document core is still the one canonical owner of editable
block identity, ordering, text, inline marks, validated properties,
revisions, transactions, and history. The [document semantics
contract](contracts/document-semantics.md) and [selection offsets
contract](contracts/selection-offsets.md) are unchanged. A layout
region can hold a bounded reference to a document or canonical
anchor/region binding, but never owns another mutable representation
of document content. Layout identity and preference revision are
distinct from the document's identity, lineage and content revision.
Neither a layout command nor a visual layout is evidence that an
edit was accepted, saved, or authorized.

Layout is optional host composition, including shell and page
regions around an embedded document. A headless SDK consumer,
vanilla DOM/React host or ready-to-embed editor must remain usable
without a layout package, workspace app, persistence service,
custom theme, or server. Avoid hardwiring a workspace page shell
inside the composer or treating a customized page arrangement as
a new document model. Layout state belongs to the authorized host
scope and separate layout candidate/validation boundary. The host
owns permission, selection/activation, atomic publication in that
scope and separately requested storage or sync. The pure package
does not authorize, save, synchronize, fetch, or render anything.

## Package graph and boundaries

The [historical monorepo plan](monorepo-layout.md) contains nine
original planned TypeScript members and an additive tenth MCP
member, seven Rust crates and four apps. The separate reviewed
theme decision reserves one further planned package for eleven
including MCP. With this proposed layout boundary the full planned
expansion is **twelve including MCP**. For clarity the original
eleven package/editor-experience graph (nine original + themes +
layout) is listed below, followed by the already accepted additive
MCP boundary. This reconciles the requested eleven-package
architecture without erasing the separately accepted MCP scope
or silently creating a package. Historical inventory and existing
[allowed direct imports](decisions/workspace-boundaries.md) remain
unchanged. No new package manifests or source edges are admitted by
this document. Any implementation/edge addition needs its own
review and actual target qualification.

| Original/editor-experience boundary | Ownership | Current historical direct imports / proposed pure-data change |
| --- | --- | --- |
| `packages/sdk` | Headless checked sessions, document command/data and engine binding interface | None internally; no layout/theme import, no app/renderer authority. |
| `packages/dom` | Native input and selection adaptation, exact accepted document projection and recovery | SDK. No new layout/document model. |
| `packages/react` | React adapter lifecycle of an externally owned document session | DOM. No new layout or workspace ownership. |
| `packages/editor` | Optional composed document surface and chrome | React, extensions, UI, icons. No mandatory layout/app service. A later explicit optional host composition interface may present it in a region. |
| `packages/extensions` | Opt-in reviewed block, command, renderer, codec descriptor boundaries | SDK. Not a second document tree or independent layout mutation path. |
| `packages/mobile` | Native-surface/React Native adapter lifecycle through supported SDK | SDK. Neutral data/geometry adaptation only through a later separately approved delivery path; no web UI imports. |
| `packages/test-kit` | Synthetic fixtures and harnesses | None internally; production must not import it. |
| `packages/ui` | Accessible interactions, semantic state/chrome and scoped styles | Existing no internal direct edge; proposed pure themes consumption per THEMES-001 only after extraction review. No layout authority. |
| `packages/icons` | Original SVG glyphs and fixed geometry | None internally. Icons are presentation inputs, not layout regions or document content. |
| `packages/themes` (planned) | Canonical independent role data, preset registry, validator and resolver | None internally; reviewed THEMES-001 direction, not a current workspace member. |
| `packages/layout` (proposed) | Pure presentation tree, constraints, checked region/preset candidate operations and adapter data contract | Proposed neutral `themes` data dependency only. Never imports UI, DOM, React, SDK, editor, renderer, app, storage or server. |

The additive `packages/mcp` boundary remains the separately chosen
optional MCP integration wrapper with no internal production imports.
Its host-injected scoped interface does not gain direct layout or
engine write privileges. A future explicit approved host capability
may propose a layout operation using the same neutral checked
boundary as human-facing controls, without making MCP a dependency
of UI, layout, editor or themes. This is the twelfth planned
TypeScript boundary in the extended count, not a change to the
original eleven boundaries or a claim of delivery.

Proposed layout consumption adds only outward presentation access.
Source arrows below point from an importer to a dependency;
immutable data flows from the pure owners toward consumers. Solid
baseline editor arrows are existing design edges; the new layout
and themes arrows are candidates for a later approved dependency
review, not present source imports.

```text
Existing document/editor path:
  editor --> react --> dom --> sdk
  editor --> extensions --> sdk
  editor --> ui
  editor --> icons
  mobile --> sdk

Proposed presentation-only path (separate later edge review):
  host / renderer adapter --> layout --> themes
  ui / scope projection -------------> themes
  optionally composed host ----------> layout (only if explicitly reviewed)
  native adapter <--- neutral resolved theme/layout data artifact

  themes --> no Solace production imports
  layout --> themes only
  core / codec / SDK --> no themes/layout/UI/renderer imports
```

The proposed graph is acyclic: pure themes is a leaf dependency,
pure layout depends only on it, outward presentation consumers may
read their approved data and never reverse the dependency. The
existing document and editor path is not amended to add a required
layout import. Keep the exact Vercel UI SDK behind the existing
reviewed presentation wrappers, not inside either pure owner or
the headless SDK/Rust engine. Current accepted UI pins
`@ui-sdk/core` and `@ui-sdk/react` to `0.1.0-beta.26`; no new
library or version, generated CSS, native library or runtime
product behavior is selected here. A native host receives a
separately reviewed neutral artifact or explicit approved data edge,
not web UI/DOM/React imports just to share geometry or theme values.
No additional direct app/mobile/editor edge or runtime package
exposure is approved by a diagram.

## Region identity is not document identity

| Concept | Authority and invariant |
| --- | --- |
| Layout profile/scope identity and accepted layout revision | Host-owned presentation configuration plus one validated layout candidate semantics. Controls shell/page region arrangement only, not editable document state. |
| Stable layout node/region ID | Unique within an admitted layout profile, stable across legal reorder/resize/geometry changes. Identifies presentation placement independent of the displayed document's actual identity. |
| Region/slot/adapter capability | References a separately admitted ordinary host slot or adapter interface; the host resolves it to an allowed renderer capability. An untrusted record cannot load or execute a renderer. |
| Document ID, lineage/revision and canonical block/anchor ID | Owned by the actual admitted document/session/core boundary. These are references, not copied text or a layout-owned block tree, and do not grant permission or prove existence. |
| Reference resolution | Authorized host verifies the corresponding current document/session and anchor; the pure layout layer only validates the neutral declared reference shape/slot capability under its reviewed scope. Unresolved/unauthorized content is shown as unavailable or held, without inventing a document or mutating it. |

A layout profile owns ordered presentation regions, not the source
document's ordered blocks. Layout node IDs and document block IDs can
look similar as strings; the validated types and authority are
different and never implicitly interchangeable. A host-chosen region
may frame a document view or reference an existing document/anchor
through the approved adapter; no layout leaf serializes copied
document text, marks, properties, duplicated canonical block lists,
editable HTML or another engine handle. Literal shell label text is
chrome metadata only and must not be used as editable document
content. References alone cannot authorize reads, exports, image
requests or edits. Renderer maps the current authorized document
projection and layout result together; it neither adds canonical
document state to the layout tree nor drives layout mutation directly.

Two distinct illustrative operations:

- **Move a shell panel or resize a presentation region.** The
  authorized host supplies the exact current layout profile and
  region ID, validates the proposed candidate constraints and
  ordering using the future layout authority, then publishes an
  accepted presentation successor in that layout scope. A mounted
  document's identity, content order, content revision, selection
  and local engine history are unaffected by this layout-only
  operation. Renderer may change geometry/focus according to its
  qualified host policy; no guessed document anchor is emitted.
- **Move an actual document block.** The host/adapter submits a
  legal checked document operation at the exact document context
  through the existing SDK/core authority. The host owns access
  decisions and SDK checks the supplied host authority at dequeue;
  the core validates canonical block IDs, parent/index and document
  context and determines the actual accepted state, revision,
  selection and history.
  The layout profile does not mutate its region tree to simulate a
  document edit. A later presentation operation, if separately
  requested and accepted, remains a distinct layout transition.

A theme or viewport change can resolve a different arrangement
of presentation values without becoming a document transaction.
Likewise accepted document changes may affect what a renderer
displays within a region, not grant permission to change the
layout profile. No cross-scope atomicity, synchronized edits,
layout undo stack, durable layout commit or device behavior is
qualified here. The host's eventual layout persistence/recovery,
permission and render duties remain distinct from pure candidate
validation and from document durability.

## Baseline ownership reconciliation (no status rewrite)

| Accepted boundary | Existing responsibilities retained | Future layout-only addition |
| --- | --- | --- |
| [FND-001](decisions/workspace-boundaries.md) | One canonical Rust editing authority; headless SDK, renderer and host ownership with explicit import allowlist. | Add a neutral geometry/preset boundary only through reviewed new edges; no second document store, current import, package placeholder or runtime status change. |
| [WORK-001](decisions/workspace-product-scope.md) and [workspace/sync](workspace-and-sync.md) | Workspace owns page lifecycle, metadata, permissions, storage, assets and host navigation; local edits do not require server/network confirmation. | Host may store/select a layout profile as separate presentation configuration beside a canonical page reference; pure layout does not own pages, storage, accounts or durability. |
| [EDT-001](adr/composed-editor-boundary.md) | Optional composed editor attaches to the external authorized SDK session; chrome is optional; no app navigation or persistence authority. | A host may place the composer and separately chosen controls in approved regions; composer remains usable without the layout package, and uses real accepted document projection. |
| [THEMES-001](theme-package.md) and [authoring standard](../standards/theme-authoring.md) | Proposed single neutral canonical theme data/validation/resolution, baseline existing scoped UI retained, explicit host customization. | Layout consumes canonical resolved theme roles only. It may resolve bounded geometry constraints using those values and explicit host metrics; no competing theme registry or CSS/runtime renderer ownership. |
| [Monochrome token contract](../design/monochrome-token-contract.md), [design system](../standards/design-system.md), and [layout and copy guidance](../uiux/foundation/layout-and-copy.md) | UI owns meaningful labels, focus/selection state cues, theme variables, scoped presentation primitives and original glyphs; stock appearance and content colors separate. | Layout may arrange and size host regions; UI/wrapper/host renders actual accessible focus and controls at target. No claim about current renderer layout, actual gestures, mobile, AT or S2 acceptance from the decision. |

The [layout authoring contract](../design/layout-authoring-contract.md)
records shared future human/agent proposal boundaries and
deterministic validation direction. Exact concrete typed layout tree,
registered region/slot vocabulary and tested limits belong to later
[LAYOUT-002](https://github.com/Astraive/Solace/issues/79) and
separate operation/adapter work. Do not amend the initial working
editor, workspace, UI gates or historical docs to make this design
appear implemented.

## Decision controls

Review the proposed graph and two operation examples above as
architecture evidence, not a runtime edit or rendered target pass.

| Proposal | Reviewed decision under this ownership rule |
| --- | --- |
| Pure layout tree of stable presentation regions, neutral constraints, a canonical document reference, theme values and externally supplied adapter/host policy | Accept the proposed ownership direction for later explicit schema/dependency implementation review. |
| **Negative duplicate document-tree control:** a layout leaf keeps editable canonical text, marks, private block lists or its own independently editable page model to make layout moves easier | **Refuse / Hold.** This duplicates editable authority and makes layout and document histories disagree. Use an approved canonical document/anchor reference and obtain rendered values from the admitted document projection; real edits use checked engine operations. |
| Layout command moves a panel, then silently treats the panel ID as document block ID, or modifies document order via a presentation callback | Hold; no ID/context substitution. Keep layout change separate from a real checked document command. |
| Pure layout imports UI/app/server/document renderer or duplicates theme inheritance | Hold; keep the pure dependency acyclic, neutral canonical themes and external adapter boundary. |
| Human layout operations go through host validation but an agent directly writes layout state or stores executable JSON | Hold; shared validated proposal/authorization required for both actors. No executable serialized layout. |

## Reviewed source

Accepted normal main `53f9e71844c07583fb8cddf4338d4c07bfdd5bf7`,
tree `69942ec43ef29706e928257d2a795e96a8604f6b`. The decision reads
the following unchanged baseline source anchors (SHA-256):

| Reviewed file | SHA-256 |
| --- | --- |
| `docs/architecture/decisions/workspace-boundaries.md` | `e88f24225bf401c11944c4b6641ab94fefe9ba372580d911993b1a68a8fa7ae8` |
| `docs/architecture/decisions/workspace-product-scope.md` | `dc32c024969e95f1cf1da49d95edf99804479794caa9aa0d27ca3830bc6fedd1` |
| `docs/architecture/adr/composed-editor-boundary.md` | `734251ea8b4f2f2b5ad53958b07269b4cbdceb6c79b21b176439c62168a53af7` |
| `docs/architecture/monorepo-layout.md` | `a8d0361e6b80be4168399404cdd0b187afce03bf9b422b8f08d54d04e29fab85` |
| `docs/architecture/sdk-and-adapters.md` | `beb921578bfa1b62509b3da6f1b709411f24d972db5c56376279da5d5268f023` |
| `docs/architecture/theme-package.md` | `cac8a928d1bb14bfccf0baac784740b8e766aeecd71c89c6abdc000a97caa470` |
| `docs/standards/theme-authoring.md` | `33cb98f0e4559e80e26ea504c31a9d598e59c5db4a7a291d53a71b175c7f4740` |
| `docs/architecture/contracts/document-semantics.md` | `2430bffd61866fc5003bb01600a932370ae3aac5336b392dbab97ef62d3e056d` |
| `docs/architecture/contracts/selection-offsets.md` | `532d7f432e17ccb675c2b211d955d90d589b6248508fe962546c2f1583c10a17` |
| `docs/architecture/workspace-and-sync.md` | `d785370c788d0606e804211f56c641147349aa1fc2e0e21d571a1070222af69d` |
| `docs/uiux/foundation/layout-and-copy.md` | `b0146b7dd114f413c57e1d53215f5d81a54b691ed19acb744b81c87231d9864c` |

Independent ownership/flow review and delegated owner decision
belong to the decision pull request. This document adds no package
manifest, dependency edge, concrete layout runtime, schema protocol,
native/device target, persistence, publication or new release/gate
qualification.
