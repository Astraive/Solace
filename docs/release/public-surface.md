# Candidate public release surface

**Status: proposed.** [REL-001](https://github.com/Astraive/Solace/issues/52)
records what could be made public, not what is installed, verified, or
released. The [monorepo layout](../architecture/monorepo-layout.md) and
[dependency graph](../architecture/sdk-and-adapters.md#dependency-map) describe
planned components, not registry names or public export commitments.

## Candidate matrix

A check in the last column is required before claiming support, not a test
result. **Hold** means the accountable Solace release owner has not approved
the exact public scope or target coverage, and the
[naming and rights gates](package-naming.md) still apply. **Undecided** means
the owner has not even selected a standalone release. No stable signatures,
target/version floors, release channels, or registry destinations are set here.

| Candidate (repository identifier) | Intended audience | Candidate export boundary | Intended coverage, not qualified targets | Owner decision | Minimum evidence before a support claim |
| --- | --- | --- | --- | --- | --- |
| Rust engine and codec (`solace-core`, `solace-codec`) | Rust embedders and format integrators | Selected model, transactions, history, failures, and portable read/write interfaces; no renderer, storage, sync, or private implementation types | Explicitly enumerated Rust host toolchains and targets; no implied WASM or native ABI support | Hold: choose which crates and Rust items are public | Clean Cargo consumer of each exact packed crate and locked dependency set; public-item snapshot; old corpus reader/writer and rejection evidence for claimed formats |
| Browser WASM bridge (`solace-wasm`) | Browser hosts supplying the SDK engine | Versioned binding types, handle lifecycle, command/results interface, and required WASM resource; no direct Rust internals | Named browser engines and loading modes; WebView, worker, SSR, and Node support are not inferred | Hold: approve delivery unit, stable bridge exports, and target list | Clean host loads and instantiates the packed JS/types/WASM at intended resource paths; tests exact SDK/bridge pair, disposal, and mismatch rejection per claimed browser/loading mode |
| Headless TypeScript SDK (`sdk`) | Custom editors and framework/platform adapter authors | Editing sessions, commands and transactions, snapshots, subscriptions, extension contracts and injected-engine interface; no DOM, React, app services, or persistence authority | Named JavaScript hosts and compatible bindings; a runtime without a binding is not an editing target | Hold: approve exports, runtime matrix, and engine contract | Clean out-of-workspace imports of runtime/types and a standalone custom host edits without workspace services; exact engine pairing and incompatible-engine refusal |
| DOM adapter (`dom`) | Vanilla browser editor embedders | DOM mounting, rendering, selection, and input translation; no React or composed chrome | Named browser engines, input modes and supported SDK/bridge pairing | Hold: approve mounting/selection surface and supported hosts | Standalone DOM host verifies edit, selection, IME, clipboard, focus and disposal on each claimed browser target |
| React adapter (`react`) | React hosts needing lifecycle and hooks | Documented components/hooks for the DOM adapter; no default chrome or workspace state | Named React peer ranges paired with a qualified DOM browser target | Hold: approve exported hooks/components and peer ranges | Fresh React consumer resolves peers without a second React instance and verifies mounting, remount/cleanup and editor interaction on the declared browser pair |
| Composed React editor (`editor`) | Hosts wanting ready-to-embed controls, including TONY as an external consumer | Documented component, optional chrome/configuration, public styling/asset entry points and standard extensions; no workspace, account, or network requirement | Qualified React/browser combinations; Tauri WebView is a separate claim, not inherited from desktop browsers | Hold: approve stable props, styling and assets, and host list | Install packed artifacts in a standalone host and exercise editing without a workspace or network dependency, optional chrome, keyboard and accessibility, and required styles/icons/resource loading |
| Standard extensions (`extensions`) | Hosts composing document types, commands or import/export | Selected standard blocks, validated commands and import/export adapters; no private schema mutation or host privileges | Only named extension/SDK/engine pairings; renderer coverage only where exercised | Hold: approve exports and extension compatibility baseline | Clean consumer registers and exercises the claimed extensions through public contracts, including unsupported schema/SDK and lossy import cases where relevant |
| Optional mobile adapter and native bridge (`mobile`, `solace-native`) | React Native embedders and integrators of platform-native editor surfaces | Selected host bindings and native surface; native ABI/header is public only if explicitly approved, with bridge internals otherwise excluded | Separately qualified iOS and Android OS/architecture, React Native/Expo ranges, and device vs. simulator; no browser inheritance | Hold: approve mobile distribution, native ABI scope, and exact target rows | Packed JS/native install and link in standalone Swift/Kotlin and React Native harnesses as applicable; release builds on representative real devices verify keyboard/IME, selection and accessibility before UX support claims |
| UI primitives (`ui`) | Composed editor and app shells; potential independent consumers | Implementation dependencies; tokens and accessible primitives are possible standalone exports, not commitments | Qualified hosts of the consuming artifact; independent target coverage unset | Undecided: separate owner decision for standalone publication; transitive inclusion does not grant support | Review packed dependency/export boundaries and license coverage; if standalone is approved, verify token and interaction behavior in a clean supported host |
| Icon assets (`icons`) | Composed editor and app shells; potential independent consumers | Original SVG assets; individual glyph exports are possible standalone exports, not commitments | Qualified hosts of the consuming artifact; independent target coverage unset | Undecided: separate owner decision for standalone publication; transitive inclusion does not grant support | Review original asset provenance and packed file list; if standalone is approved, verify representative individual imports and rendering in a clean supported host |
| Test kit (`test-kit`) | Solace contributors only | Synthetic fixtures, test and benchmark helpers; no public exports or runtime dependency | Repository development harnesses only | Internal: not a public deliverable | Inspect production packed file lists and dependency graphs; reject test-kit runtime dependencies and bundled fixtures |

The workspace apps, storage and sync internals, and self-hosted server are
not SDK exports. App/install images or public protocol interfaces require
their own scope, evidence and distribution approvals. Hosting an example
or having a transitive package dependency is not an approval for consumer
imports.

## Compatibility review

Track these identities separately, in line with [Versioning](../../VERSIONING.md):

| Axis | What is versioned | Evidence for a claimed combination |
| --- | --- | --- |
| Public package API (SemVer) | Each approved crate, JS package or other release unit's documented API and peer constraints | Exact versions and content digests, supported host and toolchain, explicit export snapshot/diff, and a clean packed-artifact consumer |
| Engine binding | The SDK-to-engine contract, WASM glue/module pair, or native ABI and wrapper | Exact SDK and engine artifacts, declared ABI or bridge compatibility, tested platform/architecture, and an incompatible-pair negative check |
| Persisted document format | Portable schema/format revision, independently of package or engine version | Reader revision, writer revision, format versions, corpus and migration or refusal evidence; confirm that unsupported data remains intact |
| Sync protocol | Client/server negotiation and message revisions, independently of package and format | Exact pair and protocol versions; handshake, compatible session behavior, and unsupported/mixed-version refusal or recovery for the claimed deployment |

A compatibility claim names only verified tuples: artifact revisions/digests,
applicable format/protocol versions, host, and the evidence receipt for both
valid and invalid combinations. The component reviewer checks export scope,
support rows, and behavior when a combination is unsupported. The release
owner separately signs off the proposed supported tuples and rationale (for
an existing release, include changes versus the last approved baseline and
migration guidance where relevant). Keep unavailable and untested tuple rows
unclaimed; an initial baseline is not backward-compatibility evidence.

**Negative example:** an SDK and WASM artifact both labelled `0.3.0` can still
expect different bridge revisions or lack a loadable WASM resource on a given
browser. That pair is not supported unless exact-artifact checks pass. A
browser pass also cannot establish that an older persisted document can be
read, or that a client can negotiate with a newer sync server. Require a
separate receipt before making either claim.

## Design review walk-through

- Browser consumer: composed editor → React → DOM → SDK; standard extensions
  use the SDK, UI/icons are implementation dependencies, and the host
  supplies the WASM binding. Review the packed standalone path and each
  claimed browser, not a workspace dev server resolution.
- Native consumer: mobile adapter → SDK and host-supplied native bindings →
  Rust core/codec; no DOM/browser fallback. Inspect link/install and device
  criteria separately rather than borrowing desktop evidence.
- Custom Rust consumer: codec → core; neither depends on any app,
  infrastructure, test kit, or rendering system. Inspect the narrow Rust
  item list independently of JS/native compatibility.

Reviewing these paths establishes the proposed release boundary only. No
artifacts, target results, names, rights, or approvals are established by
this document.
