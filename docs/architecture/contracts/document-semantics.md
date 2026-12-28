# CORE-001: Portable document and transaction semantics

**Status: design specification, not implementation.** Review this contract
in [CORE-001](https://github.com/Astraive/Solace/issues/5) after its
[workspace boundaries prerequisite](../decisions/workspace-boundaries.md)
is accepted. This defines model meaning, not Rust struct layout, a wire
format, or shipped public functions. Example names are notation.

## Document and block invariants

| Invariant | Contract |
| --- | --- |
| Document and revision | An open document has an opaque identity and an ordered revision scoped to that document lineage. A revision identifies one immutable committed view. Numeric values below are illustrative; the externally encoded representation is not chosen here. |
| Stable block identity | Each logical block has one opaque ID scoped to the document. IDs are independent of position, rendered element, and contents. Moves and content edits preserve IDs, including descendants. An ordinary insert must allocate a fresh ID, never reuse one for a different logical block. Intentional restore of the same block is a separate history decision. |
| Root and membership | A virtual root owns the ordered top-level list; it is not editable, movable, or addressable as a block. Every live block is reachable from the root by exactly one path and has exactly one parent. No empty parent reference, orphan, duplicate entry, or cycle is legal. An empty document is an empty root list. |
| Order | Sibling order is part of semantic state. ID lookup is independent of sibling order. An index addresses a position in a particular parent's current staged child list, never a global row, coordinate, or old snapshot. |
| Block schema | The session is bound to a known schema. Every type has a known property shape, text or container payload, and legal child relationships. A type or property not recognized by that schema is not insertable into live editable state. An import may preserve unsupported data only via a separately approved compatibility representation; the core must not silently reinterpret it as a known block. |
| Text and marks | Text is logical content, not HTML or layout. Inline marks apply to validated, nonempty half-open ranges within one text block. A position may have multiple distinct marks. Duplicate applications of the same mark to the same position are semantically idempotent. Compare formatting as ordered runs with equal adjacent mark sets coalesced, independent of wrapper nesting or insertion order. |
| Limits and ownership | Structural, schema, range, and resource invariants are checked by Rust before publication. Numeric limits, encoded offsets, and the public error identifiers are separate decisions. No renderer, codec, storage engine, or sync service may publish live state that bypasses core validation. |

The initial review schema below supplies concrete known types and marks for
the trace. Other stock block types and extensions need their own reviewed
schema; none is implicitly accepted.

| Type | Properties | Text | Permitted children |
| --- | --- | --- | --- |
| `group` | None for the review schema | No | `group`, `paragraph`, `heading` |
| `paragraph` | None for the review schema | Plain text with optional inline marks | None |
| `heading` | Required integer `level` from 1 through 6 in the review schema | Plain text with optional inline marks | None |

The virtual root can contain any of these three types. The review schema
recognizes `bold` and `emphasis` marks without attributes. They express
semantics, not tag names, visual styling, or a permission to execute code.
Positions in the trace are ASCII boundaries so the example does not choose
an encoding or grapheme boundary policy.

## Atomic edit transactions

1. A caller submits an ordered batch against exactly one document identity
   and its current base revision. Each operation names the IDs, required
   type-specific data, and concrete positions or text ranges it needs.
   Undo grouping, delivery subscriptions, and request retry/idempotency
   are not transaction inputs defined by this contract.
2. Reject a wrong document or stale base without staging any operations.
   Never silently retarget, clamp, or rebase a batch. Validate each
   operation against the state staged by previous operations in the same
   batch. References to a block inserted earlier in that batch are valid
   only after that insertion has passed validation.
3. An insert places a fresh ID into the named parent's child list at a
   position from zero through its length. A move detaches an existing
   subtree and places it under an allowed destination: first rule out the
   moved block itself or any descendant as destination, then interpret a
   same-parent destination index against the list **after removal**. A move
   may not lose descendants, reorder unaffected siblings, or publish a
   detached block.
4. On a successful state-changing batch, publish one transition from the
   base revision to its successor. Return that revision plus semantic
   changes sufficient to identify affected content/structure by ID.
   Never emit an intermediate state per operation. Do not mutate an
   earlier snapshot. No-op handling and the exact change-set payload
   belong to the change-set decision.
5. On any failure, discard staged changes and report an explicit reason
   and failing operation position where applicable. The base-conforming
   state preceding the call, its revision, history/redo state and outward
   change stream are unchanged; no new revision or accepted event is
   emitted. Diagnostic wire shapes and failure-code identifiers are
   separate decisions.

| Layer | Responsibility |
| --- | --- |
| Rust core | Defines identities, child order, validation, text/mark semantics, atomic application and stable revision outcomes, independent of platform and storage. |
| Codec | Maps portable representations to/from semantic values and reports compatibility or conversion outcomes. An imported result becomes editable only after validation by the bound core schema. |
| SDK and host renderer | Translate intent and platform selection; invoke operations and reconcile accepted changes or take a fresh snapshot. Rendering state, focus, text layout and visual coordinates are not model state. |
| Persistence and service host | Decide durability, recovery, authorization, and any recording or synchronization of a committed transition. Successful core application is not a durable acknowledgement or permission decision. |

## Deterministic review trace

Fixture `doc-a` starts at revision 7. `root` is the virtual parent;
uppercase IDs are opaque labels scoped to this example. Unlisted
properties, marks, and child lists are absent or empty. Text is shown
verbatim; positions are zero-based.

```text
root: [G1, G2, H1]
G1 (group): [P1]
G2 (group): [P2]
H1 (heading, level 2): "Notes"
P1 (paragraph): "alpha"
P2 (paragraph): "keep"
```

| Base | Ordered operations | Expected published result |
| --- | --- | --- |
| 7 | Insert group `G3` into `G1` at index 1. Then insert paragraph `P3`, text `solar ink`, into `G3` at index 0. | Revision **8** only. `G1`: `[P1, G3]`; `G3`: `[P3]`; `G2` remains `[P2]`. Root order and all preexisting IDs are unchanged. |
| 8 | Move `G3` from `G1` into `G2` at index 0. | Revision **9** only. `G1`: `[P1]`; `G2`: `[G3, P2]`; `G3`: `[P3]`. Both `G3` and `P3` keep their IDs, and `P3` still reads `solar ink`. |
| 9 | In `P3`, replace `[6, 9)` with `wind`. On the staged result, apply `bold` to `[6, 10)` and `emphasis` to `[0, 10)`. | Revision **10** only. `P3`: `solar wind`; `[0, 6)` is emphasis only, `[6, 10)` is bold and emphasis. No ID, property, parent, child order, or other text changes. |

### Contrast at revision 10

Replay each input independently from that same exact state. Preserve the
entire previous snapshot and engine observations, not just the visibly
unchanged block.

| Input | Required rejection and state |
| --- | --- |
| Base 10: replace `P3[0, 5)` with `lunar`; then insert another paragraph with existing ID `P2` into `G1` at index 1. | Reject the second operation for duplicate identity, despite its valid position and type. Roll back the first operation: `P3` still reads `solar wind` with unchanged marks. Revision stays **10**. |
| Base 10: move `G2` into `G3` at index 1. | Reject because `G3` is already a descendant of `G2`. This group-to-group edge would otherwise be type-valid. Root remains `[G1, G2, H1]`; `G2` remains `[G3, P2]` and `G3` remains `[P3]`. Revision stays **10**. |
| Base 9: submit a new edit to `P3` after the transition to revision 10. | Reject as stale before staging. Do not retarget to the current text and do not emit revision **11**. |

None of these rejections alters history, redo, or the stream of accepted
changes. The successful trace and contrasts are design expectations
for independent review, not executed Solace runtime fixtures.

## Explicit follow-up decisions

- [CORE-002](https://github.com/Astraive/Solace/issues/39): Unicode offset
  encodings, logical boundaries and selection anchor mapping.
- [CORE-003](https://github.com/Astraive/Solace/issues/40): versioned input
  limits and stable typed failures.
- [CORE-004](https://github.com/Astraive/Solace/issues/43): history
  grouping, retention, restoration and redo rules.
- [CORE-005](https://github.com/Astraive/Solace/issues/44): precise change
  sets, no-op behavior and revision-gap recovery.
- [CODEC-001](https://github.com/Astraive/Solace/issues/41): portable
  envelope and format versions, including encoding of identities.

No datastore, collaboration algorithm, wire encoding, Unicode unit,
or public API signature is selected by this document.
