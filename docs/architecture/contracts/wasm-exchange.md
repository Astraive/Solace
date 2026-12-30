# Explicit known-only snapshot and portable exchange (WASM-007)

This is a distinct, verified artifact profile, not an implicit upgrade of
WASM-003/004/005/006 or qualification of the full bridge. Select
`wasm007-explicit-exchange-v1`, ABI revision 5, wire kind
`wasm007-bounded-snapshot-exchange-v1` revision 1 and the exact ordered
families in the tracked exchange artifact contract. The default producer and
the earlier scope-specific initializers remain separate. Direct known opening
retains its one-chunk limit; the explicit upload family is distinct.

## Explicit complete semantic projection

`beginSnapshot(handle)` captures the real admitted projected session's current
immutable revision/context and exact cached projection extent under one owner
borrow. It does not reread after an edit, clone a model, or run a command.
The SPS1 grammar is the exact already specified complete representation in
[WASM dispatch](wasm-dispatch.md). The native writer independently counts
the actual canonical preorder fields, compares the exact previously proved
projected-session cache, and reserves only that checked extent (maximum
134,217,728 bytes). The second pass writes identical fields and verifies
the final byte count. An invariant or allocation refusal returns no capture.
SPS1 is a semantic projection, not the portable codec envelope, history,
renderer, or workspace state. There is no hidden complete encoding on ordinary
dispatch. Native revisions and lineage stamps remain exact decimal strings
in intentional host context metadata.

Starting one output returns an opaque transfer token, exact total and actual
captured context. `readChunk(token,index)` accepts sequential zero-based
indices, produces a fresh owned Uint8Array with the actual size at most
1,048,576 bytes, total and end flag. Every nonfinal chunk has the full
next bound; the final chunk is the exact remainder. Wrong token/index does
not consume another transfer or its cursor. There is one active bulk
transfer per instance; while a snapshot/export is active the originating
handle refuses dispatch as definite `dispatch-busy` before command copying
or native staging. Other actual handles remain independent. A genuine
output failure, incomplete finish, explicit cancel, origin close or
teardown releases the transfer; successfully copied chunks remain owned
historical values. The body is released at the final copied chunk, and
`completeTransfer` is separately required for successful completion.

Only a completed snapshot can issue a genuine opaque completion token;
there is at most one small retained completion per live origin, superseded
by a newer complete capture. Export completion never yields this token.
The host must validate actual chunk order/total/context, complete SPS1
framing/model and privately stage/install the full projection before calling
`adoptSnapshot(handle,completion)`. The native owner verifies the matching
actual complete receipt, current live lineage, and exact current revision;
stale or other-owner receipts cannot establish held continuity. Successful
acknowledgement consumes the receipt and the wrapper issues fresh eligible
held metadata for that exact observation. Only this explicit path can clear
the actual SCR1 recovery fence; a raw result, bare later read, copied
metadata, incomplete capture or NoChange cannot clear it. Adoption is an
explicit caller acknowledgement of staged/install work, not a host-state
proof or engine mutation; the revision does not advance. Old historical
bytes remain readable independently of adoption.

## Portable exchange and safe preview

`beginExport(handle,target)` captures one committed view and routes through
the actual shared canonical portable encoder, using the explicit named
format/version/encoding target (no fallback). Export has the same
transfer/chunk/complete lifetime, but returns actual portable data and no
snapshot adoption capability. The current known-only target is
`{format:"solace.document",formatVersion:1,encoding:"utf8-json"}` with no
required/optional extension declarations. Codec bounds remain separate
from the bulk transport bound, including the portable mark-run quota.
Target or native codec rejection is distinct from failed dispatch.

`beginImport(target,total)` establishes only a bounded staged upload to
the explicit known target, not an existing document for replacement.
The declared extent is not allocation authority: only actual checked,
copied sequential chunks may add bytes to the retained upload.
`pushImportChunk` verifies exact next bounded extent and cumulative total,
wrong order leaves the transfer unchanged, a genuine extent or copy
failure discards it. A proven bulk/chunk excess reports quota-rejected,
limit-exceeded, `wasm-bridge-v1` and the exact named bound; malformed
declared/observed extent is distinct malformed-data/invalid-field-shape,
not a quota. No automatic import is triggered by bytes or preview.

`previewImport(token)` uses the real native codec preview of the completed
exact immutable upload. The finite summary includes its actual outcome,
coverage, source-byte count, digest status (not computed), retained
finding count (not a total or completeness claim), optional validated
current identity and feature counts, diagnostic or report limit. It does
not return raw imported text, names, locations, detailed native finding
locators, candidate model, or display of a raw exception. Native
`inspection-only-preserved` with complete opaque report remains distinct
from known-only host admission `preservation-required`; it never becomes
editable or silently loses sidecars. Unsupported, invalid, report-limited
or unavailable assessment has no pending known token. No production
migration or lossy-consent route is exposed; synthetic migration and loss
tests remain native test-only.

Only the actual complete known-compatible current v1 preview with exact
identity, zero required/optional features, no diagnostic/report limit and
complete coverage retains the exact immutable upload as a pending token.
`acceptImport(pending)` is separate explicit acceptance. It receives no
new caller bytes or target, revalidates that same retained source via the
actual shared decoder and projected admission, and publishes a fresh
independent handle/lineage only after admission. Cancellation, incomplete
upload or terminal refusal releases the staged input; a previous working
session is never replaced or mutated. A fresh imported document starts
its own engine revision, not a persisted host revision. Current targets
are known-only; opaque editing/export, migration, source-loss workflows
and real user data import are outside this profile.

## Evidence boundary

Native independently authored literal SPS1/portable bytes, ordinary
owner tests and verified sandboxed emitted-browser fixture runs are
separate evidence. The browser fixture covers known rich canonical
round-trip and true re-encoding from a noncanonical accepted source;
missed compact-delta recovery and stale completion; explicit cancel,
version/opaque/missing-target and foreign-token refusal; a 20,000-row
multichunk synthetic transfer; and actual SCR1 recovery followed by an
ordinary contiguous patch. Exact source, fixture and artifact identities
and actual scoped results are recorded in the issue/PR, not inferred from
compile-only or a different product profile. No broad browser/device
resource, renderer, complete platform ABI, full parity/history,
workspace persistence, or native-mobile qualification is claimed.
