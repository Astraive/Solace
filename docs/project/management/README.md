# Solace project management

Solace plans a shareable editor engine and SDK and a self-hostable workspace built on the same boundary. This guide defines how to propose, build, verify, and accept that work. It does not claim a released SDK, a supported platform, a live GitHub Project, or passing performance results.

| I need to… | Start here |
| --- | --- |
| File and triage a report | [Issue structure](issues/issue-structure.md), [types](issues/issue-types.md), [labels](issues/issue-labels.md) |
| Start work or record a blocker | [Lifecycle](issues/issue-lifecycle.md), [dependencies](issues/issue-dependencies.md) |
| Plan a workstream | [Roadmap and epics](planning/roadmap-and-epics.md), [milestones](planning/milestones.md), [prioritization](planning/prioritization.md) |
| Specify or reconcile the board | [Structure](projects/project-structure.md), [fields](projects/project-fields.md), [views](projects/project-views.md), [automation](projects/project-automation.md) |
| Review and close work | [PR workflow](delivery/pull-request-workflow.md), [acceptance gates](delivery/acceptance-gates.md), [verification receipts](delivery/verification-receipts.md), [evidence handling](delivery/evidence-records.md) |

The issue owns the requirement and acceptance criteria. A focused PR changes the source and links evidence. A distinct gate records whether a phase met its exit criteria. A merged PR or a green board is not proof of an accepted phase or authorization to publish a package.

Start from the [product vision](../../product/vision.md), [architecture overview](../../architecture/overview.md), and [benchmark guide](../../guides/benchmarking.md). Repository configuration in [`.github/project-management/`](../../../.github/project-management/) is desired state only. Do not create duplicate issues, apply remote settings, or publish private logs.
