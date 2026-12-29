# Native engine cost (CORE-028)

Measure the actual native Rust engine only. No browser/WASM, input-to-paint,
codec, deployment, target support, or comparison with other products.
The current observed engine may still stage a full model copy. Compact
receipt size is not proof of constant-time or zero-allocation editing.

## Predeclared procedure v1

Use the original accepted rich SQA-S0 semantic recipe
([generator](../../scripts/generate-s0-benchmark-inputs.py), seed 20261228) at
1k/10k/50k total live blocks: 32 groups (16-chain and 16 wide roots), depth
17, a 64KiB leaf, exact 20-byte CORE-002 mixed scalar sequence, known marks,
headings and paragraphs. Initial text bytes 89,628 / 313,800 / 1,310,168,
heading counts 86 / 906 / 4,542, and paragraph counts 882 / 9,062 / 45,426.
The Rust fixture independently reconstructs and validates the registered
semantic recipe and every complete final model; it does not decode a codec
or claim cross-target fixture parity.

Separate scenarios:
- **local-text** actual reference append `!` at the middle unmarked paragraph,
  explicit After caret with +1 exact UTF8/16/EGC, one compact record and
  one affected ID.
- **deep-subtree-move** move g15 (all children preserved) from g14 index 0
  to wide group g16 index 0, exact parent/sibling/preorder checks, unrequested
  selection; one compact move record, affected [g15,g14,g16].
- **bulk-32-text** append one ASCII byte to each p000002..p000033 in
  a single bounded transaction, exact canonical final text/marks/unchanged
  unrelated IDs and properties; 32 records/affected, unrequested selection.

Both arms run the identical actual semantic transaction and compare the
complete pre/post snapshots, actual selection, retained history/metadata,
and ordered compact records independently with the predeclared reference.
Record actual changed semantic row count from an independent before/after
stable-ID, payload and parent relation comparison, actual affected-ID and
record counts, supplied payload and actual bounded logical handoff charge
as trace size (not a serialized/wire byte count).
The negative **full-copy** arm makes one actual extra full clone of the
committed successor's roots/blocks and keeps it alive for measurement;
the ordinary **compact** arm does not. Confirm the control clones real
text/records through existing test-only actual Block clone-site
instrumentation, independently of release timings. Do not claim allocator
heap bytes from logical handoff/history or cloned text payload; actual
process VmRSS/VmHWM is coarse and includes fixture/reference, runtime
allocator caches and shared process costs.

Uninstrumented native optimized bench (no third-party benchmark dependency):
```sh
cargo bench -p solace-core --bench engine_cost --no-run --locked --message-format=json
# Use exact executable path in the engine_cost compiler-artifact record.
python3 benchmarks/engine/run-engine-cost.py --binary <exact-executable> --output <fresh-outside-checkout>
cargo test -p solace-core --lib actual_core028_rich_copy_and_compact_controls --locked --release -- --nocapture
```

One fresh process per arm, one fixture reset per sample, paired 30
balanced/shuffled AB/BA per size × scenario × cold/warm cell; deterministic
seed 20261228 and shuffled cell order. Full = 18 cells × 30 pairs = 1,080
attempts. Cold means first actual transaction after untimed admission in
fresh process, OS page cache not flushed. Warm means one identical untimed
actual operation in a disposable reset session, then a fresh identical
session; no warmup edit carries into measured transaction. No artificial
cache reset or input modality assumption. All correctness checks outside
timer. `tx_ns` measures only actual `apply_with_history` native driver
(including its real stage/validation/selection/history costs);
`copy_ns` separates deliberate additional copy; `snapshot_ns` separates
explicit CORE-025 native captured-view read (not serialization, full walk,
render or codec). Report p50/p95 nearest rank on all valid paired samples,
retain scheduled order/raw outcomes and failures, no post-hoc trimming or
replacements. Any incomplete pair invalidates both arms from stats; fewer
than 30 valid pairs makes that cell incomplete, not a pass. `--smoke` one
pair/cell is calibration only. Do not infer absolute budget, confidence
interval, effect size or other product superiority from this internal
descriptive measurement. Actual machine/cgroup/toolchain/build identity
and uncontrolled shared-host contention/thermal limits are recorded.

A correct child with missing RSS or another required numeric metric is
still an incomplete measurement; preserve its raw record and withhold
the entire paired cell's measurement pass if fewer than 30 valid pairs.
The synthetic receipt-admission negative test is `python3
benchmarks/engine/test-run-engine-cost.py` and does not execute the engine.

## Fixture admission

The rich recipe is original synthetic input approved under [SQA-S0
#84](https://github.com/Astraive/Solace/issues/84) and [QA-003
#50](https://github.com/Astraive/Solace/issues/50), deterministically
reconstructed for [CORE-028 #109](https://github.com/Astraive/Solace/issues/109).
The new original command recipe is authored by the authorized Solace
CORE-028 contributor for this repository's native engine cost study.
Explicit permitted use: native Linux debug/release clone-site instrumentation
and native Linux optimized reset-process timing, plus repository publication
of these original synthetic inputs and sanitized receipts. No external
or user data or broader asset license/target claim. Pin all fixture/procedure
source digests, exact build/source/target, and retain historic raw observations;
new source, recipe or target requires re-evaluation, not silent replacement.

No benchmark output is accepted until actual correctness, the distinct
full-copy counter, raw schedule and identity are verified. Use sanitized
synthetic measurement output only. Production metrics and full gates
remain separate.

## Recorded result

[Native mixed workload observation r1](results/native-cost-v1/README.md):
exact source/artifact/target identity, 18 scoped cells, raw schedule and
independent compact/full-copy instrumentation. The source pin is the
measured tree, not a blanket result for later workspace artifacts.
