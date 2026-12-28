# EXT-001: Extension schema, command, renderer and codec boundary

**Status: provisional design decision, not implementation.**
Review in [EXT-001](https://github.com/Astraive/Solace/issues/60) after
[SDK-001](sdk-engine-boundary.md) and
[CODEC-001](../contracts/portable-format.md) are accepted. This defines
a common eligibility and ownership contract for opt-in extensions, not
public TypeScript method signatures, a supported plugin system, an
accepted custom block schema, release distribution names, or executable
sandboxing.

## Separate four extension responsibilities

The host chooses and authorizes an extension configuration for an injected
binding. The Rust core owns its bound schema and validates every semantic
mutation. The headless SDK coordinates dispatch, selection, accepted
projection and revisions; the extension package uses only that boundary.
The presentation host renders accepted state. The portable codec owns
encoding and compatibility. Follow the
[workspace direct dependency policy](../decisions/workspace-boundaries.md):
`packages/extensions` may consume `packages/sdk`; the SDK and Rust core
do not import extensions, UI, concrete adapters, app services or a host's
implementation. No reverse dependency or new native/platform edge is
approved by this design.

| Responsibility | Permitted role | Cannot do |
| --- | --- | --- |
| Schema descriptor | Describe versioned model requirements (block/mark identity, property shapes, defaults, text/children, invariants and required feature) for a reviewed schema already recognized by the selected engine binding. | Declare a custom JS-only type or property valid in the core, pick another schema on the fly, or inflect semantics based on current rendering. |
| Command descriptor | Translate explicit user/host intent into a proposed bounded sequence of approved engine operations at exact session context/base with stable IDs and selection as applicable. | Mutate source/projection directly, grant authorization, enqueue hidden edits, retry stale input or bypass validation, identity/rollback and resource limits. |
| Presentation descriptor | Describe an opt-in renderer or semantic role at a particular host/target and compatible model version. Render an owned accepted projection; optional action callbacks submit fresh proposals. | Run embedded data, interpret a portable value as markup/script/resource URL, own document state, load required content eagerly or make a visual component the schema authority. |
| Codec descriptor | Declare reviewed conversion/capability mappings between neutral representations and exact model/feature versions, including unsupported data disposition. The core/portable codec validates the actual values and retains admitted opaque sidecars. | Replace the canonical envelope, change field names/number/order rules, publish partial live state, infer a migration, or silently strip unknown data. |

Extension admission does not grant network, filesystem, storage, identity,
agent action, clock, clipboard or remote-resolver authority. Presentation
gets no implicit interfaces to those resources and no workspace/account
credentials. A later approved host operation may supply a narrowly scoped
callback (e.g. resolve one attachment reference); consent, authority,
input/output bounds and failure handling belong to that named contract,
not the act of registration or a URL in document data. No callbacks are
invoked merely by decoding/importing a document or inspecting metadata.

**Trust boundary:** an installed executable renderer or command adapter is
host-selected code. This contract does not isolate untrusted JavaScript
or promise to remove ambient privileges from arbitrary code running in
the same process. Do not load a plugin, fetch remote code, evaluate an
expression or instantiate an extension named only by an imported file.
Any future untrusted execution model needs a separate reviewed security
decision. Standard and custom descriptors obey the same trust rules.

## Version and identity

Distinct namespaces prevent collisions and help reviewers match the
right contract. These are proposed semantic identifiers, not NPM/Cargo
names, URLs, module paths or proof of namespace ownership.

| Field | Proposed rule |
| --- | --- |
| Extension ID | Lowercase ASCII dotted namespace and name, using kebab-case components starting with a letter, e.g. `example.notice`. Reserve the `solace` namespace in this design for reviewed first-party descriptors. A custom extension declares its responsible publisher/source and independently assigned namespace; no registry reservation is implied. |
| Descriptor revision and compatibility | Pin a positive descriptor revision, exact schema ID/version and supported engine/SDK semantic profiles, required and optional feature tokens, supported bounded operation families, and any compatible renderer/conversion versions. Changing meanings or model shape requires a reviewed compatible revision/explicit migration, not name reuse or package-version inference. |
| Block/mark discriminator | Existing standard schema discriminators remain exactly as accepted (e.g. `paragraph`, `heading`, `bold`); namespace their descriptor metadata rather than renaming portable types. Custom discriminators are namespaced, unique and accepted only within the bound reviewed schema. Preserve exact case-sensitive model values. |
| Feature token | Use CODEC-001's exact `namespace.name@revision` grammar, e.g. `example.notice@1`; required features determine understood semantics, optional opaque features carry transport-only values. Descriptor revisions and package semver do not replace feature or portable format versions. |
| Command identity | Namespace action concepts separately from model discriminators, e.g. `example.notice.set-kind`; record supported operation/capability, descriptor revision and input shape. A command label or a public registry name is not identity. |
| Standard/custom metadata | Record origin, responsible maintainer, exact descriptor/source revision/digest, compatibility claims, schema/command/presentation/codec roles and evidence. Mark whether first-party or custom, target capabilities and optional fallback. Metadata is review/host configuration, not additional arbitrary portable fields or a privilege grant. |

Resolve the host-selected finite descriptor set before an editable session
is offered. Reject duplicate/conflicting namespaced IDs, block/mark or
command mappings, incompatible versions and unclear capability resolution;
never choose the last loaded descriptor or replace an existing one
implicitly. Validate and pin the actual binding's declared
`sdk-session-v1`, supported semantic capabilities and bound schema,
validation/segmentation and codec/open profiles before exposing commands.

A descriptor may publish a supported first-party type mapping or a
reviewed custom schema capability only if the selected core already
recognizes and enforces it. JS registration cannot install new core
semantics. A pending new type or attributed mark remains held until the
actual schema, binding capability, bounds and compatibility are accepted.

Freeze semantic schema/feature identity for each open session and
lineage. An incompatible schema/feature update, migration or descriptor
change affecting semantics cannot silently modify the live session.
Require an explicit compatible admission/open path with immutable source
and loss/recovery policy; do not replace the binding or keep stale
identities/revisions. A host may separately select a compatible available
presentation, provided the declared schema/projection and command
authority remain unchanged.

## Commands and safe presentation

A command handler reads its authorized accepted context and proposes an
ordered SDK batch, including the exact document/lineage, current revision,
stable block IDs and explicit source selection if needed. The SDK checks
host shape/capability and readiness, queues the operation and rechecks
host authorization/cancellation at actual dequeue. The binding/core
then validates semantic schema, topology, positions/Unicode, quotas and
the accepted transaction. A valid state-changing result publishes one
authoritative transition; NoChange and rejection publish no edit event.
A handler or renderer does not turn an accepted edit into a save or sync
acknowledgement.

Status returned to controls must distinguish a host admission/authority
refusal from the binding/core's typed validation error and from accepted
recovery/uncertain outcomes. Respect exact SDK reconciliation and
resnapshot boundaries; no speculative second mutation on an old revision,
nor reuse the caller's mapped caret for another observer. Commands issued
during observer callbacks become separate checked queued intent.

A renderer is a projection, not an alternate model. Give it only the
necessary owned, read-only semantic data for its block or approved scoped
view, plus an explicit proposal/host-selection interface where applicable.
Treat user strings as data and render them as text or through a
separately approved safe semantic mapping. Do not inject arbitrary
HTML/CSS/script, interpret extension values as executable instructions,
resolve embedded references, or expose unknown opaque bags to renderer
plugins. No broader session or storage object is passed for convenience.

For visual behavior follow the
[Solace design-system rules](../../standards/design-system.md),
the repository's UI/UX handbook (the [accepted review revision](https://github.com/Astraive/Solace/blob/8275a9e8dbac68c65ffe9a69e1405529fafb358b/docs/uiux/surfaces/editor-and-sdk.md)
establishes the editor/SDK surface and evidence policy), and the
approved host's input/accessibility obligations. Describe block purpose
with real text and accessible state. Preserve authored content rather
than substituting unsupported color, markup, media or icon assets.
Renderer failure must not erase source data or change canonical model
state. If a known semantic block lacks its target renderer, use a bounded
non-executing accessible fallback with a clear unavailable label and
preserved content when possible; hide/disable unsupported block-specific
actions, retain other admitted behavior, or hold rendering/open if no
safe view is possible. Do not save the fallback as converted content.
Qualification of the fallback on each actual host is later evidence.

## Portable data and incompatible imports

Use the accepted v1 fields and canonical conventions in
[CODEC-001](../contracts/portable-format.md). A model-defining extension
uses recognized required features and exact bound schema identity. Export
approved block types and validated properties/text/marks/children through
the authoritative portable codec; do not export descriptor executable
code, runtime handles, renderer state, credentials or host/storage IDs.
Import is explicit bounded decoding and compatible admission, not a way
to discover/load an extension from the file.

Preserve admitted unknown optional transport-only sidecars by exact
canonical value, feature token and stable document/block association.
Do not execute or reinterpret their data, claim optional means core
schema recognition, or turn an unknown block type into a generic live
block. Known content can remain editable if its admitted host/codec path
maintains preservation obligations; changes that would lose or
reinterpret unknown payloads are held or rejected with the original
snapshot intact. Do not invent a lossy migration: follow the reviewed
[CODEC-002](https://github.com/Astraive/Solace/issues/42) compatibility
and loss/consent decision.

External conversion (HTML or another source format) would require its own
admitted inert bounded conversion profile, explicit schema mapping and
loss reporting. Unsupported/unmapped content stays in a safe preview or
receives an explicit incompatibility refusal. Preserve original input and
live state; do not silently simplify, choose a substitute type, activate
unknown extension code, or claim broad interoperability. A user-facing
preview is not an editable import. No new external importer is supported
by this decision.

## Synthetic reference trace

This hypothetical `example.notice-schema` version 1 includes the
reviewed core paragraph type and one **illustrative** custom text-block
type `example.notice` with required enum property `kind` (only
`note` or `warning`), text under the existing Unicode and quota
profile, empty child list and the admitted attribute-free marks.
The required feature is `example.notice@1`. This example does not
assert that the current core or any binding implements the type or
property-update capability.

| Stage | Expected contract outcome |
| --- | --- |
| Register and open | Host explicitly chooses descriptor `example.notice` revision 1, compatible schema and feature and command capability, and candidate binding with the required profiles/operation family. It chooses a qualified renderer independently. Register without conflicting IDs; engine admits an authorized new session for synthetic `doc-ext`, then capture exact committed view at illustrative r7. Root [P1,N1] contains paragraph P1 "Intro" and N1 notice text `<note>Inspect backup</note>`, kind note. |
| Proposed user action | The named action “Mark notice as warning” is registered as `example.notice.set-kind`, targeted to N1. It proposes a property update of kind from note to warning at r7 in the authorized exact session/lineage; no separate direct JS mutation. Host authority is rechecked when dispatched. |
| Accepted result | If the selected binding actually supports that reviewed operation, the core checks the field/type, allowed enum, topology, quotas and base; accepts one r7→r8 transition with changed property on N1, affected [N1], unchanged root and other content. Render from the accepted r8 projection. The UI can show the explicit warning label and literal notice text, with no data-as-markup evaluation or implied durable save. |
| Export and re-import | The host explicitly requests portable export at the accepted revision. The codec writes the known v1 envelope below (without live revision/lineage handles). A second host with exact admitted schema/feature semantics and capability may open that immutable input into a separate session and obtain its explicit snapshot; the stable portable IDs, order, text and warning value survive. The host establishes its own live revision/lineage; it never inherits r8 or privileges. |

Illustrative exported semantic JSON (pretty for review; CODEC-001 defines
the canonical writer):

```json
{
  "format": "solace.document",
  "formatVersion": 1,
  "encoding": "utf8-json",
  "schema": {"id": "example.notice-schema", "version": 1},
  "validationProfile": "core-validation-v1",
  "segmentationProfile": "uax29-17.0.0-default-egc",
  "documentId": "doc-ext",
  "requiredFeatures": ["example.notice@1"],
  "optionalFeatures": [],
  "rootChildIds": ["P1", "N1"],
  "blocks": [
    {"blockId": "P1", "type": "paragraph", "properties": {}, "childIds": [], "text": "Intro", "markRuns": []},
    {"blockId": "N1", "type": "example.notice", "properties": {"kind": "warning"}, "childIds": [], "text": "<note>Inspect backup</note>", "markRuns": []}
  ]
}
```

For this fixture all object keys are ASCII and the placeholder values are
within CODEC-001's admitted subset. The expected canonical encoding has
567 bytes, SHA-256 `68c44a0c219212695c4a0254dbbbdfadd92d91811ba86c96c963e7f1acc457b8`, without a trailing LF.
This is a desk-check expectation, not codec execution evidence.

### Contrasting control cases

| Independent case | Required disposition |
| --- | --- |
| Two incompatible descriptor revisions claim the same extension/command identity | Hold registration before offering an editable session. Report host configuration conflict; never silently select the last or change a running session's schema. |
| Input has schema version 2, unrecognized required token `example.notice@2`, or an unrecognized custom block discriminator | Reject at the corresponding CODEC-001 `schema-mismatch` boundary (`unsupported-schema`, `unsupported-required-feature`, `unknown-block-type` respectively, as independently applicable). Keep original bytes and existing live session/history/revision unchanged. No plugin lookup or fallback generic live block. |
| Authorized type but property command supplies kind "urgent", or host authorization becomes unavailable before dequeue | CORE-003 `schema-mismatch / invalid-property` for the unsupported enum in the illustrative schema, with no r8, or a checked host authorization refusal before dispatch. Keep r7 and prior accepted view unchanged; report actual outcome rather than success. |
| Second host knows exact semantic schema/feature but no target renderer is admitted | Safe bounded non-executable view: identify unavailable notice renderer, show its literal readable content if authorized, preserve exact data and clearly limit block-specific interactions. No r9 mutation or fake re-render success. A safe unchanged export preserves N1 and its properties. If the necessary safe view or preservation path is unavailable, hold rather than silently drop data. |
| Optional opaque sidecar from CODEC-001 is present in an admitted known document | Exact unchanged payload on same identity/token survives permitted known edits. If an operation would invalidate its association or value with no approved transformation/loss decision, reject/hold without publishing that mutation. Sidecar strings are never invoked as code or URL. |
| External input format unsupported or asks to load executable extension | Explicitly refuse unsupported conversion/capability and retain input; no live mutation, hidden resource request or script execution. |

Retain exact reviewed decision revision, shared source/profile/feature
identity, expected reference and negative traces, reviewer and unresolved
choices. These are design desk-checks only. Future implementation must run
the admitted schema, command/permission/access, renderer fallback and
codec compatibility fixtures on their actual supported targets; no
runtime, sandbox, conversion, accessibility or release claim follows from
this specification.
