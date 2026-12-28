# DESK-001: Optional Tauri desktop host and local privileges

**Status: proposed design for independent review, not implementation.**
Review in [DESK-001](https://github.com/Astraive/Solace/issues/65) after the
[workspace product decision](workspace-product-scope.md) (WORK-001) and
[workspace boundaries](workspace-boundaries.md) (FND-001) are accepted.
No OS support, Tauri/runtime pins, signing, deployment, release, or
native file permission is granted by this document.

## Host boundary and packaged entrypoint

The desktop candidate packages the **same approved React/Vite workspace
build**, using the public composed editor and host-owned SDK session.
The Tauri WebView injects the separately qualified browser WASM
binding. Use [SDK-001](../adr/sdk-engine-boundary.md),
[EDT-001](../adr/composed-editor-boundary.md) and
[WASM-001/002](../contracts/wasm-versioning.md). No second editing
engine, DOM-to-native document shortcut, mandatory server/login,
private transitive source import or desktop runtime inside the SDK.
The Rust document core remains the editing authority; the workspace
owns page metadata, route, local persistence and lifecycle separately.

```text
Approved packaged workspace (identified local WebView origin)
  ├─ composer / DOM / React → host-owned SDK → injected WASM → Rust core
  └─ narrow native host IPC → app-local persistence / explicit file broker
                              [No editor dependency on these privileges]
```

The proposed desktop artifact entrypoint is the reviewed local
packaged workspace frontend output and exact JS/WASM/glue/manifest/
static assets of that build. Bind the intended main workspace WebView
and named window to the exact observed local application origin and
approved resource set for its Tauri version/OS. The actual custom
protocol/URL may vary by platform; pin and verify it rather than
assuming a string copied from a development server. Missing,
mismatched or incomplete packaged assets fail build/start or prevent
editable admission; never fall back to a remote frontend, CDN,
arbitrary file HTML, network development URL or hosted sign-in.
Treat the approved packaged asset set as read-only launch resources.

Follow the [native and desktop UI/UX guide](../../uiux/surfaces/native-and-desktop.md):
actual window resize and focus, platform shortcuts/context menus,
clipboard, input/accessibility and token semantics need a real
approved WebView and OS. No local privileges are gained by visual
consistency or an existing editor API. Actual packaged-artifact
startup/use is [DESK-002](https://github.com/Astraive/Solace/issues/497);
effective IPC and path refusal is
[DESK-003](https://github.com/Astraive/Solace/issues/498).

## Candidate targets and exact artifact requirements

Select Windows 11 x86-64 / WebView2 as the first evaluation candidate
if an approved disposable development target is available; macOS
arm64 and Linux x86-64 are separate candidates, not automatic fallback
or additional support. If the first target is unavailable, retain its
Not run row and review a different exact development candidate.
OS version floors, wrappers, toolchains, package formats and
distribution tuples still require explicit qualification.

| Candidate class | System WebView and build inputs to pin | Current execution |
| --- | --- | --- |
| Windows 11 x86-64 | Actual loaded Microsoft Edge WebView2 runtime full build/channel and exact Windows OS build; MSVC build tools and Rust MSVC target/toolchain, Tauri crate/CLI and packaging inputs. WebView2 may update independently. | Not run; no actual packaged target or runtime receipt. |
| macOS arm64 | Actual system WKWebView/WebKit identity and exact macOS build; Xcode/Command Line Tools, SDK, Rust Apple desktop target and Tauri crate/CLI. Do not infer the runtime from a standalone Safari version. | Not run; no package or macOS target receipt. |
| Linux x86-64, Debian 13 candidate | Actual WebKitGTK 4.1 family runtime/package build and distro/OS build; WebKitGTK/JavaScriptCoreGTK/GTK and platform development/link prerequisites, Rust host target and Tauri crate/CLI. Shared runtime libraries alone do not prove build headers or a running WebView. | Not run; no packaged target, build or runtime observation. |

Use the [Tauri process model](https://v2.tauri.app/concept/process-model/),
[WebView versions](https://v2.tauri.app/reference/webview-versions/) and
[build prerequisites](https://v2.tauri.app/start/prerequisites/) for
the platform distinction. These upstream sources describe candidate
system dependencies, not Solace compatibility. Other OS releases,
architectures, unsupported system WebViews and mobile are outside this
initial desktop target set unless separately reviewed. Do not infer
support from an upstream platform minimum, a compiler target, an
installed runtime library or a standalone browser's result.

For each candidate target record exact:

- source revision, Bun/Cargo/Rust/Tauri crate+CLI and platform compiler/
  SDK versions/config/lock identities, build mode, procedure and target;
- packaged frontend entrypoint/local origin, exact workspace/SDK/editor
  and paired WASM artifact/manifests/resources digests, desktop binary/
  package digest and actual installed OS/architecture/WebView identity,
  including actual runtime version/build and user input/assistive mode;
- packaged capability/command/path policy revision and effective
  origin/window permissions, actual local database/driver/profile and
  filesystem/locking assumptions; applicable fixture IDs/digests and
  complete actual observation in the target-mode
  [receipt](../../project/management/delivery/verification-receipts.md).

Record browser/native desktop **build** and **actual packaged execution**
separately per [FND-002](../../guides/toolchain-matrix.md) and
[QA-001](../../quality/target-matrix.md). A browser-only editor pass,
desktop-looking screenshot, mock native dialog, dev-server WebView or
unreviewed system WebView cannot establish packaged desktop support.
Browser WASM eligibility alone does not qualify a Tauri loading path.

## Local data authority

Use [STORE-001](storage-authority.md)'s native-side **SQLite 3.55.0**
initial qualification candidate, not WebView IndexedDB as the desktop
authority. The Tauri Rust-side host manages one OS-resolved,
app-private local workspace profile root. Confine the database and its
SQLite-managed WAL, SHM/journal and needed staged resources to that
root; frontend holds logical authorized page/snapshot IDs, **not**
arbitrary paths or generic filesystem methods. Do not share that
authoritative store with unrelated processes or a second WebView writer.
No network filesystem or unrelated directory access is approved.

A qualified native local authority must read back actual per-connection
WAL, synchronous FULL and foreign-key settings, use the reviewed
filesystem/locking model and active workspace writer fence with
expected generation, and commit the complete snapshot/page/asset/
pointer closure atomically. The accepted engine revision is Working/
unsaved until that qualified host barrier actually succeeds. Busy,
permission/quota/disk, incomplete or unknown commit stays unsaved/
recovery-required/unknown until the same authority readback verifies
the state; never label memory/WebView fallback or a stale success
durable. Restart same qualified local profile and validate the pointer
and exact bytes/closure; open a fresh compatible SDK session and
snapshot without reviving the old revision/handle/history. A missing
or corrupt pointer is explicit recovery, not an empty new workspace.
A portable file export is not a database backup.

STORE-001 requires explicit review of any needed host-only dependency
on `crates/solace-storage`. FND-001 currently does **not** allow that
direct edge for `apps/desktop`. A proposed narrow native
`apps/desktop/src-tauri` → `solace-storage` persistence adapter would
be host-only, never a TypeScript SDK/editor/core dependency, and is
**held until an explicit reviewed allowlist amendment** in the
desktop storage integration work. Do not add/import a new member by
inference from a database choice. No dependency or actual native
storage driver is selected/changed here.

## Least-privilege desktop operations

The proposed local baseline uses narrowly registered native host
command families bound to the exact packaged workspace WebView.
The names below are workflow/capability categories, not configured
Tauri ACL identifiers or public code signatures. Use deny-by-default,
apply scoped command authorization at the native boundary and review
the combined effective capability set, not just one capability file.
Do not expose a blanket default plugin/API set because it is convenient.
No root/home wildcard, any-path IPC, recursive directory/watch scope,
arbitrary scheme/window access, or general shell/process execution.

| Workflow/capability | Allowed scope and reason | Explicit restrictions |
| --- | --- | --- |
| Packaged entrypoint | Main approved local WebView reads only identified packaged UI/WASM resources; launch requires matched binding metadata. | No remote UI or dev URL fallback, broad asset protocol paths or unregistered origin privilege. |
| Local editor session | Host supplies admitted binding/SDK/preset; ordinary edit, selection, attachment/chrome and dispose use public contracts. | No native file or shell permission gained by the renderer or core. |
| Native local persistence | Host-managed SQLite database and internal database files beneath the app-private profile root; bounded page/snapshot operations and writer/fence check. | No caller-selected arbitrary path, folder recursion, unrelated directory, network DB or direct WebView authority. |
| Import portable file | User selects one regular source file with an explicit native open dialog; native broker owns a short-lived, read-only, one-operation grant for that actual file/window/context. | No capability for other paths, recursive directories, writing through read grant, arbitrary frontend pathname or persistent picker scopes. Validate bounded bytes/codec and applicable current authority before creating a new page/session. |
| Export portable file | User explicitly chooses one destination file via native save dialog; broker owns a short-lived write-only one-operation grant and checks overwrite consent, if applicable. | No implicit overwrite, unrelated write/read, or claiming complete export after failed/uncertain write. Qualify safe complete write/replacement on the actual OS/filesystem; retain existing destination on refusal, and do not silently retry an uncertain write. |
| Window/session close and reopen | Release this host's resource/grants; warn/manage unsaved state, explicitly dispose session and later reopen the known committed profile. | No implicit save/export, arbitrary process launch or resurrection of stale handles/privileges. |

Native picker grants are scoped to the actual user-selected file and
requested operation, active local window/profile and current host
intent. The native broker validates the actual selected filesystem
object/authorized scope at use time, not a frontend-provided pathname
or string-prefix assertion. Refuse if the object/permission or its
resolved scope cannot be safely established, or if a user cancels,
changes selection, closes the session or completes the operation.
A later import/export obtains a new explicit grant. A selected-file
read grant does not grant a workspace destination or cross-profile
write; the host independently authorizes the intended import scope
and its own local storage authority. Do not persist selection-derived
filesystem/asset scope, accept arbitrary file URLs
as access authority or grant a directory when a single file is
sufficient. Raw paths, filesystem and shell APIs do not become editor
APIs. Use exact bounded source/export size and CODEC validation;
never open an invalid or incompatible import partially or overwrite
an original merely because its portable document ID matches.

Tauri's [capabilities](https://v2.tauri.app/security/capabilities/) and
[runtime authority](https://v2.tauri.app/security/runtime-authority/)
matter at the actual origin/command boundary; overlapping capabilities
combine rights. The [dialog API](https://v2.tauri.app/reference/javascript/dialog/)
can widen filesystem/asset scopes, so prefer a dedicated bounded
native command and verify effective scope; do not enable/persist
broad picker-generated scopes. Keep the packaged resource
[CSP](https://v2.tauri.app/security/csp/) narrowly qualified for the
actual local resources and required WASM execution, not arbitrary
remote scripts or unrestricted eval. Exact Tauri capability syntax
and runtime enforcement tests belong to DESK-003.

## Local-only and later configured service modes

The default local-only workspace performs the minimum admitted
WORK-001 journey without hosted login or document service, network
confirmation, external command capability or remote UI. All operation
grants above remain confined to the local selected profile. No auto
sync, upload, cloud provider configuration, credentials or arbitrary
network access is selected in this ticket.

A separately configured service mode is a future scope: explicit
authorized host-selected endpoint/protocol and allowed operations under
SERVER/SEC/INF/STORE/SYNC decisions, not loading the service's remote
content into a privileged WebView. Keep the packaged UI local, service
response data outside privileged IPC authority, configured connection/
storage/cache identity distinct from local-only profile, and access/
revocation checks at the appropriate authority. No generic HTTP proxy,
ambient service credentials, implicit local/shared migration or
shared-to-local disclosure. If configured authority becomes unavailable
or revoked, retain only the permitted draft, show explicit pending/
denied/unknown state, and allow independently authorized local work
where applicable; no fresh unauthorized shared read or automatic export.
This desktop scope does not enable a service, transport, identity
provider or live deployment.

## Permission and target review fixture

Use the synthetic, versioned
[desktop target-capability matrix](../../../tests/fixtures/desktop/target-capability-matrix.json),
`desktop-target-capability-matrix@1`, 22237 bytes, SHA-256
`9b358cab5c82c166ebe5cd7f50c690d4bea5cb257b1d2f76a931f430931c25f1`.
It records three candidate targets, eight capability categories,
eleven WORK-001 journey steps and nine negative controls, all
**Not run** for actual product execution. This JSON is a review
fixture, not actual ACL configuration or new system privilege.

The matrix references the exact
[WORK-001 local journey](../../../tests/fixtures/workspace/local-journey.json)
`workspace-local-journey@1`, 20785 bytes, SHA-256
`1c748096f12b5a9d4c7e36691fcf8be8d57bb417181413ed9b0d1590e29a242a`;
use its canonical synthetic snapshots and expected logical checkpoints,
not its browser storage receipt. Desktop must have its own native
authority profile, packaged target identity and actual observations.

| Review walk | Required privilege and expected checkpoint |
| --- | --- |
| Launch/create/open/attach | Approved packaged local entrypoint + native app-private storage owner; no account/network fallback. Host allocates independent page ID, opens the approved editor/SDK once and commits initial closure only after native barrier. |
| Insert nested content, bold selection, disable chrome and type | Existing host-owned session and public editor operations; exact WORK-001 nested/formatted/edited snapshot and revision effects, working/unsaved until host save. No extra filesystem permission or second engine on typing/chrome change. |
| Save and restart | Explicit qualified native SQLite commit of complete closure and expected generation/fence; Working → Locally saved only after barrier; restart verifies exact edited pointer/digest/closure and fresh compatible session, not old handle/history. |
| Export | User-selected single destination write grant only; after complete authorized write, exact edited portable bytes; no implicit overwrite or backup claim. |
| Re-import | User-selected single source read grant only; validate bytes/schema, authorize independent isolated fixture scope `workspace-import` with its own app-private local SQLite authority and writer fence, then explicitly open page-copy/session-c. Original `workspace-local` page-source and authority/pointer remain untouched; no implicit overwrite or cross-scope permission. |

For the negative design walk, substitute unrestricted file/shell
permission or remote/wildcard capability in a copy of the reviewed
matrix. Reject the broadened policy even if a functional smoke
would still work. Separately substitute only a browser result for the
candidate Tauri row: reject any desktop qualification and retain Not
run. Actual future controls must observe missing packaged asset failure,
native broker allowed and denied file operations, canceled picker/
overwrite refusal and unchanged unrelated files, actual selected
database barrier/restart and lack of unauthorized remote IPC on the
named disposable packaged target. Do not treat a disabled UI control
or mocked shell as enforcement evidence. Keep those observations
separate from upstream references or the design fixture check.

## Deferred / explicit exclusions

Auto-update/update distribution, platform signing/notarization,
installer release, managed cloud access, remote privileged WebViews,
multi-window/scope expansion, arbitrary filesystem/shell operation,
additional unqualified platforms and mobile are not included in the
initial decision. Workspace-local target/storage qualification, actual
service configuration and any supported desktop list require their
own evidence/owner scope decision. No current browser/WebView or
desktop OS support, Tauri app behavior, network access, performance,
or production release is certified.
