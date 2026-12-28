# Solace product vision

**Status:** Product direction agreed; architecture and delivery targets are proposals until verified. The repository contains no editor implementation or measured performance results.

## Purpose

Solace should make long, structured documents pleasant to write, easy to embed, and straightforward to host. Editors should feel responsive while the document grows, and users should be able to keep working when the network is unavailable.

## Two deliverables, one editing engine

| Deliverable | Intended users | Responsibilities |
| --- | --- | --- |
| Editor SDK | Developers adding a block editor to an existing product | Portable document model, commands, transactions, history, extension contracts, and renderer adapters. Works without a Solace server or account. |
| Self-hostable workspace | People and teams running their own document environment | Page navigation, storage, import/export, and, when verified, permissions, synchronization, and collaboration. Uses the same supported editing interfaces as an external host. |

TONY Spaces is the intended first downstream consumer. It should consume a public SDK release when independently accepted; it does not own or define Solace's core. Solace feature work does not set a dependency for TONY's launch.

## Product requirements

1. **Editing stays local.** Typing, selection, and undo are not gated on a network acknowledgement. Synchronization, indexing, and expensive imports do not sit on the input path.
2. **Documents are portable.** A documented, versioned representation can be exported without a hosted service. Round trips and migrations preserve supported content; importers state what they cannot preserve rather than silently dropping it.
3. **The engine is host-independent.** The Rust core serves browser WebAssembly and native integrations. The TypeScript API does not require React or any other UI framework. Initial web adapters are DOM and React; other adapters are candidates, not release promises.
4. **Speed is measured end to end.** Fast data-structure operations are not enough if serialization, rendering, or composition makes visible editing slow. Publish comparisons only with matched workloads and reproducible measurements.
5. **Input correctness counts.** Keyboard navigation, selection, accessibility, and input method editor (IME) composition are part of editor quality. A faster path that corrupts text, traps focus, or loses selection is not acceptable.
6. **Hosting is a choice.** The workspace should be self-hostable. Embedding the editor should not force adoption of workspace identity, storage, or sync services.

## First proof of usefulness

For the **SDK**, a reference host should be able to load a document, edit common nested blocks and formatted text, undo and redo, and export/import that result. Prove the same operation trace produces equivalent document results in native and browser builds. Verify selection, paste, and composition in the real adapter before calling it usable.

For the **workspace**, show a complete local page workflow using the SDK: create a page, edit it, reopen it after restart, and export and re-import it. A supported self-hosted release also needs reproducible setup, a backup/restore exercise, and an explicit supported deployment scope. Storage guarantees, collaboration, native platforms, and framework adapters each need their own evidence.

## Deferred scope

A full Notion feature clone, every framework adapter, production multi-user collaboration, stable mobile SDKs, and a managed service are not prerequisites for the first editing slice. Advanced databases, templates, backlinks, and multiplayer cursors are later product decisions, not implied features. Do not publish latency, scalability, or compatibility promises until the relevant release has evidence.
