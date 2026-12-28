# CORE-004: Local undo, redo and selection restoration

**Status: provisional design, not implementation.** Review in
[CORE-004](https://github.com/Astraive/Solace/issues/43) after the
[document semantics](document-semantics.md) and
[selection-offset contract](selection-offsets.md) (CORE-001/002) are
accepted. This is an initial single-document, single-local-history policy,
not a shared or persisted history protocol, wire representation, or API.

## History invariants

| Invariant | Required behavior |
| --- | --- |
| Authority | The core owns accepted history and replay, not the renderer. An adapter may express intent and typing-run boundaries, but cannot publish, split, reverse or reconstruct a committed edit outside core validation. |
| Transaction vs group | A state-changing accepted transaction produces exactly one successor revision, regardless of operation count or history grouping. A group can contain several consecutive committed transactions; it is one user-visible undo step, not one original revision. |
| Atomic replay | Undo applies the most recent retained group's inverse transactions in reverse order; redo reapplies its forward transactions in original order. Publish one atomic state-changing transition and **one new revision** for either action after validating the entire staged result. Never rewind or reuse a document revision. |
| Stacks | Undo and redo are LIFO stacks of whole groups, unique across the two stacks. A successful undo transfers one group from undo to redo, and a successful redo transfers it back. Replay does not create replacement groups. Exhausted history returns an explicit empty-history outcome without a revision change. |
| Rejection and empty results | Invalid or stale operations cannot change content, revision, current committed selection, stacks or open grouping state. A rejected replay likewise leaves all state untouched; report the failure. An accepted operation that changes no document state creates no group or redo invalidation; details of its change-stream result are CORE-005 scope. |
| New local edit | A state-changing accepted local edit invalidates all existing redo groups **after** successful validation. Selection-only changes, rejection, and canceled or uncommitted composition do not invalidate redo. |
| Scope | History is local to an active editing lineage/session; reopening a saved portable document does not imply restoration of prior history. Persistent history or cross-peer redo needs a separate decision. |

An inverse must restore the exact logical content, marks, properties,
tree membership/order and stable identities changed by its group. The core
keeps sufficient replay data for both directions. When undoing a deletion
or redoing an insertion, the original logical block and subtree IDs can
be restored deliberately by history replay. A regular new insert may
not reuse those IDs for different logical blocks. Replay stages internal forward/inverse intents against the current expected
semantic state, not the original public transaction base revision. It
still validates schema, relationships and resource invariants.

## Group boundaries

The following are semantic intent categories, not shipped API arguments.
Every edit is still an atomic transaction against the current base.
The host records an explicit typing-run token and boundaries with the
edit intent. It ends a run after 1,000 ms or more between committed
typing inputs (using the host's monotonic input timing), a selection or
focus change not caused by the continuing edit, a document/session
switch, or any non-typing command/composition/undo/redo. Record the
resulting boundary with a fixture; Rust does not read wall-clock time to
group a deterministic replay.

| Accepted intent | Grouping policy |
| --- | --- |
| Consecutive ordinary typing | Combine adjacent, nonempty text insertions in the same live text block only when they share the active typing-run token, the before caret is collapsed at the previous recorded after caret, the insertion starts exactly there, and the mapped after caret advances at the inserted trailing edge. Every accepted transaction still has a separate revision. A token cannot override the adjacency, selection or block checks. |
| New typing run, relocation, range replacement, deletion/backspace | Close the existing run; start a new group for an accepted edit. The first contract does not coalesce deletion, paste, replace-selection or other intent merely because its operations alter text. |
| Explicit command (e.g. move block, format, paste) | Exactly one independent group for its successful state-changing transaction. Never append it to typing, even at the same caret. |
| Multi-operation command | All operations in the accepted batch belong to one group. Do not split it by operation, block or renderer update. In the first policy only single-insertion transactions can join a typing run. |
| IME composition | Provisional composition updates and cancellation are host presentation state, not committed document edits. Starting composition ends ordinary typing grouping. The final accepted state-changing composition transaction gets exactly one independent group regardless of its provisional updates. A rejected or canceled composition does not create a group or discard redo. |
| Undo or redo | On successful replay, finalize the open typing run and move the existing group atomically, without grouping replay with typing. A rejected replay preserves core history; the host starts a new typing-run token after the user's explicit action. |

An abandoned or rejected candidate edit does not create a group. A
selection-only user action may end a typing run but cannot alter the
existing stacks. The first grouping contract deliberately excludes
time-based grouping of structural commands or concurrent peers.

## Count and byte retention

Use the initial local-history budget of **100 whole groups and
8,388,608 bytes (8 MiB)** in total across undo + redo. These are proposed
semantic policy constants, not measured heap use or public
limits. The implementation must record an exact, versioned internal
history-record byte-accounting representation before claiming this
budget is enforced. The native CORE-023 representation is documented
in [history record accounting v1](history-record-accounting.md). Charge each group's complete retained forward and
inverse replay records, payloads (including deleted subtree content and
marks/properties), original identity references, grouping metadata, and
stored selection endpoints. Include metadata/length overhead; charge
logical retained bytes even if storage is deduplicated/shared. No
unmetered replay snapshots or external side stores may evade the cap.
Use checked accounting before retention; an unrepresentable charge is
not zero and must be treated as over budget. The internal accounting
representation is not the portable codec.

1. A successful new edit clears redo, then appends or starts its group.
   Evict oldest complete undo groups until both budgets hold. Never
   truncate a retained group or keep a partial inverse.
2. If extending a typing group would exceed the byte budget *for that
   group alone*, finalize the old group before appending the current edit
   as a fresh undo group. Apply the usual oldest-first eviction.
3. If a single accepted transaction's complete replay record exceeds the
   byte budget, retain none of it. Keep the accepted document edit, clear
   both stacks, and report an explicit non-undoable history barrier.
   Older history must not be replayed across the unrecorded change.
   Later accepted local edits may create history beyond the barrier.
4. Undo/redo move an immutable already-charged record; combined count and
   byte charge stay constant. Rejection or cancellation cannot evict a
   group or discard redo. Report the number of retained undo/redo steps
   and explicitly indicate a retention barrier/eviction where observed.

For review: 101 eligible separate small groups (combined charge below
8,388,608 bytes) retain the newest 100 and evict the earliest; if 99
groups already total 8 MiB, a further accepted group must evict enough
whole oldest groups to fit even though count alone allows it. A single
group of 8,388,609 accounted bytes clears both stacks after the accepted
document change. Undo then reports no retained step rather than
crossing the barrier. Implementation evidence must include exact
accounting and boundary tests, not estimates derived from process RSS.

## Selection state and restoration

Store the first transaction's validated **before** selection and the last
transaction's **after** selection in each group. Each is either a valid
CORE-002 caret/range including anchor/focus roles and affinities, or an
explicit absent/unresolved selection. Other selection movement does not
rewrite the recorded endpoints. On ordinary accepted transactions, map
the previous committed selection using the CORE-002 staged mapping rules
(including segmentation/affinity adjustments and stable IDs).

- An ordinary deletion of an anchored block or ancestor leaves the
  affected anchor, and hence its whole range, explicitly unresolved.
  Record that outcome; do not synthesize a nearest sibling or bind an
  offset to a different logical block. The host may make a separate,
  explicitly validated selection in the current document. That does
  not retroactively replace the group's recorded post-selection.
- After successful undo, restore the group's **before** selection;
  after successful redo, restore its **after** selection. Resolve the
  historical stable IDs and offsets against the exactly restored
  corresponding semantic state, validate the grapheme boundaries,
  and stamp a selection with the **new** committed revision. Preserve
  anchor/focus roles, logical affinities and derived direction. Do not
  apply the historical revision directly to today's snapshot.
- If a stored selection was absent/unresolved, or a candidate cannot be
  validated against the expected restored state, return an explicitly
  absent/unresolved selection for the new revision. Do not guess a
  substitute. The host can request a fresh snapshot and select a live
  current location explicitly. An invalid document replay itself
  rejects atomically, rather than hiding the inconsistency with a
  selection fallback.

A selection is not document content. Host focus, screen position,
scrolling and an unfinished IME overlay are not replay data. They remain
platform responsibilities.

## Out-of-band accepted changes

The first local-history contract has **no concurrent history remapping**.
Any accepted state-changing remote, externally assembled or out-of-band
change not represented in the same validated local history lineage
closes the grouping run and clears both stacks at the accepted transition.
This deliberately prevents stale inverses from being replayed on changed
content. Map the current selection through contiguous accepted changes
when the CORE-002 contract permits; if mapping is missing/discontinuous,
report unresolved and let the host establish a new current selection.
Do not infer remote ordering, rebase inverses, resurrect somebody else's
deleted identity or undo another peer's operation. Rejected external
changes and no document changes do not create an accepted barrier.
Retain the accepted state and revision; later local edits may create new
history. A different remote history-preservation policy requires explicit
review and replay/selection parity evidence.

## Reference review trace

All positions below are canonical UTF-8 byte boundaries; the text is
ASCII to keep the history case independent of visual layout. Document
`doc-h` starts at revision 10 with root `[G1, G2]`, group `G1: [P1]`,
group `G2: [P2]`, paragraph `P1: "a"`, paragraph `P2: "keep"`.
There are no marks or additional properties. The caret is on P1 at
byte 1, affinity after. Both stacks are empty, and the rightmost stack
item is the top. T = one typing group, M = one explicit move group.
The caret displayed in each row has that row's resulting revision.

| Operation | Resulting revision | P1 text | G1 / G2 child order | Selection | Undo / redo |
| --- | ---: | --- | --- | --- | --- |
| Insert `b` at P1 byte 1, typing run `t1` | 11 | `ab` | `[P1] / [P2]` | P1 byte 2 after | `[T] / []` |
| Insert `c` at P1 byte 2, same run, less than 1,000 ms later | 12 | `abc` | `[P1] / [P2]` | P1 byte 3 after | `[T] / []` |
| Move P1 under G2 at index 0 (explicit command) | 13 | `abc` | `[] / [P1,P2]` | P1 byte 3 after | `[T,M] / []` |
| Undo M, restoring prior parent/order | 14 | `abc` | `[P1] / [P2]` | P1 byte 3 after | `[T] / [M]` |
| Undo T, reversing both typing transactions atomically | 15 | `a` | `[P1] / [P2]` | P1 byte 1 after | `[] / [M,T]` |
| Redo T, replaying both typing transactions atomically | 16 | `abc` | `[P1] / [P2]` | P1 byte 3 after | `[T] / [M]` |
| Redo M | 17 | `abc` | `[] / [P1,P2]` | P1 byte 3 after | `[T,M] / []` |

Root order stays unchanged, P2 remains `keep`, and both logical block
IDs survive the move. Undo and redo of T each produce one new revision,
not the original revisions 10–12 or a replay of outward intermediate
states.

### Negative controls: redo survives

Start each contrasting case independently at the revision-15 row, with
`P1: "a"`, caret at P1 byte 1 after, undo `[]`, redo `[M,T]`.

| Input | Required result |
| --- | --- |
| Start and update provisional composition with text, then cancel before commit. | Revision **15**, P1 unchanged, original caret/selection and document unchanged, undo still `[]`, redo still `[M,T]`. No group or accepted document event. |
| Submit atomic batch: insert `x` into P1 at byte 1, then insert another paragraph using existing ID P2 in G1 at index 1. | Reject duplicate ID in the second operation. Discard the staged insertion, leave revision **15**, P1 `a`, original caret, both stacks and change stream unchanged. |
| Contrast: commit final IME text `é` at P1 byte 1 (valid composed scalar, UTF-8 length 2). | One new group I, revision **16**, P1 `aé`, caret P1 byte 3 after, undo `[I]`, redo `[]`. Intermediate composition updates create no group. |
| Contrast: accepted two-operation command inserts fresh paragraph P3, text `note`, under G1 at index 1; then applies `bold` to P3 bytes `[0, 4)`. | Revision **16** only, G1 children `[P1,P3]`, P3 text `note` entirely bold, P1 caret unchanged except revision. Undo `[C]`, redo `[]`. Undo C at base 16 publishes revision **17**, removes P3, restores G1 children `[P1]` and the P1 byte-1 after caret, undo `[]`, redo `[C]`. |

### Deleted-anchor history fixture

Independent fixture at revision 20: root `[L, R]`, paragraphs L
`"xyz"` and R `"keep"`, caret on L byte 1 after; empty stacks.

| Input | New revision | Root | Selection |
| --- | ---: | --- | --- |
| Delete L (group D) | 21 | `[R]` | Unresolved, never a caret on R by inference. |
| Undo D | 22 | `[L,R]` | Restored L (same ID, text and position), byte 1 after at revision 22. |
| Redo D | 23 | `[R]` | Unresolved again; return the recorded after outcome. |

An independent host selection of R between those actions does not rewrite
the group's captured selections. An accepted out-of-band change instead
creates a history barrier as defined above; previous D cannot be replayed
from it.

These are design traces and expected contrasts. No editor, history
implementation, browser/native runtime, concurrent undo behavior, or
memory benchmark was executed. Record independent review of the group
boundary and both contrast cases; validate this contract against
[CORE-023](https://github.com/Astraive/Solace/issues/103)
and later native/WASM mock-free fixtures before claiming behavior.
