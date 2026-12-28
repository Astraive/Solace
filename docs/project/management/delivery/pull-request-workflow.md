# Pull request workflow

1. Link the owning issue and stable ID if one exists. Small repository-only changes can be reviewed without a fabricated issue.
2. Branch from `main` and keep one reviewable outcome per PR. Avoid publishing secrets, live workspace data or local environment details.
3. Use `type(scope): message` or `type(scope): message [TICKET-ID]` when a real ticket exists. Example: `docs(workflow): define delivery gates`. Use truthful author attribution. Keep commit slices coherent and explain why in the body when useful.
4. Fill the [PR template](../../../../.github/pull_request_template.md) with affected surfaces, exclusions, compatibility and rollback, and evidence for the exact revision. Label skipped checks with reasons instead of calling them passes.
5. Have an independent reviewer check criteria and test gaps. Retest affected criteria after meaningful changes. Respect applicable required checks and repository permissions; this guide does not configure them.
6. Link the final revision and acceptance evidence on the issue. A merged PR does not establish a passing milestone, deployment or publish operation.

For a docs-only change, verify paths, anchors, case and referenced config, and mark runtime testing not applicable. For runtime changes, explicitly separate unit tests, browser/SDK consumer evidence, and device/deployment evidence.
