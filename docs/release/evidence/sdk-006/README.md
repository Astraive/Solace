# SDK-006 — Revision-bound selection and command availability

[SDK-006](https://github.com/Astraive/Solace/issues/175) exposes opt-in,
headless selection, active-mark and command-availability reads over the
existing checked change stream. It adds no editing authority or
presentation dependency.

## Scoped contract

- The explicit injected SelectionStateReader implements
  `sdk-selection-read-v1`. It supplies the current mapped selection,
  active marks and undo/redo availability or a finite refusal. Neither
  the observer nor the cache computes native positions, mark semantics
  or history. An availability-only read does not erase an already
  known same-revision selection or marks.
- The observer validates the owned response shape, exact opaque
  document/lineage/revision, requested endpoint roles and affinities,
  and admitted view identity before publishing. Separate subscription
  channels expose only changed comparable state. A stale result after
  a delta, gap, reset, dispose or same-revision new capture never
  installs. An observer reading earlier in the same stream notification
  cannot see the old selection presented as current.
- Deletion of an anchored block reports explicit affected selection
  roles and invalidates active marks without inventing a surviving
  caret or range. Unresolved authority responses and stream gaps are
  distinct from a known mapped selection. A fresh read is explicitly
  requested by the host when appropriate.
- The host owns the injected reader and must dispose its selection
  observer separately from the underlying stream/session. Explicit
  observer disposal detaches its subscription, clears retained view
  references and suppresses later reads/notifications; it does not stop
  the editing stream. These are lifecycle semantics, not a physical
  memory-retention or performance claim.
- The private SDK retains a single root-only ESM export, its exact
  source/compiler inventory and a dependency-free selector module
  with strictly erased local type imports. The conservative existing
  headless token fence remains unchanged. No native, browser-global,
  presentation, package-registry or hidden dispatch edge is added.

## Fresh measured source and recovery provenance

The accepted base is the normal SDK-009 merge
`f2ff753f112baa59d530ccc8a444ddff1b8134e7`,
tree `4e2049459d465363843e286a57be1dfe9625ee1b`.
After the prior execution workspace was lost, the original first two
published Git commit objects were recovered exactly. The selector
view-identity correction was restored and its prior isolated source
SHA-256 `009b7f1c591baaa7ed1d597545be8d431ee494ea20351234af399ade18dc23dc`
verified before the same comment-only headless inventory adjustment.
All six authored fixture/admission files were recovered byte-exact
against their prior pins. A freshly authored same-revision earlier
subscriber regression genuinely failed against the recovered second
slice (12 pass, 1 fail), then passed after the restored correction
(13 pass, 109 expectations). This is fresh evidence, not a
reconstruction of the lost previous test log or commit.

The fresh actual joined measured source is
`2e9d5589b7086bc77340384bf01ca968b62dcdce`,
tree `3237cd8cf246ea488fb66b841a7504cb16354d41`; source,
configuration and root lock were unchanged through the actual runs.
The root Bun lock SHA-256 is
`2096a41173fc20fb06d95ad0f93bd9395f64083cf924c82ac18977f74adb8f57`
and includes accepted UI workspace dependencies, not SDK dependencies.
The concurrent UI-only main update `1fe41cd29cf4df0dc7e6cada84d3eecb367b865f`
has 35 disjoint changed paths and the same lock; its content is not
represented as measured in this topic.

The previous measured revision `ceef287902c0416314042c8edc24beed490e99e6`
and receipt SHA-256
`31e76d3ed2a11aa1db8379a28fd6425ade36c311e61182eef5bc9fffe8091ee6`
are historical, no longer available for direct readback, and are not the
receipt used here. The later archival metadata is not itself executed.

The fresh clean root frozen install used 12 packages and the pinned
Bun 1.5.0 revision, the newly verified contained cache (2822 entries,
`fdedc9736b80cc6931e459410cb6958aedf5ed8c695a443df8ec60f1e07bdc08`).
Full SDK strict ES-only and test type checks plus 108/108 tests
(711 expectations), root bootstrap 17/17 (125 expectations), hooks
19/19, strict existing test-kit (265 files), repository and pinned
offline manifest graph checks passed. The graph records 6 present
members, 3 existing declared Rust edges, zero violations and no SDK
dependency. The checker initially refused the extra isolated module as
`headless:sources`; the precise permitted inventory/fixture update and
selector negatives preserve that policy.

### Actual separate installed local selector consumer

The [admitted original fixture](../../../../tests/fixtures/sdk/selection-v1/fixture-admission-v1.json)
pins the independently authored synthetic recording and exact expected
results. The freshly built 25,140 B private local tarball SHA-256 is
`5e440472b9a516744d9542f2276818689dd93c304c5c37869de1881654cd8551`,
which independently matches the prior artifact identity.
All eight regular installed files match the archive and produced package:
manifest, built ESM and six required declarations (including
`selection.d.ts`); no source or AOT source is packed. Separate isolated
offline seed and fresh frozen local tar consumers reproduce one 411 B
lock and exact tar integrity. Actual Node v24.24.0 and Bun
1.5.0+9749a871a import the real local installed package by its public name
with no DOM globals. Prior lifecycle, command, stream and extension
recording proof remains in the same fresh actual pack receipt.

The separate selector recording in both runtimes starts from two
ordered paragraphs, Q=`éa` and P=`Aé🙂Z`, and the injected reader
provides a backward range: anchor P at UTF-8 byte 7, UTF-16 unit 4,
grapheme 3, Before; focus Q at byte 2, unit 1, grapheme 1, After.
These are independently authored expected coordinates, not a JS
segmentation or real engine result. Deleting P reports only the
anchor lost, not a dangling endpoint; the old-base read is rejected
without a second reader call. The recorded availability is explicit
undo=true/redo=false, not derived from text or inferred history.
After twice-disposing the selector the independent stream still
accepts the next Q delta. Exact totals in each separate runtime:
open 1, capture 1, reader 1, edit authority invoke 0, detach 1,
release 1; snapshot then two deltas, no later selector publication.

The actual strict public consumer declarations pass. Separate selector
negative type controls observe exactly two TS2322 wrong-version
assignments and one TS2345 disallowed `history` subscription; private
`checkedReply`, `checkedRequest`, `requestedEndpoint` imports each
produce TS2305. Both runtimes refuse the private selection subpath.
All previous extension and stream private type controls remain.
An actual forbidden presentation prepack refuses
`headless:source-import` before dist or archive output.

The archived [packed receipt](packed-selection-receipt.json) and
[qualification](qualification-v1.json) bind the fresh actual source,
fixture, tools, local cache, log hashes, file roles and outcomes.
The [Node](node-selector-observation.json) and
[Bun](bun-selector-observation.json) observations are the fresh complete
scoped stdout bytes, not reconstructed from the oracle. They independently
match the prior recorded observations.

### Reproduce the selected local scope

From a fresh clean checkout of the exact measured revision, set
`BUN` and `NODE` to the verified executable paths, `CACHE` to the
verified self-contained Bun cache and `RECEIPT_DIR` to a fresh absent
directory outside the checkout:

```sh
python3 packages/sdk/test/verify-packed.py \
  --bun "$BUN" --node "$NODE" --bun-cache "$CACHE" \
  --receipt-dir "$RECEIPT_DIR"
```

This qualifies a locally installed SDK with an explicitly injected
recording selection authority. Real engine mapping/history, browser
and device runtime, general distributed synchronization, public
registry publication and platform-level qualification are **Not run**
or outside this scope.
