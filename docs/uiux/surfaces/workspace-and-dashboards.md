# Workspace, operations and dashboards

For daily-use surfaces, design around a job with real records and a
decision. Distinguish the document editor from the workspace's navigation,
page lifecycle, access and durability concerns. Do not make every
operational screen look like a public landing page.

## Structure the workspace

Use stable navigation and predictable placement of primary actions.
Show the current page/record, active filter, selected row or relevant
scope where it changes what can be done. Preserve selection, scroll and
filters when navigating back or switching views where behavior permits.
Keep private data and authorization out of demo content.

| Operational intent | Preferred presentation |
| --- | --- |
| Find or compare pages, people, records, jobs or versions | Actual list or table with understandable sort, search/filter and selection. Choose columns based on the decision, not available database fields. |
| Inspect one record or resolve an error | Detail panel or route with relevant fields, ownership, applicable state, evidence and next action. |
| Perform a change | Clear named action close to its target, consequences and scope, permission checks, feedback and suitable recovery. |
| See progress or health | Show real status/time/scope, useful progress or count, and where to investigate. Do not imply activity, delivery or success from animation or a static example. |
| Start without records | Explain how to create/import/open the first item; distinguish missing permissions, failure, zero matches and no data yet. |

Choose routes, panels and groups to suit task complexity. Persistent
navigation is good when people switch frequently; a side panel is useful
when it retains context. Do not duplicate labels, statistics, actions or
navigation across decorations solely to fill a layout.

## Data displays

- Lead with the information that drives an action. Summary metrics earn
  their space by revealing a meaningful difference, threshold or trend.
  Do not assume four identical metric cards are useful.
- Give each displayed number a unit, denominator/period where meaningful,
  timestamp or freshness, and a trustworthy source. Filters must update
  related totals and data consistently; confirm the resulting view.
- Select charts for the intended comparison. Use actual scoped data or a
  plainly labeled synthetic dataset, with understandable axis, units,
  legend when needed, and accessible equivalent information. Show
  comparison and missingness honestly; a decorative chart or placeholder
  statistic is not evidence.
- Keep table headings/row labels understandable, values aligned for
  comparison, and essential text readable. Manage dense responsive views
  through reviewed priority columns, scrolling only the appropriate
  region, or an equivalent detail view — not concealment of critical data.
- Make status and error states distinct in grayscale with the applicable
  symbols/text and programmatic state from
  [UI-001](../../design/interaction-state-matrix.md). Separate status
  certainty from visual urgency. Do not show a fake activity stream,
  invented cost/token counts or fabricated completion for optional agent
  features.

When reviewing a before/after layout, reproduce the same records,
filters, sorting, focus, view position and viewport. Exercise the main
action and its negative path. An attractive screenshot with the result
preselected does not prove findability.

Applied references: No Slop UI, affectUI, design-anti-slop and Taste Skill
(described in the [reference index](../references/upstream-index.md)).
