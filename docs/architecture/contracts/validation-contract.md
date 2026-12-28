# CORE-003: Validation limits and typed failures

**Status: provisional design contract, not implementation.**
Review in [CORE-003](https://github.com/Astraive/Solace/issues/40) after the
[document semantics](document-semantics.md) and
[selection offsets](selection-offsets.md) decisions are accepted. This
defines logical limits and stable failure meanings, not Rust enum layout,
serialized protocol, renderer error copy, or service security controls.

## Versioned limit profile

Select the proposed immutable profile `core-validation-v1` for a document
session and the transactions/decoded imports applied to it. Bind its
identity to receipts and adapters; no host may silently substitute a
different profile. A requested unknown or incompatible profile is a
schema mismatch. The following limits are inclusive maxima: equal to a
maximum is allowed if every other invariant holds; maximum + 1 is not.

| Limit ID | Maximum (v1) | Exact measurement |
| --- | ---: | --- |
| `tree-depth` | 128 | Number of live block nodes on the longest root-to-block path. Virtual root is depth 0, first actual block depth 1; no actual block for an empty document. |
| `block-count` | 100000 | Live blocks reachable exactly once; exclude virtual root, history snapshots and deleted identities. |
| `block-text-bytes` | 1048576 | UTF-8 bytes of the exact scalar sequence of one live text block, including combining marks and joiners. Empty text is zero. |
| `document-text-bytes` | 67108864 | Sum of the previous measure over all live text blocks. Non-text containers contribute zero. |
| `block-property-bytes` | 65536 | Logical property accounting bytes in one live block, defined below; no dependence on a JSON/CBOR spelling. |
| `document-property-bytes` | 16777216 | Sum of that accounting over all live blocks, not historical snapshots. |
| `property-depth` | 32 | Nesting depth of property record/array containers, starting with the block's property record at depth 1; scalar values add no container level. |
| `batch-operations` | 1024 | Count of ordered operations submitted in a single transaction; do not split a rejected batch automatically. The zero-operation/no-op outcome belongs to CORE-005. |
| `batch-payload-bytes` | 8388608 | Sum of all supplied text UTF-8 bytes and supplied property-value accounting bytes (including replaced/deleted-later content) across the submitted operations. Count a supplied field each time, not only bytes retained at commit. |
| `diagnostic-bytes` | 1024 | Maximum emitted encoded error payload bytes, including stable class, reason and structured details but excluding transport framing. This bounds output, not an incoming edit quota. |

The block-count budget allows the planned 50,000-block workload bank
without implying it runs acceptably; the other dimensions independently
bound deep nesting, large strings, nested properties and single-batch
staging. These are initial engineering budgets, not measured capacity,
latency targets or per-user service quotas. Validate and tune them only
through reviewed fixtures and target evidence; when changing acceptance
behavior, define a new profile and compatibility/migration decision.
Preserve the profile in old evidence and never shrink a bound underneath
an already open document silently.

Measure text **before** any representation conversion or normalization:
CORE-002's exact scalar sequence is authoritative, not grapheme count,
UTF-16 length or visual width. Validate scalar encoding first. For
properties, count logical decoded values rather than transport syntax:

| Property term | Accounting bytes |
| --- | ---: |
| Scalar null or boolean, if the schema permits it | 1 |
| Schema-permitted numeric scalar | 1 + 8 |
| Text scalar | 1 + length of its UTF-8 bytes |
| Array | 1 + sum of member costs |
| Record | 1 + sum of each key's cost and its value's cost |
| Record key | 1 + length of its UTF-8 bytes |

The one-unit overhead is charged even for empty values and containers.
The fixed numeric cost is an accounting rule, not a choice of numeric
wire type. Charge properties as a complete record for each block
(including empty records); a schema-approved partial update in a batch
charges its supplied property values and keys in the same record
accounting. Duplicate keys, nonfinite numbers, and representations
outside the approved property grammar are not silently coerced. This
table permits accounting of future schema-approved data; it does not
make a new shape or property legal today. Mark attributes, if later
supported, need reviewed accounting and mark-count limits with their
schema; the initial attribute-free marks do not enlarge this property
grammar.

## Validate before publishing

1. Bound the decoded request as input is read. Inspect operation counts,
   property structure and payload sizes with checked arithmetic before
   allocating from a caller-supplied size. Do not build an unbounded
   recursive tree to discover it is too deep. A wire decoder must have
   its own bounded framing and identity lengths before exposure to
   untrusted inputs (see the codec decisions); logical limits are not
   substitutes for those checks.
2. After a structurally readable envelope, require its declared schema
   and validation profile, then the correct document identity and exact
   base revision. Reject stale/wrong-document input before staging
   operations. Preflight the batch operation and cumulative supplied
   payload limits before applying any edit. An unreadable input is
   rejected, not partially applied while decoding.
3. For each operation in order, validate readable field shapes,
   schema/type-specific properties, ID membership/uniqueness and
   permitted parent topology, then positions/ranges against the staged
   state and Unicode profile, then the projected resource totals. Reject
   the first failing operation according to this ordering, including a
   cycle before computing its candidate depth. A bounded reader can
   stop at a known quota breach before later input has been read; do
   not invent a later error or parse indefinitely to classify it.
4. Every complete staged operation must satisfy all limits; a later
   delete does not legalize an over-limit earlier insert. Check projected
   counts and sizes before expanding data. Use checked arithmetic or
   report a saturated lower bound once a limit is known exceeded;
   never wrap counts or truncate accepted content. Apply the same rules
   when validating a newly decoded document before it becomes editable.
5. Only publish after the entire batch passes. Reject with no new
   revision, no mutation of the base snapshot, committed selection,
   history, redo or engine-owned identity bookkeeping, and no accepted
   event or partial change set. Discard staged writes and anchor mappings.
   CORE-004/005 retain authority over undo grouping, no-op policy and
   exact change-set representation.

## Stable error meanings

Use these public class identifiers for validation failures on every
binding. The labels and stable reason codes are semantic identifiers,
not a wire schema. An implementation may expose idiomatic Rust variants
or typed TypeScript discriminators, but must preserve the class and
reason across native and WASM paths.

| Class | Stable reason examples and condition |
| --- | --- |
| `stale-revision` | `base-revision-mismatch`: transaction or anchor addresses an incompatible revision. Do not retry automatically against the latest revision. |
| `malformed-data` | `invalid-scalar-encoding`, `invalid-field-shape`, `duplicate-property-key`: data cannot be decoded into the declared structural input grammar. Reject invalid Unicode, do not repair it. |
| `schema-mismatch` | `unsupported-schema`, `unsupported-validation-profile`, `unknown-block-type`, `invalid-property`, `unknown-mark`, `incompatible-block-type`, `incompatible-block-properties`: valid structural input is incompatible with the bound semantic schema/profile. |
| `invalid-target` | `wrong-document`, `missing-block`, `deleted-block`, `duplicate-block-id`, `root-misuse`, `invalid-parent`, `cycle`, `non-text-target`, `same-block`, `invalid-survivor`, `different-parent`, `nonadjacent-blocks`: identities or target relationships violate model invariants. |
| `invalid-range` | `invalid-index`, `invalid-offset-unit`, `offset-outside-text`, `offset-not-integer`, `offset-overflow`, `not-scalar-boundary`, `not-grapheme-boundary`, `invalid-interval`, `conflicting-affinity`: positions/intervals are invalid. A well-formed coordinate with an unknown/missing unit tag receives the explicit unit failure; a field not structurally readable is malformed. |
| `quota-rejected` | `limit-exceeded`: exact applicable limit ID and numeric maximum identify the quota; optionally provide a safe observed count or a lower bound known to exceed it. |

For a checked split or join, `incompatible-block-type` identifies known
but incompatible text-block types (the requested split sibling type or
the two join operands); `incompatible-block-properties` identifies known
types whose exact typed properties cannot be joined. Neither means an
unknown schema type. Join target constraints use `same-block` for a
repeated operand, `invalid-survivor` when the survivor is neither
operand, `different-parent` when the operands do not share an immediate
parent, and `nonadjacent-blocks` when they are not in forward adjacent
sibling order. Retain the actual failing operation index and do not
infer identities, conversion or flattening from these failures.

For known input failures do not return a catch-all internal error,
ambiguous success status, or a shortened successful transaction.
Malformed/over-limit data must independently map to the applicable
typed failure; an unexpected implementation fault is not a validation
class. If a fault or transport interruption leaves commit outcome
unknown, obtain an authoritative snapshot before any retry; do not
infer validation failure, success or exactly-once delivery.

A validation result has a class, reason and profile, and a zero-based
failing operation index where meaningful (omit it for envelope-level or
whole-document validation). For a quota result include the limit ID,
maximum and optionally either an observed numeric value or an
`observedAtLeast` lower bound. Only validator-owned enumerated details
and bounded numeric values are admissible; never echo input text, property
content, IDs, paths, stack traces or private data. Keep required fields
within the diagnostic budget on each binding; omit optional details
before exceeding the maximum, never truncate the class/reason/profile
or convert a quota failure to internal error. Exact diagnostic encoding
belongs to the bridge/codec contract and must be tested at its byte limit.

## Reference boundary walkthroughs

These are independent design cases, not registered fixtures, executable
Solace tests or supported capacities. Unless specified otherwise, each
boundary case assumes the other limits and core schema invariants hold.
Every stated allowed result means allowed **by that limit**, not
authorization to publish an otherwise invalid operation. In this table
`quota-rejected / <limit ID>` abbreviates the class with reason
`limit-exceeded` and the named limit.

| Case | Inclusive boundary | Contrasting value and typed outcome |
| --- | --- | --- |
| Nested groups from virtual root | Deepest actual block at 128 | At 129, `quota-rejected / tree-depth`; a cycle is already `invalid-target / cycle`. |
| Reachable live blocks | 100000 after insert | 100001 after same insertion, `quota-rejected / block-count`; virtual root never counted. |
| Text | U+00E9 repeated 524288 times uses 1048576 UTF-8 bytes | Append one ASCII byte at the valid trailing grapheme boundary: 1048577, `quota-rejected / block-text-bytes`. |
| Total text | 64 1-MiB text blocks total 67108864 bytes | In a separate empty paragraph append one ASCII byte: 67108865, `quota-rejected / document-text-bytes`. |
| Property accounting | In a **hypothetical separately approved schema**, a sole key `label` with 65528 ASCII bytes in its string value costs 1 (record) + 6 (key) + 1 (value tag) + 65528 = 65536 | One more ASCII byte costs 65537, `quota-rejected / block-property-bytes`; CORE-001's review schema does not itself allow this key. |
| Total property cost | 255 blocks at 65536 plus two at 32768 each: 16777216, no other live blocks | Increase one smaller eligible record by one byte: 16777217 total, individual cost 32769, `quota-rejected / document-property-bytes`. |
| Property nested containers | Deepest permitted record/array at depth 32 | A permitted container at depth 33, `quota-rejected / property-depth`. |
| Operations | Submit 1024 small independent valid operations | Submit 1025, `quota-rejected / batch-operations` before staging. |
| Supplied payload | 8 valid 1048576-byte replacements supply 8388608 bytes; count all replacements even if later overwritten | Add an otherwise valid one-byte replacement: 8388609, `quota-rejected / batch-payload-bytes`. |
| Diagnostic output | A chosen encoded compact diagnostic may occupy up to 1024 bytes including required fields | If including optional detail would occupy 1025 or more bytes, omit detail, preserving required fields and typed rejection. Never include an oversized raw input excerpt. |

Empty property records cost one accounting byte, so account for every
live block explicitly.

### Exact rejection and rollback

Reuse CORE-001's valid revision-10 snapshot (`doc-a`, `P3` reads
`solar wind`) except where the case explicitly describes another
starting snapshot. Each case is independent. These error examples are
notation; no serialized format is chosen.

```text
base: revision 10
op[0]: replace P3[0,5) with "lunar"  (valid staged edit)
op[1]: insert a paragraph with a fresh ID into G1 at valid index 1,
       supplying 1048577 ASCII text bytes
failure:
  profile: core-validation-v1
  class: quota-rejected
  reason: limit-exceeded
  operationIndex: 1
  limit: block-text-bytes
  maximum: 1048576
  observedAtLeast: 1048577
published: no transition; revision 10; P3 remains "solar wind"
```

More independent contrasting inputs at that same base:

| Input | Typed result |
| --- | --- |
| A readable transaction carrying base revision 9 | `stale-revision / base-revision-mismatch`, envelope failure, no operation index. |
| A structurally malformed supplied string (invalid UTF-8 or unpaired UTF-16 surrogate) on operation 1 after a valid earlier operation in the decoded notation | `malformed-data / invalid-scalar-encoding`; index 1 if localized, no accepted earlier change. |
| A structural insert with an unknown block type, with otherwise valid field shapes | `schema-mismatch / unknown-block-type`. |
| Insert a duplicate live block ID or move a group into its own descendant | `invalid-target / duplicate-block-id` or `invalid-target / cycle`, respectively. |
| From CORE-002's independent mixed Unicode fixture, byte 5 or UTF-16 unit 4 in the first emoji's representation | `invalid-range / not-scalar-boundary`, neither clamped nor rebased. |
| From the same fixture, byte 2 between `e` and the combining acute | `invalid-range / not-grapheme-boundary`. |
| A huge otherwise valid decoded block count that cannot be represented as an engine counter | `quota-rejected / limit-exceeded` for the reached bound; detect the breach while counting, without converting to a wrapping count. |

For every rejected case, verify document identity and canonical state,
revision, committed selection, history/redo and accepted-change stream
against the exact pre-call snapshot. For the first example this includes
the original marks and every block, not just the text displayed in P3.

## Host retry boundary

Treat any typed validation failure as a rejected transaction. On stale
revision, first obtain a fresh snapshot and resolve intent explicitly
against it; never reuse an old position without the CORE-002 mapping.
For malformed, schema, target, range and quota failures, fix the actual
input or negotiate a reviewed compatible schema/profile; show the
bounded rejection rather than silently splitting, dropping or retrying
the edit. A revised, valid transaction is a new explicit application
against the current base. Do not claim a rejected edit was persisted or
acknowledged, and do not infer a safe retry from lost transport output.
Service authentication, storage acknowledgment, renderer presentation
and conflict/transport policies are separate contracts.

Retain these limit and failure cases for independent review. Later
implementation needs native and browser WASM parity, checked arithmetic,
boundary fixtures (including max−1/max/max+1), rejected staged-operation
rollback and adapter diagnostic-size tests. This decision runs no
product code and certifies no platform or release.
