# Issue dependencies

Distinguish **blocks** (a prerequisite to implement or verify a specific criterion), **unblocks** (its inverse), **parent/child** (scope rollup), and **related** (context, not a barrier). Use GitHub's native issue relationships when available, backed by verified links and the reason. Never infer a dependency by ticket numbering or invent a cross-repository URL.

Example: browser SDK selection mapping depends on the agreed transaction-to-position contract. It does not depend on unrelated workspace billing or the release of mobile adapters. TONY consumer integration tracks its own app-side tasks and links the relevant Solace artifact and compatibility evidence; do not duplicate either repository's work.

For a hard blocker, add the owner, missing evidence, and resume condition. Detect cycles before assigning work or computing the critical path. Split independent work instead of forcing a blocked parent to stall every child.
