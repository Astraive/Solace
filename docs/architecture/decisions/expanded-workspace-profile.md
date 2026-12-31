# WORK-014: optional expanded workspace profiles

**Status: optional S8 decision specification, not implementation or support.**
This decision scopes the existing expanded workspace backlog. It does not
admit an application package, database, server, protocol, provider, external
account, public endpoint, migration format, new mandatory S5 prerequisite
or release. Track it in [WORK-014](https://github.com/Astraive/Solace/issues/82).
Its sole hard predecessor [WORK-001](https://github.com/Astraive/Solace/issues/64)
is closed/completed at the reviewed source. Accepting this decision is not
permission to implement or publish these capabilities.

## Decision: separate profiles, not a larger baseline

Preserve the exact [initial local-first workspace scope](workspace-product-scope.md)
and original [local journey fixture](../../../tests/fixtures/workspace/local-journey.json).
The admitted direction is a local-only create/edit/save/reopen/export/re-import
journey with an injected checked SDK and no hosted account or required
workspace service. Configured private self-host service, durable storage,
authorization, optional reconnect/sync, and backup/restore each retain their
existing prerequisite and target-specific qualification. They are not made
mandatory or declared complete by optional profiles. The base portable
document, checked editing engine, composer, storage and server continue to
have distinct responsibilities. See [workspace and sync](../workspace-and-sync.md),
[product vision](../../product/vision.md), and
[workspace boundaries](workspace-boundaries.md).

Reserve **separate explicit opt-in capability profiles**, each with one named
primary owning component and its permitted collaborators, intended target
classes, source-data authority and loss boundary, independent qualification
prerequisites, positive expected cases and concrete negative controls.
Prefer the minimal local and private first-slice prerequisites over an
arbitrary competitor feature count. The proposed P1/P2 order below is
sequencing guidance for later review, not a priority/issue-label change or
permission to implement. A target class is a candidate for an actual pinned
test, not a supported target. All current optional supported-target lists are
empty; runtime and independently qualified release cases are **Not run**.

The matrix maps all 118 existing concrete S8 tasks #529–646 into independent
profiles exactly once. These are the concrete candidate dependencies in
[SQA-S8 #820](https://github.com/Astraive/Solace/issues/820), alongside
the separate prior #817/#819 gates and this decision. Every concrete direct
follow-on of #82 is mapped; #820 is the separate acceptance gate, not another
feature. The actual issue hard-dependency graph remains authoritative.
References are a planning and qualification map, not a replacement graph or
a claim that the tasks run. No new candidate is implied by comparison with
other editors.

The original synthetic [expanded-scope matrix](../../../tests/fixtures/workspace/expanded-scope-matrix.json)
contains the exact detailed owner/target/authority/loss and independent
positive/negative expectation for every profile. It remains a **Not run**
decision-review fixture. No personal documents, third-party materials,
live account, credentials, model, service or runtime dataset were used.
Its exact identity and the unchanged baseline anchors are listed below.

## Profile ownership and independent scope

The primary owner names refer to the proposed approved monorepo boundaries,
not registered packages, added imports, current running services or authority
for a role to bypass a checked operation. Cross-component work must follow
the existing import allowlist and separately approved changes. See the
[monorepo layout](../monorepo-layout.md) and
[headless SDK boundary](../adr/sdk-engine-boundary.md).

| Candidate profile | Proposed priority | Primary design owner | Intended target classes | Existing concrete task IDs |
| --- | --- | --- | --- | --- |
| Nested page tree and navigation | P1 | `crates/solace-storage` | local-browser, configured-private-self-host | 529, 530, 601, 602 |
| Private navigation, metadata and recoverable trash | P1 | `crates/solace-storage` | local-browser, configured-private-self-host | 531, 532, 603, 604, 605 |
| Links, backlinks and wiki verification | P1 | `crates/solace-storage` | local-browser, configured-private-self-host | 533, 534, 535, 606, 607 |
| Durable scoped search and quick navigation | P1 | `crates/solace-storage` | local-browser, configured-private-self-host | 536, 537, 608 |
| Durable revision history and restore | P1 | `crates/solace-storage` | local-browser, configured-private-self-host | 538, 539, 609 |
| Separate typed database schema, rows and properties | P1 | `crates/solace-storage` | local-browser, configured-private-self-host | 540, 541, 542, 543, 544, 545, 546, 547, 610, 611 |
| Relations, rollups, formulas and task dependencies | P2 | `crates/solace-storage` | local-browser, configured-private-self-host | 548, 549, 550, 551, 552, 556, 620, 621 |
| Independent database views and accessible visualizations | P2 | `apps/web` | local-browser, configured-private-self-host | 553, 554, 555, 612, 613, 614, 615, 616, 617, 618, 619 |
| Reusable page and database templates | P2 | `crates/solace-storage` | local-browser, configured-private-self-host | 557, 622 |
| Scoped tabular interchange and form submissions | P2 | `crates/solace-storage` | local-browser, configured-private-self-host | 558, 559, 560, 623, 624 |
| Scoped sharing, ACLs, membership and protection | P1 | `crates/solace-server` | configured-private-self-host | 561, 562, 563, 564, 565, 625, 626 |
| Optional governance, audit and external identity | P2 | `crates/solace-server` | configured-private-self-host | 571, 572, 594 |
| Explicit public page/site publication and revocation | P2 | `crates/solace-server` | explicit-publication-profile | 575, 576, 577, 578, 627, 628 |
| Anchored comments, reactions and suggested edits | P1 | `crates/solace-storage` | configured-private-self-host | 579, 580, 581, 582, 629, 630 |
| Distinct multi-peer content, review and ephemeral presence | P2 | `crates/solace-sync` | configured-private-self-host, separately-qualified-multi-peer-clients | 599, 631, 632 |
| Selective local offline page/asset inventory | P2 | `crates/solace-storage` | local-browser, packaged-desktop, configured-private-self-host | 583, 600, 633, 634 |
| Per-actor inbox, mentions and reminder occurrences | P2 | `crates/solace-storage` | local-browser, configured-private-self-host, separately-approved-notification-transport | 584, 585, 586, 587, 595, 635, 636 |
| Typed workflows, buttons and recurrence | P2 | `crates/solace-server` | configured-private-self-host | 588, 589, 590, 591, 637, 638 |
| Multi-page migration, hierarchy interchange and print | P1 | `apps/web` | local-browser, configured-private-self-host | 596, 639, 640, 641 |
| Canonical synced fragment references | P2 | `crates/solace-storage` | configured-private-self-host | 597, 598 |
| Scoped external API, webhooks, calendar and mail | P2 | `crates/solace-server` | configured-private-self-host, separately-approved-external-connection | 566, 573, 592, 642, 645, 646 |
| Optional local/provider AI retrieval, chat and autofill | P2 | `crates/solace-server` | local-browser, configured-private-self-host, separately-approved-provider | 567, 568, 569, 643, 644 |
| Optional scoped agent/MCP tools | P2 | `packages/mcp` | separately-approved-agent-host, configured-private-self-host | 570, 574 |
| Separately configured optional operations/deployment profiles | P2 | `infra` | separately-approved-disposable-deployment | 593 |

Every row excludes the optional profile from baseline S5 requirements and
from baseline release support claims. All are candidate-only. The full
matrix records the exact related owners, target class descriptions,
interoperability/loss boundary and independent positive/negative expected
decisions per profile. Independent qualifications may be accepted for a
narrower authorized subset; no result automatically qualifies a different
profile, target, data migration or service configuration.

## Non-interchangeable authorities and portability

* **Document and page:** The [portable format](../contracts/portable-format.md)
  and checked core own admitted document semantics, block IDs and order,
  text/marks and feature/version interpretation. Page IDs/routes, nested
  page hierarchy, backlinks, wiki verification, permissions, retention,
  templates, host layout, databases and workflow state are not another
  canonical editable block tree. Page hierarchy and document ancestry
  must not be confused; a move of one does not automatically move the
  other. Store independent host data and route real document proposals
  through the same checked SDK/core boundary. Content, storage generation,
  revision, local durable acknowledgement and server acknowledgement
  remain distinct.
* **Structured data:** A workspace data source and rows/properties/schema
  are a separate qualified domain. Table/grid, board, calendar, galleries
  and charts are views over authorized canonical row queries, not a
  second row owner. Database calendar is not an external calendar
  connector. Relation/rollup/formula/task dependencies need a bounded
  typed system, not executable input, arbitrary code evaluation, or
  inferred permissions from a derived aggregate.
* **Lifecycle, review and collaboration:** Committed page checkpoint
  history is distinct from an active editor's undo history; a restore is
  an authorized new commit. Review discussions and suggested edits are
  scoped data; a proposal needs a separately authorized checked current
  transaction before becoming content. Deleted/unavailable anchors
  remain explicitly unresolved, not silently rebound. Presence is
  ephemeral, not access/durability/accepted content or multi-peer proof.
  See [storage authority](storage-authority.md) and
  [synchronization scope](synchronization-scope.md). Selective offline
  availability means independently verified page/revision/asset closure,
  not all related records or replayed stale authorization.
* **Sharing, publication and operator control:** [Server authority](self-host-service-authority.md)
  remains default private and scoped. Membership, current resource
  capabilities, content protection and revocation apply at every access
  path, including query results/counts, linked data, export, cached
  assets/history and sync. Publication is separately opted-in, previewed
  exact allowed source/descendant/asset scope and policy version, with
  revocation. Enterprise identity, audit forwarding, external notification
  transports, integrations and deployments remain separate options.
* **Workflows and assistance:** Typed bounded workflows, manual buttons,
  reminders, recurrence and external connectors require explicit current
  actor scope and selected capabilities, idempotency/cancellation and
  explicit data destinations. External calendar/mail do not inherit
  permission from local calendars/inbox. Assistance may be locally
  read-only or separately approved provider egress, never automatic
  account enrollment or access to document content. The optional
  [MCP boundary](../mcp-sdk-boundary.md) uses reviewed host-injected
  domain authority with read/search/preview separate from approved
  checked writes; protocol, transport, credential lifecycle and external
  consent decisions remain separately tracked in #83 and related
  tickets. Content and generated operations are untrusted input, not
  authority. No provider, account, credential or endpoint selected here.

The versioned portable document envelope intentionally does not contain
workspace/tenant routes, page lifecycle, row schemas, ACLs, credentials,
history or sync/automation service state. A single-document export is
not a full workspace backup, publication, complete offline inventory or
authorization export. A future structured data/hierarchy/metadata
transfer needs its own bounded versioned grammar and explicit identity,
asset closure and compatibility policy. Do not add fields to portable v1
implicitly. Preserve exact original bytes on unsupported or pending
import; do not drop required/opaque data, overwrite unrelated pages,
guess identity mapping or silently downgrade versions. Any deliberate
understood loss requires exact preview/report and separate authorized
acceptance under the [migration contract](../contracts/codec-migration.md).
The per-profile loss rules distinguish Markdown/HTML/CSV and print/PDF
from full-fidelity editable transfer. Other format/provider migration and
competitor claims need separate review and actual evidence, not inclusion
by analogy.

## Admission and independent acceptance

1. Owner selects the particular profile and narrow target configuration,
   with actor/resource scope, permitted data, dependency graph, and
   interoperability/failure policy. Use the actual hard prerequisites
   and approved authority boundaries. Do not implement all sibling
   profiles simply because one is selected.
2. Independently review candidate source/actual artifacts, expected
   synthetic data and boundary, explicit positive and negative cases.
   Validate bounded data, exact revisions and preservation/refusal before
   authority accepts changes; use actual local browser, configured
   deployment, real packaged desktop or otherwise explicitly approved
   exact protocol/provider target separately. Pin versions/configuration
   when the target is admitted rather than inventing a version floor now.
3. Observe only the exact selected operation/failure in its real target,
   capturing exact code/artifact, source, fixture/procedure and receipt.
   A design review, synthetic expected bank, UI shell, mock login,
   simulator, local unit test or another platform is not a substitute
   for actual required support and authorization/recovery evidence.
4. Independent reviewer records exact criterion/target, evidence and
   missing or stale predecessor as specified in the existing
   [target matrix](../../quality/target-matrix.md) and
   [acceptance gates](../../project/management/delivery/acceptance-gates.md).
   Hold on any dispute, missing observation, data-loss, security/privacy
   or recovery risk. The owner explicitly accepts the narrowly verified
   capability or review exclusion; SQA-S8 is a separate gate. Release
   approval and actual artifact distribution are still separate.

## Baseline scope is not an optional-profile wishlist

The existing [milestone policy](../../project/management/planning/milestones.md)
and S5 target table remain unchanged: S5.1 integrated independent consumer,
S5.2 compatibility, S5.3 provenance/licenses and accepted scope; S5.C1 is
conditional on independently approved TONY integration, with the existing
exclusion/Hold policy otherwise. No optional profile in this decision is a
new required S5 criterion, required release dependency, support claim or
permission to waive any existing required row. The current mandatory gates
are not rewritten, loosened, satisfied or passed by an ownership decision.
The root/package lock and prior workspace source/evidence remain intact.

The fixture includes an untouched baseline review projection, not a support
catalog. For the required negative decision contrast, make separate
disposable in-memory copies and propose adding:

* an invented supported/mandatory database feature and profile
  `typed-data-source`;
* an invented supported/mandatory public publication feature and profile
  `publication`.

Both must be judged **Hold**: an unapproved support claim and an invented S5
prerequisite. The public publication claim additionally violates the
default-private, explicitly approved scope. Do not modify the original
fixture, gate criteria, durable baseline data, issue dependency graph or
project board. The matrix contains the literal proposed copy mutations and
expected reasons to let an independent reviewer perform the contrast.
This is decision-level scope checking, not a runtime validator or product
negative test. Record actual review disposition separately; all feature
runtime cases remain Not run.

## Owner performed decision-scope contrast

Read the exact original matrix and the pinned baseline from the reviewed
Git source. Compare every file's byte count and SHA-256 against the
fixture; independently extract the four existing S5 IDs from the actual
criterion table. Check unique profile IDs, complete issue membership
#529–646 exactly once, the concrete direct #82 follow-ons (with #820
separate), finite known target classes, owner/scope/loss and positive/
negative expectation present in each candidate row, no current support
and no S5 additions. Read the existing local-only and default-private
authority boundaries. This is a read-only owner review, not an actual
profile implementation or a validator introduced to the product.

For each negative, deep-copy only the untouched baseline projection,
apply that fixture row's literal `copyMutations`, compare against the
actual original baseline, and check the referenced profile remains
candidate-only with empty current support and excluded from S5; for the
public case check default-private and explicit scope. The copies were
not saved and the original matrix and all baseline source identities
were rechecked. Actual recorded decision-scope outcomes:

| Check | Owner observed result |
| --- | --- |
| Exact baseline/coverage | 24 distinct profiles, 118 concrete task IDs each once, 19 exact baseline pins, four existing S5 criterion IDs unchanged; current optional supported targets 0 and runtime Not run. |
| Fictitious database support/mandatory claim | Hold: unapproved support claim; invented S5 prerequisite; exact baseline unchanged. |
| Fictitious public publication support/mandatory claim | Hold: unapproved support claim; invented S5 prerequisite; wrong default-private/scoped publication boundary; exact baseline unchanged. |
| Unchanged originals and links | Disposable copies only; original matrix byte-identical, all 19 accepted source pins unchanged and 18 relative documentation links resolve. |

This observed desk/static scope comparison deliberately leaves the
synthetic expected-only fixture's `Not run` runtime statuses intact.
Independent decision review and owner's scope disposition must still
be recorded separately; no actual workspace, database, network service,
provider, product deployment or release was exercised.

## Exact reviewed baseline and fixture

Reviewed normal main `53f9e71844c07583fb8cddf4338d4c07bfdd5bf7`,
tree `69942ec43ef29706e928257d2a795e96a8604f6b`. The source is pinned by exact
SHA-256, with unchanged original scope/gates and lock identities. The
original synthetic matrix is 57302 bytes,
SHA-256 `069ea00a8a4064d67717544ded8342d9891efb39eddd692859b2b05d4ab682bb`.

| Accepted anchor | SHA-256 |
| --- | --- |
| `docs/architecture/decisions/workspace-product-scope.md` | `dc32c024969e95f1cf1da49d95edf99804479794caa9aa0d27ca3830bc6fedd1` |
| `tests/fixtures/workspace/local-journey.json` | `1c748096f12b5a9d4c7e36691fcf8be8d57bb417181413ed9b0d1590e29a242a` |
| `docs/architecture/workspace-and-sync.md` | `d785370c788d0606e804211f56c641147349aa1fc2e0e21d571a1070222af69d` |
| `docs/product/vision.md` | `e3b52ab40e78c9e4a5712c5d54f215dc64412fdbb38decae026665ef7cfc70d5` |
| `docs/architecture/decisions/workspace-boundaries.md` | `e88f24225bf401c11944c4b6641ab94fefe9ba372580d911993b1a68a8fa7ae8` |
| `docs/architecture/contracts/portable-format.md` | `30436c46233b162e5c8d470c920c2a9718e0cc26459ec5623b38adde373b6e1d` |
| `docs/architecture/contracts/codec-migration.md` | `7fac0097418c757db7c9cee18bae294f954651f9add28a68821c89e1e435b1e3` |
| `docs/architecture/decisions/storage-authority.md` | `1188cae2011bcdfc2e5cdfb08fbd657635c940af05ba3a66579396598fff7edc` |
| `docs/architecture/decisions/synchronization-scope.md` | `bce3d90af47a6cce615f0f9700321a5143d741be014c9502507018a49f72ae58` |
| `docs/architecture/decisions/self-host-service-authority.md` | `eb8ac46c8c5908780d65d61e1bf42073c5b7d7d64011619d502bec6ed94baca2` |
| `docs/project/management/delivery/acceptance-gates.md` | `7763406a5f14180cc001d1465fca8bafc161d314ce80eeb2c8e3c417b3309ee1` |
| `docs/project/management/planning/milestones.md` | `2bf385d2f99fa8d6ca9144dda65cc47d48e1172e0f51c023587db7b0e19d88e0` |
| `docs/quality/target-matrix.md` | `30dbde6e39948ad06051631a32376998bdbc23c78f449f8ac0afb91faf4bcbbe` |
| `docs/standards/claim-status.md` | `119fac26fb4f1a7507726fc41cb8f432a04ccf94a627f531d6836a92d33985df` |
| `docs/architecture/mcp-sdk-boundary.md` | `6f79069cb02a8ff6044a4c21e76ee9401f4bbe584c4a29753032378268383bdb` |
| `package.json` | `b62eedfeae0c0d2e07451f95c03d032855b1f6277f70fedeab037d93dba2e454` |
| `bun.lock` | `cb1ddba46aaff304d3dbb3745d46a9c77dce05c45f6169c374927a7935912934` |
| `Cargo.toml` | `ab967e4171c6210fd2047e963292946ed910f9edcb5e3839f24263801033c46d` |
| `Cargo.lock` | `c24bade51d1e32018bf4493ce0e9be1c0fd07d5997799660869ac2b8c4fc9ef6` |

Independent review and owner decision belong to the issue / PR evidence.
No candidate runtime, supported target, new baseline criterion, package,
server, database, model, protocol, deployment or release follows from
this decision. See [documentation claim status](../../standards/claim-status.md).
