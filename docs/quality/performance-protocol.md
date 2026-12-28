# Editor benchmark protocol and claim limits

**Status: proposed design for [QA-003](https://github.com/Astraive/Solace/issues/50).**
This specifies a future benchmark, not a harness run, product result, or
platform qualification. Use the [benchmark guide](../guides/benchmarking.md)
for scope and the [QA-001 target matrix](target-matrix.md) and
[fixture conventions](fixture-conventions.md) for evidence identity.

## Register comparable cells before running

A cell is one fixture revision and scenario, one exact target, one feature
profile, one cache/start state, and one metric. For each proposed pairing,
pre-register:

| Required field | Pin and check |
| --- | --- |
| Candidate and baseline | Solace commit, toolchain, lockfile, and release artifact digests; Tiptap package, ProseMirror dependencies, extension and shell versions, lockfile, and bundle digest. Record build flags, production mode, and instrumentation for both arms. Until exact versions and artifacts are available, mark the cell Not run; do not compare with a floating/latest baseline. |
| Functionality | Same visible content and layout inputs, formatting/extension set, selection, history, clipboard and input behavior required by the trace. Use identical fonts/assets, viewport, device pixel ratio and zoom. Disable sync/persistence for both local-only hosts; if both support a matched service configuration, register that separately. Do not disable a behavior one arm needs to pass the trace. |
| Runtime and hardware | Match machine or physical device, CPU/GPU/RAM class, OS/build, exact browser/engine or host/WebView version, input device/IME, and accessibility settings as applicable. Record power mode, battery/charging state, thermal rule, foreground state, background load, and actual display refresh rate. Measure fixed 60 Hz and 120 Hz cells separately and flag variable refresh or mode switches. |
| Inputs and procedure | Pin fixture ID/revision, generator, seed, exact input digests, normalized starting and expected document snapshots, input trace, starting viewport/scroll/selection, cache rules and automated or physical input modality. Record conversion and extension configuration for the Tiptap arm. |
| Analysis | Name the primary metric, target budget if any, percentile estimator, pairing and randomized order seed, repetition floor, valid-pair rule, exclusions, confidence interval procedure and smallest effect of interest before collecting samples. Record raw evidence, including rejected attempts. |

For a controlled Tiptap comparison, use both local-only production browser
hosts on the same machine, browser, refresh mode and settings. Unsupported
operations, unmatched behavior, unverified conversions or dissimilar
host environments are **non-comparable**, not evidence that either editor
is slower. A Tauri WebView row is separate from the standalone browser.
Native iOS and Android rows require physical hardware and release builds.
Browser viewport emulation or a simulator is supplemental and cannot qualify
either device. A native adapter must not be compared with a browser-hosted
Tiptap result as an equivalent platform implementation.

Use any Notion measurements only as separately labelled **observations of
the visible end-to-end experience** on the named build and conditions. Record
network, cache, hosting, and feature differences. Do not include those
observations in controlled Tiptap/Solace estimates, isolate alleged Notion
engine costs from them, or make claims about its implementation.

## Workload bank and correctness gate

Plan deterministic, synthetic documents at **1,000, 10,000 and 50,000
blocks**. Cross plain and rich content when the scenario applies: marked
text, headings, lists, and deep/wide nesting. Include a long text block, known
text lengths and Unicode/IME sequences; separately identify media bytes if
enabled. Record exact depth, per-type counts, seed, byte sizes and any
intentional exclusions. Start each repetition from the declared snapshot,
cursor/selection and scroll state.

| Trace family | Required checkpoints before timing is eligible |
| --- | --- |
| Startup/open and first edit | Initial canonical content/marks are rendered, focus and caret are ready, and a known edit renders and commits the expected document. A shell paint with no editable content is not completion. |
| Typing, composing, insertion/move, paste | Verify visible characters and marks, caret and selection endpoints/direction, canonical document and block order after each declared operation. Check IME commit/cancellation and clipboard expectations on the appropriate trace. |
| Cross-block selection, undo/redo | Verify the rendered highlight, anchor/focus and selection direction, resulting formatting, history behavior and canonical document for each declared checkpoint. |
| Scroll with edits and reopen | Verify scroll destination and visible content, focus/caret/selection preservation as declared for each step, plus final document and render state. Reopen in the same declared local or persistence profile. |

Use shared semantic fixture labels and explicitly map adapter-native
positions and representations to the fixture expectations. Normalize only
documented representation differences that do not change behavior. Compare
formatted output, caret, selection, and document expected vs. actual for
**every** timing result; an intentionally absent selection must also be
verified. Capture failure and incomplete observations; exclude them from
all speed statistics, but retain their time and disposition. A functional
failure in a required trace prevents a target pass or comparative claim for
that cell, even when its remaining correct samples look fast. Report input,
render, history, accessibility or capability gaps separately, not as a
performance advantage.

## Run and capture

1. Prepare one blank, repeatable starting state per repetition. **Cold**
   means a fresh process and declared reset of user profile, asset and cache
   state (state OS cache treatment explicitly). Do not warm the editor before
   the cold measurement. **Warm** means a predeclared, identical count and
   type of untimed openings/actions with declared asset-cache reuse, followed
   by a fixture reset. Keep the first cold operation in its own sample cell;
   never silently mix it into a warmed series.
2. Measure at least **30 valid paired, reset repetitions per cell** for
   comparison, or **30 valid independent reset repetitions** per
   single-artifact budget cell, not 30 keystrokes from one editing session.
   One pair is two matched runs on the same target, one per editor. Before
   running, fix the total scheduled pair count, invalidation rules and any
   whole-batch repeat policy. Balance the arm order using seeded, shuffled
   blocks of AB and BA, and record run order, cooldown or thermal recovery,
   and timestamps. Independent starts are required; repeated events within
   a run are not independent runs. A failed/incomplete attempt does not count
   toward the floor; insufficient valid data means no claim.
3. Keep valid high/low samples, including editor-induced pauses such as GC.
   Exclude only declared measurement/setup failures such as a missing
   timestamp, external interruption or refresh-mode switch. Document each
   exclusion for both arms and invalidate the whole affected pair when either
   arm is invalid. Retain raw data and show the count/reasons, including
   any newly discovered confound found after collection. Do not discard
   outliers ad hoc or keep sampling until a desired result appears.
4. Confirm the timing path with a calibration trace before comparing
   artifacts: align platform/OS input and presentation clock domains and
   correlate frame capture to the actual first correct glyph/caret. Detect
   a deliberately wrong selection and a handler-only trace and check both
   are rejected. Predeclare any instrumentation tolerance and use identical
   collection settings across compared arms; if the timer cannot resolve the
   claimed effect, hold the claim.

## Metrics, budgets, and permissible claims

| Metric | Definition and report |
| --- | --- |
| Visible input-to-paint | Milliseconds from the declared platform input timestamp to presentation of the first frame with the expected glyph/caret/selection. On multistage input, pin which phase starts the clock. For repeatable typing, preselect the measured event per repetition; report p50/p95 and sample count for each cell. An engine callback, handler end, or scheduled animation frame alone is not presentation. |
| Startup/open | Milliseconds from the declared mount/open boundary to the first usable, correct edit. Report cold and warm separately. Attribute download, WASM initialization, decoding and rendering only when instrumented. |
| Frame delivery | Presentation intervals in milliseconds and missed refresh opportunities / expected refresh opportunities over the same predeclared steady edit/scroll window. Pin the platform frame-timeline method and timestamp tolerance. Record p95 intervals per run and across-run distribution of these summaries; report frame count and run count separately. |
| Engine, bridge and serialization | Use distinct timers for native Rust and browser engine operations, JS/WASM call and transfer, and snapshot/change-set encode/decode. Report exact operations, bytes, metric-specific sample count and distribution. These results never stand in for visible input-to-paint. |
| Memory | Record peak and retained samples over the declared open/edit/reopen sequence. Name profiler, scope, measurement interval and units; distinguish process footprint and JS heap. Do not call a sampled peak a total physical peak. |

Treat **16.67 ms at 60 Hz** and **8.33 ms at 120 Hz** as nominal frame
interval budgets (1000 / refresh rate). A future frame-budget claim is
limited to a named supported device/display mode and metric: for example,
the p95 of per-run p95 presented-frame intervals must fit the declared
interval within the predeclared measurement tolerance, with the missed-frame
rate disclosed and any applicable gate met. Report actual refresh rate and
configuration. A 120 Hz target requires verified presentation mode and real
device evidence; no 120 Hz support follows from 60 Hz. This does not
guarantee frame throughput, input-to-paint, sustained thermal behavior or
unlisted workloads. A separately predeclared input-to-paint budget applies
only to that latency metric.

Disclose the metric and effect (milliseconds and relative change if the
denominator makes it meaningful), artifact/version IDs, fixture, exact
supported target, cold/warm state, valid and attempted pair counts and
paired uncertainty. For the primary metric, predeclare the estimator, e.g.
nearest-rank p95 for each arm and a paired-run bootstrap for the p95
difference. A claim of improvement requires the relevant interval to exclude
no improvement and meet the predeclared minimum practically meaningful
effect. If claiming many metrics or cells, identify the planned primary
comparison and mark exploratory estimates separately unless the analysis
predeclared how multiplicity is handled. Use whole-run pairs for resampling,
not repeated events within a session. Results with unknown parity, inadequate
sample count, incorrect outcomes or an inconclusive interval do not
support a comparative claim; smoke runs and synthetic calibration do not
establish speed. Attach the raw timing and correctness record to a
[verification receipt](../project/management/delivery/verification-receipts.md)
so a reviewer can reproduce the analysis for the exact target.

## Design review examples (no benchmark was run)

Compare the following two proposed arms before constructing either timing
cell. They describe a common procedure, not available installations.

| Plan item | Solace browser arm | Tiptap browser arm |
| --- | --- | --- |
| Hosting | Production local-only browser build with exact package and WASM digest pinned | Production local-only browser build with exact package, ProseMirror/extension and bundle digests pinned |
| Fixture import | Generated native input with the key mapping from stable fixture labels to document blocks | Versioned fixture conversion with an explicit mapping to equivalent nodes, marks, and selection positions |
| Procedure and expected results | Same 1,000-block rich-text trace, type/mark and forward/backward selection checkpoints; shared expected render and canonical state | Same trace and checkpoints after conversion; reject the pairing if an operation or visible outcome is not equivalent |
| Timing conditions | Same exact target, features, host settings, cache state, input source, presentation calibration and paired order | Same exact conditions; declare any exception and withhold the matched comparison |

| Proposed experiment | Desk-check disposition |
| --- | --- |
| A local-only 1,000-block rich trace includes middle-of-text typing, mark toggling and forward/backward cross-block selection. Both production hosts use one exact browser/OS/hardware configuration, identical visible features, and the same expected format, caret, selection and document checkpoints. Both version sets, bundle digests and trace/fixture digests must be pinned. | Matching in design. Eligible for a future controlled Tiptap comparison only after the pins, conversion parity, direct presentation calibration and correctness are verified. No versions or timings are fabricated here. |
| A Solace dev build with debugging/tracing runs against a Tiptap production build. | Non-comparable environment: use matched production artifacts and instrumentation before evaluating a performance difference. |
| An apparently fast run produces the right text and marks but drops the selection or moves the caret. | Correctness failure; retain the failed evidence and exclude it from the comparison. A valid document alone cannot make the timing evidence eligible. |
| A 120 Hz claim uses only a 60 Hz physical run or a desktop viewport emulation of a phone. | Unsupported target; no 120 Hz or native-device budget result. |
