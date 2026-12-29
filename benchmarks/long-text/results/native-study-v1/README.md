# Actual paired native long-text study v1

Original synthetic unmarked leaf [CORE-029 #110](https://github.com/Astraive/Solace/issues/110) result. **360/360 actual correct reset attempts, 180 complete pairs, all six cells have 30 valid pairs, no missing required numeric observation or failed sample.** Exact [identity](identity.json), [raw partition manifest](manifest-v1.json), and [full summary](summary.json). The three original raw partitions reconstruct exact unpartitioned 65,958 bytes SHA256 `4c71fe665f850464d474f06e4a6f2c4fa16bb6fed34c7b077cd6da1af6753df2`; original summary SHA256 `77bd9d8ea17b41023329a351c3f3db983a68898eb5947b485e1ed31428351c45`.

Actual measured local source `755856d3b645507d3cbb59629c10acc9f3884940`, exact tree `fa3962f77db271e242b2e38488d3e04fad6754d2`, optimized bench artifact SHA256 `7b6dc14deb3dbba5d2f11ebf8a138a8a10fe0f486ee853e00c97f4e891f543fb` (619,632 bytes), Rust/Cargo 1.101.0 locked native x86_64-unknown-linux-gnu. Subsequent evidence/documentation commits or future combined tree are not this measured artifact. Shared Linux kernel 6.18.64, CPU class AMD EPYC 7763 64-Core Processor, 9 available logical CPUs, memory exposed 10206448 kB; cgroup limits unavailable, shared load and thermal/power/frequency uncontrolled. Descriptive research, not general speed or SLO.

## Actual measurements by unmarked workload

Actual four valid immutable edit durations summed, ms nearest-rank p50 / p95 (each edit also retained raw). Ratio is median within-pair segmented/simple; 95% descriptive percentile bootstrap uses 5,000 seeded paired resamples. Index/export p95 and RSS-after median ratios compare same per-arm metric. RSS/HWM sampled post-edit and correctness verification, before separately timed final index/export; HWM only to that observation point, not final whole-process maximum. No physical heap or memory attribution.

| UTF8 bytes | Profile | Simple edit ms p50 / p95 | Segmented edit ms p50 / p95 | Paired median ratio [95% CI] | Index p95 ratio | Owned UTF8 export p95 ratio | RSS-after median ratio | Decision |
|---:|---|---:|---:|---:|---:|---:|---:|---|
| 65,520 | ascii | 12.389 / 25.009 | 12.265 / 30.026 | 0.924 [0.751, 1.047] | 0.865 | 1.242 | 0.975 | Keep simple |
| 65,520 | mixed | 7.318 / 12.077 | 6.464 / 13.089 | 0.866 [0.764, 1.036] | 0.729 | 1.128 | 0.944 | Keep simple |
| 524,280 | ascii | 97.043 / 150.527 | 104.576 / 247.582 | 1.099 [1.021, 1.288] | 0.788 | 0.271 | 0.959 | Keep simple |
| 524,280 | mixed | 52.786 / 111.883 | 52.888 / 155.676 | 1.045 [0.940, 1.096] | 1.280 | 5.983 | 1.051 | Keep simple |
| 1,048,560 | ascii | 206.427 / 370.101 | 204.991 / 404.024 | 1.035 [0.902, 1.062] | 0.807 | 0.246 | 0.963 | Keep simple |
| 1,048,560 | mixed | 115.302 / 355.107 | 104.611 / 146.988 | 0.899 [0.772, 1.018] | 0.909 | 0.781 | 0.822 | Keep simple |

The registered requirement for further scoped segmented research was edit median ratio ≤0.85, CI upper ≤0.95, index/export p95 ratio ≤1.20, RSS-after median ratio ≤1.10 and actual shared payload. **No cell met the complete threshold.** The larger mixed workload shows a promising observed edit median/tail but the paired ratio 0.899 and CI crossing 1 do not pass. At 524,280-byte mixed, index/export adverse ratios also fail; 524,280-byte ASCII actual paired edit median ratio 1.099 is unfavorable in this run. Do not infer portable complexity, speed or deployment support from this shared host.

| UTF8 bytes | Profile | Actual retained shared segment count / UTF8 payload bytes (segmented, minimum each of 30) | Simple / segmented RSS-after median KiB |
|---:|---|---:|---:|
| 65,520 | ascii | 15 / 61,424 | 2,676 / 2,608 |
| 65,520 | mixed | 15 / 61,425 | 1,928 / 1,820 |
| 524,280 | ascii | 127 / 520,184 | 13,084 / 12,548 |
| 524,280 | mixed | 128 / 520,185 | 6,092 / 6,400 |
| 1,048,560 | ascii | 255 / 1,044,464 | 24,796 / 23,888 |
| 1,048,560 | mixed | 256 / 1,044,465 | 10,744 / 8,832 |

The experimental Arc chunks actually preserve distinct original payload shares by pointer identity. Yet accepted Unicode17 global endpoint validation flattens this candidate's old text for every edit and builds the same full coordinate table used by current simple text; final indexing likewise flattens. Whole-process RSS before/after/HWM includes held original and final values, verification/ref allocator behavior and shared-host costs; shared UTF8 payload is a logical witness, not physical allocator bytes. Owned raw UTF8 materialization is a serialization preparation cost **not a portable codec measurement**. Actual codec serialization, marked candidate equivalence, long-running segment compaction/concurrency, full engine transaction improvement, browser/WASM, DOM, devices and production support were not established.

All actual baseline and candidate checkpoints match the independent initial/after literal complete UTF8, selected Unicode coordinate triplets, exact accepted/refused edit and original immutable retained value. Actual separate scalar/EGC/range/quota, resegmented ZWJ, naive segment-local EGC and marked unsupported controls passed. Original fixture authorization and exact reference/procedure below the [protocol](../../README.md); no user content or external asset. Rerun on changed source/artifact/target; no adoption or release authorization.
