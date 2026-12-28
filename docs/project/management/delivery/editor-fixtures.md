# Editor test fixtures

**Status: proposed test policy.** No editor runtime, benchmark harness, fixture registry, receipt validator, or supported target is established by this document. The repository currently has only its repository-check tools. Add executable editor fixtures in a separately reviewed implementation slice before claiming those checks run.

Editor fixtures calibrate the evidence behind a criterion: deterministic document trees, edit/selection traces, IME composition sequences, independent consumer inputs, loss/recovery scenarios, and comparative workloads. A fixture or a synthetic receipt is not a shipped editor, proof of live deployment, or a real-device benchmark.

## Register the inputs

For future editor fixtures, propose a registry at `tests/editor/fixtures.json` with one immutable entry per fixture revision. The schema remains a decision until implemented. Record:

| Field | Meaning |
| --- | --- |
| ID / revision / class | Stable fixture name and version; generated document, input trace, external reference, or synthetic failure/control. |
| Files and SHA-256 | Repository-relative names, byte sizes and digests; include the generator version/seed and its configuration for generated data. |
| Place and source | Committed, produced beside the run, or provisioned by the runner; origin, exact version, and approved license. |
| Scope and consumer | Requirement, scenario, target, harness and interpretation; what evidence the fixture cannot establish. |
| Disposition and redistribution | Delete or retain after run, with explicit permission before contributing external artifacts. Never register a user's private document, credential, device identifier, or proprietary archive. |

Preserve generated seeds, workload parameters, expected observable behavior and digests. Retain old fixture identifiers so historic receipts still identify the same input. Use a minimal synthetic reproducer for a real bug; if the original cannot be shared, document limitations rather than exposing it.

## Matrix to implement incrementally

| Scenario | Reference case and contrasting case | Required observation and limitation |
| --- | --- | --- |
| Engine and format | Replay well-formed insert, delete, move and undo/redo; reject an invalid range or unsupported format. | Compare resulting canonical document/selection/history and error class; reject without partial mutation. A native result alone says nothing about browser WASM. |
| Native Rust / browser WASM parity | Replay the same deterministic trace against both production paths; introduce a known mismatch in a calibration run. | Compare semantics at every operation boundary and export/reimport. Rust-only or mocked WASM is not browser evidence. |
| DOM, Unicode and IME | Cover grapheme edits, cross-block selection, multiline paste, composition update/commit/cancel and mixed direction text; interrupt or cancel queued edits. | Record observable text, formatting, caret, history, focus and rendered result. Synthetic browser composition alone is not a real OS keyboard run. |
| Mobile and accessibility | Same semantic trace through native iOS and Android editable surfaces; exercise software keyboard, touch selection and assistive navigation on declared real devices. | Separate device, simulator, emulated viewport and screen-reader observations. A platform that was never run is Not run. |
| Performance | Use 1k/10k/50k-block deterministic plain and mixed documents, deep/wide shapes, long text, cold/warm runs and comparable baselines. | Follow [benchmarking](../../../guides/benchmarking.md); record p95 input-to-paint, engine/boundary/serialization costs, startup, memory, dropped frames, and correctness. Do not use an engine-only timer as proof of interaction latency or penalize a baseline with different features. |
| Persistence and sync | Edit and restore disposable workspaces; simulate interrupted writes, offline/reconnect, incompatible updates, concurrent changes and unauthorized access. | Check durable edits, deterministic convergence or explicit conflict, rejected access and retained unrelated data. A mocked backend is not live authorization or recovery evidence. |
| SDK acceptance | Import packaged API in an independent consumer and exercise actual supported edit path; test an incompatible version or invalid input. | Record package/version, public interface and artifacts plus exact browser/native/server target. A source import is not proof of installable packaging. |

## Admission and calibration

1. Verify fixture identity, generator seed/version, digest, licensing and permitted target before running. Refuse changed or unregistered inputs until their provenance is reviewed; report a missing required input as Not run.
2. Run against the production engine or adapter, not a duplicate implementation inside a test. Preserve a reference case and a contrasting negative case; a calibration fixture must intentionally distinguish a real success from a false positive.
3. Separate deterministic correctness outputs from run-specific performance measurements. A benchmark trace must record actual build/dependency/browser/device revisions, configuration and instrumentation, then verify the result, not just throughput.
4. Record target/criterion outcomes using [evidence records](evidence-records.md) and [verification receipts](verification-receipts.md). A digest match validates identity, not correctness. A no-op or interrupted capture must not be a passing edit.
5. Review changed fixtures like source code. Preserve prior bytes or a repeatable generation method; add a new revision instead of silently overwriting one used by existing receipts. Record intended changed scope, expected behavior and affected gates.

Once a registry and validator exist, add local checks for unknown provenance, altered bytes, unsupported target, wrong trace, interrupted observation, and reference/production substitution. The checker itself may conform to the schema without proving actual product behavior.
