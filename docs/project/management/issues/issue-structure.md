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

## Worked example: one contract decision

Illustrative only; this is not an allocated issue or a passing runtime check.

**[CORE-001] Define portable transaction rejection semantics**

- **Metadata:** Solace, S0, foundation parent not yet published; task/research, P1 (portable semantics affect every adapter), M, engine, browser + desktop; unassigned.
- **Source:** [document engine](../../../architecture/document-engine.md). Specify atomic operations and explicit failure handling.
- **Scope:** agree what happens to document and history if an edit range is rejected; exclude implementation and claims of browser or device parity.
- **Acceptance:** a reviewed contract states valid/rejected operations, unchanged-state invariants, and a negative fixture with expected portable observations.
- **Verification:** inspect the proposed fixture and expected observations independently; the approved record can accept the decision, but a runtime test remains Not run.
- **Relationships:** prerequisite input is the agreed portable document model; unblocks the relevant S1 implementation. If no issue exists for an input, say unpublished instead of inventing a URL.
- **Evidence:** pending decision. No executed fixture or device claim.

For each real issue, distinguish its stable ID from its GitHub-assigned number. Include a [verification receipt](../delivery/verification-receipts.md) for observable implementation claims; do not use this example as evidence.
