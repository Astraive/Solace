## Outcome

Link the owning issue and stable ID if applicable. Describe the change, what stays out of scope, and affected API, format, platform or deployment boundaries.

## Commit slices and authorship

Use `type(scope): msg` or `type(scope): msg [TICKET-ID]` with a real ticket when applicable. Keep slices small and logically independent. Owner-authorized automation uses NeerajCodz as primary author and committer; human contributors use their own truthful identities. AI agents (Claude, Codex, Grok and others) must not be primary authors or committers. Optional truthful `Co-authored-by:` trailers may credit actual AI assistance.

## Evidence

| Criterion | Revision and target | Check and observed result | Receipt or reason not run |
| --- | --- | --- | --- |
| | | | |

Separate unit, browser, independent SDK consumer, real-device and deployment results. For documentation changes, verify links, paths and referenced configuration.

## Compatibility and recovery

State public interface or data-format effects, rollout and rollback limits, and any remaining migration or security work. Mark runtime recovery not applicable when appropriate.

## Review

- [ ] The final revision and its evidence are linked.
- [ ] Commit subjects and primary identities follow the contributor policy; optional co-author trailers reflect actual contribution.
- [ ] Public evidence contains no secrets, private documents, or identifying diagnostics.
- [ ] Unverified requirements are explicit. A merge is not phase acceptance or release approval.

See the [Solace PR workflow](https://github.com/Astraive/Solace/blob/main/docs/project/management/delivery/pull-request-workflow.md).
