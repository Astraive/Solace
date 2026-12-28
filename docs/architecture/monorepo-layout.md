# Monorepo layout

**Status: proposed layout.** The repository is a documentation and tooling
baseline. No product crates, TypeScript packages, or apps in the tree below
have been created. Names are planning labels, not registry reservations or
published packages.

## Target structure

The initial design calls for **seven Rust crates, eight TypeScript packages,
and four apps**. Create each workspace member when its first real use case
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
│   ├── extensions/        # Standard blocks and plugins
│   ├── mobile/            # React Native integration
│   ├── test-kit/          # Shared test fixtures and helpers
│   ├── ui/                # Monochrome tokens and UI primitives
│   └── icons/             # Original Solace SVG icons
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

- The Rust core owns document semantics. The codec and platform bindings
  depend on it; it does not depend on UI, networking, storage, or app code.
- The SDK exposes the editing contract to consumers. DOM, React, and mobile
  adapters integrate that contract with platform input and rendering. The
  headless SDK does not depend on the visual packages or app services.
- The [UI and icon packages](../standards/design-system.md) support the app shells and optional consumer UI.
  Workspace storage and access policy stay above the editor. The server is
  a Rust binary crate, not a fifth application in this count.
- The test kit serves tests, fixtures, and benchmarks; do not add it to
  production bundles. TONY is an external SDK consumer, not a workspace app
  or a private editor fork.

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

Start with the core, codec, WASM boundary, SDK, DOM, and React adapter.
Add the rest when their integration and acceptance gates are in scope.
See the [delivery sequence](overview.md#delivery-sequence).
