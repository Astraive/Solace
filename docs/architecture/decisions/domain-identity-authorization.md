# SEC-001: Domain identity, authorization and credential architecture

**Status: proposed S0 decision for independent review, not installed
security components, supported-provider claim, deployed service or
release permission.** Review in
[SEC-001 #70](https://github.com/Astraive/Solace/issues/70) after
[FND-001](workspace-boundaries.md), [SERVER-001](self-host-service-authority.md),
[STORE-001](storage-authority.md), [WORK-001](workspace-product-scope.md),
[SYNC-001](synchronization-scope.md) and [QA-001](https://github.com/Astraive/Solace/issues/47)
are accepted. The existing Rust core and headless SDK own editing,
portable IDs and semantics, not workspace accounts, network auth, grants
or token lifecycles. A local-only SDK/host can edit and explicitly export
permitted local data without a network account, identity service or TONY.
Origin/profile and file identity are local capabilities, not a server
credential, entitlement, DRM guarantee or authority to recover shared data.

## One service authority, deliberately separate profiles

| Profile | Selected candidate and scope | Explicit limits |
| --- | --- | --- |
| Standalone/local-only | Existing WORK mode and explicit local host intent/permission, independent optional local storage. | No server grants, OAuth/account prerequisite, hosted authority or sharing guarantee. No local substitute for revoked shared authority. |
| Private self-host, initial SERVER-001 | Trusted local operator-only atomic bootstrap, provision/disable finite private local identities and initially empty workspaces, one owning interactive editor per workspace, same-origin HTTPS browser session, current authorizations in one PostgreSQL authority. Two isolated owners/workspaces possible. | No public signup, reset/recovery, automatic owner transfer, web operator impersonation, shared members, guests, public/managed deployment, developer/API keys or OAuth/MCP service, SSO, multiple simultaneous writers. Operator infrastructure control inherently sees its infrastructure/backups; not an implicit application data-plane permission. |
| Optional shared/developer profile | Prefer operator-configured external standards-based OIDC/OAuth issuer with selected clients/audiences and one Solace domain-policy path; compare dedicated mature AS/OP if needed. Later finite typed roles, current teams/guests/resource permissions, delegated clients/integrations. | Design only; separately qualify and explicitly enable each mode, no default credentials, old private session portability, parallel protocol-specific AS or provider roles as all-access. No production shared/managed, public links, SAML/SCIM, account recovery, external app, MCP or service credential support follows from this decision. |

Profile is explicit deployment admission/configuration with a trusted
instance identity, not a request flag. Private local interactive account
is distinct from the local-only editor and distinct from a later external
issuer. Changing profile/issuer or rebinding principal identity requires a
separate approved migration and current-authority review, no automatic
password fallback or merge by email, and no stored workspace transfer.
A missing/unknown configured profile or unavailable authorization authority
closes its protected routes. A valid local-only editor stays independent.

## Selected private credential and session evaluation

Choose maintained components for the initial private Axum/Tokio candidate,
not implementing an authentication protocol, cryptography, OAuth or
password scheme from scratch. Proposed exact separately reviewed component
versions: [axum-login 0.19.0](https://docs.rs/axum-login/0.19.0/axum_login/)
for authentication middleware/backend integration;
[tower-sessions 0.15.0](https://docs.rs/tower-sessions/0.15.0/tower_sessions/)
for opaque randomized identity/session-cookie lifecycle;
[RustCrypto Argon2 0.6.0](https://docs.rs/crate/argon2/0.6.0) for Argon2id
PHC password verifier; [hmac 0.13.0](https://docs.rs/hmac/0.13.0/hmac/)
and [sha2 0.11.3](https://docs.rs/crate/sha2/0.11.3) for maintained keyed
session verifier lookup. Candidate composition is compatible by documented
Axum 0.8/tower-sessions dependency versions, not a built/locked proof.
All dependencies are server-only, gated by FND-001/002 and later lockfile,
feature, MSRV, platform and advisory review. Do not add them in S0 or
import them into the core, SDK, renderer or storage's portable model.

Compare with generic pre-built
[tower-sessions-sqlx-store 0.16.0](https://docs.rs/crate/tower-sessions-sqlx-store/0.16.0)
PostgreSQL store: it is a useful persistence reference but not selected
unchanged because generic session key/value save and caching do not enforce
our per-actor/session revocation, verifier-only storage and document
transaction-order contract. The session library itself documents
concurrent updates can race and stores can save separately. Do **not**
install a generic cookie-only, memory, cache-first, stale upsert or
independent Redis session authority. Select a small typed PostgreSQL
adapter using the vetted session store interface to connect to the
same trusted SERVER authority. If the integration cannot enforce every
current-authority/atomic/lifecycle constraint without unsafe modification
of cryptographic/session primitives, hold or select a different reviewed
maintained component. No unevidenced claim the library provides Solace
authorization, credentials or full lifecycle policy automatically.

- **Provision and verify:** local operator-only admission after durable
  bootstrap, no HTTP first-user admin, shared password/default account,
  public signup or automated password delivery. Approved out-of-band
  provisioning. Store a salted Argon2id PHC verifier using reviewed
  library parameters and random unique salts, never raw or reversible
  password. Proposed floor m=19456 KiB, t=2, p=1, following the
  [OWASP password storage guide](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html);
  calibrate upward for deployment and verify bounded concurrency/work,
  safe maximum input and generic timing/error as part of SEC-007/021.
  Use the vetted library's verify operation, parameter validation and
  approved hash upgrade path; no credential logging/truncation or raw
  hash in browser or session payload. Password-only candidate requires
  minimum 15 characters, support at least 64, allow passphrases and
  applicable compromised password blocklist in approved provisioning;
  follow [OWASP authentication](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html).
  Rate/concurrency-limit attempts safely before costly verification;
  unknown, wrong and disabled identities receive indistinguishable bounded
  denial (including reviewed dummy verification path as needed).
- **Issue and store session:** active principal and current instance/
  credential/authorization epoch checked after authentication and before
  committed issuance. Fresh random session identifier from vetted library,
  rotate after authentication to prevent fixation, secure HTTPS-only
  cookie, HttpOnly, SameSite, host-only intended path/origin and protected
  anti-CSRF protocol (including login/logout); never accept an arbitrary
  request-provided session, actor/role or forwarded origin. Persist only
  keyed verifier of the opaque session identifier (HMAC-SHA-256 via
  maintained components and separately protected key/epoch); no raw
  replayable ID in PostgreSQL record serialization, logs, diagnostics or
  backups. Use typed bounded session metadata (instance/principal ID,
  auth epoch, issue/last authorized activity/absolute expiry, status,
  version). Do not persist password verifier as library session auth hash;
  use reviewed principal-specific revocation/credential-version binding,
  separate from password hash. Cookie ID alone not sufficient to access.
- **Enforce current status:** server transaction/guard ties session
  verifier, actor active state and epoch, current scope/action/fields and
  applicable writer/base to actual authorized disclosure and novel
  commit. Middleware authenticated identity is not domain authorization.
  Sessions are 30 minutes idle and 12 hours absolute, require fresh
  authentication at/after either bound, server clock only. Activity
  refresh only conditional on current live record/epoch, monotonic
  bounded last activity and absolute expiry. New session issuance cannot
  reuse old ID; updating an absent/revoked/expired record cannot recreate
  it. Serialize identity/grant changes with state publication; no generic
  session write-back may reactivate a closed record or bypass current
  grant. Login, logout, rotation and revoke success only after respective
  authority commit, not after cookie mutation. Expired metadata cleanup
  is not the authorization boundary. A new session does not reinstate
  removed membership or edit authority.
- **Protect keys and failure/recovery:** provision protected server key
  config, separate from DB content and export; rotate verifier key with
  reviewed key epoch/session invalidation rather than resurrecting old
  lookup keys, no raw cookie key/credential in telemetry. Credential
  replacement/password reset/recovery not enabled; if separately approved,
  require trusted actor/procedural recovery, retire old verifier and
  invalidate related session/grants before fresh login. No automatic
  reassigning stored workspace to operator or new identity. Restore
  rules below require current policy/credential reconciliation as
  well as fresh epoch; no backup grants. Unknown DB, session state or
  protected key status → not ready/deny, never memory/auth fallback.

This private candidate stores no OAuth refresh token, PAT, public invite,
external connection secret or developer-client credential. Exact
CSRF/origin/cookie handling, source/configuration/lockfile, session store
transactions, credential/parameter bounds, server-clock failures and
actual HTTP/PostgreSQL readiness/restore remain later SEC-006/007,
SEC-005/011/012/021/022 and SERVER/INF qualification.

## Optional shared/developer identity and issuer comparison

Separate identity provider (authentication), authorization server (token
issuance), resource server (intended audience and access credential
validation), Solace domain authority (current actor/resource/action
permission) and standalone host session. The selected architectural
approach is a configured and qualified external OIDC/OAuth AS/OP for
future shared/developer mode. Reuse a mature dedicated AS/OP instead
of inventing one if operator has no compatible service. No new issuer
or provider selected for the initial private SERVER mode.

| Provider / deployment option | Directly documented properties | Limitation and disposition |
| --- | --- | --- |
| Operator-owned existing Keycloak realm, or dedicated operator-managed Keycloak **26.8.4** | Published general OIDC and OAuth token-management/PKCE/key features; [supported standards](https://www.keycloak.org/securing-apps/specifications). Dedicated co-deployed issuer adds separate identity DB, key custody, client/role config, upgrades and recovery while reusing mature auth. | Exact [26.8.4 MCP guide source](https://github.com/keycloak/keycloak/blob/26.8.4/docs/guides/securing-apps/mcp-authz-server.adoc) and [feature profile source](https://github.com/keycloak/keycloak/blob/26.8.4/common/src/main/java/org/keycloak/common/Profile.java) classify RFC 8707 resource indicators and Client ID Metadata Documents experimental, as well as the MCP versions from 2025-06-18 through 2026-07-28. Standard OIDC browser/API reference evaluation only; modern remote MCP production Hold pending mature exact profile and independent conformance. Do not use a scope mapper as proof of RFC 8707, turn off audience checks or silently downgrade protocol. Disable speculative federation/token exchange and event propagation features. |
| Alternative self-hosted AS/OP **Logto v1.47.0**, or an externally configured operator-owned Logto endpoint | [Release](https://github.com/logto-io/logto/releases/tag/v1.47.0); [global API resource guidance](https://docs.logto.io/authorization/global-api-resources) describes resource indicators in authorization, code exchange and refresh; [third-party agent integration](https://docs.logto.io/use-cases/ai/mcp-server-enable-third-party-ai-agent-access) describes consent and resource-bound access. | Strong alternative to evaluate for a unified MCP+web/API issuer if exact resource and refresh/revoke controls qualify. Distinct storage/secrets/patching/availability/possible edition constraints; generic current docs do not prove every feature in OSS v1.47.0. [Grant/session documentation](https://docs.logto.io/integrate-logto/application-data-structure) explicitly distinguishes opaque token introspection and signed API tokens valid through expiry with offline signature checks. Need proven current local-domain revoke and provider-origin status/freshness; signature alone is not sufficient. Don't configure a default resource to hide missing/wrong resource requests. Not selected or supported. |
| Configured external **Auth0** issuer | Provider's [MCP quickstart](https://auth0.com/ai/docs/mcp/quickstart/mcp-sdk) documents issuer response and resource-parameter compatibility options. | Current tenant/edition/config/claim and auth+exchange+refresh mismatch/revocation conformance required. Managed dependency, service/network availability and contractual cost/privacy not approved. Do not select by marketing/free tier or swap auth provider only for MCP. |
| Dedicated mature OAuth2/OIDC **Ory Hydra** plus separately selected identity/login/consent application | [Ory's architecture/setup guide](https://www.ory.com/docs/oss/hydra/quickstarts/quickstart) supports deliberate AS/identity/consent separation. | More separate operational boundaries than integrated AS/OP; mature basic authorization flows do not establish exact modern resource-indicator/audience/refresh or secure current-grant profile. No verified version-level RFC 8707 evidence in this preflight; Hold for production remote MCP. No custom OAuth wrapper, token rewriting or parallel issuer. |

Evaluate Keycloak 26.8.4 standard OIDC browser/API first as reference;
Logto v1.47.0 is a credible combined resource indicator candidate. Auth0
managed and Hydra+identity integration are comparison choices; no named
external or dedicated provider is supported yet. The operator-selected
profile must meet exact evidence and operational/edition/availability
requirements. Keycloak's modern remote MCP feature remains experimental;
no scope-only mapper workaround, token rewriting, second AS, weakened
audience, silent protocol downgrade, or shared access fallback. A combined
future deployment must approve **one** issuer for distinct qualified
API/MCP resource audiences. If a provider lacks the needed mature
resource/audience/consent/lifecycle capability, leave that profile off
until another whole-profile decision passes. Actual MCP protocol/client
and protected-resource metadata are separately chosen in MCP-001.

### Qualification requirements for any chosen issuer

1. Operator-approved exact HTTPS issuer URL, audience(s), client identity,
   discovery and key endpoints; [OIDC Discovery](https://openid.net/specs/openid-connect-discovery-1_0.html)
   issuer equality and [RFC 8414](https://www.rfc-editor.org/rfc/rfc8414.html)
   metadata. No login-email-based issuer selection or arbitrary token-supplied
   discovery/key URL; pin endpoint trust/destinations and bounded fetch.
2. Validate [OIDC Core](https://openid.net/specs/openid-connect-core-1_0-final.html)
   identity using immutable issuer+subject. ID token only for initiating
   client login, not API access. Reference/opaque tokens require vetted
   current introspection/status; signed tokens require verified signatures,
   approved algorithms and current issuer keys, token type, audience,
   expiration, issuance/recent-auth/context as applicable. Unknown key
   refresh once against known issuer; no untrusted key imports or fail open.
3. Public code-flow clients (native/approved developer host) cannot hold
   confidential secrets. Use authorization code, S256 PKCE, request-bound
   state, OIDC nonce, exact redirect registration and correct issuer/client
   exchange. Explicitly reject implicit and resource-owner-password
   grants, wildcard/open redirect, replay and wrong verifier.
4. Check approved scope/resource/audience and actual provider grant/consent
   semantics, token expiry/rotation/revocation, issuer outage, key rollover,
   and non-local enrollment or recovery. Require resource audience support
   and current grant evidence; do not assume a named IdP supports them
   from advertising OIDC or a login success. If a profile cannot meet
   current revocation/authorization needs it is disabled or narrowed.
5. Document supported version/config, standards features, known unsupported
   modes and exact recovery procedure before release qualification. SAML,
   SCIM/directory provisioning and local passwords/MFA/recovery are separate
   later selected profiles, with SEC-006/007/008 tests. No silent local
   password fallback in an external-only deployment. Operator break-glass
   recovery is a separately approved, auditable deployment procedure; do
   not mint unconditional hosted access.

Provider-specific resource tests must prove exact canonical audience in
issuance, exchange and refresh; unknown, missing and mismatched requested
resource/client/consent denied for required flows. Do not confuse default
userinfo, scope or a broad multi-resource token with the requested MCP
resource. [RFC 8707](https://www.rfc-editor.org/rfc/rfc8707.html) and
[RFC 9728](https://www.rfc-editor.org/rfc/rfc9728.html) address distinct
AS/resource server tasks. A latest-protocol remote MCP profile must
validate that actual named client and issuer preserve the request resource
and scope at token exchange/refresh, reject wrong audience/type, never
pass an inbound access token to other resources, and use a separately
approved outbound connector grant where relevant. Static approved client
registration is the initial evaluation candidate; automated dynamic
registration/client metadata fetch requires separate reviewed trust,
redirect/destination and SSRF policy. Unsupported features remain Hold.

## One domain decision path for web/API/sync/MCP

The domain authority validates **current** account, credential, actor/client,
tenant membership/resource grants, user/resource consent, scope, policy
generation and writer fence. The server verifies these from its own
trusted authority store or approved current identity channel, not the
request JSON, React toolbar, cached role, client's local fence, core handle
or portable content.

Candidate OAuth resource separation for an independently enabled **optional shared/developer profile**, not the private SERVER baseline:

- browser web shell: BFF/confidential client if selected, secure opaque
  session cookie + server token custody; CSRF/origin controls. Never put
  confidential secrets or refresh credentials in browser/portable data.
- native/approved public client: code+S256 via reviewed browser callback,
  no embedded client secret; OS credential custody only if approved.
- API and remote MCP: explicitly configured distinct resource audiences
  and approved grants at the same issuer. Use the same actor/grant resolver
  and the same domain authorization engine at every route/tool/asset.
  [RFC 8707](https://www.rfc-editor.org/rfc/rfc8707.html) resource
  indications and [RFC 9728](https://www.rfc-editor.org/rfc/rfc9728.html)
  protected-resource metadata are candidates for remote OAuth discovery.
  Prove actual MCP client/version and provider capabilities in MCP-001;
  never accept a wrong-audience API token as MCP authorization, use a
  provider/browser token to call arbitrary downstream resources, or mint
  duplicate MCP token/grant identities. Do not assume modern MCP
  transport sessions are identity or reusable auth state.
- A delegated MCP/API request is authorized as the originating actor and
  approved client/grant, with no privilege expansion via a service account.
  Internal service call may use a reviewed service credential and trusted
  bound originating-actor context; never raw client-supplied identity
  headers or token passthrough across audiences. Local stdio/native host
  operation needs only explicit local read/write scope and no shared
  service access unless separately authorized.
- Service/workload credentials identify their own approved non-human
  principal with purpose, accountable owner, tenant, resources/actions
  and current grant. They do not impersonate users or bypass checks.
  No global shared administrator token.

## Proposed default-deny policy

A protected server request has a trusted actor identity, credential type/current status,
client or delegation identity if relevant, intended audience, current
workspace/tenant scope, resource identity and operation, affected fields,
current authority generation, and relevant contextual/step-up
constraints. Authorization is checked at actual execution after queued
waits; unknown state, malformed scope, missing field capability or
unavailable trusted authority denies.

Selected design rule for the future shared/developer profile, subject to independent implementation qualification:

1. Resolve current tenant and resource ownership lineage through the
   server authority. Portable document/block IDs, resource URLs, hashes,
   guessed IDs and email matches cannot identify another tenant's resource
   or establish permission. Require current admitted workspace/member or
   explicitly scoped guest/link/service context; do not infer from a token
   signature or resource existence.
2. Compute current applicable direct and group/team grants over approved
   inheritance from the actual present resource ancestry. No grant by
   default. Explicit deny across applicable direct, group or inherited
   rules and hard workspace restrictions always wins. Unknown capability,
   invalid hierarchy, expired grant and unapproved opaque field deny.
3. Intersect the remaining explicit allows with workspace restrictions,
   actor/role assignment ceiling, resource/action/field policy, credential
   type/audience/scopes/selected resources, current approved client and
   consent grant, and (for delegation) originating user's current
   authority. A role name or client token is not an owner/admin override.
4. Validate source and destination for reparent/owner transfers, current
   policy revision and both actors' authority; preview effective subtree/
   attachment changes and reject unintended access widening. A move
   invalidates old inheritance and cannot implicitly create broader read,
   share, export or write. Restore historical content under **current**
   authority; no revival of historical grants or retired identities.
5. Apply object and field-level decisions before serialization, derived
   queries, search/counts, history/diff, relation expansion, snapshots/
   deltas, media/assets, export and backup/receipt lookup. Hidden field
   cannot leak through dependent values/IDs/counts; redact or deny where
   safe projection cannot be established. Check all mixed-operation
   writes atomically and reject the entire request on a denied member.
   Canonical storage remains intact, including inaccessible content. The
   portable format is a complete validated document, not a filtered
   authorization response. Do not strip unauthorized blocks/properties or
   opaque sidecar data and pass the result off as a full editable snapshot,
   full-fidelity export, or replacement of canonical content. If complete
   editable authorized projection and preservation cannot be established,
   deny or narrow to an explicitly qualified read-only projection;
   editing partial projections needs a separate reviewed SEC-003/core/
   codec/host contract. Current permission also governs asset/hash lookup;
   a matching digest is byte identity, not a grant or cross-tenant dedup
   disclosure. Unknown sidecars/embedded URLs stay inert.

| Proposed role/context | Candidate capabilities, subject to explicit scoped grants and deny precedence |
| --- | --- |
| Workspace owner | Approved workspace administration and owner transfer; last-owner protection. No hidden role-name side door around hard resource restrictions or current authority. Explicit content grants are separate. |
| Workspace admin | Delegated administrative capability ceiling only; cannot transfer ownership, remove last owner, expand own assignment or bypass field/tenant restrictions by default. |
| Workspace member | Admission context; content access only by explicit applicable grants; group/team membership is not automatic arbitrary page access. |
| Guest | Verified invitation/acceptance only within specified page/resource and reviewed descendant scope; no general workspace membership/tenant directory, public link escalation or email-domain autojoin. |
| Viewer/commenter | View permitted projection; commenter adds comment intent only. No implicit export/download/share/content/schema edit. |
| Content editor | Explicit content read/write for allowed block/row/property values; no schema manage, share/role administration or hidden fields. |
| Schema manager | Exact schema configuration capabilities; does not infer row/field read or content write. |
| Create-only grant | Create selected types under the authorized parent; existing children and other fields not automatically readable/editable/deletable. Define bounded return representation. |
| Sharer/resource owner | Separately granted ability to delegate at/below their effective grantor ceiling, current policy revision, recipient, resource and duration. Owner transfer requires reviewed source/destination/recipient acceptance. |
| Custom role | Finite versioned typed capability set, assigned only by authorized grantor. Preview privilege effects; prohibit self-escalation, wildcards, arbitrary policy scripts and last-owner loss. |
| PAT/OAuth client or workload | No independent broadened role; intersection of current user or service principal, approved client/token/grant, resource scope, capability and tenant policy. Token scope is a ceiling, never a grant source. |

Distinct actions must include discovery/list/read/comment/create/content
edit/delete/move/schema management/share/manage/export/download/publication,
asset delivery, history/restore, sync/delivery-result lookup, backup,
credential/developer administration, and audit view/export. Distinguish
field value vs schema and derived data; deny unrecognized action. Confirm
detailed taxonomy and inheritance/owner semantics in SEC-002/003/004 and
STORE-040 before implementation.

## Credentials, retention and recovery: proposed qualification profile

These are suggested starting **maximums** for review, not values
required by a standard or deployed settings. Narrow or revise via
credential-specific tickets and provider evidence. Unsupported
lifecycle remains disabled.

| Credential | Authority / storage boundary | Candidate expiry, rotation and revocation |
| --- | --- | --- |
| External issuer sign-in and API access | Issuer owns signing keys/authentication; Solace validates configured issuer, key integrity, token type, audience, scopes, expiry and current local account/grant. Prefer short-lived scoped access; where suitable known active opaque introspection or signed-token profile with verified issuer status/rotation, not duplicate issuer. | Access ≤5 min proposed; current domain check each operation regardless of lifetime. Bounded clock skew/metadata freshness and active revocation barrier must be documented; unknown key/issuer/status fails closed. Sender-constrain where supported and require an explicit reviewed alternative or Hold for profiles needing stronger stolen-token defense. |
| Browser app session | Use private-profile session component/authority policy above, or separately qualified external BFF session. Server-side reference verifier + metadata; cookie Secure/HttpOnly/scoped, CSRF and session fixation/rotation controls. No raw persisted/listed token. | Idle 30 min, absolute 12 h candidate; rotate on authentication/re-auth, invalidate on logout, account/policy change. Step-up freshness ≤5 min candidate on privileged token/owner/role actions where enabled later. |
| Authorization code, transaction state/nonce/verifier | Vetted standards implementation, opaque random and transaction-bound; exact redirect, client/issuer/callback, one-use; sensitive redirect responses not logged/cached. | Code ≤2 min and transaction ≤5 min candidate; used/expired/mismatched states fail. No implicit/ROPC. |
| Refresh credential | Issuer consumes refresh only; public client rotation with reuse detection or sender binding; BFF/authorized native custody if approved; never use access as refresh or broaden scope. | Proposed idle ≤7 d, absolute ≤30 d; recheck actor/current grant/consent and narrower scopes, revoke family on replay/disabling client/account. Provider support/response bound must be tested. |
| Personal access token | Authorized high-entropy opaque secret, one-time response; only verifier/hash plus safe prefix/label/limits metadata retained, no raw listing/export/diagnostic. Header-only designated API token. | Default ≤30 d and ceiling ≤90 d candidate; no permanent default. Issue/rotate after recent auth and exact grant approval; revoke old atomically or explicitly bounded overlap. Current subject/capability check on every use; removed subject denies before token expiry. |
| App/service credentials | Vetted issuer client auth/short-lived workload credentials or scoped protected verifier/metadata under separate approved implementation; no shared admin key, no public client secret. | Explicit owner/purpose/tenant scope, short-lived access; revoke disabled/orphaned clients and grants, rotate confidential secrets with reviewed challenge/step-up and one-time display. |
| Invitation and restricted sharing | Expiring opaque verifier with exact tenant/resource/recipient/grantor identity and approved grant ceiling. Restricted authenticated share distinct from public publication. | Candidate invitation ≤24 h, single-use and wrong recipient/replay denied. Public/bearer links disabled until separate qualification; no static long-lived signed asset shortcut to current revocation. |
| Outbound provider credentials | Separate reversible encrypted vault, per-connection/key context and least-privilege worker decryption; not a hash-only PAT store. Explicit destination/provider/purpose and current owner approval. No raw UI, logs, sync or export exposure. | Local revoke/disable stops subsequent work immediately; bounded approved provider revoke attempt if supported, honest unresolved external state. Key rotation, protected backup and restore require reviewed evidence. |
| Password verifier (private profile); recovery/MFA only if later enabled | Selected maintained Argon2id verification and server authority policy above; no plaintext/reversible passwords. Separate approved one-time recovery and relying-party/origin/challenge verification for later authenticators. | Private local operator provisions, no end-user reset/recovery, public registration or MFA claim here. Invalidate old credential after separately approved replacement, retire old verifier, revoke all affected sessions/grants; external-only profile has no local-password fallback. |

Store no raw token, private key, cookie, client secret, password, password verifier, refresh token,
vault plaintext, identity-provider credential or account mapping inside
portable docs/sync/logs. Destroy accessible revoked secrets when no longer
needed; retain only bounded nonsecret lifecycle tombstones/status and
necessary audit correlation through applicable replay/expiry windows.
Proposed audit retention baseline 90 days subject to owner/data-policy
review with defined access and purge. Expiry/backup/recovery cannot
resurrect disabled grant or identity IDs. Encrypted backups, vault keys
and operator recovery have separate rotation and restore controls.
Operator encryption at rest is not end-to-end encryption. A profile's
approved retention records must distinguish private verifier storage,
short-lived actor/session metadata, replay tombstones and audit records
from recoverable outbound connection secrets. Retire accessible secrets
on revocation; include backup expiry, encryption and separately controlled
key destruction/rotation in the reviewed retention policy. Never silently
restore a retired verifier/credential/identity from an older backup.

## Revocation and race boundaries

For initial single-instance candidate, no shared allow-cache bypass:
bind each novel content mutation's current policy/fence check to the
same authoritative transaction order as snapshot/pointer/result
publication (STORE-001/SYNC-001). Version policy/grant changes with a
monotonic authority generation and invalidate writer fences, applicable
sessions/grants/credential family, search/media caches, subscriptions,
queued jobs and receipt/lookups. Read/projection and every bounded stream/
asset/download/pagination continuation must check current authorization
at execution/disclosure. If revoke wins before the checked boundary,
deny and do not send the data. Do not use a signed bearer asset URL
that remains accessible despite a stricter claimed revocation guarantee;
prefer a currently authorized delivery path. A future bounded capability
expiry profile needs explicit review and tests.

A domain revocation that has committed must deny subsequent checked
operations even when a signed bearer token and a client-displayed role
still appear valid. Separately define and qualify issuer-originated
revocation freshness/introspection/notification and key-rollover
bounds; do not assert instant knowledge of remote revocation if the
provider cannot establish it. Unavailable authority fails closed for
shared data, writes, delivery/refresh and current-state queries, not
automatic local-admin login. Re-evaluate the requested profile with
SEC-005/017 and scale policy; if propagation is uncertain, hold it.
A token theft before detection has real risk; narrow audience/scope,
short lifetime, sender binding where supported, and incident targeted
revocation reduce impact. Do not claim bearer theft prevented by
signature validation alone.

Offline memory/local drafts can remain working only inside the user's
previously permitted local boundary. On reconnect with lost membership/
scope/fence, quarantine unsent draft and prior receipt identity, do not
write, refresh old rights, fetch current private state or expose another
actor's data. Reacquisition of authorized scope requires explicit
fresh-state reconciliation and new validated intent. Previously
legitimately received/exported bytes cannot be recalled remotely;
avoid false DRM promises or unsolicited destructive local wipe.

A restored content snapshot is not current credential or identity
policy. Before data readiness require reliable current principal/credential
state, disable/revoke markers, membership and resource grants plus their
verified policy/revocation revision. Reconcile against a protected current
authority or independently verified recovery checkpoint; distinguish
restored historical content from current identity/grant state and reject
conflicting or incomplete authority. New instance/session and writer
epoch before serving, but a new epoch alone cannot prevent a fresh login
with a restored stale password verifier or regrant removed membership.
If no trusted current authorization/revocation state is available, remain
Not ready/Hold; no fresh login, old token, bootstrap reset, automatic
ownership transfer or default allow. A separately approved recovery scope
may restore data without exposing it. Preserve prior verified authority;
never resurrect expired/revoked grants or credentials via backup rollback.
No local-only escape hatch into protected restored scope.

## Downstream cross-checks and unresolved requirements

- [STORE-040 #561](https://github.com/Astraive/Solace/issues/561):
  scope, roles and field redaction, inheritance/reparent, locks and
  export/download/publication restrictions, current-policy historical
  restore. This is detailed policy follow-through, not permission to
  add SAML/SCIM/DRM or public sharing to baseline. Exact STORE-040
  implementation scope still needs approval.
- [SERVER-033 #566](https://github.com/Astraive/Solace/issues/566):
  versioned integration API, connection/service identity, approvals,
  bounded pagination/rate/idempotency, effective resource scopes,
  credentials/revocation/audit. It must reuse domain authority, not
  accept a broad default API token or launch a marketplace. Later
  candidate scope still needs review.
- [WORK-001 #64](https://github.com/Astraive/Solace/issues/64),
  [workspace product scope](workspace-product-scope.md): independent,
  no-account local journey and new lineage re-import; never infer shared
  permission from portable/page identity or local persistence. Configured
  self-host remains explicit; no silent shared-to-local copy/export or
  current shared read on revocation. Distinct working, local and server
  acknowledgements and generation checkpoints.
- [SERVER-001 #66](https://github.com/Astraive/Solace/issues/66),
  [service authority](self-host-service-authority.md): initial private
  single-instance, one owner per workspace, and trusted local operator's
  separate bootstrap/provision/revoke/backup controls; use its full route
  and permission matrix, including current membership for listing, page,
  asset, sync result and protected content. Current epoch/session recheck,
  exact data-plane scope and one writer fence in same STORE transaction;
  deny omitted rule, scoped read/disclose and restore/revocation. Private
  profile does not expose shared/multi-user/developer/OIDC/MCP routes.
  Proposed shared/developer matrix is later qualification, not widening
  SERVER-001, which remains a separately bounded private candidate. A
  profile enabling any additional endpoint must apply the same unified
  domain authority and reviewed per-route policy or remain off.
- MCP-001, INF and SCALE later: qualified protected-resource audiences,
  deployment proxy/key/secret topology, receiver-specific grants,
  distributed revocation/fencing, backup restore/revocation watermark.
  Do not introduce direct database, alternate issuer, package or runtime
  dependencies now.

Every unresolved enabled-account, guest, developer, service, integration
or shared-resource security requirement remains a release blocker for
that profile. The reviewer must qualify actual enabled paths with
synthetic disposable identities, not merely an architecture document or a
passing desk check. The private SERVER candidate still requires maintained
component, identity/session/store/restore/origin/abuse and actual isolated
service checks; no production requirement is waived by narrowing scope.


## Versioned standards, ownership and acceptance evidence

**Applicability map, not ASVS certification.** Pin
[OWASP ASVS 5.0.0 release](https://github.com/OWASP/ASVS/tree/v5.0.0)
and [RFC 9700 OAuth BCP](https://www.rfc-editor.org/rfc/rfc9700.html).
The following maps relevant architecture risks to implementation owners
and required independent evidence; SEC-024 must expand it to the
complete enabled-profile checklist and approved not-applicable decisions.
An issuer/provider capability or an ADR is not compliance. Initial
evaluation should cover applicable L1/L2 requirements and separately
select higher-risk controls/levels; no claimed ASVS level. If L3 is
required, tighten applicable requirements rather than reuse an L2
exception (including code lifetime ≤1 min, sender-constraining, PAR and
strong confidential client authentication where their applicable controls
require them).

### Architecture-to-evidence map

| Versioned controls | Candidate requirement | Primary implementation / evidence owner | Qualification observation |
| --- | --- | --- | --- |
| ASVS 5.0 [V8.1.1–2, V8.2.1–3, V8.4.1](https://github.com/OWASP/ASVS/blob/v5.0.0/5.0/en/0x17-V8-Authorization.md) | Document every resource/action/field rule, default deny, hard tenant boundary, grants/deny precedence. Define restricted projection rather than permission from identifier/route. | SEC-002 #704, SEC-003 #705, STORE-040 #561, SERVER-001 #66 | Synthetic actor×tenant×resource×action×field matrix; allowed and denied direct/nested/list/search/count/export/asset read and mixed write against actual service candidate. |
| ASVS 5.0 V8.3.1–3, V8.1.3–4 and V8.4.2 (context/privileged administration applicability) | Trusted service enforces current actor/delegate permission; no client authority or intermediary bypass; policy-change/fence boundary, privileged step-up/context controls. | SEC-004 #713, SEC-005 #714, SEC-008 #735, SEC-013 #744, SEC-018 #749, SERVER-001 / SYNC-001 | Stale/revoked cached token, current grant loss during download/pagination/sync/queued write, last-owner and privilege expansion, service cannot exceed originating actor. |
| ASVS 5.0 [V6 authentication](https://github.com/OWASP/ASVS/tree/v5.0.0/5.0/en), [V7 session management](https://github.com/OWASP/ASVS/blob/v5.0.0/5.0/en/0x16-V7-Session-Management.md) | Verified identity, issuer-scoped account linking, qualified local password/passkey/recovery only if selected, secure reference session custody, timeout/rotation, full recent authentication and session termination. No client-only role cache. | SEC-006 #733, SEC-007 #734, SEC-008 #735, SEC-005 #714, SEC-022 #791 | Same email across independent issuers no cross-link; wrong recipient/disabled account; refresh/rotation/expiry, logout/recovery/session fixation, 30m/12h exact boundary, stale concurrent session save after revoke, old backup credential/authority reconciliation, step-up and actual approved authenticator target. Local fallback endpoints absent in external-only mode. |
| ASVS 5.0 [V9.1/V9.2 self-contained tokens](https://github.com/OWASP/ASVS/blob/v5.0.0/5.0/en/0x18-V9-Self-contained-Tokens.md), V10.3.1–4 | Vetted signature/integrity and allowed algorithm/key/issuer/context; exact intended audience, token type, current actor/authorization and contextual strength. Correct ID/access/refresh discrimination; opaque introspection path uses current authorized status instead. | SEC-006, SEC-013, SEC-016 #747, SEC-017 #748, server resource gateway | Synthetic wrong issuer/audience/type/algorithm/context, expired token, stale/unknown keys, key rollover with known configured key, inaccessible introspection; deny data and no fail open. |
| ASVS 5.0 [V10.1.1–2, V10.2.1–3, V10.5.1–4](https://github.com/OWASP/ASVS/blob/v5.0.0/5.0/en/0x19-V10-OAuth-and-OIDC.md); RFC 9700 §§2.1.1, 4.1, 4.4, 4.5, 4.7–4.8 | Keep tokens only in needed components, configured issuer metadata match, same initiating transaction/session, request-bound PKCE S256/state/nonce and narrow scopes; exact redirects and cross-client protection. | SEC-014 #745, SEC-015 #746, SEC-016; issuer/host owner; MCP-001 | Approved public/confidential flows, wrong redirect/client/verifier/issuer/callback transaction, replay and stale consent; no confidential secret in public client. |
| ASVS V10.4.1–11 applicable, V10.6.1–2; RFC 9700 §§2.1.2, 2.4, 2.5 | AS uses exact registered redirects, bounded single-use code (invalidate related tokens on replay per ASVS), correct grant/client auth, refresh rotation/replay, consent/grant scope and logout. No implicit/password. No unauthenticated dynamic registration baseline; V10.4.7 applies if later enabled. | Configured external AS owner + SEC-014/016/017; mature first-party AS operator if selected | Correct provider configuration and independent black-box authorized/rejected exchanges; code consumed/reuse family invalidation, unsupported grant refusal, actual issuer/client capability. An external issuer lacking these controls cannot qualify that enabled mode. |
| ASVS V10.3.5, V10.4.5, V10.4.8–9, V10.4.12–16 where selected; RFC 9700 §§2.2.1–2, 2.3, 4.10, 4.14 | Sender-constrain access for stronger profile, public refresh sender-binding or rotation/reuse response; short token expiry, current grant, issuer/refresh revocation. L3 requirements such as PAR/JAR where applicable and strong confidential auth must get exact provider tests or remain held; do not claim L3 from PKCE alone. | SEC-017, SEC-005, AS operator, SEC-024 #793 | Stolen/replayed token with wrong sender where enabled, refresh reuse and family revoke, narrower grant at refresh, old/expired/revoked token refusal at documented bound, scoped audience only. |
| ASVS V10.7.1–3; RFC 9700 §2.3, RFC 8707/9728/8414 as applicable | Exact, revision-bound app/resource/action/duration consent; inspect/revoke grant; current actor/client/consent intersection. Same issuer/domain grant service for API and MCP with distinct intended audiences; no token forwarding across resource servers. | SEC-015/017, SERVER-033 #566, MCP-001 #72, SEC-013 | Denied increased-scope/foreign workspace/stale preview; wrong audience and reusable scope confused deputy; authentic approved grant only. Test actual declared MCP client/version, not SDK existence. |
| ASVS V11 crypto, V12 secure communication, V13 configuration, V14 data protection (applicable profile controls) | Vetted algorithms/libraries, protected secret/key storage, TLS trust, no credential logging, isolated credential vault; transport, backup, storage encryption and key custody evidence, no unsupported E2E claim. | SEC-011 #742, SEC-012 #743, SEC-018 #749, SEC-019 #777, SEC-022; STORE, INF and operator owners | Verify secrets only in permitted owner scope; PAT one-time issue/hashed verifier; provider token reversible only inside vault; wrong destination/denied key/rotation/restore failures; secret-bearing cache/referrer test. |
| ASVS V4 API/web service and V3 web frontend security (applicable), V6 auth abuse, RFC 9700 §§4.2–4.3 and 4.7 | Server-side schema/input/body/route bounds, auth/CSRF/origin/proxy controls, no code/token leaks in URL/caches/referrers, safe bounded denial/abuse controls. | SEC-021 #783, SEC-022 #791, SEC-016, SERVER-001 | Spoof untrusted headers, forged callback/CSRF, cookie/origin mismatch, pagination/credential attempt bounds, tenant quota isolation, no accidental credential issuance or raw diagnostics. |
| ASVS [V16.1–V16.5 security logging/error handling](https://github.com/OWASP/ASVS/blob/v5.0.0/5.0/en/0x25-V16-Security-Logging-and-Error-Handling.md) | Audit documented event/retention/scope, credential and policy incidents with safe identifiers; fail closed on missing auth store/issuer/exception, no private claim/content or secret in errors. | SEC-023 #792, SEC-021/022, SEC-024 | Reproducible synthetic issuance/denial/revoke/replay timeline with sanitized correlation, unauthorized audit access denied, restored backup does not resurrect grants, error branches do not accept mutation. |

Also link [OIDC Discovery](https://openid.net/specs/openid-connect-discovery-1_0.html),
[OIDC Core](https://openid.net/specs/openid-connect-core-1_0-final.html),
[RFC 8414](https://www.rfc-editor.org/rfc/rfc8414.html),
[RFC 8707](https://www.rfc-editor.org/rfc/rfc8707.html),
and [RFC 9728](https://www.rfc-editor.org/rfc/rfc9728.html). These are
planning references, not permission to implement novel cryptography.

### Specific domain security owners not hidden under OAuth

- SEC-009 #736 guest/team membership and access request controls:
  exact recipient, expiry/invite replay, revoke grantor/recipient,
  private discovery without inference; actual server authorization
  and sanitized event receipts.
- SEC-010 #737 restricted links/public-publication separation:
  disabled by baseline; if approved, account/recipient/resource/expiry
  scope, verifier and no escalation/metadata/referrer exposure; no
  static long-lived bearer download if current revocation claimed.
- SEC-020 #781 developer UI: scoped token/app/connection administration,
  no raw token recovery, step-up and clear consent/denial; actual
  access-controlled accessible surface. Backend authority remains
  independent of hidden controls/buttons.
- SEC-024 #793 owns final enabled-profile checklist: independently test
  exact artifacts/source/config/issuer/device/route identities and
  synthetic actors. Every required missing, ambiguous or stale receipt
  holds production qualification. Explicitly disabled/unavailable
  profiles are exclusions, not passing controls.


## Pinned synthetic threat and review plan

Review [sec-001-fixtures.json](../../../tests/security/sec-001-fixtures.json),
`sec-001-policy-traces@1`, 47001 bytes, SHA-256
`7ac8859c341b1622719d4d02cfe5ba0feb11cf4240ea02e352b2c370e8d41084`.
This original design fixture contains 46 synthetic independent
threat/positive-contrast cases across standalone, private and optional
shared/developer profiles; a 9-row capability intersection review; and an
ordered revoke-before-commit trace with commit-wins and unavailable
contrasts. All rows are **Not run** for actual service execution. Source
fixture identity references point to exact WORK-001 and SERVER-001 files;
no duplicate private data or real credentials. A case's expected
allow within an optional profile means only if separately qualified and
explicitly enabled, not current private profile admission.

| Reference/contrast | Expected design checkpoint |
| --- | --- |
| `private-owners-per-scope`, `operator-bootstrap-control` | SERVER A/B exact single-owner isolation, no cross-scope lookup/commit and operator application content-read shortcut; trusted local bootstrap once and fail closed on incomplete authority. |
| `private-session-expiry`, `private-session-fixation`, `private-session-revocation-race` | Separate private identity/session storage and content authority. Fresh library session and current verified identity; idle at 1800s and absolute at 43200s expire, old ID/epoch and stale middleware save cannot resurrect or disclose. |
| `restore-old-identity-policy`, `restore-old-verifier-only`, `restore-old-membership-only`, `restore-authority-unavailable` | Current P13 disabled actor/old verifier/grant removed, restored P12 historical data cannot revive credential or fresh admission; unknown current policy means Not ready/Hold. Current-only credential replacement denies V1 even with unchanged membership; current V2/active A may authenticate but revoked WA membership denies every resource path. New session epoch alone insufficient. |
| `policyReviewMatrix`, `mixed-edit-atomic`, `partial-portable-opaque-denied` | Current allow ∩ all ceilings minus explicit applicable denies; mixed denied member rejects whole mutation; forbidden field/opaque projection not fake full portable document. Denied/cross-tenant data/asset/receipt remain undisclosed. |
| `provider-resource-match`, `mcp-audience-delegation`, `provider-origin-revoke-unknown` | Separate API/MCP resource and actual client/consent grant, wrong/missing/mismatched issuance or refreshed resource denies/held; no token forwarding, alternate AS, scope-only substitute, unsupported profile or stale issuer status access. |
| `orderedRevocationTrace`, `stolen-token-and-refresh-reuse`, `revoked-offline-draft` | S9 empty, local L1→L2 edited with pending O1; domain P31→P32 revoke before commit leaves S9 unchanged/no new result/ack, even unexpired stolen reference or cached grant. No fresh shared read, export or implicit transfer. If authorized commit won first S10+internal receipt remains, post-revoke lookup still denied and unknown client delivery, not rollback or success inference. New P33/F33 grant requires explicit freshly authorized reconciliation; independent local-only page unaffected. |

Review the current policy trace and copied negative controls against the
full SERVER route matrix and STORE/SYNC authority boundaries. The evaluator
is a design oracle, not a shipped permission engine. Require independent
review of exact candidate source/fixture/procedure and scope sign-off for
S0 only. Actual authentication, cryptographic dependency audit, HTTP/CSRF,
OIDC/OAuth exchange/refresh/revocation, PostgreSQL authorization/persistence,
provider lifecycle, device/browser/MCP, audit/backup restoration, and
production security evidence remain **Not run**. SEC-024 is the separate
production security gate; no credential, invitation, network auth, live
provider config or deployment was created by this decision.
