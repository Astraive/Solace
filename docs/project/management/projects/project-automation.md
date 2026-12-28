# Project automation

These are desired behaviors only. No Action, deployment, credentials, or organization/project setting is installed by this guide.

| Event | Desired behavior |
| --- | --- |
| Issue opened or updated | Add eligible Solace issues by verified URL; backfill existing issues once without duplicates. |
| Item added | Set Backlog only if Status is empty; preserve triaged work. |
| Label or milestone changed | Reconcile mapped [fields](project-fields.md); do not guess missing values. |
| Hard prerequisite appears | Record owner and unblock condition; set Blocked. Recheck before clearing it. |
| PR opened or merged | Link an independently reviewable result and exact revision. Never set Done or close a gate on merge alone. |
| Issue closed or reopened | Reconcile evidence and closure reason; do not count duplicates/withdrawals as delivery. |

When authorized to apply, inspect defaults first; flag any merge-to-Done or status-to-close workflow for explicit review. Repeated reconciliation of identical input must be a no-op. Verify against real intended issues before reporting success; record capability gaps and manual fallback.
