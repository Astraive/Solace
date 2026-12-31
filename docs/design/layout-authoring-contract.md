# Layout authoring and shared presentation-command authority

**Status: optional S7 decision specification, not a serialized
wire format, actual renderer, or public SDK.** Companion to the
[layout ownership decision](../architecture/layout-package.md).
The existing [canonical document semantics](../architecture/contracts/document-semantics.md),
[theme ownership](../architecture/theme-package.md),
[host/composer scope](../architecture/adr/composed-editor-boundary.md)
and [workspace product scope](../architecture/decisions/workspace-product-scope.md)
remain authoritative for their respective domains.

The future concrete layout node union, region and slot registry,
typed authoring, serializable version, validation bounds and
adapter capability grammar are separate work under
[LAYOUT-002](https://github.com/Astraive/Solace/issues/79).
This decision specifies responsibility and acceptance boundaries;
examples are intentionally abstract, not implemented field names,
limits, action codes or existing command APIs.

## Presentation tree, region identity, and geometry

A neutral layout profile describes presentation regions and
geometry constraints. The future contract may describe ordered
stack/row/column/grid/split/leaf arrangements and registered
header/footer/main/side/custom slots with stable layout IDs.
The pure package owns deterministic candidate topology/constraints,
preset interpretation and checked presentation operations. It
consumes canonical resolved neutral themes and explicit host
geometry inputs, never the live document renderer or browser
window to discover geometry. Host adapters translate the result
into appropriate web/native placement. No rendered layout, position
policy, accessibility, resizing performance or actual device
behavior is asserted by this document.

Layout profile identity (including its owning host/page scope),
layout node ID, region/slot identity and layout revision are
presentation identities. They are not canonical document ID,
runtime document-lineage token, content revision or canonical
block/selection anchor. Keep the ID namespaces and checked
operation targets distinguishable; identical text spelling of a
layout node ID and document block ID never turns them into the
same authority. Stable region IDs survive valid reorder/resize
without recreating the referenced session or block. Unwanted
duplicate layout IDs, cycles, excessive depth/count/extent,
unapproved node types, contradictory dimensions, unknown slots
or unsupported versions require explicit validation refusal.
Exact finite limits, units and geometry rules will be specified
and tested in the later neutral format; do not silently clamp,
invent a slot, or assume a future custom schema is available.

A region leaf may hold a neutral, bounded reference to a
registered presentation adapter and optional existing canonical
document/region/anchor reference. The host selects allowed
capabilities, resolves document references through the admitted
session/projection and applicable permission, and supplies the
renderer with validated data using its own lifecycle. A reference
is not proof that content exists or is authorized, and cannot
itself grant a read, fetch, media load, storage path, credential,
workspace object key, edit capability or renderer execution.
Unavailable/stale/unauthorized targets must be reported with
explicit unavailable/held status according to the actual later
contract, not silently interpreted as a new block or document.
No raw DOM, executable JavaScript, component constructor, native
view handle, HTML, arbitrary URLs, or serialized renderer function
belongs in a neutral layout record.

The layout tree must not contain independently editable canonical
text, marks, properties, root/parent block order, fake document
history, another canonical block store or a portable document
substitute. A UI region can have approved literal presentation
label metadata; that is not document content. The real document
model and history stay in the canonical Rust authority with
accepted SDK/binding contexts. A renderer may hold transient
admitted projection data necessary to display the document, but
must not serialize it into the layout profile as authority or
maintain a second editable model. Layout selection is not
document selection or document focus: a native renderer owns
actual UI focus/reading order and checked document selection
mapping, with target-specific behavior qualified separately.

## Authored source versus neutral data

Trusted developer-authored TypeScript may later construct typed
layout presets, constraints and approved references at explicit
project build time. It is executed only in the developer's
trusted reviewed build environment, not when a workspace imports
a profile or an agent submits a proposal. Its output must project
to a finite versioned data representation and pass the same
canonical pure validator as neutral human-authored or agent-authored
data. Type inference/compile-time checks help authoring but do not
grant host permission, capability availability or runtime success.

Untrusted serialized data is data only: accept the later approved
bounded grammar, validate exact allowed keys/kinds/units, reference
identity, shape, capability scope and candidate constraints without
evaluating source, running token expressions, calling arbitrary
components, loading scripts/CSS, or interpreting fields as
network/storage commands. A `trusted`, `firstParty` or
`agentApproved` string is not a privilege assertion. Do not
load an extension, theme file, native adapter or remote resource
merely because data refers to it. Unknown required format,
unregistered capability, invalid candidate/constraint or
unresolved permission must yield a precise refusal/hold when
applicable and leave the current accepted layout unchanged.

Theme authoring and layout authoring use the same separation as
the [theme authoring standard](../standards/theme-authoring.md):
neutral theme values are resolved once by their independent owner.
Layout geometry may consume canonical spacing or other later
reviewed neutral role values; it cannot resolve its own custom
token inheritance, mutate UI theme state, or write document
styles. Conversely, a theme preference cannot implicitly edit
the layout profile or canonical document. The host supplies
explicit system preference and geometry observations; its
presentation adapters map to appropriate platform semantics.
Stock Solace presentation remains monochrome with visible
non-color state cues; any custom appearance stays explicit host
opt-in under the separately reviewed theme contract.

## Shared checked layout-command path

The later pure layout authority must expose one neutral validation
and candidate-operation path for registered layout actions. A person
using visible controls and an agent using an approved host
integration must submit the same bounded typed data operation
with the exact owning layout scope, expected layout context,
target layout ID and permitted operation/constraint data.
Actual registration, names, format and validation results are
later implementation decisions. There is no new SDK/MCP command
or authority in this specification.

The host owns current profile/session identity, configured adapter
and action capabilities, access policy, authority and commit
boundary. Pure validation alone does not grant permissions or
move persistent state. The complete flow is:

1. The caller requests an explicit registered presentation
   operation within the chosen layout owner scope, not an
   arbitrary document edit or workspace-global layout change.
   The host admits the proposal shape/capability and applicable
   user consent/permission, with expected current context and
   target checked at actual authority entry. The agent uses the
   same user-configured scoped permission and confirmation policy
   as the human-side host path; no hidden setter or bypass.
2. The pure layout authority validates current accepted profile,
   version, stable target ID, registered roles/slots and exact
   geometry/ordering constraints against explicit reviewed inputs.
   It returns either a checked immutable complete candidate and
   stable affected layout identities, lawful no-change, or a
   bounded refusal. Proposed preview is read-only; partial
   publication, guessed stale target or implicit doc edit is
   forbidden.
3. The owner verifies actual current layout context and host
   permission before publishing an accepted presentation
   successor within that scope. Stale context, refusal, unresolved
   required permission, unsupported capability or invalid candidate
   leaves the current accepted layout and unrelated state
   unchanged. Do not retry against another target silently,
   conflate unrelated revisions or automatically commit previews.
4. The authorized renderer adapter consumes the resulting neutral
   layout/constraint snapshot and, separately, the current
   admitted document projection where a document region is
   present. It maps layout IDs and constraints to platform
   controls/focus/geometry and preserves checked document mapping;
   it must not mutate the canonical document merely to render a
   shell region or derive a block edit from pixel positions.
5. The owning host separately chooses whether and how to persist,
   reopen, synchronize, migrate or export supported layout
   preference data. Layout acceptance, visible placement and
   durable acknowledgement are separate states. Storage and
   permission controls belong to the host and its later reviewed
   service contracts, not callbacks encoded in a profile or the
   pure layout package. A layout profile is not portable document
   export or a substitute for the existing codec.

The host may preview a lawful arrangement without applying it,
but preview must not move the actual canonical document selection
or grant another actor access. The pure layer owns the checked
layout operation semantics, not permission decisions or durable
state. The renderer owns actual visual placement and interaction
meaning, not layout mutation authority. They must consume the
same published accepted layout context rather than a parallel
editable representation. Real document edits and any separately
requested presentation changes remain distinct operations; this
decision does not claim cross-authority transaction semantics,
layout undo/history, renderer restoration or device support.

## Illustrative ownership contrast (not runtime trace)

Consider a host that owns accepted layout revision L7 around
document revision D12. It has a stable presentation region
named navigation and another named document-view. The conceptual
document-view region ID `region-primary` references canonical
document `doc-original-layout` and a current anchor `P1`. The
canonical paragraph contains the synthetic text `original ink`;
that text is read from the admitted document projection, never
serialized as layout-owned state. Each layout ID is a conceptual
layout identifier, not a canonical block ID.

| Proposed intent | Expected owner and consequence |
| --- | --- |
| Move navigation panel before document-view or change its allowed width | Validate a layout operation against L7 in the explicit host layout scope, publish L8 only if accepted. The same canonical document D12 remains the document owner's state; no edits or history entries for this panel operation. |
| Move a paragraph block within the actual admitted document | The corresponding SDK/core checked operation uses D12, its own lineage, canonical block IDs and parent/index. Accepted engine successor/history are determined by that authority, not by L7 or panel arrangement. Layout profile remains held unless a separate authorized presentation operation is actually made. |
| Theme change or viewport update | Supply an explicit resolved theme/host geometry observation to future presentation calculation. Recompute presentation as required without changing canonical content/selection or inventing a document command. |
| Human and agent both propose the same permitted shell region move | The same neutral validated layout operation and owner scope/version/authorization apply. Actor type does not grant a second command path or let an agent directly write host preferences. |
| Layout leaf embeds copied editable paragraph text and independently edits it when region moves | **Refuse / Hold** at the architectural review boundary. Replace copied text with an allowed canonical document/anchor reference; obtain display values only through the admitted document projection and use real document commands for edits. |
| Layout data references unknown slot, executable renderer, inaccessible document, or stale layout revision | Refuse/hold the corresponding proposal or render a clear unavailable state, according to later admitted contract. Current accepted layout, unrelated host state and canonical document unchanged. No auto-load or invented target. |

This table is a decision-level negative control and ownership review,
not an assertion that any new code ran. Follow actual future fixtures
for layout constraints, stable ID preservation, validated data/command
and authorization, layout-only changes preserving document context,
real canonical document changes separately, and renderer/focus
behavior on each approved target. The [architecture baseline map](../architecture/layout-package.md)
identifies the unchanged UI/page/editor ownership to preserve while
qualifying future code. No implementation, schema admission, public
artifact or phase/owner release acceptance is made here.
