# Milestones

These are proposed phase boundaries; no dates or live milestones are asserted. The [desired milestone registry](../../../../.github/project-management/milestones.json) records entry conditions, exit conditions, risk, and sign-off roles. One independently reviewed `SQA-Sn` decision per phase; these IDs describe the scheme, not allocated issues.

| Phase | Exit evidence, not a release promise |
| --- | --- |
| S0 — Foundation decisions | Reviewed document, SDK and boundary decisions; pinned test targets, benchmark fixtures, and explicit exclusions. |
| S1 — Portable engine and WASM | Matching transaction, rejected-edit, undo/redo and import/export receipts on native Rust and actual browser WASM targets. |
| S2 — TypeScript SDK and web editor | Independent SDK consumer imports/types and browser smoke; declared IME, accessibility and selection tests; cold/warm and input-to-paint results. |
| S3 — Native mobile adapters | Native iOS and Android release build and real-device evidence by target; report simulator results separately, including composition and scroll behavior. |
| S4 — Self-hosted workspace and sync | Fresh deployment, workspace isolation and denial receipts, offline/reconnect and conflict fixtures, and tested backup restore. |
| S5 — Integration and release readiness | Reproducible SDK packaging, compatibility and integration receipts, with explicit review of evidence gaps, licenses and release scope. |

S3 and S4 can progress independently once their exact prerequisites are accepted; no artificial wait on phase numbering. S5 needs evidence for every target it proposes to support, or an explicit narrower scope. A gate is independent of branch merge status. See [gate decisions](../delivery/acceptance-gates.md).

## Maintaining a milestone

A new or changed milestone includes named entry and exit conditions, evidence matrix, approved exclusions, unresolved risks and named sign-off roles. Use the actual issue and milestone links after publishing, not inferred numbers. Draw from the [registry](../../../../.github/project-management/milestones.json); phase IDs and gate IDs are planning identities. Dates remain blank unless approved.

| Phase | Enter only when | Principal risk |
| --- | --- | --- |
| S0 | Vision and architectural proposals are available for review. | Open design questions mistaken for implemented contracts. |
| S1 | S0 document and data contracts are accepted. | Rust-only unit results substituted for browser WASM parity. |
| S2 | S1 core/WASM contracts and SDK export scope are accepted. | Engine timer used as input-to-paint; source imports treated as package acceptance. |
| S3 | S1 shared contract and native boundary/target matrix agreed. | Mobile simulator or desktop emulation credited as physical device support. |
| S4 | S2 integration contract, host authorization and sync scope agreed. | Demo or mock login used as live isolation/recovery proof. |
| S5 | Required gates accepted for the proposed supported target set. | Unverified integration or merged code advertised as release/deployment. |

For a held gate, record the missing evidence or failed criterion, owner and resume condition. Scope reduction needs an explicit reviewed decision; no phase silently waives required correctness or security. Recompute critical path after milestone or dependency changes, and read back any live GitHub milestone changes only after authorized application.
