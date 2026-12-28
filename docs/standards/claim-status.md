# Documentation claim status

Use these labels in architecture notes, READMEs, SDK guides, and release
material. Label the claim, not the file: a design can contain a reviewed
decision and still describe an unimplemented API. Match the wording to the
evidence for that exact revision, artifact, and target.

| Status | What it says | Evidence to link and limits to name |
| --- | --- | --- |
| **Proposed** | This is an intended boundary, name, API, or behavior. | Link the proposal or tracking issue; name open decisions and what has not been built or checked. A path or package name in the target tree is a planning label, not an install instruction or registry reservation. |
| **Reviewed decision** | A reviewer accepted a design choice for a named scope. | Link the [decision record](../architecture/decisions/README.md) and its review disposition; give the revision, scope, exclusions, and any conditions that would reopen it. Design review does not prove runtime behavior. |
| **Implemented** | Named source exists at a specific revision. | Link the exact commit and file or change; say which behavior and targets remain unverified. Source presence and a successful build do not prove an editor interaction or support claim. |
| **Verified** | An identified check observed a named result for an exact criterion and target. | Link the [receipt](../project/management/delivery/verification-receipts.md) and its review; record the source/artifact identity, target, fixture or procedure, actual result, and limitations. Do not extend a Pass to another build, platform, workload, or criterion. |
| **Released** | The identified version was published or distributed through the named channel. | Link the release approval, actual registry or distribution record, and exact version/artifact identity; state the supported surfaces and targets with their evidence, and name exclusions. A merged PR, tag, or staged artifact alone is not a release. Internal dependencies are not automatically supported APIs. |

Use **Supported** only for a published release's explicitly supported
version, interface, and target combinations. Link them to the
[compatibility policy](../../VERSIONING.md), release record, and applicable
receipts. A published preview can be Released without carrying a stable
support promise.

Follow the [acceptance-gate policy](../project/management/delivery/acceptance-gates.md)
when combining receipts into an accepted scope. Neither a successful check
nor an accepted gate gives publication approval. If an artifact, procedure,
or applicable target changes, recheck the affected claim or narrow it to the
last verified scope. Report **Not run** when no check ran; **Not applicable**
requires a reason, not an assumption. Missing or failed checks must remain
visible.

## Review examples

**Reference: scope an observation to the repository tree.** The
[monorepo layout](../architecture/monorepo-layout.md#target-structure) lists
`packages/sdk` and `packages/editor`. For the documentation baseline,
the check below verifies that the SDK design document is tracked and that
no entries for the planned product roots or manifests appear in that tree.
The tree ID identifies the exact contents, independent of commit metadata.
Fetch the history containing that foundation snapshot before rerunning.

```sh
tree=e99a3880cff8b83f6ee6794c832359adbe570c9a
git cat-file -e "$tree:docs/architecture/sdk-and-adapters.md"
git ls-tree --name-only "$tree" -- crates packages apps Cargo.toml package.json bun.lock
```

Reviewed wording for that scope: “The baseline includes the SDK design.
The package paths are proposed.” The first command succeeded and the
second returned no paths. That is tree evidence only. An accepted receipt
for this check would support those facts at that commit, not a claim that
an SDK works or is published. No editor, registry, compatibility, or
performance check is implied.

**Contrast: reject “The SDK is released and supported in React and Tauri”
when the only evidence is the proposed tree.** A planned package path does
not establish source, a shipped version, or a host result. Keep the wording
proposed. To claim an installable release, link the approval and retrieve
the exact version from its distribution channel. To also claim host
support, link receipts from standalone consumers using that artifact on
the named React/browser and Tauri/WebView versions, including any excluded
configurations. A browser result alone does not verify a Tauri WebView.
