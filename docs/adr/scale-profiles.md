# SCALE-001: Profile qualification and workload budgets

**Status: proposed design decision only.** See
[SCALE-001](https://github.com/Astraive/Solace/issues/68), the
[scale architecture](../architecture/scaling.md), and the
[workload plan](../../benchmarks/service/workloads.json). Pin this
original synthetic planning record as `solace-service-workloads`
revision 1, 40,828 UTF-8 bytes, SHA-256
`34b8b914ebaaa3bb68febc8d760facd8fb9a4a36d474775f22af3a0aa7ed7c18`.
This adopts explicit profile/identity/measurement boundaries, not
an implementation, hard capacity or financial/service commitment.

## Decision and alternatives

Retain independent local/no-network operation and the accepted initial
single-instance self-host design as separate first qualification scopes.
The fixed first candidate stays exactly
[INF-001](../architecture/decisions/self-host-deployment-scope.md): one
private Linux amd64 host, one Compose project/manual private HTTPS
proxy, one application process and one durable PostgreSQL authority
including asset bytes. No new production topology is chosen here.
Do not add servers, distributed storage or cloud credentials to SDK
requirements. Scaling an app process, database or queue and introducing
physical tenant placement solve different measured problems; selecting
one early would make a plan appear as a product guarantee.

- Keep the isolated single-authority scope when its qualified workload
  meets agreed evidence and operator cost limits.
- Consider a replicated stateless app-service experiment with shared
  durable authority only when service concurrency/failure/workload
  evidence warrants it; a shared object store is a separate optional
  storage design requiring byte-closure and recovery proof.
- Consider partitioned tenant/document placement only after stable
  logical routing and authorization, measured bottleneck and reviewed
  rehome/recovery; consider conditional regional fault tolerance only
  when actual placement/fault-domain and data-location requirements are
  explicitly accepted. No default active-active write rule.

The [architecture comparison](../architecture/scaling.md#scope-profiles-separate-qualification-never-automatic-promotion)
is the authoritative detailed scope matrix. A shared-service candidate
uses the already chosen server authority where suitable, not an
independent database/blob combination or a required distributed store.
Do not infer active-active multiwriter capability by increasing the
number of processes.

All product executions and support/availability claims remain Not run.
The project owner and independent qualified evidence reviewer must
record the exact reviewed decision and any accepted narrower scope.
The profile-specific scale gate is independent of SDK/local/self-host
qualification. No hard numeric SLA, paid provider, Kubernetes,
partition count or physical region is authorized by this design.

## Workload/SLI contract to accompany workloads.json

All sample windows and target budgets are proposed for desk decision,
must be pre-registered and scoped before running. Observed columns null
and status Not run. Pin fixture/generator/digest and exact hardware,
network/fault model, artifact/dependencies/DB configuration, aggregate
resource envelope and service operation/version. No external infra,
paid service or live user data. Use disposable fixtures and correct
result checks before interpreting latency. Record exact eligible
operation classes, counts, errors/refusals/timeouts and sampling window.
Repeat with controlled seeds; fixed steady/burst/recovery windows with
open-loop arrivals and driver timestamps so overload does not disappear
from denominators. Keep per-run per-op family percentiles and sample
floors, do not blend candidate configurations or warmup/fault windows.

| Metric | Exact proposed definition | Window/owner |
| --- | --- | --- |
| Request server latency ms p50/95/99 | Monotonic timestamp at declared service ingress (first accepted request byte) to last response byte at that service boundary, includes parse/queue/service, separate driver response latency and wire RTT. Timeouts/uncompleted requests remain explicit misses not fast samples; successful timings only if outcome is correct. Separate reads, lists, writes, asset transfer, status and intended refusals. | Steady/burst separately; service performance reviewer |
| Durable write latency ms p50/95/99 | At authoritative ingress for an eligible novel validated write through verified authoritative durable commit of complete snapshot/asset/pointer/result closure. Include queueing and validation; do not count transport send, worker dequeue, cache success or duplicate receipt lookup as fresh committed write. | Steady/burst; storage/service reviewer |
| Logical sync reconnect latency ms p50/95/99 | Monotonic client clock from offered eligible frozen operation after declared reconnect to matching authorized durable same-scope receipt and reconciled local pending status. One logical operation regardless of retries; distinguish unknown, stale, revoked and no-commit lookup. Report whole reconnect backlog drain separately; no multi-writer success under single-fence baseline. | Reconnect window; sync reviewer |
| Availability % at deadline | 100 * correct authorized eligible outcomes within predeclared family deadline / all offered eligible request attempts, including actual retry traffic, timeouts and driver/admission drops. Report counts and per-tenant cohorts. Separately count sync logical operations by immutable operation identity regardless of retries, with their own declared deadlines and misses. | Per window & op cohort; service reliability reviewer |
| Unexpected error % | Incorrect, unavailable, internally failed, truncated or timed-out eligible attempts / total eligible attempts * 100. Correctly intended stale/forbidden/invalid synthetic controls use separately pinned cohorts and expected outcome checks, never reclassify errors retroactively. Separate correct-but-slow deadline misses. | Per window/cohort; reliability + authorization reviewer |
| Projection/replication lag | Compare authoritative committed scoped generation and actually observed derived/replica generation when ordered identity and permission are known; report count difference and age ms of outstanding queued commit at matched observation, with calibrated cross-host clock uncertainty or same-clock probe. Unknown/mismatched lineage => unavailable, not zero. | Sample 5s + commit-to-visible event trace; storage/sync reviewer |
| RPO/restore-point delta | For exact declared fault and checkpoint, compare acknowledged scoped operation IDs/generation/content/asset closure before event with verified recovering authority. Count missing acknowledged changes, most recent missing acknowledgement age and checkpoint age separately; before/after/fault domain explicit. Process-restart barrier requires zero acknowledged losses in that validated fault model; regional disaster/backup restore targets require separate reviewed fault/restore point, not inherited RPO0. | Each controlled fault, no runtime yet; independent recovery reviewer |
| RTO seconds | Monotonic fault injection/unavailable boundary until authorized representative read/write and exact closure/receipt/fence checks succeed on recovered authority, not health endpoint start or job completion. Incomplete recovery yields unavailable, not Pass. | Each declared process restart/isolated restore experiment; recovery reviewer |
| CPU/memory/storage/egress | p95 utilization normalized by declared aggregate allocated vCPU over 5s samples; peak RSS/working-set method and exact scope per service+DB; peak persistent and temporary/inflight/WAL/index/asset/backup storage bytes reported separately against qualified volume; actual outbound bytes including transport overhead/retries per 1000 eligible logical nonasset ops, asset traffic separately divided by verified delivered bytes. No monetary estimate without actual resource configuration/cost inputs. | Per steady/burst and recovery peaks; infra/cost reviewer |
| Safety/correctness | Every accepted effect matches expected scoped revision and semantic/asset closure; zero unauthorized cross-tenant reads/writes, no ack without authoritative commit, no duplicate mutation, no lost admitted opaque values. Fail/hold regardless of latency budget. | All controls, independent correctness/security reviewers |

Quantiles use nearest-rank on complete correct timings per op/run, with
explicit denominator/misses and predeclared minimum sample floors.
Report late/failed results and no unsupported inference from incomplete
sampling. Predeclare the separate 1,800-second steady trial for required
low-rate families with fewer than 1,000 planned opportunities in the
900-second window. Never append observations after looking at results,
blend runs or sample until a target passes. Sparse failure/recovery
controls use exact counts and traces, not unsupported quantiles.
Capacity trial budgets in JSON are hypotheses, not hard
customer SLOs; reevaluate them with reviewed workload/risk before
qualification. Record target, actual, observation validity (Not run,
Fail etc) separately; missing metric or insufficient sample holds the
claim rather than magically passing. Reconnect logical operation and
duplicate status response tracked separately to avoid double-counting.

## Entry/migration/rollback triggers

Remain at least operationally complex qualified profile meeting its
reviewed scope. A single high sample or unqualified test doesn't
authorize topology change. Permit a reviewed experiment toward wider
profile only after repeat matched trials (e.g. all three independent
repetitions with valid evidence exceed a proposed budget in steady
window, observed saturation/queueing/cost with exact resources and
controlled optimization), or documented feature/fault-domain need
the narrower profile cannot satisfy. Do not scale to hide correctness/
privacy/data-loss failure: stop, restore authority and review invariant.
Prove stable scoped IDs/revisions, validated migration/export/restore,
authority fencing, exact operation and sidecar/asset closure before and
after. Verify complete current identity, credential and membership
policy independently of recovered content; fail closed if policy is
unreliable, even for fresh login against a rehomed/restored authority. Record baseline, planned backout trigger and exact data-transfer
scope, no unverified dual-write or local acknowledge during cutover.
Recheck read/write/restore, isolation and performance budget on proposed
target then explicitly decide promotion. No automatic migration.

Rollback trigger any unauthorized access, lost/duplicated accepted
effect, corrupted/missing asset/opaque closure, stale fence, ambiguous
owner or failed restore, or sustained validated regression against
reviewed comparison budget. Freeze affected authority writes, preserve
evidence and acknowledged operations; switch back only with proof
previous path has all committed accepted state, current fence and
independently verified current access policy.
Don't restore stale backup over valid later ack; use verified
forward-fix or reviewed data migration/recovery.


Availability deadlines are driver-monotonic from planned offer to verified
response; server timing starts at service ingress and is a separate SLI.
The request-family error denominator also counts offered eligible attempts
(including actual retry traffic); correct but late responses are deadline
misses separately. Sync logical outcome counts use operation identity
regardless of transport retries.
Compute projection lag using the ordered accepted scoped ledger, never
subtract opaque revision tokens. Restore comparison checks every expected
acknowledged scoped operation including holes, not only highest visible
generation. The JSON definitions are the precise metric contract; a
difference in measurement boundary requires a new reviewed plan revision.

## Preserve downstream provisional tier anchors

The explicit future [SCALEQA-001 workload tiers](https://github.com/Astraive/Solace/issues/701)
are input constraints for this decision, not enabled service profiles:
L one device/editor and no required network; N 5 synthetic tenant scopes,
10 active editors, 5 concurrent MCP clients, 30 bounded reads/s and
5 durable edit batches/s; T 25/100/50/300/50; E 1000/2000/1000/3000/500.
The workload plan retains these separately from the one-private-scope
single-instance reference. N/T/E require the declared authorization
and exact capability scope; hold multi-tenant and MCP work until
explicitly admitted and actually executable. A lower or MCP-disabled
reference is not full-tier qualification. Keep simultaneous editors,
subscriptions, connections and offered throughput as separate dimensions.
Hot-document multiwriter tests remain gated by the production
collaboration decision and later actual qualification.

N's candidate trial resource envelope is 4 vCPU/8 GiB app+DB; T's
downstream optional trial envelope is 3 app replicas of 4 vCPU/8 GiB
each, with measured database/media resources separately pinned. These
are referenced synthetic trial anchors, not a selected production
replica topology. E's envelope is selected from measured capacity
with an explicit owner-approved spend cap before provisioning.
Add separately labeled 100k-block and million-block aggregate
workspace stress observations only if each individual document fits
accepted bounds; stress-only behavior is not an ordinary supported
profile.

Keep downstream candidate p95 targets separately typed: local visible
input 16.7 ms at 60 Hz (actual presentation and correctness, QA-003);
bounded HTTP reads 250 ms; durable write acknowledgement 500 ms;
authorized MCP tool read 750 ms and explicitly approved write
confirmation result 1.5 s excluding separately instrumented model/user
interaction time, not server queues; eligible same-region sync fanout
1 s only in admitted collaboration scope. Preserve the proposed
90/10 MCP read/explicitly approved write mix without using live user
content. The enterprise candidate visible success target of 99.9%
over rolling **28 days** requires that actual qualification interval;
none of our short synthetic windows establishes it. Downstream
proposed app failover `<=60s`, qualified HA database recovery
`<=5min` without loss of acknowledged writes under the exact declared
guarantees, and disastrous restore checkpoint RPO `<=5min` /
RTO `<=60min` all require their own actual fault-model receipts.
All are provisional workload/qualification goals, not a production
SLA, approved topology or measured support.
