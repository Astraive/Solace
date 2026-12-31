# WASM-014 original matched framing research protocol (precollection)

The actual ordinary ABI5 typed SDP1/SCP1 transport remains authoritative. SCF1
is a test-only possible compact envelope around an exact already-supported raw
frame: four ASCII magic bytes `SCF1`, little-endian u16 version 1, u8 role
(1 command/2 delta), u8 reserved zero, u32 unpacked length and u32 compressed
length, followed by one native `deflate-raw` stream. No extra dependency or new
Solace API. Only admitted original fixture frames 12..4096 bytes, compressed
payload bounded to 8192 bytes. Decode uses finite streaming output and verifies
complete extent, role, inner SDP1/SCP1 magic/version/flags/length before returning
owned bytes. Exact original input oracle is required before actual dispatch; a
re-encoded but different valid frame is semantic drift and never sent. SCF1 is
not a production parser, authorization/integrity scheme or user-data channel.

The one selected option is native browser deflate-raw instead of bespoke
re-encoding command semantics or adding a dependency. Measuring the existing
typed raw frame versus this outer envelope does not change the ordinary bridge.
Both arms actually invoke the same genuine emitted ordinary ABI5 owner using
identical decoded raw SDP1; both obtain its real SCP1 result. Fresh registry
and handle (stamp1) per arm; exact actual patch bytes, display-only semantics,
context, canonical exported full model and cleanup required before a sample
is admissible. Actual malformed/version/truncation/extent/drift calibration
pre-admission; observe the unchanged live baseline and a subsequent ordinary
valid edit, plus actual accepted typed ordinary rejection contrast. A decoded
candidate never mints actual receipt authority. Fixed original synthetic case
identities: mixed edit (A 785B to 785B, 324/447B), backward selection NoChange
(A unchanged, 151/183B), rich1k single edit (#138 207298→207299B, 177/205B).
No giant generated data or user/test data fetched from external sources.

Predeclare 30 independent paired reset samples per case, 15 baseline-first/15
candidate-first, global order domain-separated SHA-256 ranking seed 20261231.
90 pairs/180 actual arms; no replacements, no asynchronous overlapping timing.
One actual local browser process/page, immutable same verified ordinary
artifact and fixed environment. Clock domain same `performance.now`, record
513 successive readings and minimum observed positive step. Record all raw
outer start/end and byte extents for host baseline owned typed-frame copy and
SCF1 pack/unpack conversion separately, commands and actual deltas. Native
compression includes stream/wrapper/header and copies; neither actual owner
operation nor initialization, model/export, correctness hash or calibration
included. Baseline copy is the selected host conversion reference, not a pure
WASM call or an incremental cost of the product. Equal endpoints below clock
resolution remain unresolved, never a zero-speed conclusion. Nearest-rank
p50/p95 and min/max/count; no subtraction of percentile distributions. Record
actual frame bytes and raw identity, all failed/unattempted rows and explicit
incomplete disposition. Stop on failed semantic/probe eligibility, no replacement.
Serial bounded watchdog, real sandboxed local browser only, no remote/product
traffic; no new transport, cache/download, latency/SLO or competitor claim.

Use immutable prior actual ordinary producer on accepted 789dcd0 only after
exact manifest/role bytes and relevant current accepted source inventory verify
unchanged, explicitly attribute earlier build and new actual run separately.
Default decision retains the existing typed baseline unless evidence justifies
more complex opt-in conversion; even favorable small-frame observations cannot
claim product/network savings without an actual compatible transport decision.

## Protocol revision 2 (separate, predeclared after genuine incomplete run)

The original measured single-page protocol at `9415b89` concluded
**Inconclusive**, stopped after 62 complete pairs and 125 attempted arms;
55 arms were not run. The first failed ordinary initialization did not retain
its loader diagnostic, so its underlying reason is unknown. That first run
and its earlier six-arm calibration remain immutable distinct evidence. No
failed arm is replaced, and no missing timing is filled from a new run.
Repeated fresh glue imports in one page could interact with page lifetime;
this is an unverified motivation to evaluate a separate bounded setup, not a
cause established for the prior failure or a product defect claim.

This wholly separate revision keeps the exact original 3 fixtures and full
90-pair ordered balanced schedule, but creates one fresh sandboxed page/context
for each matched pair, then closes it after the two arms. Both arms in that
pair share the same verified local artifact and initial setup; each opens its
own actual fresh registry/handle and independently closes it. Candidate
controls use a separate fresh local page/context. Record actual clock sample
calibration per page, outside timing; record structured bounded actual loader
refusal if available, cleanup and local traffic/source/artifact postflight even
on failure. The separate new six-arm calibration must pass and be independently
reviewed before a new complete 180-arm formal run. Failure still stops the
entire run with original observed/missing slots; no replacement or resume.
Report previous prefix as descriptive incomplete only, never as a qualified
comparison or concatenate the two protocols.
