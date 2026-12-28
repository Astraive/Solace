# TONY Spaces consumer boundary

**Status: proposed design for [INT-001](https://github.com/Astraive/Solace/issues/46).**
The handoff below is a documentation desk-check, not a working API, running
integration, released SDK, or completed pilot. TONY's launch does not depend
on Solace.

## Ownership

| Concern | TONY Spaces owns | Solace owns |
| --- | --- | --- |
| Identity and access | Sign-in, tenant and user identity, and checks before opening or saving a page. Do not pass credentials into the editor. | Editor inputs can express allowed capabilities such as read-only mode; they do not authorize host operations. |
| Page lifecycle | Create, list, open, rename, navigate, archive and delete pages, plus app routing and editor session lifetime. The host maps its page ID to document content without using a block ID as page identity. | Initialize, edit and dispose an editor session through the public surface; maintain document and block identities, structure, revisions, and undo/redo semantics. |
| Persistence | Choose the storage mechanism, load and save the portable payload, handle stale writes and failures, and decide when a save is durable. | Validate transactions and return the resulting document revision and change information; provide supported import/export. An accepted edit is not a durable save. |
| Presentation | Own Spaces navigation and app framing; select supported editor configuration, callbacks and styling. | Own the configured editing surface and its supported behavior. Workspace UI, storage and accounts are not required to embed it. |

The update path is local: Solace can accept an edit without a storage or
network round trip. TONY owns whether that revision is pending or durably
saved. Role changes or navigation close or reconfigure the edit session;
they never remove the host's obligation to recheck access before a save.

## Public entrypoints only

Use the same documented, versioned exports and distribution artifacts as any
other external host. The names here are package roles from the
[SDK dependency map](../architecture/sdk-and-adapters.md#dependency-map),
not approved registry names, subpaths or API signatures.

- For a composed web experience, use the published `editor` entrypoint to
  mount the surface and bind it to host page lifetime. A custom React, DOM or
  headless UI may use the accepted exports of `react`, `dom` or `sdk`,
  respectively. Choose the smallest path that meets the host's needs.
- Open documents, observe edits and import/export through supported editor
  or SDK contracts. Use standard `extensions` only where independently
  accepted and documented for consumers. Supply the browser engine binding
  through the published, supported integration path; do not load generated
  bridge internals directly.
- `ui` and `icons` are not automatically public because the editor may
  bundle them. Do not import repository source paths, private subpaths,
  workspace apps, infrastructure packages, the internal fixture kit, or an
  unpublished branch. No TONY-specific SDK fork or Solace runtime dependency
  on TONY. If a required capability is absent, request a host-neutral public
  contract upstream and leave the TONY option off until it is accepted.

Before adoption, independently accept the exact public artifact version
and document-format range for the chosen browser target. Record the artifact
identity, applicable standalone consumer evidence, and the exact supported
entrypoints. A repository commit, transitive artifact, or release candidate
without that evidence is not approval. See the
[consumer gates](../architecture/sdk-and-adapters.md#consumer-gates) and
[portable document model](../architecture/document-engine.md#model).

## Synthetic handoff desk-check

Use a disposable fixture only: TONY page `spaces-paper-001` maps to a
versioned portable document with synthetic block `block-a` containing
“Draft”. The identifiers and operations below describe ownership, not a wire
schema or callable API.

1. **Open.** TONY checks read/edit access, loads the fixture and mounts the
   accepted public editor entrypoint. The editor opens the content through
   the portable contract. TONY's page ID, access rules and save metadata stay
   outside the portable document.
2. **Edit.** The user changes “Draft” to “Review”. A local edit transaction
   succeeds and advances the Solace revision. TONY sees an update through
   the supported subscription and treats it as pending, not saved.
3. **Save.** TONY rechecks access, obtains the public portable export, then
   writes it against the host storage version it loaded. A failed or stale
   save does not advance the durable version or overwrite newer data. Keep
   the pending edit visible and preserve an authorized recovery path.
4. **Reopen.** After successful storage acknowledgement and remount, TONY
   loads the saved version. The public import contract is expected to
   restore “Review” and the stable block identity. Unsupported versions or
   incompatible content stop the handoff without silently rewriting bytes.

By inspection, this flow keeps credentials, page identity and save
acknowledgements in TONY and document validation and editing in Solace.
Runtime behavior has not been tested; a later pilot must observe it.

## Opt-in, rollback, and proposal review

Start with an off-by-default, TONY-owned option, limited to a disposable
synthetic browser fixture. Enable that option only after artifact acceptance,
a documented recovery route, and a review of the chosen public exports.
Before any wider scope, separately verify open, edit, save, reload, portable
export/reimport, and rollback. No real documents are in scope for this
decision.

Turn the option off if the artifact cannot be accepted, a permission check or
portable round trip fails, an acknowledged edit cannot be reopened, or the
fallback cannot recover the payload. Stop new sessions, route to the existing
TONY path, and preserve the last durable payload and recoverable pending
edits. Use a tested compatible import or an authorized export for recovery
rather than rewriting data to force a downgrade. The existing TONY path
remains available even if Solace never ships.

| Proposal tested by inspection | Review outcome |
| --- | --- |
| Mount the independently accepted public editor with a host-owned synthetic page and save adapter. | **Allowed when verified.** Neither editor logic nor private TONY data is duplicated across repos. |
| Deep-import a private editor module or maintain a fork to call an unpublished loader. | **Rejected.** This bypasses the public release contract. Use an accepted export, propose a host-neutral addition, or defer. |
| Require a Solace release or pilot before TONY can ship Spaces. | **Rejected.** Keep the existing launch path independent and decide on the optional integration separately. |

No changes to TONY, deployment, launch date, package publication, private
data transfer, or pilot are authorized by this document.
