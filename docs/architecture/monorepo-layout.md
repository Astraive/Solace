# Monorepo layout

**Status: proposed layout.** The diagram names planned workspace members,
not an inventory of the checkout or a list of installable artifacts. Names
are reserved within this design only. They do not reserve a registry name,
prove implementation, or designate a supported release. See the
[claim status rubric](../standards/claim-status.md) for the separate evidence
needed for those claims.

## Target structure

The proposed design, including the additive
[MCP-001 boundary](mcp-sdk-boundary.md), calls for **seven Rust crates,
ten TypeScript packages, and four apps**. Create each workspace member when its first real use case
lands, not as an empty placeholder.

```text
Solace/
├── crates/
│   ├── solace-core/       # Document model, transactions, history
│   ├── solace-codec/      # Portable formats and import/export
│   ├── solace-wasm/       # Browser bindings
│   ├── solace-native/     # Native editor bindings
│   ├── solace-sync/       # Optional collaboration and synchronization
│   ├── solace-storage/    # Persistence, migrations, and recovery
│   └── solace-server/     # Self-hosted Axum/Tokio service
├── packages/
│   ├── sdk/               # Framework-independent TypeScript editor API
│   ├── dom/               # DOM rendering, selection, and input
│   ├── react/             # React adapter
│   ├── editor/            # Ready-to-embed web editor
│   ├── extensions/        # Standard blocks and plugins
│   ├── mobile/            # React Native integration
│   ├── test-kit/          # Shared test fixtures and helpers
│   ├── ui/                # Monochrome tokens and UI primitives
│   ├── icons/             # Original Solace SVG icons
│   └── mcp/               # Optional MCP server and client SDK
├── apps/
│   ├── web/               # React + Vite workspace
│   ├── desktop/           # Tauri workspace shell
│   ├── mobile/            # Expo workspace with a native editing surface
│   └── playground/        # SDK examples and benchmark UI
├── benchmarks/
├── tests/
├── examples/
├── infra/                  # Self-hosting and deployment inputs
├── docs/
├── scripts/
├── .github/
├── .githooks/
├── Cargo.toml             # Cargo workspace
├── package.json           # Bun workspace
└── bun.lock               # TypeScript dependency lockfile
```

## Boundaries

For the direct dependency allowlist, edit walkthroughs, and pinning policy,
see the [workspace boundaries decision](decisions/workspace-boundaries.md).

- The Rust core owns document semantics. The codec and platform bindings
  depend on it; it does not depend on UI, networking, storage, or app code.
- The SDK exposes the editing contract to consumers. DOM, React, and mobile
  adapters integrate that contract with platform input and rendering. The
  headless SDK does not depend on visual packages or app services. The
  ready-to-embed editor composes the React adapter and visual packages
  without depending on the workspace or server.
- The [UI and icon packages](../standards/design-system.md) support the app shells and optional consumer UI.
  Workspace storage and access policy stay above the editor. The server is
  a Rust binary crate, not a fifth application in this count.
- The test kit serves tests, fixtures, and benchmarks; do not add it to
  production bundles. TONY is an external SDK consumer, not a workspace app
  or a private editor fork.
- The optional MCP package wraps official protocol SDKs and receives a
  host-injected checked domain interface. It introduces no dependency from
  core, SDK, editor, native/browser runtime or existing app; no new
  mandatory service app or independent storage/authorization authority.

## Bun-first tooling

Use [Bun workspaces](https://bun.com/docs/pm/workspaces), declared in the
root `package.json`, for TypeScript apps and packages. Pin the Bun version
when scaffolding the workspace and track a single root
[`bun.lock`](https://bun.com/docs/pm/lockfile). Use Bun for dependency
management, scripts, and supported TypeScript tests; use
`bun install --frozen-lockfile` in CI once the lockfile exists. Do not
maintain a parallel package-manager lockfile.

Cargo remains the Rust build and test tool. Bun is the primary JavaScript
development toolchain, not the runtime for browser, Tauri WebView, or
native Expo code. Platform-specific toolchain requirements and any
compatibility exceptions need evidence from a real build.

Build the Rust core and codec before the WASM and native bindings. Build
Bun workspace packages in dependency order: SDK before DOM and extensions;
DOM before React; React, UI, icons, and extensions before the composed
editor; editor before web, desktop, and playground consumers. UI, icons and the optional MCP wrapper
can be developed independently of the engine. MCP has its own qualified
Bun/Node runtime and external SDK artifact gates; no editor/browser/native
build acquires a process-runtime dependency. The SDK and native bridge
are prerequisites for the mobile adapter and then the mobile app. Run
only the gates relevant to each slice; the browser and mobile release
paths are independent. See the [package graph](sdk-and-adapters.md#dependency-map)
and [delivery sequence](overview.md#delivery-sequence).
