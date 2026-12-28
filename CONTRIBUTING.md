# Contributing to Solace

Start with the [documentation index](docs/README.md) and check existing
[issues](https://github.com/Astraive/Solace/issues). File a focused issue
with the problem, expected outcome, and observable acceptance criteria.
Follow the [project management guide](docs/project/management/README.md)
for dependencies and verification, and the [naming conventions](docs/standards/naming-conventions.md)
for paths and identifiers.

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

Keep commits small and logically independent. Use the exact subject form
`type(scope): message` with a single space after the colon. Append
` [TICKET-ID]` only when the change has a real tracked ticket ID. Use
`feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`,
`chore`, or `revert`; use a lowercase kebab-case scope and an imperative
summary. Do not use `Co-authored-by` trailers. Example:
`docs(sdk): explain transaction boundaries`.

Use the [opt-in local Git hooks](.githooks/README.md) to check commits.
Local hooks are not server-side branch protection.

Follow the [Code of Conduct](CODE_OF_CONDUCT.md). Use the
[security policy](SECURITY.md) for vulnerability reports, not a public issue.
