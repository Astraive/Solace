# Issue structure

Use `[ID] Verb + observable result` after triage, e.g. **[CORE-001] Replay a transaction fixture identically in native and browser WASM targets**. This is an example, not an allocated ticket. Search by ID and outcome, assign the next unused workstream ID, and link the canonical issue after creation. Do not recycle IDs or predict GitHub issue numbers. Contributors can file without a stable ID.

| Section | What to record |
| --- | --- |
| Metadata | Stable ID, owning area, parent, phase, kind, work type, priority and reason, size and affected targets. |
| Outcome and source | The observable change or decision and the requirement, verified report, or design section behind it. |
| Scope and limits | Affected public APIs, formats, state, and compatibility; explicit non-goals. |
| Acceptance criteria | Checkboxes with a testable result per target, plus relevant negative, cancellation, and recovery cases. |
| Verification plan | Fixture, revision, commands, target, expected result, environment limitations, and cleanup. |
| Relationships | Hard prerequisites, unblocks, and other context separately; use “none” when checked. |
| Evidence | PR, exact revision, criterion results, reviewer, residual gaps. Leave an unexecuted test “Not run.” |

For a bug, include the last known good version/revision when known, reproduction, expected and actual behavior, frequency, OS/browser/device, and sanitized evidence. Keep private documents, access credentials, and vulnerabilities out of public reports; use the [security policy](../../../../SECURITY.md). Use the [gate decision record](../delivery/acceptance-gates.md) for phase sign-off.
