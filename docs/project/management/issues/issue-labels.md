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
