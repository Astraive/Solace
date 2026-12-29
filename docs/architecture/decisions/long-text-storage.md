# CORE-029: retain simple long-text storage

**Decision: keep the existing simple Rust RichText representation.**
[CORE-029 #110](https://github.com/Astraive/Solace/issues/110) is an
experimental native leaf study, not a production rope integration,
offset-contract change, codec change, full document optimization or
supported-platform qualification.

## Considered approaches

1. Existing actual immutable unmarked RichText String and
   `replace_rich_text` (CORE-012): accepted local scalar/EGC boundary,
   projected byte quota and admitted result.
2. Test/bench-only experimental scalar-boundary segments (~4KiB),
   immutable Arc payload sharing and checked prefix positions.
   It explicitly refuses marked input. Crucially, each edit still
   flattens old text and validates exact current boundaries via the
   accepted Unicode-17 whole-string offset table. Segment-local grapheme
   inference is invalid across combining and ZWJ boundaries; the actual
   negative calibration confirms that. No production source or public
   artifacts changed.

## Actual evidence and recommendation by workload

The [native comparison result and exact raw receipt](../../../benchmarks/long-text/results/native-study-v1/README.md)
records 360/360 correct actual reset-process attempts, 180 paired trials,
six cells with 30 valid pairs each. Both arms match the same independently
authored immutable UTF8 and exact Unicode coordinate/refusal checkpoints
across ASCII and mixed content through combining and ZWJ seams, full scalar
and EGC controls, byte quota, and unchanged old value. Candidate marked
admission explicitly refused; cannot claim production feature parity.
See that receipt for p50/p95 of each actual valid-edit trace, index
construction/query and owned UTF8 transfer preparation, scoped process
RSS/HWM, paired ratios/CIs and exact source/toolchain/artifact identities.

| Original text bytes | ASCII | Mixed Unicode |
|---:|---|---|
| 65,520 | Keep simple; scoped edit ratio/CI does not pass. | Keep simple; no complete measured advantage. |
| 524,280 | Keep simple; observed candidate edit ratio unfavorable. | Keep simple; edit/index/export criteria not met. |
| 1,048,560 | Keep simple; no complete measured advantage. | Keep simple; observed candidate improvement insufficient/CI crosses 1. |

Predeclared minimum scoped advantage requires median paired edit ratio
≤0.85, 95% CI upper ≤0.95, no material p95 index/export regression,
RSS median limit and actual shared payload witness. All six cells fail
the complete threshold. Whole-process retained RSS/HWM is coarse,
sampled after edit verification before final indexing/export preparation;
not allocation count or physical owned heap. Actual owned UTF8 transfer
is preparation, not portable serialization. Shared host contention and
uncontrolled thermal/power/runtime state limit inference to this exact
native observation.

The experiment demonstrates true immutable untouched segment sharing,
but current global old-text validation and index construction still cost
full-string work. A distinct research proposal could evaluate a
Unicode-17-aware incremental global coordinate index with seam-state
validation, equivalent marked semantics, bounded segment rebalancing and
matched costs in actual edit/session paths. Do not adopt speculative local
grapheme counts or alter offset semantics. The actual
[CORE-028 native transaction measurements](../../../benchmarks/engine/results/native-cost-v1/README.md)
also exposed stage full-model copies. Changing leaf storage alone cannot
justify a zero-copy core claim. Prioritize distinct evidence of reduced
actual staged model cost and full fidelity before any production storage
change. No new production storage choice other than maintaining current
representation, and no browser/WASM, codec, platform, release or deployment
claim.
