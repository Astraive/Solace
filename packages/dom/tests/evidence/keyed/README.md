# DOM-003: Keyed incremental projection and resnapshot

## Qualified boundary

`mountDom(root, session, { projection: "keyed-unmarked" })` is an explicit
read-only display mode of the existing caller-owned light-DOM mount. The
public checked SDK admits the current snapshot and ordered compact records;
the DOM adapter is not an editing authority. No additional engine, codec,
package entry or root/session owner is introduced. The default single
paragraph checked input mode from DOM-002 remains separate and unchanged in
its admitted behavior. The keyed mode never enables native editing, even
when a caller requests `setEditable(true)`.

The admitted display profile is a finite forest of unmarked paragraphs and
group wrappers with stable IDs (at most 10,000 rows). A complete admitted
snapshot establishes the owned wrapper/Text-node index. An admitted
text-only compact successor uses the affected IDs and stable preorder
indices to look up the accepted current rows. It does not iterate or
serialize the complete view, replay text splices as a second model, or
replace the surrounding DOM. Only the affected existing Text nodes whose
accepted text differs are written. Single insert/move/delete successors
are preflighted against the actual owned parent order, accepted successor
index, affected IDs and exact root-list flag before the localized native
write. A move preserves its actual wrapper and Text identity. Structural
index maintenance can scan accepted rows, but is not a DOM rebuild. This
is not general mixed-operation reconciliation or a performance claim.

An actual local MutationObserver matches each admitted synchronous native
write against the exact intended target, old text or added/removed node
identity. Dirty local changes detected after observer delivery or drained
before the next delta fence the display. A missed revision, unqualified
mixed structural batch or unowned observed mutation leaves the old display
held; it does not infer an accepted rendered successor. Only an explicit
admitted complete snapshot may replace it. No immediate synchronous
observation of all external writes, unobserved removal/reinsertion,
recovery focus restoration, or general editor/selection behavior is
guaranteed. The host retains ownership of the session and explicitly
retires its mount and session when finished.

## Actual clean scope

The exact clean measured source is `aaa09ad639afaa3e9f2debebbf5656a9363f6233`,
tree `44691fcfccadf896e49a18ceee02bbcd3b2f5fa4`, based on accepted main
`52f0216ccf8c46ad9237d6f0aabe75211a79a619`. Original synthetic
[keyed-expectations-v1.json](../../keyed-expectations-v1.json) names the
recording profile `dom003-original-keyed-recording-v1`, document
`dom-keyed-recording`, lineage `keyed-a`, explicit root/nested orders,
Unicode text, six full checked operation/result envelopes and missed-gap
contrast. The actual browser fixture uses an injected deterministic
recording through the accepted public checked SDK source; its fixed
recording replies are not a Rust/WASM engine or general model. Independent
QA authored separate desk expectations before the formal run; the desk
bank is not a runtime input and is not attributed as a browser run.

The baseline is 1,006 registered rows (1,004 Text nodes), including a
1,000-paragraph group, nested group and two outer siblings. All 17 actual
Chromium stages passed. The full raw receipt retains every observed row,
parent/child order, independently observed node tokens, actual native
MutationObserver records and actual copied checked binding commands. That
full inspection happens in the **test**, after accepted delivery; it is
not production reconciliation input or a workload timing measurement.

| Actual state | Observed mutation and identity |
| --- | --- |
| Initial pending / admitted `r0` | No display until actual capture releases; one root installation, 1,006 wrappers and 1,004 Text nodes |
| Read-only and unrelated nested native focus | Actual N0 Selection collapsed at UTF-16 offset 2, no writes; `setEditable(true)` remains read-only |
| `r0` → `r1` checked text edit | `P0500` append `!` at UTF-8 byte 11, exactly one actual characterData record at P0500; 1,006/1,004 stable wrapper/Text identities |
| `r1` → `r2` single insert | Q into G1, exactly one childList record at G1; all prior 1,006/1,004 identities retained |
| `r2` → `r3` cross-parent move | P0501 from G0 to G1, two actual childList records at those parents; all 1,007/1,005 identities retained |
| `r3` → `r4` delete Q | Exactly one G1 removal; remaining 1,006/1,004 identities retained |
| `r4` → `r5` root move | After moves to first root position; only two actual root records removing/adding that same wrapper, remaining 1,006/1,004 identities retained |
| Missed base `r6` → `r7` | Actual checked stream remains admitted r5 and display held; no DOM mutation or new capture; explicit recovery admits exact r7 and replaces the projection (capture 2) |
| `r7` → `r8` valid mixed structural SDK result | SDK admits r8; this scoped renderer fences without partial writes, retains displayed r7 and its identities; explicit recovery installs exact r8 (capture 3) |
| External N1 mutation / recovery | Actual foreign display characterData observed, no checked command; hold after observer delivery, explicit recovery recreates exact r8 (capture 4) |
| Final teardown | Actual owned root removed, caller sentinel retained, one binding detach and release on explicit session disposal; six actual checked invocations and four captures total |

The actual unrelated N0 focus, native Selection endpoint and offset 2 remain
unchanged through the incremental and held-gap/mixed stages. Explicit
recovery is permitted to rebuild; the test explicitly refocuses when needed.
This is not qualification of a moving/deleted focused node or generic
logical selection mapping. Independent QA recounted actual node identities
from tokens and independently compared every normalized observed row against
the predeclared desk states, the exact localized native mutation records,
six checked commands, hold/capture ledgers and teardown without repeating
the runtime.

The exact same clean revision also ran the existing DOM-002 local sandboxed
browser fixture: all 16 actual legacy stages passed, including trusted
single-paragraph edits, the revoked and revoke/re-enable owner task barrier,
root detach/remount, dirty hold and explicit recovery. The original legacy
fixture and assertions remain unchanged; its runner dependency pins now
include the keyed source and accepted SDK document-exchange module. QA
compared its complete actual stage observations to the previous qualified
DOM-002 raw observations, preserving historical attribution separately.

Each actual browser graph has 11 source inputs (the fixture, two DOM source
modules and eight accepted SDK source modules), zero external imports,
actual verified Chromium sandbox, zero requests, console or page errors.
Bun is the pinned build/check tool, not the tested browser runtime. The
same source also records strict DOM checks (107 files each), 12-package
frozen offline install with ignored scripts, exact contained cache and
unchanged manifests/locks, root boundary and 17/125 bootstrap assertions,
143/1175 current SDK tests (strict 102/275), and repository check. Actual
wrong reviewed browser identity and optimized Python controls exit 4
**Not run**, not browser successes.

## Actual history and reproduction

The original new keyed test was executed before implementing the opt-in.
The genuine compiler failure was TS2353 (missing `projection`), and an
actual sandboxed browser Fail stopped at `baseline-keyed-ready`. It is
retained separately, with the accepted original DOM source and uncommitted
new test inputs. The first implementation Pass likewise explicitly records
uncommitted source/test changes; it is not qualified as a clean revision.
Only the two clean current formal receipts are attributed to `aaa09ad…`.
All four browser raw receipts have lossless gzip companions, separate raw
hash/extent and exact source/compiler pins. The original root bootstrap log
contains an incidental executor-local filesystem path; its original size
and hash are retained (raw original local only), and it is not copied into
the repository. No historical receipt is regenerated or reattributed.

See [qualification-v1.json](qualification-v1.json), the complete local
[DOM-002 evidence](../mount/README.md), and the
[DOM-001 contract](../../../../../docs/architecture/adr/dom-input-contract.md).
Excluded: editable keyed input, marked/rich content, arbitrary mixed
structural rendering, selection mapping or history, virtualization,
latency/throughput, public installed DOM package or root registration,
actual Rust/WASM engine, other frameworks/platforms and physical AT.

Run only this local scope in a clean measured checkout, using the verified
exact pinned Bun, Chromium and Python with Playwright 1.62.0, an approved
contained cache and two absent external receipt directories. Chromium's
sandbox must remain enabled.

```sh
"$BUN" install --frozen-lockfile --offline --ignore-scripts
"$BUN" check --no-script -p packages/dom/tests/tsconfig.keyed.json
"$BUN" check --no-script -p packages/dom/tests/tsconfig.json
"$PYTHON_WITH_PLAYWRIGHT" -B packages/dom/tests/run-keyed-browser.py \
  --bun "$BUN" --browser "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_KEYED_RECEIPT_DIR"
"$PYTHON_WITH_PLAYWRIGHT" -B packages/dom/tests/run-mount-browser.py \
  --bun "$BUN" --browser "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_LEGACY_RECEIPT_DIR"
```

Audit the actual current raw independently:

```sh
gzip -dc current-keyed-browser-receipt.json.gz > "$EXACT_RAW_RECEIPT"
```
