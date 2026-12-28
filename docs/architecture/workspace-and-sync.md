# Workspace and sync

**Status: proposed.** No self-hosted service, collaboration transport, or storage durability guarantee is implemented or verified here.

## Workspace boundary

The workspace is a product built around the editor, not part of the editor's runtime dependency graph. It owns page metadata, navigation, permissions, asset references, history retention, backups, and hosted-service configuration. It should load, edit, and export documents through the same contracts available to other SDK hosts.

The proposed self-hosted stack is React and Vite with a Rust Axum/Tokio service. The [storage authority decision](decisions/storage-authority.md) records separate browser, desktop and server candidates, one transaction boundary per authority, immutable asset closure and distinct working/durable/server-acknowledged states. Treat the candidates as unqualified until migration, quota/denial, restart, restore and deployment observations establish the declared scope.

The [self-host service authority decision](decisions/self-host-service-authority.md)
separates private operator/session and per-resource authorization from
local workspace access and durable server acknowledgement.

## Local first, optional network

- A host should accept an edit without waiting for network confirmation. Track the distinction between an edit visible on screen, a locally persisted edit, and a synchronized edit.
- Batch durable writes with clear failure and recovery behavior. A media asset reference is not proof the asset was saved. Test interrupted writes, restart, quota failures, and unavailable referenced files.
- Support export/import of a documented snapshot without a hosted account. Version metadata and migration behavior must be explicit. Backup/restore is a separate gate and includes the data needed to reopen the supported workspace.
- Network synchronization must be optional. Use versioned exchange contracts, idempotent application, and bounded resource use when receiving updates. Neither a client-side permission indicator nor a submitted update is authorization to read or modify another user's document.

## Collaboration is a separate decision

Evaluate Loro for rich text and movable trees rather than implementing a new replicated data structure from scratch. Compare it with a local-only baseline and an alternative with matched capabilities. Decide how block IDs, formatted spans, moves, deletion, cursor anchors, and undo behave under concurrency. Verify disconnected peers, duplicate and out-of-order updates, simultaneous edits, convergence, compaction, and migration. Keep sync metadata decoupled from the portable export format where possible.

For multi-user releases, validate authority at the service boundary on each access path, including sync and assets. Define how revocation and membership changes affect live sessions. Do not describe a collaborative or multi-tenant deployment as supported unless it has separate accepted tests.

## Acceptance

Start with a local-only create/edit/restart/export/re-import round trip. A self-hosted candidate also needs a reproducible clean deployment, storage migration, documented backup and restore, and observed failure handling. Collaboration needs independent multi-peer correctness and access-control evidence. No result in one layer substitutes for these separate gates.
