# SERVER-001: Self-host service authority, identity and endpoint scope

**Status: proposed S0 decision, not a deployed service, security
implementation or release.** Review in
[SERVER-001](https://github.com/Astraive/Solace/issues/66) after
[WORK-001](workspace-product-scope.md) and
[STORE-001](storage-authority.md) are accepted. Align
[SYNC-001](synchronization-scope.md),
[portable document compatibility](../contracts/portable-format.md) and
the [headless SDK](../adr/sdk-engine-boundary.md). This fixes minimum
server authority and route-class obligations; exact HTTP schemas,
authentication component, credential protection, CSRF implementation,
deployment and independent security evidence remain later work.

## Candidate and excluded scope

Select an initial **private single-instance** Axum/Tokio workspace
service candidate with STORE-001's PostgreSQL 18.7 transaction authority
and independently qualified deployment/configuration. The existing
local-only workspace and external SDK still create/open/edit/export
without a service or account. A configured self-host is a distinct
host choice: the application, not the composer/SDK/core, obtains
server actor/session authority and chooses when to retrieve or commit
document content.

Minimum admission: one trusted local instance operator provisions a
finite set of private local interactive identities and explicitly
provisioned private workspaces. Each workspace has exactly one owning
editor principal in this initial scope; two isolated owners/workspaces
are possible on the same trusted instance. No shared editing between
principals inside a workspace, public enrollment, invite/share links,
unauthenticated data access or managed tenant administration.
Multiple sessions of one owner do not provide multiple writer authority:
the server maintains one current writer grant per authorized page
scope. Direct content commits and optional initial revisioned single-
editor reconnect obey that same authority. No parallel path bypasses
the grant. SYNC-001 network mode is an optional qualification
candidate, not a production multi-writer or reconnect claim.

No hosted accounts, SSO, account recovery, remote operator impersonation,
public sharing, cross-instance federation, mobile/desktop sync,
simultaneous collaboration, online provider authority, managed data
planes, horizontal scale/HA or public deployment is admitted by
this decision. [SEC-001](https://github.com/Astraive/Solace/issues/70),
[INF-001](https://github.com/Astraive/Solace/issues/67),
[SCALE-001](https://github.com/Astraive/Solace/issues/68) and
[COLLAB-001](https://github.com/Astraive/Solace/issues/71) own later
qualification/decisions. The later required production collaboration
profile remains a distinct acceptance gate; this candidate is not its
completion. Do not conflate private self-host with
managed tenant isolation or a production collaborative profile.

The service controls application data access, not privacy from its
trusted infrastructure operator who can administer the OS, database
and protected backups. That trust boundary is explicit; app operator
control does not automatically confer an interactive document-reader
role, and infrastructure trust is not a user-facing sharing feature.

## Bootstrap, identities and readiness

Use a one-time trusted **local operator control** procedure (local
installation/administrative entrypoint, not an unauthenticated HTTP
setup page). Establish instance identity and operator administration
only after the actual database/schema authority is ready, in an
explicit durable bootstrap transaction. No shipped default password,
"first visitor is admin", automatic public registration or database
recreation on startup failure. On successful bootstrap close this
initialization path; repeat bootstrap is refused. A failed/incomplete
bootstrap leaves data access not ready, without partial privileged
identity. Subsequent provisioning is a distinct authenticated/trusted
local operator action.

Select operator-provisioned local interactive account authentication
through a reviewed maintained authentication component (initial
local username/credential login candidate, not an implemented
password scheme). Establish credentials out of band through approved
local provisioning, never log/echo secrets or place credentials,
tokens or server grants into portable documents. Do not build
password hashing, token signing, cryptography or a custom identity
provider here. SEC-001 must select/qualify the precise maintained
credential/session component and storage/rotation controls before
a usable release. There is no self-registration or account recovery
workflow in the initial route scope.

Only the local operator can provision/disable private interactive
identities, revoke their sessions, and provision an initially empty
workspace with its explicit owner membership. The operator does not
get an implicit content-read authority in application routes, cannot
impersonate a user or silently assign another person's stored
workspace to a new identity. Ownership transfer, invitation, account
recovery/reset and re-admission of revoked stored scope require a
separate reviewed authority/migration decision; absent an admitted
owner a workspace remains protected, not automatically opened or
discarded. The owner can create/list/open/rename and edit pages within
their provisioned workspace under the specified route permissions;
no implicit grant from local-only storage ownership or portable ID.

Liveness is a narrow non-content signal. Readiness requires actual
configured PostgreSQL authority, schema/version and migration policy,
qualified durability settings
(`fsync=on`, `synchronous_commit=on`, `full_page_writes=on`),
operator/bootstrap and credential/session component readiness, required
protected configuration and verified instance context. No content or
sign-in route is ready merely because a process responds. Fail closed
on unknown/incompatible schema, unavailable authorization authority,
database unavailability or incomplete initialization/restore, including
any unresolved current-authorization reconciliation after restore. No
unauthenticated best-effort/memory fallback for service operations.
Health/status output is sanitized and scoped for operator monitoring;
do not disclose credentials, database internals, workspace IDs, account
lists or stored content. Infrastructure placement, reverse proxy/TLS
termination, migration and backup qualification are INF/STORE/SEC work.

### Session lifecycle

Use one same-origin private browser service surface for this initial
remote-session qualification candidate; actual network exposure/TLS
configuration needs INF/SEC review. A vetted authentication/session
component issues a fresh non-predictable opaque credential on successful
authentication, not a host-selected actor/role token. Store the
server-authoritative session record with instance identity, authenticated
principal, current authorization epoch, issuance/last activity and
expiry/revocation state; protect session credentials under the reviewed
credential policy. Send browser session credential through an appropriately
scoped Secure, HttpOnly, SameSite-protected cookie on qualified HTTPS,
not a URL, portable JSON or script storage. Use reviewed anti-CSRF
protection and exact trusted origin for state-changing requests,
including session setup/logout; SameSite is defense in depth, not the
whole protocol. No cross-origin wildcard, client-selected actor/tenant
or unsafely trusted forwarded origin.

The initial proposed operational timeout policy is finite
**30 minutes idle and 12 hours absolute** with server-clock enforcement
and explicit reauthentication after expiry; validate actual policies
and revise through SEC-001 if required. Session issuance/rotation/
revocation succeeds only after its own committed authority state,
distinct from document acknowledgement. A session is identity evidence
used to look up **current** grants, not a frozen role or durable
permission. A credential or opaque handle cannot bypass per-resource
authorization.

| Change | Immediate expected effect |
| --- | --- |
| Session logout, explicit revocation, idle/absolute expiry | Invalidate matching server session; no later data access using old credential. Logout acts on own session, not an arbitrary supplied victim session ID. |
| Principal disabled or local operator revokes principal sessions; reviewed credential replacement/rotation when separately supported | Invalidate affected principal authorization epoch and formerly live sessions/grants. Old credential or queued request cannot regain access. Account recovery/rotation UX is not implemented here. |
| Workspace owner membership revoked/changed | Durably record current scope change. Conservatively invalidate affected principal's existing interactive sessions and workspace grants/captures; fresh authentication and current membership needed. Revocation does not transfer data to an administrator or another actor. |
| Writer grant superseded | Only old writer context invalidated; current independently authorized read/result lookup still governed by its own route, not by that old fence. |
| Restore/instance replacement or credential authority reset | Reconcile independently verified current credential/principal/membership policy; hold if unreliable. New authority epoch invalidates all prior sessions and writer/transfer contexts before readiness. No historical credential or grant resurrected even through fresh login. |

Do not promise to recall previously legitimately delivered local bytes.
Recheck active identity, membership, and grant at **each** access path,
not only sign-in or connection start. Stop new scoped read/stream,
sync and mutation release when authorization no longer holds. For
concurrent revocation use an authority transaction/guard that orders
access versus revocation: a committed revocation prevents a later
novel mutation or newly authorized chunk. Previously committed
authorized work or already released data cannot be retroactively
erased/undelivered. On uncertainty fail closed for future access and
preserve independently permitted local drafts.

Primary security references for these requirements:
[OWASP authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html),
[OWASP session management](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html),
[OWASP CSRF prevention](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html),
and [PostgreSQL 18 transaction isolation](https://www.postgresql.org/docs/18/transaction-iso.html).
These establish design considerations, not a Solace implementation or
security certification.

## Protected operation authority

Server derives the actor/instance and current session from its
validated credential context, never client-submitted role, UI badge,
portable document ID, sync peer ID, local writer lock or request path
alone. Treat requested workspace/page/asset/operation identifiers as
untrusted references. Resolve only within authenticated current
membership scope; page parent, asset reference and receipt scope must
match that precise workspace. A coincidentally equal portable ID or
asset digest does not grant access across workspaces. Membership
listing filters **each** returned resource to current grants; no
global namespace or digest-existence query. Deny by default; omitted
resource-route policy is a hold, not a route with weak authorization.

The server authority owns one current writer fence for an authorized
page scope, actor/client context, exact expected durable generation
and scoped operation identity/digest. Explicit grant replacement
retires the old fence without changing committed document generation.
Require a current grant and generation on novel page metadata/content
mutations, attachment staging and sync writes; initial authorized page
creation atomically establishes its own new page state, not
replacement of an existing matching portable ID. Any destructive
page/workspace deletion, owner transfer, uncontrolled asset garbage
collection, public sharing or arbitrary historical retrieval remains
held until reviewed policies.

Keep the server's dependency direction in FND-001: it uses the
approved storage and optional sync authority paths to obtain core/codec
validation, not a separate engine semantics or reverse dependency.
Before publishing, validate complete approved source/target effect,
schema/profile/Unicode, required/opaque feature preservation and full
snapshot/asset closure. No user text or unknown sidecar grants
resource authority, executes a plug-in or triggers server fetch.

For each novel scoped write, serialize current actor/session epoch,
workspace membership, grant and expected generation checks with
authority state publication inside the selected transaction (review
actual locking/version checks, isolation and failure controls in
implementation). Revocation and mutation must have a coherent authority
order, not a time-of-check/time-of-use bypass. Publish validated
content, referenced assets, pointer and durable operation-result
record together per STORE-001. Reply durable only after successful
qualified commit. A stage upload or a socket send is not content save;
a failed, uncertain or incomplete closure must not be reported as
accepted content. Reads capture already committed scoped data, not
a new write acknowledgement.

Follow SYNC-001 duplicate ordering: after current scoped actor/read-
result authorization, check matching prior operation identity and
digest **before** the novel-write generation/fence check. An identical
previous committed result may be returned to its currently authorized
actor without reapplying and without the old grant authorizing a
new write. Changed digest/object/actor/scope is not a duplicate. Novel
writes require the current grant, expected generation and exact input
validation. Receipt lookup by same current actor and exact scope/
operation/digest is a read of authoritative result, never global
operation lookup. Authority unavailability is unknown; only an
authorized authoritative no-commit lookup plus unchanged original
base/grant can justify a separately revalidated retry. No automatic
retry across revocation, mismatched base or lost permission.

## Route class and permission matrix

The following method/path descriptions are proposed **route classes**,
not an API/wire specification. Actual readiness, authorization,
credential and request validation apply consistently, including
direct or asynchronous internal service entrypoints. All protected
state-changing browser operations require current authenticated session,
same-origin/CSRF defense and relevant scope/authority. Operator-local
actions have a separate trusted control plane; an interactive session
cannot call them as administrative shortcuts.

Define common dispositions:

- **Session refusal:** unauthenticated/expired/revoked credential,
  generic authentication refusal (candidate 401), no data.
- **Scope refusal:** inaccessible/missing/cross-workspace resource uses
  indistinguishable outward "not available" semantics (candidate 404),
  no content, metadata, ID enumeration, receipt or asset existence.
  A known authorized scope's unavailable action may be refused
  explicitly (candidate 403) without disclosing other scopes.
- **Authorized conflict/validation refusal:** only after current scope
  checks, bounded safe stale-generation/fence/identity/codec failure
  (candidate 409/typed validation); no partial mutation or raw private
  diagnostics. Do not reveal resource existence or stored receipts
  in an unauthorized conflict response.
- **Not ready/unknown:** bounded unavailable status, no claim of
  authoritative no-commit or durable result.
- **Local admin refusal:** operator-control-only route unavailable to
  interactive HTTP session; no backup/identity data disclosure.

| Class / conceptual route | Required authority and scope | Durability/acknowledgement boundary | Denial and explicit exclusion |
| --- | --- | --- | --- |
| Bootstrap — local operator only | Trusted local control, uninitialized instance, ready DB | Atomic initialization; close first-use path on commit | Local admin refusal/repeated init; no remote first-user setup/default credentials |
| Identity and membership administration — local operator only | Explicit local operator and target principal/empty workspace membership provision or revoke | Commit identity/grant/epoch changes before acknowledgement | No web operator shortcut, implicit content-reader, self-signup, transfer or recovery |
| Health/control — GET liveness/readiness | Configured sanitized health/readiness boundary; no workspace payload | Readiness observation only; no content write | Not ready closes data path; no infrastructure or actor secrets |
| Session open — POST session | Trusted origin and admitted active private principal, vetted credential/session controls | Record legitimate active session before success | Generic invalid credential/inactive/unavailable; no public enrolment/hosted account/SSO |
| Session current — GET own session | Current active actor/session and instance epoch | Bounded own session metadata only, no document ack | Session refusal; no all-user directory or authority from cookie claim |
| Session close — POST own close | Current own session and protected mutation origin | Durable revocation/invalidation before success | No foreign-session target or implicit save |
| Workspace list/read — GET workspaces/{id} | Current actor; membership on every returned/requested workspace | Committed authorized metadata only | Scope refusal/filtered list; no global directory/shared links |
| Page list/read — GET workspace pages/{page} | Current actor, workspace owner membership, exact page parent association | Committed scoped metadata only | Scope refusal including mismatched parent; no cross-workspace search |
| Page create — POST workspace pages | Current owner membership, explicit create/import and scoped operation identity | Atomic new server page ID, validated initial snapshot/assets/pointer/result at barrier | Scope/validation refusal; no overwrite by portable ID or implicit transfer |
| Page metadata write — PATCH scoped page | Current owner, exact page, current writer fence/base and allowed metadata operation | One committed page authority transaction | Scope/stale refusal; no membership edit/deletion through metadata |
| Content read/export — GET scoped snapshot or approved export | Current owner, exact page and allowed committed snapshot/export scope | Committed validated snapshot read; no new save or backup claim | Scope refusal; no public document URL or portable credentials |
| Content write — POST scoped commit | Current owner, page, scope/operation/digest check, current novel writer grant and expected base; complete validated closure | Atomic content/assets/pointer/result, acknowledge only qualified durable commit or exact authorized prior result | Scope/typed refusal; no stale overwrite, partial commit or alternate path bypass |
| Asset stage — POST scoped page asset-stage | Current owner, page, current writer grant/base; bounded exact bytes/digest/size | Protected staging only; not saved, visible or referenced until same authority content closure commit | Scope/bounds refusal; no global digest probe, arbitrary filesystem/source URL fetch |
| Asset read — GET scoped page assets/{asset} | Current owner; readable exact page must actually reference asset in that workspace; recheck during bounded transfer | Read already-authorized committed asset bytes; no new content receipt | Scope refusal for foreign/same-digest/guessed/staged-only IDs; no direct public URLs |
| Writer grant — POST scoped page writer-grant | Current owner, page and explicit qualified client/grant replacement | Commit grant/fence state; retire prior writer; no content generation change | Scope/refusal; no simultaneous writer grants |
| Sync commit — POST scoped page sync/commit | Current owner and exact scope; prior result check only under present receipt authority; novel current writer/base/digest + validation | Same server authority content/asset/result commit, or exact prior authorized receipt; no duplicate application | Scope/conflict/unknown; no multi-writer/provider authority |
| Sync result — GET scoped page results/{op} | Current owner and same authenticated actor/request/page/workspace operation scope/digest | Read matching durable result or authoritative no-commit; no novel commit | Scope refusal, unknown lookup ≠ no-commit; no global operation or old-fence-only authorization |
| Backup create — local operator only | Trusted local operator, explicit consistent backup scope and protected destination | Separate versioned backup artifact/readback including required snapshot/assets/metadata/roles/config per STORE; content ack ≠ backup result | No interactive web instance-download or automatic external copy |
| Backup restore — local operator only | Trusted local operator, explicit recovery choice, isolated verified closure and independently reliable current credential/principal/membership policy reconciliation | Promote only verified candidate with current authority established; new session epoch/readiness after reconciliation. Hold with protected previous authority/source if policy is unreliable | No HTTP restore, automatic downgrade, fresh login using historical credential or revived grant/token |

For backup/restore the trusted infrastructure operator's access is
inherent, not a web document permission. Protect backup scope and
access centrally, including credential-related configuration according
to reviewed SEC/INF policy; never expose backup files/tokens/credentials
to ordinary app sessions or portable export. A storage snapshot alone
is not complete backup. Restore into an isolated candidate, confirm
required roles/configuration, exact content/asset closure and migration
identities, **and reconcile current access authority before promotion
or protected readiness**. The backup's historical account records,
credential status, disabled-account state and membership/grant history
may predate a later change or revocation. Never treat restored
historical credentials or memberships as current solely because the
backup is internally consistent.

Obtain independently reliable and complete current authorization state
from the previous verified authority where available or a separately
verified current policy recovery source. Reconcile current credential
verifier/rotation/disable status, active principal eligibility, explicit
membership and revocations/grants, without copying secrets into logs or
expanding access. Preserve post-backup revocations and credential changes;
do not restore a stale account, substitute another owner, or revive
historical grants. The exact protected policy-history/recovery mechanism
and credential component remain a separately reviewed SEC/INF decision.
If reliable current policy cannot be established, Hold: keep the source
backup and previous verified authority protected, keep the isolated
candidate inactive, deny protected readiness and all old-session,
fresh-login and data-access paths until a separately authorized policy
recovery establishes current authority. No default credential, reset,
membership resurrection or implicit transfer closes that gap.

Only explicit promotion of a verified candidate with reconciled current
authorization can establish readiness. Use a new service epoch and
invalidate prior sessions/writer/capture contexts even when policy
reconciliation passes. Credential/grant invalidation must apply to
*fresh* login/access as well as old token invalidation; never bring back
old sessions, credentials, writer fences or transfer tokens. A restored
content generation is not evidence that historical access is still
authorized. A currently disabled principal or rotated historical credential
cannot authenticate; a still-active principal may authenticate with its
verified **current** credential, but a revoked workspace membership
remains unavailable to that fresh session on every scoped route.

## Pinned synthetic workspace authority matrix

Review [authorization-matrix.json](../../../tests/fixtures/workspace/authorization-matrix.json),
`server-authorization-matrix@1`, 54160 bytes, SHA-256
`869f4a9dc48a8fefd6f2e9293a778194fe7f34035765122c1aa819d751a15e35`.
Original synthetic data authored for the authorized Solace design
review, not real accounts, credentials, private backups or external
data. Labels/illustrative digests are not actual asset hashes or a
wire-format claim. It is proposed design evidence only, not permission
to access real data.
It contains 19 route classes and 58 independent synthetic cases plus
a missing-membership policy contrast. Every case is **Not run**.
Both workspace owners and two pages deliberately use the same
portable document ID label; independently scoped asset records use
the same illustrative digest label. Neither grants cross-scope access.

Fixture actor A owns workspace A/page A, accepted server generation 7,
current fence 7; B owns workspace B/page B, accepted generation 4.
The local operator is separate. A prior scoped operation result on
A records base 6/committed generation 7, original digest and prior
fence. Each independent case resets this baseline; explicit setup
variants (uninitialized, expired, revoked, unavailable) are named.

Expected reference contrasts:

- A can list only A's current workspace, read exact A page and
  referenced asset; A requesting B, a mismatched parent, staged-only
  asset or foreign asset with equal digest is generically denied.
- A authorized create receives a fresh server page identity even
  when portable ID matches existing A/B; authorized novel content
  commit at matching base/fence advances generation 7→8 only after
  complete validation and storage barrier. Cross-scope, revoked,
  CSRF-invalid, old base/fence or incomplete closure changes nothing.
- A currently authorized receipt lookup of its prior operation/digest
  returns original generation 7 even with prior fence 6. A matching
  duplicate via sync commit returns that same result, not a new
  generation. Changed digest conflicts, novel old-fence write rejects,
  and B or A after revocation cannot read the stored receipt. Unknown
  authority is not an authoritative no-commit lookup.
- Only local operator control may initialize/provision/revoke or
  perform protected backup/verified restore; interactive A cannot
  download/restore an instance backup or invoke operator identity
  administration. For a backup predating actor disable/credential
  replacement/membership revocation, hold if current policy cannot
  be reconciled; both prior token, fresh historical credential login
  and stale workspace access remain denied. If reliable current policy
  is reconciled, the restored authority retains the current disability,
  credential revision and revocation, not the backup's old grant;
  a new session epoch still invalidates all prior tokens. In separate
  controls, a rotated historical credential fails even with active
  membership, and a valid current credential does not revive a revoked
  workspace membership. Revocation
  before novel write/next scoped transfer denies future release; no
  claim to recall earlier released bytes.

For the explicit negative review, make an isolated copy of the route
fixture and remove `membershipRule` from `asset-read`. A route policy
review must report **Hold**, even if every other route has correct
checks. Never weaken the pinned original, invent a runtime Pass
from this document or use a missing rule as an actual request path.
Retain the exact fixture/review identity and independently assess
every route class and authorization-time race on the eventual actual
service. Later work must pin the maintained credential/session
implementation, exact API/CSRF/request bounds, authenticated integration
tests, actual PostgreSQL transactions and readiness/durable denial
controls, revocation and backup/restore in isolation. There is no
implemented backend, authenticated runtime, security assurance,
deployed instance, exact service API or release approval here.
