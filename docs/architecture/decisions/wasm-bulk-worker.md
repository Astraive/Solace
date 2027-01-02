# WASM-017: bulk exchange in a dedicated browser worker

Status: research candidate, not a new default or a product worker API.
Issue: [#322](https://github.com/Astraive/Solace/issues/322).

## Decision boundary

Keep the ordinary editor and synchronous checked dispatch route unchanged.
A separate dedicated module Worker is worth evaluating for bounded, explicit
bulk **known portable import, preview and canonical export / SPS1 snapshot**
work on the existing explicit ordinary ABI5 exchange profile. A worker owns
its own registry, binding, document, transfer and completion tokens; the
main realm neither borrows nor serializes them. Neither result bytes nor
matching document/revision labels constitute transferable authority.

The comparison is deliberately not an editor offload architecture, a
new codec/schema, a concurrent writer, a persistent store or synchronized
state. It is not a recommendation to move a keystroke, selection or DOM
mutation through a worker. The host may keep the existing direct path,
including when an explicit worker request is unavailable under CSP;
the alternative is a deliberate fresh direct job, not a silent fallback
after a partly admitted worker mutation. No automatic result installation,
merge, arbitrary import, recovery command, worker pool or transferable
native handle.

## Reproduction and evidence

The original independent expected-only contract is
[bulk-worker-fixture-contract.json](../../../tests/browser/wasm/bulk-worker-fixture-contract.json)
(43,270 bytes, SHA-256
`e760c61aa1c7284e1d0bec8c96e53d7f70c1d45045ecdff015a0f58f95a87240`).
It fixes only the 1,000- and 10,000-block exact historical synthetic
[WASM-011 fixture bank](../../../benchmarks/wasm/fixture-pins-v1.json) and
[reference recipe](../../../benchmarks/wasm/reference-fixtures.py), not a
real user's document or a current producer measurement. Exact pure
regeneration of twelve selected roles is separately admitted by the
runner, from the historical accepted source/manifest; no 50,000-block
case or new real-data workload. The current accepted source is
`bd23cff5ed2cf3736d3dc037832fedc1deedcbc4`. The independent second
source admission (17,146 bytes, SHA-256
`ca180956a2459de83756835dcb75c948ae34f6efbee089bb3112272fc063764a`)
is a separate prerequisite, not a revision of the original oracle.

[run-bulk-worker-browser.py](../../../tests/browser/wasm/run-bulk-worker-browser.py)
requires the separately actually emitted **ordinary** ABI5 artifact
from that exact producer source, independent receipt and approved-manifest
pins, eight actual physical roles, two build log pins, actual locked
archive bytes and exact consumer/product source identities. It does
not emit a producer, select profile 6, download a package, modify a lock
or accept a changed producer. Missing prerequisites are **Not run**;
never counterfeit a local receipt. The test-only local server serves
explicit paths and the pinned sandboxed browser refuses foreign routes.
Use a fresh external receipt directory; use only the verified pinned
Bun and Chromium, and the exact independently admitted producer/corpus.
The procedure is not a supported public package or deployment workflow.

Both realms execute the same actual wrapper, not a JavaScript model:
fresh binding and live count zero, bounded exact upload, known validated
preview with no admitted handle, explicit accept, canonical export,
complete SPS1 capture, close and teardown. Each actual chunk, scalar
context, exact complete output hash and local registry retirement is
checked against the independent oracle. A dedicated module Worker gets
an independently owned input copy through a transfer list, and sends
two owned result buffers back through transfer lists with sender
detachment observed; output verification on the host yields only a
readonly witness.

## Finite comparison and refusals

For each size alternate six AB/BA pairs in predeclared order, A direct
and B worker (24 jobs, independently created binding each). Keep
startup/wrapper/initialization, bounded operation and verification
phases, and the full host round trip separately labeled. Measure four
additional dedicated-worker round-trip echo cases (portable and SPS1,
each size) with no binding or native call; check both sender detachment
and exact bytes. Round trip includes scheduling, transfer and message
delivery, not isolated copying or a one-way cost. All actual timings
must be finite and nonnegative. Do not discard inconvenient rows,
subtract incompatible clocks, claim a speedup, assign a latency budget,
or infer real-device/keystroke responsiveness, memory or reliability.

The distinct control cases use:
- an actual accepted native ordinary edit on the main origin after the
  old worker result is ready but explicitly held; preserve the new
  current native owner, revision, selection and canonical output when
  the old worker result arrives and is refused;
- actual pending preview cancellation in the worker, followed by the
  genuine invalid-transfer acceptance refusal and normal local teardown;
- actual termination of a worker with pending preview and pretermination
  live count zero (no posttermination native count or leak claim);
- only a copied verifier input changed after actual output is verified;
  original bytes and origin stay unchanged, and no result is installed;
- an actual `worker-src 'none'` refusal and separate explicitly selected
  fresh direct result. No broader Worker unsupported claim.

The finite pure host gate tests use small literal ASCII inputs and
synthetic opaque owner/lineage reference objects, not engine outputs;
they verify bounded extent/digest and exact active job/generation,
whole origin context and reference identity before and after awaited
hashing. The actual stale control obtains opaque references only from
the real main ABI5 owner. This is a trusted test host contract, not
a sandbox for arbitrary hostile JS proxies or a security attestation.

Actual execution and evidence are separate from this proposed source
and expected-only decision. Until actual fresh qualified direct/worker,
controls and independent readback, no performance or runtime claim.


## Actual qualification outcome

The independently reviewed local optional research scope passed with
the original historical synthetic inputs and a separately actual
ordinary ABI5 producer. On exact corrected measured source
`b01e213019ef95535269291f994749d8ec0a1683`, the pinned sandboxed browser
executed all 24 predeclared direct/worker jobs, 4 transfer-only echoes,
and 5 independent actual controls. Both modes produced exact equal
canonical portable and SPS1 bytes, all actual transferred output
buffers were owned byte copies, and the native owner/result boundaries,
cancellation, stale and divergent outputs, and explicit CSP direct
fallback were observed. The first separate actual full run had a
reporting-only corpus receipt field defect, independently diagnosed.
Its original raw hash and uncorrected projected field are retained,
with the exact narrow correction and freshly measured current receipt
distinct.

See the [actual local qualification guide](../../../tests/browser/wasm/evidence/bulk-worker-v1/README.md)
and [qualification receipt](../../../tests/browser/wasm/evidence/bulk-worker-v1/qualification-v1.json).
All actual per-job timings are descriptive with the stated boundaries;
no superiority, cross-run timing comparison, SLO or product/default
support claim. The direct path remains the ordinary editing transport.
This is a qualified optional bulk-only workload and explicit
invalidation/termination evaluation, not admission of a production
Worker API.
