# CORE-029 native long-text storage study protocol v1

Original synthetic authorized Solace [CORE-029 #110](https://github.com/Astraive/Solace/issues/110)
research, not production implementation. Baseline uses existing actual
`replace_rich_text` simple unmarked RichText path (CORE-012);
experimental candidate is test/bench-only immutable scalar-safe ~4KiB
Arc text segments and ordered byte prefix positions. It shares untouched
payload across immutable views, deliberately flattens/uses accepted
Unicode-17 TextOffsets for **global** current EGC/scalar range checks and
result byte budget; no per-chunk grapheme positioning, no guessed offsets
or implicit rounding. Measured edits include that full contiguous old
text and actual table construction cost. The candidate refuses marked
input explicitly; this compares identical unmarked functionality only.
A positive narrow result cannot adopt a replacement for marked production
text, let alone solve the actual full-model staging copies observed in
[CORE-028](../engine/results/native-cost-v1/README.md).

Original literal ASCII and mixed Unicode-17 motifs × complete repeated
records of 20 UTF-8 bytes at 65,520 / 524,280 / 1,048,560 bytes. Fixed
middle record, four valid immutable splices (insert, replace whole ASCII
or mixed e+acute cluster, insert combining acute and resegment, delete
entire merged Q+acute), exact rejected inside new EGC, independent literal
expected whole text and exact byte/UTF16/EGC totals and local triplet
partitions. Original [literal reference](reference-inputs-v1.json)
precomputed SHA-256 from literal concatenation and authored coordinate
arithmetic rather than captured engine output. Test both real baseline and
experimental arm for every checkpoint, exact final owned UTF8 and original
immutable value. Additional separate scalar midpoint, old EGC midpoint,
reversed range, projected >1MiB quota, ZWJ resegmentation and stale former
boundary refusals; naïve segment-local index negative on split e+acute and
woman/ZWJ/laptop chunks; explicit marked unsupported refusal. No DOM,
browser/WASM, codec or production storage integration.

## Predeclared procedure

```sh
cargo test -p solace-core --test text_storage_study --locked
cargo test -p solace-core --test text_storage_study --locked --release
cargo bench -p solace-core --bench long_text_storage --no-run --locked --message-format=json
# Use the actual long_text_storage compiler-artifact executable:
python3 benchmarks/long-text/run-long-text-study.py --binary <exact-executable> --output <fresh-outside-checkout>
```

Fresh native reset process per arm; same initial immutable leaf and held
original, first declared trace after untimed initial admission and
independent correctness, no previous edit/warmup or OS-cache flush.
Not startup/open or warmed editor qualification. Actual complete
correctness checks between edits outside timed intervals. Primary metric:
sum of four actual valid immutable edit durations (and each separately).
Secondary actual index timer includes construction of the global offset
table and same exact literal query points; actual owned contiguous raw
UTF8 materialization is serialization preparation, **not** portable codec
serialization. Measure RSS-before/after and HWM to the post-edit, pre-final-index/export
observation point (not final whole-process maximum) with held
original and final values; includes allocator, table and reference
verification effects, not exact owned heap capacity. Actual candidate
retained shared segment count/UTF8 payload by Arc identity is a logical
sharing witness, not allocator/physical retained memory. Baseline has no
segmented payload metric. Separate actual artifact/compiler/source/lock
and target identity; never reuse timings from another revision.

3 sizes × 2 profiles = 6 cells, each 30 matched fresh reset pairs
(360 raw attempts). Balanced seeded pair order AB/BA (seed 20261229),
shuffled cell/pair order, no retry/replace/outlier removal. Both arms
strict correctness and all required numeric observations before a pair
counts. Full cell requires all 30 valid pairs; missing/invalid metrics
are incomplete, no falsely comparable result. `--smoke` one pair/cell
only procedure calibration. Report nearest-rank p50/p95 and raw outcomes
including any failed attempts; primary ratio is median within-pair
experimental/simple total valid edit time, descriptive percentile 95% CI
of median from 5,000 seeded paired-resampling replicates. Smallest
predeclared meaningful scoped difference: median ratio ≤0.85 and CI
upper ≤0.95, no material adverse index or export p95 (>1.20 simple),
RSS-after p50 ≤1.10 simple, real shared payload. Only then recommend
**further narrowly scoped experimental research** for that workload;
otherwise keep simple. Any failed Unicode/refusal/output/missing metric
invalidates performance inference. Even a favorable unmarked result
cannot establish marked production semantics; no public model change,
general adoption, budget, input-to-paint or device/WASM/product claim.
Shared Linux contention and unavailable thermal/power/cgroup controls
explicitly prevent broader throughput/SLO/comparative platform inference.

Fixture provenance: original synthetic authorized Solace issue-linked
contribution, no external assets or user content, allowed native Linux
debug/release correctness and native optimized leaf research and
repository publication of these synthetic inputs/receipts only. Stable
literal reference revision 1; pin exact source/fixture/procedure bytes,
artifact and target per run, preserve historical raw observations and
re-evaluate on source/target change.

## Recorded observation

[Actual native study v1](results/native-study-v1/README.md) retains the exact
measured source/artifact/target, original raw paired observations and
threshold arithmetic. [Decision](../../docs/architecture/decisions/long-text-storage.md)
retains current simple storage for all scoped observed workloads.
