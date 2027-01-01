# CORE-046: candidate operation trace and inverse boundary

**Status:** Optional native research candidate pending the actual named fixture
qualification. Not a wire protocol, persistence decision, general replay API,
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
