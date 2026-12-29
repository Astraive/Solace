# WASM-008: Bounded typed bridge diagnostics

[WASM-008 #134](https://github.com/Astraive/Solace/issues/134) keeps the
existing scoped browser profiles and their result shapes. It does not add
a new ABI revision, capability family, public diagnostic injection method,
logging system, or full bridge qualification. The native [validation and
bridge owners](wasm-boundary.md) retain their actual meaning; the adapter
only copies the finite, applicable fields into bounded host results.

## Ordinary structured outcomes

The existing outer `code` identifies adapter result family. For typed
engine or wire rejection, the distinct structured portable codes are the
actual `phase`, `class`, `reason`, and `profile`, not error text. The
optional `operationIndex` identifies the actual rejected operation only
when that owner supplies a valid operation position. The optional `limit`
has the versioned named `id` and exact declared `maximum` only for actual
quota rejection. Envelope/profile/revision mismatches do not acquire a
made-up operation position. The intentional wrapper validates the finite
owner vocabulary and field applicability before exposing a diagnostic.

| Ordinary observation | Result |
| --- | --- |
| Model operation rejected, e.g. not a scalar boundary | `kind: refused`, `code: dispatch-rejected`, `phase: core`, `class: invalid-range`, `reason: not-scalar-boundary`, `profile: core-validation-v1`, with actual operation index |
| Submitted held base is stale | `kind: refused`, `code: dispatch-rejected`, `phase: core`, `class: stale-revision`, `reason: base-revision-mismatch`, `profile: core-validation-v1`; no invented index |
| Malformed ordinary command | `kind: refused`, `code: dispatch-rejected`, `phase: wire`, `class: malformed-data`, `reason: invalid-field-shape`, `profile: wasm-bridge-v1` |
| Genuine named batch quota | `kind: refused`, `code: dispatch-rejected`, `phase: wire`, `class: quota-rejected`, `reason: limit-exceeded`, the owning profile and exact named limit |
| Disposed handle | `kind: refused`, `code: invalid-handle`, `class: invalid-target`, `reason: invalid-handle`, `profile: wasm-bridge-v1` |
| Incompatible scoped initializer or requested family | `kind: refused`, `code: unsupported-bootstrap-family`; no document or operation fields |
| Unsupported portable version on known open | `kind: refused`, `code: portable-rejected`, `class: schema-mismatch`, `reason: unsupported-format-version`, `profile: portable-format-v1`; no operation index |

Other actual declared codec/core/wire/projection combinations remain in
their owning profiles. ABI1 retains `disposed-bootstrap` and its narrow
local portable/read-only result shape. Existing finite loader failures
remain loader codes, not engine rejections. Loader approval and module
identity are still checked before any real session is created.

The private typed Rust encoder emits only known static native owner
fields and applicable bounded numeric fields. Its complete encoded raw
frame, including delimiters, is at most 1,024 UTF-8 bytes. The wrapper
accepts primitive native strings only in the appropriate call stage,
validates their finite tuple and named maxima, then constructs a new
bounded diagnostic object. Its encoded diagnostic JSON is also at most
1,024 bytes. No native error display, document text, source ID, arbitrary
exception object, allocator detail, nested error or browser stack is
copied into these diagnostics. The existing internal loader classifications
are retained; an unrecognized loader outcome is the finite generic
`initialization-failed` result.

## Definite rejection versus incomplete handoff

A legitimate rejected operation leaves committed state unchanged. A known
synchronous native noncommit or local unavailability of an owned command
copy before dispatch is `kind: not-committed`, `code: internal-dispatch`;
it is not a fabricated validation reason. Malformed input is a typed wire
refusal, not a report of local allocation availability. An unexpected
native value after a potentially committed dispatch is instead
`kind: outcome-uncertain`, `code: dispatch-outcome-uncertain`; the actual
binding is poisoned rather than silently retrying, retargeting or claiming
noncommit. Read/open internal failure remains a finite local result or the
existing registry fault, with no claim of actual mutation. Lifetime result
semantics remain in [WASM-004](wasm-handles.md).

The actual successful [ABI3 dispatch control](wasm-dispatch.md) and
[ABI4 compact result](wasm-patches.md) remain authoritative. An actual
Changed with bounded accepted `snapshot-required` (SCR1) is accepted,
not a diagnostic rejection. NoChange stays NoChange. Local compact
ownership/read/display/continuity results are separate from native error
normalization; the held projection is not advanced by a refusal or unknown
result. No new explicit snapshot/adoption family is introduced here.

## Verification scope

The dedicated original synthetic browser fixture runs on the selected
paired `wasm006-compact-patches-v1` product in a real sandboxed browser. It
reads both actual documents before and after a successful mixed command,
ordinary model, stale, quota and malformed refusals, then legitimate
close and disposed use. A separate actual codec version refusal preserves
the survivor; a wrong ABI initializer/family refuses before an open.
Returned diagnostics are exact structured objects and measured byte
extents, with actual ordinary state/lineage/revision/live observations.

Local typed encoder and pure normalization calibration cover the inert
internal sentinel and inconsistent local diagnostic representation without
injecting a fault into a browser product session. The separate sandboxed
pure calibration imports only the tracked source into a test-local module;
it is not an emitted artifact, public helper or product result. The actual
product fixture separately observes the ordinary model, malformed
command, codec, stale, incompatible and disposed outcomes. An absent
browser prerequisite must remain **Not run**; an optimized verification
process cannot silently skip evidence checks. See the exact fixture and
procedure provenance in `tests/fixtures/wasm/diagnostics-v1/provenance.json`.
Previous qualified ABI1–4 scopes are regressed independently; no other
platform, full bridge or release claim is made by this ticket.
