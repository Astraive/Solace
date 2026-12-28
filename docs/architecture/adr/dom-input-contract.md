# DOM-001: Browser edit-event and render ownership

**Status: provisional design decision, not implementation or browser
support.** Review through [DOM-001](https://github.com/Astraive/Solace/issues/59)
against the [headless session contract](sdk-engine-boundary.md),
[document semantics](../contracts/document-semantics.md),
[selection offsets](../contracts/selection-offsets.md), and
[WASM boundary](../contracts/wasm-boundary.md). Follow the accepted
[compact change and resnapshot decision (CORE-005)](https://github.com/Astraive/Solace/issues/44).
This is an input/reconciliation boundary, not a visual style, brand,
browser version floor or shipped editor.

## Ownership decision

Select a vanilla light-DOM `contenteditable` editing-root candidate for
the initial route; DOM is a projection and input device, not the
document authority. The host mounts one explicitly owned connected
root for one SDK session/document lineage and one root generation.
The vanilla adapter owns event interception, registered block/inline
node identity, selection translation, local composition confinement and
incremental projection reconciliation. The headless SDK owns session
revision/command/observer coordination; only the Rust core accepts
atomic edits, establishes logical selection meaning and changes
committed document state. React or another host framework may manage
the outer lifecycle but must not independently render/control the
editable subtree on every keystroke.

Mount root-scoped input/focus/keyboard/pointer listeners and an owned
root mutation observer only for that attachment; no process-wide window
or document-edit listeners. On detach/dispose, retire the generation,
remove listeners, disconnect the root observer and unsubscribe from the
SDK deterministically. A remount requires its own explicit projection
handshake; disposal does not close a separately host-owned shared SDK
session or delete unrelated host nodes.

The root starts non-editable until the host establishes authorization,
root ownership, a validated current snapshot and eligible input route.
The root may contain registered non-editable controls/decorations;
these are not document text and cannot be used as implicit edit
boundaries. An independent nested editing host, Shadow DOM/composed
selection, cross-frame or multi-root range is outside this initial
qualification. Independent sibling roots may be mounted separately;
each has its own explicit session attachment/generation and routes only
its own input. A detached or replaced element, stale generation,
cross-document target, disposed session, dirty projection or revoked
edit capability is not a current editable root, even if browser
`isContentEditable` still reports true. Require both DOM capability
and the host's current permissions before mapping or dispatch.

| Authority | Owns | Does not imply |
| --- | --- | --- |
| Host | Mount/unmount, domain authorization/read-only transition, renderer and presentation focus policy, selection display, binding choice, persistence | Browser editability is not permission; accepted core result is not durable save. Recheck authorization before queued dispatch. |
| DOM adapter | Exactly one input route per gesture, root-scoped mapping, expected native provisional composition, accepted-change rendering, dirty/external mutation detection, recovery | Does not parse arbitrary mutated DOM/HTML into an accepted document, choose Unicode segmentation or replace engine history. |
| SDK and engine | Validated current revision, stable block IDs, canonical selection, explicit operations, atomic result, ordered projection updates and resnapshot | Do not use DOM node references, offsets in markup, browser focus or visual layout as model coordinates. |
| Browser native editing machinery | User input signals, DOM Selection/Range, native IME/provisional passage and platform visual input behavior | Native mutations are not committed data. An event's trust/cancelability, composition data or Selection alone does not authorize an edit. |

## Root-scoped logical selection

Register owned block and inline text runs by stable core block ID and
exact projected revision, with enough mapping data to translate the
root's rendered text runs into block-relative UTF-16 coordinates.
A Text-node offset is local UTF-16 code units; an Element boundary
offset is a child index, not a character count. An element endpoint
can map only through a registered, unambiguous boundary of the exact
projected block. The same rule covers empty-block placeholders: a
known empty text boundary may map to byte/unit zero, but a visual
placeholder, decoration, embedded control or `<br>` is not extra
document text simply because it has a DOM node.

At gesture capture, validate root identity/generation, node membership,
block membership, projected document/lineage/revision and direction.
Resolve both original anchor and focus (roles and affinities preserved)
through the SDK to the core's canonical byte/grapheme rules. Normalize
range for the particular command without swapping directional selection
roles. Browser text rendering, bidirectional visual order, DOM
mutation-adjusted live Range or host Unicode segmentation is not the
semantic authority. Using a saved DOM Range after node replacement or
revision change is invalid; capture exact endpoint context first.

For a qualified cancelable `beforeinput` family, prefer its supplied
`getTargetRanges()` when exactly one supported, root-owned range can be
mapped to the captured projection. Use an explicitly qualified
selection fallback only when the event has no target range and its
input type is known to address that exact validated current selection.
Never treat an arbitrary empty/multiple range result, selection crossing
roots, stale node or unknown target as permission to guess. Intercepts
with an explicit command target (toolbar, history or shortcut) use that
reviewed semantic targeting policy instead. Keep the operation target
range and the caller's source selection distinct: a StaticRange is not
necessarily the selection's anchor/focus or direction. Resolve each
against the same projection and handle an unexplained difference as
an unqualified route. A DOM endpoint inside an
invalid surrogate/grapheme boundary returns the explicit checked host
or CORE-002/003 failure; do not clamp, reinterpret an element child
index, or substitute a nearby block/row.

Selection changes (pointer, keyboard navigation, or renderer
restoration) may establish a validated host selection, not a document
transaction or new revision. Read the selection of this root's owner
document at owned input/navigation checkpoints; a host that separately
observes document-level `selectionchange` may forward a scoped notice
through the attachment, revalidated for this root. The adapter does not
install a permanent/global document listener or assume that a document
event belongs to its editor (see [DOM-002](https://github.com/Astraive/Solace/issues/172)).
A modality without reliable scoped observation remains a hold.
Preserve focus and directional range where current mapping permits;
deleted endpoints, lost continuity or invalid ownership remain
explicitly unresolved until a fresh valid selection is established.
Do not steal focus onto another root or synthesize adjacent caret.

## Event routes and transaction ownership

Primary standards for the candidate:
[Input Events Level 2](https://www.w3.org/TR/input-events-2/),
[UI Events](https://www.w3.org/TR/uievents/),
[Selection API](https://www.w3.org/TR/selection-api/),
[DOM Range boundary points](https://dom.spec.whatwg.org/#concept-range-bp),
and [HTML editing interaction](https://html.spec.whatwg.org/dev/interaction.html).
These inform the event/coordinate semantics; they are not observed
cross-browser event-order or capability receipts.

| Event/gesture | Initial route and owner |
| --- | --- |
| Qualified non-IME cancelable `beforeinput`, e.g. `insertText` with valid single-block target and bounded inserted data | It is the input intent for one semantic operation/atomic batch. Synchronously prevent the browser default before awaiting SDK resolution; freeze current root/context/range, validate and dispatch once through SDK. |
| Qualified deletion/format/history/structural operation | Route only when the corresponding portable core command, selection/target policy and event sequence are independently qualified. A deletion range must use valid exact core boundaries; a collapsed directional deletion needs a reviewed core-target rule, not a guessed DOM unit. No structural split/join or unknown mark invented by this decision. |
| Qualified shortcut/toolbar command | One explicitly resolved SDK command route; cancel native default when intercepted and suppress the known duplicate event(s) belonging to that gesture. Keyboard events are not universal text intent, especially during IME. Do not trigger both keydown and beforeinput commands for one action. Programmatic actions use the SDK, not synthetic keystrokes. |
| `compositionstart/update/end` and `beforeinput`/`input` inside an accepted composition | Begin/track/finish a single provisional native display session; optional noncancelable native changes only within its qualified passage. No committed operation for intermediate composition updates; terminal handling below. |
| Ordinary `input` | Notification/verification of whatever native DOM changed, never an additional document command. If default was prevented but DOM changed, or an unsupported default changed it, mark it dirty and reconcile authoritatively. |
| `paste`, `drop`, clipboard/autocorrect/replacement or unknown input types | Require separate qualified extraction, sanitization/data limits and command mapping, with exactly one event-route owner. Hold unqualified rich paste, drag/drop, spellcheck/autofill/replacement. Prevent default if cancelable; never treat arbitrary HTML or resulting DOM as accepted content. For noncancelable unexpected mutation, restore from authoritative projection. |
| External MutationObserver records | Detect expected versus unexplained writes, not commands. Undo/isolate unauthorized DOM mutation and require valid projection before accepting new input. |

A modality-specific receipt determines which event route is qualified.
Do not count `isTrusted` alone as user authorization, or pass a synthetic
event as evidence of real keyboard/IME capability. A noncancelable event
is not a fallback committed edit route outside a qualified provisional
composition. An unsupported or ambiguous event is explicitly held/
refused, not silently accepted by letting browser DOM become the model.
Do not use `document.execCommand` or HTML parsing to implement shadow
document semantics.

### Ordinary beforeinput flow (no IME)

1. Resolve the event's actual owning root and generation. If it is
   not this editor, leave unrelated host controls alone. Recheck
   attached/editable permission, session readiness and clean
   projection. Capture a proposed, qualified event family, source
   range/selection and immutable revision context synchronously.
2. For this owned editor, synchronously prevent a cancelable ordinary
   default before returning from the listener, including when the
   proposed edit must be refused. Do not wait for an async binding
   call before cancellation. If ordinary event is noncancelable,
   do not commit from it; prevent further editing until authoritative
   reconciliation. Do not replace native behavior for unrelated roots.
3. Resolve the captured target through SDK/core selection/range rules;
   enforce input shape/size and reviewed command mapping. Recheck the
   same generation, authorization/editability and revision at dequeue/
   before dispatch. A detach/revoke/stale mapping or unsupported family
   fails without guessing. A valid `insertText` replaces exact selected
   range with bounded supplied text in one explicit operation. Capture
   a command-route identity so repeated/trailing events from this
   gesture cannot dispatch again; no heuristic time-only deduplication.
4. Only the SDK calls the injected binding. Changed result atomically
   reconciles matching exact-base projection using affected records and
   authoritative mapped selection; ordinary path does not speculatively
   write the browser DOM or replace the root on every keypress.
   NoChange yields no document transition. Return/edit rejection or
   accepted recovery-required follows restoration rules below.
5. A trailing `input` or renderer-origin selection/mutation notification
   observes actual display only, never issues a second transaction.
   If the browser emits an unexpected mutation despite cancellation,
   mark dirty, fence input and verify/restore the committed projection.

## Native composition is provisional

A composition generation is distinct from a document transaction.
Start only with a qualified platform/event route, connected authorized
root and clean validated projection. Capture the exact source block,
canonical selected range/anchor-focus, base revision, original known
projection and a bounded local passage for native input display.
Keep that composing node/passage and its focus stable across provisional
updates; do not replace it because unrelated host chrome re-renders.

During the active generation, qualified composition updates
(including noncancelable `insertCompositionText` beforeinput/input)
may update only the registered native provisional passage for the IME.
Track bounded candidate text and event ownership, not complete document
HTML. Check observed candidate length against qualified local
composition/command and core text allowances before retaining it; do not
accumulate unbounded passage history or clone arbitrary root DOM. If the
route cannot maintain the safe bound, hold/cancel/reconcile rather than
submit an oversized or truncated final candidate. Do not dispatch per update, adopt native mutations into the core,
record history, persist/sync the candidate as accepted content or emit
an accepted revision. Mutation outside the provisional passage, lost
node/ownership or an ambiguous event marks the composition invalid.
Unrelated model revision advancement during composition is a hold/cancel
in this initial design rather than an implicit rebase or rewriting
composing DOM. Later concurrency/composition mapping must be reviewed.

Complete on a **qualified terminal sequence** for the actual tested
browser/input method: the adapter recognizes a genuine committed final
passage (or explicit cancellation), relates it to the same generation/
source, and consumes any associated trailing native events precisely
once. A `compositionend` notification is a boundary signal, not by
itself proof of a commit; `isComposing`, final data, empty text and
event order alone can be ambiguous across engines/OS input methods.
Do not invent a terminal callback or guess from a timeout. If no
qualified terminal interpretation is established, hold/cancel/reconcile
rather than dispatching unverified content.

For a genuine supported terminal commit, extract the final bounded
plain-text replacement of the original registered passage (not arbitrary
HTML or a DOM tree diff), verify it and the original canonical range
with the SDK/core, recheck authorization, root generation, session and
unchanged base, then issue exactly one batch against that base. While
awaiting outcome, the local native display remains explicitly
provisional; no second command from final or trailing `input`. On a
known accepted result, reconcile the composing passage with the accepted
replacement and mapped selection; if no change, consume provisional
session without a new revision. If rejected, canceled, source changed,
detached or revoked before dispatch, discard provisional display and
restore from authoritative state; do not infer undo from IME cancellation.
If dispatch possibly committed, never pretend cancellation rolled back
the engine; reconcile known result or recover an explicit snapshot.
Do not steal focus or rewrite a detached/replaced editor root.

## Reconciliation and restoration

Render exactly the accepted SDK projection/ordered matching-base
changes using registered stable IDs. Keep the active text node/selection
endpoints mounted unless the committed model requires removal.
No browser event directly sets document model state. A renderer write
has a scoped expected change set, revision/root generation and ownership;
asynchronous MutationObserver delivery must match expected writes
rather than use a transient global flag. Treat unexpected DOM writes,
external script mutation, unqualified browser defaults and contentEditable
state changes as dirty projection signals, not user corrections to import.

Fence the affected input path on dirty or stale state. If the current
authoritative SDK projection is valid, restore the affected DOM subtree/
text and render selection only where canonical anchors resolve and host
focus permits. If context, revision or complete projection is uncertain,
request a complete authoritative snapshot via SDK; install its projection
and observation cursor atomically (or prove contiguous successors),
then restore the DOM from that state. Never repair by submitting a diff
from mutated HTML, accepting a stale base, rendering a mixture of two
revisions, or advancing a cursor from an accepted recovery notice alone.
Explicit recovery can rebuild the root as needed; ordinary valid keystrokes
must remain incremental. Retain valid previous source anchor for a
known unchanged rejection only; a deleted or discontinuous selection
requires a fresh explicit valid host selection. No fake success or
implicit save. Keep root non-editable while unsafe; resume only once
current permission, root and projection are validated.

| Control | Required disposition |
| --- | --- |
| Detached/replaced root, generation mismatch or cross-root selection | Reject/hold input; retire old event/composition ownership; no dispatch or DOM writes to detached root. Remount from fresh valid session projection. |
| Host permission revoked while event/compose is queued | Recheck at dispatch; no unauthorized edit, cancel unstarted composition/queued work. A previously committed result remains authoritative but display policy belongs to host. |
| Invalid scalar/grapheme or ambiguous element offset | Explicit failure without clamping/retarget; prevent default if possible, maintain current committed state. |
| Unexpected native/external mutation | Detect and fence, reconcile current accepted state, if necessary explicit resnapshot; never convert MutationObserver or `input` into a document edit. |
| Engine rejects stale base or returns an accepted recovery notice | Preserve typed distinction, do not install partial/guessed change; explicit authoritative snapshot and fresh intent. |

## Candidate browser qualification matrix

All entries below are design candidates or holds. No physical browser,
OS IME, touch keyboard, screen reader or installed version has been
qualified. Select exact current stable build(s), OS/input method and
device when running implementation receipts; do not infer support from
an engine brand, API presence or passing another engine.

| Target/control | Initial status and evidence needed |
| --- | --- |
| Desktop Chromium (Chrome, Windows/macOS/Linux) | Candidate desktop plain input; real-browser keyboard, beforeinput cancelability/target ranges, selection/rejection, observed native default and mutation recovery. Physical keyboard/OS IME separately (e.g. Windows Japanese IME and macOS Japanese input), not inferred from Chromium automation. |
| Desktop Firefox (Windows/macOS/Linux) | Candidate independently; qualify actual target ranges/fallback and terminal events/recovery against exact build. No assumption Chromium event sequence applies. |
| Desktop WebKit (Safari on macOS) | Candidate independently; actual Safari traces and OS IME required. Playwright WebKit is an engine test, not evidence of Safari distribution/device behavior. |
| Mobile Safari / iOS WKWebView and Android Chrome / Android WebView | Hold editable support until real-device touch selection, virtual keyboard, cancellation, composition and native input receipts. Desktop viewport emulation or scripted composition is not device evidence. |
| Embedded WebViews (including Tauri), Shadow DOM, nested editing roots/iframes/cross-root range | Hold until separate ownership/selection and lifecycle tests; no web desktop support transfer by name. |
| Browser/profile without reliable cancelable ordinary beforeinput, validated selection mapping or contained qualified composition | Unsupported for that unqualified editing route. Offer only an explicitly qualified read-only/fallback path; never promote uncontrolled DOM mutations into accepted model. |
| Rich clipboard/drop, uncontrolled autocomplete/spellcheck replacement, accessibility-issued input without a verified route | Hold those edit capabilities per actual target until independent behavior and mapping evidence; accessibility/keyboard and assistive-technology tests remain separate and necessary. No unqualified conformance claim. |

Simulation checks command mapping/rejection and render-state invariants,
not trust, default-action ordering/OS keyboard, input latency, actual
IME, screen-reader announcements or mobile behavior. Browser automation
with real engines can check event/default/selection behavior; synthetic
`dispatchEvent` or injected composition data cannot qualify OS IME.
Record exact platform and input method, raw sanitized ordered event
types/inputType/cancelability/target ranges, ownership decisions, before/
after committed snapshots/revisions, DOM projection and selection,
in-flight cancellation state and rejection/recovery reason. Actual
physical-device/OS input and assistive-technology receipts are separate.

## Independent design traces

### Non-IME insertion

At document `doc-input` revision 7, root [P1,P2] contains P1 text
`Aé👩‍💻אבZ` and P2 `next`. For the review rendering, P1's registered
text nodes are T0 `Aé` (3 UTF-16 units), T1 `👩‍💻` (5 units), T2
`אבZ` (3 units). A caret after T1's emoji sequence, offset 5 within
T1, maps to block UTF-16 8, canonical byte 15, after affinity. All
mapping refers to clean revision 7. The CORE-002 mixed Unicode
fixture specifies the grapheme boundaries; node/element offsets alone
do not.

| Stage | Expected core state and display |
| --- | --- |
| Qualified cancelable `beforeinput`: `insertText`, data `!`, single target T1/5 | Freeze r7/generation/P1 target, cancel default synchronously, resolve byte 15 through SDK; no native ordinary text write or revision yet. |
| Dispatch exact P1 [15,15) replacement with `!` at r7 | Core accepts only r8; P1 `Aé👩‍💻!אבZ`, P2 unchanged; affected P1, mapped caret byte 16 (block UTF-16 unit 9), after affinity. |
| Reconcile/observe matching accepted result | Update affected text projection, preserve stable block identity, map valid caret in rendered nodes; one accepted notification. Trailing input/selection/mutation notifications do not submit another edit. |
| Negative route: T1 offset 1 (block UTF-16 unit 4, inside emoji surrogate) | Explicit invalid boundary failure, no clamping or edit; cancel owned ordinary default if possible, committed revision unchanged and DOM remains/restores authoritative. If rejected as stale instead, fence and explicit resnapshot. |

Independently capture the valid r7 insertion intent, then revoke
editability or detach/replace the root before actual SDK dispatch.
No command is forwarded and r7 remains unchanged (assuming no other
accepted edit); a detached root is not rewritten. If an independent
authorized event already advanced the authoritative session to r8, the
old r7 intent is explicitly stale: refresh the rooted presenter from
the authoritative r8 projection/snapshot before establishing any new
selection or action. Never install the old r7 display as current merely
because it was the captured base.

### Composition commit and cancellation (abstract qualified sequence)

Independent ASCII fixture P1 `ab` at r20, valid caret byte/unit 1,
after affinity. The Japanese example illustrates replacement semantics
only, not a measured claim about actual event sequencing.

| Stage | DOM provisional display | Core revision/text and required action |
| --- | --- | --- |
| compositionstart, valid root/source | `ab` | r20 `ab`. Capture original P1 [1,1), bounded native passage and generation. |
| Intermediate updates, e.g. candidate `k` then `か` | `akb`, then `aかb` | Still r20 `ab`. Allow only qualified native provisional updates; zero core commands/history records. |
| Qualified terminal genuine commit, final replacement `か`, no changed source/auth/root | `aかb` provisional until result | Exactly one P1 [1,1) replacement with `か` at r20. Accepted r21 `aかb`, mapped caret byte 4 (UTF-16 unit 2), after affinity. Discard generation after reconciliation; associated trailing native input cannot duplicate it. |
| Independent cancellation before dispatch, or revoked/detached/stale root | Discard provisional display | No accepted edit for this composition. On unchanged r20 restore `ab` and valid original caret; if current revision changed, restore actual newer projection after explicit recovery, not stale r20. Do not write detached root. |

An empty/ambiguous terminal payload is not proof of a cancellation or
a delete. Qualification must distinguish terminal commit, cancellation
and trailing native input for the concrete engine/OS route before
enabling it. If the command had already been dispatched and outcome
is uncertain, do not assert unchanged r20; obtain authoritative
snapshot instead of blindly retrying.

## Open work and evidence boundary

Browser-specific rendering shape/selection fallback details, actual
editing-root implementation, deletion/paragraph splitting, bidi visual
navigation, clipboard/drag/drop, undo integration, rich text access,
IME terminal detection by engine/OS, virtual keyboard, assistive
technology, performance, and physical-device support require separate
reviewed implementation/evidence. No visual UI token/brand decisions
are made here. Retain event-ownership and revision/selection contrasts,
qualification/hold matrix and reviewed revision. Later tests must
compare real engine command/selection/rejection and DOM states in each
qualified browser, with actual OS/device input and accessibility
receipts independently. These are design checkpoints, no runtime,
IME, browser version or support claim.
