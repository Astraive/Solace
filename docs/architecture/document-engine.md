# Document engine

**Status: proposed contract.** Data representations, type names, and algorithms are examples until an implementation and compatibility decision exist.

See the [portable document and transaction contract](contracts/document-semantics.md)
for the invariant table, reference edit trace, and atomic rejection examples.

## Model

Represent a document as a versioned tree of blocks. A block has stable identity, an ordered position within a parent, a type, and validated properties. Text content holds inline marks independently of its visual layout. Keep structural and content indexes separate so an edit can touch the affected blocks rather than traverse or clone the entire tree.

Use a documented export representation independent of Rust memory layout, which may change as performance improves. Round-trip fixtures should cover nested and reordered blocks, inline marks, non-ASCII text, custom block data, and unsupported versions. Preserve opaque extensions when the contract permits; report incompatible content rather than silently dropping it. The [native canonical round-trip evidence](contracts/codec-round-trip.md) records the scoped CODEC-009 proof separately from browser parity.

## Edits and history

The [local history contract](contracts/history-contract.md) defines history grouping, retention, redo and selection restoration separately from atomic transactions.

1. The host resolves user intent into an explicit command or bounded operation batch against a document revision.
2. The engine validates target IDs, positions, sizes, schema and transaction invariants. Reject stale revisions or define an explicit rebase step; never silently apply to a different target.
3. Apply a successful edit atomically. Rejection leaves the document, revision, and history unchanged.
4. Return a revision and compact change set keyed by block, including structural changes and mapped selection anchors as needed. A renderer can request a fresh snapshot when it misses a revision.
5. Record history with bounded retention and intentional grouping. Verify redo, composition commits, selections after edits and interleaved remote changes before the corresponding features are supported.

Reject duplicate identities, unreachable nodes, invalid parentage, and cyclic structural edits. Define limits on depth, block counts, text length, and operation batches for public and untrusted inputs. Limits and error codes must be part of the relevant contract, with tests proving correct rejection.

## The fast path

The Rust engine should own long-lived document state. Browser and native bridges hold document handles and transfer compact commands and results, not a full JSON tree per keystroke. Bulk parse/export and snapshot generation have distinct APIs and performance measurements. Where justified, evaluate a segmented text buffer or rope for large blocks against simpler storage for short ones rather than requiring a particular data structure upfront. The [CORE-029 native long-text study](decisions/long-text-storage.md) retains the existing simple representation; its unmarked scoped research does not establish general adoption or change offset semantics.

The [Unicode offset and selection-anchor contract](contracts/selection-offsets.md) specifies the distinction between Rust UTF-8 storage, UTF-16 host ranges, and extended grapheme boundaries. Verify conversion, combining marks, emoji sequences, right-to-left selections, and composition before exposing public APIs. A renderer maps presentation selection to stable document anchors; DOM coordinates do not enter the core.

The [compact change-set and resnapshot contract](contracts/change-sets.md)
defines atomic result alternatives, ordered replay and recovery when a
consumer misses a revision, independent of the later wire format.

## Acceptance evidence

- Deterministic edit/undo/redo traces with exact document, history and revision expectations.
- Failed multi-operation batches with unchanged state and independently checked invariants.
- Native/WASM parity for the same fixtures, plus a documented serialization round trip.
- Bounded malformed-input and stress suites for deep and wide documents.
- Engine versus boundary versus visible input measurements using the [benchmark guide](../guides/benchmarking.md) when a reproducible harness exists. A passing engine test does not certify the UI.
