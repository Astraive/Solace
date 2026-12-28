# WORK-001: Local-first workspace product scope

**Status: proposed decision for independent review, not app
implementation, runtime support, a launch date or a release.** Review
in [WORK-001](https://github.com/Astraive/Solace/issues/64) after
[SDK-001](../adr/sdk-engine-boundary.md),
[EDT-001](../adr/composed-editor-boundary.md) and
[FND-001](workspace-boundaries.md) are accepted. The workspace is
Solace's own independent host for its editor surface, not a condition
of using the SDK, a parallel engine, or a special TONY integration.

## Minimum local product

The first usable workspace candidate is the planned React/Vite web
host. It allows a person to create a local page, edit a portable text
document, store it in their chosen local scope, close and reopen it,
export it and re-import it without a hosted account, remote document
service, collaboration provider or TONY deployment. No remote call
is needed to accept a local edit. Approved static client/WASM resource
initialization is distinct from account or workspace API access; an
initial app download is not a hosted-document requirement. An
already admitted local editing host must not require live network
confirmation to edit, save locally or perform the portable journey.
Actual offline launch/cache behavior requires its own runtime check.

Use the EDT-001 minimum text-document preset candidate (paragraph,
heading levels 1–6, ordered group and basic text insertion/replacement,
bold/emphasis marks) after the actual binding, schema/descriptors and
renderer are independently admitted. Host can choose default,
selective or no optional editor chrome within that contract. A missing
required preset capability is a hold or an explicitly narrower reviewed
candidate, never an unqualified substitute. Workspace navigation and
storage status are outside the editor. Future layout, richer block
types or visual choices require their own decisions.

The host supplies a compatible engine factory, creates and owns an
authorized SDK session, obtains the initial exact snapshot and
attaches the composer to that existing session. Follow FND-001's
direct dependency allowlist: the host consumes the approved composer
and public session boundary, injects the browser WASM binding and its
own storage/service authority; editor/React/DOM/SDK/core remain
independent of the workspace. The composer has no hidden engine,
workspace dependencies or mandatory toolbar. Host session disposal
is separate from composer unmount. Never import private transitive
implementation modules just to implement this journey.

## Ownership and visible state

| Concern | Workspace host responsibility | Editor/engine boundary |
| --- | --- | --- |
| Page lifecycle and navigation | Create/list/select/open/rename pages, maintain local page metadata and route/selection, choose current editing scope. Page identity is not a portable document ID. | SDK create/open and explicit snapshot operate on one document/session lineage. Core owns document/block identity and semantics, not workspace routes. |
| Editing and presentation | Choose admitted preset, binding and permissions, attach optional editor, provide contextual focus/chrome and actual host state. | DOM/React/composer deliver checked intent through the same SDK session. Core validates and publishes the authoritative revision/change or refusal. No independent renderer write. |
| Local persistence | Verify candidate local authority, writer fence and scope; choose what accepted revision to save, request explicit portable export, commit page/snapshot/asset closure and pointer. | Engine acceptance is working content, not storage. Codec validates portable capture. SDK/composer do not silently serialize on each keystroke, auto-save or issue a persistence receipt. |
| Export and re-import | Obtain explicit host export intent and destination, preserve original bytes where needed, choose separate authorized import/open scope, confirm loss/migration decisions if applicable. | Codec and compatible SDK/binding provide explicit portable export/open. No implicit conversion, overwrite, partial acceptance or reuse of a stale engine handle. |
| Restart and recovery | Manage lifecycle, unsaved warning/recovery, committed pointer/digest check and previously verified restore path. | Composer unmount releases only owned UI observations and attachment; host explicitly disposes the session. Fresh compatible open acquires a new lineage/current revision; stable portable content persists but local session history is not restored by import. |

Follow the accepted [storage authority decision](storage-authority.md)
and [sync scope](synchronization-scope.md). The selected first browser
storage candidate is IndexedDB with the declared qualified durability
and local writer-fence requirements, not a verified implementation.
A desktop host candidate uses the native local authority and its own
WebView/binding/OS qualification under DESK-001; browser evidence is
not desktop support. Local accounts or backend authentication cannot
be inferred from local storage ownership/persistence permission. In
local-only mode, local intent and local scope authorization govern access;
origin/profile identity is not a server credential or DRM guarantee.

Use clear host-owned state rather than a generic saved icon:

- **Working / unsaved:** the core accepted a change, but there is no
  verified local persistence barrier for that revision. The currently
  visible edit is not automatically recoverable after restart.
- **Locally saved:** the actual qualified local authority committed
  the complete validated snapshot and page/asset closure against its
  expected generation and active writer fence. If persistence remains
  best-effort/unqualified, label it as such; do not claim durable
  recovery from a memory fallback or request-success event.
- **Read-only / save failed / recovery required / outcome unknown:**
  name the applicable authority/condition, retain the prior verified
  pointer and recoverable draft where available, show a safe explicit
  recovery/exit path. A missing or corrupt pointer is not permission
  to show a silently recreated empty workspace.
- **Sync pending / server acknowledged** are only relevant for a
  configured shared mode. Outbox/local commit and server durable
  acceptance are distinct, as are their generations. Never show a
  server acknowledgement from a socket send, local queue or unknown
  result. On denial/conflict retain the permitted local draft; do not
  guess a retry or expose unauthorized shared state.

Follow the [workspace UI/UX handbook](../../uiux/surfaces/workspace-and-dashboards.md)
and [editor guide](../../uiux/surfaces/editor-and-sdk.md): predictable
current-page and scope navigation, useful labelled create/open/import
actions, an honest no-record state distinct from permissions/storage
failure, actual state labels with meaningful non-color and programmatic
cues, no invented progress and no loss of useful focus during state
changes. The document remains primary, and account/persistence controls
belong to the host. This defines the journey and states, not a screen,
new component library, visual palette, brand or approved rendered UI.

## Walk the minimum journey using the admitted public boundary

Use the pinned synthetic
[local workspace journey fixture](../../../tests/fixtures/workspace/local-journey.json),
`workspace-local-journey@1`, 20785 bytes, SHA-256
`1c748096f12b5a9d4c7e36691fcf8be8d57bb417181413ed9b0d1590e29a242a`.
The fixture supplies exact canonical empty/nested/formatted/edited
portable snapshots and an unsupported-version contrast; 11 local steps,
4 separately configured self-host steps and 8 negative controls all
record **Not run**. These are authored synthetic inputs and expected
dispositions, not a live SDK, verified package, UI, database or
renderer result. Call names below identify semantic operation families
in the reviewed SDK/codec/editor contract, not shipped signatures.

| Fixture step | Host action → single editor operation where applicable | Observable expected checkpoint |
| --- | --- | --- |
| `local-start` | Open local-only host scope with the expected authority/fence; choose compatible binding and admitted preset. No document edit yet. | No pages; useful create/import affordance, no hosted account, no authenticated workspace/sync API required; generation 0 in this example. Missing local storage/read-only mode remains explicit. |
| `create` | Create independent `page-source` metadata and portable `doc-work-001`; explicitly create/open an empty document through the injected SDK, capture exact initial projection and commit empty snapshot closure. | Session A/lineage A, illustrative core r1, verified local generation 1 after successful authority commit. Distinct page ID and portable document identity. |
| `attach` | Supply existing session to composed editor and establish exact snapshot/observation attachment. | Same engine and session; no implicit document create, account login or second engine. |
| `insert-nested` | One user-approved checked SDK batch inserts group G1, heading H1 level 2 with `Notes`, and paragraph P1 with `draft` into G1. | Core r2; root [G1], G1 children [H1,P1], stable IDs; renderer reconciles accepted projection. Local generation remains 1, Working. |
| `bold` | Resolve P1 [0,5) selection, then use qualified named format action through adapter/SDK and core. | r3 once, P1 mark run bold [0,5), same nested identities/content. Host authorization/revision checked, no implicit save. |
| `disable-chrome` | Host disables optional chrome through composer configuration; this is not a document command. | Same r3 and session/binding/model/history; focus recovered under accepted selection policy, no new semantic transition. |
| `type-without-chrome` | Focus H1 trailing byte 5; one qualified local text-input SDK dispatch inserts ASCII `!` at exact base. | r4 H1 `Notes!`, after-affinity caret byte 6, P1 bold marks and group/order unchanged; same inherited session. Still Working. |
| `save-local` | Explicitly request codec export for the accepted revision; host validates complete empty-asset closure for this fixture and commits page/snapshot/pointer in the qualified local authority. | Core still r4, local generation 2; edited portable snapshot hash exactly matches the pinned fixture. Show Locally saved only after barrier. |
| `restart` | Explicit host disposal after known saved state; restart same authority scope, validate committed pointer and exact source bytes/closure, new SDK open and explicit snapshot. | New session B/lineage B and fresh authoritative revision, stable portable IDs/text/marks and verified generation 2. Do not rehydrate prior live revision or undo history. |
| `export` | User requests explicit portable export of reopened accepted state; host completes authorized write to destination. | Exact edited snapshot byte digest, no workspace page/account or history/sync internals. Export is not a workspace backup or evidence of durable attachment bytes outside the portable envelope. |
| `reimport` | Import the unchanged exported bytes into a separate isolated local scope and new page metadata `page-copy`; choose compatible SDK/binding codec open and explicit snapshot, then optional distinct host commit. | New session C/lineage C, same portable document/block identities and canonical edited content digest; original page and bytes untouched. Matching portable ID does not grant replacement of an existing page. |

The fixture's import scope is deliberately independent so the
portable source identity can be retained without guessing collision
handling. A same-workspace collision or existing page replacement
requires a separate authorized identity/migration/replace policy,
not a silent re-ID or overwrite. Preserve exact source values,
including admitted opaque features, and fail a changed/unsupported
source before exposing a partial editable session. This sample uses
only the minimum known text schema; richer/opaque data qualification
follows CODEC-001/002 and the applicable host preservation path.

UX and architecture reviewers should walk each step with the exact
same source snapshot, host authority, preset and specified checkpoints.
A visible edit, screenshot or typecheck does not prove the complete
workflow. Future qualification needs actual independent installed
consumer and local storage/codec/restart verification, UI accessibility
and deliberate failure cases on named release targets.

## Configured self-host as a separate mode

A configured web workspace may later offer server-backed page access,
sharing/identity and authorization, durable server storage/operation
receipts, optional reconnect/sync, backup/restore and subsequently
qualified collaborative capabilities. Require an explicit selected
configuration with actual server scope/permission and selected
storage authority under the SERVER/SEC/INF/STORE/SYNC contracts.
No new endpoint authentication policy, multi-node topology or server
installation is selected here. A user can choose not to configure
these services and still use the minimum local journey.

The independent configured fixture starts with an accepted empty
shared document at server generation 9 and local generation 1.
The user edits the same document through the existing host-owned
editor contract while disconnected, commits local edited content
at generation 2 with pending outbox, and reconnects. A novel shared
operation must carry the original accepted generation/base identity,
authorized current scope/writer fence and exact matching request,
with validation and complete closure before the server commits its
snapshot/pointer/result. Server acknowledgement arrives only after
the qualified durable barrier at illustrative generation 10 or
matching authenticated result lookup. Local generation 2 stays
separate. Missing permission, a stale base or uncertain outcome
preserves permitted local draft state with no fabricated server
receipt; never auto-rebase invalid input. A revoked shared scope does not
automatically become local-only or authorize exporting its current
private state. Keep only the permitted existing draft/recovery data;
no fresh shared read or disclosure without current authority. The
independent local-only journey remains available for authorized local
material. Actual local storage and
server authorization/deployment tests are future evidence.

Shared live operations/presence, access/grant enforcement and
backup/recovery of complete server workspace state have their own
qualification requirements. A local export is not a self-host restore.
A local SDK result is not a shared permission grant, and a local-only
test is not deployment or production collaboration proof. The required
later COLLAB-001 decision and qualification are distinct from the
optional single-writer reconnect mode.

## Rejected scope and deferred features

- Requiring managed account sign-in, a remote service, TONY deployment
  or a special SDK fork to create/edit/save/reopen/export/re-import the
  initial local workspace is explicitly rejected. TONY remains an
  [independent external consumer candidate](../../integrations/tony-boundary.md);
  no TONY modification or launch dependency is approved.
- Advanced databases, templates, backlinks and peer cursors are explicitly
  deferred from this minimal local workflow. Do not claim Notion feature
  parity, add advanced media/layout/custom-extension requirements to the
  minimum text preset, or make collaboration a prerequisite for editing.
- Multi-user production collaboration, hosted account/managed offerings,
  desktop/native target qualification, full asset export, migrations
  beyond accepted codec decisions, and server backup/restore each require
  separately reviewed scope and actual evidence; do not silently waive
  later required qualification to call this mode complete.

Review the fixture's deliberate scope-creep, denied local commit,
stale old session, unsupported import, unapproved overwrite,
missing shared permission and uncertain delivery contrasts. Each
retains the affected source/draft/previous verified state and makes
the still-pending authority explicit. Record the exact reviewed
source/fixture/target plan and independent reviewer and owner scope
decision. No local host, self-hosted service, runtime accessibility,
persistence, export/import, deployment or release test was run by
this design ticket.
