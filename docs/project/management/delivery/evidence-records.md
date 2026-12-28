# Evidence records

A deterministic record describes what production code did with a pinned fixture and one verdict per case. It is not a run-specific [receipt](verification-receipts.md), a review disposition, a benchmark timing, or a gate decision.

**Status:** this is a proposal for future editor evidence tooling. No fixture runner or result schema exists yet. A specification PR may establish the record contract; only a later actual run can establish product behavior.

## Add evidence with a ticket

1. Identify the true issue ID, criterion, exact input identity and approved target. Use a vetted synthetic fixture registered under the [editor fixture policy](editor-fixtures.md).
2. Implement at least one reference case and one meaningful contrasting or negative case. Call the production implementation through the intended boundary: native engine, real browser WASM, SDK consumer or adapter. Do not write shadow logic that only makes the case pass.
3. Define exact expected observations, then record all outcomes, including refused edits, unsupported formats, unchanged states or rollback. For example, a rejected out-of-range block edit must return the expected refusal and leave the canonical document and history unchanged. This describes a proposed criterion, not an already observed pass.
4. Store deterministic results without ephemeral timestamps, machine paths or timing; retain fixture digests and procedure version/digest so another checkout can reproduce the observation. A changed result is a new reviewed claim, not something to overwrite quietly to silence a check.

## How it should work

Run each case with disposable inputs isolated from live workspace state. Validate identity and provenance before execution. Explicitly compare semantic outputs (including types, document, history, selection and error class as applicable), not a single success flag. When the actual output differs, keep the observed result and mark Fail. A missing fixture or target is Not run and cannot establish product behavior.

Benchmark timings, real-device results, browser build details and hosted deployment observations belong in revision-specific receipts; these vary by run even when the deterministic record matches. Once a checker exists, add reference and contrasting tests that prove it rejects stale, incomplete or altered evidence. The checker must not equate JSON validity with truth.

## Keep records safe and repeatable

Keep public issue and PR records small and safe: cite commit-specific paths, run references, immutable fixture digests, short redacted excerpts and honest limitations. Do not publish customer documents, device/account identifiers, private environment paths, credentials, raw diagnostic dumps or unpublished vulnerability details. Use the [security policy](../../../../SECURITY.md). If evidence cannot be shared, record the approved private review procedure and a sanitized result, not an inaccessible private URL or a false pass.

When evidence changes, add a new result linked to the older one, preserving failed observations; mark any irreproducible result unresolved and reassess dependent gates. The independent review and final disposition belong in issues and PRs, not embedded as a verdict in a deterministic record.
