# Independent WASM-011 receipt admission

This QA sidecar reviews the owning measured source and actual retained
receipts **after** a terminal campaign. It does not invoke a native or
browser runtime, compile an artifact, regenerate fixture expectations,
replace an attempt or edit a measurement. The actual measured source
is preserved separately from the later review code and evidence. Use an
exact clean checkout of the measured tree, including its original source
identity (or an independently proven hosted tree-equivalent checkout);
the original measured revision remains the identity in the actual
receipt. Do not run this review against a live campaign archive.

## Independent admission

- Independently re-derive the fixed seeded rank and exact 360 paired
  identities / 720 attempt order, with 15/15 arm ordering in all twelve
  cells. Reject duplicate, extra, reordered, shifted or mismatched
  identities without a last-write-wins index. Missing suffix slots are
  explicitly Not run. Verify actual UTC process chronology is sequential,
  not a latency measurement. A stopped campaign has no admitted cell
  merely because a subset of the planned slots exists.
- Bind exact source tree, lock/config, fixture and schedule pins, actual
  terminal receipt and unmodified raw archive extent/digest. The review
  independently binds every actual browser observation to the recorded
  approved artifact/source/procedure identities, real sandboxed local
  runtime and exact named profile. Independent rehash of the actual
  original producer artifacts themselves is a separate release review.
- Independently compare the actual known rich selected outputs and
  logical binary body traffic against fixed pre-execution identities,
  including actual browser preview, fresh context, complete snapshot /
  adoption, canonical export and ordered compact edit/selection. For
  native, the owning runner inspected and pinned actual output files
  before it removed successful temporary data; this sidecar verifies
  those recorded exact actual digests, not an invented rehash of deleted
  files. Original fixture expectations are never actual observations.
- Keep original owner-row status and producer-reported status separately
  from independent semantic and comparison status. An actual observed
  wrong semantic output is Fail; missing/mismatched identity or
  incomplete target observation is Not run for qualification. An actual
  correct semantic observation can still be timing Inconclusive if the
  required probe or clock resolution is unavailable. No missing arm is
  replaced or silently counted. Failed raw observations remain preserved.
- Independently rederive the ordered expected selected call inventory,
  actual raw enclosing/owner intervals, tag order/nonoverlap/containment,
  actual empirical clock observations and nonnegative residual. Equal
  endpoints are retained as resolution-limited samples, never evidence
  of zero cost. Ordinary uninstrumented browser owner/residual values and
  named host-only owner/residual values stay null, not synthesized zeroes.
  Only derived floating aggregates allow the explicitly tiny relative
  (1e-12) or absolute (1e-9 ms) rounding comparison; raw interval
  validity and nonnegative residual are strict.
- Match independent per-cell complete pair counts and summaries to the
  original measured terminal summary. Review each cell's attempt and
  invalid/missing disposition, actual logical bytes/body counts and
  observed quantization separately. Do not turn the sum of selected API
  calls into end-to-end latency, name residual as pure JS, infer cache
  hits from requests, claim physical copy counts, or compare products,
  other devices, other workload shapes or a performance target.

## Reproduce only after terminal measurement

```sh
python3 benchmarks/wasm/independent-review/review-static-fixtures.py \
  --measured-source "$MEASURED" --materialized-fixtures "$FIXTURES"
python3 benchmarks/wasm/independent-review/test-review-boundary-evidence.py \
  --measured-source "$MEASURED" --equivalence "$EQUIVALENCE" \
  --negative-profile "$NEGATIVE_PROFILE/attempt-receipt.json" \
  --negative-corpus "$NEGATIVE_CORPUS/attempt-receipt.json"
python3 benchmarks/wasm/independent-review/review-boundary-evidence.py \
  --measured-source "$MEASURED" --campaign "$EQUIVALENCE"
python3 benchmarks/wasm/independent-review/review-boundary-evidence.py \
  --measured-source "$MEASURED" --campaign "$TERMINAL_FORMAL"
```

For a stopped campaign with no terminal result, explicitly pass
`--interrupted` only after the archive is no longer writing; missing
slots and lack of final identity are not a passing measurement. The
review checks the unchanged archive before and after the read, and
returns Inconclusive.

The calibration cases change only disposable copies of actual retained
equivalence observations (including exact output/identity, raw probe,
clock and chronological/order/missing/duplicate controls); pure
schedule-only controls do not fabricate runtime data. The actual
separately retained wrong-profile and wrong-corpus preflight records
show that a browser target did not run. Actual positive equal-tick
observations are recognized without inventing zero-cost attribution.
Neither calibration nor an equivalence pass is a formal timed pair.
The measured source, formal terminal result and separate review
disposition belong in the final qualification inventory. No S1 owner
decision follows from a sidecar accepting a receipt.
