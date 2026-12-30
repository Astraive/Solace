# Acceptance gates

Review one gate per phase and scope, independent of implementation review. The implementer supplies evidence, an independent reviewer checks the rows they are qualified to verify, and the project owner records the decision. No board or repository action substitutes for that decision.

| Field | Required record |
| --- | --- |
| Scope | Gate/phase, date, agreed objectives and exclusions, related issues and public surface. |
| Identity | Commit and artifact/version digest, toolchain, fixture, target/device and run mode. |
| Procedure | Command or reproducible steps, preconditions, expected result and actual observed result with evidence. |
| Coverage | Verdict for each criterion × target: Pass, Fail, Not run, or Not applicable with justification. |
| Risks | Failures, missing proof, supported targets/conditions, accountable follow-up, and review trigger. |
| Decision | Pending, accepted for named scope, or held; authorized reviewer and owner sign-off. |

A failed mandatory criterion or missing mandatory verification holds acceptance for that scope. Where a scope reduction is approved, update the claimed target list rather than changing failures into passes. Hardware/simulator, engine/browser, cold/warm, and mock/real deployment results are not interchangeable. An accepted gate is not release or deployment authorization.

## What qualifies as evidence?

- **S0:** reviewed document format, engine/SDK boundary, target matrix, expected fixture records and explicitly unresolved choices; not a functioning editor. See the [SQA-S0 scoped evidence record](../../../quality/sqa-s0-review-record.md) for its separate decision status.
- **S1:** reproducible semantic parity for native Rust and browser WASM, with reference and negative transaction/history/format cases. A Rust-only test does not establish browser behavior. See the [SQA-S1 scoped evidence record](../../../quality/sqa-s1-review-record.md) for its separate decision status.
- **S2:** packaged TypeScript consumer evidence, actual web input, selection, accessibility and comparable performance receipts; do not wave through correctness regressions on a fast benchmark.
- **S3:** release-build real iOS/Android observations on declared devices; keep simulator and desktop viewport evidence separate.
- **S4:** demonstrate authorization, durable edits, offline/reconnect behavior within agreed scope and backup restoration on disposable data. A successful mock login is not a live workspace access proof.
- **S5:** integrated consumer and packaging receipts, version/provenance and redistribution/license review for approved scope; a future TONY consumer remains unverified until it consumes the declared artifact and passes its checks. Release approval is separate.

See [editor fixtures](editor-fixtures.md) and [verification receipts](verification-receipts.md) for admissible observations.

## Decide and recheck

Hold while a required row is missing, fails, or has unresolved P0, data-loss, security/privacy, or recovery risk. Record the smallest condition that changes the decision, with owner and linked follow-up. An accepted scope requires the required sign-offs recorded with dated evidence. If the artifact changes, invalidate affected rows and recheck before relying on an earlier acceptance; do not convert untested or unsupported targets into passes. Read back the issue closure and synchronize the board only when authorized.
