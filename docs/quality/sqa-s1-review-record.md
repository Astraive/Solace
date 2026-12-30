# SQA-S1: portable engine and WASM verification

**Decision: Accepted for named S1 synthetic scope (delegated project-owner
disposition).** All 55 required predecessor evidence records and all 12
mandatory criterion × declared-target rows have actual scoped independent
review dispositions. Final operational acceptance and issue closure require
independent exact final packet readback and normal integration. [SQA-S1 #160](https://github.com/Astraive/Solace/issues/160)
is an independent phase decision, not implementation acceptance, a public
API guarantee or a release. The exact proposed candidate was accepted main
`2070485c1e39ce8d73248817d8c309e0bc7d9ea9` (tree
`df492faa6c892b0e747a278cded27b891d86f110`), normal merge
[PR918](https://github.com/Astraive/Solace/pull/918), following
QA-008 `1878c20d0cce30423867b644c8ad3e6c5d96efc1`. All actual
runtime evidence below refers to that exact source, not to a later
gate-documentation commit.

## Agreed verification scope

The four mandatory [S1 criterion rows](target-matrix.md#required-evidence-by-phase)
are expanded to native Rust debug, native Rust optimized, and a **separately
emitted sealed synthetic verification-only real sandboxed browser WASM**
configuration, on the same registered original synthetic
`wasm010-core026-portable-history@1` fixture. Both native and browser runs
use the real projected-session/shared core authority, including guarded
history replay. The browser sealed artifact is off-default and runs a
no-argument fixed synthetic procedure; it does not allow arbitrary caller
documents, commands, handles, raw memory, or general public history
authority. Ordinary uninstrumented ABI5 is a distinct actual emitted
artifact, separately observed on the nine comparable prefix rows and the
targeted exchange/lifetime regression controls. Ordinary ABI5 has no
public undo/redo API and the gate must not infer its history from text,
compact records, revisions or a sealed run.

The independently reviewed original native CORE-026 oracle starts at
revision 7; the portable fixture starts a new actual lineage at revision 0.
Only the independent expected table translates revision labels, not a
runtime receipt.

### Targets and artifacts

| Target | Actual separate selected configuration | Actual scoped result and identity |
| --- | --- | --- |
| Native debug | Linux x86_64, Rust/Cargo 1.101.0, `x86_64-unknown-linux-gnu`, feature `parity-verification`, actual opt level 0 | Owning fixed test 1/1, 21 actual rows; executable 21,395,576 bytes SHA-256 `49da698b691ac17a2fae1a72e5deddf521e7387be814349ca97968de6be7f7f7` |
| Native optimized | Same pinned native target, feature `parity-verification`, actual opt level 3 | Separate actual 1/1, 21 rows; executable 2,004,240 bytes SHA-256 `04aadc11a2431f8c29ddb530c76b5fb73ca4a330e5a4859a7aa9fdbbc8957d17` |
| Real browser sealed | `wasm010-sealed-parity-fixture-v1`, optimized wasm32, sealed feature `parity-verification` only; actual sandboxed Chromium 156.0.8078.159, Playwright 1.62.0 on Linux x86_64, local allowlisted harness requests | Actual sealed fixture 21 rows, no page/console errors. Pair `01a36f4be3293297d3b3b1cc7973cfb72cf166e09d779ab5cecd7b5bb06fe7d6`, wasm module 770,316 bytes SHA-256 `80520f03c731c0025812eb9be9818852978b85f2c3bb443244679d8a26c8a4a6` |
| Real browser ordinary ABI5 (supplemental overlap/risk control) | `wasm007-explicit-exchange-v1`, optimized wasm32, neither verification feature; same named actual browser | 9 comparable ordinary observable rows; separate 6 exchange cases and 1 buffer-lifetime case; pair `66569034ffa79b2fb23c68e2d0247f8943419ed66fa1c199ed2e0eed68b26dc1`, wasm module 682,792 bytes SHA-256 `9e644c693cd24cfa44acbddf135ce2b690801cb535ecf4a370f336fad8a91b36` |

Bun 1.5.0+9749a871a and wasm-bindgen 0.2.131 are pinned. Both browser
producer receipts separately verify the 54 wasm32 target standard library
files, all 20 locked archive identities, eight output roles per build,
the exact manifest and approved build record. Both producer receipts
correctly record browser runtime **Not run**; runtime evidence is supplied
by the separate real-browser procedure. The underlying host is a shared
Linux x86_64 environment (AMD EPYC 9V74, nine exposed logical CPUs;
10,206,448 kB host memory), not dedicated or representative device hardware.
There is no OS keyboard, IME, renderer, accessibility or physical device
observation. Neither ordinary nor sealed gate artifact uses the separate
`boundary-cost-verification` measurement profile.

## Mandatory criterion × target observations

Each statement refers to the genuinely captured same sealed procedure on
the three exact target configurations above. The independent comparison
receipt, full raw state/selection and typed specialized replay observation
are recorded together; the ordinary artifact's distinct partial scope is
not substituted for a mandatory sealed history row.

| Criterion | Native debug | Native optimized | Real browser sealed | Exact observed checkpoints |
| --- | --- | --- | --- | --- |
| S1.1 — Valid transactions | Pass observed | Pass observed | Pass observed | Actual nested insert at r1, subtree move at r2, replace and format at r3, delete at r10, and divergent property edit at r12; canonical output, stable IDs/order, marks, actual mapped selection and real compact result compared at each boundary. |
| S1.2 — Rejected edits | Pass observed | Pass observed | Pass observed | Late staged duplicate op1, cycle, stale input and retained-redo duplicate each refused with expected typed finite diagnostics, unchanged prior document/revision/history/queues/selection. Actual legal NoChange and empty-history controls separate. |
| S1.3 — Undo/redo | Pass observed | Pass observed | Pass observed | Seven actual bounded owner replay operations at r4–9 and r11; exact historical selection restore (including unresolved deletion), identity retirement, same logical retained-group transfer, charge and queue/state compared. Each specialized compact-unavailable result requires real capture/adoption rather than a fabricated ordinary delta. |
| S1.4 — Portable exchange | Pass observed | Pass observed | Pass observed | Actual final known canonical export r12, explicit preview and fresh distinct imported lineage at r0 with empty history, identical supported model and original unchanged; incompatible source v2 refuses with no pending acceptance/adoption. |

The current actual 21 steps include five ordinary Changed, seven replay,
four rejected, two empty history, and three NoChange; observed successor
revision 12. Shared QA007 covers 14 representable rows; seven specialized
history rows use the explicit typed companion, not invented ordinary
operations. The separately captured 209,055-byte raw results of **all
three actual target executions** have exact SHA-256
`b791c96a7ab58930db296ac109fabece685dbeaeff93816809738c1064c85d21`.
Their bytes also happen to equal the accepted historical #136 observation;
this is corroboration, **not** reattribution to current source. The
ordinary actual 57,087-byte raw result SHA-256
`074c447f77d873ac5a212b2b1ef5c9c82b7c7018ead29925b234682b0e953da9`
is independently captured from the freshly emitted different ABI5 artifact.

Representative independent QA-008 review rechecks the real
`replace-and-format` (r2→r3, P3 `solar wind`, sparse runs 0–6 emphasis
and 6–10 bold+emphasis, backward anchor byte/UTF-16/EGC 10 Before and
focus 0 After, actual group charge 868→1605, compact 282 bytes) and
`failed-staged-duplicate` (index 1
`invalid-target/duplicate-block-id`, r3 retained, full prior state exact).
The entire fixed owning fixture executes; the selected reviewer comparison
does not claim only two engine operations or implement a replacement reducer.

Current ordinary ABI5 observes only comparable command, response, document,
selection and diagnostic fields on the nine-step prefix. The six separate
exchange observations on that **same current ordinary artifact** cover
canonical export/reimport, gap/stale capture adoption, unsupported,
canceled and foreign admission, multipart chunks, sticky accepted
recovery and mismatched profile. The same ordinary pair's actual lifetime
procedure observes natural same-module memory extent 34→151 pages and
owned historic patch/snapshot/export bytes through edit, close/reopen and
teardown; detached caller input refuses without corrupting actual
authority. No public borrowed-memory API, device memory capacity, or
general ordinary product history qualification follows.

## Historical predecessor ledger and revision impact

[Exact predecessor ledger](sqa-s1-predecessors-v1.json) records all
55 live direct prerequisite issues closed/completed, the 55 corresponding
actual main normal merges and second-parent reviewed topics and exact
trees, prior review links and scoped verification (not merely closed flags).
Its path inventory records all 741 affected path occurrences at review
and at candidate source; 163 occurrences changed through subsequent
reviewed ticket integration, mapped to 51 distinct exact last accepted
source-path revisions and owning PRs in the ledger. FND-003 PR863's contributor-preflight
document at the normal combined tree also retains the independently
accepted FND-004 Bun section; the other reviewed affected topic/merge path
bytes are exact. The separate REL correction PR904 is not an extra
backlog prerequisite. The earlier source receipts are independently
accepted only for their recorded modalities, not asserted to have been
executed at 2070485c. The read-only checker recomputes the historical
normal merge parents, tree and per-ticket deterministic source inventory
from actual Git objects. The external GitHub closure/PR evidence is an
observed snapshot; the local checker cannot establish current live issue
state. Recheck it before decision.

Historical #136 measured source was `4cdcdc5787c68f4ed15504b4af7ad1a7eb1c87f5`
(tree `09e2a1868b43c129225b48bcab9e09d92cf8c5e0`, hosted equivalent
`ef14305b2a111efb34cb5ff3c6fd6e9389869204`). #137 adds separate
independent review/evidence, not new product code. #138 adds the off-default
boundary measurement profile and changes shared WASM owner-call expression
wrapping and producer/verifier scripts; the normal feature-absent macro
keeps the original operation. Core/codec/QA test-kit, sealed owner fixture
and existing ordinary wrapper semantics and root locks were preserved.
However, current binaries/modules/build pairs differ from earlier ones.
The actual final-candidate recheck above builds both fresh modules and both
native profiles instead of relabeling earlier results. Earlier ABI1–4
runtime receipts remain accepted for their historical individual profile
identities and are not current runtime Pass rows.

The exact #138 descriptive [measurement evidence](../../benchmarks/wasm/results/matched-boundary-v1/README.md)
retains 720 formal actual attempts/360 matched pairs (12×30), separate
36 correctness-equivalence attempts and full raw archives, on measured
source `78a4fc94aa42f95435681f839745e092b0b2efc7`, not this candidate.
No retiming is claimed on later disjoint evidence additions; no timing,
pure JavaScript, comparative speed or SLO claim is inferred from semantic
tests. Likewise historical native CORE-028/029 and CODEC-010 timing and
unique native-only corpus/history/limit receipts are retained at their own
reviewed source, not rerun or repurposed as WASM parity. Synthetic legacy
migration/loss is test-only and native; production registry remains
v1-only. Native opaque guarding/preservation is distinct from ordinary
browser known-only import; no opaque browser editing or automatic
migration is asserted.

Historical contributor/local CI receipt scopes remain separate. Original
[REL-002 hosted failures](https://github.com/Astraive/Solace/pull/902#issuecomment-8173200118)
are retained, alongside [PR904 correction and later actual hosted passes](https://github.com/Astraive/Solace/pull/904#issuecomment-8173795815);
root cause is not established as a general hosted cure. On **current**
accepted PR918, the [separate actual hosted readback](https://github.com/Astraive/Solace/pull/918#issuecomment-8214704288)
records all six PR/main locked lanes successful, native debug 382 and
optimized 383 tests across 58 suites each. Its browser lane builds default
ABI1, **runtime Not run**. This corroborates current locked integration,
not current browser runtime or S1 history. Current static declared graph
with restored pinned Cargo reports four present members, 17 planned
omissions, zero violations; an earlier attempt without pinned Cargo was
recorded Fail/incomplete, not silently called Pass.

## Reproduce and review negative controls

Run the [owning native and real-browser procedure](../../tests/fixtures/wasm/parity-v1/README.md)
from an isolated clean checkout of exact candidate 2070485c, using actual
verified pinned tools and the locked archive cache. Capture each actual
native compiler-artifact record and execute the actual owning native
test separately with both debug and release. The recorded native
procedure is a locked/offline `cargo test --no-run` targeting the owning
`parity_fixture` with `--features parity-verification`, exact compiler
artifact extraction, then the executable's exact single named test with
`--nocapture --test-threads=1`. The actual commands, tool versions and
artifact identities are in the native summary/profile receipts. Use the
same existing fresh separately approved sealed and ordinary producers
and the actual sandboxed `run-parity-browser.py`, not the measurement
artifact or a mocked browser. Reuse the fresh current ordinary pair
for the existing exchange runner and owned-buffer lifetime runner:

```sh
python3 tests/browser/wasm/run-bootstrap-browser.py --scope wasm007-explicit-exchange-v1 \
  --artifact-root "$ORDINARY/dist" --approved-record "$ORDINARY/approved-build-candidate.json" \
  --browser-executable "$BROWSER" --receipt-dir "$ACTUAL_EXCHANGE"
python3 tests/browser/wasm/run-buffer-lifetime-browser.py \
  --artifact-root "$ORDINARY/dist" --approved-record "$ORDINARY/approved-build-candidate.json" \
  --browser-executable "$BROWSER" --receipt-dir "$ACTUAL_LIFETIME"
```

Then independently compare both raw native actuals with the current actual
sealed browser and actual ordinary overlap through the
[QA005/QA007 companion commands](../../tests/editor/wasm010-parity/README.md)
and [QA008 selected review](parity-review.md#reproduce).
Retain each distinct actual producer, native execution and browser receipt.
The exact [qualification inventory](evidence/sqa-s1/qualification-v1.json)
pins the original observed files, including deterministic gzip copies of
the distinct native test stdout and browser raw observations. The
archived producer projections replace only private absolute command paths
with role-relative labels and pin the original producer receipt hash.
No artifact binary or private source/environment path is redistributed.

Use the read-only structural gate checker in an evidence checkout with
the actual candidate Git objects and explicit independently selected full
revision. It validates exact historical path inventories, source/lock,
approved artifact, runtime and packet identities; it cannot execute an
engine, authorize release, independently authenticate arbitrary receipt
strings, or replace the reviewed live GitHub snapshot and owner decision.
A complete audit requires the separate recorded delegated scoped owner
decision; missing or inconsistent decision is Hold, not eligibility
inferred from test output.

```sh
python3 -B scripts/verify-s1-evidence.py \
  --candidate 2070485c1e39ce8d73248817d8c309e0bc7d9ea9 --predecessors-only
python3 -B scripts/verify-s1-evidence.py \
  --candidate 2070485c1e39ce8d73248817d8c309e0bc7d9ea9
```

For the gate's negative requirement, a real prior #136 browser receipt
can still describe byte-identical semantic results, but its source/tree
and pairs are stale for this candidate. Selecting it instead of current
receipt must Hold, as must selecting an absent target receipt. This is
a ledger calibration, not a failed product edit. Actual owning browser
runner controls separately exited 4 Not run for missing approval
(`artifact-missing`) and the ordinary approval substituted for sealed
(`expected-record-shape`), without executing a browser. The actual final static
[checker controls](evidence/sqa-s1/final-checker-controls.json) performed
one complete positive owner-reviewed audit (exit 0) and six independent
Hold controls (exit 4): genuine earlier browser receipt, missing browser
receipt, required criterion-target row omitted, duplicate independent
reviewer, absent explicit scoped owner disposition, and optimized Python.
The negative metadata variants were discarded copies of the exact
owner-reviewed packet, not rewritten product results. The final complete
archived packet was re-audited successfully after the control metadata
addition. A semantic drift calibration changes only a disposable
actual-capture copy, never a submitted runtime observation. Actual companion 14/14 copy controls and
the three selected mark/selection/error-class contrasts passed; the actual
QA005 registry admitted two scoped original/generated records on each of
the three declared targets, and refused altered bytes and unregistered
default browser targets. The accepted uppercase seed retains its exact
manifest-bound source identity, without widening the registry locator
policy. The separate QA009 receipt-validator runtime controls pass 16/16;
the initial unsupported root cross-project `bun test --check` invocation
actually refused TS5097 and is retained (the documented runtime command
and separately scoped checked comparator commands succeeded). These are
calibrations, not additional engine executions. Missing, conflicting, partial or stale
required evidence cannot be waived by a passed comparator, merged change
or earlier green CI.

## Exclusions, residual risks and decision

The scope is the verified synthetic engine and actual declared native plus
sealed real browser runtime, with actual ordinary ABI5 comparable
observations and targeted current transfer/lifetime controls. Public
browser arbitrary undo/redo or history inspection is not exposed; no
browser opaque editing, production historical-version migration, generic
workspace durability/storage, renderer/DOM, typography, accessibility,
IME/OS keyboard, SDK package, third-party consumer, mobile/device,
alternate browser/OS, deployment, multiwriter/collaboration, publication
or release is qualified. Unrun other modalities are Not run, not
automatically Not applicable for future gates. No public feature
or supported-device list is expanded. Existing optional/P3 expansion
issue #159 (QA-025) is outside the required S1 scope, not a silently
dropped mandatory predecessor. S2+ prerequisites remain held until the
independent gate decision and actual normal integration/closure.

The responsible evidence operators are distinct from the three qualified
independent gate review roles. On 2026-12-30 UTC, `qa_matrix` (semantic
comparison), `integration_review` (criteria and predecessors), and
`release_contract` (artifact provenance) each recorded Pass within their
role for the 12 mandatory criterion × declared-target identities at exact
candidate 2070485c/tree df492faa. Their actual receipt pointers, reviewed
scope and independent dispositions are recorded in the qualification
inventory. Delegated records through NeerajCodz's GitHub identity identify
technical reviewer roles, not separate human accounts.

**Delegated owner disposition, 2026-12-30 UTC:** Jarvis, acting as the
delegated Solace project orchestrator under Neeraj's ongoing Solace
engineering authorization and explicit broad Solace approval on that date,
accepts this exact scoped S1 synthetic engine-semantic evidence after those
three independent technical reviews. This is not a claim that Neeraj
personally ran or evaluated the artifacts. Acceptance covers only the
three declared actual fixed sealed synthetic target configurations and
S1.1–S1.4, with ordinary ABI5 nine comparable fields/steps and actual
six exchange plus one lifetime cases supplemental, not public history.
The explicit exclusions above are approved for this limited gate, not
any omission of the four mandatory rows or future target requirements.
No release, publication of a registry artifact, deployment, general
performance/security/platform support, or unrelated optional expansion
is authorized. The separate recorded delegated decision is necessary;
neither a merged PR nor a successful structural checker provides it.
Recheck affected targets when source, fixture, scope, producer, artifact,
runtime or a required predecessor changes, and Hold until that recheck
is independently admitted. Final normal gate evidence integration and
fresh closure verification are required before S2 work.
