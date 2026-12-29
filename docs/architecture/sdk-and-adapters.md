# SDK, adapters, and ready-to-embed editor

**Status: proposed.** Package labels and interfaces below are design
placeholders in the [monorepo layout](monorepo-layout.md), not registered names,
install commands, shipped binaries, or stable APIs. A source package can
exist before its behavior is [verified or released](../standards/claim-status.md).
Only a release record can identify the actual distribution name and version;
target support also requires its own evidence.

See the [headless session and injected engine decision](adr/sdk-engine-boundary.md)
for the common host operations, authority and observation boundaries.

See the [composed editor boundary](adr/composed-editor-boundary.md) for
standalone web composition, minimum text preset and optional chrome.

## Package responsibilities

| TypeScript package | Owns | Intended exposure |
| --- | --- | --- |
| `sdk` | Framework-independent editing sessions, commands and transactions, snapshots, subscriptions, and extension contracts. Receives an engine binding. | Public headless SDK candidate. |
| `dom` | Browser rendering, selection and input translation, block reconciliation, composition, and clipboard integration. | Public vanilla browser adapter candidate. |
| `react` | React lifecycle, bindings, and hooks for the DOM adapter. No workspace state or full editor chrome. | Public React adapter candidate. |
| `editor` | A ready-to-embed web editor composed for React: editing surface, standard extensions, command menus, toolbar, and optional UI controls. | Public drop-in component candidate. |
| `extensions` | Opt-in standard blocks, formatting commands, and import/export extensions over validated SDK contracts. No app logic. | Public extension bundle candidate. |
| `mobile` | React Native integration with a platform-native editable surface and shared Rust semantics. Does not import the web editor. | Public mobile adapter candidate after device validation. |
| `ui` | Grayscale semantic tokens and accessible visual primitives; no document logic. | Shared implementation package; independent publication undecided. |
| `icons` | Original framework-independent SVG geometry and individual glyph exports. | Shared implementation package; independent publication undecided. |
| `test-kit` | Reusable synthetic fixtures, assertions, and host harness helpers. | Repo-internal dev dependency; never a production dependency. |
| `mcp` | Optional official MCP server/client SDK wrapper over injected scoped domain operations, transport and protocol lifecycle. | Independent integration package candidate; no dependency of SDK/editor/apps and no production host qualification. See [MCP-001](mcp-sdk-boundary.md). |

Publishing internal packages as transitive build artifacts, if needed, does
not make their APIs supported for third-party use. Decide stable exports,
versioning, targets, and registry availability before claiming compatibility.

## Dependency map

Arrows point **from a consumer to a dependency**, not in the direction of
edit events. These are intended boundaries, not existing imports.

```text
Web workspace / Tauri web surface / TONY / other React hosts
  → packages/editor
      → packages/react → packages/dom → packages/sdk
      → packages/extensions → packages/sdk
      → packages/ui
      → packages/icons

Custom DOM host  → packages/dom → packages/sdk
Custom host      → packages/sdk
Mobile app       → packages/mobile → packages/sdk

Optional MCP host/composition (not a new mandatory app)
  → packages/mcp   [no internal direct production dependencies]
    receives host-injected authorized domain interface
  Host separately uses local SDK/core authority or authorized Axum API.

Browser host provides WASM implementation of the SDK engine boundary:
  solace-wasm → solace-core + solace-codec
Native host provides native implementation of the same boundary:
  solace-native → solace-core + solace-codec

solace-codec   → solace-core
solace-storage → solace-core + solace-codec
solace-sync    → solace-core + solace-codec
solace-server  → solace-storage + solace-sync (if enabled)
```

The playground exercises the public headless, DOM, React, and composed
editor paths as separate scenarios. Tests and benchmarks may import
`test-kit`; production code must not. The UI primitives accept icons as
inputs where practical; the composed editor selects them, without relying
on a React component inside the core icon assets. Keep cross-platform
token usage independent of the DOM.

The embedding paths are choices, not mandatory layers. A host can use
`editor` for defaults, use `react` or `dom` to build its own presentation,
or use `sdk` with a custom renderer. Hosts provide a document, persistence
and permissions as needed. The composed editor does not import a Solace
workspace app or require a server, account, or network connection for edits.
TONY uses the same supported APIs as any other host.
The MCP wrapper is a separately chosen, independent host integration,
not an editor, app, account or model-provider prerequisite. A configured
service call is not a source dependency or alternate authority; the
base SDK/native/browser edit paths remain unchanged.

## Engine and edit flow

The [browser bridge contract](contracts/wasm-boundary.md) defines opaque handles, bounded transport, ownership and explicit snapshot recovery separately from the public SDK surface. The [bounded typed bridge diagnostics](contracts/wasm-errors.md) distinguish ordinary refusal, definite noncommit, loader failure and uncertain handoff without changing the scoped ABI families.

1. A host creates or opens a document using the SDK. The SDK takes an
   engine binding: `solace-wasm` in the browser or `solace-native` on a
   native surface. The Rust document core owns the state, validation,
   revisions, transactions, and undo/redo.
2. The DOM adapter turns input and selection into an explicit edit
   command. React binds the adapter to application lifecycle. A native
   adapter maps platform input and selection instead.
3. The SDK sends a bounded operation against the current revision through
   the engine handle. Rust applies it atomically or returns an error. It
   returns the new revision and a compact change set, not the entire
   document per keystroke.
4. The renderer reconciles affected blocks and selection anchors. React
   chrome responds only to relevant updates such as formatting or
   undo availability. Optional autosave and sync run separately from the
   synchronous edit path; misses in the ordered change stream require a
   deliberate resnapshot.

Expose documented, versioned extension points for block schemas, commands,
renderers, and import/export. Extensions cannot bypass engine invariants.
Presentation plugins should not implicitly gain file, network, or storage
access. Load heavier blocks, syntax highlighting, or embeds only when
needed. The [extension contract](adr/extension-contract.md) defines
host-selected compatible schema, command, presentation and codec
responsibilities, including preservation on unavailable rendering or
incompatible import. See the [document engine](document-engine.md)
for transaction and serialization constraints.

## Browser and native behavior

See the [browser DOM input contract](adr/dom-input-contract.md) for
root-scoped input interception, provisional IME and authoritative
projection recovery, and explicitly unqualified browser paths.

Preserve stable DOM identity for focused or composing content. Evaluate
variable-height virtualization for long documents, keeping active
composition and selection endpoints mounted. Cover cross-block selection,
scrolling, clipboard, and accessible navigation before adopting the
optimization. Keep expensive indexing, bulk I/O, and media work off the
synchronous edit path. Verify Unicode, right-to-left, screen-reader,
keyboard, composition, and undo behavior.

The mobile plan uses React Native and Expo for app chrome, plus a native
editor surface using platform text primitives on iOS and Android. Native
bindings reuse the core rather than loading the DOM or WebAssembly stack.
Avoid a controlled JavaScript text input per block or a full-document
message per edit. Swift/Kotlin bridging and native distribution still need
release-build evidence on real devices; desktop emulation cannot verify
mobile input latency, memory, keyboard, or screen-reader behavior.

## Consumer gates

Run standalone SDK, DOM, React, and editor consumers without workspace
infrastructure. Verify extension compatibility, keyboard and clipboard
behavior, initial bundle size, and responsiveness using the
[benchmark guide](../guides/benchmarking.md). The ready-to-embed editor
adds [monochrome UI and stock icon](../standards/design-system.md) coverage.
Additional adapters need independent integration and accessibility evidence.
