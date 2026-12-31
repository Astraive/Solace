# THEMES-001: canonical theme package ownership

**Status: optional S7 architecture decision, not runtime implementation.**
This specification reconciles the historical first-party UI baseline
with a proposed separate authoring package. It is not an initial-release
requirement, package registration, API availability, or S2 gate decision.
It neither replaces historical baseline evidence nor authorizes a new
source import until the corresponding extraction and dependency review.
Track this decision in [THEMES-001](https://github.com/Astraive/Solace/issues/77).
Its hard prerequisites
[FND-001](https://github.com/Astraive/Solace/issues/4) and
[UI-001](https://github.com/Astraive/Solace/issues/55) are the accepted
workspace and monochrome design decisions.

## Decision

Reserve **`packages/themes`** as the framework-independent canonical
authoring, preset registry, validation, and resolution layer for
presentation tokens. Move ownership, not editor authority, in a separately
reviewed future extraction. One canonical role vocabulary and resolved
theme replaces all independent copies of theme inheritance or preset
selection logic. A CSS projection, a native value mapping, or a legacy
compatibility export may be a representation of that same resolved data;
none is a second independent source of role values or inheritance.

The current accepted [monochrome token contract](../design/monochrome-token-contract.md)
and [interaction state matrix](../design/interaction-state-matrix.md)
remain the baseline. In the reviewed checkout, `packages/ui/src/token-data.ts`
owns the literal thirteen roles and light/dark values; `tokens.ts`
provides the native-compatible strict grayscale validator and frozen
canonical result. `theme.css` maps those values to scoped CSS variables.
`ThemeProvider.tsx` observes caller-controlled light, dark, or system
preference and scopes it with a local element, without mutating the page,
preferences storage, or user-authored colors. These facts describe the
accepted implementation at that revision, not a present `themes` package.

In the future pure package, the canonical contract includes semantic roles,
preset identities, verified typed authoring output and the data-only
validation/resolution path. The subsequent
[THEMES-002](https://github.com/Astraive/Solace/issues/81)
defines the concrete authoring types and `defineTheme` API, not this
decision. Broader typography, spacing, radii, shadows, motion and
breakpoint tokens are later contract work; current grayscale role values
cannot silently change or gain a runtime feature from this document.

## Eleven planned TypeScript packages

The [accepted historical monorepo plan](monorepo-layout.md) names seven
Rust crates, ten planned TypeScript packages (including the additive
MCP boundary), and four apps. This decision adds one **planned** package,
for eleven TypeScript boundaries here; it does not create a workspace
member or alter the historical plan's count/directory diagram. The
separate [LAYOUT-001](https://github.com/Astraive/Solace/issues/78)
decision proposes `packages/layout` as a possible twelfth boundary after
its own ownership and edge review. Do not treat it as already admitted
by this document. No placeholder directory, manifest, registry name,
or new dependency row is implied.

| TypeScript boundary | Exclusive responsibility within this decision |
| --- | --- |
| `packages/sdk` | Framework-independent checked document session/commands and binding contract, not theme state. |
| `packages/dom` | Incremental document projection, native input/selection adaptation; receives presentation decisions from the owner, not an independent theme registry. |
| `packages/react` | React document adapter lifecycle; not preset data or canonical role resolution. |
| `packages/editor` | Ready-to-embed composition, explicit selection of UI/renderer/host theme choices; no duplicate inheritance or editing authority. |
| `packages/extensions` | Opt-in reviewed block/command/presentation/codec descriptors; no arbitrary runtime theme code or own competing registry. |
| `packages/mobile` | React Native host integration and native editor-surface lifecycle; separately approved data consumption, never DOM UI imports. |
| `packages/test-kit` | Tests/benchmarks only; no production dependency or authority. |
| `packages/ui` | Accessible web primitives, state meaning, role-to-component/CSS projection, scoped system preferences and Vercel UI SDK wrapper composition. Maintains the existing baseline until reviewed extraction. |
| `packages/icons` | Original framework-independent glyph definitions and fixed geometry, currentColor where appropriate; no theme registry, no React dependency. |
| `packages/mcp` | Optional separately configured host integration; may propose authorized presentation decisions through the same reviewed host data boundary, never directly write theme registries. |
| `packages/themes` (planned) | Single neutral typed authoring contract, role/value definitions, preset registry, data validator, deterministic immutable resolution; no framework, renderer, core, host or service import. |

## Proposed one-way dependency boundary

The current [direct dependency allowlist](decisions/workspace-boundaries.md)
and actual registered graph remain unchanged at the reviewed revision.
This is the proposed minimal arrangement for the later extraction,
not permission to edit manifests or import an absent member. In the
diagram, arrows point **from importer to dependency**; immutable resolved
data flows outward from the pure theme boundary in the opposite direction.

```text
ui (component styles / scoped provider) ------> themes (pure)
editor (host composition, if needed) ---------> themes (read-only data)
future layouts (LAYOUT-001, if approved) ------> themes (read-only data)
separately reviewed browser/desktop host -----> themes (read-only data)
reviewed native data artifact / adapter ------> resolved theme data
themes ---------------------------------------> no Solace production imports
```

The rest of the approved document graph, including
`editor -> react/extensions/ui/icons`, `react -> dom -> sdk`, and
`extensions -> sdk`, is not changed by this decision. Use existing
presentation wrappers/injection rather than adding a redundant direct
edge when no consumer needs it. A host that needs neutral data directly
must receive an approved explicit package edge or reviewed standalone
data artifact. A native host consumes the same neutral resolved values
through a separately qualified data delivery/conversion path; it does
not import browser CSS, React, or the Vercel UI SDK. No direct new
mobile edge, build, or device support is claimed here. If the future
layout package resolves a layout, it consumes the canonical theme values
and owns presentation geometry, not theme inheritance or document
schema; its actual graph is decided in #78.

Keep `@ui-sdk/core` and `@ui-sdk/react` in the presentation wrappers
that need them. Current accepted `packages/ui` pins both to
`0.1.0-beta.26`; exact prior wrapper/policy proofs are scoped to that
version and their actual targets. Themes authoring and resolution must
not import either package, React/DOM, framework globals, the SDK,
extensions, editor, storage, native bindings, server, apps, or
test-kit. Host system preference signals and system-color adaptations
are presentation input/outputs, not mutable global data read inside
the pure resolver. The Rust document model, codec, history, persistence,
and collaboration authority remain entirely separate from UI theme
choices. No theme customization rewrites a document's content colors
or media.

A browser wrapper may expose existing CSS variables, provider inputs
and explicit finite entries as compatibility projections of canonical
data after a later reviewed migration. The provider owns scope and
subscription to host preferences, and components own label/control
semantics, focus and state cues, including forced colors and reduced
motion. A native adapter may project semantic token values into its
own appropriate system primitives. None may choose its own fallback
role values, preset inheritance, aliases or independent custom
theme registry. The pure boundary takes explicit inputs and returns
one validated immutable resolved snapshot or a refusal; it must not
silently load a plug-in, perform network work, or grant the host permission.

## Historical baseline amendment map

These are ownership amendments for future implementation, not
requalification, removals, or retroactive claims. Existing files,
fixtures, accepted revisions, exact scope and closed baseline issues
remain intact. Before extraction, map each current token role to the
pure canonical source and prove compatibility of the old accepted
consumption shape. The table is additive to the existing standards
and baseline decisions.

| Original accepted task | Historical ownership / actual bounded evidence | Proposed future owner / mechanical transition |
| --- | --- | --- |
| [UI-001 #55](https://github.com/Astraive/Solace/issues/55) monochrome roles and accessible states | [Role contract](../design/monochrome-token-contract.md) and [state matrix](../design/interaction-state-matrix.md) define exact 13 grayscale roles, light/dark pairs, actual state meaning and numerical targets; design evidence only at its original scope. | `themes` owns one canonical role/value contract and stock presets; `ui` and hosts own the appropriate interaction/semantic mapping and rendered state qualification. Preserve literal baseline role inventory, values and requirements. |
| [UI-002 #211](https://github.com/Astraive/Solace/issues/211) typed grayscale themes and semantic CSS variables | [Current source](../../packages/ui/src/token-data.ts), [validation/entry](../../packages/ui/src/tokens.ts), [opt-in scoped CSS](../../packages/ui/src/theme.css), [actual scoped evidence](../../packages/ui/tests/evidence/qualification-v1.json). No current independently registered theme package. | Move data and validator ownership once under a later reviewed extraction. Preserve the existing named UI token entry with a thin canonical re-export or verified projection; generate/check the same exact scoped CSS values. No second schema/validator/inheritance engine in UI. |
| [UI-003 #212](https://github.com/Astraive/Solace/issues/212) native-compatible token roles | [Actual standalone data-only resolver evidence](../../packages/ui/tests/native-token-resolvers/evidence/qualification-v1.json) qualifies specific original host-neutral resolver/consumer artifacts and negative controls, not a physical native device. | `themes` continues dependency-free neutral data resolution; preserve a separate reviewed native delivery and validation path with exact equality to the canonical snapshot, not a native import of web components or CSS. |
| [UI-004 #213](https://github.com/Astraive/Solace/issues/213) isolated light, dark and system preferences | [Current scoped provider](../../packages/ui/src/ThemeProvider.tsx) and [actual original browser evidence](../../packages/ui/tests/theme-provider/evidence/qualification-v1.json) show scoped preferences, deterministic synthetic SSR system fallback and actual local Chromium hydration with authored colors independent (not native device or Vercel UI SDK behavior). | `ui` keeps the host preference subscription, local rendering scope and controlled selection; it consumes canonical resolved data and does not define a new independent palette or registry. Host preference remains independent of model/document state. |
| [UI-015 #229](https://github.com/Astraive/Solace/issues/229) scoped packaging | [Exact accepted historical 15-entry package evidence](../../tests/consumers/ui-only/evidence/current/qualification-v2.json), with dependency-free token consumer and selected installed Button/theme host; [later separately qualified Tooltip addition](../../tests/consumers/ui-only/evidence/tooltip-current/qualification-v1.json) yields current 17 named entries. | A later theme package uses reviewed explicit data-only exports and dependency closure. Keep existing finite UI entry/CSS isolation and compatible token route, no blanket barrel, wildcard, registry publication or assumption that all exported components ran. New pack/install/type/graph and selected actual host proofs must bind new source/artifacts. |

Migration order: (1) approve the future exact shape/validator and
neutral output contract; (2) create the pure owner with real use,
review its allowed edges and prove exact canonical baseline parity;
(3) migrate consumers by explicit reviewed compatibility projections
and preserve prior role values; (4) verify actual produced packages,
standalone token-only imports, scoped browser ports and any approved
native artifacts in distinct current source receipts; (5) update
the dependency allowlist, architecture inventories, entry manifests and
test expectations only when their actual new scope is admitted. Never
claim the initial baseline or new target released by an ownership
document. Do not move the historical files just to satisfy a diagram.

## Decision review and negative control

This is a **decision review**, not a runtime pass. The required proposed
architecture has one canonical owner; consumers have only outward
data use and appropriate host composition. Pure `themes` has no
internal production dependencies, so the proposed graph cannot loop
back through UI/framework/host/document code. The original design
remains monochrome and customization stays explicit opt-in. The
[authoring standard](../standards/theme-authoring.md) defines the
trusted-build / data-only split and shared human/agent host boundary.

| Review proposal | Decision under this specification |
| --- | --- |
| Pure neutral role data, one canonical preset registry/resolver, UI receives the resolved immutable values and projects CSS | Accept the ownership direction for later implementation review, not runtime completion. |
| **Negative duplicate-registry control:** UI adds its own theme inheritance table and fallback merge logic separate from themes | **Hold.** The same role can now resolve to two values; move inheritance and registry back to the canonical pure resolver, and keep UI a projection only. |
| Themes imports UI/provider/React to resolve colors or reads process/browser globals | Hold: reverse presentation dependency and target-dependent results. Supply explicit neutral host inputs outside pure resolution. |
| Theme selection is implemented by mutating document properties, loading uploaded TS, or allowing an agent to directly write a global palette | Hold: wrong authority and executable/data boundary. Use the explicit host-scoped authorization/proposal flow in the companion standard. |
| Native host claims device support solely from web CSS or standalone token tests | Hold that claim; verify the explicit data artifact and target separately. |

Review source identity: accepted `c3e83a905f92e8302b65463905837dec2b7c1eea`,
tree `6557a6b1f51dbef84bf6ef019bd2c76e3f3c0131`. The source baseline
above was inspected at this exact normal-main tree; this decision adds
only two documentation files. Key read-only evidence anchors:

| Baseline file | SHA-256 at reviewed tree |
| --- | --- |
| `docs/architecture/decisions/workspace-boundaries.md` | `e88f24225bf401c11944c4b6641ab94fefe9ba372580d911993b1a68a8fa7ae8` |
| `docs/architecture/monorepo-layout.md` | `a8d0361e6b80be4168399404cdd0b187afce03bf9b422b8f08d54d04e29fab85` |
| `docs/architecture/sdk-and-adapters.md` | `beb921578bfa1b62509b3da6f1b709411f24d972db5c56376279da5d5268f023` |
| `docs/design/monochrome-token-contract.md` | `d7acfe8f94f197aa9c15b9a3bf109249b69af5b4b1f8cfd496f545a99c010542` |
| `packages/ui/src/token-data.ts` | `b76aba3e95959c5dae8d089c67b7365f88ee1398814215752b7ed2edd076e619` |
| `packages/ui/src/tokens.ts` | `d378edfdd030339bc0343f5fdaf2cbab8eafa57aefcdd7960b26e92a27a410b8` |
| `packages/ui/src/theme.css` | `b19873ab88d8f0851bf1402ab0bee976694b241e5a6bc8198ab34ab8f7d5c39f` |
| `packages/ui/src/ThemeProvider.tsx` | `eb58feceefd8123f6189ebf5597a5cdd704d94b6380323f2ec126fe687c14cf5` |
| `packages/ui/package.json` | `ae8e44e15487356eb09e8d5a41c13a9cdcf526ef25c03d38da0e3db9db34690f` |

Independent review and owner decision belong to the pull request and
issue evidence. No package implementation, new source edge, command,
schema, desktop/device qualification, release or phase gate is
established by the proposed diagram or illustrative controls.
