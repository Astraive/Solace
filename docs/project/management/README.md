# Solace project management

Solace plans a shareable editor engine and SDK and a self-hostable workspace built on the same boundary. This guide defines how to propose, build, verify, and accept that work. It does not claim a released SDK, a supported platform, a live GitHub Project, or passing performance results.

Start from the [product vision](../../product/vision.md), [architecture overview](../../architecture/overview.md), [benchmark guide](../../guides/benchmarking.md), and [naming conventions](../../standards/naming-conventions.md). Those distinguish requirements from proposed implementations.

## Start with the task

| I need to… | Start here |
| --- | --- |
| File and triage a report | [Issue structure](issues/issue-structure.md), [types](issues/issue-types.md), [labels](issues/issue-labels.md) |
| Start work or record a blocker | [Lifecycle](issues/issue-lifecycle.md), [dependencies](issues/issue-dependencies.md) |
| Plan a workstream | [Roadmap and epics](planning/roadmap-and-epics.md), [milestones](planning/milestones.md), [prioritization](planning/prioritization.md) |
| Specify or reconcile the board | [Structure](projects/project-structure.md), [fields](projects/project-fields.md), [views](projects/project-views.md), [automation](projects/project-automation.md) |
| Review and close work | [PR workflow](delivery/pull-request-workflow.md), [acceptance gates](delivery/acceptance-gates.md), [verification receipts](delivery/verification-receipts.md), [evidence handling](delivery/evidence-records.md), [editor fixtures](delivery/editor-fixtures.md) |

## Which record answers which question?

- Why is a change necessary? Cite the requirement and relevant decision rather than a favored implementation.
- What is accepted? The issue owns a stable ID, scope, criteria and hard blockers. A PR changes the source and links observable evidence for its exact revision.
- Who is working on it? The underlying issue owns the assignment, label, parent and milestone; any project board reflects those records without replacing them.
- Can work progress to the next phase? An independent gate records which scoped criteria and targets passed, what remains unresolved and who authorized the decision.
- Can an artifact be published? Release approval is a distinct decision. A merge, a passed test, or a green board is not authorization to publish an SDK.

Repository configuration in [`.github/project-management/`](../../../.github/project-management/) is desired state only. Do not create duplicate issues, apply remote settings without authorization, or publish private logs. Use the [security policy](../../../SECURITY.md) for private vulnerability reports.
