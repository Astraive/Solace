# Repository instructions

Read the relevant parts of the [documentation index](docs/README.md),
[naming conventions](docs/standards/naming-conventions.md), and
[project management guide](docs/project/management/README.md) before changing
Solace. Read [CONTRIBUTING.md](CONTRIBUTING.md) for commit and review rules.

- Keep each change focused. Preserve the boundary between the Rust document
  engine, the TypeScript SDK, platform adapters, and the workspace app.
- Use the responsible human's verified identity for the primary Git author
  (NeerajCodz for work on that account's behalf). AI assistants may appear
  only as optional, truthful co-authors through the documented trailer
  format; never as primary authors.
- Separate design intent, implemented behavior, and verified results. Report
  the commands, revision, and platforms actually checked; name what was not
  verified.
- Never add private documents, credentials, or unsanitized traces to commits,
  fixtures, or public issue and PR text.
