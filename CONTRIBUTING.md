# Contributing to Solace

Start with the [documentation index](docs/README.md) and check existing
[issues](https://github.com/Astraive/Solace/issues). File a focused issue
with the problem, expected outcome, and observable acceptance criteria.
Follow the [project management guide](docs/project/management/README.md)
for dependencies and verification, and the [naming conventions](docs/standards/naming-conventions.md)
for paths and identifiers.

For a clean local setup and exact pinned build/check commands, follow
[Build from source](docs/guides/build-from-source.md).

## Changes and review

1. Work on a topic branch and open a focused pull request against `main`.
   Reference the relevant issue when one exists; do not invent an issue or
   ticket ID for a change.
2. State what changed, what did not, and how it was checked. Record exact
   commands and results, including missing environments or tests. For
   performance claims, include the workload, device or runtime, revision, and
   comparable baseline rather than describing speed from an isolated result.
3. Obtain independent review against the acceptance criteria before merging.
   A merge is not evidence that a benchmark, platform, or release gate passed.

## Commits and attribution

Keep commits small and logically independent. Use these exact subject forms:

- Without a ticket: `type(scope): msg`
- With a real tracked ticket: `type(scope): msg [TICKET-ID]`

Use `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`,
`ci`, `chore`, or `revert`; use a lowercase kebab-case scope, one space
after the colon, and an imperative message. Do not add a ticket suffix
unless that ID already belongs to the work.

Examples:

- `docs(sdk): explain transaction boundaries`
- `test(core): replay transaction fixtures [CORE-001]` (only when CORE-001
  is actually assigned to the fixture work; this example allocates no ticket).

Use the responsible human contributor's own verified Git identity as the
primary author. For work done on behalf of NeerajCodz, use NeerajCodz as the
primary author. AI assistants (including Claude, Codex, and Grok) must never
be the primary author. An AI assistant that actually contributed may
optionally be credited using a separate trailer in the commit body:

```text
Co-authored-by: AGENT_NAME <VERIFIED_AGENT_EMAIL>
```

Replace both placeholders with the real, verified attribution identity
for the contributing agent; omit the trailer if that identity is unavailable.
Do not invent an email, credit an assistant that did not contribute, or
misrepresent another human as the author. Co-author trailers are optional
and do not substitute for the subject format.

Use the [opt-in local Git hooks](.githooks/README.md) to check commits.
Local hooks are not server-side branch protection.

Follow the [Code of Conduct](CODE_OF_CONDUCT.md). Use the
[security policy](SECURITY.md) for vulnerability reports, not a public issue.
