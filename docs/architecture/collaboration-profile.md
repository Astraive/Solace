# COLLAB-001: Required production collaboration profile

**Status: S0 design for independent review, not a selected collaboration
engine, supported target, deployed service or release.** Review
[COLLAB-001 #71](https://github.com/Astraive/Solace/issues/71) with the
[authority decision](decisions/collaboration-authority.md). Preserve
[core document semantics](contracts/document-semantics.md),
[selection and affinity](contracts/selection-offsets.md),
[history](contracts/history-contract.md), [codec](contracts/portable-format.md),
[SDK](sdk-and-adapters.md),
[STORE](decisions/storage-authority.md), [SYNC](decisions/synchronization-scope.md),
[SERVER](decisions/self-host-service-authority.md),
[SEC](decisions/domain-identity-authorization.md),
and [SCALE-002](../adr/resource-routing.md) as their own authorities.
All product observations are **Not run**.

## Separate admission and support claims

| Profile | Required behaviour and boundary | Qualification |
| --- | --- | --- |
| Standalone local/no-network SDK | Injected Rust binding, canonical working state/history, optional host persistence, explicit permitted portable import/export. No collaboration provider, account, transport, workspace or required network. | Local native/browser parity, installed SDK consumer, local storage only where independently qualified. |
| Initial private self-host/revisioned single-writer reconnect | One owning editor principal per admitted workspace under SERVER-001; one current writer grant per page, exact expected accepted generation, optional local durable outbox and authorized idempotent durable server result. | Existing STORE/SYNC/SERVER/INF qualification. No simultaneous writer, invitation, presence, desktop/native sync or generalized shared workspace claim. |
| Production multi-user collaboration (required later product profile) | Separately configured and qualified shared/developer authorization profile; multiple eligible authenticated co-editors in the **same** page submitting concurrent rich document operations, scoped stable anchors, actor-intent undo, comments, awareness, invited sharing and reconnect. One authoritative accepted page order; independently qualified deterministic content reconciliation or explicit permitted recoverable conflict. | Actual selected compatible provider integrated with real authorized durable service and actual independent packaged clients on each supported target. SYNC-010 comparator and mandatory later COLLAB-002–014, SQA-S9. No optional comparator Hold, pure convergence demo or local-only receipt can satisfy this profile. |

The standalone and initial self-host releases do not require the future
provider or shared profile. The shared/developer profile is explicitly
admitted/configured per deployment; that isolation is not permission to
defer the **required production collaboration feature** indefinitely or
qualify production with a narrowed one-writer configuration. Do not
silently relax SYNC-001's generation/fence mode. Version negotiation and
scope, not an HTTP/request flag, distinguish the later collaboration
mode. No mandatory service import in core, codec, SDK or renderer.

## Accepted semantic projection and conflict classes

The replicated engine may deterministically reconcile content candidates;
canonical core semantics still own editing and validation, including one
acyclic ordered tree, unique stable logical IDs, exact Unicode17 default
extended-grapheme boundaries, canonical marks and validated selection;
codec owns portable bytes and unmodified opaque association where
required. Provider-relative container/index/peer IDs are adapter mapping
only. A canonical candidate must satisfy current auth, scope, effective
semantic preconditions and complete codec/asset closure, not simply
replicate bytes.

For the same *eligible admitted* update set and reviewed policy, differing
delivery order and duplicate arrival must not change canonical meaning,
valid anchors, affected/unaffected IDs and properties. Distinguish
received, staged, dependency-pending, authorized, committed and rejected
sets; provider import/convergence alone is not acceptance. Distinguish
legal independently applicable effects from competing incompatible
intents. Deterministically integrate the former; explicitly hold/reject
an unpreservable conflict and retain permitted original pending intent.
Do not acknowledge held proposals as accepted or apply an unreviewed
winner; existing accepted state remains valid. The chosen provider's
same-boundary ordering/overlap and mapping policy must be reviewed and
pinned before support, not inferred from wall-clock last-writer wins.

| Required operation | Positive contract / applicable legal cases | Conflicts and negative outcomes |
| --- | --- | --- |
| Concurrent insert/delete/replace | Different supported text ranges or blocks; preserve all still-applicable authored effects, exact scalar values, stable IDs, canonical UTF-8/grapheme endpoints and mapped marks. Independently test same-gap insertion under one reviewed deterministic ordering policy using stable operation attribution, not arrival timestamp. | Unsupported offset/schema, incomplete causality, ambiguous overlapping replace/delete or incompatible segmentation with no reviewed valid transform: reject or explicit recoverable conflict without publishing partial state. No blind stale offset replay. |
| Concurrent rich marks | Independent text and formatting or distinct known marks on same valid range; equal mark applications idempotent; canonical coalesced run result. Define versioned boundary/affinity, text-induced mark expansion and concurrent add/remove semantics. | Invalid range or unknown mark refused; incompatible same-mark conflict/cluster boundary needs approved mapping or hold, never lose marks by flattening or guess new style. |
| Nested insert / reorder / move | Fresh block identity for insert; one legal parent and ordered children. Independent legal structural changes and edits preserve moved IDs and descendant closure. Deterministically resolve sibling tie only under reviewed policy. | Duplicate/reused ID, cycle, missing parent, conflicting move of same node without preserving review: refuse/hold before acceptance, no cloned/duplicated subtree, timestamp-winner shortcut or partial tree. |
| Delete vs move/edit descendant | Reviewed delete/tombstone policy; independent unaffected blocks/anchors remain identity-preserving. Explicit affected retained intent when no longer applicable. | Old move/edit cannot resurrect deleted identity, guess parent or drop unknown opaque association. Hold/reject affected stale transform, keep recoverable permitted draft. |
| Split / join / properties or type | Actual legal one-document operation with policy-pinned identity-specific remap of text/runs/anchors/order, exact schema, required associations; concurrent independent operations retained. | Conflicting split/join/move/delete, unknown type/property or opaque association cannot silently remap IDs or cross page; hold unpreservable effect and keep prior accepted state. The selected engine must prove positive and negative split/join; not omitted feature. |
| Anchors / selection | Relative provider positions are proposals; map against exact accepted authorized core lineage to stable existing block, UTF-8 position and CORE-002 affinity/direction, including reviewed cluster-boundary remap. Moves preserve stable IDs. | Unknown/revoked/scope mismatch, deleted/unresolvable anchor, incompatible history or malformed UTF: explicit unresolved/denied, no arbitrary sibling or unrelated page lookup. Never broadcast private pending text/cursor. |
| Local-intent undo/redo | Keep CORE-004 standalone history unchanged. Shared mode requires actor-specific versioned intent groups and compensated new validated operation at current state, preserving other actors' accepted effects; redo similarly new checked intent. | A remote effect does not become local undo history; do not rewind authority generation or use generic provider inverse as permission. Gone target, denied operation or unsafe transformed inverse: explicit unavailable/retained permitted intent, no silent partial inverse. |
| Shared comments and anchors | Durable scoped page/thread/comment identity, authorized thread/reply/edit/resolve/reopen/reaction/mentions when approved. Map existing anchors across reviewed concurrent edits; overlapping comments retain separate identities. | Deleted anchor becomes explicit allowed orphan, not arbitrary neighboring range. Invalid anchor, unauthorized actor/mention/read, mixed protected data refused; commenter has no implicit document-write/schema/export grant. |
| Presence, cursor, follow | Ephemeral bounded scoped authorized awareness with per-context identity, accepted document/generation and valid affinity, sequence/expiry; permitted participant metadata only, explicit follow/jump. | Dispose, expiry, revocation or stale/invalid presence clears/denies new state and bounds old queued state. No durable mutation/receipt, tracking of private draft position, actor enumeration or implicit authority. |
| Invited sharing and role revoke | Separately authorized recipient/resource/grantor/ceiling/current policy admission under SEC; distinct restricted authenticated share and actor identities, per-effect/read/result/stream grant. | Link/peer/session ID not grant; expired/replayed/wrong recipient or revoked scope denies. Public/bearer link disabled pending separate qualification. Commit/revoke races obey authority order; no protected disclosure after revoke or automatic shared-to-local export. |
| Reconnect / lost reply / old or incompatible peer | Frozen scoped actor/client/operation identity+digest and causal checkpoint. Current authorized same result returns original committed receipt before novel checks; compatible retained causal peers replay bounded admitted transitions, validated resnapshot if expired. | Missing dependency/unknown schema/protocol, invalid current scope/grant, changed digest, wrong lineage or exhausted retained frontier: no blind retry/downgrade, no new acceptance/ack, hold permitted quarantined pending intent; authority unavailable => outcome unknown. |

Split/join identity mapping, specific overlap/mark tie rules and exact
provider transformation encodings require subsequent reviewed actual
operation-specific contracts and candidate proof. Required legal cases
cannot be replaced by a policy which rejects all concurrent editing.
Incompatible/unpreservable cases are explicit conflicts, not a promise
that arbitrary operation combinations merge. Opaque optional values can
coexist with known edits only when exact association and bytes are
preserved under CODEC; unknown mandatory profile is not editable.

## Complete authorized editable projection

Before subscribing or applying a provider update, establish **complete
authorized editable projection** for the admitted shared document. A
preexisting provider room, checkpoint, merged log, delta, causal metadata,
relative cursor, participant list, comment or media reference can reveal
protected field/block/actor content or history. Current SEC default-deny,
explicit deny/restriction precedence and action/resource/field policy apply
to every actual effect, dependent ID/count, read and outgoing frame.

If complete editable projection and preservation cannot be proven, deny
or use only an explicitly qualified redacted **read-only** projection.
Partial collaborative editing requires a separate SEC-003/core/codec/host
contract; a filtered provider state is not portable canonical export or
permission to replace hidden canonical data. Keep comments/roles/sharing
and credential state outside replicated content. Presence is ephemeral
and is not a durable content or policy transition. Historical views and
restores require current permission and separately approved retention;
provider compaction is not a history/export authorization mechanism.

## Concrete desk controls (planned, not product execution)

Use versioned synthetic fixture identities later; retain exact canonical
expected outputs and admitted set rather than just provider equality.
These examples illustrate required controls without inventing wire types.

| Trace | Required checkpoint |
| --- | --- |
| A and B concurrently edit different blocks `cat`, `dog` in one shared page, appending `!`, `?` at byte 3 of their block | Exact `cat!`, `dog?`, same block IDs, both accepted scoped operation identities; A/B and B/A deliveries, duplicate/lost reply produce no third effect. |
| A replaces bytes `[0,2)` of `abcdef` with `AB`, B applies bold bytes `[4,6)` | Exact `ABcdef`, bold `[4,6)`, unchanged ID; independent legal formatting preserved on each eligible schedule. Include same known mark idempotence and distinct marks, overlapping incompatible mark negative. |
| Two groups G1/P1 and G2/P2; A moves P1 after P2, B edits P2 independently | One parent each, P1 identity intact, P2 edit retained, no cloned subtree. Countercontrol G1→G2 and G2→G1 cannot produce a cycle, invalid transformation not accepted. |
| A deletes G1/P1 while B moves/edits P1 from retained causal source | No stale resurrection, reidentity or hidden opaque loss. Preserve only permitted original pending intent if incompatible. |
| CORE-002 literal combining-accent, emoji-ZWJ and mixed-direction fixture; concurrent valid edits and a deliberately interior grapheme endpoint | Map exact approved canonical positions with pinned Unicode profile; reject invalid endpoint, deleted anchor unresolved; no renderer/OS/provider segmentation authority. |
| A and B independently modify shared page, A requests undo, then redo | Preserve other actor's accepted state, current scoped authorization and new accepted order; revoke or deleted target hold unsafe inverse. |
| Same scope prior operation O,D commits, reply lost; actor retries and receives result, then revoke before delayed delivery | Exact separately authorized safe result lookup even after submitted writer fence superseded, prior to novel-write/full editable projection checks; no new mutation. Revoke stops subsequent disclosure; compare internal commit-first and revoke-first states. Unknown authority not negative receipt. |
| Older schema/expired peer and causal predecessor missing | Bounded pending, no fake durable ack, verified compatible authorized resnapshot or retained permitted local draft; unsupported mandatory profile refuses. |
| Comment-only actor sends comment and then document update; two participants subscribe, one revoked | Comment result under allowed scope; document write denied. No new protected comment/presence/meta disclosure or private pending cursor after revoke. |

The [authority decision](decisions/collaboration-authority.md) defines
prototype and independent actual product proof, including false-release
negative controls. These are desk-level design cases, not registered
runtime fixtures, test results or a release decision.

## Target evidence: independent exact actual target rows

| Scope | Required real evidence for a later support claim | Held boundary |
| --- | --- | --- |
| Local-only SDK/browser and applicable native binding | Independently built/installed consumer, actual core parity, codec/import/export, standalone local history with no provider/network; qualified local persistence separately | No shared service or collaboration inference. |
| Browser live collaboration | Exact packed SDK/WASM/provider and actual browser/OS/build; distinct independently initialized hosts/current actors in same authorized page and real service. Verify all mandatory semantic operations, IME/selection/focus, compact rendering, accessibility, draft vs local/server ack, reconnect. | Headless/synthetic parity or a single tab cannot stand in. Exact browser/OS/device version and artifacts not yet admitted. |
| Packaged Tauri desktop | Each claimed actual OS/WebView package target per DESK, matching artifacts and host lifecycle; qualified native SQLite/explicit privileges if claiming durable offline; actual separate host/client, suspend/resume/restart, authorization and reconnect. | Browser or unbundled source pass not desktop; no generic all-OS claim. |
| Native clients on real devices | Each claimed physical iOS/iPadOS arm64 and Android arm64 release target per MOBILE/NAT, native binding/surface/IME/selection/accessibility and app background/resume, actual coeditor service sessions with current auth and reconnect. Qualify host local durable store separately if claimed. | Simulator/emulator supplemental, ABI-only or browser receipt cannot qualify physical native collaboration. |
| Real scoped service and store | Exact qualified provider/transport/service/DB artifacts, configuration/profile/route/roles, true concurrent eligible writers, durable authority result/fanout/fault/recovery; independent actual clients. | Private one-writer initial service, in-memory/mock service, synthetic provider convergence or multi-process deployment alone not production collaboration. No implied HA/scale/provider support. |

Each independently admitted support row pins exact source, build/lock,
artifact digests, target versions, protocol/core/codec/provider profiles,
configuration, synthetic fixture/schedule, current authority and observed
checkpoint/results. No runtime performed; required absent target or
unsupported claim remains Hold until actual verified receipt. A narrowed
initial local/private release is independent; missing required later
production profile cannot be disguised as optional exclusion. Do not
infer TONY integration, managed cloud, active-active, regions or other
external consumer matching unsupported mode.
