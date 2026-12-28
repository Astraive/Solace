# Verification receipts

A receipt describes one observed criterion on an identified revision, artifact and target. It is not the [acceptance gate](acceptance-gates.md) or release approval. A clean build does not prove an edit round trip; an emulator does not prove device performance.

This is a proposed receipt contract. No editor-specific schema validator or harness exists at the bootstrap stage; introduce and test those tools separately.

```text
Issue and criterion:
Commit / artifact version and digest:
Target ID and modality (native, browser, simulator, real device, deployment):
Hardware, OS / browser, toolchain, build mode:
Fixture ID and digest, procedure revision, exact commands and configuration:
Expected result:
Observed result / raw measurements:
Run status: Pass | Fail | Not run | Not applicable
Reason, limitations and UTC capture time:
Evidence pointer and digest where applicable:
Independent reviewer disposition, supporting link and follow-up:
```

- Record the source and procedure commits/digests and exact artifact identity. A Pass/Fail on a fixture, binary or exported package requires identifying the bytes used. A missing artifact required for the run is Not run.
- Record the actual observation, target mode, evidence pointer and limitations. Not run and Not applicable require a reason; the latter requires a reviewed scope exclusion.
- A separate receipt is needed for each exact subject, configuration and target, or matrix rows that carry those identities. Copying another target's result or a pre-change receipt does not qualify a new run.
- Reviewer or owner decisions remain separate from observations. A reviewer checks both the evidence and the scope rather than merely validating field presence.

## Read an interaction trace

A proposed replay harness will record the ordered input, transaction outcome and post-edit observable state; the applicable editor surface records expected text, formatting, caret, focus and rendered frame. For an IME run it must distinguish composition update, commit and cancellation; for sync it must distinguish acknowledged and pending changes.

| Capture outcome | Meaning |
| --- | --- |
| Complete | The expected trace ran, reached its named end and produced an observable result. Only a complete, correct run can support a Pass. |
| Failed | Requirement, state or trace mismatched (including corruption or lost edits after acknowledgement). |
| Incomplete | Capture ended unexpectedly, or response/state is absent. Cannot establish a passing interaction. |
| Blocked | Required fixture or target is missing, or recorded identity and scope cannot be verified. |

An editor test may report an intentional negative result as correctly refused, if that is the expected behavior and was actually observed. A successful build, mock adapter or synthetic receipt is not proof of actual editor execution.

## Compare performance receipts

For benchmark claims name the workload and selection pattern, document size, sample count, percentiles, cold/warm setup, comparable baseline revision, input-to-paint versus engine time, memory method, dropped frames and hardware. Use the [benchmark guide](../../../guides/benchmarking.md) for comparable workloads and the [fixture policy](editor-fixtures.md) for admitted inputs. Separate smoke runs, comparative latency and real mobile-device results.

## Validate and reproduce

For repository-only changes, existing [contributor preflight](../../../guides/contributor-preflight.md) commands check the actual documentation/config/hook scope; mark editor runtime and benchmark checks Not applicable.

Future schema validation should check receipt shape and identity consistency; exit or classification is not independent attestation that evidence is genuine or correct. A separately repeatable synthetic trace can check that known expected evidence passes and altered or incomplete evidence fails. It must not be reported as a product runtime benchmark. Keep verification local and sanitize evidence before sharing.
