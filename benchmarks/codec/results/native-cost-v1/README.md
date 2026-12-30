# Actual native codec cost — original synthetic v1, study r1

Actual 720/720 successful independent measured children, 24/24 cells × 30, no invalid or missing attempts. This is a **descriptive native codec-only** observation.

Measured clean source: `87b34eede52aa34632e95c172c014bf97e0acda1`, tree `0833ac293a23eed7fcf69933a3e9190de18bd6ff`. Actual optimized artifact 890208 bytes, SHA-256 `91df0a05d988685eb4ff80be887d09ac9f07dea9313133ce15a51a3db3954923`. The [identity](identity.json), [manifest](manifest-v1.json), [result](result.json) and [exact summary](summary.json) preserve the actual measured scope. Subsequent EOF-only normalization (Python AST unchanged) and evidence/docs are not re-timed or reattributed to final integration tree.

Linux x86_64 kernel 6.18.64; AMD EPYC 7763 64-Core Processor; 9 logical CPUs in affinity, 10206448 kB reported host memory; cgroup CPU/memory unavailable, address-space limit unlimited. Rust/Cargo 1.101.0 optimized, Python 3.12.16. Shared cloud with uncontrolled power/frequency/thermal/load; no device or comparative latency conclusion.

## Per-cell actual observations

All durations below milliseconds (nearest-rank p50/p95), throughput MiB/s from each actual returned/read portable byte size divided by its actual selected stage time. RSS/HWM KiB are whole-process observations, not codec heap. Exact raw values and RSS-before p50/p95/min/max are in [summary.json](summary.json). Decimal display rounded only; actual statistics are retained.

| Profile | Blocks | Stage | Mode | Bytes | n | Time p50/p95 ms | Throughput p50/p95 MiB/s | RSS after p50/p95 KiB | HWM p50/p95 KiB |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| plain | 1000 | decode | cold | 131316 | 30 | 4.199 / 13.877 | 28.90 / 51.38 | 2236 / 2272 | 2272 / 2288 |
| plain | 1000 | decode | warm | 131316 | 30 | 3.348 / 11.095 | 36.61 / 57.54 | 2392 / 2420 | 2392 / 2420 |
| plain | 1000 | encode | cold | 131316 | 30 | 0.485 / 1.586 | 235.85 / 395.10 | 2340 / 2400 | 2340 / 2400 |
| plain | 1000 | encode | warm | 131316 | 30 | 0.407 / 1.478 | 297.03 / 456.91 | 2400 / 2420 | 2400 / 2420 |
| plain | 10000 | decode | cold | 1310317 | 30 | 46.694 / 89.616 | 26.13 / 37.35 | 9312 / 9344 | 10684 / 10716 |
| plain | 10000 | decode | warm | 1310317 | 30 | 39.791 / 129.728 | 30.80 / 41.27 | 10856 / 10892 | 10856 / 10892 |
| plain | 10000 | encode | cold | 1310317 | 30 | 7.193 / 13.070 | 170.99 / 282.50 | 10604 / 10620 | 10680 / 10684 |
| plain | 10000 | encode | warm | 1310317 | 30 | 4.318 / 7.723 | 287.58 / 411.11 | 10756 / 10816 | 10756 / 10816 |
| plain | 50000 | decode | cold | 6550317 | 30 | 290.373 / 464.662 | 21.39 / 37.33 | 39624 / 39652 | 46564 / 46588 |
| plain | 50000 | decode | warm | 6550317 | 30 | 237.004 / 475.245 | 26.26 / 35.08 | 47012 / 47044 | 47012 / 47044 |
| plain | 50000 | encode | cold | 6550317 | 30 | 27.899 / 90.863 | 210.81 / 298.15 | 45984 / 46048 | 46556 / 46564 |
| plain | 50000 | encode | warm | 6550317 | 30 | 25.355 / 49.649 | 238.28 / 358.53 | 47104 / 47168 | 47104 / 47168 |
| rich | 1000 | decode | cold | 207298 | 30 | 6.633 / 14.418 | 29.09 / 47.08 | 2516 / 2536 | 2528 / 2540 |
| rich | 1000 | decode | warm | 207298 | 30 | 5.830 / 16.844 | 32.54 / 49.84 | 2668 / 2696 | 2668 / 2696 |
| rich | 1000 | encode | cold | 207298 | 30 | 1.020 / 3.356 | 189.46 / 303.82 | 2684 / 2744 | 2684 / 2744 |
| rich | 1000 | encode | warm | 207298 | 30 | 0.984 / 2.114 | 197.22 / 327.07 | 2832 / 2892 | 2832 / 2892 |
| rich | 10000 | decode | cold | 1502199 | 30 | 66.310 / 119.026 | 20.17 / 31.30 | 10640 / 10676 | 11988 / 12024 |
| rich | 10000 | decode | warm | 1502199 | 30 | 56.764 / 81.881 | 25.00 / 37.49 | 12068 / 12080 | 12068 / 12080 |
| rich | 10000 | encode | cold | 1502199 | 30 | 8.880 / 19.033 | 160.10 / 276.84 | 11972 / 12000 | 11972 / 12000 |
| rich | 10000 | encode | warm | 1502199 | 30 | 8.928 / 20.597 | 155.63 / 249.59 | 13420 / 13484 | 13420 / 13484 |
| rich | 50000 | decode | cold | 7257299 | 30 | 344.919 / 659.022 | 18.54 / 29.68 | 44268 / 44296 | 51188 / 51272 |
| rich | 50000 | decode | warm | 7257299 | 30 | 322.831 / 627.654 | 19.90 / 28.40 | 51412 / 51436 | 51412 / 51436 |
| rich | 50000 | encode | cold | 7257299 | 30 | 66.875 / 227.717 | 103.34 / 161.46 | 51180 / 51244 | 51180 / 51244 |
| rich | 50000 | encode | warm | 7257299 | 30 | 65.600 / 190.755 | 103.30 / 153.53 | 58208 / 58268 | 58208 / 58268 |

No general warm improvement is inferred; shared-host timing distributions vary. Codec parsing/admission and encoding are separate from actual edit traces; no host bridge or rendering timer is present.

## Raw receipt reconstruction

All 720 ordered sanitized child observations are retained byte-for-byte in twelve parts. Concatenate in manifest-listed order to reproduce the exact 518332 byte source, SHA-256 `1c8623d37f86e68579c72e2bb22a429e5a897568330cf3f3707fcf0e2b2719f0`. The full fixed schedule is exactly reconstructible by selecting the six ordered schedule fields from each raw line as specified in the manifest (original 94119 bytes, SHA-256 `e08cb4a50b79b835772f2d91230b9a0497954365464c7f40eae78266ff8f6d09`), and independently reproduced using seed 20261228. No result rows dropped or replaced.

## Actual distinct correctness and invalid controls

- One actual 24/24 smoke run (one per cell) is separate, not a benchmark qualification count.
- Actual native child requested plain 10,000 but supplied exact 1,000 fixture: exit1, fixture-mismatch, zero stdout before timing. No observation admitted.
- Actual known encode with separately altered expected literal at byte84 refused by the same comparator. Actual correct SHA `0306c1ce79395857d8e17b0419550cfe846357775cbe521102e024500a71bf31`; altered expected SHA `3f8bd8244a478d3e9fa7d3d7347c10db1fce052335d2a5d3245943540136d165`. No timing admitted. The original input/expected fixture remained unchanged.
- Python receipt-admission controls 7/7, including mismatched fixture/result and missing/invalid time/RSS/schedule. Distinct actual developmental RED controls retained by digest.
- Separate codec scoped native correctness 52/52 debug and 52/52 optimized, five documentation compile-fail controls, strict scoped all-target Clippy, fmt, locked metadata and repository checks Pass. No full workspace or unrelated heavy resource-suite claim.

Independent semantic, release and QA reviewers independently derived all six literal pins, checked all720 raw child attempts and reconstructed exact witness, and recomputed all 24 cells × five metrics × five min/p50/p95/max/count fields (600 numeric values). Their independent receipt readback is distinct from actual benchmark execution.

No new production runtime implementation, host state, package release, native-device, browser/WASM, competitive performance or S1 gate claim follows.
