# Criterion-by-target verification matrix

**Status: proposed policy ([QA-001](https://github.com/Astraive/Solace/issues/47)).**
This covers S0–S5. Rows describe evidence required to make a future decision;
none is a recorded product Pass, a supported-platform declaration, or
approval to run a deployment or release. Read with the
[milestone policy](../project/management/planning/milestones.md),
[acceptance gates](../project/management/delivery/acceptance-gates.md),
[verification receipts](../project/management/delivery/verification-receipts.md),
and [fixture conventions](fixture-conventions.md).

## What counts as the target

A criterion row is a template. Before a gate review, expand it into one row
for **each** in-scope exact target/configuration; use the criterion ID plus
target ID as the key. Record the source revision, exact artifact/digest,
applicable fixture/procedure revision, build mode and reproducible setup.
Document hardware model/class without publishing unique device identifiers.

| Modality | What it establishes | What it cannot establish |
| --- | --- | --- |
| Decision review | An independent review of a revision-pinned contract, scope, expected cases, or prior evidence. | Runtime behavior or platform support. |
| Native Rust | The compiled native engine on the declared OS/architecture and toolchain. | Actual browser WASM, native-phone surface behavior, or hosted behavior. |
| Real browser | Loaded production WASM, SDK, or editor running in the declared browser build and OS. Record input method and whether an OS IME or assistive tool was actually used. | Another browser, a native phone app, or OS keyboard/assistive behavior when only synthetic events were injected. |
| Real device | Release-mode native iOS or Android adapter on declared physical hardware and OS. | The other platform, a different target configuration, or capabilities beyond observed runs. |
| Simulator/emulator | OS simulator/emulator behavior on a declared host, runtime image, and build. Desktop viewport emulation is a browser configuration, not a native simulator or physical device. | Any physical-device row, including keyboard, touch, frame or memory behavior. |
| Self-host deployment | The actual candidate server, storage and client running in an isolated deployment on disposable data. | Production operations, untested topology, or recovery demonstrated only with a mock. |
| Independent consumer/build | A clean external consumer builds against the exact installable SDK artifact; real-browser or real-device observations are additional separate rows where required. | A source import, successful types alone as editing proof, or publication. |

## Required evidence by phase

Each row is mandatory for its agreed scope unless explicitly marked
supplemental or conditional. Fixture descriptions below are proposed cases,
not registered fixture IDs or a list of executed checks. A decision link in a
row identifies its policy source; the later receipt must pin the exact
reviewed decision or actual fixture revision. The evidence owner column
names an independent reviewer role, to be assigned to a qualified named
person at the gate; it does not assign that person in advance.

| Phase / criterion | Required observation | Modality | Fixture or decision source | Independent evidence owner |
| --- | --- | --- | --- | --- |
| S0.1 | Document/format, transaction, and SDK/engine contracts agree on ownership and expected refusal boundaries. | Decision review | [SQA-S0](https://github.com/Astraive/Solace/issues/84); pinned contract revisions | Engine/SDK reviewer |
| S0.2 | Toolchain, host boundaries and target inventory have owners, exclusions and unresolved decisions recorded. | Decision review | [SQA-S0](https://github.com/Astraive/Solace/issues/84); boundary and toolchain decisions | Architecture reviewer |
| S0.3 | Required matrix rows map to pinned or reproducibly generated reference, negative, and representative benchmark input plans; unknown targets and missing fixture identities remain visible. Pin required fixture inputs and expected behavior before signing off. | Decision review | [SQA-S0](https://github.com/Astraive/Solace/issues/84); matrix, fixture records and benchmark methodology | Quality reviewer |
| S1.1 | Valid insert/delete/move/edit produce matching canonical output at each checkpoint. | Native Rust **and** real browser WASM, separate runs | [SQA-S1](https://github.com/Astraive/Solace/issues/160); same transaction trace on both targets | Engine parity reviewer |
| S1.2 | Invalid edit is refused with the expected error and no partial document, revision, or history change. | Native Rust **and** real browser WASM, separate runs | Same registered rejection/control trace on both targets | Engine parity reviewer |
| S1.3 | Undo/redo produce matching state and history, including selection where the contract specifies it. | Native Rust **and** real browser WASM, separate runs | Same registered edit/history trace on both targets | Engine parity reviewer |
| S1.4 | Portable import/export/reimport preserves supported semantics; incompatible input is explicitly rejected or reported per the contract. | Native Rust **and** real browser WASM, separate runs | Same registered document and format-version pair | Codec/parity reviewer |
| S2.1 | External consumer installs the candidate package and builds against declared exports and types. | Independent consumer/build | [SQA-S2](https://github.com/Astraive/Solace/issues/439); clean project plus built package and compatibility case | SDK consumer reviewer |
| S2.2 | Installed SDK loads in a browser, mounts an editor, edits and renders through the actual path; text, caret and focus match the declared checkpoints. | Real browser | Installed-package smoke case (not monorepo source imports) | Web editor reviewer |
| S2.3 | Composition update/commit/cancel, grapheme editing and cross-block selection have correct document, caret and history outcomes. OS IME claims require actual OS IME evidence; report synthetic traces separately. | Real browser; separate OS IME and synthetic run configurations | Registered Unicode, IME and mixed-direction selection traces | Browser input reviewer |
| S2.4 | Keyboard navigation, focus and accessible name/role/state are observed; named assistive-technology behavior is checked in the actual browser/tool configuration. | Real browser with declared keyboard and assistive setup | Registered navigation and assistive observations | Accessibility reviewer |
| S2.5 | Correct editing at matched workloads, repeatable cold/warm runs and comparable baseline; record p95 input-to-paint, startup, memory and dropped frames separately from engine timing. | Real browser, matched environment and workload | [Benchmark method](../guides/benchmarking.md); pinned workloads, baseline, sample and measurement plan | Performance reviewer |
| S3.1 | Release-build shared-engine edit and native-surface typing, composition, selection and scrolling on each named iOS hardware/OS target. | Real iOS device | [SQA-S3](https://github.com/Astraive/Solace/issues/807); native input/selection/scroll trace and expected results | iOS evidence reviewer |
| S3.2 | Release-build shared-engine edit and native-surface typing, composition, selection and scrolling on each named Android hardware/OS target. | Real Android device | Same native semantic cases, with Android-specific inputs recorded | Android evidence reviewer |
| S3.S1 | Optional preflight observations listed separately; no physical-device coverage asserted. | Simulator/emulator only (supplemental) | Same case where the simulated surface affords it; note differences | Native tooling reviewer |
| S4.1 | Fresh isolated self-host install starts candidate services, persists a real edit and retains the acknowledged state after restart. | Self-host deployment | [SQA-S4](https://github.com/Astraive/Solace/issues/810); clean deployment and durable-edit/restart case | Deployment reviewer |
| S4.2 | Workspace membership and isolation hold; a deny control returns the expected outcome with unrelated workspace data unchanged. | Self-host deployment | Disposable authorized/unauthorized test actors and workspace state | Authorization reviewer |
| S4.3 | Offline edits and reconnect preserve agreed acknowledgement and conflict semantics; record pending versus durable results and rejected incompatibilities. | Self-host deployment with actual client | Disposable reconnect, concurrent-edit and conflict cases in the agreed sync profile | Sync reviewer |
| S4.4 | Restore the candidate's backup into a separate disposable deployment; compare recovered content and workspace isolation to the stated restore point. | Self-host deployment | Pinned seed data, backup and restore procedure; failed-restore contrast | Recovery reviewer |
| S5.1 | An independent consumer reproducibly installs/builds the versioned candidate and the declared supported consumers complete their integration paths. | Independent consumer/build; separate declared runtime verification rows | [SQA-S5](https://github.com/Astraive/Solace/issues/817); package digest, clean install and consumer receipts | Release evidence reviewer |
| S5.2 | Compatibility compares the named candidate and supported versions/interfaces on the relevant targets. | Independent consumer/build and applicable declared runtime receipts | Versioned import/upgrade/format cases and approved compatibility window | Compatibility reviewer |
| S5.3 | Reconcile all applicable gate receipts and verify artifact-to-source provenance, redistribution/license review, accepted exclusions and remaining gaps. | Decision review | Approved support list, artifact inventory, licenses and gate ledger | Provenance/license reviewer |
| S5.C1 | TONY consumes the identified SDK through the independent public boundary and passes the required integration checks **if in approved scope**. Otherwise record an explicit exclusion or Hold. | Independent consumer/build and actual approved TONY host | TONY consumer revision, candidate SDK digest and integration trace | Independent integration reviewer |

At **every** phase entry, check the milestone's prerequisites; before exit,
review each required predecessor's acceptance for the exact revision/scope
and retain its receipt. Missing/stale required predecessor evidence holds the
gate even when a row above has passed. S3 and S4 can proceed independently
when their own prerequisites are met. This matrix does not expand the
approved prerequisites or S5 release authority.

## Exclusions and pending target choices

- **S0:** No editor, platform, benchmark or support result follows from a
  design review. Treat decisions and fixture pins that are still missing as
  held rather than completed.
- **S1–S2:** Exact native triples, browser/OS versions, OS input methods,
  assistive tools, and comparable benchmark environments are to be pinned.
  A missing required target is held; browser coverage is not inferred from
  headless unit tests, a second viewport, or a native-only run.
- **S3:** The device list, OS floors and release configuration are pending.
  Simulator-only runs go in supplemental rows; browser viewport checks
  remain browser evidence. A required physical target without a device is
  Not run and holds acceptance. Neither an Android pass nor a simulated
  iPhone can satisfy the iOS requirement.
- **S4:** Declare the deployment topology, client, authorization, data
  durability and sync profile before execution. Additional topology,
  scale, or collaboration beyond the agreed profile is not qualified here.
  A mock, demo login, or production workspace is outside this fixture scope.
- **S5:** Package names/versions, compatibility windows, support set and TONY
  participation require an approved scope. If TONY or another optional
  target is excluded, record the reviewed exclusion and omit the support
  claim. No publish, rollout or higher phase is approved by this matrix.

## Review, Hold, and targeted recheck

The **responsible maintainer** assembles the matrix, pins candidate
identities, supplies observations and names a follow-up owner for each
gap. The **independent evidence reviewer** for a row must be qualified for
its modality and not the author of the implementation/evidence being
accepted. They verify the actual observation, including a contrasting
case, and record name/date, disposition, exact revision and rationale.
The **project owner** records the accepted or held scope and exclusions
after independent review. Record the roles, do not infer sign-off from a
merge, CI result, or a person's GitHub identity alone.

Use receipt statuses **Pass** for the complete matching observation on the
specified target, **Fail** for a complete conflicting observation,
**Not run** for a missing prerequisite, fixture, artifact or target, and
**Not applicable** only for a reviewed exclusion with justification. An
incomplete capture is non-passing and must be identified as incomplete,
not reported as a success. An unknown target cannot be converted to Not
applicable to avoid the gate. **Hold** is the gate decision, not another
run status: apply it when mandatory evidence is failed, missing, incomplete,
or stale, or a disqualifying safety/recovery risk remains open.

A **targeted recheck** lists affected criterion × target rows and dependent
decisions, what changed (artifact, scope, procedure, fixture, configuration,
or prerequisite), owner, and a specific resume condition. Run only the
affected rows when their independence from unchanged evidence is recorded;
otherwise widen the rerun. Keep previous receipts, mark superseded results
as stale for the new decision, and require independent review before
accepting any affected scope.

## Synthetic review walkthrough

These examples review classifications, not Solace runtime or hardware.

| Review claim | Reviewer disposition |
| --- | --- |
| A complete iOS release-device result with stated hardware/OS, artifact, fixture and observations is mapped to S3.1. | Eligible for independent review **only for that target**; a separate S3.2 Android row is still needed. |
| A desktop browser with an iPhone viewport reports matching rendered text and scrolling; the required physical iOS device is absent. | Reject the claimed S3.1 Pass: the actual modality is real browser with viewport emulation. S3.1 stays Not run and S3 is held for that scope. Recheck S3.1 with a physical iOS device and the pinned release build, input and scrolling observations; never transfer the browser verdict. |
| A native-engine replay matches but browser WASM is missing from the S1 ledger. | Native pass may be reviewed for its own identity; browser row is Not run and S1 is held pending the same-fixture browser recheck. |
| An accepted candidate changes the SDK artifact without a new consumer receipt. | Existing evidence is stale for that artifact. Hold the affected S5 scope, rerun the exact changed-artifact consumer/compatibility rows and review impact on downstream claims. |
