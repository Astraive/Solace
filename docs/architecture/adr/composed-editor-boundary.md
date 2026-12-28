# EDT-001: Embeddable editor composition and optional chrome

**Status: provisional design decision, not a component, public API,
visual acceptance or released package.** Review through
[EDT-001](https://github.com/Astraive/Solace/issues/61) using
[DOM-001](dom-input-contract.md), [EXT-001](extension-contract.md),
[UI-001](../../design/monochrome-token-contract.md),
[ICON-001](../../design/icon-grammar.md) and the
[headless session contract](sdk-engine-boundary.md). Follow the
[UI/UX handbook](../../uiux/README.md), its
[editor/SDK surface guide](../../uiux/surfaces/editor-and-sdk.md), and
[neutral editor accessibility smoke](../../uiux/review/editor-accessibility-smoke.md).
No brand choice, logo, typeface, new token or visual library is selected.

## Scope and dependency decision

The composed React editor is an optional, ready-to-embed **web editor
surface** in the planned `packages/editor`. It combines the React
adapter's document mounting and lifecycle, admitted standard extension
descriptors, Solace monochrome interaction primitives and independently
drawn first-party glyphs. Its document surface and optional chrome
consume one inherited SDK session and engine. There is no new document
authority, embedded workspace application or editor-specific fork of
the headless API.

Preserve the explicit [FND-001 dependency allowlist](../decisions/workspace-boundaries.md).
Arrows below indicate direct package consumption (not edit-event direction).
Binding injection and document actions are interfaces at the host boundary,
not additional imports by the core or composed package.

```text
Independent React host (or optional external consumer)
  ├─ chooses compatible engine factory (browser WASM candidate)
  ├─ creates authorized SDK session with admitted descriptor configuration
  └─ consumes editor and supplies that host-owned session
      packages/editor
        ├─ packages/react ──► packages/dom ──► packages/sdk
        ├─ packages/extensions ─────────────────► packages/sdk
        ├─ packages/ui
        └─ packages/icons

Host supplies compatible engine binding to the SDK interface:
  solace-wasm ──► solace-core + solace-codec
```

The composed package depends directly only on the four allowed packages
listed. Obtain session-facing mounting, focus, error and capability
interfaces through the reviewed React adapter boundary, and descriptor
definitions through `extensions`. Do not import transitive `dom`/`sdk`
internals directly from `editor`; the independent **host** may consume
the SDK or use other approved public adapter entrypoints. If a necessary
adapter interface does not yet exist, define/review it at its owning
boundary rather than adding a reverse import or using a private module.
The SDK and Rust core never import chrome, React, icons, UI, concrete
binding or app services. No new layout/themes package edge, account
provider, network client, app navigation or persistence dependency is
authorized by this decision.

A host wanting complete custom presentation may instead use the headless
SDK, vanilla DOM or React adapter directly. TONY is another external
consumer of the same eventual supported interface, not a dependency,
private fork or mandatory integration target for the composed editor.

## Host and composer ownership

| Concern | Host/application choice | Composed editor responsibility |
| --- | --- | --- |
| Engine and document session | Host chooses compatible binding factory, opens its authorized session with a versioned schema/profile and finite reviewed descriptor set, supplies current session and lifecycle policy. | Attach to the supplied session via adapter; no undisclosed second binding, internal engine factory, default server/account or automatic document creation. Preserve SDK revision/selection/cancellation fences. |
| Enabled capabilities / edit authority | Host selects compatible preset/descriptors and current permissions; SDK checks host authority at dequeue and core validates operations. | Compute available UI/command presentation from admitted schema+features, actual binding operation families, target qualification, renderer availability, host configuration and current authority/readiness. Never enable a disabled capability by adding chrome. |
| Document presentation | Host chooses whether to embed a document surface, host controls, sizing and supported configuration. | Render exact accepted projection through React/DOM adapter and qualified extension presentation, retain stable IDs and composing/focused DOM, apply accepted records or explicit resnapshot. No private model/HTML source of truth. |
| Chrome | Host chooses standard optional chrome, none, or allowed individual regions/controls; host may build its own controls using public session/adapter interfaces. | Provide only explicitly configured and qualified document controls; no mandatory toolbar/rail, page navigation, login, save service, storage chooser, media resolver or global agent bridge. |
| Focus and input | Host owns surrounding focus/navigation, user authorization and input platform. | Expose scoped attachment/focus and accepted selection/error/read-only states; preserve canonical selection context, accessible control activation/dismissal and root ownership. No global input capture or cross-app keyboard ownership. |
| Persistence/export/services | Explicit host requests and authorized persistence, migration, storage, network and credentials; a local engine edit is not a save. | Expose relevant accepted result/status and documented requests through adapter/session contract only. Never auto-save/sync/login/request network, resolve URLs or claim durability. Portable export is explicit authorized codec/session operation. |
| Teardown and session change | Host retains ownership of supplied session and other mounts. Host explicitly disposes when desired; no hidden transfer. | Dispose only own DOM attachment, subscription and chrome resources; invalidate local generation and pending callbacks. New session gets a separate attachment and validated snapshot/observation cursor. Never dispose host's shared binding/session on ordinary unmount/toggle. |

A supplied session may be used by the host outside the composer
through its **public** SDK boundaries, not by directly mutating the
binding. The composer accepts an authorized existing session; a future
convenience host integration can offer the declared preset metadata
and lifecycle recipe to the host before it opens its session. It must
not silently select/modify schema or enable descriptors on a live
session. Failed compatibility, unsupported required data or unresolved
root readiness does not produce an apparently editable surface.

Session replacement is not chrome configuration: retire old adapter
attachment and observation generation, close only owned UI/root
resources, then attach the new supplied session/capture and establish
new revision/selection context. A stale queued command or callback
cannot mutate the newly supplied document. Disabling cosmetic chrome
in one existing compatible session keeps that session/binding,
document identity, lineage, projection and history intact; it is
not a reset/reopen or a document edit.

## Minimum default preset and optional capabilities

Choose a **minimal text document preset** as the first composed-editor
design candidate. The label is descriptive; no public preset ID,
registry name or installed descriptor exists. The preset specifies
reviewed capabilities a host must opt into at open and qualify, not
dynamic schema registration by the composer. Use the CORE-001 review
schema as the initial semantic model; standard EXT-001 descriptor
admission must verify the actual core/binding schema and command
capabilities before exposure.

| Scope | Preset decision / admission condition |
| --- | --- |
| Minimum default document blocks | Paragraph, heading (review schema level 1–6) and non-text group/ordered container for preserving nested portable documents. Group is a structural rendering responsibility, not a mandatory visible insertion tool or new layout shell. Require actual paragraph/heading/group model support and compatible standard descriptors before accepting the default preset. |
| Minimum default text semantics | Reviewed basic text insertion/replacement and exact-range editing; attribute-free strong/bold and emphasis/italic marks from CORE-001; stable block IDs/order, validated selection, typed rejection and portable export/import compatibility. Deletion, conversion between heading/paragraph, reorder and history controls only when the respective operation and target mapping are independently admitted. No disallowed command merely because a label exists. |
| Default chrome candidate | Small optional/context-appropriate text actions (paragraph/heading, bold/emphasis, history only when qualified); show labels when icons or behavior are unqualified. No permanent shell rails, account state, media panel or forced controls. Host may elect no chrome and keep the semantic preset unchanged. |
| Additional standard extensions — opt-in after qualification | Lists and checklists, quotes/dividers, inline links and additional semantic marks/formatting (underline/strike/code), document formatting/color/font/direction and other reviewed block types. Every enabled semantic capability needs a matching reviewed descriptor/schema/codec and target renderer. Author content colors remain separate from monochrome chrome; link activation is an explicit host decision, not automatic network navigation. |
| Advanced/experimental or capability-gated — off initially | Code blocks (inert text, never evaluation), tables/grid accessibility, media/attachments (host-controlled references), complex embeds, advanced imports, layout/theme extensions and future custom descriptors. Hold until actual semantic, compatibility, renderer, performance/accessibility and host-authority gates are reviewed. No eager loading of all assets or plugins; unsupported features are neither inserted nor silently simplified. |

If a required minimum model capability or approved renderer is absent,
the full default preset is not qualified. An explicitly narrower
host-selected configuration can be a separate supported candidate if
its own admission/evidence succeeds; do not silently omit a required
type and claim the same default. A compatible known block without
an available renderer uses EXT-001's bounded non-executing accessible
fallback or hold, preserving the document rather than converting
material. An unknown required feature/type is refused by codec/schema;
unknown optional opaque transport-only data must survive with its
token/value/identity attachment under the admitted host path. No
renderer executes it or offers unsupported destructive transformations.

## Optional chrome and host controls

The document remains primary. Treat the minimalist composed control
layer as optional content-adjacent actions according to host scope:

| Configuration (conceptual, not actual props) | Behavior |
| --- | --- |
| Standard/default chrome | Expose qualified context-appropriate text format/action controls only where useful. Make active selection and available actions discoverable; hide/disable unsupported actions with understandable status. |
| No chrome | Keep the same admitted document surface, model, adapter event path, editability, focus/selection and recovery/error semantics. Host may supply its own external UI or edit directly using qualified browser input. No hidden second toolbar or engine; the host need not supply glyphs to use a chrome-free surface. Shared package dependencies may still be transitive; no bundle-size or tree-shaking claim. |
| Selective/custom controls | Host selects permitted optional toolbar/block/command menu regions or implements custom named controls using reviewed adapter/session contract. These are presentation inputs, not schema changes or arbitrary code from documents. Excluded regions remain absent. Do not inject raw host service objects into unqualified renderer plugins. |

Use [UI-001 semantic roles](../../design/monochrome-token-contract.md)
and [interaction matrix](../../design/interaction-state-matrix.md)
without adding another palette or visual dependency. Qualified web
component behavior stays behind Solace-owned UI wrappers, including
the UI SDK candidate only as qualified by its own contract; do not
install or re-export a new implementation here. Use first-party
[icon grammar](../../design/icon-grammar.md) and
[provenance](../../design/icon-provenance.md); until a glyph actually
qualifies, prefer readable named controls. Never copy/import a reference
icon pack. Decorative glyphs do not replace names, exposed state or
explicit non-color cues; honor forced-colors and focus behavior.
The handbook's interaction, responsive and motion reviews govern
future visual delivery; [brand](../../uiux/foundation/brand-brief.md)
remains pending.

A toolbar/menu may preserve a valid captured model selection while
the user explicitly focuses its control. Any command uses its exact
current revision/stable IDs and rechecks host authorization before
dispatch. If selection continuity is missing, a control is unavailable
or explicitly requests fresh valid selection; never target the last
rendered row, reuse stale DOM offsets, or silently act on a nearby
block. Dismiss/escape restores intended trigger/focus and applicable
accepted selection without unexpectedly stealing focus. Layout/chrome
changes preserve the active/composing root and stable DOM identity
where possible; if an attachment must change, explicitly retire it
and reconcile rather than carry stale state. Never block typing to
animate chrome. Where reorder later qualifies, offer equivalent
keyboard and click/tap-only non-drag Move actions with the same
authorized validated stable-ID command. No drag-only path.

### Host-facing events and visible states

Expose conceptual attachment lifecycle, valid selection/focus status,
capability/editability changes, typed rejection or host refusal,
accepted change/no-change outcomes, recovery/uncertain state and
disposal through the reviewed adapter boundary. Keep observation
ordered and revision-scoped; callbacks carry accepted semantic
projection/changes or separate presentation/status events, never
borrowed engine memory or hidden workspace/credential objects.
A rejected/no-change/chrome/selection-only event is not an accepted
document transition. Observer callback exceptions or cancellation
cannot reverse a committed engine result. Follow SDK ownership,
snapshot fencing and DOM event/dispose controls; do not claim a render
or write succeeded just because an observer received data.

For applicable controls, distinguish normal/focus/pressed, selected,
disabled/read-only, pending, error, accepted-local or recovery states
using accessible names/state and meaningful non-color cues. Show
actual host save/offline/sync information only when authorized and
observed from the host; absent persistence is not an error for a
standalone editor, and local acceptance never means "Saved".
Recovery communicates uncertainty and requires the explicit
authoritative snapshot/intent path, not an optimistic retry.
No implied agent actions, progress or permission from chrome; agent/
MCP/UI action wiring remains a separate reviewed capability. No
user document content or raw diagnostics sent to external telemetry
by default.

## Standalone host interaction trace (design reference)

Hypothetical third-party React host H already owns a local synthetic
document, selected compatible binding and admitted minimal text
descriptor set. It needs a compact embedded writing region, optional
format actions and ability to export when the host requests it,
without network, workspace login or page navigation. Brand is not
needed for this behavior trace. No real component or browser is run.

Initial committed revision 7 has root `[G1]`; G1 group children
`[H1,P1]`; H1 heading level 2 `Notes` (unmarked), P1 paragraph
`draft` (unmarked). Use the already defined canonical ASCII byte
ranges and review schema; the two chrome configurations refer to
**one host-owned session S, inherited binding B and lineage L**,
not separately loaded copies of the same content.

| Stage / host action | Expected boundary and checkpoint |
| --- | --- |
| Host opens through supplied factory → SDK; captures snapshot and attaches composed editor with standard chrome | One opaque engine-backed session, exact r7 and lineage, validated nested document projection; React/DOM adapter establishes attachment and cursor. No separate editor-created document, network/account, workspace state or implicit save. |
| Select P1 `[0,5)`, activate qualified Bold control | Chrome uses explicit bound selection/revision and valid admitted mark command, routed via adapter/SDK to core. A host-approved edit yields r8 only, P1 `draft` with bold on [0,5), H1/group/order/other content unchanged. Selected control exposes state+visible cue; mapped selection/focus restored where appropriate. No visual control directly changes engine state. |
| Host disables chrome on same mount/session | Remove optional control layer without a new engine/session, document mutation or revision change. Keep stable document surface; if focused removed control, recover suitable document/control focus via accepted valid selection. Document still editable where host permits. |
| With no chrome, focus H1 end at byte 5 and type ASCII `!` through qualified cancelable beforeinput | DOM input contract issues one H1 [5,5) insertion against r8 through exact same session and binding; r9 H1 `Notes!`, P1 bold text and group identities/order retained. Mapped H1 after-affinity caret byte 6. No toolbar or workspace dependency, no render authority outside core. |
| Optional host-owned control outside editor: "Export document" | Host explicitly requests authorized portable export through its own approved session/binding interface. Compare nested IDs, text/order and marks to r9; no credentials/service requests implied. Export path is a proposed capability to qualify, not current runtime evidence. |
| Host unmounts editor, retains session | Adapter closes owned observations/attachments and retires local generation. Host session/engine and committed r9 remain under host ownership; later host disposal is explicit. No stale callbacks, auto-save, implicit close of shared handle or document replacement. |

Disabling chrome and changing host configuration produces no document
revision. A separately mounted custom UI could issue the same
validated SDK-mark command directly using public host-facing interfaces;
it need not import private composer controls. Do not use a second
live editor model to emulate a custom surface.

### Boundary and authorization contrasts

| Proposed action | Required disposition |
| --- | --- |
| Include host's "Save to my account", team navigation or account selector in default editor | Excluded. Host may implement its own external control/status with its own explicit authority. Composed editor cannot request credentials, select workspace/tenant, persist data or make a network dependency to satisfy editing. |
| Turn on a toolbar button that host forbids, or use an expired saved selection after session change | Disabled/unavailable or typed host refusal before unsafe dispatch, no new revision/mutation. Recheck current authority and stable context; resolve fresh valid intent. Chrome and extension admission never grant permission. |
| Pass raw third-party renderer object to mutate SDK/engine or choose unrecognized custom schema from a document | Reject/hold under EXT-001; only finite reviewed descriptors and scoped accepted presentation/proposal interface. Unknown mandatory meaning stays unsupported; no implicit executable extension or lossy content. |
| Composed editor imports workspace app/services or directly imports private SDK/DOM/core/binding implementation | Reject direct graph/ownership boundary. Host injection and React/DOM adapter mediation are required. |
| Use this web/React composer in a native iOS/Android editor surface or infer mobile support from responsive screenshot | Out of scope. Native mobile adapter/editor and native bridge have their own platform-native input/accessibility, SDK session and device evidence. A Tauri WebView likewise needs independent qualified target. |
| Claim standard icon assets/UI components installed and public because used by composer | Not established; provenance/target tests and independent distribution approval remain required. |

## Public surface commitments and evidence

Follow [REL-001](../../release/public-surface.md): distinguish design
candidate from verified artifact and approved public export.

| Surface | Commitment boundary |
| --- | --- |
| Composed React editor | Candidate public component, optional chrome/configuration/lifecycle, documented host integration including standard descriptor configuration and styling/assets needed by consumer. Stable names/signatures, package/peer/target ranges, registry and scope are explicitly held for release review and standalone packed-host qualification. |
| Headless SDK / DOM / React / extension APIs | Separate candidate public interfaces, not private composer submodules. Consuming the composer must not narrow these or force React/visual dependencies into headless imports. No new exports or compatibility promise here. |
| UI and icon packages | Internal/shared composer dependencies with functional role/accessibility, original provenance and consumer asset-loading obligations. Independent public token/component/glyph exports remain owner-undecided; transitive distribution does not grant standalone support. Wrapper beta API and private behavior remain hidden. |
| App/layout/theme/mobile/agent/server internals | Outside composer public surface. New package edges or optional module APIs require their own reviewed decision; no private import or account/network requirement assumed. |

Before implementing/claiming editor acceptance, run standalone packed
host with approved real binding and optional chrome enabled/disabled,
custom host action, exact accepted edit/rejection and teardown. Verify
current visible controls and document layout against UI/UX handbook
intake and [review evidence](../../uiux/review/evidence-template.md),
including narrow/wide, zoom/reflow, light/dark, forced colors,
focus, keyboard/AT, label/status and icon provenance checks on actual
applicable targets. The neutral smoke's non-drag move alternative,
color contrast negative control, reduced-motion and focus recovery apply
when those capabilities exist. Mark unavailable target/feature Not run;
never claim rendered support from this design or synthetic fixture.
Actual component signatures, default exact styles/layout, peer/browser
version floors, verified import/export, advanced presets, native
implementation, brand, app/service integration and distribution remain
separate decisions. Retain the reviewed dependency map and with/without
chrome and contrasting host/permission traces. No implementation,
runtime accessibility or package-release result follows.
