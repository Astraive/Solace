# WASM-014: retain the ordinary typed command and delta frames

**Decision: keep the existing typed SDP1/SCP1 frames; do not adopt SCF1.**
[WASM-014 #139](https://github.com/Astraive/Solace/issues/139) is a test-only
bounded browser conversion comparison, not a transport implementation or
change to the ordinary ABI5 owner, public SDK, dispatch or patch contract.
No new dependency, opt-in product mode, default or API is introduced.

## Candidate and methods

The [predeclared protocol](../../../tests/browser/wasm/command-framing/README.md)
compares the existing owned typed-frame copy with a versioned 16-byte SCF1
envelope containing one browser-native deflate-raw stream, selected rather
than inventing another representation of command semantics. A candidate
round trip must reproduce the exact original typed bytes and satisfy the same
finite role/version/extent checks before the genuine ordinary bridge can
receive them. The test-only limit is 4096 bytes of input and 8192 bytes of
compressed payload. It is not a product parser, security mechanism or new
authority. Both arms exercise the same genuine ordinary ABI5 owner with fresh
registry/handle and exact matched commands and complete deltas.

Three independently pinned original synthetic cases: mixed edit (eight
ordered patch records), backward selection with NoChange, and rich 1,000
blocks with one text splice. Both arms require actual complete initial and
final SPS1 snapshots, canonical portable export, exact local revision/stamp,
selection and typed SCP1 bytes, cleanup and paired equality. There are 30
independent reset pairs per case, balanced 15/15 by arm order and globally
ranked by the predeclared seed. The successful protocol uses one fresh local
sandboxed page/context per matched pair (one browser process), independent
owner in each arm, with calibration controls in a separate context.

Time measures actual host conversion windows only: command pack/unpack and
delta pack/unpack. Baseline is an owned copy of each typed frame; the candidate
includes native compression/decompression stream processing, wrapper/header
and copies. No timing of actual dispatch, correctness/model/hash/readback,
initialization, page setup, calibration, network or editor latency. Total
conversion is the per-attempt sum of the four measured intervals, not a sum
of distribution quantiles. Output sizes are both raw and actual framed bytes,
including SCF1 headers, not network traffic. The shared host was x86_64,
AMD EPYC 7763, 9 observed logical CPUs, 10,206,448 KiB system memory,
Chromium 156.0.8078.159, Playwright 1.62.0. Peers deferred overlapping heavy
runs during the observation, but neither dedicated hardware nor absence of
outside contention is claimed. All 90 pages retained 513 clock readings with an
observed minimum positive step about 0.005 ms. Across 720 actual conversion
intervals, 24 baseline intervals have equal endpoints; none in the candidate.
These are unresolved at observed resolution, not zero cost. No inference about
small durations below clock resolution.

## Complete result: protocol revision 2

Actual **90/90 matched pairs, 180/180 chronological arms**, all 30/30 per
arm/case. No replacement or missing slots. Independent QA and release reviews
recomputed all exact restored frame bytes (including raw deflate stream EOF
and no trailing bytes), observed model/final projection and paired semantics,
order, clock intervals, distributions and terminal cleanup. All 90 contexts
closed; real browser closed; local traffic only, no page/console errors,
actual sandbox arguments and unchanged source/artifact postflight verified.

Bytes are constant per case/arm across the 30 valid observations.

| Case | Baseline command / delta / total bytes | SCF1 command / delta / total bytes | Total bytes saved |
|---|---:|---:|---:|
| Mixed | 324 / 447 / 771 | 210 / 259 / 469 | 302 (39.2%) |
| Backward NoChange | 151 / 183 / 334 | 137 / 144 / 281 | 53 (15.9%) |
| Rich 1k | 177 / 205 / 382 | 146 / 157 / 303 | 79 (20.7%) |

Actual host conversion milliseconds as min / p50 / p95 / max, nearest-rank;
n=30 for each row. Values below are rounded for display; 0.000 denotes an
observed unresolved equal-clock interval, not zero-cost conversion.
The complete [numeric summary](../../../tests/browser/wasm/command-framing/evidence/formal-summary.json)
also retains counts and equal-endpoint counts.

| Case | Arm | Command pack | Command unpack | Delta pack | Delta unpack | Total conversion |
|---|---|---|---|---|---|---|
| Backward NoChange | Baseline | 0.035/0.085/0.550/1.170 | 0.000/0.005/0.120/0.130 | 0.000/0.015/0.090/0.195 | 0.000/0.005/0.025/0.045 | 0.050/0.115/0.590/1.190 |
| Backward NoChange | SCF1 | 1.655/3.065/10.910/31.880 | 1.185/2.165/6.780/12.055 | 1.140/1.965/10.920/37.805 | 0.920/1.705/9.080/9.885 | 6.080/9.820/36.905/44.205 |
| Mixed | Baseline | 0.035/0.070/0.225/0.405 | 0.000/0.010/0.015/0.055 | 0.005/0.015/0.060/0.185 | 0.000/0.010/0.025/0.050 | 0.060/0.110/0.255/0.615 |
| Mixed | SCF1 | 1.445/3.370/8.970/11.885 | 0.925/2.160/5.470/7.465 | 0.825/1.825/4.910/11.655 | 0.855/1.475/6.420/7.250 | 4.605/9.400/26.690/30.265 |
| Rich 1k | Baseline | 0.065/0.105/0.520/2.785 | 0.000/0.010/0.095/0.160 | 0.010/0.015/0.040/0.045 | 0.000/0.005/0.015/0.070 | 0.085/0.145/0.565/2.910 |
| Rich 1k | SCF1 | 2.000/4.165/8.540/9.000 | 0.990/2.110/7.090/8.785 | 1.195/2.075/5.185/5.450 | 0.965/1.830/6.865/8.350 | 5.580/10.845/21.220/25.810 |

The option saves these exact small-frame bytes but incurs substantially
larger local conversion cost on the observed host distribution. Do not add
asynchronous stream/framing machinery to the product on this evidence.
There is no actual transport/network benefit established, no end-to-end
edit or owner latency measurement, and no product performance/SLO or
cross-platform claim. The viable candidate is worth revisiting only under
a separately approved real transport workload, version compatibility and
bounded corruption/drift controls, with matched total costs and independent
review. Keeping the current typed baseline avoids this speculative complexity.

## Actual negative controls and chronology

Both calibration runs observed malformed magic, unsupported version, wrong
role, nonzero reserved byte, truncated frame, mismatched unpacked extent
and a valid re-encoded but altered typed command. All seven refused before
dispatch, actual live owner/context/model remained unchanged, and a later
ordinary valid edit succeeded. Actual late-invalid ordinary command in both
arms returned typed invalid-range / not-scalar-boundary at operation 1 after
the genuine mixed edit, with unchanged revision/model and real cleanup.
Calibration is excluded from all formal timing.

| Distinct actual scope | Result |
|---|---|
| Test-first pure SCF1 import | Failed: missing module, actual log digest retained. |
| Pure finite framing/copy tests (Bun) | Pass 2 tests, 16 expectations. |
| Original producer identity preflight | Exit 4 Not run: human receipt scope and semantic manifest scope differed. No browser/attempt. |
| Protocol revision 1 calibration | Pass, 3 pairs/6 arms, actual controls. |
| Protocol revision 1 formal | Exit 1 Inconclusive at ordinary initialization of backward-nochange-04 baseline, after 62 complete pairs/124 successful arms; 1 failed arm, 55 unattempted. |
| Protocol revision 2 calibration | Pass, separate 3 pairs/6 arms and actual controls. |
| Protocol revision 2 formal | Pass, separate complete 90 pairs/180 arms. |

The earlier failed initialization's underlying reason is unknown: its prior
runner discarded the exact loader diagnostic and did not reach terminal
traffic/source-artifact postflight. A distinct new page-lifetime procedure
with bounded actual diagnostic and cleanup observation was predeclared,
calibrated and independently checked before this separately scheduled run.
It is not a diagnosed product fix, replacement, continuation, or evidence
that the earlier failure was caused by page lifetime. Never pool the 62
partial pairs into the qualified 90 or impute unattempted values.

## Evidence and reproducibility

[Archive and verification instructions](../../../tests/browser/wasm/command-framing/evidence/README.md)
retain every original actual receipt and chronological raw arm, including
the preflight refusal, historical partial/failed/unattempted slots, both
calibrations and the complete separate protocol2. Exact artifact and source
pins are in the [archive manifest](../../../tests/browser/wasm/command-framing/evidence/archive-manifest-v1.json).

The actual earlier ordinary ABI5 artifact was emitted at
`789dcd055db7268556c0ece4afa24a949567463e`,
tree `fe7eabee89e26cd7a9690119fd8e0a247e002741`, source build pair
`3458ad4c3dfc39c6a33549c4e02046d3526fb13970abd792225e30a248e1071f`.
Its build-only receipt reported browser Not run. This new actual browser
comparison used that same independently byte-verified unchanged artifact,
not a new artifact build attributed to the research source. Protocol2
measured local revision `d3efe8b945e0bf1d0b940fe5d7506d694bf0cb83` with
tree `e8f19c0bc2b8f753cb5cb05aff1828c502d03db2`, exact procedure source
pins and earlier/current ordinary build-input equivalence. The later
evidence and decision docs are not part of the measured revision, and
normal integration commit IDs need not equal the measured local ID.
