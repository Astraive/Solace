# CORE-046: candidate operation trace and inverse boundary

**Status:** Qualified scoped native research candidate. The exact independent
synthetic reference replay and inverse tests passed; see the measured evidence
below. Not a wire protocol, persistence decision, general replay API,
production package or authentication mechanism.

The existing [transaction owner](../../../crates/solace-core/src/transactions.rs)
validates an exact current opaque local lineage, document ID, revision, schema
and validation profile, stages the complete ordinary batch and publishes one
new revision and handoff only when changed. The [guarded session](../../../crates/solace-core/src/guarded_session.rs)
preserves the same protection authority. [Local undo](../../../crates/solace-core/src/undo.rs)
keeps exact reversible rows, bounded and owned by its own local history stack.
Public transition ordinary effects are explicitly not independently executable
commands; history replay metadata carries direction, counts and affected IDs,
not private replay payload. [Transaction metadata](../../../crates/solace-core/src/transaction_metadata.rs)
is an immediate descriptive receipt with separately approved local history
intent, not replayable permission or stored history.

## Decision and limits

Choose a finite synthetic candidate only in the named native test harness.
A planned descriptor is not an accepted trace until an actual guarded Changed
result is observed with exact ordered native effects. For an independent
synthetic replay, the caller explicitly chooses an independently admitted actual
owner. Trace text never mints a context, reconstructs lineage, authorizes a
human/agent or establishes cryptographic identity. The caller supplies a
separate admitted exact semantic source witness: compare actual document,
schema/profile/revision, ordered roots/preorder, typed IDs, kind/properties,
parent/children, exact text and mark runs. The witness is not embedded in the
trace or a portable document export. The current native owner supplies its own
actual context for the existing checked ordinary operation route.

| Descriptor | Candidate scope | Refusal or local/internal only |
| --- | --- | --- |
| Whole text replacement | Existing known unmarked text leaf, explicit old/new UTF-8 bytes, exact old value and entire range; stable ID unchanged | Marked text, partial range, missing/unknown target, conflicting old value or unchanged pair rejected |
| Heading level property | Existing known heading, exact old/new typed levels 1–6, no other property or kind conversion | Unknown property/kind, missing target, incomplete old level or unchanged pair rejected |
| Insert, Delete, Move, Split, Join | Not representable | Retirement/restoration, subtree/slot and real structural inverse preconditions require further review; no delete/reinsert substitution |
| Mark edits and generalized properties | Not representable | No guessed inverse for overlapping or normalized marks or unknown schema |
| Undo/redo, origin/hint, private replay rows, opaque extensions | Not representable | Native private LIFO group, guarded association and host approval remain actual local authority; no stored history, permission, network or arbitrary history replay |

Maximum 8192 frame bytes, 1–4 ordered forward steps with distinct target IDs,
1–32 ASCII alphanumeric/underscore/hyphen characters; one explicit inverse
step per forward step, reverse order with exactly swapped old/new values.
Each text literal is lowercase hex of at most 256 UTF-8 bytes, including empty
values only for changing pairs. Exact LF and canonical literal headers, counts
and decimal revisions; known review schema and validation profile only. Both
forward successor and subsequent inverse revision must fit. An independently
re-exported ordinary inverse frame must also meet its own complete-inverse
constraints. No normalization or default repair. Reject malformed or oversized
fields, wrong schema/profile, unsupported steps, duplicate/no-change targets,
missing/reordered/conflicting inverse, wrong base or exact witness mismatch
before dispatch and without partial effects.

Witness bounds: 16 actual blocks, 4096 aggregate text bytes, 256 text bytes
and 32 mark runs per leaf. Ordered roots/children and parents are checked.
No arbitrary model import, full document serializer, or unbounded comparison.
A held old view can remain readable, but no frame or old state grants a later
owner authority. Separately admitted literal values and witness are
preconditions, not authentication, a self-contained document proof or a
general hostile-data/synchronization solution.

## Independent synthetic procedure

The original independent expected-only bank
[operation-replay.json](../../../tests/fixtures/editor/operation-replay.json)
contains literal source/final models, exact two canonical frames, forward and
inverse descriptors and finite negatives, not execution records. G contains P
and H while Q is the unmodified protected marked sibling. The forward command
changes P's unmarked Unicode text and H's level, retaining IDs; the explicit
paired inverse ordinary frame is applied to a separately admitted exact
successor. Original true local undo/redo, protected native deletion refusal,
and actual local Move/undo are distinct contrasts; they do not establish a
general portable inverse. Real source/actual effects, no simulated text/undo.

Run the [native fixture](../../../crates/solace-core/tests/operation_replay.rs)
against the [test-only candidate](../../../crates/solace-core/tests/support/operation_replay_candidate.rs)
with the pinned offline local Rust/Cargo tool and existing lock:

```sh
cargo test --locked --offline -p solace-core --test operation_replay -- --test-threads=1 --nocapture
```

## Retention and privacy

Trace material is distinct from document exports: even a finite descriptor
contains old/new strings that could be sensitive for real content. Retain only
authorized original synthetic fixture and safe selected test evidence, never
arbitrary user document text, private history rows, owner tokens, internal
locators, credentials or binaries. No automatic logging, telemetry, storage,
network transport, collaboration, OT/CRDT rebase, or external operation
receipt. No SDK/bridge/profile adoption or package registration. Future public
integration requires separate exact data/authority, compatibility, retention
and privacy review.


## Actual qualification and scope

The [safe native qualification](../../../crates/solace-core/tests/evidence/operation-replay-v1/qualification.json)
records exact source/tree identities, pinned tool and locked archive identities,
actual raw log digests/exits, retained safe actual marker text, historical
qualification attribution and the original independent expected-only bank
identity. The unchanged [independent bank](../../../tests/fixtures/editor/operation-replay.json)
is 42,718 bytes, SHA-256
`9a5b2e3837058a8f0d269ac6e6e357cb322559fba6a8bf7b8cacc0c302c1376c`.
It is prospective, not execution data.

| Measured source | Actual scope | Result |
| --- | --- | --- |
| historical `9c8902d` / `de274ff` | Genuine missing-support RED and named native fixture | Exit 101 then 5/5; independently witnessed before scratch reset; original raw lost, digest only |
| reconstructed current `2778d565cf80a8fba835f828a996187fe349b810` | Named native, adjacent guard/history/transaction/revision-map, fmt | 5/5, 57/57 across nine distinct adjacent groups, fmt exit 0; genuine strict Clippy exit 101 on constant two-byte chunk lint |
| corrected current `5857c4a1cdc5d61af2555d474f1d2d1f5c77251f` | Sole named native, fmt and strict Clippy after bounded one-line equivalent constant-chunk correction | 5/5, fmt and Clippy exit 0; prior adjacent result remains distinct and was not rerun |

The prior four source paths and two historical Git trees were recovered
byte-for-byte from retained source input and the unchanged independent bank,
not the lost original commit objects or logs. The actual current restack and
corrected measurement have new identities. Both fresh named marker streams
are byte-identical, 67 lines / 5,209 bytes, SHA-256
`52f34ede5eae34b1baf67a50b9ee0041216e3bac2638a4eb0d25aa5d47d415ee`;
they also match the separately retained historical independently witnessed
digest, without recovery or reattribution of old raw logs. Actual source,
locks and contained 20 registry archive checks remained unchanged before
and after each named run. The incoming accepted changes were disjoint from
all four original owned paths and the 23 independent accepted source pins.

The original actual forward command and a separate independently initiated
forward each produce r1: P becomes `Aé🙂Z!` and H level 5, with unchanged
IDs, exact parent/child ordering and protected marked Q. The separately
admitted genuine r1 owner replays the explicit reverse ordered pair (H then
P) and produces r2 with the original semantic model, not an old revision or
lineage. Both canonical frames are 233 bytes and checked against independent
literal bytes. The original owner's real distinct local undo and redo
produce r2/r3 with the actual specialized two-record one-transaction replay
metadata, not serialized private history.

All 35 finite parser and 13 semantic refusals were exercised with exact
unchanged retained model/context, history/handoff and retirement
assertions. The wrong-base and divergent-witness cases, unsupported
operation, incomplete inverse and valid-first/late mismatch are explicit.
The genuine protected native Delete refusal and separate actual local Move
and undo are distinct controls. The near-maximum revision input is parse
only; no large-revision native runtime was claimed. Independent QA reviewed
source and actual observations, including the exact refusal IDs/reasons and
native effects; no fake native invocation counters. The decision qualifies
only this bounded research candidate, not arbitrary replay/inversion,
schema adoption, wire/persistence, production integration or network
authority.
