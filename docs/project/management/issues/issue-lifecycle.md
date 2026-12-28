# Issue lifecycle

| State | Entry test |
| --- | --- |
| Backlog | A real goal or report exists; ownership, scope, or verification may still need triage. |
| Ready | Stable issue ID, one accountable outcome, scoped acceptance, test plan, and no unmet hard prerequisite. |
| In Progress | An owner starts a focused change and links the working PR or decision record when available. |
| In Review | A reviewable revision and criterion-by-criterion evidence are available. |
| Blocked | A required input, test environment, decision, or dependency is unavailable. Record who can clear it and when to recheck. |
| Done | The linked revision satisfies the applicable issue criteria; no unmet requirement was silently waived. |

A merged PR is an input to verification, not automatic issue or gate acceptance. Close duplicates with a canonical link and withdrawn work with the reason, not a delivery claim. Reopen or file a linked corrective issue when later evidence invalidates acceptance; preserve the prior record. Do not use a Done board move to close issues.

## Verification checkpoint

In Review lasts through independent verification. Record the exact starting and integrated revisions, every criterion, target and receipt, and independent disposition. A decision-only task may be accepted by a durable reviewed record; no product behavior is implied. Enter Done as delivery only when the outcome is integrated/recorded, independent evidence accepted and the actual issue closure read back.

## Exceptions and reversals

- Keep the prior status and last-check time when an item becomes Blocked. Recheck before restoring status, not merely when a prerequisite issue closes.
- A browser smoke might pass while Android IME cancellation remains Not run. If both are required, the broader item stays unfinished; track the remaining target without suppressing the browser result.
- Roadmaps and epics aggregate child scope, not implementation cycles. Do not put a roadmap on the atomic execution queue or count its closure as another feature.
- Preserve unique evidence from duplicates and withdrawn proposals, then close with a non-completion reason. If an accepted criterion regresses, link the failing revision and prior receipt and re-evaluate dependent gates.
