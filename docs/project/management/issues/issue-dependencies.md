# Issue dependencies

Distinguish **blocks** (a prerequisite to implement or verify a specific criterion), **unblocks** (its inverse), **parent/child** (scope rollup), and **related** (context, not a barrier). Use GitHub's native issue relationships when available, backed by verified links and the reason. Never infer a dependency by ticket numbering or invent a cross-repository URL.

Example: browser SDK selection mapping depends on the agreed transaction-to-position contract. It does not depend on unrelated workspace billing or the release of mobile adapters. TONY consumer integration tracks its own app-side tasks and links the relevant Solace artifact and compatibility evidence; do not duplicate either repository's work.

For a hard blocker, add the owner, missing evidence, and resume condition. Detect cycles before assigning work or computing the critical path. Split independent work instead of forcing a blocked parent to stall every child.

## Before marking Ready

1. Resolve the owning repository, stable ID and published URL of each prerequisite. Mark unpublished records explicitly. Do not use predicted issue numbers or convert related links into hard dependencies.
2. Check the graph for missing records, self-links and cycles. Exclude parent and inverse unblocks edges from the hard graph. Never require a gate to pass before its own evidence is prepared.
3. Confirm the actual accepted contract revision and target. A different repository's closed issue or upstream release is not Solace integration proof.
4. Record the responsible owner and concrete resume condition. Use native blocked-by links when available, otherwise an explicit linked list in the issue.

## External contracts

The SDK owns the public editing contract and the workspace or TONY owns its consumer behavior and authorization boundary. Link the supported version range and local consumption test. An upstream artifact is a prerequisite input; only local consumption evidence can establish compatibility.

An optional collaboration or mobile adapter missing from one scope need not block a local-only browser editor; it blocks only gates requiring that target. See [architecture overview](../../../architecture/overview.md).
