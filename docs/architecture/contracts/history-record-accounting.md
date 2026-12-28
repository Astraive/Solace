# CORE-023: native local history record accounting v1

Scope: the native in-process `solace-core` history records for
[CORE-023](https://github.com/Astraive/Solace/issues/103). This is a
logical retention representation, not a portable encoding, physical/RSS
measurement, durable history, collaboration protocol or WASM/UI claim.
[CORE-004](history-contract.md) remains the authority for group and
selection policy.

## Represented data and charge

The session owns exactly one local lineage, document, bound schema and
validation profile. A retained group cannot be exported or moved to
another session. That shared authority is implicit in the session; no
history group retains a schema/snapshot Arc, pointer address, document
copy, host cursor, clock value or remote ordering. The existing
independently bounded CORE-020 accepted-transition handoff remains
metadata, not hidden inverse/forward storage.

All numbers below are logical bytes. Checked arithmetic fails closed.
Fixed-byte terms are representation accounting, not Rust `size_of`:

| Retained field | Charge |
| --- | ---: |
| Text or stable ID | 4 + exact UTF-8 bytes |
| Ordered list | 4 + complete members |
| Option / discriminator / boolean / mark tag | 1 each |
| Block image | stable ID, block + property discriminators, heading level (1 if present), ordered immediate children, optional rich-text tag |
| Rich-text image when present | exact text, 4 run count, each run: start/end (8 each), 1 mark-set count/tag and 1 per actual mark |
| Affected row image pair | row ID, optional exact before block, optional exact after block |
| Roots patch when touched | complete exact root list before + after |
| One directional operation record | 4 row count, 1 root-pair option, all affected row pairs and optional root-list pair |
| Reversible record | **twice** the full directional record: each direction requires both expected and replacement material even though one physical pair is retained |
| Original transaction record | 16 (original base/successor), 4 record count, 8 cached logical charge, all reversible operation records |
| Selection endpoint | stable ID, three boundary coordinates (4 each), affinity (1), adjusted flag (1), last mechanical byte (4) |
| Selection value | 1 kind tag; caret endpoint, or two range endpoints + 1 direction, or 4 unresolved-role count + each role/reason (2) + 1 optional survivor tag + survivor role/endpoint if present |
| Whole group | 1 version, 4 transaction count, 8 cached logical charge, 1 stack slot, 1 run-token option (+8 if present), first before selection, last after selection, all original transaction records |

The actual source may retain read-only selection diagnostic metadata;
charge all of it even though undo restores the semantic endpoint roles,
affinities and coordinates, not the prior mechanical adjustment history.
No stored field becomes free by sharing an Arc. A fixed session counter,
open/closed typing flag, last barrier and eviction marker are bounded
session metadata, not replay content or an external store. The old
metadata queue has its own separate measured limit.

Capture begins at the real stage immediately before each prospective
operation. Exact bounded row/parent/root images are admitted to the
candidate only when the operation yields an actual accepted stage fact;
that fact must match all captured affected identities/parents. Budget
charge is checked before each payload clone. A no-op does not retain an
image pair. Inconsistent capture is an internal fault, never an invented
quota result. An over-budget tentative capture stops collecting and
retains no partial inverse. Only actual Changed publishes its explicit
history barrier, leaving ordinary semantic edit acceptance unchanged.

## Retention and replay

At most 100 groups and 8,388,608 logical bytes total across both stacks.
On a successful new local Changed edit, discard redo, optionally extend
one eligible typing group, otherwise start one whole group. If an
extension alone would be over budget, start a fresh group. Evict oldest
complete undo groups until both limits hold. A single over-budget group
clears both stacks after its actual accepted document commit. Other
barrier cause: actual accepted external changes. Rejection, cancellation
and NoChange do not apply a proposed barrier, evict, discard redo or
publish tentative selection. Ending a host typing run is an explicit
current-context boundary; it does not edit the document, change
selection, move stacks or advance revision. Host monotonic time and
composition are not implemented in this Rust history module.

Undo checks today's actual context and applies the retained group's
reverse transaction/operation records in reverse order to one private
candidate. Each record checks complete expected rows/root lists before
using exact recorded replacement images. Historical restoration of an
original ID is restricted to those captured row records and exact
current retirement membership. Transient or removed original IDs
remain unavailable to ordinary new inserts. Sole-local LIFO authority,
strict expected images and actual originally validated stage records
reconstruct their valid intermediate semantic states without replaying
the original untrusted public commands. Re-admit the entire final
candidate under the actual retained bound schema and one new revision;
an inconsistent identical or unadmittable replay refuses without moving
the group. The original immutable group transfers stacks, unchanged
logical charge and count. Exhausted history reports an explicit empty
classification and never rewinds revision.

The replay result restores the captured selection against the actual
restored successor. A historical stamp is not treated as a current
caller anchor; the distinct private history authority validates exact
stable IDs, original roles/affinities and current grapheme boundaries.
Absent/unresolved stays explicit; no nearest-caret inference.
HistoryReplay accepted metadata identifies direction and actual counts,
touched stable IDs and root flag, not counterfeit ordinary operation
indices. It retains no replay group or images. Specialized compact
renderer mapping requires separate explicit recovery/qualification.

## Native acceptance evidence

The actual synthetic native tests are in
`crates/solace-core/tests/undo.rs`. In addition to restoring the complete
mixed model/selection and exact identity membership, the authored
retention counterexamples sample **8,388,607**, **8,388,608** and
**8,388,609** complete logical bytes using four actual large leaf
payloads and both directional record charges; count pressure separately
samples 101 small groups. Tests must distinguish available operations
and group charge from visible content. A host timing cutoff, IME
behavior, browser/native target parity, compact history delta, and
public redo dispatch are separate qualification or later slices.
