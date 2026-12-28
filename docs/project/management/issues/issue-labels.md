# Issue labels

The [label registry](../../../../.github/project-management/labels.json) defines desired names and colors; it does not prove the labels exist on GitHub.

| Family | Rule |
| --- | --- |
| `kind:` | One of roadmap, epic, task, gate. |
| `type:` | Exactly one work type; see [issue types](issue-types.md). |
| `area:` | One primary owner: foundation, engine, wasm, sdk, web, native, workspace, sync, integration, documentation, quality, release-engineering. |
| `platform:` | All applicable targets: all (exclusive), browser, iOS (`ios`), Android (`android`), desktop, server, node. Use only supported evidence for each target; the label names scope, not support. |
| `priority:` | One P0–P3 label supported by a written reason. |
| `size:` | One S/M/L/XL estimate; XL is for containers only. |
| `path:critical` | Only a task or gate on a computed longest prerequisite path. |

Triage removes conflicting labels before Ready. Reconcile exact names and settings against live state only in explicitly authorized board work; preserve unrelated labels and report any unmapped field.

## Assignment rules

- A normal atomic item has `kind:task`; use the epic work type for roadmap/epic containers and test for gates. Use `size:XL` only for containers.
- Labels naming a platform or area describe claimed scope, not a passing test or existing code. Cover several targets with explicit applicable labels; `platform:all` must never coexist with specific platform labels.
- Set the priority from the impact definition and write the reason in the issue. Reassess when new evidence or dependency status changes.
- Keep modifiers independent: `path:critical` is a calculated result under the [critical-path procedure](../planning/prioritization.md), not a priority or an optimistic schedule.

## Review the mapping

The JSON registry is the authoritative list of proposed label spellings, colors and descriptions. Review it with the matching [project-field mapping](../projects/project-fields.md) before applying changes. For example a browser-only caret regression may use `kind:task`, `type:bug`, `area:web`, `platform:browser` and the justified priority/size; do not label native support or gate completion without evidence. Color is only a visual aid.
