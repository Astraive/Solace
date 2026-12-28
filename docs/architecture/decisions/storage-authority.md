# STORE-001: Storage authority and durable acknowledgements

**Status: proposed decision for independent review and owner disposition,
not implementation.** Review in
[STORE-001](https://github.com/Astraive/Solace/issues/53) after
[FND-001](workspace-boundaries.md) and
[CODEC-001](../contracts/portable-format.md) are accepted. The following
versions are proposed qualification candidates, not installed
dependencies, supported minimums, or measured durability guarantees.

## Candidate selection

| Host | Selected first qualification candidate | Deliberately not selected |
| --- | --- | --- |
| Browser workspace | IndexedDB, [API 3.0 dated 2026-10-29](https://www.w3.org/TR/2026/WD-IndexedDB-3-20261029/); evaluate first with Chrome 159.0.8154.107 on Linux x86-64 ([candidate release](https://chromereleases.googleblog.com/2026/12/stable-channel-update-for-desktop_0515809033.html)). | SQLite WASM 3.55.0 with OPFS access-handle-pool VFS; retain as alternative if bounded asset/transaction or performance evidence rules out IndexedDB. |
| Desktop workspace | SQLite 3.55.0 on a native local filesystem, owned by the Tauri host's Rust-side persistence authority. | WebView IndexedDB as authoritative desktop storage; its lifecycle, origin/profile and browser quota behavior do not give the required independent local-file recovery policy. |
| Self-host single-instance server | PostgreSQL 18.7, a maintained major/minor line with transactional updates and established backup/restore tooling ([upstream version policy](https://www.postgresql.org/support/versioning/)). | SQLite 3.55.0 server in one process on one local filesystem, a realistic simpler alternative but not selected for the initial concurrent-service direction. |

Use the versioned candidate identities above in the first evaluation;
review any required security update before fixing an actual build pin.
SQLite's [3.55.0 release identity](https://www.sqlite.org/releaselog/3_55_0.html)
and PostgreSQL's [18-series documentation](https://www.postgresql.org/docs/18/)
are evidence sources, not evidence that Solace already integrates them.
The IndexedDB API is supplied by the browser rather than an installable
database package; record the actual browser build and OS, not just the
draft specification version. Rust database driver, Tauri/WebView,
filesystem, server packaging and deployment versions must be pinned
with their own implementation/qualification receipts.

### Browser comparison

| Question | IndexedDB | SQLite WASM on OPFS |
| --- | --- | --- |
| Transaction scope | One read/write transaction spanning named stores can publish a snapshot, asset records, reference edges, current pointer and pending-delivery record together. No cross-database or external-file atomicity is assumed. | SQLite transaction can span tables in one OPFS-hosted database; a separate OPFS file/object is outside that transaction. VFS behavior, worker setup and I/O guarantees must be qualified explicitly. |
| Quota and denial | Origin/bucket quota, eviction and denied persistence remain browser-controlled. A storage estimate is advisory. Catch transaction abort/denial; request persistence permission where appropriate. | The same origin storage constraints apply; file writes, database growth and VFS handles introduce additional quota/I/O failures. OPFS is not a bypass for browser storage controls. |
| Restart and schema upgrade | Reopen the same origin/profile, validate committed records and the current pointer, test interrupted writes and version-change transactions with the old copy retained on failure. | Reopen the same VFS/database in a qualified worker, test journal recovery and migrations, and check that no database or VFS state is silently recreated after failure. |
| Shared tabs | Use exclusive workspace writer ownership with an in-transaction current-generation/fence check. Nonowners are read-only; a stale writer cannot overwrite the next owner. | Access-handle-pool mode favors exclusive ownership; coordinating other tabs and the worker lifetime is extra complexity. A concurrency-capable OPFS VFS is a different candidate requiring its own checks. |
| First-slice tradeoff | Fewer moving parts; uses native browser records/transactions and does not add a second WASM database runtime. | SQL queries and a database image may be valuable later; extra WASM/VFS, locking and compatibility work are not necessary for the first bounded page workflow. |

The browser choice is conditional on actual transaction completion,
qualified strict-durability behavior, persistence/eviction controls,
origin-profile availability and restart evidence. See the
[Storage Standard](https://storage.spec.whatwg.org/) and
[SQLite WASM persistence options](https://sqlite.org/wasm/doc/tip/persistence.md).
Do not claim the selected profile merely because an API object exists.

### Server and desktop comparison

| Question | PostgreSQL 18.7 server | SQLite 3.55.0 single-instance alternative |
| --- | --- | --- |
| Transactions/concurrency | One database transaction validates current generation and publishes all page/asset records. Service can coordinate concurrent authorized clients with row locking/constraints; no multi-node guarantee follows. | One database transaction can publish the same records, with multiple readers but one writer at a time. An embedded process must handle busy/lock failures and use a compatible local filesystem. |
| Migrations | Versioned schema changes and staged data conversion; require transaction-capable DDL/data steps or an explicit offline recovery plan for nontransactional operations. | Explicit schema/data migrations in a qualified transaction and separate copy/backup before migration. Verify locking, restart and rollback; no automatic cross-database downgrade. |
| Backup and restore | Matched versioned `pg_dump` / restore or reviewed physical backup/WAL recovery. Restore into an isolated candidate and verify page metadata, exact codec bytes, asset closure and authorization scope; include required roles/configuration separately, not inferred from a database dump. | SQLite online backup API or a verified consistent offline copy; not copying a live main file while ignoring journal/WAL state. Restore into an isolated database and verify the same closure. |
| Operating cost | Separate database service/process, connections, disk, patching and backup storage/restore operations. More work than embedded storage; no price or resource benchmark claimed. | No separate server database service; simpler single-node operation, local-file backup, resource and operations cost. Writer contention and topology constraints become service concerns. |
| Fit | Selected because the intended service has concurrent workspace requests, transactional metadata/asset coordination and a later scale/collaboration path. Avoid forcing a storage-engine migration merely to add service concurrency. | Keep as alternative if a deliberately small single-process server proves sufficient. For desktop, exactly this low-overhead local owner is a better fit than operating a PostgreSQL service. |

References: [PostgreSQL backup/restore](https://www.postgresql.org/docs/18/backup-dump.html),
[SQLite transaction rules](https://www.sqlite.org/lang_transaction.html),
and [SQLite backup API](https://www.sqlite.org/backup.html). All
alternatives are compared on documented candidate capabilities, not a
Solace migration, crash test, benchmark, or production qualification.

## One editing authority, one commit boundary per store

The Rust core remains the only authority for accepted document semantics.
A storage repository never writes live model state around its validation
boundary. The codec supplies the portable snapshot's exact bytes and
validation result. The workspace host chooses the storage authority
and records page metadata, availability of asset bytes, operation
identity and delivery state outside the portable envelope.

The portable `documentId` identifies its logical document; it is not a
workspace route, server tenant, storage generation, session revision or
permission. Import never overwrites another page merely because that ID
matches. Preserve admitted opaque optional extension sidecars and their stable
identity associations, including across known edits when CODEC-001
permits them. Preserve exact original bytes where inspection/recovery
requires them. A snapshot that codec compatibility marks inspection-only
does not become editable by persistence; a storage migration or edit
that cannot preserve required/opaque content must refuse rather than
discard that content.

Use separate identities for:

- a core document revision in its active engine lineage;
- a local workspace generation/commit ID (browser or desktop);
- a remote workspace generation/commit ID and acknowledged operation ID.

The latter two have distinct authorities and do not revive historical
core revisions after restart. Compare expected storage generation within
the same authority transaction; do not match by portable ID or by a
coincidentally equal revision number.

| User-visible state | Observable boundary |
| --- | --- |
| Working | Core accepted an edit and the session can render it. Changes may be memory-only; no saved/synced claim. |
| Locally durable | The *selected local authority* successfully commits the entire validated snapshot closure under its qualified persistence configuration. Update the local committed-generation marker only after that barrier. A failed/unknown outcome is not a durable acknowledgement. |
| Server acknowledged | The server independently commits the accepted snapshot/update and complete asset closure under the server authority, then returns its durable generation and request identity. Local delivery is confirmed only after verifying that reply (or authoritative status lookup). Not equivalent to a socket write or local queue. |

A durable acknowledgement is scoped to the qualified restart/failure
model, not permanence, backup, replication, or recovered data after an
unverified fault. Keep each state independently visible: offline edits
can be locally durable and not server acknowledged. A server-acknowledged
change need not already have reached another client's local store.
No transaction spans a client and server. No SDK or renderer requires
an account or service merely to accept a local edit.

### Selected local browser authority

Use one origin/profile workspace database and one content
`readwrite` transaction with the snapshot, attachments/blob records,
references, newest-generation pointer and (when enabled) pending
delivery record in its scope. Use the IndexedDB strict durability
option for this evaluation; success is transaction completion, not a
single request's success event. Record the actual feature behavior and
qualified restart observation. A browser persistence denial, ephemeral
mode, unavailable strict profile, or unqualified behavior can at most
be reported as **best-effort local storage**, never as qualified local
durability. An explicit export/recovery path remains available where
possible. The persistent storage grant does not promise survival of
explicit user clearing, storage loss or all crashes. Never silently
fall back to memory or another database and call it saved.

Require exclusive workspace writer ownership (candidate
[Web Locks](https://w3c.github.io/web-locks/) lock). Claim a writer
fence/generation in the database; every content transaction checks
both the expected current generation and the active fence before
publishing. A second tab or unsupported locking configuration is
read-only/unqualified for writes; when a writer ends, the next owner
must reload and validate the latest pointer. A stale tab with memory
edits cannot silently replace the new committed state. Ownership
transactions alone publish no content acknowledgement.

### Selected desktop authority

Use the native host's one SQLite database, on a filesystem/type that
passes the locking and recovery tests. For initial qualification
require `journal_mode=WAL`, `synchronous=FULL`, foreign-key enforcement,
and read-back of actual settings on connections. Start a bounded
write transaction, verify owner fence/expected generation, and commit
the entire snapshot closure. Only a successful commit is a durability
barrier; busy, permission, disk or unknown outcomes remain unsaved or
unknown until authority readback. See
[SQLite durability configuration](https://www.sqlite.org/pragma.html#pragma_synchronous)
and [WAL restrictions](https://www.sqlite.org/wal.html). No network filesystem,
shared database with unrelated processes, or second WebView store
writing the same authoritative workspace.

The Tauri-side host owns this storage, not the headless SDK/DOM or
a WebView replica. Structural integration must preserve FND-001's
reviewed dependency allowlist: DESK-001/DESK-004 must review any
needed host-only dependency on `solace-storage` explicitly before
using it. Selecting a datastore here adds no source dependency,
filesystem privilege or unrestricted file API.

### Selected server authority

For the single-instance PostgreSQL candidate, require checked
`fsync=on`, `synchronous_commit=on` and `full_page_writes=on` on
the deployment that claims this barrier. Validate the request's
authorization, expected current generation and operation identity
within the authority path. In one database transaction write the
validated snapshot, referenced bytes, page/asset references, new
pointer and durable operation-result record. Only reply with a
durable server acknowledgement after successful commit. See the
[PostgreSQL WAL settings](https://www.postgresql.org/docs/18/runtime-config-wal.html).
This is a proposed local-database crash barrier, not standby,
availability, multi-region or disaster-recovery qualification.

If the response is lost after commit or the client cannot distinguish
commit from failure, mark the delivery outcome unknown and query the
same authenticated authority by the operation identity. A matching
stored result returns the original commit acknowledgement; a token
with different input is a conflict, not a duplicate success. If the
authority verifies no commit and the original expected generation
still holds, retry that operation; otherwise reconcile explicitly.
An unavailable authority cannot be treated as a negative lookup.
SYNC-001 and SERVER-001 specify the exchange/authorization protocol;
this does not implement cross-client merge or guarantee delivery.

## Asset closure and recovery

In the first bounded qualification profile, attachment/blob bytes
and references live **within that authority's database transaction**.
An immutable asset record identifies exact content digest, byte
length and scoped asset identity. The storage layer validates the
intended reference set (from page metadata or schema-recognized
references), presence, size and digest of every referenced asset.
An unknown optional sidecar or arbitrary URL is not a command to
fetch or resolve an asset. Do not infer a complete snapshot from its
document bytes alone. Reject missing, conflicting or corrupt content
before committing; preserve the prior verified pointer and assets.
Bound asset input, staging and logical/storage quotas before allocation;
exact asset budget and upload format await the storage/asset contracts.

Stage the complete snapshot generation and referenced bytes before
staging promotion of the verified pointer. Commit those changes
together in that same transaction; publish the acknowledgement only
after its qualified durability barrier. A newly staged blob that aborts is not a committed attachment. An
interrupted process after commit recovers the new pointer and exact
closure on reopen. On opening any committed generation, check
identity, format/profile, exact codec byte validity and manifest-to-byte
closure before presenting it as recovered. If it is incomplete/corrupt,
report recovery required, keep the damaged evidence, and offer an
explicit previously verified snapshot or restored backup if available.
Never silently open a partial page or replace the user's store with a
new empty one. Garbage collection must retain referenced data and any
approved backup/history pins; no reclamation policy is selected here.

External filesystem/S3/object storage could reduce database size
later, but is a separate deferred authority design. It needs a real
staging, checksum, publication/recovery and retention protocol; no
multipart/external blob metadata transaction is assumed atomic.

## Reference and failure matrix

Review the versioned synthetic
[storage-failure matrix](../../../tests/fixtures/workspace/storage-failure-matrix.json).
The page fixture has a known portable v1 document, an existing
committed generation and an accepted working edit with a new
attachment. The new attachment is workspace metadata, not an
unrecognized core block type. Exact example asset bytes and snapshot
digests are recorded. Each of the 34 cases independently resets to its declared
initial authority state. Fixture revision 2 has 40949 bytes, SHA-256
`33af8c599620ab519cc2837b2ba4c2b19995937cdd444e4d0fe1733d987d1402`. Scenario reason labels are design notation,
not stable service API error codes.

For reference, on a qualified local authority a complete transaction
publishes the document and *both* asset references at generation 4;
a process terminated after commit but before UI notification must
reopen that exact generation, independent of server delivery. Terminate
before commit, deny storage, or omit a referenced byte record and
generation 3 remains the verified local pointer. When offline the
local generation can be 4 while remote remains 9; only a later committed
server operation can establish generation 10. An uncertain response
requires authentic authority lookup, never a fabricated ack.

A separate exact opaque-sidecar fixture uses the unknown optional
`example.fixture-note@1` bag attached to stable P1. A known text edit
preserves token, canonical value, document/block association and inert
URI data. On every selected authority, a dropped bag or reassociation
to P2 without a reviewed preservation transformation refuses before
pointer/ack promotion; the original snapshot, P1 association and asset
closure remain unchanged. The URI is a synthetic inert string, not a
workspace attachment or permission to fetch; all controls require zero
outbound asset resolutions.

Remove the required multi-record atomic transaction from any candidate
or omit its verified startup validation: the matrix cannot support that
candidate's durability criterion. Hold/narrow to memory or explicit
best effort until a separate reviewed recovery protocol proves the
required boundary. Every matrix observation is **Not run**; actual
browser, desktop host and server crash/denial/restore receipts must use
the production path and exact qualified versions.

## Exclusions and disposition

Deferred: mobile durable storage, additional browser and WebView/OS
profiles, cross-profile/cleared-origin recovery without an export,
network-disk SQLite, external object storage, multi-instance server
durability, replication/backup SLA, multi-peer synchronization and
automatic cross-store migrations. The candidate comparison selects no
release, cost promise, dependency install, live setup or datastore
license. Independent reviewer and authorized owner disposition must
be recorded at the exact decision revision in the linked issue/PR; do
not manufacture a signature from planned architecture or an unrun test.
