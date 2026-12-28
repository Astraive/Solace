# Project views

These are intended views, not live tabs. Definitions and filter strings are in the [project registry](../../../../.github/project-management/project.json).

| View | Layout / grouping | Purpose |
| --- | --- | --- |
| Master Roadmap | Board by Phase | See roadmap, epics and gates without inventing dates. |
| Development Board | Board by Status | Track independently verifiable tasks. |
| Backlog | Table by Area | Triage missing scope, estimates and evidence. |
| Epics | Table by Phase | Check scope and child breakdowns. |
| Milestones | Roadmap by Milestone | Compare approved date windows; keep an equivalent undated gates view. |
| Critical Path | Table by Phase | Watch unfinished computed path work, not all P0 work. |
| Blocked | Table by Area | Find owners and resume conditions. |
| Quality Gates | Table by Phase | Inspect decisions and target evidence gaps. |
| Repository Work | Table by Milestone | Compare board membership against real repository issue URLs. |

Validate actual filters, sorts, grouping and one expected inclusion/exclusion after saving authorized changes. Use a table fallback when layouts or filters are unsupported. Keep risk and live evidence visible; do not treat a completed rollup as a release decision.

## Validate the views

- Master Roadmap groups roadmap, epics and gates; it is not a release calendar. Keep unassigned phase visible and do not count container cards as delivered features.
- Development Board filters atomic tasks. For editor work, intersect with `area:engine` or `area:web` and a specific platform as needed. Do not use desktop proof for a mobile-only issue.
- Milestones may omit undated gates due to roadmap filtering; Quality Gates must still show them. Do not set invented dates just to display a card.
- Critical Path shows computed `path:critical` work; check P0 independently, since a serious bug need not be on the longest schedule path.
- Repository Work supports comparing actual repository issue URLs to the board, not proving absence by the board alone.

For each authorized saved view, record layout, grouping, sort, filter, a realistic inclusion and exclusion, and the result after reopening. Mark unsupported combinations for manual review; a name or empty filtered view alone is no verification.
