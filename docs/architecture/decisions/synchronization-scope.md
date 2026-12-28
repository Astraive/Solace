# SYNC-001: Synchronization scope and authority

**Status: proposed decisions for independent review, not implementation.**
Review in [SYNC-001](https://github.com/Astraive/Solace/issues/54) after
[CORE-001](../contracts/document-semantics.md),
[CODEC-001](../contracts/portable-format.md) and
[STORE-001](storage-authority.md) are accepted. Keep local SDK operation
independent of a collaboration provider. This decision does not install a
CRDT, choose a network transport, authorize deployment or qualify
simultaneous multi-user editing.

## Decide each mode separately

| Mode | Proposed disposition and behaviour | Required qualification before a support claim | Exclusions |
| --- | --- | --- | --- |
| No-network standalone baseline | Select as the initial editing baseline. The Rust core owns local semantic changes, selection and history; a host can export or optionally persist valid snapshots. No peer identity, account, server, delivery or CRDT needed. | Exact native/browser core parity, independent SDK consumer, codec round-trip and local storage/restart evidence where a host claims durability. | No remote receipt, reconnect, cross-client presence or automatic merge. Local SDK works without workspace storage; persistence support is separately qualified. |
| Revisioned single-editor replication | Select as the **initial optional reconnect qualification candidate**, not supported behaviour. One current writer fence per authorized document scope at the server. The local authority can retain pending offline edits and an outbox; synchronize against the same expected durable server generation. No simultaneous writers accepted. | Demonstrate browser local durable snapshot/outbox, authorized server validation and atomic commit, duplicate/lost-response and stale/revoked-fence recovery, restart and asset closure in a named isolated browser/server deployment. | No remote write while disconnected, multi-writer merge, live cursor service, HA/multi-node deployment or desktop/native sync support. Missing authority decision holds the mode. |
| Loro versus Yrs bounded experiment | Approve investigation only; defer dependency and conflict-policy selection. Run the same synthetic rich text and movable-tree traces on both with adapter mapping and core validation. | Pinned comparator/source/configuration, exact projection and repeatability per trace/schedule on native Rust reference and actual browser WASM; run independent negative controls. Capture conflicts, decoder/budget failures and unsupported behaviour. | No production client, authority, live data, library installation by this ticket, server topology, mobile or desktop sync qualification. Any provider-only convergence is insufficient for real deployment. |

The independent reviewer evaluates these scope choices and their exact
fixture identities separately; the project owner records the scoped
decision. All execution statuses today are **Not run**; no mode has
runtime support established. The later required
[COLLAB-001 production collaboration decision](https://github.com/Astraive/Solace/issues/71)
must define and qualify a real-time profile beyond single-editor reconnect.
The experiment is not a way to defer that required production feature
forever or to sign it off as an optional prototype.

## Keep identities and authorities separate

| Identity/authority | Meaning and boundary |
| --- | --- |
| Document and block identity | Portable logical IDs, stable through valid moves/edits; core validates one acyclic ordered tree, unique IDs, known schema and canonical text. A provider's object/node/peer ID is an adapter mapping, not an application identity or portable field. |
| Active core revision | One immutable committed view in one open lineage. CORE-001/002/003/005 validate exact base, typed failures, atomic publication and mapped selection; do not use another session's coincidentally equal revision token. |
| Local workspace authority | STORE-001 browser/desktop candidate owns a separately scoped durable generation, active local writer fence, page/asset closure and (when enabled) pending outbox. Core approval alone does not mean local commit. |
| Shared authority | Server owns the authenticated workspace/document scope, current permission and writer fence, expected durable generation and durable operation-result record. It validates the semantic effect against the authorized accepted base; a provider state/update or client's snapshot is not authority to mutate it. |
| Actor/client identity | A server-authenticated actor scope and unique client/update identity for the authorized exchange. Peer IDs, session handles and portable document IDs neither authenticate an actor nor grant read/write access. |

The engine remains free of network/storage/server imports. Host/service
layers provide persistence, delivery and authorization through explicit
boundaries; a sync adapter maps candidate operations/state to validated
core semantics without publishing a parallel editing model. Do not have
the headless SDK import workspace services or automatically fetch content
from unknown sidecars. Actual storage, server/identity/role policy and
transport/scale choices stay in STORE/SERVER/SEC/INF/SCALE decisions.

## Initial reconnect requires one writer authority

A conceptual exchange record (not a fixed wire schema) names sync protocol
identity/revision, authorized scope and client/operation identity, exact
expected accepted server generation and accepted canonical snapshot
identity/digest, writer-fence/grant context, requested semantic operation
sequence and exact verified input digest. Bind the request
to the approved document schema, core/segmentation and portable-format
profiles. Sync protocol versions, package SemVer, portable-format versions,
server generation and core session revision are distinct. Unknown
mandatory protocol/profile or unsupported operations reject before
publication, not auto-negotiation with guessed semantics. Future SYNC
tickets define the exact bounded encoding and transport.

1. A locally accepted edit is **working** immediately; no network wait.
   Commit the valid snapshot and its complete asset/opaque sidecar closure
   plus outbox entry in the selected local authority's one transaction.
   Only that qualified barrier marks it **locally durable**; denial or an
   uncertain local result cannot be called saved. The pending record
   preserves original base, request identity/digest and recoverable draft.
   Queue local intent in deterministic order. Prepare one frozen delivery
   batch at a time against the remembered accepted canonical base and its
   staged operations; never send a host session revision as a server
   revision or guess the next server generation. Once an identity/digest
   is submitted, later edits are a separate pending trail, not a mutation
   of that transmitted request. Advance to the next delivery only after
   a matching receipt and explicit validation of its exact new base.
2. On reconnect, the server authenticates and checks current workspace
   permissions, document sharing scope and the current writer fence.
   A second tab's local fence is not a server grant. A replacement writer
   invalidates the previous writer fence; an old/missing fence cannot
   authorize a late write. Lookup of an earlier committed result requires
   a separate current scope/receipt authorization, never authority inferred
   from the old fence. Design with
   [SERVER-001](https://github.com/Astraive/Solace/issues/66) and
   [SEC-001](https://github.com/Astraive/Solace/issues/70); their qualified
   authority policy is required for a shared deployment.
3. In the server's single selected authority transaction, authorize the
   applicable operation and check for a matching committed result by
   scoped operation identity and exact digest **before** applying the
   expected-generation check to a novel write. A duplicate may already
   have advanced that generation; finding its original receipt is not a
   new write. For a novel write require the current fence/grant and
   expected generation and accepted canonical source identity, then validate
   the requested semantic effect against the accepted base with the Rust core, and
   verify complete codec/asset and opaque sidecar preservation. Publish
   the accepted snapshot/pointer and durable operation result together.
   A validated NoChange produces no new content transition; it may have a
   durable request-result record at the same content generation. An
   incomplete or invalid effect is never a partially accepted document.
4. Return **server acknowledged** only after the authority's actual
   durable commit or a matching authenticated lookup of that committed
   result. A socket send, provider event, local queue or provisional
   acceptance is not an acknowledgement. Repeated identical operations
   return the original scoped receipt without re-applying or advancing
   the generation. Reusing the identity with different input is a
   conflict. Do not disclose stored results to a now-unauthorized actor.
5. If the response is lost or either commit outcome is uncertain, retain
   the pending operation and query the same authorized authority by
   identity/digest. An unavailable lookup is not a negative lookup.
   Retry the same operation only after an authoritative no-commit result
   and the original expected generation/grant are still valid. A stale
   base or new fence requires explicit reconciliation, not blind retry
   against whatever state is current. No cross-authority transaction,
   replication or backup promise follows from these separate receipts.

### Unsupported simultaneous changes

An offline writer may return after the server accepted a different
authorized writer's change. Keep the previously committed shared
snapshot, the user's local durable/pending draft and its base/operation
identity and show an explicit conflict/authorization disposition. Do not
overwrite the newer accepted generation, silently rebase old offsets,
choose a deletion or move winner by timestamp, or discard protected
opaque values. Where authorized, obtain a fresh accepted snapshot and
let the user inspect/reconcile the retained draft with it; construct new
validated intent at that exact new base. An export/recovery of the private
draft remains a separate authorized operation. If permission is gone, do
not retrieve the latest shared state or expose other actors' content;
retain only the user's permitted existing draft and require appropriate
authority for any shared operation.

No-network mode excludes automatic merging; independent local forks can
be compared privately. Revisioned replication rejects unsupported
concurrent effects. CRDT trials retain both isolated intents, record each
schedule's projection/conflict outcome, and withhold shared acceptance
when no approved preservation resolution exists. Even a deterministic
winner that loses an intent must not silently become the shared state.

## Rich text, tree, cursor and undo ownership

| Behaviour | Required boundary |
| --- | --- |
| Text and formatting | Exact Unicode scalar sequence and normalized mark sets, canonical UTF-8 byte endpoints and pinned grapheme boundaries per [CORE-002](../contracts/selection-offsets.md). Adapters convert provider-specific offset units and explicit mark expansion behaviour; never assume equivalent units or derive semantics from rendered tags. |
| Insert, move and delete | Keep the same logical block IDs and ordered children; move the existing subtree, not a new ID copy. Validate reachability, unique parentage, no cycles, schema and quotas. Deletion of an anchor's block/ancestor makes that anchor unresolved. Compare the move-vs-delete and two-valid-moves-forming-cycle contrasts without inventing a winner. |
| Opaque optional values | Known edits may preserve exact canonical sidecar values, tokens and stable attachment across moves and text edits. Hold deletion/reidentity/schema/feature changes when preservation cannot be established; no provider merge, storage write or opaque URL may bypass CODEC-001. |
| Cursor format | Host-local CORE-002 anchor/focus and affinity bind to the exact active core revision. For an experimental shared presence record use the authorized shared scope, portable document ID, accepted generation, authenticated actor context, per-context sequence, and anchor/focus each carrying stable block ID, canonical UTF-8 byte offset and logical affinity. No credentials, server-private IDs, DOM coordinates or provider-specific cursor IDs in portable export. |
| Cursor lifetime | Resolve only against the matching authorized accepted snapshot, then apply an explicit contiguous mapping if available; on missing generation, lost mapping, revoked scope or deleted target report unavailable. Preserve original direction/roles. A private pending draft cursor is not present on shared state. Presence is ephemeral display metadata, never itself a committed edit or durable content receipt. |
| Undo/redo | The accepted [CORE-004 local history contract](https://github.com/Astraive/Solace/issues/43) owns local intent groups. A server receipt of the same local content is not another core edit or undo group. An adopted state-changing external accepted transition ends the local run and clears both stacks under CORE-004; never undo somebody else's change or rewind a shared generation. Candidate provider undo is not authority. Inspect provider-origin attribution in isolated trials without accepting any remote undo into the local contract. Collaborative local-intent undo/redo requires a separately reviewed contract and parity/peer tests. |

For a reference shared cursor (only a fixture), on accepted generation 9
in `doc-sync`, P1 anchor byte 19/affinity before and focus byte
4/affinity after correspond to browser UTF-16 coordinates 10 and 3.
The normalized interval is [4,19), backward. The fixture records the
exact semantic fields. A candidate's relative cursor may be used
internally to propose a mapped position, but the normalized mapped
anchor must be validated on the corresponding core snapshot. If omitted,
out of scope or unresolved, do not invent a substitute.

Portable export includes the validated logical snapshot and admissible
opaque data, not workspace actor IDs, grants, writer fences, sync protocol
state/vectors, presence, replication logs/outbox, acknowledgements, live
revisions or undo stacks. Recovery of an exact synchronized workspace
requires its distinct STORE/SYNC backup scope, not a portable file alone.

## Compare candidates on one bounded fixture

These exact Rust package versions are proposed experiment targets, not
adopted dependencies. Record actual resolved crate/source digests, flags,
Rust/WASM builds and toolchain with any future run; re-review version
changes. The source documentation establishes candidate capabilities only.

| Candidate | Source-based hypothesis | Risk/check on the same traces |
| --- | --- | --- |
| Loro 1.21.3 | The [upstream release's Rust documentation](https://docs.rs/crate/loro/1.21.3) and [tree reference](https://www.loro.dev/docs/tutorial/tree) describe rich-text containers, movable trees and per-node data. Its [text API](https://docs.rs/loro/latest/loro/struct.LoroText.html) distinguishes Unicode scalar and UTF-16 coordinates. Map stable Solace IDs to provider tree IDs and compare explicit style/range behaviour. | Library convergence and node deletion/move semantics may not preserve user intent, required schema or opaque values. Examine cycle/deletion conflicts, mark expansion, cursor conversion, undo attribution and bounded updates; never assume provider state is a commit. |
| Yrs 0.28.2 | The [Rust Yjs-port release](https://docs.rs/crate/yrs/0.28.2) documents text, array and map shared types; [TextRef](https://docs.rs/yrs/latest/yrs/types/text/struct.TextRef.html) and [StickyIndex](https://docs.rs/yrs/latest/yrs/struct.StickyIndex.html) provide useful rich-text and relative position primitives. A credible adapter comparator uses explicit stable node IDs, parent edges and ordered sibling-position records rather than aliasing one nested shared object under multiple parents. | Extra hierarchy reconciliation is needed: raw merged parent/order records can disagree or cycle. Require an explicit valid projection and hold unapproved move/delete outcomes instead of silently reassigning identities. Verify formatting, duplicate update, offset-unit conversion and retention with the same expected portable results. |

Run both under the same proposed bounded plan: two scratch replicas,
at most 32 logical operations per case, 96 delivered updates per schedule,
1 MiB per candidate update and a 30-second wall budget per replay
(excluding build/setup, not a product latency threshold). Exercise both
A→B and B→A orders and duplicated deliveries, recording exact inputs,
provider-specific output sizes/status and canonical core projection
per schedule. No package installation or source work is part of this
decision. Missing tooling/artifacts/targets remain Not run; a bounded
runtime failure or invalid projection is a non-passing observation.
Compare correctness and preservation before any cost or performance
conclusion. Experiments are isolated; no candidate may write real
accepted shared storage or infer access authority.

## Pinned fixture and negative control

Review [candidate-traces.json](../../../tests/fixtures/sync/candidate-traces.json)
fixture `sync-candidate-traces@1`: 39548 UTF-8 bytes, SHA-256
`90e3f7e6839f5ce89b58d9b694afa69cab7da367ea17867ecc54e644f4ada5de`.
The source contains one exact portable nested document, synthetic actor
contexts, generation distinctions, expected canonical checkpoint hashes,
a scoped logical cursor, 12 independent cases and each synthetic operation’s canonical JSON digest (review identity, not a wire encoding). Each case resets
the baseline: root [G1,G2], child P1 with mixed Unicode, overlapping marks
and an inert optional sidecar, and P2 with `keep`. All four mode entries
(local baseline, revisioned writer, Loro, Yrs) state a proposed result,
hold or explicit exclusion and **Not run** execution status.

| Reference case family | Required review observation |
| --- | --- |
| Serial move + text, independent Unicode marks + text, invalid inner surrogate | Preserve stable IDs, nesting, exact canonical mark/byte outcomes and sidecar; reject invalid range rather than clamp; candidates compare one canonical projection where independently valid effects commute. |
| Offline reconnect, repeated update/lost response, conflicting reused ID | Distinct working/local durable/shared acknowledgement, one remote commit after current grant and checked base, original receipt on idempotent duplicate, explicit conflict for changed payload. |
| Simultaneous move vs delete and cycle-producing parent edges | Both independent drafts recoverable; no unsupported concurrent accepted write in single-writer mode; comparative scratch merge projections reviewed, invalid/unresolved effects held rather than silently accepted. |
| Undo and accepted out-of-band transition, stale/unsupported protocol, incomplete asset closure, opaque-sidecar loss | Local history barrier, bounded typed refusal/recovery, complete snapshot closure and preserved content; no remote history rewind or fabricated acknowledgement. |
| Remove current workspace permission/fence decision | Deny shared publication/lookup/dissemination; independent convergence is insufficient. Retain private permitted draft, no unauthorized shared read. This mode cannot qualify for deployment. |

This is an exact **design fixture** and a record of expected dispositions,
not a running benchmark or CRDT result. Retain its digest, compared
candidate versions, review observations, unresolved policies and
project-owner scoped dispositions. Do not close the later implementation
or production collaboration gates based on these synthetic examples.
