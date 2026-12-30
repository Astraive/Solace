# Native codec cost (CODEC-010)

This measures actual current known-only portable JSON encoding and decoding
separately. It does **not** measure transactions, ordinary compact handoffs,
initialization/file I/O, preview, opaque export, browser/WASM, UI, deployment,
or another editor. No throughput or latency budget is claimed.

## Fixed input and procedure v1

Use the same original synthetic SQA-S0 / QA-006 semantic input recipe, v1,
seed 20261228, at 1,000 / 10,000 / 50,000 live blocks: plain root paragraphs
and rich native nested groups, heading properties, bold marks, a 64KiB
leaf and original 20-byte decomposed/ZWJ/bidi sequence. The rich workload
matches the semantic recipe in [CORE-028](../engine/README.md). It is not a
claim that the edit and codec timers execute the same work.

[Independent fixture pins](fixture-pins-v1.json) retain original semantic
plan length/digest, model stats and separately predeclared canonical portable
v1 byte length/digest. The Python expected-byte recipe uses existing accepted
semantic input plan fields and fixed known ASCII keys and safe integers;
it is not a product serializer or a general JCS implementation. Native
bench-only direct typed construction builds the input at revision 1.
Actual codec decoding of those bytes starts its fresh lineage at initial
revision 0; portable data contains no runtime revision or lineage. Verify
every ordered root, block and parent/child identity, type, typed property,
exact text, mark runs, schema/profile and revision. Actual stage output
must match independent bytes and actual opposite codec roundtrip, beside
those independent semantic checks. Never generate the expected literal
from the measured encoder. The same golden input is used in both stages.

One sequential independent fresh native child per observation, 24 cells:
2 profiles × 3 sizes × 2 stages × 2 cache states, exactly 30 reset trials
per cell, 720 scheduled attempts, fixed seeded shuffle. No sample replacement
or post-hoc trimming. Child watchdog 45 seconds (includes setup/checks, not
a performance budget). Cold is the first selected codec operation after
untimed fixture set up/read; OS page cache is not flushed. Warm is one
identical untimed selected-stage call verified and discarded, then a fresh
identical reset snapshot/buffer. No opposite codec call in warmup. Warmup
does not add a sample. One timed call per child.

- Encode: actual `encode_snapshot` with exact v1 target, including its
  actual preflight/measurement/allocation/writing work, excluding fixture
  construction/admission, disk IO and output checks. Hold output through
  memory capture. Independently compare actual bytes and decode/verify
  after the timer.
- Decode: actual `decode_snapshot` of the exact independent golden, including
  actual grammar, semantic validation, admission, excluding file I/O,
  hashing and out-of-timer model/re-encode verification. Hold result through
  memory capture. Do not claim separate parser/core timings from this one
  integrated operation.
- Record actual canonical bytes length, input/output digests, model count,
  text bytes and mark runs, monotonic selected-stage nanoseconds and process
  elapsed time. Nearest-rank p50/p95; emit per-attempt MiB/s and summarize
  actual eligible observations, never convert a time percentile into an
  unrelated throughput percentile.
- Actual process VmRSS immediately before/after the selected stage and
  VmHWM after, from Linux `/proc/self/status`, coarse whole-process memory
  with fixture/reference/runtime/allocator and warmup costs included; not
  codec-exclusive heap or allocation count, and not general device capacity.
  Missing/inconsistent numeric memory or elapsed observations invalidate
  that sample. Any failed, mismatched or incomplete sample remains visible
  and cannot make a cell with fewer than 30 valid attempts Pass.

Pin exact source/tree/root lock/config, actual optimized Cargo compiler
artifact (size/SHA), toolchain/machine and fixture/procedure identities.
The shared-host CPU frequency, thermal and background contention are not
controlled. Process timing is descriptive only; no target support, latency
promise, cross-version or competitor performance comparison. Distinct
correctness/identity negative controls are separate from the formal sample
schedule.

## Reproduce

Run from a clean checkout. Use pinned Rust/Cargo, verified lock cache and
fresh external output directories. Build release benchmark without executing
a libtest substitute:

```sh
cargo bench -p solace-codec --bench codec_cost --no-run --locked --offline --message-format=json > /path/outside-checkout/compiler.jsonl
PYTHONDONTWRITEBYTECODE=1 python3 benchmarks/codec/test-run-codec-cost.py
PYTHONDONTWRITEBYTECODE=1 python3 benchmarks/codec/run-codec-cost.py --build-log /path/outside-checkout/compiler.jsonl --output /fresh/outside-checkout/codec-r1
```

The driver reads the unique actual optimized executable identity from the
Cargo compiler-artifact message, generates six matched golden inputs outside
the checkout, validates exact independent pins before and after, and records
identity/schedule/ordered JSONL/summary/result files. `--smoke` schedules one
trial per cell with status Smoke, never qualifying full measurement. An
unavailable artifact, dirty source, wrong fixture, failed round-trip, missing
or inconsistent observation, or invalid schedule cannot be filled with a
synthetic value. No arbitrary user files are used. The bench child may be run
against the generated **registered synthetic** fixture paths for separately
labelled wrong-size and altered-expected-byte calibration. Original large
payloads are deterministic generated data, not committed.

## Admission and provenance

The original source is the reviewed [SQA-S0 #84](https://github.com/Astraive/Solace/issues/84)
and [QA-006 #123](https://github.com/Astraive/Solace/issues/123) fixture recipe.
Authorized Solace native CODEC-010 contributor's new portable digest recipe
and bench procedures are original synthetic test material. Scope is this
known-only native Linux optimized reset-process study and repository
publication of sanitized evidence. No user/third-party input, broad license,
actual other runtime or target qualification follows. A changed source,
fixture, expected digest, tooling, scope or procedure requires independent
review and new applicable evidence. Keep all valid and failed fixed-order
observations, not only summaries.

## Recorded result

[Actual native cost observation r1](results/native-cost-v1/README.md) retains the reviewed exact source, artifact, fixed 720-attempt raw observations and independent summaries. This is a descriptive native codec-only result, not a timing budget or target acceptance.
