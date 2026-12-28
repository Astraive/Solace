# INF-001: Reproducible private self-host deployment scope

**Status: proposed S0 deployment decision, not a provisioned target or
supported installation.** Review in
[INF-001](https://github.com/Astraive/Solace/issues/67) after
[STORE-001](storage-authority.md) and
[SERVER-001](self-host-service-authority.md) are accepted. This selects
one concrete topology for later qualification; it does not create
infrastructure, execute deployment tooling, release images, expose an
endpoint, or promise recovery, capacity or availability. The operator's
trusted OS/database role, private single-owner workspace membership and
same-origin session authority remain SERVER-001 boundaries. The local
workspace and embeddable SDK require none of these infrastructure
components.

## Selected first qualification candidate

Choose **one private, Linux amd64 host running one Docker Compose
project with Caddy, one Solace service and one PostgreSQL database**.
The initial host is Debian 13.8 x86-64, local ext4 on an exclusively
controlled durable block device; exact host kernel, storage, resources,
security patch and mount behavior need qualification. Reject unverified
remote/shared filesystems and ephemeral database disks. Use host
package identities and platform-specific image digests rather than
floating image tags. Candidate identities as checked 2026-12-28:

| Component | Candidate and rationale | Primary reference |
| --- | --- | --- |
| Host | Debian 13.8 amd64, a single maintained Linux host with a reproducible package/image identity. Exact kernel, hardware, mount and package manifest pending. | [Debian 13 release](https://www.debian.org/releases/trixie/index) |
| Runtime and orchestration | Docker Engine/CLI 29.10.2 and Compose plugin 5.8.1. Bounded single-host process/volume/network orchestration, low operational complexity compared with a clustered orchestrator. Record actual `containerd`, `runc`, engine daemon configuration and package build too. | [Engine release](https://docs.docker.com/engine/release-notes/29/#29102), [Compose release](https://github.com/docker/compose/releases/tag/v5.8.1), [Debian runtime constraints](https://docs.docker.com/engine/install/debian/) |
| Database | PostgreSQL 18.7, official image on the Debian trixie line, with the selected STORE-001 transaction/durability model. Preserve one authority instead of joining an independently committed object store. | [PostgreSQL 18.7](https://www.postgresql.org/docs/18/release-18-7.html), [official image volume guidance](https://github.com/docker-library/docs/blob/master/postgres/content.md) |
| Reverse proxy | Caddy 2.11.9, official Alpine image, one configured site, operator-supplied test certificate/key and trusted private CA. Straightforward HTTPS and forwarding controls without adding a hosted routing product. | [Caddy release](https://github.com/caddyserver/caddy/releases/tag/v2.11.9), [TLS directive](https://caddyserver.com/docs/caddyfile/directives/tls), [reverse proxy](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy), [image state directory guidance](https://github.com/docker-library/docs/blob/master/caddy/README.md) |
| Application | One Axum/Tokio service built from an approved Solace source revision using FND-001's exact root Cargo/Rust toolchain and Bun workspace lock. One matching built web bundle and WASM wrapper/module manifest, served by that same service behind the proxy. Exact server/auth component, Cargo/Bun, artifact and migration identities are not yet built or selected beyond accepted contracts. | [FND-001](workspace-boundaries.md), [SERVER-001](self-host-service-authority.md), [WASM-002](https://github.com/Astraive/Solace/issues/63) |

These are named candidates, **not installed versions or supported
minimums**. Independently review required security updates before the
first actual target lock; if any change, update the candidate record,
artifact pins and qualification evidence together. Resolve image platform
manifest/config digests, provenance, signatures where available and
base/build dependency identities before execution. No pull of an
unreviewed tag or downgrade on missing digest. A reproducible candidate
is reproducible in revision/configuration and expected behavior; it is
not a claim of bit-for-bit reproduction of an unbuilt binary.

Native host service management is a reasonable alternative but requires
separate setup isolation, packaging and recovery identity; Compose is
chosen to bound those inputs. A direct HTTP app socket is simpler but
fails the proposed same-origin HTTPS session boundary as exposed here.
Nginx is another viable proxy with explicit TLS/forwarding configuration;
Caddy is the single first candidate so there is no two-proxy test matrix
or vendor deployment. Kubernetes/Swarm, managed storage or object service,
multiple server replicas, multi-node/region or database failover add
unreviewed coordination/trust and disaster-recovery assumptions. Do not
select or silently activate them. No provider account, DNS zone,
certificate issuance, registry namespace or production setup is authorized
or implied.

## Network, trust and configuration

The deployment is for a trusted local operator and explicitly admitted
private client(s), not public internet service. The site binds one
operator-approved isolated host address/port, using HTTPS with a fixture
certificate and client-trusted CA. Prefer a disposable local VM or
isolated test network at qualification; no routable public listener,
public DNS, wildcard site, public ACME or automatic certificate requests.
The symbolic `https://solace.fixture.invalid:8443` in the design fixture
is not a real endpoint or an instruction to resolve it publicly. Enable
the listener only after address, allowed clients and certificate trust
are independently verified. Do not bypass HTTPS verification for tests.
If operator TLS/host admission evidence is missing, the candidate holds.

| Service | Network and exposure | Trust and state |
| --- | --- | --- |
| Caddy | Front network only, single explicit private TCP HTTPS bind, no UDP/HTTP3 listener; no published database interface, admin API (disabled), or generic forwarding. | Operator-approved read-only site config/certificate/key, separate scoped writable proxy-state volumes. No identity or content authority. Disable automatic public certificate enrollment and unnecessary HTTP redirects/listeners; operator changes reviewed configuration through local control. |
| Solace service | Front and isolated database network; no host-published port or external service bypass. Matching static browser bundle and endpoint classes under one trusted origin. | One server process and one storage/scope authority path. No independent app-local durable database, access-grant cache or file/blob authority. No arbitrary upstream URL fetch, site-controlled resource elevation or proxy header grant. |
| PostgreSQL | Database network only with app access under approved roles; not public, not reachable through the proxy; no host-published database port. | One independent durable named local volume; app role least privilege needed for reviewed operations. Separate local migration/admin role and credentials; no elevated DB role available to ordinary HTTP callers. |
| Local operator | Trusted host-local control path for installation, migrations, bootstrap, policy reconciliation, backup and verified restore; not an HTTP administrative shortcut. | Protected runtime, database and recovery control plane. Infrastructure access is trusted per SERVER-001, not a web document-reader assignment. |

Verify actual effective TCP/UDP runtime port publications (no UDP/HTTP3
in this candidate), network reachability and egress, host firewall,
IPv4/IPv6, and direct app/DB reachability
from intended client and forbidden segments. Docker's networking can
interact with the host firewall; a Compose network name or firewall GUI
setting is not isolation evidence. No unnecessary runtime egress;
allow approved artifact retrieval during controlled setup only, not
arbitrary fetch paths from documents or unknown extensions. Use network
segmentation and explicit runtime/host policy to restrict bypass, and
verify the actual effective policy. A trusted proxy is only the exact
approved front-hop identity, not any client, network member or arbitrary
forwarded address. Strip client-supplied forwarding/identity headers
and construct approved origin context from the actual protected request;
app validates exact host/origin, current server actor/session and grant.
Require SERVER-001/SEC-001 cookie and CSRF protections, body/asset
limits, bounded sanitized diagnostics, and current authorization on
all routes. TLS and proxy filtering alone do not grant document access.

Only trusted operator control may operate Docker daemon, socket,
Compose file, volume and network state. No app container gets daemon
socket, privileged container, host network, host root filesystem or
broad host bind mount. Minimize container user/capabilities, restrict
write paths and validate resource/quota/exit/log bounds; exact role,
user, permission and component implementation must be reviewed and
read back. A container is not, by itself, a privacy boundary against
the trusted host operator or evidence of managed tenant isolation.

### Required storage and configuration identities

- `postgres-data`: explicitly named, stable local durable authority
  volume mounted at `/var/lib/postgresql` for the PostgreSQL 18 image,
  with version-specific `PGDATA` `/var/lib/postgresql/18/docker`.
  Verify the selected exact image's actual paths and mount/volume
  identity, ownership, filesystem, permissions and recovered data. Do
  not accidentally retain an anonymous volume or create/replace a
  database on restart due to a wrong/missing mount. A fresh empty
  authority is admitted only by explicit operator initialization on a
  new target; never as a recovery fallback. One DB transaction owns
  snapshot, assets, references, pointer and durable operation-result
  receipt. Read back `fsync=on`, `synchronous_commit=on`, and
  `full_page_writes=on` in the actual service authority path.
- `operator-backup`: protected operator-controlled destination distinct
  from the live database volume, with separately verified access,
  capacity, retention and recoverability. Not an ordinary app volume or
  HTTP download. A local candidate backup is not independent disaster
  recovery; separate media, failure domains and off-site retention
  await explicit evidence/policy.
- `proxy-data` (`/data`) and `proxy-runtime-config` (`/config`):
  two explicitly named distinct protected writable persistent mounts
  for the selected Caddy image, separate from the DB and operator
  inputs. Protect proxy state under local operator control (it may
  contain TLS material); do not assume state is empty or disposable
  because automated certificate issuance is disabled. Verify actual
  scoped mount identities, contents/permissions as appropriate,
  certificate chain identity and private readiness after proxy restart
  or recreation. Use the exact reviewed explicit site configuration
  at startup, not an automatically resumed stale runtime configuration.
  Record any required proxy recovery state/references separately as
  protected operator recovery inputs; never regenerate unexpected
  certs, open public ACME, or make proxy state a content/identity
  authority. No broad or shared writable mount.
- `operator-config`: scoped read-only configuration (proxy `/etc/caddy`)
  and protected certificate/key, role and credential references stored outside
  tracked fixture/image/logs. Only the reviewed consuming service
  reads its scoped material. Protect separate current authorization
  policy recovery records from rollback with content backups. No
  shipped password, literal secret, private key, usable token or real
  backup in public artifacts. Manual cert/key and reviewed config remain
  read-only inputs even though the image needs its separate writable
  runtime state directories. No automatic public ACME.

The deployment configuration revision includes a site identity and
private origin/listener/trusted proxy policy, resolved Compose/image and
mount identities, proxy certificate/config checksum and both scoped
state mount identities, DB configuration and role identity,
schema/migration manifest, authentication/current
policy checkpoint and recovery metadata, backup destination/scope and
resource limits. The fixture groups these as symbolic `*-r1-fixture`
references in `self-host-site-config-v1`; this is a checklist, not an
environment variable or CLI API. At implementation record revision and
SHA-256 of exact tracked, non-secret inputs and a controlled sanitized
expanded configuration; sensitive material gets protected identity/
version references and access policy evidence, not raw copies, hashes
of credentials or values leaked through expanded output. A version
mismatch, unexplained diff, missing mount or unknown target profile is
Hold. A YAML/healthcheck parse pass alone is never runtime proof.

## Startup, migration and administration ordering

The following is a required procedure and evidence boundary for later
qualification, not an executable deployment recipe:

1. **Preflight.** From an exact reviewed source/configuration revision,
   record platform, runtime/CLI/plugin/daemon packages and real image
   platform manifest digests; record app binary and matched client/
   WASM artifact provenance, Cargo/Bun root locks, build profile, target
   and features. Check required volumes, ownership and durability
   constraints, service/role/config references, resource limits, network
   scope and certificates before enabling the private listener. No
   remote changes or automatic fallback.
2. **Database authority.** Attach the named existing initialized volume
   or explicitly admit a new fresh one. Verify actual connections and
   minimal service-role transaction/readback, database version, instance
   identity, durable settings and schema/migration ledger rather than
   a process or `pg_isready` alone. On unavailable DB/config or corrupt
   store close readiness; retain data, require recovery, no memory-only
   substitution, default role, empty reset, or successful data ack.
3. **Migration.** One local operator-controlled, exclusive versioned
   migration job for the chosen service/database revision. Prevent
   interactive writes/incompatible workers, verify source schema and
   prior recovery checkpoint plus manifest/checksums. Prefer reviewed
   PostgreSQL transactional DDL/data steps with verified completion;
   any nontransactional operation requires a separate offline recovery
   plan. Verify destination schema, all content/opaque sidecar/asset
   closure, required role and policy records. Interrupted or mismatched
   ledger/schema holds data readiness; retain prior verified recovery
   state. Do not have app replicas race migrations or silently reset a
   database on unexpected version.
4. **Trusted bootstrap.** Once actual DB/schema ready, SERVER-001 one-
   time local operator initialization transaction establishes instance
   identity/operator context. Failure before commit leaves no partial
   privileged identity or data/sign-in readiness. Refuse a repeat
   initialization after completion. Provision private identities and
   empty distinct owner workspaces through separate trusted local
   operator control, never a first-visitor/public setup page or shipped
   default credential. Exact maintained auth/session component and its
   reviewed configuration must be ready; no custom crypto/identity
   workaround to make a smoke test pass.
5. **Ready, then serve.** Start one application instance with precise
   matched artifacts/config and actual credential/session and policy
   authority readiness. Narrow sanitized liveness is not readiness.
   Availability of transport/proxy cannot publish accepted content or
   create a new grant. Recheck schema, durability, bootstrap, required
   configuration/current authorization and recovery before protected
   data or sign-in. Qualification enables private proxy access only
   after these checks and TLS/network verification, then verifies scoped
   routes, failure-path closure, stale grants and forbidden bypass.

[Compose ordering](https://docs.docker.com/compose/how-tos/startup-order)
can wait for dependency health/completion, but mere startup order or
service liveness does not prove the transaction, migration, bootstrap or
policy invariants above. A process restart must re-open/revalidate the
same authority; if DB unavailable or state/config unknown, close
readiness and report a safe unknown/unavailable, not authoritative
no-commit. After successful commit but before response, only authorized
matching result lookup can confirm the original server acknowledgment;
never infer one from container startup, restart, ping or local save.

## Backup, restore and upgrade boundaries

First qualify one **matched PostgreSQL 18.7 logical archive** using the
versioned `pg_dump`/`pg_restore` tooling within a controlled maintenance
window: fence writes/drain in-flight operations, record exact committed
scope/boundary, capture consistent database contents and independently
required role/ownership/schema/manifest/configuration inputs. The
operator verifies dump exit/result and readable archive digest, exact
versions/commands, database closure, scope/retention and destination
permissions. The [PostgreSQL logical backup guidance](https://www.postgresql.org/docs/18/backup-dump.html)
explains separate cluster-wide roles/config considerations; a logical
dump alone does not prove a whole service backup. Never store passwords,
keys, live cookies, private backup contents or operator policy data in
public logs. Backups must be separately protected from app access and
current policy checkpoint recovery. No simple live filesystem volume
copy, separate asset store, physical/WAL backup or disaster recovery is
qualified by this decision. Any alternative requires exact version,
consistent snapshot, integrity, policy recovery and independent repeatable
restore evidence.

Restore into a new, isolated candidate, not by replacing/wiping the
active authority. Verify checksums, archive/tool compatibility and schema
ledger, restore required DB roles/configuration with correct ownership,
revalidate canonical codec bytes, opaque optional sidecars (identity,
token, value), scoped asset bytes/reference closure, current pointer,
durable operation results, account/membership policy and expected
permission checks. No inferred grants from equal portable IDs or digests;
use same-scope read/receipt rules. Unknown sidecar URI stays inert; no
network resolution. A corrupt/missing blob, incompatible schema, wrong
role or incomplete restore holds data readiness; preserve damaged and
prior verified data, no partial recovered page or automatic reset.

**Authorization is not rollback-prone content.** Before promoting any
restored target, reconcile independently established current trusted
authorization policy, including explicit disabled principals, credential
revocations/replacements and membership removals after the backup. The
operator needs reliable protected current policy evidence separate from
the content rollback boundary, including identity/version, completeness
and order through the current verified authorization change; exact
mechanism and credential component
qualification belong to SERVER/SEC/INF implementation. A backup cannot
restore a stale credential into usable login, reinstate a former
membership, reactivate a disabled principal or implicitly transfer
ownership. If current policy cannot be established, do not re-enable
sign-in/protected data; hold pending separately reviewed policy recovery.
Advance the service authority/session epoch and invalidate old session,
writer and transfer contexts before data readiness. Verify current
identity/permission controls and removed access, not just old-token
rejection. Independently test credential-only rotation with membership
unchanged (no fresh login using old credential) and membership-only
revocation with still-valid credential (fresh login grants no former
scope, writer or receipt access). Never bring old grants alive by restoring their rows. A
newer revocation must survive a restore of older content.

Only explicitly promote the independently verified candidate after
current policy, authority and exact closure checks. Preserve original
backup/source volume. Do not silently discard post-backup work: an
operator must understand exact recovery boundary and data at risk; retain
newer/damaged evidence and independently permitted local drafts. A
previously acknowledged generation may not be in the selected older
backup. Distinguish recovered snapshot history from current authority;
no claim to recall previously released bytes or undo past authorized
writes. A durable acknowledgement is neither a backup nor an RPO/RTO,
availability, or disaster-recovery guarantee.

For an upgrade, record old/new image/config/build/schema/migration
identities and risk/rollback path, take and verify a pre-upgrade backup,
fence writes under maintenance control, perform exclusive migration,
then revalidate exact content, current policy/permissions, resource and
network/readiness conditions before allowing the new service. No mixed
version writers, unattended incompatible major DB upgrade or automatic
downgrade. A failed upgrade either retains the old verified compatible
state or requires an explicitly approved verified isolated restore; old
binary may not be schema-compatible. Preserve post-upgrade writes and
current policy even if reverting content is proposed. No silent loss or
policy rollback. A missing compatible version/backup, unclear recovery
boundary or unreconciled current auth holds rather than reopening access.

## Review inputs and qualification fixture

[Self-host target fixture](../../../tests/fixtures/deployment/self-host-target.json),
`self-host-deployment-scope@1`, contains 23,103 bytes, SHA-256
`6c7de4c08bf7aa593d49ba2e77701c24408ec8b52aa204a109512348b66d4054`.
All 16 cases and the separate unsupported-topology contrast are
**Not run**; every actual target/configuration identity and observation
is null. The packet pins exact STORE closure bytes, WORK and SERVER
source fixtures by byte count/hash; no copied private user material or
invented artifact digest. STORE's synthetic sidecar generation 9 and
preserved edit generation 10 are used for deployment recovery controls.
For g9 the pointer references `sidecarBase` and A0; g10 references
`sidecarPreservedCandidate` with A0/A1 and prior exact scoped result.
Check actual snapshot and asset SHA-256, stable sidecar association/value,
zero opaque URI fetches and current permissions after each recovery.
Use independently provisioned A/B workspace/page scopes with equal
portable ID as the authorization contrast, not storage/router names.

| Evidence family | Expected boundary |
| --- | --- |
| Setup and repeatability | Fixed source/build/config/target identities and one private topology; clean preflight, DB transaction/settings, exclusive migration, explicit bootstrap, actual readiness. Record exact commands, revision/checksums and runtime environment when eventually run. |
| Failure and restart | Wrong image/mount/config, unavailable/unqualified DB, migration interruption or bootstrap failure refuses readiness/ack; no fresh empty reset or memory fallback. Restart before commit recovers g9, after commit before reply g10 and prior result only under current scoped authority; corrupt closure holds. |
| Network and scope | Actual TLS/private-bind/admin/DB isolation, scoped Caddy state mount/restart and matching explicit config/cert (no automatic resume/issuance), incorrect Host/Origin/forged forwarding, unauthorized scope are refused. Same-origin browser and approved operator-local control planes stay distinct. |
| Backup and recovery | Matched versioned consistent archive, protected roles/config/policy identity and checksum/restore readback; exact g10 content/asset/sidecar closure, scoped durable receipts, new epoch and current policy before explicit promotion. Corrupt archive and stale/unknown authorization policy hold. |
| Upgrade/rollback | Reviewed input identities and recovery checkpoint, exclusive migration, readiness/closure/current policy qualification; no automatic rollback or silent loss of post-upgrade work. |
| Unsupported topology | Review proposed two load-balanced service replicas on one DB without distributed durable-grant, deduplication, migration and recovery proof: **Hold / unsupported**. Do not deploy or expand guarantees. |

The owning future implementation must retain exact receipt IDs, sanitized exact
commands/configuration revisions, sanitized observations, failure injection
points, image/host/runtime readback, DB/schema/role/TLS/network proof,
backup/migration manifests and independent reviewer disposition per
[verification receipts](../../project/management/delivery/verification-receipts.md)
and [acceptance gates](../../project/management/delivery/acceptance-gates.md).
Do not label an unrun target Pass from this checklist or document review.
Exact resource ceilings, maintained auth/session implementation, target
artifact locks, actual network and Linux storage barriers, startup,
failure, migration, backup/restore and upgrade runs are unresolved
qualification work. Reopen this decision if required isolation,
durable closure, recoverability or security evidence fails. A large
cluster, cloud tenancy, public self-host, high availability, multi-writer
collaboration or a supported operator install remains outside scope.
