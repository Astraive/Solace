# CORE-032: bounded declarative content constraints

This is an optional, explicitly selected **native Rust candidate**. The verified ordinary `solace.review-core@1` model remains the default. The native-only qualifier does not enable a different default portable profile, generic extension loading, an SDK/WASM interface, or a product-wide platform capability.

## Finite vocabulary

The [compiler and immutable validator](../../../src/content_constraints.rs) accepts a declaration with an explicit root role and named roles over the already admitted `Group`, `Heading` and `Paragraph` block kinds. A group has ordered child slots; each slot declares allowed roles and inclusive minimum/maximum cardinality. A text leaf can require nonempty actual text bytes. Text is not trimmed, normalized, or inferred from the block ID. Group text and child slots on leaves are invalid. Existing model/property/tree admission remains authoritative for their underlying known representation.

Names are case-sensitive finite ASCII identifiers (1–64 bytes). The compiler limits declarations to 32 roles, eight slots per role and 128 allowed-role references; cardinality is bounded by 32, graph depth by 16 and maximum expanded nodes by 4,096. The admitted existing snapshot also has a 4,096-node candidate budget. Each parent admits at most one role for each actual child kind across all its slots, so matching is ordered and deterministic with no backtracking. Every declared role, including unused or optional roles, is checked for cycles and bounded worst-case expansion. Required slots identify exactly one admitted fallback alternative; optional slots name none. This metadata does **not** manufacture fallback content or IDs, and a missing required child is still rejected. An application may explicitly supply valid fallback content.

Compile and validation errors carry finite phase/reason enums and bounded zero-based role, slot, semantic-preorder node and next-child ordinals as applicable. Compiler role ordinals use lexical declaration names, not input insertion order. Validation checks actual ordered children before descending into them. There are no trusted host callbacks, executable schema scripts, arbitrary IDs or raw text in these diagnostics.

The fixed versioned native callout descriptor has these rules:

| Role | Known kind | Ordered content |
| --- | --- | --- |
| Callout | Group | Exactly one Title, then exactly one Body |
| Title | Heading | Nonempty text, no children |
| Body | Group | 1–8 Paragraph, then 0–4 Nested |
| Nested | Group | 1–8 Paragraph |
| Paragraph | Paragraph | Explicit text (including empty), no children |

Its largest root expansion is 47 nodes and depth four. A required fallback role is the corresponding allowed role in each required slot. The positive fixture deliberately contains a nested paragraph; missing title, wrong child group or order, empty required title, excessive cardinality, ambiguous fallback and recursive rules have typed contrasts.

## Authority and default boundary

`CompiledConstraints::compile` returns an immutable finite policy. `ConstrainedTransactionSession::new` explicitly wraps a known review-core snapshot with a local policy; arbitrary finite local declarations do not receive a new portable schema identity. The separate fixed `NativeCalloutSchema::new` reserves `solace.native-callout@1`. That exact known-model schema retains the compiled callout descriptor across actual snapshot mints. A caller-supplied generic property registry cannot spoof the reserved ID or change its version. The factory admits an actual constrained owner and exposes only borrowed identity/profile, not its internal bound schema or a raw session Arc.

Initial native admission, final staged transaction admission and history replay check the retained concrete compiled descriptor before issuing an accepted bound snapshot or moving the actual owner's state, retirement, selection, history or outbound queues. An unpublished invalid intermediate step may occur within an otherwise valid atomic compound; invalid final candidates cannot publish. NoChange retains the admitted view. Ordinary, guarded and projected owners have no additional local constraint traversal; the separate projected read-only map support is retained.

The [explicit codec reader](../../../../solace-codec/src/decode.rs) accepts the reserved identity only through `decode_native_callout_snapshot(source, &factory)`, using the same bounded field/value/feature/opaque grammar and actual native factory admission used for direct construction. A valid candidate returns borrowed exact source bytes and the actual constrained session only. It refuses unsupported optional declarations or bags after the bounded parse, rather than stripping them. Malformed optional material retains existing typed parser errors. The [explicit writer](../../../../solace-codec/src/encode.rs), `encode_native_callout_snapshot(&view, &factory, EncodeTarget::v1())`, requires an actual immutable view minted under the exact fixed native identity/profile and uses the existing bounded canonical row preflight and emitter. Review-core local-policy views cannot impersonate that identity. The default review decoder, preview, encoder, and guarded opaque route retain their prior restrictions. The reserved fixed candidate is not automatically accepted by the default reader or preview.

Canonical explicit native bytes preserve the admitted known semantic model, not an editing session identity, revision, history or undo/redo stacks; reimport starts an independently owned revision-zero session with empty local history. No generic descriptor codec, migration of unknown schema, native bridge, WASM/SDK/public transport, product/browser/AT capability or all-platform claim is made.

## Actual current qualification

The precise measured source is `59f9db26ad5ccc209364e0fc361dc0c739551e65` (tree `566ec9495775180f1aee7a1338494199fad52d24`), reconstructed and requalified on accepted `7b53d6cb775a97fd68afdad424e032cf15511a5b`. Earlier native-stage source was recovered exactly from its verified bundle; the explicit codec test source was independently reconstructed from unchanged literal banks after workspace loss. The old codec run's raw artifacts were unavailable and are not attributed to this revised test. The current test-first missing-API RED and subsequent strict test-lint failure are retained as separate actual outcomes. Only the redundant test-side result conversion was corrected before the final actual pass.

- [Core tests](../../content_constraints.rs): nine passed, 28 compile, 17 validation and three ordinary controls; actual local and bound transaction/replay refusals, state preservation, and prior capture checks. The 48/18/28 selected Stage A/B/C marker streams match the exact recovered historical qualification.
- [Explicit codec tests](../../../../solace-codec/tests/native_callout_constraints.rs): four passed, 28 literal source size/SHA checks, ten primary cases, 22 typed import refusals (four with exact direct native constraint parity), three target refusals and six actual canonical byte observations. Actual initial 814-byte explicit canonical model, reconstructed pretty input canonicalization, five-effect real checked edit and 912-byte final canonical model with fresh revision-zero reimport. The old default review/optional inspection and default candidate refusal were separately checked.
- Scoped adjacent native core 72 passed (including five projected revision map checks) and codec 59 passed, formatting and strict core/codec checks passed, workspace static check passed. No WASM executable/browser/SDK run or performance claim.

With the exact pinned toolchain and locked offline archives, the measured checks were:

```sh
cargo test --locked --offline -p solace-core --test content_constraints -- --nocapture --test-threads=1
cargo test --locked --offline -p solace-codec --test native_callout_constraints -- --nocapture --test-threads=1
cargo clippy --locked --offline -p solace-core --lib --test content_constraints -- -D warnings
cargo clippy --locked --offline -p solace-codec --lib --test native_callout_constraints -- -D warnings
cargo test --locked --offline -p solace-codec --lib --test decode --test encode --test import_preview --test opaque_extensions --test round_trip --test migration --test qa_preview_independent -- --test-threads=1
cargo test --locked --offline -p solace-core --test block_schema --test snapshot --test transactions --test undo --test redo --test guarded_session --test projected_history --test revision_maps --test projected_revision_maps -- --test-threads=1
cargo check --locked --offline --workspace
```

The [qualification](qualification.json) pins exact measured source, lock, physical archives, original independent banks, actual logs and selected safe marker streams. Marker snippets include observation and assertion-equality witnesses, not independent actual syscall/call-count instrumentation. Whole original path-bearing logs and binary bytes are not distributed here. The evidence-only update itself is not a second runtime measurement.
