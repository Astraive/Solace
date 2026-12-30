# Shared sealed parity observation comparator (WASM-010)

This verification-only companion reads actual recorded observations. It does not edit or import documents, map selection through an operation, build a history stack, run a native/browser engine, or confer product replay authority.

The authored independent reference translates accepted CORE-026's original revision-7 synthetic fixture to portable revision 0. It explicitly lists all six semantic models (A–F; E is byte-identical to A), 14 distinct checkpoints and 21 ordered actions/results, preserving original group revisions and logical charges, ordered records, canonical marks, full selection endpoint roles and units, and exact rollback. The queue-v2 charges are distinct from undo-group charges. B/C/D/F are fixed original synthetic canonical bytes; the one seed A is owned by the actual fixture at `tests/fixtures/wasm/parity-v1/portable-A.json`, reused for E. The expected table also pins separately authorized known import/fresh-lineage and unsupported-version preview controls. Its 21-step expanded reference was authored before actual sealed execution, not generated from the engine.

The adapter decodes bounded actual SPS1, SCP1, SCR1, SDA1, SDP1 and separate actual selection / normalized-endpoint bytes. It checks exact source action input bytes, model/export, all 21 before/result/after observations, actual ordered undo/redo groups and two metadata queues, actual ordinary operation facts, specialized replay metadata and actual restored selection, and exact captured adoption. The same trace-local alias is used only after verifying actual owner stamp and lineage. It verifies four uninterrupted QA007 v1 subtraces (14 representable rows) with the existing shared comparator. The seven actual specialized replay responses have SCR1 compact-mapping-unavailable, not fabricated ordinary events; the explicit typed companion checks those rows and whole-trace continuity, including restored actual selection. NoChange for the actual selection-only request is projected as a marker-only row only after checking the real SCP1 NoChange response.

Run on separate measured native and sandboxed-browser raw observations:

```sh
bun --check tests/editor/wasm010-parity/compare.ts NATIVE_RAW.json BROWSER_SEALED_RAW.json BROWSER_RUN_RECEIPT.json
bun --check tests/editor/wasm010-parity/calibrate.ts NATIVE_RAW.json
```

One raw argument audits a single real native observation; browser comparison is explicitly **Not run**. A browser raw file without its corresponding actual verified browser receipt cannot pass the paired comparison. The receipt binds the exact raw byte extent/digest, distinct sealed/ordinary artifact identities, actual local sandbox and nine common default ABI5 steps; independent review of the native execution and emitted artifacts/runtime is still required. Pair comparison checks byte equality of independently captured actual sealed observations, **not** general product feature availability, public undo/redo, broader Unicode/visual parity, or S1 gate closure.

Calibration deliberately changes only copies of an actual captured receipt, never the runtime, and distinguishes exact first differing step/field, missing/reordered steps, malformed duplicate-key admission, and permutation of the same mark set (normalizes equal by QA007 design). These are verifier tests, not another product run.
