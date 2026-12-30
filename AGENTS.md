# Repository instructions

Read the relevant parts of the [documentation index](docs/README.md),
[naming conventions](docs/standards/naming-conventions.md), and
[project management guide](docs/project/management/README.md) before changing
Solace. Read [CONTRIBUTING.md](CONTRIBUTING.md) for commit and review rules.

- Keep each change focused. Preserve the boundary between the Rust document
  engine, the TypeScript SDK, platform adapters, and the workspace app.
- Before any visual or UX work (including editor/SDK examples, components,
  app/web/native surfaces, dashboards, motion and public pages), read the
  [UI/UX handbook](docs/uiux/README.md) and its applicable guides. Record
  a scoped brief and direction, preserve the accepted design-system and
  original-asset rules, then complete the visual checklist and evidence
  record in the owning PR/issue. Obtain independent review before accepting
  the visual scope; report actual missing render/target checks as Not run.
  Use the owner-supplied identity in [branding](docs/branding/README.md);
  do not treat unfinished type designs or unreviewed product surfaces as
  released. Treat external
  reference repositories as research only, never as installed skills,
  scripts, assets, themes or dependencies.
- Use the responsible human's verified identity for the primary Git author
  (NeerajCodz for work on that account's behalf). AI assistants may appear
  only as optional, truthful co-authors through the documented trailer
  format; never as primary authors.
- Separate design intent, implemented behavior, and verified results. Report
  the commands, revision, and platforms actually checked; name what was not
  verified.
- Never add private documents, credentials, or unsanitized traces to commits,
  fixtures, or public issue and PR text.
