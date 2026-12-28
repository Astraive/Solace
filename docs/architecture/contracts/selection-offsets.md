# CORE-002: Unicode offsets and stable selection anchors

**Status: design specification, not implementation.** Review this
contract in [CORE-002](https://github.com/Astraive/Solace/issues/39) after
[CORE-001](document-semantics.md) is accepted. The example fields are
semantic notation, not a wire format or released API.

## Canonical text coordinates

| Decision | Rule |
| --- | --- |
| Text | Preserve the exact Unicode scalar sequence in a block. Neither offset conversion nor anchor resolution performs NFC/NFD normalization, case folding, or replacement of invalid input. Reject malformed UTF-8 and unpaired UTF-16 surrogates when decoding text into the model. |
| Core coordinate | A logical text offset is a zero-based count of UTF-8 bytes from the beginning of the current text block. It denotes a boundary between bytes, not a byte index to read. Valid editing and selection endpoints must be Unicode scalar boundaries and extended grapheme cluster boundaries. |
| Host coordinate | A browser or native adapter may express an endpoint in UTF-8 bytes, UTF-16 code units, or a grapheme boundary ordinal. It must name the unit explicitly and convert against the exact same block text and revision. A UTF-16 coordinate counts units, not code points; a grapheme ordinal counts whole clusters before the boundary. |
| Bounds | Start is zero; end is the complete byte/unit/cluster count. Empty text has only boundary zero. Reject negative, nonintegral, overflowed, out-of-range, and interior positions. Check arithmetic before conversion; exact numeric limits and stable failure identifiers are defined separately. |
| Segmentation | Use the pinned Unicode 17.0.0 default extended grapheme cluster rules in [UAX #29 revision 47](https://www.unicode.org/reports/tr29/tr29-47.html#Grapheme_Cluster_Boundaries) as the initial profile for this contract. The profile is shared by native and WASM paths; an OS or browser's segmentation is not an independent semantic authority. Pin the actual segmentation dependency/data revision when implementing it. |

A conversion succeeds only when all coordinate systems identify the same
logical boundary. The UTF-8, UTF-16 and ordinal values for a boundary
must round-trip exactly. Do not silently select the nearest cluster,
drop combining marks, split a surrogate pair, or split a joined emoji.
A host's intermediate composition or visual caret position may not itself
be an engine boundary; the host must translate and validate intent before
submitting an edit.

Unicode profile upgrades require a reviewed decision and new conformance
and parity evidence. Retain the existing profile in old receipts.
If an incoming edit relies on differing segmentation, the adapter must
resolve that mismatch explicitly against the chosen engine profile.
No version floor for the OS, browser, runtime or segmentation library is
established here.

## Stable anchors and ranges

A text anchor consists of document identity, committed revision, stable
block ID, canonical byte offset, and logical affinity (`before` or
`after`). The ID must name a live text block. A caret is one valid
anchor. A range contains the original anchor and focus endpoints, each
with its own affinity. Positions are logical, not visual screen positions.

Both range endpoints must resolve against the same document revision.
Within a block, normalize a range to its lower and upper offsets. Across
blocks, compare the text blocks by their order in a depth-first preorder
walk of the committed tree, then compare offsets. This order is
independent of visual direction or viewport position. The normalized
interval is half-open, but the original anchor and focus roles remain
intact. A range is forward when anchor precedes focus, backward when
focus precedes anchor, and collapsed when both point to the same place.
Do not swap roles just to normalize it. A supplied collapsed selection
has one affinity (conflicting affinities at the same location are
ambiguous and rejected).

A browser adapter must map actual DOM selection endpoints into the
logical block text and preserve the anchor/focus roles. A DOM text-node
offset is not automatically block-relative; an element child index is
not a text offset. A native adapter similarly identifies its selection
unit and maps to the block. The exact inverse conversion reproduces the
canonical endpoints on the same snapshot. Rendering, visual bidi caret
movement and IME event handling are separate platform concerns.

## Mapping after accepted edits

Resolution and mapping are distinct. Resolution accepts only a valid
anchor at the requested document revision (including an explicitly
opened historical snapshot). Mapping transforms a previously valid anchor
through identified, contiguous accepted changes from its source revision
to the destination revision. A stale anchor cannot be applied directly
to current text, even if its byte happens to be a valid endpoint there.

### Single-block replacement

For an accepted replacement of old range `[a, b)` with text containing
`L` UTF-8 bytes, let `x` be the old anchor offset in that same block.
Map the byte coordinate before checking new segmentation:

| Old coordinate | New coordinate |
| --- | --- |
| `x < a` | `x` |
| `x > b` | `x + L - (b - a)` |
| `a = b = x` (insertion at the anchor) | `a` for before affinity; `a + L` for after affinity |
| `a <= x < b` (nonempty replaced range) | `a` for before affinity; `a + L` for after affinity |
| `x = b`, with `a < b` | `a + L`, immediately before the surviving suffix |

Use checked arithmetic. Deletion is replacement with `L = 0`, so
anchors in the removed interval and its trailing edge meet at the join.
The affinity belongs to the logical edit boundary, not a left/right
visual caret preference.

An accepted edit can change segmentation near the join (for example,
inserting a combining mark after an existing letter). If a *mapped*
candidate is no longer a grapheme boundary, resolve to the nearest valid
boundary in the affinity direction (preceding for before, following for
after). Report that this remapping adjusted the coordinate. This is a
deterministic mapping of previously validated state, not permission to
clamp malformed, stale, or nonboundary caller input.

For a multi-operation transaction, apply mapping in staged operation
order using each operation's resulting text and segmentation. The
final mapped anchor carries the single committed successor revision; a
rejected transaction produces no mapping or committed revision change.

### Block and range changes

| Accepted change | Anchor outcome |
| --- | --- |
| Insertion of other blocks, block moves, or edits unrelated to the block text | Keep anchor ID and text coordinate, and advance to the accepted document revision. After a move, recompute ordering from the new committed tree. |
| Text replacement in the anchor's block | Use the coordinate and segmentation mapping above. |
| Deletion of the anchor's block or ancestor | The anchor is unresolved for the new revision. Do not bind it to an adjacent block, row index, or new ID. A range with an unresolved endpoint is unresolved as a whole, even if its other endpoint remains valid. |
| Missing source snapshot or discontinuous change history | Report that mapping cannot be established. Obtain a current snapshot and an explicit new host selection rather than treating an old byte offset as current. |

Handle range endpoints independently, preserving anchor and focus roles.
Recompute normalized order against the destination snapshot; if block
order genuinely reverses, the derived direction changes with that order,
not by swapping endpoint roles. If mapped endpoints meet, return a collapsed
caret with the mapped focus's affinity. History restoration, split/join
identity-specific remapping, and recovery selections for deleted blocks
need their own reviewed rules. Until that mapping is defined, do not
guess a replacement identity for an affected block.

## Reference fixture: mixed logical text

Document `doc-u`, revision 7, text block `P1`, contains
`Aé👩‍💻אבZ` (no spaces). The sequence is:

```text
U+0041 U+0065 U+0301 U+1F469 U+200D U+1F4BB U+05D0 U+05D1 U+005A
UTF-8 hex: 41 65 CC 81 F0 9F 91 A9 E2 80 8D F0 9F 92 BB D7 90 D7 91 5A
```

| Logical boundary | UTF-8 bytes | UTF-16 units | Grapheme ordinal |
| --- | ---: | ---: | ---: |
| Before A | 0 | 0 | 0 |
| After A | 1 | 1 | 1 |
| After e + combining acute accent | 4 | 3 | 2 |
| After woman-technologist ZWJ sequence | 15 | 8 | 3 |
| After first Hebrew letter (U+05D0) | 17 | 9 | 4 |
| After second Hebrew letter (U+05D1) | 19 | 10 | 5 |
| After Z | 20 | 11 | 6 |

The text has 20 bytes, 11 UTF-16 units, 9 scalar values, and 6 extended
graphemes. These are design fixture coordinates, not measured
browser/native behavior. A native reference host uses a tagged byte
coordinate; a browser reference host uses a tagged block-relative
UTF-16 coordinate. A native provider of UTF-16 instead uses the same
explicit UTF-16 converter.

| Logical selection at revision 7 | Native byte input | Browser UTF-16 input | Normalized result |
| --- | --- | --- | --- |
| Caret after combined e, affinity after | 4 | 3 | Canonical byte 4, grapheme ordinal 2 |
| Caret after emoji, affinity before | 15 | 8 | Canonical byte 15, grapheme ordinal 3 |
| Backward range from after second Hebrew letter to before emoji | Anchor 19, focus 4 | Anchor 10, focus 3 | Canonical `[4, 19)`, ordinals `[2, 5)`; original anchor 19 and focus 4 retained |
| Forward counterpart | Anchor 4, focus 19 | Anchor 3, focus 10 | Same interval; original anchor 4 and focus 19 retained |

The ranges select the emoji plus both Hebrew letters in logical order.
Their visual rendering is not used to infer direction.

### Replay accepted mapping examples

Each edit below starts independently from the indicated fixture. The
single successful transition is 7 → 8 for the mixed fixture.

| Edit and previous anchor(s) | Expected result at revision 8 |
| --- | --- |
| Insert ASCII `!` at old byte 15 (UTF-16 unit 8). Old caret at 15, before affinity. | Byte 15 (unit 8), still immediately before the inserted character. |
| Same insert, old caret at 15, after affinity. | Byte 16 (unit 9), immediately after the inserted character. |
| Same insert, old backward range anchor 19, focus 4. | Byte anchor 20, focus 4 (units 11, 3). Backward range normalized to `[4, 20)`. |
| Delete old bytes `[4, 17)` (units `[3, 9)`); old caret at 15 or 17, either affinity. | Remaining scalars: `A e U+0301 U+05D1 Z`. Each caret maps to byte 4 (unit 3), still a valid boundary. |
| Same deletion, old backward range anchor 19, focus 4. | Byte anchor 6, focus 4 (units 4, 3); backward interval `[4, 6)` selects only U+05D1. |
| Delete `P1` while its selection is present. | Explicit unresolved anchor and range; no fallback to another block. |

Separate resegmentation fixture starts at revision 1 with text `ab`.
Insert U+0301 at byte 1. Revision 2 text has bytes
`61 CC 81 62` and grapheme boundaries 0, 3, 4. A before-affinity
anchor at old byte 1 first maps to candidate 1, now invalid, then
moves to byte 0 (UTF-16 unit 0) with an explicit adjustment. The
after-affinity anchor moves to valid byte 3 (unit 2), without an
adjustment. The two outcomes are intentional affinities, not input
clamping.

For an independent cross-block range, assume root order `[L, R]` at
revision 1, with text `ab` in L and `cd` in R. The anchor is L byte 1
and focus is R byte 1. The normalized interval starts at L1 and ends
at R1, forward. A committed move placing R before L advances to
revision 2. The anchor remains L1 and focus remains R1 with the same
affinities, while the normalized interval now starts at R1 and ends at
L1, backward. The endpoint roles did not swap.

### Negative controls

| Caller input or invalid mapping | Required failure |
| --- | --- |
| Mixed fixture at revision 7, UTF-8 byte 5 | Interior of U+1F469 encoding; not a scalar boundary. |
| Same fixture, UTF-16 unit 4 | Between the surrogate units of U+1F469; not a scalar boundary. |
| Same fixture, UTF-8 byte 2 | Between e and U+0301; valid scalar boundary but not a grapheme boundary. |
| Same fixture, UTF-16 unit 5 | Between U+1F469 and ZWJ; valid scalar boundary but not a grapheme boundary. |
| Same fixture, byte 21, negative offset, or missing/unknown unit tag | Explicit coordinate failure; do not clamp to start/end or assume a unit. |
| A revision-7 anchor supplied directly to revision 8 | Explicit stale-anchor failure before edit/selection resolution, even if the offset remains legal. |
| Anchor referencing a deleted block, unrelated document, or non-text block | Explicit identity/target failure; do not resolve an equally numbered surviving block or a sibling. |

The table names semantic failure reasons; the stable identifiers and
diagnostics belong to
[CORE-003](https://github.com/Astraive/Solace/issues/40).
Invalid inputs must not create committed selection changes or document
revisions. For a rejected transaction, existing document, history and
selection state remain unchanged under CORE-001.

## Evidence boundary

Retain the byte sequence, pinned segmentation profile, coordinate table
and review of the mapping and contrast cases with this decision. The
future implementation needs the matching Unicode conformance tests,
round-trip conversion and malformed input fixtures, and actual native
and WASM/browser parity checks. An external segmentation library agreeing
on this example is a reference check, not Solace implementation or host
qualification. Visual RTL movement, IME composition policy and public
encoding/ABI shapes are outside this decision.
