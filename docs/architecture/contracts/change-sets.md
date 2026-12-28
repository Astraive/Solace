# CORE-005: Compact change sets and resnapshot rules

**Status: design specification, not implementation.** Review this
contract in [CORE-005](https://github.com/Astraive/Solace/issues/44)
after [document semantics](document-semantics.md),
[selection offsets](selection-offsets.md), and
[validation limits](validation-contract.md) are accepted. Field names,
numbers, and patch notation below describe semantic outcomes, not
a Rust layout, SDK method signature, or codec/WASM wire representation.

## Atomic result alternatives

The core is the source of the accepted view, not a transport or event
bus. Its ordinary edit result distinguishes three mutually exclusive
outcomes for one document and revision lineage.

| Outcome | Required information | Revision and publication rule |
| --- | --- | --- |
| Changed | Document/lineage context, exact base revision, successor revision, ordered compact changes, affected IDs, root-list change indicator, and selection mapping outcome if requested | One accepted transition for the entire state-changing transaction; no intermediate committed views. |
| NoChange | Document/lineage context, base/current revision and explicit no-change result; empty changes and affected list; no root-list change | Same revision; no accepted transition or history/redo mutation. |
| Rejected | Typed failure and bounded contextual diagnostics per CORE-003, including operation position where applicable | Same committed state, revision, history/redo and outward accepted change stream; no partially applied changes or mapping result. |

The document/lineage context must distinguish the current document from
another open document, a replaced lineage, or an unrelated snapshot
with the same revision-looking value. A revision identifies one immutable
committed view. The exact representation and successor check belong to
the later compatibility/bridge decisions; examples use ordered numbers.

Validate the entire ordered batch before deciding NoChange. Do not
return successful no-change for a stale base, malformed edit, prohibited
operation, or a batch that fails after staging a valid operation. After
validation, compare document semantics: stable live identities, tree
order, schema-bound types and properties, exact text scalar sequence,
and normalized mark runs. An empty legal batch, move back to the same
position, duplicate already-present mark, or legal edits whose net
document semantic result is identical produce NoChange. Replacing a
block with equal text under a different identity is not a no-op. This
is a semantic definition, not a mandate to scan or copy the full
document to detect a no-op. Discard the transient staged records and do
not expose transient IDs as live or mutate engine identity bookkeeping.

A supplied selection is contextual mapping input; it cannot change
document semantics, mint a revision, or create history on its own.
An invalid caller selection must follow CORE-002/CORE-003 failures,
not be quietly clamped. A NoChange result retains the valid caller
selection at the unchanged revision, rather than publishing intermediate
anchor movement for transient edits. Host-only navigation/selection
updates are not document edit events. ID allocation, intentional
history restoration, event transport and request idempotency are not
defined here.

## Change set contents and replay order

A Changed result contains data that describes the already accepted
changes, not an instruction to run untrusted edit commands a second
time. A consumer holding the matching base view can reconstruct the
committed semantic projection by applying the ordered records to a
private staging view and publishing it atomically only when complete.
The core determines valid edit semantics; decoders and renderers do
not validate a command and thereby create a new engine revision.

| Logical record | Minimum needed information | Effect on matching staged view |
| --- | --- | --- |
| Insert | Fresh block ID, validated type and property/text/mark payload for the new block, parent (ID or virtual root), insertion index | Add the new node at its parent's staged index; children are inserted after their parent in subsequent records. No existing subtree or full parent content needs to be copied. |
| Move | Moved subtree root ID, old parent and index, destination parent and index **after detach** | Verify old location, detach and reattach the existing subtree with the same identities; the record implies changed ancestry/order for that subtree. Do not serialize unchanged descendants. |
| Delete | Deleted subtree root ID, old parent and index, removed IDs in depth-first preorder including root of removed subtree | Remove the named subtree, invalidate every listed identity, and update old parent's staged child order. No deleted text payload is needed for consumer replay. |
| Text splice | Text block ID, old half-open canonical UTF-8 byte range, inserted text, explicit resulting mark-run adjustments when needed | Replace the specified text bytes on the matching staged text, preserve unaffected bytes, and reconcile affected marks using the rule below. Do not send the whole block for a localized text edit. |
| Mark runs | Text block ID, affected half-open byte region in staged text, resulting normalized mark runs covering that region (including empty mark sets) | Replace formatting in that region with the core's result; no DOM/tag/tree representation, no host-inferred mark inheritance. |
| Properties | Block ID and actual validated changed property entries, including explicit removal where legal | Update only affected property values; no unchanged subtree, unrelated text or host state. |

The table defines semantic categories, not a closed future API surface.
Any later specialized operation (split/join, history restore, extensions)
needs a reviewed mapping onto these records or an explicitly extended
contract; do not guess new identity or anchor consequences. A normal
edit's delta must not be replaced by a whole-document snapshot simply
because the serialization is convenient. Bulk insertion/deletion can
naturally have large affected payloads proportional to the actual
change; snapshot generation is an explicit separate path.

Coordinates and child indexes refer to the staged state at the record's
position, not the original batch or a future committed revision. Within a
batch, retain the deterministic order of accepted semantic changes;
coalescing is permitted only when it preserves replay, touched-ID
invalidation and CORE-002 anchor mapping consequences. A moved subtree
is not decomposed into deletion and reinsertion with fresh IDs.

For a text splice, the consumer's mechanical projection baseline
preserves marks on surviving scalar content before/after the replacement
(with suffix offsets shifted by inserted-minus-removed byte count),
and treats inserted content as unmarked. This is *not* the core's
editing mark-inheritance policy. The core publishes the actual
authoritative mark-run replacement(s) over altered regions in the
post-splice coordinate space, including any necessary surrounding
resegmentation. Apply the splice and attached mark adjustments as one
logical record: the mechanical intermediate is not independently
observable and need not satisfy final grapheme boundaries. All final
regions use CORE-002's valid endpoints and CORE-001's normalized
formatting representation. Pure formatting emits explicit mark-run
records without retransmitting unchanged text.

### Affected-ID ordering and invalidation

Report unique affected block IDs in deterministic first-occurrence order
over records. For each record contribute identity participants in
this order:

- Insert: new ID, concrete parent ID.
- Move: moved subtree root ID, old concrete parent ID, destination
  concrete parent ID.
- Delete: removed IDs in depth-first preorder, old concrete parent ID.
- Text/marks/properties: changed block ID.

Omit repeated IDs from the result without reordering earlier entries.
Use a separate root-list change indicator when any committed record
changes the virtual root's child list; the root is not a block ID.
New or removed IDs are valid change identifiers, not promises that
each can be looked up in both views. The ordered records, not the
deduplicated affected-ID list alone, determine structural reconciliation.
A move invalidates ancestry and traversal order of its descendants
without copying their unchanged content or individually listing them
as changed records. Consumers that cache descendant order, paths or
selections must invalidate those projections from the structural record.
A deletion invalidates all listed descendants even when they were offscreen.

For an ordinary localized content edit, the delta consists of the
block's localized changed bytes/mark runs or property values plus the
small identity and revision envelope. Do not include document snapshots,
full post-edit block lists, history records, view state, viewport data,
network acknowledgements or serialized renderer trees. Runtime work
and allocation targets are measured separately; a conceptual compact
payload is not proof of a latency or memory budget.

## Selection consequences

When the caller requests a mapping of a valid source selection, apply
CORE-002 to the same ordered accepted changes. Return an explicit
outcome, scoped to the original and successor revisions:

- Unrequested (no source selection supplied).
- Mapped caret or range: stable block IDs, canonical byte offsets,
  affinities, endpoint roles, destination revision and any boundary
  adjustment required by resegmentation; derive normalized range order
  from the destination tree.
- Unresolved: clear reason and affected endpoint(s) for an accepted edit
  that destroys the selected block or its ancestor, or where the reviewed
  mapping rule cannot establish a destination. A range with one unresolved
  endpoint is unresolved as a whole. An unchanged surviving endpoint is
  not an automatic fallback caret.

An unresolved mapping is not a rejection of an otherwise legal document
edit. Do not guess a selection on a sibling, clamp an old incoming input,
or map a missed transition using only same-looking IDs and offsets.
For a rejected edit, leave the initial selection intact and return the
typed failure rather than a speculative selection at a nonexistent
successor revision.

The response maps the selection that was supplied for this transaction,
not every subscriber's independent cursor. An SDK consumer with a
different valid source selection needs the core's authoritative mapping
contract and identified contiguous accepted changes; do not derive
Unicode semantics from host segmentation or reuse the caller's returned
selection. Selection subscriptions and multi-user cursor transport
remain host/SDK and collaboration decisions.

## Revision continuity and explicit recovery

A consumer tracks an immutable document snapshot and its exact
context/revision. It may apply a Changed result only when:

1. Context matches the snapshot's document and lineage.
2. Its base exactly matches the held revision and the destination is the
   valid successor for this committed transition.
3. Every structural/content precondition for replay matches the staged
   projection; all records can be reconciled.
4. The consumer installs the new projection and revision together.
   If supplied selection mapping concerns that projection, publish the
   mapped or unresolved result consistently with it.

Never advance the consumer revision alone or partially repaint a
failed projection. Detected wrong base, missing event, wrong document
or lineage, impossible transition order, or replay mismatch leaves the
held projection unchanged and marks it out of date. Reject unexpected
duplicates/out-of-order delivery unless the SDK can prove an exact
already-handled event *before* feeding it to reconciliation; an
unmatched delta may never be applied to another base.

A resnapshot is a separate request to the authoritative core view.
It returns one complete consistent committed document projection, its
document/lineage context, and exact captured revision. It is not
unstamped "latest data", a combination of different revisions, or
a hidden patch synthesized by a renderer. Atomically replace the stale
projection with a valid snapshot for the intended document and reset
its reconciliation cursor to that snapshot revision. Until then, do
not send stale-base commands; if user intent needs retry, rebuild and
validate it against the new view, never silently retry stale coordinates.
Missing selection continuity requires an explicitly established new
host selection or an unresolved selection state per CORE-002.

A state-changing transaction may happen while a snapshot is obtained.
The SDK must establish an observation cursor at the captured revision,
or retain and replay only a provably ordered contiguous sequence
starting there. If queued changes cannot establish that continuity,
discard them and repeat the resnapshot procedure rather than filling a
gap from guesses. Snapshot adoption, subscription lifecycle, bounded
buffering, notifications and listener scheduling belong at the SDK
boundary. The Rust core does not require callbacks, network
subscriptions or a host event loop for this contract.

## Deterministic design replay

Fixture `doc-d`, revision 12, uses CORE-001's review schema and
CORE-002's byte/affinity semantics. All text in this replay is ASCII,
with unmarked content and no unspecified properties:

```text
root: [G, H]
G (group): [A, B]
H (group): [C]
A (paragraph): "ink"
B (paragraph): "note"
C (paragraph): "other"
```

### Localized edit, revision 12 to 13

Submit a transaction at revision 12, inserting `!` at `A[3,3)`. Its
valid source caret is A byte 3, after affinity.

```text
Changed(doc-d, base 12, revision 13)
  changes: [TextSplice(A, [3,3), "!", no mark adjustments)]
  affected: [A], root-list changed: false
  selection: Mapped(A, byte 4, after, revision 13)
```

Replay on revision 12: A becomes `ink!`; G, H, B, C, all identities
and every child list remain unchanged. A whole-document projection or
even A's unchanged prefix `ink` is not required in the ordinary edit
payload. The source caret maps after the inserted byte by affinity.

### Ordered structural batch, revision 13 to 14

From the accepted revision-13 view, move B from G index 1 into H
index 0, then delete C from H's **staged** index 1. Source selection is a
range from B byte 1 (before affinity) to C byte 2 (after affinity).

```text
Changed(doc-d, base 13, revision 14)
  changes:
    Move(B, G/index 1, H/index 0)
    Delete(C, H/index 1, removed [C])
  affected: [B, G, H, C], root-list changed: false
  selection: Unresolved(focus block deleted; destination revision 14)
```

| Stage (not an intermediate committed view) | G list | H list | Anchor consequence |
| --- | --- | --- | --- |
| Base 13 | [A,B] | [C] | B byte 1 and C byte 2 resolve. |
| After move | [A] | [B,C] | B retains ID and byte 1; C is still live. |
| After delete (final revision 14) | [A] | [B] | Focus on C is unresolved, so the range is unresolved; no substitution of B as the caret. |

If the source selection was instead a single valid B byte 1 caret,
its mapped result at revision 14 retains B, byte 1 and affinity after
the move; the unrelated delete does not move it. No copied A/B text,
deleted C contents or G/H block payloads occur in this change set.
Only one revision is emitted for the two records in the batch.
After the move, attempting to delete C from its obsolete index 0
would not replay this accepted result and must be treated as a mismatch.

A deletion of an additional group in a different case would list the
group and all its descendants in preorder; a moved group would keep
the same descendant IDs without serializing each descendant body.
For a top-level move, root-list changed is true and the virtual root
never enters affected IDs.

### Formatting reconciliation example

Independently reuse CORE-001's revision-9 `P3` (unmarked text
`solar ink`). In one accepted batch, replace the old range [6,9) with
`wind`, apply bold [6,10), then apply emphasis [0,10):

```text
Changed(doc-a, base 9, revision 10)
  TextSplice(P3, [6,9), "wind", no mark adjustments)
  MarkRuns(P3, [6,10), [6,10): {bold})
  MarkRuns(P3, [0,10), [0,6): {emphasis}, [6,10): {bold, emphasis})
  affected: [P3], root-list changed: false, selection: Unrequested
```

Replay produces the exact revision-10 semantic contents from
CORE-001: `solar wind`, emphasis only on [0,6), both marks on [6,10).
Neither an unchanged text prefix nor the markup used by a renderer is
a mark-run payload. The final record covers the range affected by that
formatting operation; the block's untouched parent and siblings are
not copied.

### No-change and rejected contrasts

At committed revision 14, submit an empty legal batch or move B
within H to its existing post-detach index 0.
The valid no-op returns NoChange at 14, empty changes/affected IDs,
no root-list change, and the supplied valid selection unchanged.
No history event or revision 15. A legal inverse pair in one batch
whose final semantic state is identical is likewise no-change.
In an independent mark fixture, applying a mark already present also
returns NoChange rather than a redundant accepted event.

Contrast a revision-14 batch that first moves B to its existing index
and then inserts 1,048,573 ASCII bytes at A[4,4). A already contains
4 bytes (`ink!`), so projected block size is 1,048,577, above
CORE-003's inclusive 1,048,576-byte ceiling. Reject using profile
`core-validation-v1`, class `quota-rejected`, reason `limit-exceeded`,
operation index 1, limit `block-text-bytes`, maximum 1048576 and
optional observedAtLeast 1048577. Do not include supplied content or
IDs in the diagnostic. Revision 14 and the complete pre-call view,
identity bookkeeping and history remain unchanged.

Likewise, a well-formed request carrying old base 12 against revision
14 is `stale-revision / base-revision-mismatch` at the envelope, not
NoChange even if the intended operation would have no effect. A missed
or unknown commit outcome requires an authoritative snapshot before
any retry. No partial success, accepted transition or new mapping is
returned for typed rejections.

### Gap contrast

Consumer X received 12→13 and successfully holds revision 13. It
can replay 13→14, obtaining the final view above and the matching
revision. Consumer Y missed the 12→13 delta and still holds revision
12. If 13→14 arrives (even though B, C and their positions look valid
on revision 12), its base does not match. Y **must not** apply
the structural patch or relabel its snapshot revision 14; otherwise
it would silently retain A as `ink`, losing the accepted edit.

Y requests a resnapshot and installs a complete authoritative
revision-14 projection: root [G,H], G [A], H [B], A `ink!`, B
`note`, C absent. If its prior selection lacked a continuous valid
mapping, it stays unresolved until the host explicitly establishes
a selection. If a 14→15 transition has already occurred, Y may replay
it only through a contiguous observation path from the captured
revision 14; otherwise resnapshot again. Do not confuse obtaining a
current projection with successfully applying missed historical deltas.

## Review and evidence boundary

Retain the exact reference traces, ordered records, affected IDs,
mapping outcomes and wrong-base counterexample. Independently replay
each stage and verify unchanged unrelated state, equal-revision
no-change, atomic rejection, and full recovery by a revision-stamped
snapshot. The planned implementation will need deterministic
round-trip replay and change-size fixtures plus native/WASM parity,
lost/duplicate/out-of-order delivery and snapshot-race tests at the
applicable layers. None is a shipped runtime or subscription claim.
No serialization, persistence, collaboration or bridge technology is
selected here.
