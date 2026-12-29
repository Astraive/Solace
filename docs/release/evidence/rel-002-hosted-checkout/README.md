# REL-002 hosted checkout follow-up

The independently accepted original [local cold lane evidence](../rel-002/README.md)
is unchanged. That evidence did not claim hosted CI success.

The first actual hosted GitHub Actions [pull request run 52442168721](https://github.com/Astraive/Solace/actions/runs/52442168721)
and [main push run 52442211653](https://github.com/Astraive/Solace/actions/runs/52442211653)
both completed **failure**, all three lanes in each. The actual job setup,
pinned container, host prerequisites, checkout, tool provisioning and five
synthetic admission controls passed. The lane then returned a finite failure
receipt with `reason: CalledProcessError`, no established source revision,
`steps: []`, no artifacts, and exit 2 before any dependency seed. These are
not hosted build or test passes. See the
[post-merge observation](https://github.com/Astraive/Solace/pull/902#issuecomment-8173200118).

The GitHub checkout log records its temporary exact checkout
`safe.directory` configuration. The original verifier intentionally created
a different clean home, and the job ran in a container mounting the runner's
workspace. The available original failure receipt did not preserve the Git
stderr class, so the exact hosted failing Git command/ownership cause is
**not established**. It is consistent with a reproducible checkout
ownership/configuration incompatibility, rather than an observed missing
tool, dependency download, workspace compile or browser artifact problem.

## Narrow correction and actual local controls

The workflow now precreates one fresh `verified-source` subdirectory under
the job workspace as the actual job user, uses the unchanged pinned checkout
action in that directory with credential persistence and safe-directory
configuration both disabled, and requires the actual physical checkout and
its ordinary `.git` directory to be worker-owned. No system/global
safe-directory entry, wildcard, ownership bypass, credential change or
permission expansion is introduced. The triggering full `GITHUB_SHA`
is supplied as the expected checked-out revision before any dependency seed
or artifact verification. It is the actual event revision (including the
pull request merge revision when that is the checkout), not an inferred PR
source head. Query failures are finite `source-git-ownership` or
`source-git-query`; established wrong source revision yields
`source-revision-mismatch`. Unestablished source/configuration preservation
is not marked verified. Original exact source/manifest/locks and local Git
configuration remain checked, and the existing FND-006 ownership and ambient
configuration protections are unchanged.

The exact evaluated local correction was commit
`c6dd1ea928eaa87ddc73d78071e76c14c402881d`, tree
`030156640cc0f39b1ca948a8f616775cf69e5885`, based on accepted REL-002 normal
merge `805995be626271ae478bb86fff477ff87a0b2ffc`.
The source-only correction was then restacked on the accepted DOC-002
normal merge `7686f421a21ea3c7366b43afaebb09a753540549`: local source-only
commit `227969e9d5eb11305c9df07af41cb3a01286aeef`, tree `340fbcedd834f1a3c6cc902b4d42610ee871d454`. The intervening change is
contributor documentation only. All evaluated verification scripts, workflow,
root manifests and locks remain byte-identical to the original measured
source; the original local cold receipt remains attributed to its actual
source tree, not a purported new run. The topic pull request links the
matching hosted source-only commit.

- Actual Git ownership-assumption **test-only simulation** (not a real foreign
  inode or hosted reproduction): in disposable temporary homes, exact
  checkout configuration permitted a real Git revision query under Git's
  ownership test switch, while a fresh independent home produced exit 128
  and the actual Git diagnostic class `detected dubious ownership`. The
  pre-fix verifier raised the generic subprocess error. No original
  Git configuration or ownership changed; the correction retains the Git
  protection, rather than granting trust.
- Test-first red: expected finite ownership and mismatched-source receipt
  controls failed on the original code. Final eight focused controls passed,
  including actual Git test-only ownership refusal, dirty checkout,
  wrong expected revision before dependency seed and unestablished source
  attribution. Exact raw red and green log hashes:
  `f69c7a631460f1388297467d218b36ee1faf67bd007580c45cd6a891e6e4b93d`
  and
  `b5b37b550c962732d4583a7ba45d44f433a82b4a3d5e81eaf9cb615930e95a03`.
- Executed the actual workflow's checkout-preparation and ownership gate
  shell fragments on an isolated local worker-owned directory, using a local
  exact Git clone as checkout stand-in (not the hosted action). The fresh
  owned directory and ordinary owned Git checkout passed, and non-fresh
  checkout location and symlink `.git` contrasts refused.
- Actual local owned-checkout Bun cold replay passed with an independently
  empty dependency cache, matching exact expected revision, frozen lock-drift
  refusal exit 1, 57/57 checked package tests, 16/16 editor receipt tests
  and 15/15 bootstrap tests. Original source/locks and local Git configuration
  unchanged. The [exact sanitized actual receipt](bun-lane-receipt.json)
  is 4,798 bytes, SHA-256
  `90d54b030f54d5d0394feb9e1cca370fa823d319c68364d9a131c37c50fe6d85`.
  The already independently verified exact tool archive/prefix was reused,
  not the dependency seed or compiled artifacts; local standard proxy
  transport was used solely for that cold seed. No duplicate native/browser
  compilation or runtime is claimed by this narrow checkout correction.

Recomputation of the previous native and browser product scopes is not
required for this source-admission calibration; their historical exact
evidence remains attributed to its actual evaluated tree. The correction
does not weaken the default native both-profile CI requirement or the
browser artifact-only boundary.

**Hosted correction qualification is pending actual observed job
execution.** The original hosted runs failed; local configuration and
source-admission observations do not establish the original exact hosted
cause or a new hosted Pass, product browser runtime, deployment or release.
