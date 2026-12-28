# Issue types

Use a single **kind** to describe the level in the work breakdown and a single **work type** to describe the outcome. GitHub's native issue type may be available but must not silently replace these fields.

| Kind | Purpose |
| --- | --- |
| Roadmap | Long-lived product scope and phase index, not a delivery counter. |
| Epic | One owning workstream and its independently reviewable child outcomes. |
| Task | One verifiable code, documentation, or decision outcome. |
| Gate | Independent assessment of a phase against explicit criteria. |

Use `type:epic` for roadmap/epic containers and `type:test` for verification gates. Atomic work uses `type:feature`, `type:task`, `type:bug`, `type:enhancement`, `type:chore`, `type:documentation`, `type:test`, `type:research`, `type:security`, `type:refactor`, `type:performance`, or `type:maintenance` as appropriate. Use `type:duplicate` only when closing against a real canonical issue; it does not count as delivered work. Security labels are for public defensive policy, not sensitive vulnerability disclosure.

Research should compare credible alternatives against the same fixture, explain the choice and uncertainty, and link the decision. A proposal or benchmark spike is not proof of product behavior.

## Choose an atomic type

- Research records an unresolved SDK boundary, CRDT or storage decision against explicit comparison criteria. It does not establish a production feature.
- Feature adds a capability, enhancement improves an existing one, and task handles a bounded internal integration. An export encoder and an independent package consumer smoke may need different acceptance criteria.
- Bug includes observable reproduction; performance names the approved budget and comparison workload. A statement that editing is slow without a comparable trace needs triage.
- Test demonstrates an existing requirement; documentation specifies it or explains a workflow. A correctness contract cannot substitute for an actual IME or undo/redo receipt.
- Refactor preserves documented behavior; chore is routine repository maintenance; maintenance preserves an established compatibility or support commitment. Security work may be public defensive hardening, never a private incident report.

A subtask is an ordinary task with one accountable parent. Split work if the contract, implementation, and independent evidence can be accepted separately.
