# DOM-004: Checked Unicode anchor mapping and native restoration

## Qualified boundary

The opt-in `attachDomSelection(attachment, reader)` mapper works with the
existing **read-only** keyed-unmarked DOM attachment. It neither edits
text nor converts DOM state into document operations. No second root or
session owner, new package entry, shared SDK change, global listener,
framework dependency or import fallback is introduced. The default DOM-002
editable paragraph and DOM-003 renderer remain separate. Their existing
browser fixture sources and runners are unchanged.

The mount grants one internal, scoped mapper ownership claim only after
its genuine current admitted keyed baseline. The renderer's stable index
locates a known paragraph's exact registered Text identity, current
accepted row and actual parent, rather than trusting an attribute,
nearest element or unowned node. Explicit mapping checkpoints drain the
local dirty observer before reading; a retired, disconnected, dirty,
stale, foreign, group or unregistered owner is refused. The existing
mount retires the mapper's private SDK observer if the attachment is
retired; it does not close the caller-owned session.

`captureNative` reads actual owner-document Selection anchor/focus nodes
and local UTF-16 positions, with explicitly supplied logical affinities.
`mapDom` accepts an explicit raw DOM endpoint pair only when every point
belongs to the exact current registered Text. `resolvePortable` accepts
explicit current-context portable UTF-8 byte positions through the same
checked reader, so map-back is not restricted to a previous native
capture. Mechanical scalar conversion checks the UTF-8 and UTF-16
boundary against the identical accepted block text. It never normalizes
text, silently clamps, splits a surrogate or uses browser `Intl.Segmenter`
as an independent canonical policy. Canonical grapheme eligibility and
ordinal come from the actual accepted public SDK `observeSelection`
interface and version-matched injected selection read authority. A locally
valid scalar interior of a grapheme is sent to that reader; a refused
canonical result stays a refusal. The mapper checks returned block, roles,
affinities, exact byte/unit coordinates, adjustment and direction before
minting a usable token. It cannot independently detect a dishonestly
reported grapheme ordinal from a host reader: the authority is the trust
boundary, not a local segmentation algorithm.

The returned frozen token has readable exact context and mapped portable
coordinates, but only its genuine object identity in the creating mapper
is eligible to restore. Explicit restore first checks the current view
identity/epoch, owner and both registered Text endpoints; the exact
owner-document `collapse` or `setBaseAndExtent` preserves original
anchor/focus roles without sorting, and the resulting native endpoints
are checked. A wrong revision, a replacement view at the same opaque
revision, a foreign/structural token, detached old Text or unowned point
is refused before restoration. A pending native capture additionally
rechecks the actual same native Selection positions after the checked
read settles. No promise is made to observe an entirely unobserved
intermediate selection change that returns to the exact same positions.
The private checked reader result is not a new document command, model
or externally exposed selection observer. Native restoration does not
promise focus movement/restoration, arbitrary bidi/visual selection,
marked inline runs, editing or other browser/device routes. The observed
pre-entry refusals leave native Selection unchanged; an unforeseen
browser failure after the native restoration API has been called can
return a finite refusal without a guarantee that Selection itself is
rolled back. This is not document mutation or a generic native-selection
atomicity guarantee.

## Exact current actual qualification

The clean measured source is `6b013e30d377841e64edef549a37d36ac668fcd5`,
tree `af27a328e64f71ae692280f0145a5baa65708734`, on actual accepted main
`2150159406081e55b22225ef6a55d4c23892c96c` / `3de20dc1…`. The prior exact
accepted #173 and #175 are closed; original desk bank's earlier actual
accepted `d3617fd6…` relevant source pins are unchanged before this
feature. Intervening #139 and #222 changes are disjoint test/decision/UI
paths. The preceding local implementation checkpoint `6557c64…` on
`4c709734…` has exactly the same nine feature source/test bytes; the
actual clean receipts are attributed only to the fresh accepted base.

The original independent expectation banks are exact generated synthetic
literals approved for this scoped local test, not user documents or
external assets and not runtime evidence in themselves:

- [Primary 32-row bank](../../selection-expectations-v1.json), 42,056 B,
  SHA256 `28bc726a…`, 17 actual primary reader calls expected, one
  separately authorized Move and two explicit captures.
- [Separate pending/forged bank](../../selection-pending-expectations-v1.json),
  7,297 B, SHA256 `5d19d637…`, seven rows, fresh distinct owner with two
  reader calls, one initial capture, zero commands.
- [Separate duplicate control](../../selection-duplicate-expectations-v1.json),
  2,376 B, SHA256 `f00cf79f…`, one additional actual row while the genuine
  supplemental mapper is still current, no added authority count.

Each originally authored bank remains exactly “Not run” as an independent
expectation. The following **actual** observations came from a real pinned
Chromium 156.0.8078.159 sandbox using the accepted public SDK and original
finite synthetic recording. The recording recognizes only its exact
literal selection requests/results and the one separately checked Move.
It is not the actual Rust/WASM engine or a replacement general authority.
The full raw current receipt retains complete actual native anchor/focus
node tokens and offsets, copied checked request/replies, actual model
order and native record/identity observations, all exact results and
before-after ledgers. The test-only inspection is not model mutation.

### Primary actual 32 stages

The exact original unmarked root `[A,G]` and initially nested group `[Z,C]`
contain A `plain`, Z `q👩‍💻w` and C `éZ` (the latter exact `e` followed by
U+0301 plus `Z`; not normalized). Three Text nodes/four wrappers, foreign
same-lexical document/block in a distinct lineage, and outside host
siblings are actually observed. Examples of the exact accepted mapped
coordinates (UTF-16 / UTF-8 / grapheme):

| Actual native or portable route | Observed exact result |
| --- | --- |
| ASCII A u3 | 3 / 3 / 3, after affinity, native restore |
| Z ZWJ cluster start u1 / end u6 | 1 / 1 / 1 (before) and 6 / 12 / 2 (after), native restore; portable byte12 also resolved through a checked `utf8-byte` read |
| C combining cluster end u2 | 2 / 3 / 1, before, native restore |
| Native and explicit byte backward range C→Z | Original anchor C u2/b3/g1 before, focus Z u1/b1/g1 after, backward; restored native anchor/focus roles and offsets unchanged |
| Z byte2, actual native Z u2 | Byte inside UTF-8 scalar and actual retained native UTF-16 mid-surrogate respectively refused locally, no reader or selection mutation |
| Z u3/u4 and C u1 | Real scalar boundaries inside the grapheme; exact injected canonical `invalid-range/not-grapheme-boundary` refusals, no clamp or selection edit |
| Foreign, cross-owner, decoration, group/paragraph Element, detached Text | Actual no-reader local refusal, native selection and document unchanged |
| Deliberately adjusted and inconsistent coordinate replies | Actual mapper rejects otherwise shaped checked response; no token/restore |
| One separately authorized checked Move C within G to index0 | Real checked SDK accepts r0→r1, actual G removes/adds same C wrapper, all four wrapper/three Text identities retained; no mapper edit operation |
| After reorder, same native roles C→Z | Exact same affinities and coordinates, now forward; old r0 token/context refused without read |
| Deferred read then explicit same opaque r1 recovery | Actual replacement old Text detached, unchanged logical revision but new view, stale read no token/no overwrite; old token and raw node explicitly refused, fresh native and portable read/restore succeeds |
| Final primary/foreign lifecycle | Owned children removed; caller-owned bindings explicitly detached/released once each. Primary 17 reader calls, one separately requested edit invocation, two captures; foreign zero invokes and one own capture |

All mapping/restoration/refusal stages have no document mutation; only the
independently authorized structural Move and explicit recovery visibly
change the keyed projection. The actual physical native mid-surrogate
position was retained on this Chromium target (not a fabricated raw
fallback). No broad grapheme or actual Unicode-engine conformance is
claimed from the scripted canonical reader.

### Separate actual supplemental eight stages

A separate fresh page, distinct same-lexical document recording lineage
`selection-pending-separate`, current r0 and one initial capture were used.
The actual pending read for A u3 did enter once. Actual native Selection
was then changed to C u2 while the same revision/view remained current;
settlement returns `stale-read-refused/stale-native-position`, no token
and no selection overwrite. A genuine new C read and token restore
succeeds. A structurally cloned token returns `local-refused/unowned-token`,
without a read or selection change; the genuine token remains usable.
A second mapper attempt on the same actual current attachment returns
`already-attached` before a new reader, command, capture or caller-binding
subscription, and the existing token still restores. The source's claim
precedes `observeSelection`; the actual receipt checks the caller-binding
subscription count, not an introspected private stream listener count.
Final explicit caller disposal detaches/releases once, old token refused,
zero owned child. Exactly two reads, zero document commands, one capture.
No primary or supplemental stage count is pooled as a different runtime
scope; all 40 explicitly scoped actual observations passed.

## Current regressions and actual tool controls

The unchanged current DOM-003 and DOM-002 runners each passed their actual
17/16 stages on this same clean measured source and current SDK. Their
entire actual observed stage objects match the prior qualified DOM-003
current keyed/legacy observations; the new current receipts have their
own source, emitted artifact and actual graph identities. The new fixture
has 12 graph inputs, the old two each 11; all have zero external imports,
actual verified Chromium sandbox and zero browser requests/console/page
errors. Bun is only the pinned check/build tool, not the runtime.

Actual strict source checks 108 (new), 107 (keyed), 107 (legacy); 12 exact
frozen offline packages with ignored scripts and unchanged manifests/locks,
contained cache 2,810 exact regular files and 12 internal relative aliases,
root checker and 17 bootstrap tests/125 expectations, current SDK 143/1,175
expectations (strict 102/275), repository check. Before implementation,
strict TS2307 missing mapper and real browser-bundle build refusal (exit
4, browser **Not run**) were observed. The subsequent initial two TS2339
compiler narrowing errors and corrected strict pass are retained. First
primary and first combined actual browser Pass receipts are explicitly
separate dirty candidate results. The clean current formal results alone
are attributed to `6b013e30…`. Wrong reviewed browser identity and
optimized Python are real current exit 4 Not run controls. Two original
logs (missing-source build and root bootstrap) contain incidental
executor-local filesystem paths; exact extent/hash retained, raw originals
local only. No relabeling earlier receipts or promoting Not run to Pass.

See [qualification-v1.json](qualification-v1.json),
[DOM-003 actual evidence](../keyed/README.md),
[DOM-002 actual evidence](../mount/README.md), the
[DOM input ownership contract](../../../../../docs/architecture/adr/dom-input-contract.md)
and [Unicode offset contract](../../../../../docs/architecture/contracts/selection-offsets.md).
Excluded: real ordinary ABI5/native Rust selection-reader qualification,
independent Unicode grapheme conformance, visual RTL/bidi or native caret
layout semantics, marked/inline run mapping, editable keyed input, IME,
range editing/history, broad device or physical AT, any global listener,
public package/registration or performance claim.

## Reproduce only this scoped local evidence

Use the exact pinned Bun, Chromium and selected Python with Playwright
1.62.0, an approved contained cache, clean measured checkout and three
absent external receipt directories. Never disable Chromium's sandbox.

```sh
"$BUN" install --frozen-lockfile --offline --ignore-scripts
"$BUN" check --no-script -p packages/dom/tests/tsconfig.selection.json
"$PYTHON_WITH_PLAYWRIGHT" -B packages/dom/tests/run-selection-browser.py \
  --bun "$BUN" --browser "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_SELECTION_RECEIPT_DIR"
"$BUN" check --no-script -p packages/dom/tests/tsconfig.keyed.json
"$PYTHON_WITH_PLAYWRIGHT" -B packages/dom/tests/run-keyed-browser.py \
  --bun "$BUN" --browser "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_KEYED_RECEIPT_DIR"
"$BUN" check --no-script -p packages/dom/tests/tsconfig.json
"$PYTHON_WITH_PLAYWRIGHT" -B packages/dom/tests/run-mount-browser.py \
  --bun "$BUN" --browser "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_LEGACY_RECEIPT_DIR"
```

The current actual selection receipt is retained in full:

```sh
gzip -dc current-selection-browser-receipt.json.gz > "$EXACT_RAW_RECEIPT"
```
