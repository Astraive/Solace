# Scale profiles and shared service authority

**Status: proposed SCALE-001 design, not verified capacity or
deployment.** Track review in [SCALE-001](https://github.com/Astraive/Solace/issues/68)
with the workspace, [storage authority](decisions/storage-authority.md),
[synchronization scope](decisions/synchronization-scope.md),
[server responsibility](decisions/self-host-service-authority.md),
and [self-host scope](decisions/self-host-deployment-scope.md)
prerequisites. Keep [workspace product scope](decisions/workspace-product-scope.md),
[workspace boundaries](decisions/workspace-boundaries.md)
and [QA target matrix](../quality/target-matrix.md) authoritative for their
scope. See the [scale profile decision](../adr/scale-profiles.md) and
[proposed workload plan](../../benchmarks/service/workloads.json).

## Scope profiles (separate qualification, never automatic promotion)

| Profile | Authority and entry conditions | Failure/support boundaries |
| --- | --- | --- |
| Local / no network | Initial SDK baseline; core/codec + optional host storage, no server. Accepted local semantic and host durability receipts where claimed. | Core working != locally durable; exported portable snapshot contains no live session/revision/outbox. Network unavailable never prevents an authorized purely local edit. Service SLIs N/A for this specific profile by scope. |
| Single instance self-host | Retain the private INF-001 candidate: one Debian amd64/ext4 host and Compose project, manual private same-origin HTTPS Caddy, exactly one Solace Axum/Tokio service with matching web/WASM build and one PostgreSQL 18.7 durable database. Database-owned snapshot/asset/reference/pointer/scoped-operation receipt closure; initial single-editor SYNC-001 optional reconnect. Respect exact SERVER/INF authorization, deployment and backup scope. | One authority to qualify, no multi-instance/HA/collaboration guarantee. Authority unavailable => pending/unknown or explicit rejection; no local service memory false ack. |
| Replicated service/shared authority | Candidate investigation only after qualified single-instance, measurements justify widening and explicit authorization/concurrency/fault plan exists. At least two independently scheduled service contenders in a test must validate against same authoritative durable scope and fencing/receipt rules. App replicas/ephemeral connections are not authoritative stores. A shared DB candidate may retain bytes transactionally; a future shared external object store requires new immutable-byte staging, checksum, publication/restore protocol. | No sticky in-memory write ownership, no retry against a different authority after lost reply, no default asynchronous DB promotion treated durable. Cache/queue/connection loss may cause delays/reconciliation, not accepted write loss or authorization bypass. External refs cannot commit before qualified bytes are recoverable. |
| Partitioned multi-tenant scale | Candidate only after shared-authority qualification, SCALE-002 logical routes, SEC review, portable identity/restore proof and a reviewed placement/migration experiment. One authoritative write/serialization scope (current per-document or explicit workspace operation) regardless of placement; map opaque physical metadata separately. | No hard shard count, mandatory sharding, Kubernetes, distributed cross-tenant transaction or collision-prone doc-only lookup. Cross-resource moves/updates require same explicit validated scope or separately reviewed coordinated protocol. |
| Conditional regional | Candidate only with actual approved data-location, legal/authority policy, workload demand, fault domains, verified failover/restore/link behavior; explicit region-independent logical identity and one write owner for each resource. Latency/failure-injection lab does not qualify actual regions. | No active-active multi-writer promise, multi-region SLA or data residency asserted by app route. Replicas may be stale; report lag or hold. During partition/uncertain authority fail writes closed, retain pending/unknown outcomes; cannot treat lagging replica or missing receipt as proof no commit. |

Profile support states: design/deferred, named qualification candidate,
verified exact configuration/scope, then separate owner release/support
record. Current all runtime Not run. SDK import graph remains FND-001:
Bun for TS, Rust/Cargo/Axum/Tokio service, injected native/WASM binding,
one core semantic owner; service optional and host-owned.

## Responsibility diagram

```mermaid
flowchart TD
    H["Host / app: local editor and selection"]
    SDK["Public TypeScript SDK (Bun workspace)"]
    Core["Rust core semantics via WASM/native binding"]
    Local["Optional local authority: qualified host store"]
    Service["Optional managed-by-operator Axum/Tokio service: current identity + resource scope"]
    Writer["Shared durable authority transaction: authorized fence, generation, operation result, document/asset closure, outbox"]
    Object["Deferred immutable scoped object store: byte closure review required"]
    Derived["Rebuildable scoped projection/cache; source generation and current authorization"]
    Ephemeral["Bounded queue/connection/fanout: signal only"]
    Recovery["Protected scoped backup + current policy reconciliation"]
    H --> SDK --> Core
    SDK --> Local
    H -. explicit configured scope .-> Service
    Service --> Core
    Service --> Writer
    Writer -. optional separately qualified byte closure .-> Object
    Writer --> Derived
    Writer --> Ephemeral
    Writer --> Recovery
    Object -. compatible scoped backup .-> Recovery
    Recovery -. verified explicit promotion; preserve current policy .-> Writer
    Service --> Derived
```

Solid arrows show responsibility, not a product call graph or deployed
components. Dotted remote/object/recovery transitions are conditional.
The single-instance design's transaction stores the asset bytes with
the content authority; the object path is disabled in that profile.
Two app replicas in a future trial use exactly the same *one* verified
scoped authority and operation/fence rules, not two independently
writable databases. Local authority is host-owned, not a hidden network
fallback for a remotely acknowledged edit. No mutable server or host
state becomes a second owner of core editing semantics.

## Durable and derived state contract

Every resource belongs to explicit authorized tenant/workspace scope
(or separately labeled private local scope) and stable logical document,
or a resource's documented non-document/workspace scope. Exact field/key
schema deferred SCALE-002/SEC. Never route by portable document ID,
cache key/path alone, untrusted tenant header or physical placement.

- Page/document and versioned snapshots, canonical codec bytes, known
  metadata/asset refs and immutable bytes: authoritative generation
  closure under selected store. Revisions/ID stability independent of
  physical move. Optional unknown opaque codec bags are retained with
  exact association, not network fetch/resolution commands.
- Mutation/idempotency results, journal, outbox and delivery receipts:
  scope/operation/digest and authoritative committed generation, retain
  retry/receipt behavior from SYNC; durable result checked before novel
  write's expected-generation condition, current authorization required.
- Membership/share/role, scoped grants and writer fence: authoritative
  policy, enforce current authorization before resolving an admitted
  resource/action and before commit; no credential/identity in portable
  export. Scope checks and authority epoch survive placement change;
  read projections/cache cannot grant access.
- Derived search, index, thumbnail, read cache: tagged tenant/workspace,
  logical resource and source generation/permission context; can rebuild
  or be stale/unavailable; never authoritative edit result or durability,
  stale cache never bypasses authorization. Denial controls and same
  portable IDs across different tenants must not resolve to one another.
- Queues/presence/socket sessions/routing caches: ephemeral unless a
  separate transactional durable outbox is explicitly owned; scope and
  current authorization/generation on replay. Lost ephemeral connection
  has no edit acknowledgement, and a queue claim is not a durable result.
- Backups, migration manifests and restores: scope/checkpoint + exact
  durable snapshot/asset/result closure and integrity/compatibility proof;
  restore in isolated authority before adoption, no cross-tenant leak.
  A portable doc export is not full workspace/authority backup.
- Telemetry: sanitized aggregates with stable run/configuration labels,
  no private document text/raw credentials, unrestricted tenant IDs or
  unbounded per-resource labels. Counterexample: unauthorized asset or
  cache response, stale fence or false ack always fails correctness.

External object storage candidate: stage immutable scoped bytes, validate
length/hash and availability under declared recovery model, publish DB
manifest/pointer only through reviewed authority transaction once byte
closure established; no cross-DB/object atomic transaction assumed.
If upload succeeds but DB commit fails, bytes are unreferenced not an
attachment/published ack; recover verified pointer and clean orphans under
retention/pins only. A missing/inaccessible referenced object after
startup/failover means explicit recovery required rather than rendering
a partial document. Backups must pin matching metadata/byte generations.

SQLite vs PostgreSQL comparison (do not reselect STORE-001):
SQLite local-file single-writer transaction, simple deployment/cost,
explicit WAL/FULL local FS recovery and online backup/restore. Not shared
SQLite on network filesystems; no separate multi-writer DB illusion.
PG selected evaluation candidate for server due transaction/constraint
and concurrency potential, external service ops/connections/patching
and backup/restore cost. Exact isolation/locking and durable write
barrier per STORE/SERVER; multiple app workers must share authorized
fence, expected generation and durable request identity. Asynchronous
replication/read snapshots can lag and promote without acknowledged
writes; qualify explicit fault model and recovery before acknowledging
anything beyond primary's approved barrier. No mandatory new engine
choice, use SQLite alternative only if equivalent qualified scope,
migration/restore and measured tradeoffs justify explicit decision.

Primary source review:
- https://www.postgresql.org/docs/18/transaction-iso.html (concurrent
  transactions need correct isolation/conflict handling; a check alone
  isn't a guarantee)
- https://www.postgresql.org/docs/18/different-replication-solutions.html
  and https://www.postgresql.org/docs/18/runtime-config-replication.html
  (distinct async/sync claims and possible loss/lag)
- https://www.sqlite.org/lang_transaction.html and https://sqlite.org/wal.html
  (single writer and local host restriction)
- https://sre.google/workbook/implementing-slos/ (good/total SLI framework;
  numbers below are synthetic trial hypotheses, not production SLAs)

## Scoped admission, recovery, and qualification boundaries

The scale issue and its referenced backlog audit require tenant fairness,
read-your-writes, optional durable jobs, bounded fanout and connection/
queue ceilings. These details remain candidate invariants, not a broker,
MCP protocol or infrastructure choice.

- Scope every accepted durable job/outbox to authorized tenant/workspace,
  stable resource identity and immutable work identity/digest. A worker's
  connection/process lease is not authority to duplicate a job result.
  Durable outbox/operation ledger owns retry identity; transient message
  transport may redeliver or lose wakeups. Queue/job processing must be
  bounded, with explicit busy/backpressure/pending or fenced/resnapshot
  behavior; never discard acknowledged data or grant cross-tenant
  access on overload. Optional broker and separate workers are deferred.
- Bind shared service admission quotas and connections to bounded
  declared caps (record actual service/DB pool bounds, queue capacity,
  active and waiting workers, per-scope admission, maximum retained
  outbox/projection buffers and age). Exact values depend on accepted
  SERVER/INF and later candidate run. Report backlog peak/drain, queue
  wait, pool saturation and per-tenant served/offered rates. A small
  eligible tenant cannot be hidden in an aggregate Pass if the noisy
  tenant monopolizes the authority; retain per-tenant cohort p95/p99,
  availability and required isolation controls. A correct intentional
  overload refusal is recorded in its declared cohort; do not relabel
  valid-request starvation as expected later.
- Read-your-writes is a correctness checkpoint: after a matching durable
  acknowledgement, a subsequent authorized authoritative read for the
  same scope must return that exact committed generation or a provable
  newer accepted successor with validated closure. A lagged read
  projection must be labeled and cannot pretend to satisfy it; use
  authoritative recovery or hold. During split authority/failover,
  generations and fences require verified old-owner invalidation; never
  infer a safe duplicate commit from a stale replica.
- Request-based availability denominators count offered eligible
  requests including retry attempts as actual traffic. Novel durable
  write observations and logical sync operations are separately keyed
  logical outcomes, with retries/duplicate receipt lookups separate
  from new accepted commits. Record admission/driver drops, intended
  stale-denial controls and caller cancellations by predeclared class.
- Optional SRE/OpenTelemetry exporter remains host/service-owned and
  privacy safe; no editor dependency or new exporter selected. Separate
  queue/lag/authority recovery from browser/native input-to-paint.
  Reference [Axum middleware/backpressure](https://docs.rs/axum/latest/axum/middleware/index.html)
  and [OpenTelemetry metrics](https://opentelemetry.io/docs/concepts/signals/metrics/).
- Early S0 scale decision establishes identity and proof method only:
  no local editor, mobile or normal single-instance release gate depends
  on provisioning regional/replicated/partitioned variants. Separate
  later SCALE profile gates and explicit owner decision are mandatory
  before any support claim.

The proposed private single-instance workload uses one operator-controlled
instance/tenant scope and multiple explicit isolated workspaces/actors
only where the accepted server provisioning scope admits them. It does not
infer a managed account system, public tenant creation, generic instance
operator access to private workspace content, or production multi-tenant
hosting. Higher profile synthetic tenant cohorts need their own approved
logical routing/isolation and authorization; held if the scope is unavailable.

Before any failover, restore, or rehome becomes ready, verify current
authorized principal/membership/credential/grant policy in addition to
the recovered content and authority epoch. Invalidate old sessions and
writer/transfer contexts. A fresh session issued against stale restored
identity state is also unsafe: a post-backup disable, credential change
or scope revocation must not disappear merely because content recovery
used an earlier checkpoint. If the current policy cannot be established,
hold affected access until explicitly reviewed recovery; do not assume
backup active flags are permission or implicitly reassign ownership.
