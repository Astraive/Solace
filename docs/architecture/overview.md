# Architecture overview

**Status: proposed.** This document defines responsibilities and verification boundaries, not the repository's current implementation.

```text
Web workspace / TONY / other web hosts      Mobile workspace
                   |                              |
          Ready-to-embed editor                Native surface
        (React, UI, icons, extensions)             |
                   |                              |
             React → DOM                      Mobile adapter
                   |                              |
          Headless TypeScript SDK         Headless TypeScript SDK
                   |                              |
              WASM bindings                 Native bindings
                    \                            /
                      Shared Rust document core
```

The workspace connects a persistence and synchronization layer at the SDK boundary. The engine does not depend on any host, renderer, server, or collaboration service.

| Area | Owns | Does not own |
| --- | --- | --- |
| [Document engine](document-engine.md) | Document schema, block identity, edit transactions, history, and change sets | UI focus, text layout, storage, user identity, or network permissions |
| [SDK and adapters](sdk-and-adapters.md) | Headless commands and subscriptions; platform adapters; optional ready-to-embed editor | Workspace persistence and access policy; schema semantics defined by the engine |
| [Workspace and sync](workspace-and-sync.md) | Page inventory and lifecycle, persistence, access policy, peer synchronization, backups, and hosting | A separate document engine or undocumented SDK shortcuts |

## Proposed technology choices

- Bun is the primary TypeScript toolchain; Cargo builds and tests Rust. See the [proposed monorepo layout](monorepo-layout.md) for package boundaries and lockfile policy.
- Rust for the core and reusable native library; WebAssembly with `wasm-bindgen` for the browser. The TypeScript wrapper keeps the transport detail out of the public document and command APIs.
- Native DOM and TypeScript first, with a React binding. Vue, Svelte, and Solid wrappers are follow-on candidates. The DOM adapter remains usable without them.
- React and Vite for the self-hosted workspace UI and Rust, Axum, and Tokio for the service. Select storage engines after examining durability, migration, and recovery behavior.
- For mobile, evaluate a React Native and Expo shell embedding a platform-native editable surface. Native Rust bindings should share document semantics with the browser build. The host bridge, text layout, input behavior, and package distribution need real device evidence.
- A conflict-free replicated data type (CRDT) is an optional collaboration layer. Evaluate Loro against the documented editing semantics before any dependency or format commitment.

## Delivery sequence

1. Define the portable document and operation contract; build Rust core and codec fixtures for edits, rollback, and round trips.
2. Run the same fixtures through the WASM boundary, then verify the DOM editing path and standalone TypeScript and React consumers.
3. Establish a fair browser benchmark and keyboard, composition, clipboard, and accessibility evidence before expanding the adapter surface.
4. Compose the ready-to-embed editor from the public React adapter, UI, icons, and extensions. Build a local workspace page flow on those interfaces and verify persistence and restore before proposing self-hosted support.
5. Integrate downstream hosts, native adapters, and optional collaboration with separate acceptance evidence.

A release decision must identify the revision, package and host versions, tested platform, and unsupported cases. A passing unit test does not establish browser, device, or hosting support.
