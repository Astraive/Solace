# WASM-011 matched native and browser boundary cost, revision 1

**Observed: Pass for this exact engineering measurement campaign.** All 720 scheduled actual arms, 360 complete native/browser pairs, all 12 cells with exactly 30 independent paired resets each; zero failed, interrupted, missing or replaced arms. Independent receipt review rederived every cell and timing distribution from the original chronological observations. This is descriptive attribution on admitted original synthetic rich documents, not a performance target, editor speed comparison, released artifact, or SQA-S1 approval.

## Exact measured scope

The original **measured** source is local commit `78a4fc94aa42f95435681f839745e092b0b2efc7`, tree `86686305fcea113e210a00365961b4127121fe53` (accepted base `94617214076777e227b282d3a77c9b1db8cd4314`). Actual measured identity remained unchanged. Later evidence/reviewer/docs and disjoint accepted QA-008 source are not a new execution on their commit or the resulting merge. All declared source, procedure, fixture and artifact digests are in `identity.json` and `manifest-v1.json`.

- One shared Linux x86_64 host, kernel 6.18.64, AMD EPYC 9V74 80-Core Processor, **9 exposed logical CPUs / affinity 9**, reported MemTotal 10,206,448 kB; cgroup CPU/memory maxima were unavailable (null), not assumed unlimited. Shared environment, no OS cache flush, no measured exclusive core reservation, thermal or physical device claim.
- Native optimized Rust 1.101.0 (4fe83d837), Cargo 1.101.0 (6b5fa4792), LLVM 23.1.8, GCC 14.2.0 Debian 14.2.0-19 and GNU ld 2.44; actual native executable 1,398,504 bytes, SHA-256 `0b5769b442aaa2cd79e87cee43da1c2d56b1b82534f536a7bc679c145741649b`. Exact locked archives, compiler metadata and tool hashes in native-build-receipt.json.
- Measured browser: actual Chromium 156.0.8078.159 / Playwright 1.62.0 with actual sandbox argument verification, local-only loopback requests and zero page/console errors across all 360 formal browser arms. Rust/Cargo 1.101.0, Bun 1.5.0, wasm-bindgen CLI 0.2.131, optimized wasm32-unknown-unknown. The explicitly isolated `wasm011-boundary-cost-fixture-v1` artifact with the off-default boundary-cost-verification feature uses actual owner functions and timed owner observations. Emitted module 702,801 bytes, SHA `f4256a037eb6ef89ebb7c7b851379eb38cde43ed9314f5938504f7ac8f69b37a`; approved pair `e506551d79640dc2faedc751d190ea9fc2545813074f57c0bdcfdb76a7f93291`. Browser executable SHA `fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11`.
- Separate actual **ordinary ABI5** authority (wasm007-explicit-exchange-v1, no measurement feature): module 682,792 bytes, SHA `166882394ff1ab9744e8272b7378247353f9851ab3c8dc7a28d5024ba2b73043`, approved pair `f59a9047fddf8863d9de0f0a13c413d32db170c90940b0ac2cc55b382b66ac49`. Before formal measurement, all 36 actual equivalence attempts (12 native + 12 ordinary browser + 12 measured browser, one of every scenario/size per target) passed exact independent semantic/byte checks. **None** enters the formal timing distributions. No inner timing from ordinary uninstrumented artifact; evidence establishes equivalence for these named admitted outputs, not byte equality of binaries or complete production bridge support.

The formal 720 actual processes were recorded in sequential preregistered order, balanced 15 native-first and 15 browser-first in each of 12 cells. First actual process start 2026-12-30 07:15:39.510339 UTC; final finish 07:28:50.443147 UTC (790.932808 seconds across the observed process span, including setup/validation and inter-attempt overhead). This wall span is **not** selected-call duration, startup latency or throughput. The 120-second per-attempt and 10,800-second whole-campaign watchdog are engineering limits, not user-facing performance goals. No replacement or post-hoc exclusions.

## What was actually timed

The [fixed measurement protocol](../../measurement-protocol-v1.md), [receipt contract](../../receipt-contract-v1.md), [fixture pins](../../fixture-pins-v1.json) and [balanced schedule](../../schedule-v1.json) were registered before collection. Each pair uses the same originally authored rich S0 portable fixture, seed 20261228, and separate reset owner. The reference starts at actual imported revision 0 and stamp 1. All selected command/compact, capture/canonical, typed preview/accept and cleanup checks were admitted against the independent exact fixtures; parent stored exact actual digests before removing duplicate successful temporary large output files. Failed output data would have been retained. No real user data was involved.

| Rich blocks | Initial portable bytes / upload chunks | Initial SPS1 bytes / capture chunks | Command / compact result bytes | Bounded edit source → mapped caret |
| ---: | --- | --- | --- | --- |
| 1,000 | 207,298 / 1 | 124,145 / 1 | 177 / 205 | p000484, 14 → 15 |
| 10,000 | 1,502,199 / 2 | 660,861 / 1 | 178 / 206 | p004984, 26 → 27 |
| 50,000 | 7,257,299 / 7 | 3,046,309 / 3 | 178 / 206 | p024984, 26 → 27 |

The selected edit appends one ASCII `!` to the exact unmarked paragraph, owner returns exactly one Changed compact splice, newly mapped After caret (UTF-8/UTF-16/EGC all 15 or 27), stamps unchanged and fresh revision 1; full edited canonical and SPS1 grow one byte and are separately verified. Snapshot selected output is complete initial SPS1 (not the portable JSON format); adopted only after actual correct ordered body comparison. Opening uses explicit ordered upload + actual complete compatible preview + accept for every size. Actual preview is not import; accept creates the fresh current owner. Final verification and cleanup lie outside selected calls, except inherent work inside the real named API.

Formal browser request facts: all cold-open, edit and snapshot attempts saw exactly one request per local harness page/module/interval helper/input file and one each for wrapper, artifact manifest, generated module and glue (9 local requests). All warm-open attempts saw two requests for each of the four artifact roles, one each for the five harness/input resources (13 local requests). These are actual request counts with explicit no-store policy, not proof of HTTP caching, compilation cache, allocator/JIT state, real network time or cache-hit ratios. Warm used one disposable complete init/open/check/close/teardown in the same new process, then a separate selected module/owner; cold no prior Solace app module/owner. Not a machine cold boot; warm process behavior is not necessarily uniformly faster.

## Observed selected-call timing

Each cell contains **n=30 complete paired resets**. Values below are the median and 95th percentile (nearest rank: positions 15 and 29 of 30) of selected API call sums in **milliseconds**, not contiguous end-to-end time. Full [min, p50, p95, max, count and every stage](stage-distributions.md) are retained separately, plus original unrounded terminal result and raw actual observation rows. Display precision does not confer clock accuracy.

- **Outer**: sum of the selected real enclosing API call intervals within each attempt.
- **Owner**: sum of nonoverlapping actual Rust owner intervals including validation and any codec/compact/capture/copy work in those specific calls. It does not isolate core transaction time from compact response encoding, snapshot construction or import validation.
- **Non-owner residual**: within each owner-probed outer call subtract actual owner intervals. Includes glue, JS wrapper/marshalling, timer/recorder and other work outside measured owner seam; **not** pure JS, pure transfer, physical copying/memory attribution, or causal overhead. Native residual is analogous native call/probe overhead, not a physical JS control.
- **Unprobed host-only**: browser wrapper-load (opening) or read-patch-bytes/read-patch (edit) as separate actual outer durations; no inferred owner/residual values. Native has no JS copy/parse/wrapper-loading counterpart. Snapshot calls are all owner-probed. Opening browser wrapper-load/init and snapshot adoption have separate stage distributions. A browser init includes verification/fetch/module load/registry issuance whereas native init is only actual registry creation; the outer scopes are not equivalent.
- Within an attempt outer = owner + owner-call residual + host-only sum, subject only to original floating representation. **A sum or difference of percentiles is not a paired-sample decomposition.** Do not subtract medians of separate targets or use ratios to claim causal cross-runtime or JS-only cost.

### Optimized native Rust

| Blocks | Scenario | Outer p50 / p95 (ms) | Owner p50 / p95 (ms) | Residual p50 / p95 (ms) | Host-only p50 / p95 (ms) |
| ---: | --- | --- | --- | --- | --- |
| 1,000 | cold-open | 5.698404 / 10.795172 | 5.696792 / 10.793459 | 0.001743 / 0.003337 | N/A |
| 1,000 | warm-open | 5.220120 / 7.170505 | 5.218468 / 7.168923 | 0.001401 / 0.001775 | N/A |
| 1,000 | edit | 0.850671 / 2.350028 | 0.850410 / 2.349487 | 0.000361 / 0.000700 | N/A |
| 1,000 | snapshot | 0.077748 / 0.764139 | 0.076997 / 0.763208 | 0.000650 / 0.000951 | N/A |
| 10,000 | cold-open | 50.226519 / 76.423022 | 50.223195 / 76.419938 | 0.003045 / 0.077216 | N/A |
| 10,000 | warm-open | 47.382156 / 120.484858 | 47.379141 / 120.434523 | 0.003338 / 0.036935 | N/A |
| 10,000 | edit | 9.245173 / 19.352465 | 9.243981 / 19.350673 | 0.001242 / 0.001792 | N/A |
| 10,000 | snapshot | 0.693203 / 1.204653 | 0.692411 / 1.034016 | 0.000922 / 0.023486 | N/A |
| 50,000 | cold-open | 301.438641 / 460.458747 | 301.434826 / 460.454070 | 0.004306 / 0.032249 | N/A |
| 50,000 | warm-open | 266.480462 / 355.603392 | 266.475547 / 355.598085 | 0.004569 / 0.019189 | N/A |
| 50,000 | edit | 65.579895 / 121.425499 | 65.578052 / 121.424117 | 0.001592 / 0.001922 | N/A |
| 50,000 | snapshot | 4.828721 / 8.815274 | 4.827390 / 8.812542 | 0.001704 / 0.002732 | N/A |

### Measured real browser WASM

| Blocks | Scenario | Outer p50 / p95 (ms) | Owner p50 / p95 (ms) | Residual p50 / p95 (ms) | Host-only p50 / p95 (ms) |
| ---: | --- | --- | --- | --- | --- |
| 1,000 | cold-open | 79.645 / 105.435 | 24.410 / 41.300 | 40.925 / 66.950 | 11.235 / 16.235 |
| 1,000 | warm-open | 58.540 / 151.760 | 9.860 / 17.700 | 35.550 / 97.055 | 12.025 / 50.115 |
| 1,000 | edit | 7.030 / 10.625 | 5.700 / 9.415 | 1.170 / 1.665 | 0.205 / 0.425 |
| 1,000 | snapshot | 2.050 / 3.855 | 0.685 / 1.305 | 1.230 / 3.070 | N/A |
| 10,000 | cold-open | 141.805 / 208.980 | 91.455 / 145.780 | 38.025 / 66.825 | 11.065 / 21.080 |
| 10,000 | warm-open | 112.355 / 144.980 | 58.680 / 79.360 | 37.555 / 58.505 | 13.290 / 22.435 |
| 10,000 | edit | 16.365 / 27.635 | 14.640 / 25.495 | 1.230 / 2.025 | 0.190 / 0.370 |
| 10,000 | snapshot | 3.685 / 9.655 | 1.820 / 3.985 | 1.710 / 7.990 | N/A |
| 50,000 | cold-open | 436.785 / 532.480 | 384.255 / 449.515 | 40.290 / 81.530 | 12.250 / 22.395 |
| 50,000 | warm-open | 405.615 / 500.410 | 342.785 / 419.950 | 45.250 / 63.250 | 13.485 / 30.270 |
| 50,000 | edit | 64.265 / 85.620 | 62.710 / 84.235 | 1.185 / 1.590 | 0.190 / 0.395 |
| 50,000 | snapshot | 10.270 / 12.850 | 6.125 / 7.670 | 4.570 / 5.930 | N/A |

## Read the stage differences, not a winner

- **Bounded edit:** despite one literal byte and a compact 205–206-byte response, the actual measured owner selected-call sums vary with document size. Measured browser dispatch owner p50 is 5.700/14.640/62.710 ms across the three sizes; actual JS-only patch reads are reported separately (for 50k, read-patch-bytes outer p50 0.045 ms, structural read-patch 0.145 ms). This is the actual enclosing authoritative dispatch/compact path, not proof of a purely local constant-time edit, zero copying or a renderer frame budget. The native 50k edit selected p95 121.425499 ms and browser 85.620 ms describe distributions on different modalities/clock domains on this shared machine. **They do not establish a causal improvement**, superiority, general performance ranking, or a latency goal.
- **Opening:** at 50k, measured browser cold preview owner p50 216.390 ms, accept owner p50 142.415 ms, and native/browsers perform explicit preview plus re-admission of original bytes. Separate browser cold wrapper-load outer p50 12.250 ms and init outer p50 31.800 ms, with different native registry-only initialization. These are selected API intervals, not time to usable UI. Warm 1k browser opening had outer p50 58.540 ms versus cold 79.645 ms, but warm p95 151.760 ms versus cold 105.435 ms; the actual recorded warm/cold request counts do not support a cache-hit explanation. Do not assert a uniform warm benefit, a causal parse/compile decomposition, or a device-independent threshold.
- **Complete capture:** selected snapshot call-sum on 50k is p50 4.828721 ms native versus 10.270 ms browser (begin full capture plus ordered chunk reads, completion and separate adoption after off-timer verification). Actual measured browser begin-snapshot outer p50 6.165 ms; summed read-chunk outer p50 3.220 ms for 3 chunks/3,046,309 bytes. Do not equate readChunk alone to total capture, or equate SPS1 with portable serialization. No physical memory-copy count or allocator/peak measurement was made.
- **Clock limitation:** native calibrated 512 actual consecutive delta observations per attempt (empirical minimum positive about 0.000030 ms/30 ns); browser 513 readings / 512 deltas per attempt (minimum positive about 0.005 ms/5 µs). These are empirical ticks, not a hard clock-accuracy guarantee. Of 4,020 enclosing selected call intervals (1,830 native; 2,190 browser) and 5,100 actual owner intervals (2,550 each), native had zero equal owner/outer endpoints and measured browser had **530 owner intervals with equal endpoints**, zero equal outer endpoints. Substantive selected totals/owner aggregates were positive and all containment/order/residual checks passed; the individual equal endpoints are resolution-limited, not zero-cost proof. In particular, warm-open begin-import owner p50 is zero-coded at **all three sizes** (46 / 49 / 41 equal owner intervals at 1k / 10k / 50k); its median owner duration is unresolved below the empirically observed clock step, not an exact zero or proof of instantaneous begin-import. The complete stage table preserves the numerical observations and per-stage counts, including this explicit limitation.

These comparisons use no ordinary uninstrumented timing statistics, cross-editor baseline, hardware repetition, DOM/render/IME/input-to-paint, collaboration, persistence, memory peak, mobile, browser-general, capacity or release support claims. Earlier #109 native engine and #118 codec-only measurements are separate studies, not missing intervals in this one. #136/#137 actual engine parity remains separate; #138 successful rich workloads do not replay history or prove all typed rejection scenarios.

## Identity/mismatch controls and lossless retained evidence

Two separate actual owning preflight contrasts refused **before** browser execution and are outside the formal denominator: wrong approved measurement profile (`expected-record-shape`, negative-profile.json, 817 bytes SHA `aba94686e7d25f3ca13286ee31a5d634e55b00833a36b53eb2bce090b3312ccd`) and changed exact corpus (`fixture-digest`, negative-corpus.json, 2215 bytes SHA `6b21bd14a23ae4f21076bde91dd8f14a072a5d4c5879f47ebd65564910cf9275`). Both actual comparison statuses Inconclusive, browser runtime Not run. Independent QA retained the actual 36-equivalence baseline and 18 contrast/calibration controls, including actual equal-tick observations, no-run mismatch controls, disposable copies of actual output/artifact/probe/clock/chronology/order records, missing/repeated/extra arm and no-replacement schedule calibration, including unavailable required probe, actual semantic failure versus Not run and timing inconclusive. Calibration never fabricates real timing or a passing missing target. The separately reviewed independent receipt sidecar and retained QA projection are distinct from the broader actual formal run.

The terminal formal result `result.json` is exactly 61,228 bytes, SHA `01cab5d7424df892f6a9823b3c4ab3e92b896a6b34a4e0def3bf69112aa7eaab`; `identity.json` 4,865 bytes SHA `2e9f82bef6bf314c9ac4199f1973cf2d0e0c358a77f9188448dc1bc4ec394601`. Full original raw **30,814,333 bytes** SHA `117f1191fedebc3c7fcdafd92a33a916462c8103ad69d7e385ec65c5321dc812` is retained losslessly as formal-01.jsonl.gz through formal-36.jsonl.gz, 20 complete contiguous actual arms (10 pairs) per part, exact original row order. Separate original equivalence raw 1,830,260 bytes SHA `0bc1e150419a01a0b14b4b7999dfedab4d2721036a85e6cb9a2d45095cc9e7c5` is equivalence-01 through equivalence-03, 12 rows each; terminal equivalence-result.json 5,174 bytes SHA `cece2736233f560e8573cdf81991ad544e450afd708a6415700070bcecc33686`. The manifest pins every packed and raw part and exact relative order; deterministic gzip level 9, mtime 0, original filename empty. Independent decompression and recompression of all 39 parts verified exact original streams. Preserve producer metadata original receipt hashes; local absolute invocation strings are omitted only from reviewed public metadata projections. Native build, measured/ordinary producer+approved identity, actual refusal records and independent QA projection are separately pinned.

Read-only verification of the retained archive (no new product run):

```sh
python3 -B benchmarks/wasm/package-boundary-evidence.py --verify   --output benchmarks/wasm/results/matched-boundary-v1
```

For an explicit local raw reconstruction into a fresh external directory, decompress formal and equivalence parts in numeric order without newline normalization or concatenating them into one dataset, rehash exact bytes against manifest-v1.json, and keep the actual terminal result/identity files alongside each campaign's reconstructed stream. Only the 720 formal rows are admitted to performance statistics. For a new actual run use the exact [preregistered protocol](../../measurement-protocol-v1.md), clean candidate source, fixture generation, separate actual native and independently verified browser producers, 36 actual equivalence attempts and the fixed ordered formal procedure. Rebuild, run and preserve new actual artifact identities; a static archive readback is not a new runtime.

**Independent review and gate:** postcollection formatting, locked metadata, strict default and feature native compile/check, wasm32 feature compile-only, dependency/repository checks, focused static driver controls and archive verification are separate from the actual timed runtime; their source and receipts are pinned in verification-v1.json. No full workspace runtime rerun is claimed. Actual scoped measurement admission is not a performance target or owner phase decision. SQA-S1 must separately review accepted predecessors, candidate-impact and actual paired native/browser transaction/history/refusal/portable semantics. No S2, public history API, customer data, packaging or product launch approval follows from this report.
