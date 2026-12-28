# FND-001: Workspace ownership and toolchains

**Status: design specification, not implementation.** This document
describes the initial workspace boundary, not installed members, stable
APIs, or supported platforms. Track the decision review in
[FND-001](https://github.com/Astraive/Solace/issues/4).

## Decision

Use one Rust editing authority and one Bun workspace. The Rust document
core validates operations and owns content, block identity and ordering,
revisions, and transaction/history semantics. The codec interprets
portable representations without directly mutating live editor state.
Every edit, including one proposed by an extension, sync layer, or host,
must pass through the core's validation boundary before changing that
state.

The headless SDK coordinates sessions through an injected engine binding.
Adapters translate input and render accepted state. Hosts choose where
documents come from, which engine factory to inject, and whether to persist
or sync accepted changes. Hosts and their services own access decisions
and durability; a successful engine edit is neither permission to store
a document nor a durable or synchronized acknowledgement.

## Direct dependency allowlist

Each member has one primary responsibility. The dependency column allows
only **direct** dependencies on the other listed members. External
libraries need their own dependency review. Transitive dependencies do not
grant permission to import a member directly. A new edge, including an
optional feature or conditional import, requires a reviewed revision of
this decision. Keep the graph acyclic across all targets, not just the
default build.

Additive scope amendment in [MCP-001](../mcp-sdk-boundary.md):
reserve one optional planned TypeScript integration member with no
internal production imports. The original direct dependency edges and
standalone editor, native and workspace ownership remain unchanged;
adding the MCP member does not authorize any existing member to import
it or widen privileges.

| Planned member | Owns | Allowed direct production dependencies within Solace |
| --- | --- | --- |
| `crates/solace-core` | Document invariants, transactions, revision and history semantics | None |
| `crates/solace-codec` | Portable encoding, decoding, import validation and conversion | `crates/solace-core` |
| `crates/solace-wasm` | Browser/WebView bridge, WASM handles and value translation | `crates/solace-core`, `crates/solace-codec` |
| `crates/solace-native` | Native ABI, handle lifetime and marshalling | `crates/solace-core`, `crates/solace-codec` |
| `crates/solace-sync` | Optional exchange protocol, replica state and reconciliation proposals | `crates/solace-core`, `crates/solace-codec` |
| `crates/solace-storage` | Persistence, migrations, recovery and durable acknowledgements | `crates/solace-core`, `crates/solace-codec` |
| `crates/solace-server` | Self-hosted service, authorization and request orchestration | `crates/solace-storage`, `crates/solace-sync` (optional) |
| `packages/sdk` | Headless sessions, commands, subscriptions and binding interface | None |
| `packages/dom` | Browser input, selection and incremental DOM reconciliation | `packages/sdk` |
| `packages/react` | React lifecycle, hooks and DOM adapter integration | `packages/dom` |
| `packages/editor` | Ready-to-embed web surface and optional chrome | `packages/react`, `packages/extensions`, `packages/ui`, `packages/icons` |
| `packages/extensions` | Opt-in standard blocks, commands and codec extension points | `packages/sdk` |
| `packages/mobile` | React Native integration and native surface lifecycle | `packages/sdk` |
| `packages/test-kit` | Synthetic fixtures and host test harness helpers | None |
| `packages/ui` | Semantic tokens and accessible UI primitives | None |
| `packages/icons` | Framework-independent original glyphs | None |
| `packages/mcp` | Optional official MCP server/client SDK wrapper, host-injected scoped domain interface and transport adapters | None |
| `apps/web` | Browser workspace navigation, page lifecycle and host composition | `packages/editor`, `packages/sdk`, `packages/ui`, `packages/icons`, `crates/solace-wasm` (browser binding artifact) |
| `apps/desktop` | Tauri desktop shell, WebView host composition and explicit local privileges | `packages/editor`, `packages/sdk`, `packages/ui`, `packages/icons`, `crates/solace-wasm` (WebView binding artifact) |
| `apps/mobile` | Expo workspace shell and platform-native editor composition | `packages/mobile`, `packages/sdk`, `crates/solace-native` (native binding artifact) |
| `apps/playground` | Isolated consumer examples and benchmark entry points | `packages/sdk`, `packages/dom`, `packages/react`, `packages/editor`, `crates/solace-wasm` (browser binding artifact) |

Cross-language artifact edges describe the build and packaging relationship
at the host composition boundary. They are not Cargo dependencies from
TypeScript packages. A real browser or native host, including an external
consumer, passes an implementation of the SDK binding interface; the SDK
must not discover a workspace or import a concrete binding itself. A web
host may supply editor or UI inputs through published interfaces rather
than importing internal code. A workspace app's optional calls to a
service are remote protocol interactions, not source imports from the
server crate; the editor still works without them. The optional MCP
integration also receives a narrow domain port from its host: a local
host may use its existing permission-checked SDK/core boundary, and
a configured remote host may call the separately authorized Axum API.
These are injected interface/protocol interactions, not new internal
source import edges. No package, app or crate acquires an MCP runtime,
subprocess, file or shared-service privilege by this addition.

`packages/test-kit` is available to tests and benchmark harnesses only.
Do not ship that package with production code or expose it through public
entry points. Test-only edges must not create cross-member cycles or carry
through to production. TONY is an **external** SDK consumer, not a fifth
app, workspace member, private editor fork, or dependency of Solace.

### Proposed edit walkthroughs

Both walkthroughs use a local document already opened at revision 7.
The revision values illustrate an accepted edit; this is not an API or
runtime result. Persistence and synchronization are not on either path.

| Step | Browser | Native |
| --- | --- | --- |
| Compose | A browser host injects a WASM binding into the SDK session. React, if present, attaches the DOM adapter. | The mobile host injects the native binding and mounts a platform-native editable surface through the mobile adapter. |
| Translate | The DOM adapter turns a committed input event and selection into an edit proposal. | The native surface and adapter turn a committed platform input action and selection into the equivalent proposal. |
| Apply | The SDK sends the proposal to the injected WASM binding, which calls `solace-core`. | The equivalent operation crosses the injected native binding into the same `solace-core` semantics. |
| Reconcile | The core validates against revision 7 and returns revision 8 with accepted changes; the DOM adapter reconciles affected blocks and selection. | The core returns the same semantic result, revision 8; the native surface reconciles affected content and selection. |

A rejected operation leaves revision 7 unchanged in both examples. A
host may later persist the accepted change under its own policy. Neither
example needs login, a workspace app, a datastore, or a network connection.

### Contrasting edges

| Proposed edge | Disposition | Reason |
| --- | --- | --- |
| `packages/sdk` → `apps/web` to read workspace credentials or load a page | Reject | The SDK has no in-repo production imports. The host supplies the document and public inputs without reversing the dependency. |
| `crates/solace-core` → `crates/solace-server` or any network transport | Reject | The engine has no in-repo dependencies and does not use a transport when validating edits. Resolved service operations may propose edits through the normal direction. |
| `packages/sdk` → `crates/solace-wasm` or `crates/solace-native` as a hardwired dependency | Reject | Binding choice belongs to the host so other adapters and standalone execution stay portable. |
| `apps/web` → `packages/editor`; browser host injects a WASM binding into the SDK | Allow | The app consumes the embedding API. Injection satisfies the interface without adding a reverse SDK dependency. |
| `apps/mobile` → `packages/mobile`; native host injects the native binding | Allow | The host connects the native surface with the same semantics without importing the web editor or workspace service. |
| `packages/sdk` or `crates/solace-core` → `packages/mcp`; MCP imports backend storage or SDK implementation | Reject | The new member is optional and receives an injected authorized port; no reverse network dependency or second model/storage authority. |
| Existing app or Rust server adds direct MCP package import, including optional feature or native subprocess adapter | Requires separate reviewed revision | No new member edge was admitted; select actual host and privilege/target scope first. |

## Toolchain and pinning

- **Bun owns TypeScript dependency management and workspace scripts.**
  At scaffolding, declare workspace members in the root `package.json`,
  record the exact Bun version in root package-manager metadata, use the
  same version in contributor setup and CI, and commit a **single root
  `bun.lock`**. No app-specific or alternate lockfiles. Once a lockfile
  exists, use `bun install --frozen-lockfile` for clean CI installs.
- **Cargo builds and tests Rust.** At scaffolding, declare the root Cargo
  workspace and pin the Rust toolchain and required components/targets in
  root toolchain configuration. Record the resolved Cargo version, actual
  profile, target, features and package lock state along with the revision
  in evidence. Add members when their real implementation starts, not as
  empty placeholders.
- **Target runtime verification is separate.** Bun running tests is not
  browser, Tauri WebView, or device evidence. Verify web behavior where
  it runs (actual browser name/version, OS and build), desktop behavior
  with the actual Tauri/WebView platform and version, and native behavior
  in release builds on real supported devices with recorded OS, device,
  Expo/React Native, native bridge and toolchain versions. Record what
  was not tested; a simulator run is useful but labeled separately.
- **Review upgrades explicitly.** Change pins, setup and CI together in
  a focused PR. Record old and new versions and rationale; inspect
  lockfile changes, build from a clean checkout, run affected tests,
  and rerun target-specific smoke fixtures where behavior or artifact
  generation may change. Document unsupported cases and how to roll
  back. A tool version used once is not a supported minimum version.

### Portability exceptions

A host-specific compiler or vendor tool can be required for its own
artifact without replacing Bun or Cargo as workspace authorities. An
exception requires a linked, reviewed decision with the affected host,
its exact versions and scope, a minimal reproducible failure using the
default toolchain, an explanation of less invasive options, and clean
build/runtime evidence on the target. Define an owner, rollback and a
recheck/expiry trigger. Preserve the single root Bun lockfile, keep the
exception at the affected host/artifact boundary, and don't add a reverse
dependency to the core or SDK. If it would change a workspace-wide
invariant, amend this decision explicitly rather than hiding it behind a
feature flag or an extra lockfile.

## Review boundary

Compare the member inventory with the [monorepo layout](../monorepo-layout.md)
and the arrows with the [SDK dependency map](../sdk-and-adapters.md#dependency-map).
Review one permitted browser
and native edit path, then contrast the rejected inverted examples.
Check the toolchain rules against the three actual host runtimes. Retain
the reviewed revision and any exclusions in the issue/PR record.

This decision does **not** install any members, select storage or sync
providers, promise registry names or version floors, or certify a runtime,
deployment, compatibility matrix, or release.
