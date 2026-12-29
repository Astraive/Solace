# Actual native CORE-028 run, revision 1

Original synthetic local native [CORE-028 #109](https://github.com/Astraive/Solace/issues/109) observation of the registered [native cost procedure](../../README.md). **1,080 / 1,080 correct attempts; all 540 paired reset trials and all 18 cells have 30 valid complete pairs.** No discarded outliers, replacement samples, missing process-memory observations or failed rows. Raw partitions preserve original row bytes and global schedule.

Measured source revision (local exact commit) `d9a55d9429a8cf52a8cc7447189a78634b1e455c`; source tree `1e17d416b5f2f3f2ab116e169bfbd8e89d8fc341`. This is the measurement source before subsequent receipt-admission-only refinements and result files; a later merged tree is not automatically the measured artifact. Bench executable SHA256 `456263876ba3e0d12e2e2994fd199b98582758b7c48a004838d689ce4655240b` (1,093,552 bytes), actual locked optimized native Rust/Cargo 1.101.0, x86_64-unknown-linux-gnu. Runner Python 3.12.16. Exact source/lock/tool identities in [identity.json](identity.json); raw byte reassembly and digests in [manifest-v1.json](manifest-v1.json).

Actual shared Linux cloud kernel 6.18.64, CPU class AMD EPYC 7763 64-Core Processor, 9 available logical CPUs, memory exposed 10206448 kB; cgroup limits unavailable. Power, thermal/frequency and concurrent load not controlled. Descriptive internal native observation only; **not** latency budget, qualified platform, throughput or statistical superiority claim.

## Actual timings and retained process RSS (nearest-rank p50 / p95)

Native transaction/copy values in milliseconds, explicit snapshot read in microseconds. RSS-after median in MiB at the same pre-verification boundary: compact / deliberate full-copy. Full raw min/max and counters in [summary.tsv](summary.tsv). The full-copy arm times its identical transaction separately from its deliberate additional retained copy; no claim that the control transaction itself has different semantics.

| Size | Scenario | Reset | Compact tx ms p50 / p95 | Full-copy arm tx ms p50 / p95 | Extra copy ms p50 / p95 | Compact snapshot µs p50 / p95 | RSS after MiB medians |
|---:|---|---|---:|---:|---:|---:|---:|
| 1,000 | local-text | cold | 1.197 / 6.175 | 1.043 / 4.103 | 0.165 / 0.959 | 0.291 / 0.841 | 3.3 / 3.4 |
| 1,000 | local-text | warm | 0.884 / 3.205 | 0.955 / 4.192 | 0.083 / 0.757 | 0.260 / 0.972 | 3.3 / 3.5 |
| 1,000 | deep-subtree-move | cold | 1.120 / 2.467 | 1.140 / 2.331 | 0.140 / 1.347 | 0.380 / 0.611 | 3.3 / 3.4 |
| 1,000 | deep-subtree-move | warm | 0.787 / 2.791 | 0.854 / 1.761 | 0.075 / 0.248 | 0.301 / 0.772 | 3.3 / 3.5 |
| 1,000 | bulk-32-text | cold | 1.429 / 7.184 | 1.409 / 6.049 | 0.152 / 2.145 | 0.451 / 1.102 | 3.3 / 3.5 |
| 1,000 | bulk-32-text | warm | 0.995 / 2.307 | 0.934 / 2.286 | 0.088 / 0.307 | 0.351 / 0.461 | 3.3 / 3.5 |
| 10,000 | local-text | cold | 16.167 / 43.784 | 15.952 / 56.518 | 2.006 / 8.760 | 0.421 / 0.951 | 16.1 / 17.4 |
| 10,000 | local-text | warm | 15.258 / 49.628 | 15.240 / 30.521 | 1.232 / 4.063 | 0.452 / 1.332 | 16.1 / 17.4 |
| 10,000 | deep-subtree-move | cold | 16.846 / 39.386 | 16.755 / 38.493 | 1.844 / 8.935 | 0.551 / 1.062 | 16.2 / 17.5 |
| 10,000 | deep-subtree-move | warm | 14.414 / 21.685 | 13.530 / 41.766 | 1.344 / 9.007 | 0.530 / 1.122 | 16.2 / 17.5 |
| 10,000 | bulk-32-text | cold | 15.871 / 66.296 | 15.762 / 38.393 | 1.918 / 3.782 | 0.582 / 1.724 | 16.1 / 17.4 |
| 10,000 | bulk-32-text | warm | 15.541 / 44.726 | 13.790 / 24.918 | 1.394 / 4.713 | 0.581 / 2.775 | 16.1 / 17.4 |
| 50,000 | local-text | cold | 122.470 / 314.328 | 127.846 / 202.477 | 10.580 / 48.512 | 0.541 / 2.004 | 70.4 / 77.3 |
| 50,000 | local-text | warm | 113.373 / 452.226 | 114.731 / 364.606 | 6.537 / 23.358 | 0.511 / 1.253 | 70.4 / 77.3 |
| 50,000 | deep-subtree-move | cold | 127.926 / 297.421 | 132.091 / 279.836 | 12.212 / 44.619 | 0.681 / 2.064 | 70.9 / 77.9 |
| 50,000 | deep-subtree-move | warm | 110.223 / 283.573 | 111.279 / 206.006 | 6.651 / 11.332 | 0.552 / 1.924 | 71.0 / 77.9 |
| 50,000 | bulk-32-text | cold | 121.657 / 255.600 | 139.424 / 226.308 | 10.023 / 32.147 | 0.741 / 1.112 | 70.4 / 77.4 |
| 50,000 | bulk-32-text | warm | 113.727 / 304.881 | 113.112 / 205.385 | 7.856 / 15.011 | 0.681 / 1.874 | 70.4 / 77.4 |

RSS is whole-process memory (retained initial immutable view + committed successor, fixture and independent expected data, allocator/runtime caches, retained history/metadata, optional retained extra copy). It is not isolated allocator heap bytes or a precise engine-owned retained allocation measurement. Exact VmRSS before/after and VmHWM appear per raw row. Snapshot read is actual immutable CORE-025 view capture, not whole-view serialization or renderer work.

## Actual compact handoff and clone-site control

| Size | Scenario | Records / affected / changed rows | Handoff logical bytes | Local history logical bytes | Stage clone blocks / copied text bytes | Deliberate additional copy blocks / successor text bytes |
|---:|---|---:|---:|---:|---:|---:|
| 1,000 | local-text | 1 / 1 / 1 | 188 | 301 | 1,000 / 89,628 | 1,000 / 89,629 |
| 1,000 | deep-subtree-move | 1 / 3 / 3 | 201 | 4,265 | 1,000 / 89,628 | 1,000 / 89,628 |
| 1,000 | bulk-32-text | 32 / 32 / 32 | 2,699 | 8,505 | 1,000 / 89,628 | 1,000 / 89,660 |
| 10,000 | local-text | 1 / 1 / 1 | 189 | 349 | 10,000 / 313,800 | 10,000 / 313,801 |
| 10,000 | deep-subtree-move | 1 / 3 / 3 | 202 | 41,445 | 10,000 / 313,800 | 10,000 / 313,800 |
| 10,000 | bulk-32-text | 32 / 32 / 32 | 2,700 | 8,505 | 10,000 / 313,800 | 10,000 / 313,832 |
| 50,000 | local-text | 1 / 1 / 1 | 189 | 349 | 50,000 / 1,310,168 | 50,000 / 1,310,169 |
| 50,000 | deep-subtree-move | 1 / 3 / 3 | 202 | 206,445 | 50,000 / 1,310,168 | 50,000 / 1,310,168 |
| 50,000 | bulk-32-text | 32 / 32 / 32 | 2,700 | 8,505 | 50,000 / 1,310,168 | 50,000 / 1,310,200 |

The independent test-only real clone-site [observations](copy-observations.tsv) differentiate the current production stage's actual full document copy (1k/10k/50k block rows) from zero ordinary compact-emitter block clones and the deliberate control's separate **actual** full-document copy. Both arms pass identical final canonical semantics; compact records/affected and changed row counts are local-text 1/1/1, deep-subtree-move 1/3/3, bulk 32/32/32. The current core is therefore **not** a no-copy or constant-time edit engine; compact transfer metadata and local stage/history costs differ. The history charge for the deep move increases with exact parent/child-list images despite the one compact move record. Logical retained charges and clone text bytes are not wire size, physical heap or allocator measurements.

The one-byte local append is the same recipe across sizes, but the 1k selected middle paragraph has the shorter heading-shaped text; size variants intentionally vary the rest of the tree and the deep moved subtree membership. Do not infer asymptotic complexity or precise matched per-leaf scaling from these three cells. Bulk runs 32 actual operations in one bounded transaction. All source/selection/revision/mark/order correctness checks were outside timed region.

Cold is a fresh process's first engine transaction after untimed fixture admission, no OS-cache flush; warm one same actual disposable transaction followed by fresh session reset. No claimed browser/WASM, host/editor input-to-paint, codec, other products, supported device, release, production service or budget. Any changed required source/toolchain/target/artifact requires separate re-evaluation. Later receipt-admission guard refuses missing required metrics rather than promoting correctness to measurement completeness; see procedure and synthetic negative control.

Every input is original synthetic authorized Solace contribution; no private data, external assets or broad license/target qualification. Retain this exact reviewed receipt revision; reassemble raw observations in numeric sample order per manifest before recomputing grouped statistics. All raw and summary bytes are derived from the recorded actual observations, never used as an expected correctness oracle.
