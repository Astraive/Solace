# Project fields

Use native Title, Repository, Assignees, Labels, Milestone, and parent/sub-issue fields where available. The issue owns labels, assignment and milestone; the board reflects them.

| Field | Representation and source |
| --- | --- |
| Status | Backlog, Ready, In Progress, In Review, Blocked, Done; see [lifecycle](../issues/issue-lifecycle.md). |
| Priority, Size | Single select from exact `priority:` and `size:` labels. |
| Work type, Kind, Area | Single select from corresponding label families; one value per family. |
| Platform | All applicable `platform:` labels. Keep native label representation if a multi-select project field is unavailable. |
| Phase | S0–S5 from the native milestone; use no fake date or release version. |
| Blocked | Yes/No reconciled with specific unmet prerequisite and current status. |
| Effort | Remaining person-days; leave unknown blank. |
| Target release | Optional for approved release planning; not a tag. |
| Start, Target | Approved dates only. |

Use [field options](../../../../.github/project-management/project.json) as a desired mapping; avoid shadowing native fields. Validate one atomic task and one gate against actual issue metadata when applied.
