# SQA-S0: Foundation design evidence and scoped gate record

**Status: Accepted for named S0 design-only scope — 37 predecessor design
receipts, three distinct independent S0 design reviews Pass, and explicit
scoped project-owner approval recorded. Final operational acceptance and
closure require independent verification and normal integration of this
exact evidence record.** Owning issue:
[SQA-S0 #84](https://github.com/Astraive/Solace/issues/84). This is a
phase-specific evidence record, not a change to the general acceptance policy.
It does not approve publishing a package, deploying a service, asserting
platform support, comparing speed, or moving unresolved mandatory product
verification into a fabricated Pass.

## Scope and decision boundary

S0 establishes a coherent document/format and transaction engine, injectable
SDK and platform ownership, reviewed host/storage/identity/synchronization
and future collaboration/MCP boundaries, candidate target inventory and
representative exact reference, rejection and benchmark input **plans**. It
agrees what subsequent phases must build and demonstrate. A Rust/Cargo/Bun
workspace, actual application, portable codec, loaded WASM/runtime, physical
iOS/Android application, self-host deployment, backup restoration, networked
multiwriter profile, release artifact and performance measurement are not
required to exist in S0 and remain Not run for their future product targets.
Do not impose circular S1 implementation as S0 prerequisite. Every mandatory
S0 decision, fixture identity, expected observation and explicit exclusion
must be reviewed in the combined S0 revision; later actual verification
remains independent. An unavailable future target is not a product Pass.

| Criterion | Independent evidence role | Required S0 decision evidence |
| --- | --- | --- |
| S0.1 | Engine/SDK and codec/semantic contract reviewer | Common document IDs/trees/mark and revision semantics, explicit rejected atomic transitions, tagged offsets, history/deltas, portable compatibility, native/WASM artifacts, host-created SDK/DOM/extension/composed editor ownership and refusal. Check actual integration paths and authority separation across workspace, sync, server and future collaboration/MCP decisions. |
| S0.2 | Architecture and platform/authority reviewer | Approved graph and planned toolchain, separate exact target modes, host responsibility, local vs remote durable authority/recovery/identity, desktop/mobile/private service and later scope boundaries. Candidate artifact/security/credential/route/scale exclusions and follow-up owners stay visible, no implicit provider or production adoption. |
| S0.3 | Quality and provenance reviewer | Exact pinned approved source/fixture identities, compact deterministic input recipe, expected reference and contrasting outcomes, matrix coverage and review receipt/procedure records. Verify missing/stale evidence refuses; no real product, benchmark, target, support or publication claims. |

Three distinct independent Sol review roles must separately inspect eligible
criteria at the exact combined Git revision. Assign distinct reviewers independent of authoring the integrated gate
packet; predecessor contributions require the separately recorded
independent ticket review and cross-role/root corroboration (no self-
certification). Record dated role, evidence link, exact revision,
observations/commands and dispositions. Issue/PR discussion authored
through the authorized NeerajCodz GitHub identity documents delegated review,
not three separate human accounts or direct human sign-off. Merge metadata,
an authored review or a closed issue alone cannot approve this gate.

The user authorized delegated repository work and issue/PR/merge operations.
A project-owner-authorized **delegated S0 design disposition**, when actually
recorded, must identify that scope and evidence rather than imply direct human
approval of an architecture, release, deployment, support statement, or
security/performance claim. Record the owner's delegated/scoped decision
separately under the general policy. If this explicit scope or any required
qualified independent review is absent, maintain Hold; never convert it to
Pass on the basis of merged PR count.

## Evidence records and review procedure

The compact evidence bundle consists of the versioned gate-source and target
matrix `sqa-s0-evidence-v1.json`, reference and contrast source/recipe plan
`sqa-s0-fixture-plan-v1.json`, deterministic semantic input recipe
`generate-s0-benchmark-inputs.py`, and read-only structural/negative review
checker `verify-s0-evidence.py`. The source/target matrix records all 37 live
predecessors, exact current accepted and separately labeled historical merged
/reopened PR topic/normal-merge ancestors on main,
primary accepted path byte identity at the reviewed head and combined
revision, review receipts, dependencies, criterion IDs, actual product
identity (null), explicit conditional/supplemental scopes and every named
candidate criterion × target plan class. Later changes in a referenced path
are identified explicitly; review the exact later accepted patch and
combined byte identity before relying on the earlier review. A review of
unchanged contract bytes still requires integrated boundary review.

For every applicable target-plan class, independently read **all three** S0
criterion rows and mapped fixture families rather than allowing a broad
"all reviewed" box. Keep the following product target modalities distinct:
local and CI toolchain, compiled native engine, WASM build-only, actual
loaded browser WASM, packaged web consumer/browser input, browser
local-only storage, three actual desktop OS/WebView candidates, physical
iOS and Android release artifacts, separate supplemental simulator/emulator,
private single-host actual deployment, optional single-writer reconnect,
separate opt-in local MCP stdio/model-free host, future remote developer
identity/MCP and wider collaboration/scale profile,
independent packed release consumer. Actual targets/artifacts are null, and
all actual runtime observations Not run. Design review can approve an exact
plan without claiming that target was run. Required future actual build and
runtime identities, resource/configuration constraints and fixture/procedure
versions remain follow-ups tied to their owning issues. Optional/supplemental
modality never fills a required physical/production scope.

Run `python3 scripts/generate-s0-benchmark-inputs.py` and
`python3 scripts/verify-s0-evidence.py --repo . --evidence docs/quality/sqa-s0-evidence-v1.json --plan docs/quality/sqa-s0-fixture-plan-v1.json --generator scripts/generate-s0-benchmark-inputs.py`
for the checked design artifact identities.

Use the exact predecessor-integration source revision (before any future
gate-record-only commit) as the base under review. Compare final merge tree
against that revision; if a new source/configuration or fixture change affects
a row, invalidate/reassess it. The record can name that immutable base to
avoid the impossible self-hash of its own contents. A subsequent record-only
commit adds no product functionality and does not invalidate frozen base
contract bytes; verify its limited path allowlist and exact reviewed receipt
contents before integration.

1. Verify #84's live hard predecessors (exact set 37), completed reason,
   corresponding normal main PR, exact reviewed topic head and merge
   ancestry. Fetch the combined revision and compare all pinned source
   byte hashes and tree identity. Confirm later source modifications from
   accepted later focused decisions and explicitly recheck changed sections.
2. Independently trace source/fixture references to exact expected outcomes.
   Read every mandatory reference and negative row; ensure original
   synthetic data/provenance, source path/byte identities and reproduction
   steps are available. No private material, credentials, raw personal data
   or undocumented third-party fixture permission is admitted. Committed
   predecessor fixture plans are design expectations, not runtime fixtures
   automatically registered or executed. Fixture/procedure change requires
   separate revision and re-review.
3. Reproduce six benchmark **semantic input plans**, original synthetic,
   from the included deterministic generator (Python 3 standard library;
   fixed seed 20261228, 1k/10k/50k × plain/rich, stable IDs, tree order, exact
   UTF-8 counts, one expected first edit/caret/revision). Record generator
   byte identity and all six output digests per fixture plan. No generated
   large workload file or actual performance sample is needed in the
   review. QA-003 still requires matched production input, rendering and
   caret/selection correctness, actual presentation/timing calibration,
   cold/warm separated and ≥30 valid reset paired/independent repeats,
   exact target and builds. Rich sample schema is limited to admitted
   group/paragraph/heading + bold: unapproved lists/media require new
   fixture and matched behavior; no fabricated comparing unsupported features.
4. Run the structural identity/negative-review checker against the frozen
   combined repository and both exact record files; observe the deliberate
   `Hold` for missing predecessor, stale digest/revision, omitted required
   target, false product Pass, tampered/duplicate benchmark input and
   missing independent review role. This
   check validates evidence relations and contrast detection, not semantic
   contract correctness or actual application behavior. A reviewer must
   inspect every scoped criterion and target plan, including untested risks;
   a script's PASS does not supply independent review or owner decision.
5. Record each distinct independent role's exact gate-scope dated disposition
   with reviewed source revision, target-plan matrix, commands and supporting
   source/fixture digests. Record actual scoped owner/delegated disposition.
   If a required predecessor, source identity, review, fixture/reference,
   required target/exclusion or required decision remains missing, hold and
   name remaining blockers. Only then can the authorized integrator record
   acceptance for this S0 decision scope and issue closure if appropriate.

## Reproduction, evidence and stop conditions

The exact evidence-source revision and committed input/source checksums are
in the JSON records. Git's topic/normal-merge ancestry, exact blob sizes and
SHA-256, original reference generation, and missing/stale-control checker
observations are desk-check evidence. They do not establish semantic product
parity or a measured durability/recovery/security property. Runtime and
support require the future receipts named by the targets. If a referenced
fixture is changed, missing, incompatible, excluded without review or points
to stale bytes, record Hold. An issue/PR link and an acceptance-count table
without exact source and independent target/criterion review are insufficient.

The independent reviewers must check the following cross-contract risks:
- One accepted Rust model authority and one session/binding owner; no UI,
  extension, adapter, TONY or network layer bypasses validated core edits.
- Exact portable document identity differs from page/scope/revision/fence
  and permission. Unknown optional sidecar remains inert, preserves stable
  association/token/value on known edits when proven, or refuses destructive
  loss. Unknown required semantics are refused, not silently downgraded.
- Working revision, local durable generation, remote durable generation and
  matching receipt remain distinct. Original local draft and source/target
  stores preserved on failure; no implicit shared→local export or remote
  ack based on local save, dropped connection or separate asset store.
- One private server, one current writer and its current scope/grant/epoch.
  Current independently established authorization policy before restoring
  content; old credential cannot regain login, revoked membership cannot
  regain grant, old session/write/transfer context invalidated. Unknown
  authority is not negative receipt, stale data or verified restore.
- Future required broader collaboration profile, routing keys, shared
  identity and MCP scope must satisfy their own accepted design and later
  actual security/topology/authority/performance proof. A private first
  candidate or one PostgreSQL server cannot be represented as qualifying a
  production multi-user/HA/cloud/MCP runtime.
- No physical runtime qualifies another platform, no jsdom qualification of
  browser/OS assistive/IME, no emulator substitution, no unapproved native
  UI dependency, no license/registry/publishing or tested performance claim
  from candidate naming, source import, tool availability or document review.

## Current scoped outcome

The live re-check after the owner-directed dependency-link reconciliation
and closure restoration verified all 37 required predecessor issues closed
completed, including COLLAB-001 #71 PR #860 normal merge
`269a5166b2e4057630d30a9131f5dd11b72fd5ed`. The complete accepted topic
and merge identities and exact frozen integration source bytes are in the
versioned machine record. This is predecessor design acceptance only.

Independent reviewers have completed the three criterion × candidate-target
**design-plan** reviews of the corrected packet at local candidate
`00b2a492c3ecf440752563441d8ced253d0ad449` (tree
`acf2cd205a146bbc8099607f91369cfd3acce361`). The exact pre-disposition
packet evidence, fixture plan and checker digests are preserved in the
machine review record and each actual review comment. These are separate
Sol delegated review roles, not three human signatories, product tests or a
project-owner decision.

| Criterion × target design-plan review | Role disposition and exact receipt |
| --- | --- |
| S0.1, engine/SDK/authority agreement | [Pass, design scope only](https://github.com/Astraive/Solace/issues/84#issuecomment-8147822023) |
| S0.2, architecture/target ownership and exclusions | [Pass, design scope only](https://github.com/Astraive/Solace/issues/84#issuecomment-8147786988) |
| S0.3, reference/negative/benchmark input and provenance plans | [Pass, design scope only](https://github.com/Astraive/Solace/issues/84#issuecomment-8147755017) |

All 19 named target-plan classes and five collaboration subrows were
reviewed for the S0 scope; actual target/artifact/runtime observations
remain null/Not run. Independent reviewers corroborated all 19 later
changed source-pin entries, including the separate reviewed UI/UX process
and docs index link. The structural check reproduced all 37 predecessor
receipts, exact digest/plan coverage, and ten deliberate Hold contrasts
including missing explicit owner approval. No product or benchmark was run.

The owner explicitly selected **“Approve S0 and continue”** on
2026-12-28 at 16:21:41 IST (10:51:41 UTC), for the named S0 design-only
engine, SDK, portable format and ownership contracts, candidate target/
fixture plan, and design-only exclusions at combined predecessor source
`269a5166b2e4057630d30a9131f5dd11b72fd5ed` and corrected reviewed
packet `00b2a492c3ecf440752563441d8ced253d0ad449`. The
[authorized delegated operational receipt](https://github.com/Astraive/Solace/issues/84#issuecomment-8147858489)
records that actual selection and timestamp; it is not a human-authored
GitHub signature. `scopeApprovalExplicit` and the exact named scope/
exclusions are recorded in machine evidence. The earlier deliberately
missing-owner contrast still correctly yields Hold on an isolated copy.

**Accept the S0 design scope only** after this exact evidence record is
independently verified and normally merged to main, and read back the
issue closure. Runtime, benchmarks, platform support, production
collaboration and release remain unverified; no deployment, registry
publication, security/performance/support claim or waiver of later
mandatory product verification is authorized. The future S1–S9 gates
remain separate. The actual required production collaboration profile
cannot be waived by a narrower local/private scope or an optional
provider comparator. This owner decision authorizes progressing to S1
only after S0 is operationally accepted, not declaring S1 or a product
complete.
