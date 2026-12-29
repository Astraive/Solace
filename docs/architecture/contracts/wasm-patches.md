# WASM-006: Bounded compact patches and caller-held continuity

This explicit narrow browser profile selects `wasm006-compact-patches-v1`,
ABI 4, wire `wasm006-bounded-compact-patch-v1` revision 1. It extends
[WASM-005](wasm-dispatch.md) within the same known-only review schema. It
does not advertise the complete [WASM bridge](wasm-boundary.md),
portable preview/export, explicit snapshot recovery, opaque editing,
history replay, rendering, synchronization, or deployment. Previous
ABI 1–3 remain separately selectable and unchanged in their declared
families. See [WASM-006 #132](https://github.com/Astraive/Solace/issues/132).

## Actual owner and output boundary

One verified ABI4 registry owns the existing projected sessions and
opaque actual handle/lineage identities. The request is still the exact
reviewed SDP1 wire, with native typed errors, whole-batch validation,
one authoritative apply and the same precommit recoverable projection
budget. The actual `DispatchReceipt` owns one
`SelectionTransactionOutcome`, actual scoped stamp and pre-reserved
control space. A compact writer consumes the actual ordered immutable
`ChangeSetView` and actual `SelectionProjection`; it never reapplies
commands, scans the unchanged document, serializes a hidden snapshot,
or infers mark inheritance, text boundaries or revisions on the host.

Measure all fields with checked arithmetic before allocating an ordinary
response, then write the exact same fields from the same borrowed outcome.
The maximum includes header, context, affected IDs, records and selection:
16,777,216 bytes. The second-pass byte extent must equal the measured
extent; a discrepancy is an invariant fault, not a measured limit.
Normal output has no preallocated caller-controlled capacity. The
ordinary native compact response is distinct from engine staging cost,
explicit full capture, artifact/module size and browser input-to-paint;
none of those are inferred from its byte count.

The actual Changed outcome remains committed if an ordinary response
cannot fit or cannot be delivered. It becomes a bounded accepted
`snapshot-required` notice, not a rejection, NoChange or fake empty
delta. It retains the actual base and successor. Known actual NoChange
keeps the same revision and selection, with no ordered records or touched
IDs; a controlled NoChange response fault cannot invent a successor.
An unexpected trap/failed handoff after possible commit is
`outcome-uncertain`, never a definite rejection or automatic retry.

## SCP1 ordinary response

All integers fixed little endian. I(s) is u16 nonempty UTF-8 byte extent
(maximum 256) and exact bytes. T(s) is u32 byte extent and exact UTF-8.
Semantic strings preserve valid leading U+FEFF and other scalars; no
host normalization or segmentation. Complete frame:

- ASCII SCP1, u16 version 1, u16 zero flags, u32 exact total bytes.
- u8 result tag 0 NoChange or 1 Changed.
- u64 actual owner-scoped stamp, I(document ID), I(schema ID), u32 schema
  version, I(validation profile), I(segmentation profile), u64 actual
  base revision, u64 actual successor/current. Changed exact base+1;
  NoChange equal. Host context stamp/revisions are exact decimal strings.
- u8 root-list-changed and u32 affected-ID count, ordered unique I IDs.
  Actual native first occurrence and root signal, not a computed diff.
- Actual selection projection (below).
- u32 record count and each u8 tag, u32 exact body extent, and body.
  No extra bytes or partial successful frame. NoChange root false,
  affected count0 and record count0.

Parent P is u8 virtual root 0 or 1 and I(block ID). Known fresh block
payload B is u8 type 0 Group/1 Paragraph/2 Heading; u8 heading level
0 except heading1–6; T(text); u32 run count and each u32 start/end bytes
and u8 known marks (1 bold, 2 emphasis, 3 both). Groups have empty text
and runs, fresh children are not prelinked. Sparse mark runs are already
canonical. An actual mark adjustment A is u32 region start/end, u32
covering run count, then u32 start/end and u8 known set 0–3; explicit
empty sets are maintained. L(A) is u32 count and ordered adjustments,
each in the exact actual post-operation coordinate space.

| Tag | Exact ordered body |
| --- | --- |
| 1 Insert | I(new ID), P, u32 index, B. |
| 2 Move | I(ID), old P, u32 old index, new P, u32 destination index after detach. |
| 3 Delete | I(root ID), P, u32 index, u32 removed count, removed-preorder I IDs including the root. No removed text or sibling list. |
| 4 TextSplice | I(ID), u32 start/end, T(inserted), L(A). |
| 5 MarkRuns | I(ID), A. |
| 6 Properties | I(ID), u32 actual changed entry count, each I(key) and actual property value. |
| 7 Split | I(first), I(second), P, u32 second index, u32 split byte, u32 trim end byte, L(first A), second B. |
| 8 Join | I(left), I(right), I(survivor), P, u32 survivor index, u32 old-left byte extent, I(removed), u32 removed index, u32 actual splice start/end, T(inserted), L(A). |

Properties use finite existing SDP1 value tags: null0, false1, true2,
safe i64 integer3, T(text)4, array5 and u32 count/items, record6 and
u32 count/I-key/value pairs. Depth at most32, no duplicate keys; the
known actual review schema currently has only heading level properties
in this response. The host receives actual changed values, not an
invented removal/null equivalence. Compound split/join retain exact
native participant roles; survivor-left appends at actual old-left
extent and removed index is survivor+1, survivor-right prepends at0
and removed index is survivor index after detach.

Selection tag0 Unrequested; 1 mapped caret E; 2 mapped range E(anchor),
E(focus), u8 native direction Forward0/Backward1/Collapsed2; 3 Unresolved
with u8 affected count and each u8 original role and u8 reason, one
u8 surviving-present flag and if present actual role+E. E contains
I(block ID), u32 native UTF-8 byte, UTF-16 code unit, EGC ordinal;
u8 affinity Before0/After1; u8 adjusted bool; u32 last mechanical byte.
Role Caret0/Anchor1/Focus2. Reason DeletedBlock0/DeletedAncestor1/
SpecializedMappingUnavailable2/HistoryRestoreUnavailable3 (last known
native diagnostic not a qualified ordinary browser history feature).
An unresolved caret has no surviving role; unresolved range preserves
the other valid role or ordered both affected roles. It never
synthesizes a replacement caret. Source/returned selection is actual
CORE-021 evidence in its exact destination context.

## SCR1 accepted recovery and diagnostics

SCR1 is the separate bounded ABI4 accepted recovery notice. It uses
the same pre-reserved native SDA1 changed context/actual revision body:
ASCII SCR1, u8 version1, u8 accepted-changed tag1, u16 observed extent,
u64 stamp, I(doc), I(schema), u32 version, I(validation), I(segmentation),
u64 actual base and successor, u8 cause. Finite causes: 1 delta-limit,
2 compact-mapping-unavailable, 3 compact-output-unavailable, 4 compact-
projection-inconsistent. At most 4096 bytes, no new large allocation,
no partial delta. The existing ABI3 SDA1 wire is unchanged. A SCR1 is
not an engine error or evidence that the explicit recovery family
currently exists. The native typed validation failure, stale/wrong
scope, disposed/invalid handle, invalid input and uncertain-handoff
paths retain their distinct actual diagnostics. No applied successor
or receipt is produced for a rejection.

## Intentional host API and ownership

Use the independently approved exact artifact record and request all
nine actual families in order. The distinct initializer is
`initializePatches`. Direct generated native keys, memory views and
exports remain private. The projected owner still requires a valid
opaque live handle plus separate same-binding lineage token and exact
SDP1 context. Returned compact results are actual issued objects, not
reconstructible by copying their fields. Their exact raw owned host
bytes and immutable context metadata are privately retained by identity.
`readPatchBytes(result)` returns a fresh owned copy; editing it never
changes the privately retained result. Old issued results remain
readable as historical data after subsequent dispatch and close.
`readPatch(result)` decodes the actual private response. The optional
standalone `decodeCompactPatch(bytes)` is bounded structural display
only: it cannot mint a native handle, actual lineage capability,
issued receipt or eligible held context.

`checkPatchContinuity(held,result)` is a pure comparison against the
stated held projection, not a host replay or synchronization proof.
Only the initial known context or an explicitly carried context is
eligible as held. Results and later bare current observations contain
actual metadata but are not themselves adopted. A matching legitimate
ordinary result with exact scope/base/successor is **contiguous-to-stage**.
The caller stages the complete actual ordered records privately, verifies
the matching projection, and atomically installs it. Only then may the
caller explicitly acknowledge that work with
`carryPatchContext(held,result)`, obtaining the next eligible context.
The helper does not verify or install the caller model. For NoChange,
successful carry returns the exact same held context. Wrong scope/base
returns a gap, no applied cursor. SCR1 establishes a per-lineage recovery
fence; later bare observations, NoChange or ordinary results cannot
restore eligible carry in this narrow profile. Separate actual lineages
are independent. Only future real explicit capture/adoption (not present
here) can establish recovery. Historical owned bytes are not a current
state claim. The test observer may submit a further legitimate command
with actual current native context to demonstrate misses/recovery; never
treat a stale consumer-held context as valid current edit authority.

Actual evidence retains exact source, artifact pair, runtime and original
synthetic fixture identities. Browser test-only full model reads and
independent staged reference replay are not dispatch transfer behavior.
No whole-document typing output, DOM/React, performance or general
browser/device capacity support is asserted. A large exact-cap resource
test is scoped to its actual admitted recipe, not all large documents.
