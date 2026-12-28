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
