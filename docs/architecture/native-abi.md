# NAT-001: Native engine ABI contract

**Status: provisional design, not implemented.** Review in
[NAT-001](https://github.com/Astraive/Solace/issues/48) after
[CORE-001](contracts/document-semantics.md),
[CODEC-001](contracts/portable-format.md) and
[QA-001](https://github.com/Astraive/Solace/issues/47) are accepted.
Reuse the Rust editing authority and portable codec; native Swift/Kotlin
hosts compose through `solace-native`, not a second document engine,
DOM adapter, JavaScript editing loop, or persistence service. See the
[native target matrix](native-target-matrix.md) for planned device and
simulator distinctions.

## ABI identity and exact field representation

Select the proposed native C ABI **major 1, minor 0**. This version is
independent of document format version, schema, validation and segmentation
profiles, and package version. Every exported function uses the
`solace_` prefix; incompatible ABI majors use distinct versioned entry
points. A small stable negotiation entry point takes explicit major and
inclusive minimum/maximum minor. The library returns the highest common
minor for the exact requested major, or version mismatch with both output
versions zero and **no session or buffer allocation**. Reject an inverted
range. If the negotiation symbol is absent at library load, stop before
calling any assumed API. Do not select a different major, ABI variant,
schema or format by guessing.

The initial candidate target set is 64-bit only. Use unsigned 32- and
64-bit C-width integers from `stdint.h`, native C pointer/struct alignment
and target calling convention, with no C enum width assumptions, Rust
references, platform-sized integer lengths, native text objects, bool,
variadic arguments, packed layouts or exception objects crossing FFI.
The descriptor has the following proposed v1 shape:

```c
#include <stdint.h>

typedef struct solace_buffer_v1 {
    uint64_t token;
    const uint8_t *data;
    uint64_t length;
    uint32_t encoding;
    uint32_t reserved;
} solace_buffer_v1;
```

On the declared 64-bit candidate ABIs require size 32, alignment 8,
and field offsets 0, 8, 16, 24, 28 respectively; verify those with the
actual compilers and header for each artifact, not by copying a
machine-memory dump into a document. `reserved` is zero. Token zero
is never a live session or output allocation. Encoding 1 denotes
strict UTF-8 JSON; encoding 0 means absent payload. The absent
descriptor is all zero fields including a null data pointer. If an
operation explicitly permits a zero-length byte result, success plus
this descriptor denotes it, with no allocation to release. A required
JSON document/request cannot be empty.

All C buffer lengths are **byte counts**, not UTF-16 units or a
NUL-terminated string length. Check length representation, range,
encoding and configured bounds before reading or allocating. Portable
import/export uses CODEC-001's exact strict UTF-8 JSON v1 envelope,
including its independent 134217728-byte encoded limit and schema,
feature, validation and segmentation negotiation. Do not persist ABI
handles or session revisions in it.

For the first native ABI, runtime control payloads are length-delimited
strict UTF-8 JSON bytes, separate from the portable envelope. Exact
command/snapshot/compact-change field schemas are a later binding
decision, not interchangeable with portable document data. Propose
inclusive framing bounds of 67108864 encoded request bytes,
134217728 encoded snapshot/delta reply bytes, JSON nesting 48 and
decoded identity/discriminator UTF-8 length 256. Apply CORE-003's
lower logical edit limits separately, and any later reviewed schema
limits; reject a framing breach with `quota-rejected / limit-exceeded`
using profile `native-abi-v1` and the matching native limit ID
(`abi-request-bytes`, `abi-result-bytes`, `abi-json-depth`,
`abi-identity-bytes`). Diagnostic encoded payload remains at most
1024 bytes. Do not silently cut a result or use whole-document JSON
as an ordinary edit reply. A different faster encoding requires a
reviewed negotiated extension, not mislabeling bytes as this carrier.

## Proposed function boundary

These declarations are design notation, not a shipped C header or linked
program. Return type is always an explicit status code. The selected minor
is an argument for each opening call; that entry point checks its minor
before allocation regardless of an earlier probe. The symbol identifies
the major. An existing session remembers its negotiated ABI/profile
identity. Out parameters are caller-owned, nonoverlapping, correctly
aligned and writable for the full call. Reject null required outputs
before work. Require an empty output buffer descriptor, rejecting an
outstanding token without overwriting it (the caller must release it
first). Zero valid empty output slots before doing work.

```c
uint32_t solace_abi_negotiate(
    uint32_t requested_major, uint32_t minimum_minor,
    uint32_t maximum_minor, uint32_t *selected_major,
    uint32_t *selected_minor);

uint32_t solace_session_create_v1(
    uint32_t selected_minor, const uint8_t *empty_document, uint64_t length,
    uint64_t *out_session, uint64_t *out_revision, solace_buffer_v1 *out_detail);
uint32_t solace_session_open_v1(
    uint32_t selected_minor, const uint8_t *portable_document, uint64_t length,
    uint64_t *out_session, uint64_t *out_revision, solace_buffer_v1 *out_detail);

uint32_t solace_session_apply_v1(
    uint64_t session, uint64_t base_revision,
    const uint8_t *commands, uint64_t length,
    uint32_t *out_outcome, uint64_t *out_revision, solace_buffer_v1 *out_payload);
uint32_t solace_session_snapshot_v1(
    uint64_t session, uint64_t *out_revision, solace_buffer_v1 *out_payload);
uint32_t solace_session_export_v1(
    uint64_t session, uint64_t *out_revision, solace_buffer_v1 *out_payload);

uint32_t solace_session_close_v1(uint64_t session);
uint32_t solace_buffer_release_v1(uint64_t buffer);
```

Create uses an explicitly supplied admissible empty portable envelope
(no blocks and empty root list); open admits a validated portable
document to a fresh editable runtime session. Known content with
unknown optional sidecars is editable only when the native session
can retain and validate the exact codec-owned sidecar values, feature
tokens and stable document/block associations through edit and export.
Sidecars remain inert and separate from core properties, not native
or plugin instructions. If that preservation path is unavailable,
refuse the editable open with `schema-mismatch /
opaque-extension-preservation-required`; inspection-only unchanged-
snapshot export is a separate host/codec path. Neither operation adopts
or overwrites an existing live session. Success returns one handle and
its initial opaque revision, no mandatory detail buffer. On failure
both scalars remain zero; optional diagnostic allocation follows the
same single-owner rule as any reply.

Apply identifies the live document by its session, exact nonzero base
revision and approved semantic request. A context field, if supplied
inside a later reviewed command shape, must agree with that session.
The staged edit must also preserve opaque sidecar obligations; a
destructive, reidentity or schema change without proven preservation
returns status 22 with `opaque-extension-preservation-required`, with
the entire committed state unchanged. On status 0, outcome 1 is Changed
(new core revision, compact delta and mapped/unresolved selection as
applicable) and outcome 2 is NoChange
(same revision, explicit empty delta), under the separate change-set
decision. NoChange is not a way to mask invalid input. Nonzero status
leaves outcome/revision slots zero (outcome unknown has its own status).
Snapshot is an explicit complete revision-stamped runtime projection
for initialization or gap recovery. Export is a separate portable
encoding with any captured runtime revision returned **outside** its
bytes. Neither is automatic on every edit.

Revisions are nonzero opaque 64-bit tokens bound to the session/document
lineage and Rust's authoritative revision order; issue non-reused tokens
within the ABI instance, so even a new session cannot accidentally
match an old revision's token. The NoChange result retains its existing
token rather than allocating another. Never assume a revision token is a
position, increment it in a host, reuse it after a new open, compare
tokens across ABI instances, or replace the core's continuity check with
arithmetic on a display number. If the binding cannot represent a new
revision or token without reuse, refuse before commit rather than wrap.
When passing any 64-bit token through a JavaScript-facing boundary,
preserve all bits using an explicitly lossless opaque representation
(e.g. canonical decimal string), never a rounded `Number`. Swift
uses `UInt64`; Kotlin exposes `ULong` or a bit-preserving JNI `jlong`
adapter, not signed range rejection of otherwise valid token bits.

## Status codes and typed rejection

The following numeric discriminators are stable in ABI v1; do not map
unknown codes to success. A known status remains actionable even if an
optional diagnostic allocation fails. Diagnostics carry validator-owned
class/reason/profile, bounded numeric details and operation index where
applicable, following
[CORE-003](contracts/validation-contract.md); no user text, raw
identities, paths or stack traces. A language wrapper may provide its
own localized message without changing the class.

| Code | Meaning | Canonical-state / retry disposition |
| ---: | --- | --- |
| 0 | OK | Inspect operation-specific outputs; apply may be Changed or NoChange. An export/snapshot/close success is not an edit. |
| 1 | Invalid ABI argument | Bad declared length, null required field, invalid range argument to negotiation or incompatible carrier declaration; no edit. |
| 2 | ABI version mismatch | No allocation, no session, no edit; check artifact compatibility. |
| 3 | Invalid session token | Unknown, wrong-kind, stale or already closed token; no edit. |
| 4 | Session closing | No new call accepted; do not reopen/retry against that handle. |
| 5 | Invalid buffer token | Unknown, wrong-kind, already released; no free of another allocation. |
| 6 | Cancelled before execution | No committed edit; release call-lifetime borrows after return. |
| 7 | Resource unavailable | Controlled precommit resource/allocation failure; no new revision. |
| 8 | Internal failure | Controlled precommit implementation fault, only when verified rollback and session state are preserved. Not a substitute for known validation failure. |
| 9 | Outcome unknown / unavailable session | Commit state is not established, e.g. unrecoverable fault during publication. Stop using cached state; recover through authoritative snapshot or close/reopen via explicit host policy. Never blindly retry. |
| 20 | `stale-revision` | CORE-003 classes retain their meanings; no mutation. Resolve intent against fresh state explicitly. |
| 21 | `malformed-data` | Structural/Unicode grammar failure; correct input, no edit. |
| 22 | `schema-mismatch` | Schema/profile/portable compatibility refusal; no edit or silently weakened open. |
| 23 | `invalid-target` | Invalid semantic identity/topology/target; no edit. |
| 24 | `invalid-range` | Invalid logical coordinate or boundary; no edit. |
| 25 | `quota-rejected` | Declared encoded/logical limit crossed; bounded typed refusal, no partial edit or shortened export. |

Use core/codec class codes 20–25 for those validation refusals, including
known malformed Unicode or oversize declared bounded content. If
optional diagnostic allocation is unavailable, the numeric class still
survives; do not return generic internal failure just because detail
cannot be allocated. For functions with no diagnostic buffer (negotiate,
close, release), the numeric status itself is the stable diagnostic.
Never unwind a Rust panic or host exception across FFI. Controlled
fault-injection cases before commit must retain the existing view and
handle; catastrophic aborts/unknown publication cannot be promised
recoverable. Stop/poison affected handles when their state cannot be
verified, and never report such a fault as an accepted edit.

## One owner per resource

| Resource | Ownership and valid interval | Sole reclamation path |
| --- | --- | --- |
| Input byte slice/host storage | Swift/Kotlin/native caller owns; Rust borrows immutable readable bytes for the full synchronous call only. Rust may copy into bounded private staging, never retain a pointer after return. Null data is allowed only with length zero. | Host releases its own storage after the call has returned, including failure or close cancellation; Rust never calls free on it. |
| Session token | Rust registry owns the session and immutable committed views; host wrapper receives one logical close obligation after successful create/open. Tokens are process/library-instance scoped, nonzero and never reused across allocations. | `solace_session_close_v1` marks Closing, drains/cancels per the policy below and reclaims Rust state once. No direct host pointer/destroy operation. Failed open publishes no token. |
| Output bytes | Rust allocates immutable bytes and publishes a nonzero buffer token plus a read-only pointer/length. A successful transfer gives host one release obligation even for a diagnostic. Buffers survive session close until released; they do not retain the session or grant access to it. | `solace_buffer_release_v1(token)` exactly once, by the same ABI instance, after host copies or finishes reading. Never host free/delete/Swift allocator/JNI free; never release by raw pointer. Zero descriptor requires no release. |
| Temporary staging/allocations | Rust exclusive ownership until transfer. No output token leaves a failed allocation path; already built private storage is dropped on any precommit failure. | Rust cleanup before return, never transferred ownership plus cleanup of the same allocation. |

A kind-tagged registry issues non-reused opaque tokens and checks every
call, even when a caller passes a token of the wrong kind. A token is not
an address or an authorization credential. Do not dereference a caller's
integer as a Rust pointer or reuse it after disposal. An unknown,
double-close or wrong-kind call must not release a different live object.

Foreign memory validity is a caller precondition: the wrapper checks
length representation, null rules and required alignment, pins/copies
valid input memory for the call, and does not pass arbitrary addresses
or alias its out parameters. Rust cannot prove the lifetime/readability
of an arbitrary non-null C address. Use Swift scoped byte access and
`defer` for Rust outputs. Kotlin/JNI holds or copies the byte array
through return and uses explicit close/`finally`; do not depend on GC
timing. If a host throws while decoding/copying a response, it still
releases every transferred nonzero token. If the response is discarded
because the view/session changed, release it anyway.

For an edit, obtain/serialize and reserve ownership of the bounded
reply as part of Rust's staged transaction before its irreversible
publication. A quota/serialization/allocation failure must not
commit changes that the binding then calls rejected. The bridge relies
on core-owned prepare/commit invariants, not a duplicate editing
implementation. After verified commit, transfer the prepared result
without a new fallible allocation. A genuinely lost/unknown outcome
takes the explicit recovery path, not a silent retry.

## Session ordering, cancellation and revision ownership

Rust serializes operations per session. Writes and revision-stamped
reads enter one ordered execution queue; assign their order at admission
under the session arbiter, not by completion timing. Distinct sessions
may progress independently. Verify base/revision in the core when an
operation runs at its queue position. Two edits based on the same old
revision cannot both be applied against it; the later stale command
is refused. No callbacks into foreign code while holding engine locks;
v1 calls are synchronous and have no native widget callback. A wrapper
dispatches bounded calls off the UI thread using a Swift serial
executor or Kotlin single-session worker (including JNI), then posts
copied results on the platform UI thread. Native widget selection and
IME remain host responsibilities. Rust never calls or updates a Swift
or Kotlin view directly.

Host cancellation before dispatch removes the pending host request
without entering FFI. Once a call has entered the native queue, close
atomically marks the handle Closing, rejects subsequent calls and
cancels queued calls that have not begun their operation (status 6).
If an edit has begun executing, drain it to its one atomic Changed,
NoChange or rejected result; do not interrupt at an arbitrary
mid-transaction point. Close returns after active calls have stopped
using the session, and then frees the registry entry exactly once.
A simultaneous second close receives Closing/invalid-session rather
than another free. Closing is not a rollback of an edit that already
committed, and does not auto-persist accepted state.

A cancelled UI task after native execution starts cannot free the
input prematurely or assume the operation did not commit. The wrapper
retains it until FFI returns and awaits release of any allocated
output. On completion, match the session token, host attachment
generation and expected base/result revision before touching a
current view. Discard late old-generation UI work without dropping its
resource obligations. A missed transition requires an explicit
revision-stamped resnapshot from the authoritative still-open handle;
a reopened document has a distinct lineage and cannot accept a stale
delta or stale anchor from the old handle.

### UTF-16 boundary

Swift's native text ranges and Kotlin/JNI strings may expose UTF-16
code units. Tag the unit, bind selection to the exact live text block,
document context and source revision, and convert through the shared
[CORE-002 selection contract](contracts/selection-offsets.md). Decode
scalar text strictly (do not repair an unpaired surrogate or normalize
decomposed text); preserve original anchor/focus direction and
affinity. Reject negative/nonrepresentable offsets and interior
surrogate, UTF-8 or grapheme-boundary positions with stable failure
classes. Host IME intermediate or visual positions are not core
coordinates until validated. Convert only the touched block/range
against the pinned Unicode profile, not a duplicate host-defined
segmentation rule or entire-document serialization. Return canonical
byte anchors and map them to platform units on that exact resulting
snapshot. No silent clamping, rebasing or widget-only success.

CORE-002's mixed text fixture `Aé👩‍💻אבZ` is 20 UTF-8 bytes,
11 UTF-16 units and 6 extended graphemes. A native UTF-16 caret of 8
maps to byte 15; a backwards selection from unit 10 to 3 maps to
anchor byte 19, focus byte 4. Unit 4 inside the emoji surrogate
pair is `invalid-range / not-scalar-boundary`; no edit or revision.
These are desk-check coordinates, not a native binding run.

## Lifecycle review walk

The numerical tokens below are illustrative; no FFI binary exists.

| Step | Expected outcome and owner |
| --- | --- |
| Negotiate requested major 2 | Status 2, selected outputs zero; no handle or output token allocated, existing sessions untouched. |
| Negotiate 1, range [0,0]; create empty or open an admitted portable document | Status 0, minor 0, one fresh session S1 and revision R1; input owned by host until return. No diagnostic allocation on success. A malformed portable open or one whose opaque preservation cannot be established leaves both outputs zero. |
| Apply valid edit at R1 | Rust validates/stages and reserves reply. One atomic accepted revision R2, outcome Changed; host receives buffer B1, copies and releases B1 once. A stale-base rejection at R1 after R2 uses status 20 and optional small diagnostic B2; no change, B2 separately released. |
| Start another edit at R2; stop/close while execution is in progress; another call waits | Queued not-started call returns 6; active edit drains (R3 only if Changed). Input owners wait for their call returns. Closing refuses new work and reclaims S1 once; any returned outputs are still released by their receiving wrappers. Old-generation callbacks never mutate the replacement view. |
| Open replacement session S2; attempt old S1 call or double close | Status 3, S2 unaffected. A duplicate release of already freed B1 returns 5, not a second free. |
| Negative ownership proposal: Rust allocates B3 on error, then Rust frees it on return while host also frees it, or host frees its pointer with its own allocator | Reject: no safe single owner. Either keep temporary bytes entirely Rust-owned and return zero descriptor, or transfer B3 once and require `solace_buffer_release_v1(B3)`, including host exception/early exit. A transferred descriptor remains valid until its one release; never combine the paths. |

Retain the exact reviewed contract, pinned fixture and target choices.
Future NAT-002/003/004/005/008/009 tests must prove actual exported ABI,
allocation/close/reject paths, revision and UTF-16 semantics, and
controlled failures without private content or foreign unwinding.
No binding, platform runtime, Swift/Kotlin SDK, binary, release or
benchmark is approved by this design.
