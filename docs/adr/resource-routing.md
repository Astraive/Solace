# SCALE-002: Stable tenant and document routing

**Status: proposed S0 design decision, not implementation, deployment or
scale qualification.** Review [SCALE-002 #69](https://github.com/Astraive/Solace/issues/69)
after [SCALE-001](scale-profiles.md),
[STORE-001](../architecture/decisions/storage-authority.md) and
[CORE-001](../architecture/contracts/document-semantics.md) are accepted.
Keep [SERVER-001](../architecture/decisions/self-host-service-authority.md),
[WORK-001](../architecture/decisions/workspace-product-scope.md),
[SYNC-001](../architecture/decisions/synchronization-scope.md),
[SEC-001 #70](https://github.com/Astraive/Solace/issues/70) and
[CODEC-001](../architecture/contracts/portable-format.md) authoritative
for their actor, storage, portability and content boundaries.

## Decision: stable logical identities, not placement addresses

Choose explicit hierarchical, typed logical keys and server-authorized
resolution. Retain the selected private single-instance PostgreSQL
authority without mandatory partitioning. The initial private profile has
one trusted instance/logical tenant scope and multiple explicitly
provisioned isolated workspaces only as SERVER-001 admits. One owner per
workspace; no public tenant enrollment, managed tenancy, shared editor,
developer/integration/MCP or multi-node capability follows. Future
multi-tenant rows in the fixtures are isolated design contrasts, not an
approved expanded profile.

| Alternative considered | Outcome |
| --- | --- |
| Lookup by portable document ID, asset digest, account or globally guessed identifier | Reject. A codec document may be re-imported into an isolated scope at the same ID; equal hashes, account IDs or labels do not establish current authority. |
| Route embeds region/shard/database name or current backend address | Reject. Physical replacement would change identity, replay keys and references; client-chosen placement would bypass current authority. |
| Versioned typed scope keys plus private removable placement mapping | Select. Resolve only through configured authority and current admitted tenant/workspace scope, then exact resource identity. This works on one node and permits a separately reviewed future rehome without changing committed logical state. |

The logical authority namespace (A) identifies the configured store/service
lineage, not TCP host, process, database node, physical location, cookie,
runtime instance epoch or live engine session. Maintain A across an
explicitly verified same-authority recovery or rehome only; an independent
installation or copied import has a different namespace even if labels
match. A namespace is never an admission credential; no implicit
federation or authority merge. The trusted service and its operator
configuration select A, never an incoming request, forwarded header,
portable field or unknown sidecar.

| Identity | Required shape and responsibility |
| --- | --- |
| Authority A and tenant T | Stable opaque authority ID and stable tenant ID within that authority. The tenant is an application isolation/administration boundary, not necessarily a person, organization, account, issuer, physical cluster or geography. Private baseline has one explicitly admitted tenant in A; expanded tenant admission is later SEC/SCALE. |
| Workspace W | Stable workspace ID within (A,T), issued by current workspace authority. One tenant may contain multiple independent workspaces; one admitted principal/account may have membership in several. Membership or a role in one does not automatically admit another. The tenant/workspace record pins exact ownership; names and slugs are mutable labels, not route keys. |
| Page P / host document route | Stable host-owned page ID within (A,T,W). In the initial one-document-per-page model this is the host document address. An admitted binding maps it to exactly one portable document lineage and current accepted snapshot pointer. Do not create competing document and page routing namespaces; additional documents per page or changing the binding require a separate reviewed admission/migration. |
| Portable document and block identities | Core owns documentId and stable blockId within that document. They survive validated internal moves/edits and qualified portable re-import without granting workspace access. Match required documentId against the already authorized page binding; no global or tenant-only lookup by documentId, ID-based overwrite, invisible re-ID or cross-scope fallback. A same-workspace ambiguous import/replace requires separate policy (WORK-001); no automatic replacement. |
| Actor and operational identity | Principal identity resolves from current authenticated authority, not a route. The approved actor/client/grant context, session record, authority/policy generation, writer fence, operation ID and input digest are separate concepts. Do not put credential material or routing metadata in portable content. |

Use ordered typed composites with the version/family discriminator and
exact segments; compare identifiers as opaque exact values. Define the
logical shape as `logical-key-v1`. The review encoding is a JSON
array `["logical-key-v1", family, A, T, W, ...]`, with fixed family
arity, types and position; the authentication-only families have their
own shorter shapes listed below. The arrays are deterministic fixture
values, not public route syntax, persistent database encoding or wire
types. Server allocation, concrete ID length/character policy, strict
decoding and encoding/security/DB schema belong to the applicable
implementation contracts. Use a bounded canonical per-type encoding or
composite columns; reject invalid/malformed/ambiguous identifiers and
schema/arity mismatches, including ambiguous concatenation, truncation,
case-folding, Unicode normalization, repeated decoding or delimiter
aliasing. No untyped string prefix, title/slug, digest, hash collision or
untrusted JSON can substitute for equality of all required typed
segments. If a compact lookup hash is used later, verify the complete
typed tuple and scoped parent before returning or modifying anything.

## Key families, ownership and resolution

The shapes below omit the common version/family tag. A=logical authority,
T=tenant, W=workspace, P=page. g=accepted page generation,
wg=workspace-metadata generation, p=authenticated principal ID,
c=approved client ID, op=frozen operation ID, q=reviewed query identity.
All are logical identifiers or scoped checkpoints; no raw token,
password, provider key, socket address or placement value is a routing
key. These are candidate composite-key constraints, not SQL tables.

| Record family and logical key | Ownership/value and constraints |
| --- | --- |
| tenant (A,T); workspace (A,T,W) | Current tenant and workspace admission/ownership. All protected data-plane lookup begins with trusted A and the current admitted T, then W. Filter returned tenant/workspace listings by current explicit policy, not global enumeration. |
| principal (A,p); session (A,p,sessionRecordId); session-context (A,T,p,sessionRecordId,contextId) | Authentication metadata is owned by A; principal identity comes from current approved local credential or future issuer+subject mapping, not unverified email. SEC-001 verifier-only credential lookup under known A/key epoch is an internal pre-authentication operation, never a user-addressable data lookup. Session establishes identity only; tenant-scoped authorization context must be resolved separately from current policy, workspace membership and exact action. One session may not automatically cross tenants or workspaces. Internal lookup keys never contain raw cookie/token. |
| page (A,T,W,P); snapshot (A,T,W,P,g); block-projection (A,T,W,P,g,blockId) | Page binding, required documentId, generation, verified canonical snapshot bytes/digest and reference closure. Immutable checkpoint and projection must be authorized against actual current scope. A block ID has no standalone global route and a historical generation is not historical permission. |
| asset (A,T,W,assetId); asset-reference (A,T,W,P,g,assetId); upload-stage (A,T,W,P,p,c,uploadId) | Workspace-owned immutable bytes, exact length/digest and admitted reference edges in page closure. Require current permission to approved page/action and matching reference, target identity and integrity. Stage only under authorized page and owner context; staging success not save. A bare hash, matching bytes or asset ID in another scope is not existence or a grant. Cross-workspace/tenant dedup disclosure, URL fetch and external media store are not admitted. |
| search-entry (A,T,W,P,g,projectionProfile,entryId); search-cache (A,T,W,p,contextId,policyGeneration,projectionProfile,workspaceProjectionCheckpoint,q); page-cache (A,T,W,P,p,contextId,policyGeneration,projectionProfile,g) | Rebuildable derived state, never permission or acknowledgement. A workspace projection checkpoint identifies the exact per-page source generation/lineage coverage and approved query/profile; not a guessed global revision. Query identity includes all relevant bounded filter/sort/pagination inputs, field/operation and projection version semantics. Check current scope, field visibility, context and authorization before search, counts, snippets, relationships, assets, exports and every continuation. Use cache only with matching source checkpoint and current policy/actor/delegation; no stale allow, inferred freshness or broad cache of private data. If scope, generation, authorization or derived-value safety cannot be established, authoritative current projection or hold. |
| integration (A,T,W,connectionId); integration-grant (A,T,W,connectionId,p,c,grantId) | Later separately admitted external connection/service identity with exact resource/action/field bounds, current grant, credential lifecycle and purpose. No integration authority by connection name, token scope alone, provider claim or generic account. Any broader tenant-owned connection needs separate explicit owner/grant and workspace resolution; no wildcard before review. Secrets in separately approved credential storage, not keys/portable data. |
| operation-result (A,T,W,P,p,c,op); workspace-result (A,T,W,p,c,op) | Durable scoped immutable operation identity and exact input digest, operation kind/version, accepted base/target binding, result/disposition and committed checkpoint in value. Different digest/kind/base/target at the same idempotency identity conflicts, not a new replay key. Different scoped keys do not alias or permit discovering each other's results. Current result-read authorization and matching actor/scope required; old writer fence alone is not authority. Workspace-level idempotency is only for explicitly admitted workspace operation types, including creation as defined below. |
| journal (A,T,W,P,g,eventId); workspace-journal (A,T,W,wg,eventId) | Accepted state and ordering in exact serialization scope. Journal identity binds complete committed checkpoint/effect, not a cross-document counter or provider log. Non-content/metadata/result-only events separately typed, never fabricated content-generation advance. |
| sync-outbox (A,T,W,P,p,c,op); sync-cursor (A,T,W,P,p,c,streamId); presence (A,T,W,P,p,c,presenceId) | Durable pending/accepted input identity and digest distinct from transport, queue lease or connection-local cursor; client local outbox belongs to its separate local authority and frozen shared target. Validate page binding, exact accepted base, current grant/fence and original result at replay. Cursor/presence is ephemeral, scoped to approved accepted generation/actor/context/sequence; no durability, permission, or content evolution inferred from it. Shared presence/collaboration remains held pending COLLAB-001. |
| relationship (A,T,W,P,relationshipId) | Source page and explicit typed target scope stored in value, not arbitrary dereference. Validate both endpoint ownership, allowed relation family, current relevant actions and field visibility. Ordinary cross-tenant/authority edges forbidden even if IDs match or actor has two memberships. Cross-workspace relations held until explicitly scoped policy and data exposure semantics; no provider URL, opaque data or search/cache reverse lookup bypass. |
| placement-map (A,T,W,P); backup-manifest (A,T,W,checkpointId) | Private mutable placement metadata maps exact stable logical scope to one current verified authority and routing/fencing epoch; no client-facing shard ID. Scoped recovery manifest pins content/metadata/asset/results closure, current policy reconciliation proof and authority checkpoint; multiple-document manifest must list its exact page/checkpoint set. Never restore by matching labels alone or promote a historical grant. |

The versioned fixture uses separate family names even where segment lists
are identical. Type scoping and equality must be enforced by trusted
service/storage/adapter code, including database constraints, and by
tenant-then-workspace scoped lookup, not just a naming convention or
client-side check. The actual data partitioning, uniqueness constraints,
wire schema, physical indexes and query plan remain downstream work.

## Resolve authorization before data routing and disclosure

1. Derive A and verified principal/credential or explicitly approved
   workload actor from trusted configuration/current session authority.
   Unknown identity, revoked session, untrusted actor/tenant/placement
   header, caller-supplied provider token as a role or authority outage
   does not route. Locally admitted SDK storage uses its independent
   host-owned scope, no A/T credentials or network request.
2. From trusted current policy establish the exact requested T, W,
   membership and resource/action/field ceiling. User-supplied tenant,
   workspace and route IDs are untrusted selectors, not verified identity.
   Only resolve resource binding within that admitted namespace; require
   its actual owning parent and typed identity. Require exact attached
   document ID when operation carries one; no "try global then filter"
   fallback, wrong-scope lookup, enumeration, error timing/size or derived
   count revealing foreign existence. Omitted/unapproved family, unknown
   required identifier or unsupported cross-scope transaction holds or
   denies according to approved policy.
3. Resolve a **private** current placement record only for this authorized
   logical scope; initial single-node path is the same check even if all
   keys map to one database. Do not accept caller-directed shard/endpoint
   or forward credentials to an arbitrary host. Stale or unknown mapping
   cannot authorize a read, write, retry or receipt. Revalidate current
   authority/epoch, resource/action, grant and any projection/continuation
   when executing after a queue wait and before sending protected data.
4. Use STORE/SERVER's one authority transaction or reviewed ordered guard
   for current policy and scope plus actual content/publication. Revoke
   before the checked boundary denies novel writes and new disclosure;
   preserve previous valid commits and permitted private local drafts.
   A fresh authentication after credential/membership retirement or
   restore cannot resurrect prior access. Scope keys and cache hits are
   not grants; stale routing/security policy is fail-closed.

No account/service required for standalone SDK; host chooses optional
local durable scope (browser origin/profile or native file identity)
with its independent page IDs, generation and writer authority. Do not
normalize local identities to invented server tenant IDs, infer hosted
identity from local scope, or substitute a local save/pending edit for
server acknowledgement. Authorized export/import may make an independent
copy via explicit host intent and codec rules, not a cross-tenant relation,
remote route alias or implicit grant transfer.

## Serialization, event order and idempotency

- One accepted core revision order per active document lineage remains
  CORE-001/003/005's semantic contract. A page's server durable generation,
  local durable generation, workspace metadata generation, logical
  operation ID, credential/policy generation and writer/placement epoch
  are distinct. Do not compare numbers from separate authorities/lineages
  or use a portable ID as a globally unique live session. Core NoChange
  does not advance the core revision; a qualified durable same-generation
  result may record that operation without inventing a content event.
- For initial server baseline, serialize novel content and applicable page
  metadata/asset mutations by the exact page route under one verified
  current writer fence, committed expected generation, current scope/
  policy and complete approved snapshot/opaque/asset closure. Receipt
  result publication is in the same STORE-001 durability transaction.
  A validated state transition advances the accepted scoped generation
  once; preserve immutable earlier checkpoints. A fence or policy change
  alone need not advance content generation. Ordering/fence checks and
  retention must be enforced in actual storage, not by app-local process
  memory, queue order or physical placement. No reset/wrap or opaque
  token arithmetic inferred; exhaustion/incompatible state holds pending
  reviewed recovery.
- Check an exact prior committed result in the currently authorized actor/
  resource result-read scope **before** applying novel-write generation/
  fence conditions. A same operation ID and digest with matching scoped
  input returns its original durable receipt and no new mutation, even
  if generation/fence subsequently advanced and current result read is
  still allowed. Reuse of the same key with changed input conflicts;
  unknown/missing authority is **unknown**, not authoritative no-commit.
  Only a trusted current no-commit result and unchanged base/grant/frozen
  input permit revalidated retry; no cross-scope, alternate-owner or
  automatic stale-epoch routing.
- Journal/state-bearing change sequence belongs to the exact (A,T,W,P)
  scope and accepted authority lineage; no global total order across
  pages/workspaces/tenants, even when co-located. A committed event and
  durable result/outbox record must identify the same verified scoped
  checkpoint where applicable. Signals can be reordered, lost or
  duplicated; compare authoritative contiguous successor/checkpoint and
  event identity, not arrivals, timestamps or global sequence. Duplicate
  delivery is not another mutation; a gap or unsupported checkpoint
  holds/resnapshots from verified scope. Acknowledged read-your-writes
  requires that exact committed checkpoint or provable newer accepted
  successor and validated closure under current policy, never stale
  cache/replica. Actual journal/queue retention, encoding, event sequence
  and delivery protocol remain later SCALE/SYNC/CORE decisions.
- The independent workspace-metadata scope (A,T,W) owns its approved
  workspace metadata order, separate from the identity-policy sequence; initial authorized page
  creation atomically publishes the new page's empty validated initial
  checkpoint/asset closure, workspace metadata and scoped result in the
  selected single authority. Existing page content generations do not
  change merely because that metadata order advances. Page rename or
  permitted page metadata changes follow SERVER-001's exact page
  grant/base boundary; if a supported operation also updates workspace
  metadata, its explicit same-authority transaction must cover both
  checked scopes and update only affected sequences. No public generalized
  workspace transaction API or arbitrary multiple-page edit follows.
- Cross-document moves/references or operations touching multiple page
  states are not core single-document transactions. Even same-database
  colocation is not approval for multi-document atomic edits. Hold until
  an explicit bounded workspace operation contract specifies every
  participating resource, current permissions/writer/base, referential
  integrity, semantic/opaque/asset closure, consistent lock/validation
  order, all-or-nothing publish/result and independent failure proof in
  one verified transactional authority. Cross-tenant/authority mutations
  remain forbidden in ordinary routes. No distributed transaction,
  two-phase commit, multi-database atomicity or active-active write
  assumption; separately reviewed future coordinated operations must
  expose actual boundaries, compensation/recovery and outcomes rather
  than pretend atomic success.

## Physical ownership changes are conditional recovery, not a key change

SCALE-001 selects no physical partitions, replicas, regions or new
infrastructure. A later approved routing/migration experiment must report
actual placement metadata and decisions separately. For one logical
scope, retain exactly one verified durable write/serialization owner.
Prepare an isolated destination, freeze/fence old writer and all novel
publication under reviewed authority order, prove destination exact
scope, current accepted content generation, complete asset/opaque/
operation-result/journal closure and independently verified current
principal/credential/membership/grant policy. Compare every acknowledged scoped operation ID and durable result,
including holes: a matching highest generation or content digest is not
proof of a complete ledger. Verify source and target
lineage/integrity, current writer and placement epoch, retained results,
new session/authority epoch when needed and security-specific recovery.
Only then explicitly promote the destination authority. Preserve A/T/W/P
and opaque logical IDs/checkpoints and frozen result keys; physical slot,
owner address, mapping epoch and credentials may change. No concurrent
writers, automatic dual write, old-replica receipt miss, stale session
or automatic local fallback. If reliable current policy/revocation
history is missing, hold readiness and fresh logins even if bytes and
generations match. Reconcile stale routing server-side under current
authority; never accept a stale owner for novel mutation or data
disclosure. On uncertain cutover keep affected writes held and result
unknown; retain verified evidence and pending intent, no rollback over
new acknowledged data or implicit reimport into another namespace.
Only authorized current read/result lookup may recover original receipt.

## Review fixture and future Rust test

Original synthetic fixture [scoped-resource-routing.json](../../tests/fixtures/workspace/scoped-resource-routing.json),
`scoped-resource-routing@1`, 80433 UTF-8 bytes, SHA-256
`18bb25b105be0066723117ddc99c1ea3faf7553c7c1d86bb6f667bdbb6d91f68`.
It pins exact WORK/SERVER/STORE/SYNC/SCALE source fixture lengths and
digests, 26 logical key-family schemas, 35 typed equality contrasts,
28 authorization cases, 15 independent ordering cases, and a conditional
placement trace. All execution statuses are **Not run**, observations
null. The equal host page/portable document IDs and numeric generations
in tenant A/B and a second workspace intentionally collide; source
snapshots differ and directly reference immutable existing WORK
checkpoints. The asset has identical synthetic byte digest across
scopes; ownership/reference remain distinct. These illustrative metadata
references are separately authored routing facts, not asset bytes embedded
in the pinned WORK snapshots or a claim of verified closure. Synthetic relations/
integrations/caches are design-only optional families, not enablement.

| Case group | Expected design checkpoint |
| --- | --- |
| Key comparisons for page/snapshot/block/asset and tenant/workspace | Distinct full typed routes across A/T/W even with equal P/portable ID/digest/generation; a second admitted workspace is separate. Stable tuple across valid placement movement, not across authority clone. |
| Session-context, query/cache, integration, journal, presence and operation comparisons | Scope and actor/client/policy/projection identity exact; no result cache or session-tenant switch by matching label. Retry key stable within identical scope; digest mismatch conflicts as a value guard. |
| Positive A/B/C authorized lookups vs wrong scope/binding/portable-only IDs | Exact authorized page binding and expected snapshot digest only; no tenant existence, content, asset, count, receipt or fallback. |
| Same-scope relationship contrast vs cross-tenant/cross-authority/cross-workspace | Validate both exact endpoints and approved relation family; ordinary cross-tenant/authority denied even if actor admitted both; cross-workspace held. |
| Assets/cache/integration/receipt/revocation | Exact current ownership and reference, projection checkpoint and policy, current actor/client grant; stale/foreign/unadmitted state denies or holds. Current authorized matching receipt only, authority outage unknown. |
| Commit/retry/no-op/revoke and independent ordering | One scoped generation transition; duplicate returns prior receipt before novel checks, never another mutation. Wrong/stale request rejects, no-op same generation, revocation wins before novel commit. Commit-wins result stays internal when revoked; missing authority not negative. |
| Workspace creation, multi-page and stream-gap/read-your-writes | Atomic approved creation only, independent metadata and existing page order; cross-doc held/cross-tenant denied; exact generation gap requires resnapshot/hold; stale projection cannot satisfy acknowledged read. |
| Physical placement trace | Key, accepted checkpoint and result identity unchanged on verified move, old writer fenced, new owner current policy/authority only; missing acknowledged receipt or reliable current policy prevents readiness and fresh access. |

Independent desk review should reconstruct tuples by family schema,
recompute all source digests, trace current scope/action before any
lookup/disclosure and verify generation/idempotency/fence invariants.
Record exact reviewed source and fixture, environment, observations
and owner disposition. A static fixture/oracle review is not a
production storage, authorization, routing, migration, concurrency,
Rust/Cargo, scale or deployment test. The issue's proposed
`crates/solace-storage/tests/scoped_key_contract.rs` is the future
implementation test destination once FND and the actual storage crate/
key API exist and the gate admits implementation. Do not create a
premature crate, select a physical key format, or claim runtime test
execution in S0. Future actual fixtures must assert tenant isolation,
canonical key encoding/constraints, current-authority admission,
transactions/race/replay and recovery against the named revision,
configuration and targets before expanded profiles are supported.
