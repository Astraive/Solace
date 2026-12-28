# SDK-001: Headless session and injected engine boundary

**Status: provisional design decision, not implementation or released
API.** Review in [SDK-001](https://github.com/Astraive/Solace/issues/58)
against [document semantics](../contracts/document-semantics.md) and
[WASM-001](../contracts/wasm-boundary.md), incorporating
[selection offsets](../contracts/selection-offsets.md),
[validation](../contracts/validation-contract.md), and the accepted
[change-set decision (CORE-005)](https://github.com/Astraive/Solace/issues/44).
This freezes semantic responsibilities for the first session contract,
not source-level TypeScript declarations, package names, public wire
encoding, a measured browser ABI, or native platform support.

## Decision and compatibility identity

One framework-independent TypeScript SDK coordinates editor sessions.
A host supplies an engine-binding factory; the SDK consumes a semantic
engine interface, never selects a workspace, imports a concrete browser
or native implementation, or discovers a server/account. The Rust core
is the single authority for document mutation, transaction validation,
revisions, history, and logical selection mapping. Binding adapters
translate between the common semantic interface and the actual WASM or
native transport, enforcing their bounded profile and resource ownership.
Follow [FND-001](../decisions/workspace-boundaries.md) and its
[dependency map](../sdk-and-adapters.md#dependency-map).

Use the initial design identity `sdk-session-v1` for this common semantic
contract. The factory supplies a binding compatible with that identity
and explicitly declares its semantic capabilities and supported
schema/validation/segmentation profiles, codec/open capabilities,
operation families and actual bounded transport profile. A browser
candidate uses `wasm-bridge-v1` internally; the native ABI and its
admitted limits are separate decisions. Unsupported contract/profile or
unavailable required capability fails before offering a live session.
Optional capabilities are explicit, not silently assumed. Common
semantic compatibility is independent of transport ABI/wire version
and package version.

Every result is scoped to one document identity, live revision lineage
and exact revision. Preserve these as opaque exact identities across
host and binding; numeric examples do not authorize lossy JavaScript
numbers. A portable `documentId` identifies portable data, not a live
handle, lineage, authorization or durable storage. No renderer state or
workspace credentials enter the engine's document model.

## Ownership

| Participant | Owns and must do | Does not own or imply |
| --- | --- | --- |
| Host/application composition | Select/supply compatible binding factory; choose portable/new-document inputs; authorize requested document/actions before dispatch, including after queued waits; establish migration consent; own rendering, focus/IME/UI intent, persistence, account policy and lifecycle/cancellation decisions. | Host authorization cannot bypass engine invariants; accepted edit is not durable save or permission decision. |
| Headless SDK | Negotiate session contract, own returned logical session resource, validate host shape/context and lifecycle, serialize session work, reconcile exact accepted revisions/changes or explicit snapshots, coordinate canonical selection references and ordered observers. | No independent mutation algorithm, renderer, DOM/React dependency, workspace/network service, storage provider, OS keyboard policy, auth system or direct concrete binding dependency. |
| Injected engine binding | Translate bounded semantic values to/from actual transport; enforce its compatible profiles and limits; own opaque engine handle, buffer/copy lifetime and complete capture/release. Preserve codec sidecars through admitted paths. | No change to core semantics, implicit full-tree dispatch response, unsafe borrowed result or durable acknowledgement. |
| Rust core and portable codec | Authoritative model, revisions, atomic operations, validated selection/history, typed failures and accepted changes; bounded codec interpretation/sidecar preservation. | No UI lifecycle, host permission, observer scheduling, transport reliability, app storage or service direction. |
| Presentation adapter/renderer | Interpret accepted projections and scoped changes, maintain visual view, map explicit input/selection and recover an out-of-date cursor. | Do not infer stable identity from row order, visual caret, DOM text node offset or HTML; no independent semantic mutation. |

A browser host injects a WASM binding and a native host injects an
independent native binding conforming to the same semantic contract.
A host may use React, a native surface or no renderer; neither SDK nor
engine interface depends on React, workspace services, server/sync or
persistence.

## Session and operation families

Call labels are conceptual review notation, not exported methods or
fixed TypeScript signatures.

| Family | Required semantic inputs | Required outputs and rules |
| --- | --- | --- |
| Create/open | Host compatible binding factory and contract/capabilities; authorized new-document or bounded portable-open input; cancellation context | Negotiate, invoke binding open, return opaque SDK session plus document/lineage/revision acknowledgement after successful admission. Binding handle private. No hidden full document; session awaits initial explicit snapshot. Failure/abort exposes no partial live session. |
| Capture snapshot | Live session, intended lineage and explicit current-view request | Complete consistent semantic projection stamped with captured revision/context, installed only after fully validated receipt. Binding may stream bounded chunks privately. No engine edit or implicit observer transition. Portable export is separate. |
| Resolve selection | Ready session, matching document/lineage/revision, stable text-block ID(s), tagged UTF-8/UTF-16/grapheme offsets, affinity and anchor/focus roles | Binding/core validates and converts to canonical byte anchors or explicit failure; no new document revision. Host visual focus/selection stays separate. |
| Dispatch batch | Ready session, exact document/lineage/held base revision, ordered bounded core operations keyed by stable IDs, optional validated source selection and contextual history intent, cancellation context | Authoritative Changed with exact base/successor, ordered compact changes, affected IDs/root indicator and requested mapped/unresolved selection; or NoChange at same revision; or typed rejection with unchanged committed state. Accepted-but-snapshot-required and uncertain recovery below. No implicit retarget, split, retry or whole-tree response. |
| Observe | Live session, subscriber baseline/cursor matching validated projection, or initial snapshot/observation handshake | Ordered immutable owned change notifications for contiguous accepted document revisions; separate recovery/reset/close control. Subscriber owns a disposable subscription and renderer reconciliation. |
| Dispose | SDK session or subscription reference | Logical invalidation and cancellation before cleanup; no new ops/notifications, implicit save/export or resurrected session. Close underlying handle exactly once when safe. |

Session facade is distinct from engine handle or module instance. After
successful open SDK owns that session's handle and cleanup, not unrelated
handles, modules, renderer resources or shared factories. An SDK session
cannot replace its binding while retaining old handle/lineage/revisions.
Reopening/importing is a new session/lineage with explicit projection;
never reuse a disposed facade or foreign binding token.

Session lifecycle:

- **Opening:** no exposed usable session.
- **Open-needs-snapshot:** admitted handle exists; no projection or
  dispatch against a guessed initial state.
- **Ready:** validated projection for exact lineage/revision installed;
  commands and matching observation eligible.
- **Fenced-needs-snapshot:** gap, invalid projection, stale authoritative
  revision, accepted recovery notice or uncertain result prevents mutation
  from stale view until explicit recovery.
- **Disposing/disposed:** stop new work and observer deliveries,
  settle/cancel in-flight work safely, invalidate subscriptions and release
  underlying handle. Repeated facade-level dispose is idempotent cleanup,
  not a second engine close dispatch.

A refused pre-dispatch request (host cancellation, disposal, checked
shape/context mismatch, or busy binding) produces no accepted transition.

## Checked host inputs, binding outcomes and bounds

SDK checks are not a second semantic engine. Reject missing/invalid
fields, unknown session reference, wrong context/lineage, unready or
disposed session, inadmissible declared capability, and known stale host
projection before forwarding when known. Check tagged offsets, exact
integer representation and bounded collections without clamping,
reinterpretation or replacing IDs with row numbers. Where encoded size
cannot be known in SDK code, the binding enforces its exact profile before
allocation; do not fabricate measured byte counts from object sizes.

| Result category | Meaning / caller action |
| --- | --- |
| Checked host-input rejection | No command forwarded: malformed host shape, wrong session/context, known stale projection, not-ready/disposed or cancellation before dispatch. Explicit host-stage reason, not fabricated core failure. Correct input/recover projection before fresh intent. |
| Binding typed rejection | Binding/core refused before committed mutation. Preserve CORE-003 class/reason/profile, bounded diagnostics and operation index where applicable, or defined bridge/codec extension. Stale authoritative revision fences affected projection; other validation failures do not imply mutation. |
| Not dispatched / busy | Only a new checked dispatch after hold resolved and exact base still valid. Not implicit retry/split or successful edit. |
| NoChange / Changed | Authority reports same revision/empty change stream, or one committed successor with ordered compact change records. A request size, promise or callback does not prove commit. |
| Accepted recovery required | Known committed successor but no bounded ordinary result (e.g. WASM `snapshot-required`). Do not advance held projection cursor on notice; obtain explicit authoritative snapshot, never label rejection or repeat edit. |
| Unknown outcome / invalid handoff | Trap, interruption or malformed response without reliable outcome evidence. Fence until authoritative state recovered; no automatic rejection, success, rollback or retry. |

Validate the whole batch semantically inside Rust, including ordered
indices, IDs, Unicode boundaries, logical quotas and atomic rollback.
CORE-003 quotas apply independently of bounded binding representation.
WASM proposes 64 MiB command, 16 MiB ordinary delta and 128 MiB complete
explicit bulk body (1 MiB chunks); these are profile ceilings, not
performance targets or native support. A native implementation must
declare/enforce its own bounded profile, tested for parity within the
common admissible scope. A valid logical engine transaction may be
refused atomically before commit if its binding cannot maintain the
recoverable-snapshot invariant.

Ordinary successful edits return bounded, owned affected semantic records
with no unchanged full document or renderer tree. Explicit capture alone
returns complete bounded snapshot data. Reject unbounded sizes/framing
before allocation, never switch encoding or split a batch to bypass a
refusal. When a commit is already known but a bounded delta is unavailable,
honor accepted recovery notice and hold projection cursor rather than
emitting partial data or undoing the commit. If handoff fails, obtain
authoritative snapshot on usable instance; an unusable instance requires
recovery from independently known state, not guessed reopen/retry.

The SDK must recheck the applicable host-provided authorization and
cancellation state at dequeue before an actual dispatch; if revoked or
unavailable, refuse rather than silently send the queued request. The
SDK does not implement domain permission policy.

The host must not directly mutate the binding outside the SDK-owned
session. Future sync/history/extension actions enter reviewed command
and capability paths. Portable opaque-sidecar policy is an admission and
preservation obligation: allow known edits only when validated stable
association/token and canonical values survive the actual host path;
unknown opaque values never gain executable or model semantics.

## Revisions, selection and ordered observers

The SDK stores its last validated reconciled projection and exact
context/revision. Every command or observed delta names the exact base.
Apply a matching successor's complete ordered records to private
staging projection, verify and atomically install projection and
revision together. Do not change revision alone, patch another lineage,
or modify historical snapshot. Invalid or mismatching projection data
requires recovery, not text/identity guessed by renderer.

Resolve selection against the same immutable text and revision.
Browser adapters translate DOM endpoints into tagged block-relative
coordinates; native adapters supply their actual tagged coordinate.
The core's pinned grapheme semantics, not host segmentation or visual
offset, establish canonical validity. On accepted edit, requested
mapped/unresolved caret or range belongs to that successor; preserve
affinity and endpoint roles. Do not reuse the caller's mapping for a
different observer. Deleted-block or discontinuous source selection
stays unresolved until host establishes explicit fresh valid selection;
no sibling or adjacent-row substitute. Host-only navigation can establish
a new validated selection but creates no document revision.

The SDK coordinates ordered observation, not event transport or
persistence. Initial profile serializes dispatch/capture per session
consistent with binding's transfer restrictions. Never invoke listener
callbacks while Rust state or memory is borrowed. Deliver owned immutable
values outside engine boundary; observer exceptions/disposal cannot
roll back committed edits. Callback-requested commands are new
serialized work with a fresh checked base, never reentrant mutation.

For each subscriber:

1. Establish explicit validated baseline (already installed snapshot or
   capture plus observation cursor tied to exact captured revision).
   Registration/capture must be atomic relative to events or retain
   proven contiguous successors. If continuity cannot be established,
   require explicit resnapshot; do not infer initial state from a diff.
2. For each reconciled Changed transition, deliver one matching ordered
   notification for the whole atomic batch, base to successor. Reject
   and NoChange emit no document transition. Selection-only/availability
   statuses are separate from revision events.
3. Keep finite count/byte-bounded queues per session/subscriber; their
   actual values and scheduling must be declared and verified before
   runtime support. Never let a slow/failed consumer retain unbounded
   results or force ordinary edits into full-tree dispatch. A subscriber
   that misses or fails to apply a record is fenced, receives a distinct
   recovery-required status; other valid observers need not lose continuity.
4. Duplicate or out-of-order changes cannot apply onto wrong bases.
   Only positively identified exact already-handled events may be
   deduplicated before reconciliation. Gap stops incremental delivery on
   affected cursor. Session-level gap or accepted recovery notice fences
   all affected subscribers and prevents incremental mutation from stale
   projection.
5. Explicit resnapshot installs one complete checked captured view for
   intended context/revision. Establish fresh baseline at that revision
   (or replay provably contiguous queued successors). Send separate
   reset/control resolution, not invented historical changes. If queue
   cannot prove continuity, discard it/repeat recovery. Listener receipt
   is delivery evidence, not paint, durable save or remote acknowledgement.

Retained owned results remain usable historical data after memory growth
or disposal; they do not authorize new commands. Disposing subscription
ends future notifications without closing session. Session disposal
stops new notifications, releases subsidiary capture/subscriptions and
rejects operations, without retroactively undoing callbacks or commits.

### Cancellation and cleanup

Host cancellation before open/dispatch prevents starting that operation.
If cancellation races in-flight open, resolve admission; release any
newly allocated handle not delivered. Unknown admission/commit outcome
requires binding recovery/teardown protocol, not abandon a possibly
live resource or claim success.

After dispatch, cancellation is not a rollback promise. Reconcile known
accepted outcome for a live session and notify valid observers even if
caller stops waiting; if uncertain, fence and recover explicitly.
Never repeat identical edit just because caller stopped awaiting.
Host authorization is checked before dispatch, not inferred from handle
or cancellation.

Dispose immediately prevents new operations and observer deliveries,
cancels unstarted work/compatible capture and settles in-flight engine
work or records uncertain cleanup. Close underlying handle once safe,
invalidating before release per binding. SDK repeat dispose is idempotent;
retired binding handle is not valid for a second close. Cleanup/instance
failure is reported distinctly and session stays disposed; host may
need independent module recovery. Disposing one session does not tear
down unrelated sessions/shared factory, implicitly export/save or prove
an accepted edit durable.

## Independent common-call traces

Review checkpoints use the same logical fixture, not executed native/
browser behavior or API declarations. Hosts have separate binding handles
and lineages with equivalent semantic state; revisions illustrative.

Initial root `[P1,P2]`: paragraph P1 text `Aé👩‍💻אבZ` (decomposed e +
acute), P2 `next`; no marks, children or optional/required features.
P1's exact UTF-8 bytes are
`4165cc81f09f91a9e2808df09f92bbd790d7915a` (20 bytes, 11 UTF-16 units).
Caret after emoji: byte 15, UTF-16 unit 8, after affinity per CORE-002.
Both hosts use the same approved review schema and semantic profile.

| Conceptual host call | Browser (injected WASM factory) | Native (injected native candidate factory) | Same semantic checkpoint |
| --- | --- | --- | --- |
| Create/open | Authorized compatible browser factory, source/context | Authorized compatible native factory, same logical source/context | New live session/handle, illustrative r7, no implicit tree or workspace initialization; distinct lineage per host. |
| Explicit snapshot and observe | Capture initial browser projection, register observer relative to r7 | Capture native semantic projection, same baseline semantics | Complete r7 root [P1,P2], exact text and identities; cursor r7. |
| Resolve caret | Block-relative UTF-16 unit 8, after affinity | Canonical byte 15, after affinity (if native reports UTF-16, tag that unit instead) | Both resolve P1 byte 15 at r7; no edit/revision. |
| Dispatch insertion | Canonical edit at r7, P1 [15,15) inserting ASCII `!`, source caret | Same normalized semantic batch/selection | Exactly r8; P1 `Aé👩‍💻!אבZ`, P2 unchanged. Compact splice P1, affected [P1], unchanged root, mapped byte 16 (unit 9), after affinity. |
| Observe | Install valid r7→8 change then schedule view | Install same changes then schedule native view | One notification, atomic batch, no whole-tree stream or implied save. |
| Dispose subscription and session | Unsubscribe/view cleanup, dispose session and close own binding handle | Same calls with native factory/handle | No subsequent callback/dispatch, retained r8 data historical, repeated SDK dispose doesn't call retired handle. |

Both callers use the common session contract. Actual native ABI, visual
selection/IME conversion, React integration and runtime performance need
later independent evidence.

### Stale-projection and binding-rejection contrast

Continue independently from r8 before disposal. Healthy session moves
P2 from root index 1 to root index 0 (after detach), receiving r9. Root
is now [P2,P1]; P2 still `next` and P1 still contains the inserted `!`.
A second presenter remains at r7 and missed both changes; its old UI's
first row was P1 with old caret byte 15.

The stale presenter submits an edit tagged r7 and P1. SDK knows its r7
base is not the installed r9 projection, rejects before dispatch
(checked host-input rejection, `stale-projection`) and fences that stale
cursor. Independently review the binding's stale-base rejection control
by submitting that stale command against authoritative r9: require
CORE-003 `stale-revision / base-revision-mismatch` before staging, with
unchanged revision 9, order/texts/history/redo and accepted change stream.
If a binding returns this actual failure, SDK preserves the exact typed
result and fences the affected stale projection, not a false success.

Do not retarget stale edit to current row zero (P2), apply old offset
to current P1 because it is still legal, advance to r10, or silently
retry. Host sees stale failure/recovery requirement, not successful
keystroke. Request explicit complete r9 snapshot and establish observation
at that exact revision. Only then may host resolve fresh intent/selection
by stable identity on r9 and submit a new checked command, not automatic
replay.

### Additional recovery controls

- Known committed r8→9 whose ordinary bridge delta exceeds bounded
  profile returns accepted recovery notice, not rejection. Keep held
  revision until complete r9 recovery; do not infer state from notice.
- Cancel queued edit before dispatch: no revision/event. Cancel during
  committed edit: reconcile known accepted outcome while live; unknown
  fences; do not assume rollback.
- Dispose while pending: stop new callbacks/commands, close owned handle
  once safe; queued old call cannot mutate reopened session.
- Observer misses delta while SDK still ready: fence its cursor; explicit
  snapshot and baseline handshake, not next diff onto old view.

## Explicitly open decisions and evidence

This does not choose public package/namespace names, engine-factory
TypeScript signatures, serialized/ABI discriminators/handle encoding,
native bridge, actual observer queue sizes/scheduling, framework UI,
datastore, service auth, network sync/concurrency transport, undo
grouping algorithm, extension API signatures, deployment or browser/
native version floors. Require implementation and qualification against
the frozen semantic boundary: finite queue bounds, actual binding/
host versions, cancellation/resource tests and receipts.

Retain exact reviewed revision, declared profiles, paired semantic
state/selection traces and stale contrast. Later runtime evidence must
execute matching command/rejection/observer/dispose fixtures on actual
WASM/native builds, resource and interruption controls, and separate
host rendering/input/accessibility and persistence checks where relevant.
Design desk-checks are not browser/native execution, rendered behavior,
supported package or release qualification.
