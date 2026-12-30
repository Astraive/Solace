# SDK-005 — Ordered compact changes and recovery

[SDK-005](https://github.com/Astraive/Solace/issues/171) adds the opt-in
headless [change stream](../../../../packages/sdk/src/changes.ts) on the
accepted injected SDK session and checked command boundary. The Rust
engine remains the sole editing authority. The recording fixture does
not implement or exercise that engine.

## Contract

- `attachChanges(session)` obtains the explicit complete snapshot through
  the already installed binding subscription. `stream.subscribe(listener)`
  registers and delivers the current validated immutable baseline in one
  synchronous step. Delivery crossing an in-flight capture before install
  fences the candidate; recovery is explicit. A subscriber receives one
  contiguous versioned base/successor delta for each reconciled transition,
  not a full snapshot on ordinary edits. `stream.context` and `stream.view`
  expose the shared admitted cache together; subscription cursors are separate.
- The binding delivery uses `sdk-compact-v1` with the exact successor
  context, base revision, ordered records, affected IDs and root indicator.
  Revisions and lineage are opaque strings. Matching checked command
  results and matching notifications represent one transition, not two.
  Only the exact positively identified latest transition is deduplicated;
  a conflicting/stale/missing predecessor requires explicit recovery.
  Observer values exclude caller-specific selection.
- Stage the entire result privately before installing its exact revision
  and model view. Supported known records are Insert, Move (destination
  index after detach), Delete (exact preorder), TextSplice (scalar byte
  boundary and surviving formatting plus actual authoritative adjustments),
  MarkRuns (explicit covering interval), and the known heading property.
  Split/Join, unsupported/inconsistent projection, accepted snapshot-required
  or uncertain outcome require resnapshot, not a guessed edit, rollback or
  retry. This does not duplicate schema or Unicode grapheme validation.
- The cache stores canonical root/child preorder and retains unchanged row
  objects. It does traverse/rebuild local arrays/maps and charge the view;
  no constant-time, zero-copy, heap-size or latency claim. Local independent
  representation bounds count values, keys and UTF-16 code units: 16 Mi
  logical units per delta and cumulatively per in-flight notice queue,
  128 Mi per captured/staged view, existing structural field bounds and
  64 Ki UTF-16 code-unit bound for known text scalar indexing. These are
  not wire-byte quotas or engine semantic limits.
- Callbacks are synchronous; an exception or thenable return detaches that
  subscriber and attempts one local recovery notice without fencing healthy
  observers. There is no async subscriber queue or application acknowledgement.
  Up to 16 subscribers and 16 in-flight notices; no callbacks inside the
  actual capture/invoke stack. Session gap emits one recovery notice per
  subscriber with its last delivered context (possibly null), not proof of
  renderer application; later unusable changes stop until explicit
  `stream.recover()` captures and publishes a new baseline. A local failed
  subscriber may re-subscribe to a healthy current cache. Unsubscribe is
  idempotent and does not close the session; disposing detaches/releases
  once and releases the private retained view, while caller-retained
  immutable historical values remain usable as data.

## Actual verification

The independently authored original [literal recording oracle](../../../../tests/fixtures/sdk/changes-v1/recording-stream-v1.json)
is exact 19,617 bytes with five accepted SDK-004/CODEC-011 source pins.
A and B correspond to original prior known portable rows; C–F are
literal synthetic recording checkpoints, not captured engine execution.

The [actual observed trace](recording-observation.json) is extracted
unchanged from the final executed package test log. A→B nested inserts
G3/P3, B→C move to root, C→D marked UTF-8 text splice and explicit mark
adjustment yielded the exact ordered affected IDs, root flag, unchanged
row references and only one initial binding capture. E was intentionally
not delivered; E→F produced one gap while the installed D remained
unchanged. One explicit fresh F capture exactly matched the independent
literal model. A next valid localized successor advanced without a
third capture. Two recording authority calls total, one detach/release.

Final actual measured source `dad158c7fdf01b2e55461298db857a8242cdb575`,
tree `24f2d4f7f67a737ec693808b91c777262d665bbe`, private frozen Bun
1.5.0 source lock `5de0679e3f600e4bfbf8a6e253957f9ab8840918c438fd85f99a3e2b10b36656`.
The [packed/recording receipt](packed-stream-receipt.json) rehashes the
actual 79/79 strict package tests (24 projection/trace, 14 command, 16
lifecycle and 25 boundary tests), root bootstrap 17/17, exact private
ESM and four required declarations. Separate actual Node and Bun
consumer installs using only the local tarball resolved the installed bare
package, stayed DOM-free, observed one initial snapshot and one
deduplicated delta, made one recording capture and no command calls,
and detached/released exactly once. Four private imports had actual
TS2305 and the private decoder actual TS2724; wrong contract TS2322.
The forbidden React prepack refused before emitting dist/tar. No root
lock or new dependency authored by this ticket; exact
[declared graph](declared-graph.json) six members, three existing Cargo
edges and zero SDK dependency edges. Root hooks 19/19, existing test-kit
strict 265 files. See [qualification and actual prior failure controls](qualification-v1.json).

The root checker previously required the exact older SDK-004 message,
and its positive fixture omitted the new owned module. The narrowly
corrected exact message and fixture inventory retained all negative
controls. Prior failed preflight is not relabeled as a successful run.
The actual final scope uses the exact historical measured lock; a later
unrelated workspace registration does not reattribute these tests.

## Repeat the scoped verification

Use a fresh clean checkout of the measured revision and already verified
pinned local tool paths. Set `BUN`, `NODE`, `CACHE` and a new absent
`RECEIPT_DIR` outside the checkout.

```sh
python3 packages/sdk/test/verify-packed.py --bun "$BUN" --node "$NODE" \
  --bun-cache "$CACHE" --receipt-dir "$RECEIPT_DIR"
```

No actual Rust engine binding, browser/runtime/device qualification,
distributed transport, registry publication or release claim belongs to
this scoped recording and private package proof.
