# Independent native and browser parity review (QA-008)

Issue [QA-008 #137](https://github.com/Astraive/Solace/issues/137) reviews the
accepted [WASM-010 qualification](../../tests/fixtures/wasm/parity-v1/evidence/qualification-v1.json).
It uses the same registered original synthetic fixture
`wasm010-core026-portable-history@1` and the existing QA005 admission,
QA007 comparator and [typed WASM-010 companion](../../tests/editor/wasm010-parity/README.md).
The independent review does not implement another engine or replay authority.

[The calibration inventory](../../tests/editor/qualification/parity-calibration.json)
retains the exact accepted source, measured executable/artifact identities,
fresh execution receipts, selected actual shared observations and negative
calibration results. Its scope is **Pass for the selected original synthetic
verification**, not general or public product history parity.

## Actual independent representative replay

The accepted upstream run was broader: all 21 sealed steps (including seven
real history replays) and nine uninstrumented ABI5 common-prefix steps. The
independent QA run actually executes the same fixed owning native test
executable in both debug and optimized profiles, and the real separately
emitted sealed/ordinary browser artifacts in a new sandboxed run. Because
the owning sealed fixture is intentionally no-argument, all 21 steps
execute; QA independently selects and reviews the two representative
cases below. It is not two isolated runtime operations or a replacement
for the broader upstream suite. The ordinary ABI5 nine-step prefix also
executes, with no exposed history authority.

The original measured source `4cdcdc5787c68f4ed15504b4af7ad1a7eb1c87f5`
(tree `09e2a1868b43c129225b48bcab9e09d92cf8c5e0`) is exactly tree-equivalent
to its accepted hosted ancestor
`ef14305b2a111efb34cb5ff3c6fd6e9389869204`. QA uses that clean source and
the exact existing verified native executable and separately approved
emitted artifact bytes; no new compiler build is claimed. The accepted
main and independent comparison/evidence source are pinned separately.

Both actual fresh native processes exit 0 with one owning test passed.
The fresh real browser runner exits 0 on its independently approved
sealed and ordinary artifacts, Chromium 156.0.8078.159 with sandbox
checks, local requests only and no page/console errors. All three fresh
sealed raw observations independently equal the 209,055-byte canonical
observation digest `b791c96a7ab58930db296ac109fabece685dbeaeff93816809738c1064c85d21`.
The separately observed ordinary raw is 57,087 bytes
`074c447f77d873ac5a212b2b1ef5c9c82b7c7018ead29925b234682b0e953da9`.
These deterministic bytes also match the accepted upstream records, but
are not substituted for separate execution. Two distinct fresh native
test logs are retained, and the actual fresh browser receipt and output
file metadata are separately identified in the calibration inventory.

Each new paired full-fixture comparison observes 21/21 rows, 14/14
representable shared QA007 rows and seven explicit specialized replay
rows, and verifies the actual fresh known import/export/refusal witness.
The selected review uses the actual shared typed records already obtained
from that owning companion and compares them independently in two
single-row calibration views. No unsupported replay is represented as a
fabricated ordinary event.

| Selected case | Actual native debug/optimized and real sealed browser |
| --- | --- |
| `replace-and-format` | **Pass.** Revision 2 → 3, three ordered real compact records (replace bytes 6–9 with `wind`, apply bold, apply emphasis), P3 `solar wind`, sparse marks 0–6 emphasis and 6–10 bold+emphasis, backward anchor P3 byte/UTF-16/EGC 10 Before and focus 0 After. Roots/order/IDs preserved; original retained groups I/M/T logical charge 868 → 1605. Complete SPS1 301 → 320 bytes; canonical export 920 → 1026 bytes; actual SCP1 282 bytes. |
| `failed-staged-duplicate` | **Pass.** A staged text replacement followed by a duplicate block insert refuses with actual `invalid-target/duplicate-block-id`, operation index 1, `core-validation-v1`. Revision remains 3. Exact prior canonical bytes, full captured semantic state, selection, ordered groups and both metadata queues unchanged; no accepted compact response. |

The newly observed uninstrumented ordinary browser agrees on both
selected cases' common actual command/snapshot/canonical output/selection/
response/diagnostic fields only. Ordinary browser history is not exposed,
and is not inferred from its text or markup. The sealed actual history
proof is scoped to its isolated verification-only artifact; existing
native specialized consumer reapply/WrongBase controls remain historical.

## Comparison and identity calibration

- In a **disposable copy of the actual captured QA007 positive row**, remove
  emphasis from the second marked run. The reviewed trace fails precisely
  at `replace-and-format`,
  `after.document.blocks.P3.markRuns[1].marks.length`.
- In a second disposable copy, change the QA007 backward anchor and
  normalized end byte offset 10 to 9. The shared comparator reports
  `after.selection.anchor.byteOffset` at the same step. V1 has byte offsets
  and affinity, not full endpoint units; the actual full UTF-8/UTF-16/EGC/
  mechanical and normalized endpoint fields are separately checked and
  recorded. This is not an altered runtime selection or a second product
  execution.
- In a disposable copy of the actual rejected row, change the refusal
  class/reason to an allowed contrasting class/reason. The comparator
  reports `failed-staged-duplicate`, `result.refusal.class`. The actual
  rejected runtime result is unchanged.
- The actual owning runner with a missing approved sealed artifact record
  exits 4, `artifact-missing`, **Not run**; with the separately approved
  ordinary record incorrectly provided as the sealed identity it exits 4,
  `expected-record-shape`, **Not run**. Neither executes a browser or
  creates observations. The existing shared comparison with no browser run
  receipt exits 1, **Not run**. The independent QA reader also rejects both
  genuine failed artifact-identification receipts and missing identity with
  exit 4, **Not run**, rather than relabeling the actual native result.

The inventory pins exact source and three lock/config digests, eight
original producer role byte identities per artifact, independent approved
records, pair IDs and all six served roles, plus the actual sandboxed
fresh browser receipt. The sealed and ordinary emitted profiles are
distinct. The original measured uppercase seed is checked exactly via
its separately pinned manifest admitted by unchanged QA005; no case alias
or locator-policy widening.

## Reproduce

For actual target replay, use the accepted [owning fixture procedure](../../tests/fixtures/wasm/parity-v1/README.md).
Use the exact measured-source equivalent and the native executable
identified by the measured compiler receipt. If re-emitting is necessary,
build and verify both exact declared artifact scopes first, and keep their
new execution provenance separate. Do not infer browser execution from
a native test, build, or unchanged digest. The fresh calibration here used
the existing exact native binaries with:

```sh
"$DEBUG_TEST" --exact sealed_fixture_emits_complete_actual_reference_steps --nocapture
"$RELEASE_TEST" --exact sealed_fixture_emits_complete_actual_reference_steps --nocapture
```

Extract each actual `PARITY_ACTUAL_V1` result separately. Run the approved
owning real-browser procedure with the separate exact sealed and ordinary
artifact roots and an unused receipt directory. Reconcile them with the
existing shared comparator and then select the two representative rows:

```sh
bun --check tests/editor/wasm010-parity/compare.ts "$DEBUG_RAW" \
  "$BROWSER/sealed-actual-observation.json" "$BROWSER/browser-run-receipt.json" > "$DEBUG_PAIR"
bun --check tests/editor/wasm010-parity/compare.ts "$RELEASE_RAW" \
  "$BROWSER/sealed-actual-observation.json" "$BROWSER/browser-run-receipt.json" > "$RELEASE_PAIR"
bun --check tests/editor/qualification/parity-review.ts "$DEBUG_RAW" "$RELEASE_RAW" \
  "$BROWSER/sealed-actual-observation.json" "$BROWSER/ordinary-actual-observation.json" \
  "$BROWSER/browser-run-receipt.json" "$DEBUG_PAIR" "$RELEASE_PAIR"
```

The independent review is not a browser runner; it requires actual measured
raw observations and pinned existing comparison/real-run receipts. Omitting
the required browser identity returns Not run. The retained evidence is
available for read-only review, not an alternative to fresh actual runtime
qualification. The source is a verification-only known ASCII synthetic
trace; no broader Unicode/renderer/mobile/IME/persistence/collaboration,
performance, production bridge history or release claim follows.
SQA-S1 remains a separate required-row review and owner decision.
