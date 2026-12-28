# COLLAB-001: Production collaboration authority and qualification decision

**Status: proposed S0 decision, design only.** Review
[COLLAB-001 #71](https://github.com/Astraive/Solace/issues/71) after
[CORE-001](../contracts/document-semantics.md),
[CODEC-001](../contracts/portable-format.md),
[SDK-001](../adr/sdk-engine-boundary.md),
[STORE-001](storage-authority.md), [SYNC-001](synchronization-scope.md),
[SERVER-001](self-host-service-authority.md),
[SEC-001](domain-identity-authorization.md) and
[SCALE-002](../../adr/resource-routing.md) are accepted. Neither a CRDT
nor a network vendor is selected or installed. No new credential or
role, external dependency, service, user invitation, deploy, test of a
shared runtime, or release is authorized. All runtime evidence Not run.

## Decide distinct owners and scope

Use a **provider-neutral accepted content adapter**: a selected compatible
replicated engine may later supply deterministic content reconciliation,
not the canonical document model, access/role data, network authority,
durable acceptance, sharing or history permission. Rust core validates
one canonical semantic state and checked transaction. Codec owns
portable bytes/compatibility and stable IDs; host owns working/durable
local lifecycle and independent pending intent. SEC/SERVER owns current
actor, policy, grants and request admission. STORE owns atomic accepted
scope and result barrier. SCALE-002 owns typed server routing and scoped
ordering, independent of topology. The initial private service retains
its one owner per workspace and one current writer per page. Production
multiwriter needs a separately configured and reviewed shared/developer
profile, not an incidental new flag at a private route. This does not
select an issuer or credential provider or relax SEC's policy.

```mermaid
flowchart TD
 H["Host: working snapshot and permitted pending intent"] --> SDK["Public SDK + injected binding"]
 SDK --> CORE["Rust core / codec: canonical local semantics"]
 H --> L["Optional qualified local storage"]
 H -. admitted shared connection .-> S["Server: current scoped actor + role policy"]
 S --> P["Bounded staged provider content candidate"]
 P --> C["Canonical checked semantic effect"]
 S --> C
 C --> T["One scoped durable authority transaction"]
 S --> T
 T --> R["Committed canonical content + closure + provider checkpoint + exact result"]
 R --> D["Current-authorized delivery / result lookup"]
 S --> D
 S --> E["Scoped comments/sharing/presence policy"]
```

Arrows indicate responsibility, not dependencies or implemented calls.
The optional shared adapter/service does not enter the standalone SDK
import graph and cannot create a second canonical editor. Local working
or local durable does not mean shared accepted. Provider apply, a send,
queue, optimistic projection, or convergence notification is not a
durable server acknowledgement; shared acceptance requires a matching
qualified committed result. Keep draft and last accepted shared state
separate through conflict, reconnect, incompatible profile and revoke.

## Scoped identities and versioned multiwriter mode

Respect SCALE-002 `logical-key-v1` page `(A,T,W,P)` and exact admitted
portable document binding, not provider room ID, peer, global portable
ID, asset hash, socket/session or physical placement. A, T, W and P are
trusted authority namespace, tenant, workspace and page identifiers;
current policy grants the context separately. A scope may preserve its
logical identity across verified recovery/rehome, not across an
independent copy/import. Use the same scope for provider state, accepted
snapshot, asset refs, result/journal and delivery; comments/sharing,
awareness and retained history use separately typed scoped records and
approved field/action policy. Never resolve a raw provider room first and
filter after. An unauthorized/equal foreign ID has no fallback.

Separate identities and accepted meanings:

| Identity | Meaning |
| --- | --- |
| `(A,T,W,P)` + admitted portable documentId | Stable server scope and current document binding. Core block ID scoped to canonical document, independent of provider container ID. |
| Active core revision | Exact local lineage view, not portable data or server/base token. A transformed new semantic operation must be checked against the actual current core revision. |
| Shared accepted page generation | Scoped durable accepted content order, not provider vector, actor sequence, workspace metadata, wall-clock, placement or session epoch. No global total ordering across pages. |
| Local durable authority/generation | Host-owned profile/file/origin and page state; working, locally durable and shared accepted are distinct. An offline local writer lock is no server grant. |
| Actor, client, grant and scope | SEC's currently authenticated principal, approved client/audience/consent/delegation, current policy/membership, correct scope and resource/action/field ceiling. Provider peer/replica IDs are mapped within verified context but are not authentication. |
| Frozen operation and result | SCALE-002 `operation-result (A,T,W,P,p,c,op)` with exact input digest, kind/profile, causal target/binding, result/disposition and checkpoint in value; p/c are authenticated principal and approved client. Identical identity and input returns original committed result only with current result-read authorization. Changed input conflicts, not a new replay key. |
| Provider frontier/checkpoint and adapter profile | Versioned internal candidate content lineage, causal update identity and mapping to canonical snapshot/IDs; distinct from content generation and grants, not portable data. A provider clock cannot advance authority state. |
| Current authority/routing/policy/grant/fence epochs | Current writer mode/admission, verified authority/placement and policy barrier. Never accepted from a raw update or stale peer. Do not silently reuse private single-writer fence or relax exact base checks. |

Production collaboration is a versioned distinct mode permitting multiple
current authorized actor/client writer grants to propose concurrent
operations in one page; only one trusted scoped server authority owns
accepted serialization. Capability and causal source must be explicit
and validated. No active-active multi-authority writes, multiple
independent stores or distributed transaction assumed; no cross-page
mutation by provider room or shared session. Initial SYNC-001 exact
single-writer fence and base rules unchanged. Future wire/profile,
provider frontier representation, bounds, policy and conflict mapping
require review and actual independent qualification before admission.

## Checked acceptance, delivery and failure ordering

1. Require admitted compatible envelope and actual server-owned typed
   route, verified current credential/actor/client, tenant/workspace scope
   and appropriate object/action/field policy using SEC's deny precedence
   and approved grant intersection. Establish current verified authority,
   placement and page binding from trusted state, not request selectors.
   Bound envelope parse, lengths and identity/digest extraction before
   any lookup; do not expand untrusted content or provider state yet.
   The result-read route and novel-write route have distinct checks.
2. Resolve an exact committed scoped request identity and input while
   current actor/result-read authorization and safe result projection/
   disclosure hold **before** applying novel-write generation/fence
   checks. A prior commit may already have advanced generation or its
   submitted writer grant/fence may have been superseded; neither alone
   prevents returning the exact prior result when its separate current
   result-read permission still holds. Full editable projection is a
   novel-write/subscription requirement, not an extra prerequisite on a
   currently authorized safe result-read. Changed input/key binding
   conflicts, unavailable result authority is unknown, not a negative
   receipt. Only a novel write needs current applicable writer grant/
   fence, admitted causal source and exact checked target. Provider-origin
   metadata is not an authorization decision.
   Before new collaborative subscription or mutation, require compatible
   schema/core/segmentation/codec and provider mapping, actual current
   grant and complete authorized editable projection; otherwise deny or
   separately qualified redacted read-only scope (SEC-003 prerequisite).
   Bound allocation, parsing, depth, lengths, causal pending and queues
   before staging. No generic map execution, ACL/property escalation,
   arbitrary URL fetch or hidden-field disclosure from provider data.
3. Stage novel frozen update on isolated bounded provider candidate
   state. Validate complete causal prerequisites or explicit bounded
   dependency-pending state; no acknowledgement of unapplied update.
   Derive actual effects, source/destination and affected resources,
   fields, IDs, text/marks/anchors and opaque/asset closure against current
   accepted snapshot. Recheck actual authorization and compatibility,
   then translate acceptable transform into a **new explicit checked
   transaction against the exact current core revision**, never replay
   a stale local base as current. Validate single legal ordered tree,
   schema, Unicode/graphemes, marks, limits, selection and preserving
   codec closure. Mixed valid+denied or invalid/unpreservable atomic
   effect cannot partially commit. Existing accepted state unchanged;
   retain only permitted original pending intent for explicit conflict
   handling. No provider-native generic undo or raw imported bytes can
   bypass core authority.
4. Execute final current-policy, grant/fence, lineage, causal frontier,
   result uniqueness and scope/placement checks in the authoritative
   per-page accepted serialization boundary. Serialize current policy
   change/revoke with commit. Under qualified STORE transaction, publish
   exact validated canonical snapshot/pointer, asset/opaque closure,
   provider checkpoint/retained accepted tail/frontier, scoped original
   result and any durable ordered journal/delivery record atomically.
   Candidate external references require independently qualified complete
   byte closure; no implied two-phase/different-store commit. A validated
   NoChange may have an exact result at same generation; no fabricated
   content event, duplicate mutation or out-of-band provider advancement.
5. Only actual qualified durable barrier publishes accepted result.
   Broadcast only committed, scoped, versioned updates to currently
   authorized recipients, rechecking policy at execution/disclosure and
   bounded stream continuation. A lost ephemeral signal or reordered
   delivery is not another accepted operation; use exact contiguous
   accepted checkpoint or authorized verified resnapshot. Do not report
   a stale projection as read-your-writes. The durable internal result
   can exist without successful response/disclosure. Crash/restart before
   commit leaves no new accepted mutation or durable acknowledgement;
   after commit before reply recovers exact canonical+provider state and
   same authorized idempotent result. Denial, unknown, held and local
   pending do not imply a new accepted effect.
6. Every protected read/asset/result/snapshot/delta/anchor/comment/
   history/mention/awareness/subscription/delivery checks current grant,
   actual projection and scope. If revoke wins before publication, no
   novel accepted effect; if valid commit wins, it remains committed
   but post-revoke protected result/queued disclosure is still denied,
   even when client's outcome is unknown. Cancel unsent frames and stale
   contexts; no peer ID, historical grant, token expiry or membership
   cache shortcut. SEC's issuer freshness and current policy constraints
   apply: unavailable authority fails closed without auto local admin or
   fresh data transfer. A retained locally permitted draft can be
   quarantined without destructive wipe or automatic shared-to-local
   export/fetch. Do not promise recall of legitimately delivered copies.

## Compatibility, history, recovery and untrusted update controls

Maintain versioned compatibility for actual provider, mapping, wire,
core/schema/segmentation and codec independently of SDK SemVer. Handshake
admission rejects unsupported mandatory profile/operation and incompatible
mapping before accepting data. Known optional opaque values retained
with exact identity/association and bytes; no interpreting as commands,
credentials or external resources. Old peers may replay only retained
compatible complete causality within reviewed limits and current grants.
Expired/compacted frontier, missing dependent update, unknown mapping or
untrusted peer state cannot force a blind replay or automatic downgrade.
Require authorized verified snapshot+frontier recovery or hold permitted
pending work for review. Preserve current canonical accepted state.

Checkpoint/compaction must retain necessary accepted causal semantics,
exact canonical identity, ordered accepted journal/result ledger and
required retained anchors/history under reviewed bounds. Provider snapshot
may omit pending dependencies or retain deleted protected content; it is
not portable export or permission to disclose history. Distinguish
provider log compaction, local actor-intent history, durable shared
comments and permitted historical views. Restore content as new checked
operation under **current** actor/grant, not a global history rewind.
History retention/compaction horizon and old peer resnapshot procedure
must be reviewed and qualified later; no unlimited retained log, old
peer compatibility promise or implicit access to deleted content.

For verified restore/rehome, preserve stable SCALE-002 keys and exact
accepted snapshot, provider mapping/frontier, asset/opaque closure and
all committed scoped result identities including ledger holes; verify
current principal/credential/membership/policy separately, old owner and
contexts fenced before new authority readiness. Do not revive old grants
even through fresh login, compare only highest generation, reset causal
identity or treat stale replica receipt miss as no commit. Unknown current
policy/ambiguous owner/missing closure => held readiness. No automatic
dual-write, cross-authority fallback or rollback over later accepted data.
Never log raw updates/private text/credentials/permission-bearing
addresses or unbounded telemetry; reject oversized/malformed, missing
causality, wrong scope/schema, mixed permitted+denied, unique-ID collision,
invalid ordering/cycle, unknown opaque/asset mutation and replay controls,
with bounded sanitized diagnostics. Exact production decoder/workload/
retention limits are later reviewed contract values, not guessed defaults.

## Candidate comparison: source-driven evaluation, no selection

Approve only the previously scoped SYNC-001 comparison: **Loro 1.21.3**
and **Yrs 0.28.2**, local/revisioned semantic control. The exact candidate
crate versions are investigation inputs, not adopted dependency or
license/rights approval. Official docs describe possible capabilities,
not verified Solace behaviour or guaranteed target support.

| Candidate/model | Relevant design mapping | Required proof/known caveat |
| --- | --- | --- |
| Loro movable-tree + text model | Tree nodes with ordered movement and attached data; rich marks with configurable expansion, relative cursors, peer-bound undo. | Map provider nodes to exact stable Solace IDs, one ordered tree; test concurrent move/delete/cycle, hidden/deleted descendants and no resurrection/reidentity. Validate mark expansion, canonical grapheme offsets, anchor and actor undo mapping. Pending causal dependencies may differ from applied export; shallow checkpoints restrict old updates. |
| Yrs (Rust Yjs model) text/map/sequence | Text/format, shared sequences/maps, state vectors/updates, sticky indices and origin-filtered undo; upstream shared integrated type generally not directly reparentable. Map stable logical node IDs separately from nested provider containers (candidate explicit node + parent/order relations). | Prove identity-preserving movement and deterministic sibling/cycle/delete policy without copying or duplicating nodes, exact UTF-8 vs UTF16 indexing and graphemes, field/mark/anchor parity and actor-local undo; origin not authenticated actor. Merged updates not a garbage-collection/retention proof. |
| No-provider/revisioned control | Canonical local transaction, server one current writer and exact accepted generation in admitted mode. | Reference valid semantics and refusal/durability oracle; deliberately incapable of multiwriter convergence. Do not market as production collaboration. |

Primary references:
- Loro pinned crate [1.21.3](https://docs.rs/crate/loro/1.21.3),
  [tree type](https://docs.rs/loro/1.21.3/loro/struct.LoroTree.html),
  [text type](https://docs.rs/loro/1.21.3/loro/struct.LoroText.html),
  [tree](https://www.loro.dev/docs/tutorial/tree),
  [text](https://www.loro.dev/docs/tutorial/text),
  [cursor](https://loro.dev/docs/tutorial/cursor),
  [undo](https://loro.dev/docs/advanced/undo),
  [encoding](https://loro.dev/docs/tutorial/encoding) and
  [shallow snapshots](https://www.loro.dev/docs/concepts/shallow_snapshots).
- Yrs pinned crate [0.28.2](https://docs.rs/crate/yrs/0.28.2),
  [TextRef](https://docs.rs/yrs/0.28.2/yrs/types/text/struct.TextRef.html),
  [StickyIndex](https://docs.rs/yrs/0.28.2/yrs/struct.StickyIndex.html),
  [UndoManager](https://docs.rs/yrs/0.28.2/yrs/undo/struct.UndoManager.html),
  [Options](https://docs.rs/yrs/0.28.2/yrs/doc/struct.Options.html);
  Yjs [shared types](https://docs.yjs.dev/getting-started/working-with-shared-types),
  [updates](https://docs.yjs.dev/api/document-updates) and
  [undo](https://docs.yjs.dev/api/undo-manager). Upstream model references
  require actual pinned Rust candidate and target confirmation.

Observed public crates-index version metadata 2026-12-28 lists both
non-yanked: Loro checksum
`832899fe9b2c9b6940e1c5f20a4ab80d79a017101460c224eb269e6933eb0e5e`,
Yrs checksum
`66d201de14c6b37b866118d07877abb471f07959c2c6a5cfb0f94235944804d3`.
Availability/metadata not actual downloaded/locked/language/ABI
compatibility or license review. Select only after matched source, exact
dependency graph/version/features/platform/build and independently
reviewed license/provenance, security and migration evidence. No
nonselected library enters the production dependency path.

## Prototype and required later independent acceptance

| Stage | Required exact evidence before promotion |
| --- | --- |
| SYNC-010 #75 disposable comparator | Same admitted synthetic CORE/codec/SYNC content/negative traces and schedules across both pinned candidates and revisioned reference, native Rust and actual browser WASM. Existing SYNC-001 prototype limits: two scratch replicas, ≤32 logical operations/case, ≤96 deliveries/schedule, ≤1 MiB per update, ≤30 s replay (not production SLO). Capture canonical bytes/digest and each semantic/anchor result, accepted vs held set, reordering/duplicate, incomplete causality, decode limits, compaction/old peer, memory/update growth and failures. Actual source/lock/build/target identity and independent reviewer. A comparator Hold is permitted for unavailable/incompatible prototype, not later production acceptance. |
| COLLAB-002 #669 actual engine decision | Choose one tested qualified compatible replicated engine or hold. Record dependency/rights review, deterministic policy for same-gap/overlap, marks/move/delete/split/join, exact stable identities/anchors, schema/profile version and retention. Three actual replicas with same eligible operation sets and adversarial delivery/duplicates must agree canonical result and negative controls; not just provider equality. Independent rationale vs comparator and control; non-selected provider absent production path. |
| COLLAB-003 #717, COLLAB-004 #718, COLLAB-005 #725 | Actual authenticated versioned bidirectional service transport and independent clients with selected provider, current actor/policy/roles and route. Exact commit/ack/fanout/deny race, duplicate/lost-reply and process recovery, compatible vs incompatible handshake, bounded queues and peer checkpoint retention/recovery; real authority transaction and restart, not mock/provider-only. |
| COLLAB-006 #719 through COLLAB-014 #740 | Actual independently packaged client/browser/desktop/native target journeys in admitted scope with real service; simultaneous authorized rich text/tree edits, stable anchors and rendering/input/selection, actor-intent undo, offline/reconnect, awareness, durable comments, invited roles/revoke, permitted historical views and recovery. Record exact target and deployment artifacts/builds, synthetic fixture/operations, scope/grants and exact observed checkpoints; denial/no partial/no protected disclosure controls. |
| SQA-S9 #821 | Independent production qualification requires COLLAB-002–014 and all applicable gates in exact admitted actual target/service scope with independently reviewed durable canonical state, denied/revoke/current-policy, restart/recovery and feature receipts. No optional prototype Hold, local-only receipt, synthetic convergence or narrower one-writer profile substitutes. Owner separately approves supported scope; this S0 design cannot authorize rollout. |

Additional earlier local/no-network and private target gates retain their
own admission criteria and are not conditioned on this later production
qualification. All stages/actual runtime receipts Not run. Future exact
fixture, canonical checkpoints, version/profile, case schedules,
owner/reviewer and observed output must be pinned; no claim from doc-only
reference checks. Record missing required resource/target/evidence as
Hold, not passing or voluntarily skipping required production feature.

### False-release negative desk controls

| Proposed evidence | Required reviewer disposition |
| --- | --- |
| Independent local-only SDK/codec/parity receipts without provider or server | Eligible for local-only review, production collaboration Hold. |
| Matching authorized durable one-writer reconnect plus local | Eligible only for initial admitted reconnect scope, production Hold. |
| Two synthetic/provider-only replicas agree; comparator passes or is held, no qualified actual selected runtime | Production Hold. |
| Selected library builds/converges, missing current grant fence, authorized full projection, atomic durable server result or actual denied/revoke race | Hold, no protected shared acceptance. A callback or socket send is not acknowledgement. |
| Real server result but no exact scoped replay, old schema/expired peer, retained draft, restart or actor-intent conflict controls | Hold, even if happy path works. |
| Real browser clients, desktop/native claim based on browser or simulator only | Only the actual qualified row may be reviewed; unsupported required targets hold full production scope. |
| Real provider, transport and client edits but comments/presence/invited sharing/undo/history receipts absent or synthetic | Production Hold; these are required features, not optional comparators. |
| All required versioned, actual independently accepted profile/target/service receipts with matching scope | Eligible for explicit owner scoped qualification decision, not automatic release or broader supported deployment. |

Confirm no unsupported execution or installation follows from this design.
An independent reviewer compares this decision and operation/target
matrix with source contracts and explicit false-release controls; record
exact revision, environment, reviewed expected outcomes and missing
runtime evidence. The test plan is a desk review, not a Rust/WASM/native
or service runtime pass.

See the [production collaboration profile](../collaboration-profile.md)
for the operation/conflict and target matrix.
