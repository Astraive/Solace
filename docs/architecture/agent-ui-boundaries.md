# AGENT-001: Separate behavior, assistance, and declarative UI

**Status: scoped decision and independent ordinary-web package qualification.
Optional assistant, agent bridge, declarative rendering and native targets
are not adopted or qualified by this decision.** Track [AGENT-001](https://github.com/Astraive/Solace/issues/413).
This is an optional later phase, not an initial release gate expansion.

## Decision

Solace owns the human UI, styling, icon language, layout, action labels,
state, consent and domain authority. Retain the
[monochrome contract](../design/monochrome-token-contract.md),
[design system](../standards/design-system.md),
[layout boundary](layout-package.md), [SDK engine boundary](adr/sdk-engine-boundary.md),
[workspace allowlist](decisions/workspace-boundaries.md) and
[optional AI/MCP scope](../integrations/ai-mcp-scope.md). No model, key,
agent, account, remote endpoint, model provider or separate mandatory AI
backend is required to render ordinary human controls. A local UI
interaction is a host request, never evidence of document authorization.

Do not conflate three libraries:

| Layer | Decision and exact version | Admitted target / status |
| --- | --- | --- |
| Vercel Labs **UI SDK** | Keep already accepted `@ui-sdk/core@0.1.0-beta.26`, `@ui-sdk/react@0.1.0-beta.26`, host React/ReactDOM `19.3.1`. Existing named behavior imports behind `packages/ui` only. | Web React private package, exact approved ordinary host scope. Other adapters, agent capability and native target not inferred. |
| UI SDK optional **agent bridge** | Same beta.26 public `@ui-sdk/react/agent` and `@ui-sdk/core/agent` exist, distinct from behavior entries. Hold any new bridge integration behind a separately reviewed host capability. | Optional explicit web fixture/host only. No ordinary import, initialization, tool registration or generic document authority. |
| **AI SDK UI** | Metadata-compatible optional candidate `ai@7.1.23` + `@ai-sdk/react@4.0.219`. If later selected, public React hook entry and `ai/ui` transport types only, explicitly injected transport and state. | Candidate/Hold, not installed. Node metadata requires >=22; exact React 19.3.1 satisfies declared peer. No provider, network, model, chat/runtime or production support proof. |
| **json-render** | Metadata-compatible optional candidate `@json-render/core@0.24.0`, `@json-render/react@0.24.0`, exact `zod@4.6.7`. If selected, bounded first-party catalog, validated spec, controlled component registry and renderer outside editable content. | Candidate/Hold, not installed. Exact React/Zod peer/dependency ranges fit candidate pins, not actual renderer qualification. Native renderer remains a separate unqualified target. |

Official exact package evidence and SHA-512 metadata are retained in
[upstream candidate identities](../../tests/consumers/agent-ui-boundary/upstream-candidates.json).
The accepted beta archives are already locked; optional candidate metadata
and public versioned source are **not** installed or archive/runtime proof.
No floating update, additional package, root lock, workspace or registry
namespace change is approved here. A future candidate addition must review
its full exact transitive closure, license, target and dependency policy.

Versioned upstream references:

- [UI SDK beta.26 source, core manifest](https://github.com/vercel-labs/ui/blob/15e4f4b19f7c0f1efaa51ce092f0d967758267c9/packages/core/package.json),
  [React manifest](https://github.com/vercel-labs/ui/blob/15e4f4b19f7c0f1efaa51ce092f0d967758267c9/packages/react/package.json),
  [explicit agent bridge](https://github.com/vercel-labs/ui/blob/15e4f4b19f7c0f1efaa51ce092f0d967758267c9/packages/core/src/page/agent/agent.ts).
  The published archives expose separate behavior, agent, observe and history
  entries; their existence does not admit all of them.
- [AI SDK exact release source](https://github.com/vercel/ai/tree/15adfeefb4f1faddf02d8df586efdc4d5a8e8e38),
  [React hook implementation](https://github.com/vercel/ai/blob/15adfeefb4f1faddf02d8df586efdc4d5a8e8e38/packages/react/src/use-chat.ts),
  [AI SDK UI public entry](https://github.com/vercel/ai/blob/15adfeefb4f1faddf02d8df586efdc4d5a8e8e38/packages/ai/src/ui/index.ts).
  The actual candidate React package depends on AI SDK, MCP, provider and
  provider-utils; AI SDK itself depends on gateway/provider packages. Do not
  treat the root hook import as a dependency-free UI primitive.
- [json-render v0.24.0 source](https://github.com/vercel-labs/json-render/tree/35cd3fc05c471f9e1afdc343571fd506dbf1d77c),
  [core public exports](https://github.com/vercel-labs/json-render/blob/35cd3fc05c471f9e1afdc343571fd506dbf1d77c/packages/core/src/index.ts),
  [React public exports](https://github.com/vercel-labs/json-render/blob/35cd3fc05c471f9e1afdc343571fd506dbf1d77c/packages/react/src/index.ts).
  `defineCatalog`, `validateSpec`, `defineRegistry`, `Renderer` and the
  React schema entry are candidate APIs, not an approved model runtime or
  automatic spec authorization policy.

### Default human path, no-agent fallback

```text
Human browser → admitted Solace UI wrapper → explicit host callback
                  ↓ optional scoped style       ↓ if a document action:
          first-party tokens/icons     current authorized checked SDK
                                                   ↓
                                           one Rust engine
      Agent disabled/absent/refused ─────── same ordinary human controls
```

The UI SDK supplies keyboard, focus, dismissal, selection and comparable web
behavior; Solace owns authored scoped components, monochrome styles,
icons and controlled state. Do not import vendor default styles or artwork
as the product system. Ordinary browser bundles may include necessary
shared vendor behavior helpers; do not claim the **installed** vendor
package omits the optional agent files. In the ordinary graph forbid the
explicit public agent, observe and history entries, private vendor escape
paths and any agent runtime module. Reject a forbidden runtime graph
before launching it; do not execute a negative import merely to see if a
hidden agent acts. Record any vendor shared helper precisely and hold
unexpected edges.

The accepted tooltip evidence includes a distinct explicitly initialized
synthetic vendor agent whose action was refused by the tooltip wrapper.
That is not the no-agent fallback; the ordinary host and its graph are
separate. The current independent no-agent fixture uses only explicitly
named human controls and exact scoped CSS. Its local ledger contains
fixture-only UI proposals, not editor operations.

### Explicit optional web agent boundary

The beta implementation's `createAgent` calls installation on explicit
construction. Its permission callback is optional and the implementation
allows a step absent permission checks (apart from its own marked-confirm
behavior). `registerTools` can register tools with browser
`document.modelContext`. **Neither default/unscoped agent construction nor
automatic tool registration is admitted.** A future separately reviewed
host must supply explicit deny-by-default current read/action scope and
approval checks (and cancellation/revocation), with a named permitted
component, operation, owner, generation and current authorized resource.
No ambient page discovery or treating visual labels, DOM refs, tool result,
`data-agent-hidden` or `data-agent-secret` as a security principal.
Agent annotations and presentation metadata are defense-in-depth only;
do not expose secrets or document content by default. Observe/history
presentation capabilities are not ordinary SDK change streams or Rust
document undo/redo. Browser feature support or WebMCP/tool availability is
Not run here. No direct write to renderer state, storage, text nodes or
portable data.

### Optional presentation and declarative rendering

AI SDK UI must remain in an explicitly admitted optional host-owned
assistant presentation boundary. The versioned hook has a default
transport fallback; provide an explicit caller-owned bounded transport
instead, never default/automatic fetch, retry, reconnect or automatic tool
execution. No assistant UI import into ordinary UI, SDK, native input,
DOM or editor. Do not use AI SDK UI's MCP/provider transitive capabilities
as authorization; actual configured service and processing destination
are separately qualified. Missing configuration, disabled assistance,
refusal, stale revision or canceled capability returns to the human UI.

json-render is only a candidate for a noneditable host-owned UI slot.
Validate finite versioned spec, depth, count, byte size, catalog and
component/prop/action IDs before rendering. Unknown, incompatible,
unbounded or executable content is refused, not auto-fixed into a new
command or interpreted as raw HTML/JS. No arbitrary renderer, eval,
network URL, uncontrolled shared state, document authority, dynamic
external catalog or automatic mutation. Use original first-party
components and scoped semantic roles; host explicitly maps approved action
IDs to bounded proposal data. An untrusted generated spec never applies
an edit. If future rendering is unavailable or refused, the same named
ordinary human controls remain usable; no hidden agent fallback.

### Import and ownership directions

| Importer | Allowed (within already qualified scope) | Forbidden / held |
| --- | --- | --- |
| Core/codec/WASM/native/portable model/headless SDK | Their existing checked engine and host contracts only | UI SDK, AI SDK/UI, json-render, MCP/provider imports or requirement |
| Ordinary DOM/React/editor composition | Existing checked SDK and approved public Solace UI where the owner allows that edge | Direct vendor agent/observe/history, AI, json-render, provider or MCP/process imports; no alternative document engine |
| Ordinary `packages/ui` | Explicit current ordinary React + public UI SDK behavior subpaths, scoped first-party CSS/token entries | Agent/observe/history entry, arbitrary vendor internals/styles, AI SDK UI, json-render and provider/MCP/process |
| Themes/icons/layout/native data | Platform-neutral first-party data and approved owner-scoped contracts | Vendor web behavior or optional agent/provider runtime imports |
| Future opt-in host presentation | Only separately approved exact optional entry, shape, scope, transport and host-injected checked authority | Auto-agent/model/tool initialization, anonymous capability discovery, provider/model key on ordinary page, direct mutable document access |

The UI SDK web adapter is not a React Native component library. The
separately published json-render React Native candidate is not evidence
of a Solace native renderer, input, accessibility or real-device support.
Retain platform-neutral token data and independent native adapters;
native target, WebView, physical assistive technology and general editor
qualification remain Not run.

See the [scoped qualification/reproduction guide](../guides/agent-ui-boundaries.md)
for the actual artifact/no-agent evidence and deliberate prelaunch
refusals. Future package/version changes require new exact source,
artifact, graph and target evidence before any broader acceptance.
