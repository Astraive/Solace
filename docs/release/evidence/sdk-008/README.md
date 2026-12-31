# SDK-008: opt-in host effects outside checked edit delivery

Issue [#191](https://github.com/Astraive/Solace/issues/191) qualifies the private,
dependency-free public headless entry through a local frozen-package recording.
This is not a registry release, a persistence/index/telemetry implementation,
a Rust/browser integration claim, or a timing/performance result.

## Ownership and cancellation contract

Use the named `attachHostEffects(stream, options)` export only when a host
chooses the optional integration. It observes the existing checked
`ChangeStream`; it does not open, capture, mutate, submit to, dispose, or replace
the authoritative session. The synchronous stream subscriber merely records
the latest notice and returns void. A Promise barrier asks the explicit host
scheduler to offer a task later; the actual effect starts outside synchronous
delivery. A scheduler that invokes the task inline, throws, or returns a
thenable refuses that offer. A repeated offered task starts at most once.

Persistence, indexing and telemetry are independent latest-only lanes. Each
has at most one active host Promise, one latest pending notice and one current
offered callback inside this attachment. An active Promise can remain stalled
while later checked commits and visible compact deliveries proceed. Intermediate
notices may be coalesced, and an active lane remains active until its actual
Promise settles (even across a gap). This is not reliable per-revision
delivery, an audit queue, an acknowledgement of durable storage, or a retry
service. A host scheduler that keeps stale callbacks externally owns that
retention; those callbacks become no-ops, not a claim that arbitrary external
scheduler memory is bounded. No elapsed-time or host CPU responsiveness claim
is made.

The document lanes receive an immutable admitted projection with an
`EffectToken`; the telemetry lane receives only the token (document/lineage/
revision metadata and dynamic cancellation), no projection or document text.
Nothing is transmitted by Solace. Hosts choose whether and what to send.
The token's exact context is a particular admitted ready revision; its opaque
generation is an identity, never orderable. `latestAcceptedContext` reads the
latest admitted **ready** projection or null when fenced, detached or closed.
Cancellation also checks actual immutable view identity, so a new capture at
the same opaque revision invalidates earlier work even before this observer's
own snapshot notice. The initial snapshot and explicit recovery do not start
effects. Gaps, replaced views, newer revisions and disposal invalidate stale
completion eligibility.

Optional `onSettled` emits only finite current dispositions
`fulfilled`, `rejected`, or `schedule-refused`, not host Promise values or raw
errors. The SDK never applies host results to the model. Host cancellation is
advisory: it cannot undo already performed host-side I/O or retract an external
message. Hosts must check the token before applying their own result. An old
host-owned active projection may be retained until that Promise settles.
Disposing the effect observer removes just that subscription; disposing the
session also cancels eligibility even if the host forgot the observer detach.
A new session is distinct even with the same lexical document ID.

## Exact fresh actual source and scope

Measured source: `66afcae36553c39335a7cbaf501a0851a72131ea`, tree
`48e7bcb7680baa8156bc6f61838c843a19b5fc90`, based on actual accepted SDK-010
normal merge `34994f84ecc9ce8d0c19f75d1805c8c26bd52343`. Only the exact named
root value and seven effect types, one declaration role, conservative source
inventory/checker and scoped fixture/procedure additions are admitted. No
new dependency, export subpath, browser global, renderer, engine or lock
change. The previous SDK-010 built-entry checker and installed import-before-
factory procedure remain unchanged.

A managed workspace reset removed the old earlier isolated source and raw logs.
The original old revision `a65dadbfeabd90cc50f7e494c0b25a22cb9d8463` is
historical only. A new independently authored isolated candidate
`8bdd67cbe6a2c8f8f5f557bf7041c4a78a7b8e1a` was actually tested before
registration: 74/74 scoped behavioral tests, 736 expectations; strict ES98
and test259. The complete isolated suite intentionally refused the unregistered
headless source list (99 pass, 1 fail); this is not described as a full pass.
The exact five source paths were restacked on accepted main and the only
effect implementation-file delta is one non-executable comment wording change
to meet the conservative source token fence.

The fresh joined tests retained an actual `headless:sources` registration
refusal, a distinct absent public factory test, and an exact root checker
success-literal mismatch before registration. Fresh product-source registration
passed 128 SDK tests /940 expectations, 17 root bootstrap /125, strict ES101 /
test272. The first actual pack attempt at `974b3a8ea6cbfa510569e0b3adf134515bd9cdcc`
built and installed the expected new artifact but the prior general consumer
literal root-export assertion correctly failed because it omitted the newly
admitted sole value `attachHostEffects`. That actual failed input/comparison
is retained by digest and observed diagnostic; its copied installed calibration
subsequently exercised the independent effect fixture, but is not the final
qualified pack. Only the old test's exact expected-array literal was corrected.
The final new clean measured source above ran the full frozen pack again,
including all prior consumers and new real separate Node/Bun consumers.
No prior failed or historical occurrence is relabeled as a pass.

## Observed normal and contrasting cases

In the source recording, a real unresolved synthetic persistence Promise for
revision v1 remained pending as v2/v3 checked confirmations and visible
delta notices were delivered in order; other lanes continued and each latest-
only lane actually observed v1/v3. The prior stale v1 persistence settlement
was not delivered. One admitted capture and three checked authority calls,
not a per-edit capture. Same-revision fresh view identity before this
observer, actual gap and explicit recovery, queued-before-close, same lexical
document/different lineage, duplicate task, synchronous scheduler refusal,
rejected Promise and explicit observer detach were contrasted. These are
synthetic SDK recording behaviors; not real engine execution.

The independent installed fixture is a different original literal recording,
seed→seed1→seed12, with separate old and fresh lineages. The old first save was
stalled while second checked delivery completed; it was closed without effect
detach. Resolving the old Promise left the fresh session's exact original
view and context unchanged. Old model remained seed12, the independent fresh
checked command installed seed1. The actual [Node observation](node-effects-observation.json)
and [Bun observation](bun-effects-observation.json) equal the independently
authored fixture except the runtime label. Old and new host counters close
exactly once each; 2 and 1 calls, each 1 capture. No baseline effect or telemetry
projection. Types positively accepted and explicitly refused telemetry
projection TS2339, readonly cancellation TS2540, invalid lane TS2322, and
three private internal types TS2305. Actual runtime private subpath refused.

The private exact packed archive is 27,083 bytes, nine regular roles including
`dist/effects.d.ts`. The [packed receipt](packed-effects-receipt.json) binds
all current 43 procedure pins, 25 subprocess exits and raw log identities,
archive SHA-256/SHA-512 and both actual frozen-local install role bytes.
The [SDK-010 replay receipt](headless-entry-receipt.json) independently
qualifies current exact 17 values /78 public types, seven declarations /
16 local edges and build-only `dist/index.aot.ts`, with no AOT installed.
Actual fresh Node/Bun named watchpoint calibration observed every one of
15 traps separately, then actual package entry with no supplied factory,
zero attempts and restored descriptors. Three private runtime subpaths
were refused. An exact disposable copied installation missing the required
extensions declaration fails both direct closure check and strict TS2307
without rebuild; original installs and copied still-valid role bytes remain
identical. Named watchpoints are not arbitrary host/security/network
monitoring. This is not a new SDK-010 claim outside its qualified local target.

[Actual declared graph](declared-graph.json) is six existing members / three
Cargo internal edges / no violations; root Bun and Cargo locks unchanged.
Repository and 19 hook tests passed. [Observations](observations-v1.json)
retain complete or explicitly private-path-redacted actual log text with exact
original raw byte/hash pins; [qualification](qualification-v1.json) records
all exact current source/packet identifiers and distinct prior controls.

## Reproduce exact measured source

From a fresh clean checkout of the measured revision, using the pinned
Bun v1.5.0, Node v24.24.0 and separately verified copied local cache
as required by the accepted tooling (no registry publication):

```sh
python3 packages/sdk/test/verify-packed.py \
  --bun "$BUN" --node "$NODE" --bun-cache "$BUN_CACHE" \
  --receipt-dir "$PACK_RECEIPT"
python3 packages/sdk/test/headless-entry/run_headless_entry.py \
  --bun "$BUN" --node "$NODE" --pack-receipt-dir "$PACK_RECEIPT" \
  --receipt-dir "$HEADLESS_RECEIPT"
```

Choose two fresh external receipt directories. The existing root frozen
pack procedure uses the same reviewed local cache and locked install with
ignored scripts; installed consumers use a local tar and separate frozen
offline cache. There is no package registry release. No real persistence,
indexing, telemetry service, browser, actual Rust binding, transport or
desktop/mobile/physical assistive technology was run in this scope.
