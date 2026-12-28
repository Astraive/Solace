# MOBILE-001: Native text surface and Expo host boundary

**Status: provisional design, not implemented.** Review in
[MOBILE-001](https://github.com/Astraive/Solace/issues/62) after
[workspace boundaries](decisions/workspace-boundaries.md),
[native ABI](native-abi.md), [headless SDK](adr/sdk-engine-boundary.md)
and [UI state policy](../design/interaction-state-matrix.md) are accepted.
No shipped package, native module, platform support, App Store release
or measured interaction result follows from this contract.

## One editing authority

The Expo/React Native app is a host shell. Use platform-native editable
text and selection surfaces: Swift/UIKit text input and layout on iOS,
Kotlin/Android native editable text and input connection on Android.
The exact layout widget and implementation choices follow MOBILE-002;
neither platform maintains an independent semantic document. The
platform adapter submits explicit bounded editing intent through the
common SDK-owned session to the injected native binding. The Rust core
is the only authority for accepted document mutation, revision sequence,
history, schema and logical anchor semantics.

This is a read-only architecture sketch. Arrows are command/ownership
or data flow, not source imports or a runtime measurement.

```text
React Native / Expo shell (host)
  navigation, toolbar, menu, theme, attachment and host policy
       | action/focus intent        ^ bounded read-only chrome summary
       v                            |
packages/mobile adapter + SDK-owned session (sdk-session-v1)
  context + revision, checked dispatch, owned read-only projection,
  ordered observation, lifecycle fence
       ^ native input / selection intent   | checked projection + selection
       |                                   v
Swift/Kotlin native editable widget (one current attachment)
  visual layout, focus, keyboard, IME, touch, caret, scroll, accessibility
  provisional composition overlay; no canonical document mutation

SDK-owned session
       | bounded checked operation      ^ typed outcome / compact delta
       v                                |
injected solace-native binding (native ABI, handles, output ownership)
       | validated command              ^ authoritative result
       v                                |
Rust solace-core + codec
  CANONICAL document, revision, validation and transactional history

SDK explicit capture / export ONLY --> host draft/persistence (optional)
host verified authority acknowledgement --> separate shell save status
  Persistence never becomes the edit acceptance boundary.
```

The accepted projection may exist in SDK/native renderer caches for
observation and layout, but those are read-only semantic views,
not competing models. Only explicitly accepted edits or a deliberate
authoritative resnapshot can change their document content. A transient
platform composition is a separate provisional visual state, never
an acknowledged document change. The host may choose a local document,
inject permissions/services as needed, and keep editing without
network, workspace login, DOM or WASM.

Follow FND-001's import allowlist: `apps/mobile` composes
`packages/mobile`, the public headless `packages/sdk` and the native
binding artifact; `packages/mobile` consumes the SDK interface. Do not
import `editor`, `dom`, React web wrappers, WASM/browser runtime or a
workspace service into the native edit path. For semantic styling,
respect [UI-001 token data](../design/monochrome-token-contract.md) and
native equivalents; no web UI SDK components in the native surface.
Shared token delivery needs its already reviewed artifact boundary or
a separate approved dependency decision. Preserve authored document/
media colors independently of app chrome.

The initial native adapter may dispatch a compact semantic command
through the JS/native coordination boundary to the SDK session and
receive a bounded owned result. This does **not** imply a controlled
React text field or a React render per keystroke, nor does it assert a
bridge-free latency. Measure input-to-paint and interop separately.
Any future native-side hot-path optimization must preserve SDK session
authority, queue/revision/observation and authorization invariants; no
direct widget mutation of the engine outside that session.

## Versioned lifecycle and compatibility

The proposed composition identity is `mobile-host-v1`; it is distinct
from SDK session contract, native ABI, schema, codec, validation and
segmentation profiles, Expo runtime and package version. The host pins
the actual installed native module/artifact, architecture/OS and
supported capabilities, negotiates the native ABI and
`sdk-session-v1`, and admits the document through the bound core/codec
profiles. Expose no editing surface as Ready before a valid captured
projection and live session exist. Keep a single active native input
attachment per session in this first design; additional observers
are read-only unless a future reviewed policy authorizes another
attachment.

Use a monotonically non-reused host attachment generation scoped to
the live app instance plus opaque SDK session/document lineage and
revision identities. Do not encode exact revision or handle tokens
as rounded JavaScript numbers. A view rename, React component reuse,
screen navigation or repeated attachment does not make an old
generation current. The host session identity remains separate from
the platform view and keyboard state.

| State or transition | Host / SDK obligation | Canonical and recovery outcome |
| --- | --- | --- |
| Unavailable / preflight | Check packaged native module, ABI variant, ABI/profile/capabilities and host runtime compatibility before open. Required authorization/cancellation must be current. | No live session, input or automatic edit if incompatible; preserve source/durable draft. |
| Open-needs-snapshot | Inject compatible factory and open admitted document; SDK owns logical session and binding owns opaque native resource. | Capture complete exact-context initial projection; no guessed content, initial selection or dispatch. |
| Attached-ready | Bind one native widget generation to checked projection and establish contiguous observation. Host makes explicit focus/selection request if desired. | Ready only when context/revision match. Native input is new validated intent; no implicit focus-triggered edit. |
| Detaching | Stop new input/focus/observer delivery for that attachment; cancel unstarted view work, settle accepted pending operations, dispose subscriptions and invalidate generation. | Release view resources; if host explicitly retains authorized live SDK session, accepted working document remains memory-only unless separately durable. Detach is not necessarily session disposal and is not save. |
| Suspended / inactive | Stop new edit dispatch from inactive attachment; end or cancel uncommitted composition as below; pause focus/input. Cancel queued work and settle/determine in-flight outcomes when process runs. | Same live session may remain available; no guaranteed suspension callback, export, fsync or outcome while process is stopped. |
| Resume / reattach | Recheck artifact/host authorization, session availability and generation; obtain exact authoritative projection and observer baseline before enabling input. | If live session known, capture current committed view and establish explicit valid selection. Unknown outcome or gap fences; no reuse of stale delta or pending intent. |
| Dispose / close | Stop input/subscriptions, mark logical session disposing, settle/drain native call ownership and close once per NAT/SDK. Host explicitly decides save/discard policy before voluntary close. | Retire handle and generation. Repeated SDK disposal is idempotent, not a second native close. No implicit save/export or resurrection. |
| Relaunch after process loss | New app instance and session. Resolve an independently known compatible durable draft/source with host authorization; preserve old bytes and recovery record. | Open new lineage and capture new baseline; memory-only edits/preedit or unverified in-flight result cannot be promised recoverable. No silent blank, overwrite, replay or fabricated revision. |

React app foreground/background notifications and native lifecycle
callbacks are inputs to this state machine, not proof a transition ran
to completion. See [React Native AppState](https://reactnative.dev/docs/appstate).
Unknown initial activity, app background, lost native surface or
unresolved context disables edit/focus requests until reconciled. A
background transition can happen without time to finish storage work.

The custom native module must be present in the installed application;
an ordinary Expo Go session cannot stand in for a build with Solace's
native artifact. Use appropriately configured native development
builds for smoke and **release-mode app builds** for device qualification.
If over-the-air JavaScript updates are introduced, match the actual
Expo runtime version and native API/artifact capability before enabling
any session. A JS update cannot manufacture a missing ABI symbol or
native library. See [Expo custom native code](https://docs.expo.dev/workflow/customizing/)
and [Expo runtime versions](https://docs.expo.dev/eas-update/runtime-versions/).

**Incompatible artifact:** missing module, wrong architecture/device
slice, API/ABI major conflict, absent required capability or
incompatible runtime update leaves the editor unavailable/read-only
where an independently admitted preview exists; otherwise stop at an
explicit unavailable state without presenting a fabricated editor.
Do not attempt a mismatched native call, swap to browser/WASM or one
JS input per block, reset data, or migrate a draft implicitly. Preserve
the source/recovery metadata and request a compatible installed build;
then explicitly re-open the correct authorized source/draft. A compatible
build does not by itself prove device support.

## Native edit, selection, focus and host events

The native UI thread owns text layout, platform input/IME, keyboard
appearance, focus, touch selection, scroll and accessibility.
Rust performs serialized bounded core operations using the
[native ABI ownership policy](native-abi.md) through the SDK-owned
session, with foreign buffers valid for the call and owned results
released even when a view disappeared. Copy a valid result for
presentation after FFI returns; schedule native view reconciliation
on the platform UI thread. Do not keep borrowed Rust pointers as view
state, call or update UI from an engine lock, or restart input because
React chrome rerendered.

Resolve every platform range in the exact logical text block and
accepted revision. iOS and Android may report UTF-16 unit positions;
tag their actual unit, decode scalars strictly and use shared
[CORE-002](contracts/selection-offsets.md) conversions. Preserve
anchor/focus direction, affinity and stable block identity;
a host visual selection is not a document edit. Deleted/unresolved
anchors remain unresolved until the host establishes an explicit new
valid caret/range. Do not guess adjacent IDs, clamp invalid positions,
normalize text, or treat OS segmentation as authority.

On IME composition begin/update, the native widget may maintain
marked/preedit text and provisional visual caret independently of the
accepted projection. Commit only an explicit platform intent resolved
against the valid current source identity/range, through one checked
SDK transaction. A cancel/dismiss/presentation detach/suspend does not
turn preedit into accepted content; cancel the known uncommitted overlay
(and communicate its status) unless the OS had already submitted an
explicit validated commit before the fence. History grouping follows
the reviewed core history policy. If a commit is in flight when the
attachment is stopped, distinguish cancelled-before-execution from
started/committed/unknown as NAT-001 and SDK-001 require. Never synthesize
a second commit from the last preedit string.

Focus requests are host intents, not proof of actual accessibility or
keyboard focus. The platform decides the actual native responder/focus
and reports it by generation, with separate keyboard visibility and
selection validity. Check active generation and ready projection
again when applying a delayed focus request or returning from an
overlay; do not resurrect a detached widget. Selection-only movement
or focus events mint no revision. Respect system accessibility,
keyboard alternatives, text scaling and native high-contrast settings
with named, stable controls per UI-001; document colors are separate.

A read-only sequence for an illustrative accepted local edit:

```text
Host        SDK / adapter        Native widget             Rust binding/core
 | bind ----> compatible open         |                         |
 |           explicit snapshot ------------------------------->|
 |           <------------------- exact r7 --------------------|
 |           ready generation G1 ---> render/focus              |
 |                         native UTF-16 caret/range at r7      |
 |                         |-- validated intent via SDK ------>|
 |           checked current authority and base r7 ------------>|
 |           <------------- Changed r8, compact delta, anchor --|
 |           reconcile r7->r8 -----> update widget/caret        |
 |<-- owned chrome summary r8 (canUndo/format availability)     |
 | optional explicit export/draft request ------------> authority
 |<-- separate verified durability status if actually committed
```

The host may select an appropriate persistent/durable capability;
local input above requires none. Even a successful screen paint or
listener event does not prove a durable save.

### Versioned host event obligations

Names and envelopes below are semantic notation, not Expo APIs. Every
attachment-scoped event includes `mobile-host-v1`, exact attachment
generation and session/document context; revision-sensitive events
add exact source/destination revision and ordered delivery identity.
Host intent requests carry context and current authorization. Values
delivered to React chrome are owned, bounded, read-only summaries;
raw handles, full document per keystroke, raw keyboard trace or
private text must not leak through telemetry.

| Event family | Source and consumer obligation |
| --- | --- |
| `mobile.host.availability` | Host/SDK reports negotiating, incompatible, ready, stale/fenced, recovery or disposed, with typed reason. Never report ready from shell mount alone. |
| `mobile.host.projection` | SDK forwards a contiguous accepted atomic revision/change (or separate checked explicit recovery reset) to the native presentation. Reject wrong base or missing events; a slow observer gets fenced/resnapshot, not an invented patch. |
| `mobile.host.selection` | Native adapter maps actual selection with validated context; canonical caret/range or explicit unresolved status to UI as needed. No revision change for navigation alone. |
| `mobile.host.focus`, `mobile.host.keyboard`, `mobile.host.composition` | Platform observation of the valid attachment's focus, keyboard and preedit/commit/cancel phase; not document mutation or save. Discard stale generations and never replay raw key events after resume. |
| `mobile.host.chrome` | SDK/native host publishes compact command availability and accepted formatting/selection summary; RN renders toolbar, dispatches explicit named actions through the same checked session. Host checks queued authorization at dispatch. |
| `mobile.host.draft` | Host persistence adapter reports working, pending/unknown, locally durable or remote acknowledged with the exact captured source and distinct storage identity. Never infer durability from an edit or invoke implicit I/O for every notification. |

Order document changes via the SDK's finite observation queues. Keep
focus/selection/host availability orthogonal to committed revisions.
Do not deliver late generation events to replacement attachments.
If a callback fails after a commit, recover with a checked snapshot;
do not undo, retry or change the commit result in the UI. Reserve
exact event scheduling/queue budgets and TypeScript/Swift/Kotlin
signatures to implementation and evidence.

## Draft/reload and suspended process

Follow the [storage authority decision](decisions/storage-authority.md):
a mobile storage implementation is deferred. No RN state cache,
AsyncStorage or native widget buffer is implied as a qualified mobile
durable store. An optional host-provided draft adapter has a separate
capability, version, identity and tested commit/recovery boundary.
Persist a checked accepted snapshot/portable export with required
asset and opaque sidecar closure using that authority, not an active
live handle or uncommitted composition. Keep working revision and
durable generation separately; update saved status only after a
verified authority acknowledgement. Preserve exact source bytes
where codec compatibility/recovery requires them.

- **Process survives suspend:** if accepted work settled while
  inactive, capture the current authoritative view on resume. If
  uncertain, keep input fenced until exact state and observation are
  re-established; if the session cannot be used, explicitly recover
  from known host state. No duplicate edit because waiting was cancelled.
- **Process is killed:** a suspension callback, queue completion or
  local commit may not have occurred. The new app instance reads
  only a separately verified compatible durable checkpoint, if any,
  and starts another SDK/ABI lineage. If no verified checkpoint exists,
  say working changes are not known recoverable and offer the original
  source if available; do not silently open an empty replacement or
  imply that text from the last visible screen was saved.
- **Storage denied/unknown/corrupt:** preserve source, prior verified
  checkpoint and safe diagnostic/recovery status, retain the live
  working session where possible, disclose unsaved or unknown outcome,
  and use an explicitly approved compatible recovery/export path.
  Never reset a draft just to make reattachment succeed.

## Design review controls

From the CORE-002 mixed text fixture at illustrative r7, native
UTF-16 caret 8 with after affinity maps to canonical byte 15.
Insert `!` at that boundary after platform commit; authoritative r8
contains `Aé👩‍💻!אבZ`, mapped caret byte 16 / unit 9. The native
widget reconciles the accepted delta, RN chrome receives only
selection/command state and no other model is mutated. Detach G1,
retain the authorized live SDK session if permitted, then attach G2,
capture exact r8, establish explicitly mapped or fresh valid selection,
and ignore a late G1 event. If r8 was never durably captured and OS
kills the process, do not promise r8 on reopen; known r7 durable
checkpoint if one existed is the recovery boundary with a clear
working-change warning. A rejected range/failed edit leaves r7 and
history unchanged; platform overlay is reset or separately shown as
uncommitted, never reported as durable.

**Negative web substitution:** a React screen with a controlled
JavaScript TextInput per block and a desktop browser phone-size
screenshot does not establish the specified mobile architecture or
native device evidence. It can maintain a competing JS text/selection
model and bypass the native widget and exact-revision session. Reject
until an actual target app uses the native input/selection surface,
shared checked session and Rust binding, and passes physical-device
receipts. A visually identical screenshot is not native IME,
keyboard, accessibility, recovery or latency proof.

Retain these reviewed boundaries and the
[target-specific planned receipts](mobile-target-matrix.md). No native adapter, editor UI, draft store or runtime checks
are implemented or approved by this document.
