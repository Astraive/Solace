# Prioritization

| Priority | Use |
| --- | --- |
| P0 | An exit criterion is blocked or there is credible risk of data loss, authorization failure, or inability to edit/recover. |
| P1 | Needed for an agreed phase outcome or a consequential compatibility decision. |
| P2 | Planned improvement with a safe, documented alternative. |
| P3 | Optional refinement outside the current exit scope. |

Estimate the remaining work including review, fixtures, and documentation: S up to one person-day; M over one through three; L over three through five; XL for roadmap/epic containers only. Split larger deliverable tasks. Unknown effort remains blank; elapsed waiting is not person-day effort.

Compute the longest known path over unfinished atomic tasks and gate reviews with *hard prerequisites only*. Reject cycles and flag missing effort before naming a critical path. Use the largest predecessor sum plus the task's remaining effort, retain ties, and recompute after scope/estimate changes. P0 impact is distinct from measured path membership. Report neither as a calendar promise.

An editor-specific example: an observed edit that can silently corrupt an unrelated block is P0; an agreed public format compatibility decision can be P1; a lower-priority visual polish task with a usable alternative is P2 or P3 based on planned exit scope. Do not elevate a task only because another task depends on it. Name the affected target and fallback.

If two independent tasks estimated one and three person-days feed a one-person-day gate review, the known longest chain is four person-days, not five or a four-calendar-day deadline. Keep genuine waiting, missing test hardware, approval and execution constraints as explicit blockers rather than fake effort estimates.
