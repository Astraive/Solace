# WASM-005: Bounded revisioned dispatch control

The narrow `wasm005-revisioned-dispatch-v1` candidate selects ABI 3, wire
`wasm005-bounded-dispatch-v1` revision 1. It is an explicit extension of the
known-only handle lifecycle, not the complete `wasm-bridge-v1` host.
See [WASM-005](https://github.com/Astraive/Solace/issues/131),
[bridge contract](wasm-boundary.md), [handle ownership](wasm-handles.md),
and [validation](validation-contract.md).

## Authority and admission

The verified intentional public wrapper exposes only its declared usable families: projected known
portable open, known read, dispatch context read, bounded dispatch control,
close and teardown. Old ABI 1 and ABI 2 initialization remain distinct and
do not silently upgrade a read-only handle. Actual usable session handles
and separate lineage tokens are opaque object identities in one binding,
checked with the native registry owner, slot and generation. The local
lineage stamp is an exact checked monotonically issued 64-bit context
corroboration, never a capability or global identifier. Reopening the same
portable ID produces a distinct actual core lineage and stamp. Neither
decimal revision/stamp representation nor portable identity can reconstruct
the live key. The context metadata is a copied observation, not a live
mutable authority.

The owning adapter checks capacity before copying/decoding open data. The
shared codec admits only known compatible editable documents within the
single 1 MiB open chunk. Inspection-only opaque payloads are refused rather
than silently discarded. The projected session admits its actual known
model under the projection invariant below before publishing a slot.
Failed opens consume neither slot nor lineage stamp. Close invalidates both
opaque identities and the native slot before release. Disposed/foreign keys
are refused before command capture. The complete actual command byte count
is at most 64 MiB (67,108,864); the owned non-shared typed-array capture and
Rust parser check it independently. No caller response capacity, pointer,
reentrant callback or unbounded native borrow is accepted.

## SDP1 exact request framing

Fixed little-endian integers; no implicit coercion. `I(s)` is a nonempty
u16 byte length plus exactly that many UTF-8 bytes (maximum 256).
`T(s)` is u32 byte length plus exact valid UTF-8 bytes. Check actual
extents before allocation; a false declared length is malformed, not a
measured quota breach. The complete frame is:

- ASCII `SDP1`, u16 version 1, u16 zero flags, u32 exact observed total.
- u64 owner-scoped lineage stamp, I(document ID), I(schema ID), u32 schema
  version, I(validation profile), I(segmentation profile), u64 declared
  expected revision.
- u8 history intent: command 0, typing 1 followed by u64 run,
  composition commit 2, external grouping 3 (no external authority).
- u8 selection: unrequested 0, caret 1 followed by endpoint, range 2
  followed by anchor and focus. Endpoint is I(block ID), u8 offset unit
  (UTF-8 byte 0, UTF-16 code unit 1, grapheme ordinal 2), signed i64
  position, u8 affinity (before 0, after 1).
- u16 operation count, then in order u8 opcode, u32 body byte extent, and
  exact body. No extra bytes.

The declared readable scope is checked against the actual native context
before interpreting intent/selection/operation payloads. An explicit
actual context is retained from the checked lineage key; declared fields
are never synthesized from the target's current state. Exact revision
bytes are converted only by the versioned native bridge representation.
Host display uses decimal strings, not unsafe JavaScript numbers.

Parent/target is u8 virtual root 0 or block 1 followed by I(block ID).
The actual core receives a typed root sentinel distinct from lexical IDs.
Known block type tag is group 0, paragraph 1, heading 2.

| Opcode | Ordered body |
| --- | --- |
| 1 insert | Parent, u32 index, I(fresh ID), type, u8 heading level (0 on nonheading), T(text), u32 canonical sparse mark run count, each u32 start/end and u8 known set (1 bold, 2 emphasis, 3 both). Groups require no text/runs. No prelinked children. |
| 2 delete | Target. |
| 3 move | Target, parent, u32 index. |
| 4 replace text | I(target), signed i64 start/end canonical UTF-8 positions, T(text). |
| 5 mark edit | I(target), signed i64 start/end, I(mark name), u8 apply 0/remove 1. |
| 6 property patch | I(target), u32 ordered entry count, u8 set 0 + I(key)+value or unset 1 + I(key). |
| 7 split | I(target), signed i64 split position, I(fresh ID), second type. |
| 8 join | I(left), I(right), I(survivor). |

Properties are typed null 0, false 1, true 2, signed i64 safe integer 3,
T(text) 4, array 5 + u32 count/items, record 6 + u32 count/key-value pairs.
Containers and exact logical supplied costs share the CORE-003 grammar:
depth 32 inclusive, key overhead 1 + UTF-8, record/array overhead 1,
integer 9, text 1 + UTF-8, bool/null 1. The actual core schema admits only
known review-core properties. Unset is not null. A bounded decoder rejects
unconstructable typed input separately from actual native stage failure;
valid representable operations reach the one authoritative driver in
declared order. Initial marked insert requires already canonical runs;
the actual core validates Unicode-17 scalar and grapheme boundaries and
canonical union; no normalization of an invalid wire run. CORE-003 count
1024 and supplied payload 8,388,608 bytes are distinct envelope quotas
with no operation index. Error diagnostics never echo caller text or IDs.

## Recoverable projection admission

For this known schema the future complete semantic projection
representation `SPS1` has fixed binary framing:

- ASCII SPS1, u16 version 1, u16 zero flags, u32 total; u64 lineage stamp;
  I(doc), I(schema), u32 schema version, I(validation), I(segmentation),
  u64 captured revision; u32 root count + ordered I(root IDs); u32 block
  count + canonical preorder rows.
- Row: I(ID), u8 type, u8 typed heading level (0 otherwise), u32 child
  count + ordered I(child IDs), u32 text length + exact UTF-8, u32 mark
  run count + 9 bytes per canonical sparse run. Group text/marks are zero.

The admitted tree has exactly one incoming root/child reference per live
row. Hence the exact complete projected byte charge is
`H + 18*N + 2*I + T + 9*R`, where H is the fixed context/count header
including length prefixes, N live rows, I total live ID UTF-8 bytes, T
total live text UTF-8 bytes, R canonical mark run count. A fixed trusted
adapter configuration, never a wire-supplied budget, first measures actual
known model rows. The shared real core driver computes the final candidate
from actual unique affected IDs, subtracting old row dimensions and adding
candidate dimensions before any commit; root/child references are charged
to their live rows, so unrelated sibling lists are not scanned for a
localized edit. The exact charge at admission and precommit is limited to
134,217,728 bytes. Proven excess refuses with bridge-bulk-bytes; unsupported
or unproved representation/overflow refuses unsupported-bridge-projection.
Core schema and semantic quotas still apply unchanged. The cache updates
only inside one exclusive successful commit; a NoChange or rejection
retains the actual previous snapshot, history/outbound and charge. No
unguarded projected history replay is exposed.

This is a representation and precommit fit proof, not an implemented
public snapshot/capture encoder or memory/performance guarantee. The
future [WASM-007 #133](https://github.com/Astraive/Solace/issues/133) must
implement and independently qualify the exact complete captured
representation before a complete recovery family is advertised.

## SDA1 narrow control and diagnostics

The actual owner reserves at most 4096 control bytes before staging. One
core `SelectionTransactionOutcome` is retained. SDA1 is ASCII magic,
u8 version 1, u8 outcome tag (0 NoChange, 1 accepted changed needing
snapshot, 2 current context observation), u16 observed total; u64 stamp,
I(doc), I(schema), u32 version, I(validation), I(segmentation), exact
u64 base and u64 successor. Changed is the actual successor; NoChange and
context read retain equal revisions. The host copies and decodes these
exact bytes, retaining every valid scalar including leading U+FEFF in a
logical identity. Changed reports `accepted` and
`projection: "snapshot-required"`. It is not an empty successful delta,
full-tree response, caller-projection adoption, or a claim that a capture
family is currently available. The future
[WASM-006 #132](https://github.com/Astraive/Solace/issues/132) consumes the
actual ordered native change records and selection result, with its own
16 MiB response bound; it must not rerun an edit or relabel an actual
accepted change rejected when a full delta cannot fit.

Boundary diagnostics identify the actual wire/admission phase. Known
native validation returns the real CORE-030 class/reason/profile, actual
operation index and limit when applicable. Projection errors remain
separate bridge typed failures. Synchronous known internal failure is
not-committed, not a fabricated validation class; a trap or interrupted
handoff after possible commit is outcome-uncertain and the instance holds
rather than silently retrying or retargeting. Both native diagnostic
encoding and copied structured diagnostic are bounded to 1024 bytes, not
raw error display, source values or stack traces.

The real browser fixture uses original small known models and verifies
serial known read fields after actual mixed edits and typed rollback,
not a claimed public full snapshot. Native and emitted browser
qualifications remain scoped to their checked exact artifact, runtime and
fixture receipts; no full-host, DOM, SDK, persistence, opaque edit,
recovery, latency or broad browser support follows.
