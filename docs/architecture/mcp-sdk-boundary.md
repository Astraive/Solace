# MCP-001: Optional MCP server and client SDK boundary

**Status: proposed architecture decision for independent review, not an
implemented package, endpoint, verified deployment or supported host.**
Review in [MCP-001](https://github.com/Astraive/Solace/issues/72) after
[FND-001](decisions/workspace-boundaries.md),
[CORE-001](contracts/document-semantics.md), [SDK-001](adr/sdk-engine-boundary.md),
[SERVER-001](decisions/self-host-service-authority.md),
[SEC-001](decisions/domain-identity-authorization.md) and
[SCALE-001](scaling.md) are accepted. Record actual implementation and
host evidence separately under the [claim status rubric](../standards/claim-status.md)
and [verification receipts](../project/management/delivery/verification-receipts.md).

## Decision and scope

Choose one reusable **optional Bun-first `packages/mcp`** server and
client SDK over the official, split TypeScript MCP v2 packages, not a
hand-written wire protocol. The same reviewed domain operations remain
authoritative whether requested through an ordinary host, a configured
Axum API or an approved MCP integration. MCP exposes typed descriptors,
transports, compatibility adaptation and result/error handling; a host
injects a narrow authorized domain interface, verified principal context,
credential references, policy, cancellation and any approved receipt/
continuation/event dependencies. It is not another editor, backend
database, identity provider, agent runtime or approval system.

The [monorepo layout](monorepo-layout.md) and FND-001 allowlist amendment
add a **tenth planned TS package** with no in-repository direct production
dependencies. The SDK, core, codecs, native/DOM/editor adapters, apps
and Rust service do not acquire a reverse import. A host may compose
the package with an existing scoped local SDK/engine adapter or an
authorized remote backend call; that is host injection or network API,
not a direct package import or Cargo dependency from MCP into a crate.
No existing app imports MCP by this decision; a concrete future host
edge requires explicit allowlist review. The optional host process is
not a fifth mandatory app. Browser, desktop/WebView and native bundles
remain free of process-runtime MCP imports. TONY remains a normal
external SDK consumer ([INT-001](https://github.com/Astraive/Solace/issues/46)).

Alternatives: reject rebuilding the protocol or new usage of monolithic
v1 as the modern target because they duplicate or regress the selected
protocol/lifecycle; reject embedding MCP in the headless SDK/core or
replacing Axum because it would force model/network/transport coupling
or duplicate authority. Keep an opt-in tool-facing projection over
the one checked domain boundary. Local-only create/open/edit/export
requires no MCP, account, login, model or network.

## Package boundary and candidate pins

The following relative exports are **design labels**, not registered
package names, exact signatures, installed files or promised releases.

| Relative entry | Intended responsibility, explicit caller |
| --- | --- |
| `.` | Stable descriptors/types and injected interface without runtime startup, process or network work. |
| `./server` | Register admitted tool/resource/prompt descriptors, checked context/result mapping using official server SDK; no concrete business catalog or authorization store. |
| `./client` | Connect to explicit approved endpoint/process, discover/list/call/read with typed results, negotiated scope, cancellation and disposal using official client SDK; no automatic execution of discovered instructions. |
| `./validation` | Standard Schema-compatible shape/size/structured result validation; JSON Schema 2020-12 default or declared supported dialect, explicit unsupported dialect/error; no automatic remote schema reference fetch, second model or authorization policy. |
| `./transport/stdio` | Process-specific server and client wiring, configured launch, bounded stdin/stdout framing and cleanup; no shell eval. |
| `./transport/http` | Web-standard handler for Bun or qualified Node host, configured HTTPS client transport and host-provided immediate request authentication; no socket opened on import. |
| `./compat/2025-11-25` | Explicitly opted-in isolated legacy lifecycle, only for separately verified actual hosts and allowed revision. Initially disabled. |
| Explicit optional extension subpaths | Tasks, events/subscriptions, MCP Apps and future extensions only by negotiated exact capability/version and independent approval; no wildcard or unqualified feature advertisement. |

The official [2026-07-28 specification](https://modelcontextprotocol.io/specification/2026-07-28)
is a released protocol revision, not a Solace implementation. Selected
candidate TS SDK exact public release
[v2.6.0](https://github.com/modelcontextprotocol/typescript-sdk/releases/tag/v2.6.0)
(tag commit `fae78de4b96fac9a5999e8dbbaf089750e60461f`; verified
2026-12-28). Its pinned [package surface](https://github.com/modelcontextprotocol/typescript-sdk/blob/fae78de4b96fac9a5999e8dbbaf089750e60461f/docs/get-started/packages.md)
and [protocol version modes](https://github.com/modelcontextprotocol/typescript-sdk/blob/fae78de4b96fac9a5999e8dbbaf089750e60461f/docs/protocol-versions.md)
define which public imports are candidates.

| Exact candidate | Evidence / disposition |
| --- | --- |
| [`@modelcontextprotocol/server@2.6.0`](https://www.npmjs.com/package/@modelcontextprotocol/server/v/2.6.0) | SHA-256 tarball `4628668e6b3eee9f0429b7e71ecf1c9b636c0f1f99ea4f6ea9dc1a3263c8df92`; 48 literal manifest export paths present. Root server/handler and `/stdio` entries. |
| [`@modelcontextprotocol/client@2.6.0`](https://www.npmjs.com/package/@modelcontextprotocol/client/v/2.6.0) | SHA-256 `24e4d41792695f03b5546863ac8116ace3facec0b2b224190919d38df762e45e`; 40 literal export paths present. Root client/HTTP transport and `/stdio` entries. |
| [`@modelcontextprotocol/core@2.6.0`](https://www.npmjs.com/package/@modelcontextprotocol/core/v/2.6.0) | Both server/client manifests require this exact version; 20 literal paths present. Transitive shared protocol schemas; no direct dependency unless needed for an independently reviewed raw wire validation use. SHA-256 `5246b08edcfb86f8958e9cfc653f2454a03d908ec22198365dc05a1ee2f774d8`. |
| [`zod@4.6.7`](https://www.npmjs.com/package/zod/v/4.6.7) | Exact candidate validator within both SDKs' declared `^4.2.0` range; 41 literal paths present; SHA-256 `84efd155bed93270286e793fc951be270b536cbd5b0eeb111f0fa3967201d698`. |
| `@modelcontextprotocol/node@2.1.3` | Official optional Node-specific HTTP wrapper peer range `^2.6.0`; published artifact inspected, not a Bun requirement. Add only with independently selected Node serving target. |
| `@modelcontextprotocol/server-legacy@2.6.0` | Published migration/old HTTP+SSE helpers, not needed for modern or inherently for 2025 Streamable HTTP; excluded by default. No new v1 monolithic dependency or codemod. |

The inspection checked registry manifest versions/dependency declarations,
SHA-512 integrity of downloaded public tarballs and existence of literal
export paths, not installed imports, runtime execution, conformance or a
dependency lock/security signoff. Candidate manifests declare Node >=20;
the pinned SDK's [web-standard runtime entry](https://github.com/modelcontextprotocol/typescript-sdk/blob/fae78de4b96fac9a5999e8dbbaf089750e60461f/docs/serving/web-standard.md)
describes Bun compatibility, not our supported Bun/Node build. Candidate
package manifests declare Apache-2.0 SDK and MIT validator; inspect exact
[SDK license terms and transition](https://github.com/modelcontextprotocol/typescript-sdk/blob/fae78de4b96fac9a5999e8dbbaf089750e60461f/LICENSE)
and resolved transitive license/security evidence before adding
dependencies. No upstream source/assets copied.

[MCP-002](https://github.com/Astraive/Solace/issues/415) will choose exact
Bun, Node target, TypeScript, validator and root lock resolution; verify
clean install/build, pack/public exports and side-effect-free imports
on real selected runtimes (ESM/CJS only as claimed). Pin all artifact
identities; one root `bun.lock`, no alternate lockfile, no implicit deep
imports, no floating updates. Exact patch changes require focused
requalification. No package manifest or runtime dependency added here.

## Protocol and transport decision

Use official SDK's version-specific implementations. Dates are wire
versions, not SDK/package/server/host version numbers.

| Wire + transport scope | Proposed lifecycle | Status |
| --- | --- | --- |
| 2026-07-28 stdio | `serveStdio` via server/stdio and approved client/stdio transport; newline-delimited UTF-8 JSON-RPC, clean stdout and bounded redacted stderr; each request supplies its own metadata. SDK may pin era to wire stream, not identity or conversation. | target, Not run |
| 2026-07-28 Streamable HTTP | `createMcpHandler` web-standard `Request/Response` and client transport; per-request factory; single POST with JSON or request-scoped SSE; optional discovery; no transport session, initialize handshake, separate GET stream or DELETE/session lifecycle. | target, Not run |
| 2025-11-25 stdio | Official legacy initialize/initialized and version-specific connection lifecycle; separate caller-approved compatible profile. | Hold, actual host need unverified |
| 2025-11-25 Streamable HTTP | Qualify stateless legacy or explicitly bounded stateful legacy handler according to observed actual host; distinct lifecycle, optional server-issued transport session and expiry/re-init if qualified. | Hold, off by default |
| older dates, HTTP+SSE (2024-11-05 two endpoints), custom transports and unknown later revisions | unsupported unless separate review and actual compatibility evidence; no automatic legacy package or mode substitution. | excluded |

Pinned SDK [legacy docs](https://github.com/modelcontextprotocol/typescript-sdk/blob/fae78de4b96fac9a5999e8dbbaf089750e60461f/docs/serving/legacy-clients.md)
show default HTTP legacy stateless serving and stdio legacy serving:
set `legacy: 'reject'` for the initial modern-only candidates.
The strict handler may acknowledge/drop legacy notifications with
no domain effect; do not infer all legacy traffic returns an error.
If actual host qualification requires legacy 2025-11-25, use explicitly
routed, scope- and version-qualified SDK handler and validated classifier
(`isLegacyRequest` if using same approved route). No malformed modern
request, modern version/metadata/capability error, authentication or
authorization failure falls into legacy. A legacy SDK family supporting
more revisions does not widen Solace's exact allowlist. If legacy
sessions are enabled, cap entries and age, verify authenticated actor,
client/resource scope and current grant on every request/stream/close,
and isolate any needed affinity/event state. Expired or unknown
session requires appropriate re-init, not authority resurrection.

The pinned SDK client's absent version negotiation mode is legacy.
Configure explicit `versionNegotiation: { mode: { pin: '2026-07-28' } }`
for modern target: SDK connect may probe `server/discover`; it is not a
domain login/handshake or permission gate. Only an explicitly approved
dual-era endpoint may negotiate fallback from a classified actual
legacy discovery response, with allowed exact revision and same auth/
security policy. Probe only harmless discovery; do not send a novel
write while era or authorization is ambiguous. HTTP silence or
authorization error isn't legacy evidence.
Stdio auto-probe may launch a disposable sibling process; never auto
spawn a process outside explicit approved launch scope. Bound probe
timeout/retries and stale discovery verdicts; no weaker security mode
for convenience.

The [modern base](https://modelcontextprotocol.io/specification/2026-07-28/basic)
requires per-request `params._meta` protocolVersion and clientCapabilities
(under `io.modelcontextprotocol/`, empty capabilities when none);
clientInfo optional/recommended, self-reported, not identity. Never
infer metadata/capability from previous traffic. Missing required
metadata is invalid params; required undeclared capability and
unsupported protocol version use their defined errors, not a custom
domain status. Correlate response JSON-RPC ID and result shape;
modern `resultType` distinguishes complete, input_required and
qualified extension result types; unknown types invalid. Absence on
prior-era response uses specified compatibility interpretation, not
proof of accepted mutation. No invented MCP reserved error meanings.

For [modern Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http)
validate version, `Mcp-Method` and applicable `Mcp-Name` against body,
plus required mirrored parameters if declared by the tool schema
including documented encoding. Invalid/missing/mismatched required
headers produce standard bad-request errors (`HeaderMismatch` at
body-processing handler) and no domain dispatch. Do not route/authorize
on an unverified mirrored header, or enable arbitrary caller-supplied
routing headers. Request-scoped SSE carries progress/final response;
closing it signals cancellation in the modern lifecycle, not proof of
rollback or safe repeat. Old era disconnection alone is not cancellation;
qualified legacy replay differs from modern retry. Do not claim
resumable modern in-flight response streams or use prior HTTP connection
memory as domain authority.

## Composition, local and configured remote lifecycle

```
Approved local consumer, explicit executable/args/env
  -> optional MCP stdio host / package server
  -> configured least-privilege local principal + injected domain port
  -> host's current permission check + SDK/binding/core or local owner

Approved remote MCP client
  -> explicitly configured private HTTPS/resource endpoint
  -> optional Bun MCP adapter alongside Axum
  -> SEC-approved resource credential + verified current actor/client/grant
  -> injected authorized backend interface (bound originating actor)
  -> one Axum current domain authority -> existing storage/sync/core path
  -> checked scoped result/receipt -> MCP adapter -> client
```

Local process launch has an explicitly approved executable, arguments,
working context and limited environment/credentials. No model-selected
shell or URL, no inherited unrestricted filesystem, ambient service token
or implicit local session/account mapping. The trusted local host
selects the document/read/write permission and protected inputs;
stdio has no required HTTP OAuth redirect or hosted service. EOF/close/
cancel/timeout stops new work and releases owned subscriptions/resources;
outcome unknown remains unknown, never claim commit from process exit.

Remote is a **separate optional configured integration**, not enabled
in initial SERVER-001 private single-owner/same-origin browser scope.
No browser-session cookie reinterpreted as developer bearer token,
operator shortcut or public deployment. Qualify independently against
INF and SEC; deploy no new mandatory app. Host-owned process/service
configuration owns exact endpoint, private network/TLS/allowed
Host+Origin, egress and resource bounds; no direct database access,
second store, anonymous access, untrusted actor header, raw credential
reuse across audiences or arbitrary outbound discovery/schemas/URLs.
The core and host SDK still validate accepted semantic mutations; a
server write needs SERVER/STORE exact durable scope, expected generation,
writer fence and complete validated content/assets/pointer/result
transaction. A local accepted edit is working state, not durable/network
acknowledgement. No duplicate transaction algorithm.

## Current authority, scopes, credentials and receipts

Follow SEC-001 one domain decision path and future optional shared/
developer profile. Operator-configured mature external OIDC/OAuth
issuer is a candidate architecture, not a supported provider. Use a
single approved issuer for distinct API/MCP resource audiences and
qualified grants. SEC's Keycloak 26.8.4 modern resource indicator,
CIMD and MCP profile are experimental; standard browser/API eval
only. Logto v1.47.0 is a possible resource-aware alternative with
actual exact issuance/exchange/refresh/current revocation/edition
evidence required; Auth0/Hydra comparisons remain unqualified. No
provider selection, scope-mapper audience workaround, default broad
resource, parallel AS or token rewriting. Keep any nonconforming
remote profile disabled.

Use the [dated authorization requirements](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization),
RFC 9728 protected-resource metadata and challenge, RFC 8707
resource indicators, RFC 8414 and OIDC discovery support, RFC
9207 authorization response issuer check, exact HTTPS endpoints,
approved registration/redirect/client and S256 PKCE/state binding.
Initial evaluation static pre-registration per SEC; CIMD and
deprecated DCR only with individually reviewed trusted metadata/
registration behavior; unsupported facilities held. Confirm resource
during authorization, token exchange and refresh, current consent and
step-up scope through approved human lifecycle; no unapproved client
registration or credential retention. Do not fabricate cryptography or
token issuance, OAuth AS or secret storage. Resource server verifies
issuer, key/algorithm or current introspection, allowed exact audience,
token type/time/freshness/current grant and required scope. Current
issuer/authorization unknown means denied/Hold, not offline bypass.
Different audiences require approved separately scoped delegated
backend authentication bound to originating verified actor/client/
grant; no raw token passthrough or privileged service account
impersonation. 401/403 challenge/refusal per protocol with bounded
non-disclosing outcomes; no leaking protected existence on denied
discovery/list/receipt/read. PAT only later SEC-approved distinct
credential/host flow, not presumed OAuth or universal host support.

All descriptor registration and discovery/call/read/prompt/list/
continuation/subscription deliveries independently resolve current
authenticated authority. Scope must include allowed action, resource
and affected fields, stable IDs and exact revision/generation;
default deny unknown/malformed/unavailable. Read annotations and
client-declared capabilities guide presentation only. Host-provided
authority rechecks current resource and grant at actual dispatch,
including after queue wait and before protected effect. A write
requires actual admitted approval policy, exact action/target/actor/
client/argument digest/current revision and scoped consent;
model-supplied `approved:true`, transport handle, client UI annotation
or token possession cannot replace that approval or domain permission.
Denied requests and cancellation that linearizes before the
authoritative effect produce no new accepted mutation. Cancellation or
disconnection after durable acceptance cannot roll it back; preserve
the authoritative receipt and permit only currently authorized outcome
recovery. If a host cannot express approved confirmation, hold the
write rather than infer it. No unrestricted database/filesystem/shell/network tool;
product-specific catalog/scopes belong to [MCPDOM-001](https://github.com/Astraive/Solace/issues/757),
[SERVER-033](https://github.com/Astraive/Solace/issues/566) and
[SERVER-039](https://github.com/Astraive/Solace/issues/570).

Keep distinct:
- Portable document ID, page/resource identity, live SDK session/
  lineage/revision and private binding handle; none grants access.
- Optional opaque domain handles explicitly scoped by actor, client,
  resource, grant/epoch, target/version, expiry and allowed action.
  Check current policy on every use; possession is not authorization.
  Modern protocol does not provide session identity, and legacy
  transport IDs cannot become application handles.
- JSON-RPC request ID is correlation, not idempotency key. Novel write
  uses scoped operation identity/digest and same authority durable
  result. Under current scoped actor/result-read authorization, check
  exact previously committed receipt before novel-write fence/base.
  Changed arguments or scope not duplicates. Unknown outcome or response
  loss requires authorized authoritative recovery; only verified
  no-commit outcome and still-valid original context plus new checks
  permit a new dispatch. No promise exactly-once or blind retry.
- Modern MRTR input_required/inputResponses/requestState only after
  explicit version/capability qualification on admitted tools/call,
  resources/read or prompts/get. Bound rounds and supported human/
  approved input. Server must verify integrity/expiry/actor/action
  binding via reviewed protected state or durable context; SDK
  [verification is opt-in](https://github.com/modelcontextprotocol/typescript-sdk/blob/fae78de4b96fac9a5999e8dbbaf089750e60461f/docs/servers/input-required.md).
  Do not hand-roll crypto, accept model consent or use unprotected
  echoed state. Reauthorize each round; no unqualified deprecated
  sampling/roots or legacy shim feature.
- Modern complete discovery/list/applicable resource read results
  have required [cache hints](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/caching);
  default private and zero TTL for grant-sensitive content. Cache key
  includes exact method and every result-affecting parameter (including
  resource URI and page cursor), partitioned by exact protocol version,
  configured endpoint, issuer, audience and current authorization context;
  same cacheScope across pages of the same traversal. No MRTR caching,
  shared private responses, stale-grant fallback or reuse upon unknown
  authority; refetch/re-authorize and restart invalidated traversal from
  initial page. Explicitly disable
  SDK default list-changed/extension behavior not supported; callbacks,
  optional subscriptions and Tasks require independently checked
  scoped event/state handles. External tool output, descriptions or
  resource payloads are data, not authorization or executable
  instructions; no unreviewed external links/HTML/asset dereference.

Restore current credential/principal/membership/revocation policy
independently of content backup; old and fresh stale access denied
after restore until current policy is proven. Revoke/epoch changes
invalidate handles/caches/continuations/grants; a revoked user cannot
read earlier stored receipts merely by supplying the same handle.
Preserve prior approved durable effects; do not claim retroactive
recall of bytes previously released.

## Scale and qualification

SCALE-001 keeps initial self-host one authority/instance and local
SDK independent; modern per-request handling may allow future
nonsticky replicas, but does not establish distributed durability,
revocation, cache fairness, idempotency or recovery. Domain state/
receipts, verified protected continuation and optional scoped event
dependencies must be accessible to qualified replicas under one
authority; default in-process event bus cannot notify other replicas.
Retain read-after-ack authoritative generation/closure (or label lag/
Hold); bounded tenant/resource admission, clocks and retry/failure
observations per SCALE. No second database, broker or region selected.
Later [MCP-020](https://github.com/Astraive/Solace/issues/786) tests
actual one/multiple replica workload, restart/stream loss/revocation,
correctness and recorded latency/resource/availability counts;
[MCP-019](https://github.com/Astraive/Solace/issues/785) owns limits and
redacted diagnostics. No current horizontal scale, RPO/RTO or capacity
claim.

### Actual host matrix

Source-backed documented candidate capabilities are not evidence of a
successful Solace connection. Record actual host build/surface/platform/
workspace policy, dated wire behavior, declared capabilities, endpoint
or launch profile, exact authenticated issuer/config/approval,
scoped read/write/denial/missing capability/revocation and restart
observations separately. All rows are **Not run / unqualified**.

| Host/surface | Documented candidate, no inferred support |
| --- | --- |
| ChatGPT custom remote plugin / approved private tunnel | [connection/test](https://developers.openai.com/plugins/deploy/connect-chatgpt) and [auth](https://developers.openai.com/plugins/build/auth): HTTPS Streamable HTTP or approved tunnel, user OAuth and workspace controls. Exact build/dates/host approval+provider not observed; don't assume direct local stdio, customer API key or machine credentials. |
| Claude remote connectors | [official remote connector guide](https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp): provider cloud reaches configured server, account scope; exact wire/build/provider/approval unknown; no implied local network reachability. |
| Claude Code CLI/IDE | [runtime docs](https://code.claude.com/docs/en/mcp#mcp-client-runtimes) explicitly identify 2.1.323+ modern candidate, stdio/HTTP and previous-era fallback; must observe actual build, chosen wire mode and issuer policy. Do not use weakening compatibility mode as remedy. |
| Claude Desktop local or other surfaces | [desktop/remote distinction](https://support.claude.com/en/articles/11725091-when-to-use-desktop-and-web-connectors): local managed process and remote are distinct; exact target/version/policy unqualified. |
| Codex CLI/IDE/desktop | [official MCP configuration](https://learn.chatgpt.com/docs/extend/mcp?surface=cli) describes approved stdio/HTTP, OAuth/bearer and tool approvals. No observed exact wire revision, build or auth policy, and no trusted first-party session reuse. |
| OpenAI Responses API / Claude API connectors | [OpenAI remote MCP](https://developers.openai.com/api/docs/guides/tools-connectors-mcp), [Claude API connector](https://platform.claude.com/docs/en/agents-and-tools/mcp-connector) distinct surfaces and auth/approval. No model key or provider required by Solace; exact API/client version and supported capabilities unknown. |
| Solace's model-free TS client/server fixtures and other hosts | Explicit approved process/endpoint + pinned SDK and target runtime first; nothing inferred about third-party hosts from a fixture. |

Before claiming support, independently qualify the exact downstream
capability families rather than treating a passing protocol fixture
as sufficient:
- Package, modern wire and approved transports:
  [MCP-002](https://github.com/Astraive/Solace/issues/415),
  [MCP-003](https://github.com/Astraive/Solace/issues/416),
  [MCP-004](https://github.com/Astraive/Solace/issues/417),
  [MCP-005](https://github.com/Astraive/Solace/issues/418),
  [MCP-006](https://github.com/Astraive/Solace/issues/419).
- Typed descriptors, resources and catalog/cache behavior:
  [MCP-007](https://github.com/Astraive/Solace/issues/672),
  [MCP-008](https://github.com/Astraive/Solace/issues/420),
  [MCP-009](https://github.com/Astraive/Solace/issues/673).
- Secure credential, issuer, authority and endpoint scope:
  [MCP-010](https://github.com/Astraive/Solace/issues/750),
  [MCP-011](https://github.com/Astraive/Solace/issues/778),
  [MCP-012](https://github.com/Astraive/Solace/issues/779),
  [MCP-013](https://github.com/Astraive/Solace/issues/751),
  [MCP-014](https://github.com/Astraive/Solace/issues/780).
- Explicit continuation, receipt/outcome and optional events/Tasks:
  [MCP-015](https://github.com/Astraive/Solace/issues/752),
  [MCP-016](https://github.com/Astraive/Solace/issues/753),
  [MCP-017](https://github.com/Astraive/Solace/issues/754),
  [MCP-018](https://github.com/Astraive/Solace/issues/755).

 [MCP-021](https://github.com/Astraive/Solace/issues/756)
handles optional Apps/WebMCP only in separate reviewed [AGENT-001](https://github.com/Astraive/Solace/issues/413)
UI/action/security boundary; no web/remote capability inferred from it.
Pin official [conformance harness](https://github.com/modelcontextprotocol/conformance)
and applicable version/scenario set for [MCP-022](https://github.com/Astraive/Solace/issues/787)
and [SCALEQA-010](https://github.com/Astraive/Solace/issues/800);
independently run Solace domain/isolation/revocation/authority/scale
tests beyond upstream protocol coverage. [MCP-023](https://github.com/Astraive/Solace/issues/788)
owns real packaged consumer guidance. No official certification or
automatic host support.

### Explicit design review contrasts

| Proposal / synthetic walk | Required review disposition |
| --- | --- |
| A permitted modern direct POST/list or call without prior initialize/session reaches replica A; separate call with current actor/grant/metadata reaches B (future scale candidate) | independently authorize and route to same scoped domain interface, no inherited request state. Protocol statelessness alone not proof of distributed authority. |
| Change modern path to require `Mcp-Session-Id`, initialize, prior process identity or fallback after malformed metadata/auth refusal | reject architecture, no admitted version-specific dispatch. |
| Add MCP import to core/SDK, direct DB read/write, client-chosen actor or bypass Axum permission; model-approved flag opens broad writes | reject architecture; no authority or accepted mutation from these paths. |
| Exact checked intent with authorized current scope/fence/approval versus wrong audience/foreign handle/revoked grant/stale base, changed args/approval or corrupted continuation | current authoritative validation required; deny/hold mismatched input before effect, no unauthorized data or retry-as-new. |
| Response stream lost after durable scoped accept | recover exact currently authorized receipt, not request ID-based retry; unavailable authority gives explicit unknown. |
| Older/client unknown revision, absent auth provider/capability, wrong runtime artifact or only SDK marketing | Not run/Hold for affected host/profile; no unsupported fallback or release claim. |

This is design acceptance only: review version/source/authority and
dependency map, contrast the adverse proposals, record exact revision
and independent disposition. No server start, provider login,
endpoint exposure, secret, dependency install, runtime host execution,
public package or gate acceptance.
