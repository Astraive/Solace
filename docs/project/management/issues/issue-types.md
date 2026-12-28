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
