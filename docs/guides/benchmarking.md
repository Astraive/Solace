# Benchmarking the editor

**Status: test plan, not published results.** The benchmark harness and baselines do not yet exist. Do not claim Solace is faster than Tiptap, Notion, or another editor from the design alone.

## Compare the same work

Use generated, versioned fixtures with deterministic seeds at **1,000, 10,000, and 50,000 blocks**. Record the byte sizes, nesting, types, text length distribution, and any expected media size. Include plain and mixed rich-text trees (e.g. headings, lists, nested content and marks), deep/wide stress shapes, and a long text block. Use synthetic content; do not include real documents.

For each supported editor, make the setup functionally comparable:

- Pin the editor and dependency versions and use production builds with the same browser build, viewport, zoom, hardware, OS, and power mode. Record inspector and tracing configuration. Do not compare a dev server with somebody else's optimized build.
- Standardize enabled features, initial scroll position, input trace, cache state, and whether persistence or sync is enabled. Disable both editors' optional services for the local-only test, then measure a separately labeled, matched collaboration scenario if applicable.
- Measure typing in the middle of text, edits at different depths, short undo/redo sequences, block insertion/move, large paste, scroll, and load. Reset the fixture between runs and verify expected document, formatting, caret, and scroll behavior. Exclude or explain cases the baseline cannot perform equivalently.
- Run separate cold and warmed sequences. Fix and report repetition counts, randomize or alternate run order, report variance and sample counts, and retain raw timings. Repeat on at least one everyday machine and a real mid-range phone before making a platform-specific claim.

For Tiptap, publish the fixture conversion and extension configuration used by its host. Treat Notion measurements, if obtained, as separate end-to-end observations: hosted load, undisclosed internals and unmatched features do not make a controlled engine comparison.

## Measure the layers separately

| Metric | Measurement |
| --- | --- |
| Visible typing response | Input-to-paint in milliseconds: from platform input through the first frame with the intended glyph/caret result. Report p50 and **p95** with sample count. Validate the chosen instrumentation against rendered frames; event-handler duration by itself is not input-to-paint. |
| Engine edit cost | Measure native Rust and browser engine work separately for the same trace. Exclude DOM work and separately time the WASM/JS call and data transfer. |
| Serialization | Time and byte count for snapshot encode/decode and operation/change-set transfer. Distinguish initialization from ordinary keystrokes; record any whole-document copies observed. |
| Startup and opening | Cold and warm startup to first usable edit; separate download, WASM initialization, parsing, and rendering where instrumented. Compare the same cache and offline/online conditions. |
| Memory | Peak and retained memory through load, editing, and reopen cycles using a named profiler and sampling method. State what the measurement includes (e.g. whole process versus JS heap). Do not call a sampled or heap-only value the total peak. |
| Scrolling and frame delivery | Frame times and dropped-frame frequency for a scripted scroll and edit sequence. Report display refresh rate and test actual devices, not only desktop mobile emulation. |

## Performance goals and correctness gates

Aim for interactive typing within a frame in the supported workload, with a healthy **60 FPS on mid-range Android** and **120 FPS on supported devices** where the platform permits it. A 60 Hz frame is about 16.7 ms, and a 120 Hz frame about 8.3 ms. These are budgets and evaluation targets, not measured guarantees; frame throughput does not substitute for input latency.

Validate IME composition and cancellation (including multistage input), Unicode grapheme editing, selection across blocks, keyboard navigation, touch selection, screen-reader behavior, and clipboard round trips. On mobile, include real native software keyboards and accessibility tools in release builds. A passing editor-core benchmark cannot establish these guarantees. Record fidelity regressions next to timing regressions and reject a result that achieves speed by dropping required behavior.

## Record the result

Keep a receipt with commit and bundle identifiers, fixture seed and counts, baseline versions, device/runtime context, configuration, command or replay steps, raw result location, correctness verdict, and gaps. Separate smoke runs from comparable benchmarks and do not mix desktop with mobile results. Only publish comparisons with identified workloads, repeatable evidence, and disclosed limits.
