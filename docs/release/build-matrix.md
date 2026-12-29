# Locked verification lanes (REL-002)

This matrix verifies the checked-out Solace source, not a release candidate,
deployment, browser runtime or supported platform. The workflow has a
read-only repository token, no retained checkout credentials and no publishing
actions. It runs independent lanes on pull requests, main pushes and manual
dispatch. A nonzero lane result is not a verified artifact.

| Lane | Provisioned tools | Inputs and checks | Verified output |
|---|---|---|---|
| Bun | Bun 1.5.0 revision `1.5.0+9749a871a` | Cold frozen install, independent frozen lock drift control, strict test-kit project check and checked test execution; editor receipt runtime tests; FND-006 frozen offline install, root checks and bootstrap tests | Exact scoped test counts and log hashes; no package publishing |
| Native | Rust/Cargo 1.101.0, rustfmt/clippy at the same toolchain revision, Debian x86_64 GCC 14.2.0-19 | Cold locked registry fetch with exact crate checksums; independent locked metadata drift control; offline locked workspace build; FND-006 formatter, strict Clippy, default both debug and release tests, metadata, workspace graph and repository checks | Real workspace compiler output and test executables, per-profile actual test observations, exact log and artifact hashes |
| Browser artifact | Same Rust/Cargo and matching `wasm32-unknown-unknown` standard library, wasm-bindgen crate/CLI 0.2.131, Bun, exact host compiler | Cold locked registry fetch and drift control; FND-006 invokes the actual default WASM003 bootstrap (ABI 1) producer and independent artifact verification | Exact paired manifest and wrapper, raw Rust WASM, generated WASM module, glue, generated declarations and wrapper declaration; eight recorded artifacts; runtime **Not run** |

The browser lane does not depend on a native build output, a previously loaded
browser, the Bun lane output or a mocked module. A coherent separately approved WASM004 handles (ABI 2) artifact is not a substitute for the default WASM003 profile; the independent receipt verifier refuses the alternate scope. Its own dependency seed is
cold. The lanes share source identities and tool pins, never a generated build
tree. All three are required independently for the workflow's scoped
verification. They do not establish native support beyond the actual host,
full WASM bridge support, browser execution, security/release readiness or a
benchmark result.

## Pinned worker and tools

See `scripts/toolchain-pins-v1.json` for the reviewed official release URL,
archive size and SHA-256, exact installed binary identities, signature provenance
and host prerequisites. Rust components were checked against the signed Rust
1.101.0 distribution manifest; Bun was checked against its published signed
checksum manifest; wasm-bindgen CLI uses the exact published archive checksum,
not a claimed signature. The provisioner independently checks each archive's
pinned SHA-256 and length before extraction or execution and each installed
binary hash; it does not repeat the signature check on every run. The WASM
producer additionally verifies exact tool versions, host compiler and target
standard-library identity and the matching locked Rust crate.

The hosted workflow is configured for the Linux amd64 Debian 13.8 slim image
manifest `sha256:110eb7328fd5fe79e6ffe98b9049db1d444f645f6978f5b3575aefdf998d4dea`
on a GitHub-hosted `ubuntu-24.04` container runner. The image manifest is
pinned, not the floating tag. The runner installs base utilities and the
exact GCC package versions using the signed Debian package repositories,
reports the observed compiler and linker and refuses mismatched producer
identity. Those additional package versions are not a full pinned operating
system closure. Use Python 3.12 or later with the tar data extraction filter,
Git, CA certificates, tar/xz/unzip and the reviewed host compiler/binutils
and development libraries. The independently reviewed Debian GCC binary
has SHA-256
`a23ecab8ff08f09ad8c80602c2c5df7f49e09c25905cb8975902e101bf72635f`.
A generic Ubuntu compiler, unpinned tool substitute, architecture shift or
unavailable repository package is not admitted as the same producer.
The original local evidence did not claim hosted execution. The first
observed pull request and main push verification runs both completed
**failure** before dependency seeding; see the
[hosted checkout follow-up](evidence/rel-002-hosted-checkout/README.md).
The workflow now precreates a fresh worker-owned checkout subdirectory,
retains Git ownership protection without a safe-directory grant, and
requires the actual event checkout SHA before dependency seeding. The
correction has scoped local source/checkout evidence; hosted requalification
requires an actual successful job receipt.

## Replay from a clean source checkout

Run these from the repository root on the reviewed Linux host. Install only
into a new external directory; the provisioner refuses a path inside the
current checkout or an existing output. A separate empty dependency cache
is created for each lane, even if immutable tool archives are supplied from
an explicitly authorized verified archive cache. Network access to the
specified release/package registries is needed for a cold seed.

```sh
base="$(mktemp -d)"
python3 scripts/provision-verification-toolchain.py \
  --scope browser --output "$base/tools"
python3 scripts/test-locked-verification.py \
  crates/solace-wasm/browser/bootstrap-contract.json
python3 scripts/run-locked-verification.py --repo "$PWD" \
  --lane bun --tools-dir "$base/tools" --receipt-dir "$base/bun"
python3 scripts/run-locked-verification.py --repo "$PWD" \
  --lane native --tools-dir "$base/tools" --receipt-dir "$base/native"
python3 scripts/run-locked-verification.py --repo "$PWD" \
  --lane browser --tools-dir "$base/tools" --receipt-dir "$base/browser"
```

The default native lane requests both full debug and full release test
profiles. For an explicitly narrowed **local** replay, when a long full-debug
run is interrupted by the environment, use `--lane native --native-profile
release` and a new receipt directory. This still performs the real debug
workspace build, named debug `solace-wasm/build_and_load`, `solace-wasm/handles` and
`solace-codec/opaque_extensions` tests, and the full optimized workspace
tests. Its full debug test status remains Not run and cannot satisfy the
default both-profile admission check. The hosted workflow does not use this
fallback. A narrow receipt is not proof of the missing full test profile.

For a single lane, provision `--scope bun`, `--scope cargo` or
`--scope browser` respectively, then invoke the corresponding lane. Do not
reuse an existing receipt directory, the output of a previous compilation,
a prior dependency seed, or ambient Rust/Cargo/Bun/Git configuration. The
provisioner supports an explicit `--archive-cache` directory for already
verified immutable tool archives; it checks the exact bytes again. This is
not a dependency-cache shortcut. Dependency seeds may use standard network
transport for the public registries, with no credentials/config copied from
the contributor. Offline verification sees only the verified fresh caches.

The verifier checks source commit, tree, root Cargo and Bun manifests,
both lockfiles, toolchain configuration, repository cleanliness and local Git
configuration before and after. Hosted verification additionally passes
the full expected triggering checkout revision via
`--expected-source-revision`; a mismatch refuses before dependency seeding.
Initial Git source-query failures retain a finite diagnostic without raw
machine-specific output, and cannot claim unestablished source/configuration
preservation. It uses disposable exact clones. It never
edits the original checkout, lockfiles or Git configuration. A cold
dependency seed starts empty. The lane deliberately edits dependency metadata
in a *different* disposable source clone (removes the locked Unicode crate
from the core Cargo manifest or removes the locked Bun types dependency) and
requires the exact locked/frozen refusal before any artifact may be verified.
This is a negative control, not a repository patch. The original lock bytes
must remain unchanged. Cargo fetch archives must each match the pinned
Cargo.lock checksum, then the actual FND-006 receipt must reproduce the exact
archive list. Bun runs frozen install and records normalized cache identity,
then the same captured seed is copied for isolated FND-006 offline install.
The native workspace build is locked and offline. Test profiles are explicitly
checked against observed native debug/release suite logs and real compiler
artifacts, not merely exit codes.

## Receipts, cache identities and refusal boundary

Each lane writes `lane-receipt.json`, individual step logs and scoped
FND-006 receipt(s) under the new output directory. The stdout line contains
the sanitized receipt identity and lane result. The detailed log bytes and
compiler outputs remain in that temporary local output, with exact hashes,
not published releases. Status is Pass only after source/locks, negative
controls, named commands, actual output identities and independent receipt
checks agree. Fail clears the admitted output list. An explicitly missing
scoped prerequisite is Not run (exit 4), with no promoted artifacts; this
is not a successful lane. The synthetic checker calibration deliberately
changes a receipt, manifest, artifact, log, profile or cache record; it is
not product test evidence.

Cache admission is explicit. This workflow does not use persisted CI cache
restore or a cache-hit fallback for acceptance. If an independently approved
future cache is introduced, its key must include the lane and build profile,
OS and architecture, exact toolchain archive/binary and host compiler
identity, target triple and standard-library identity where applicable,
both root manifest and lock digests, Rust configuration and verification
procedure identity. For dependency caches, validate the restored package
integrity against the current lock before use. Build outputs additionally
require source revision/tree, build flags, generator version and candidate
manifest identity. Missing or mismatched cache/artifact identities are
refused; a cache hit cannot qualify a cold build.

The browser receipt uses the FND-006 projected path under the receipt root,
not a guessed distribution directory. Verify the exact original producer
receipt hash, independent verification log, canonical approved record,
canonical manifest, current source/tree/locks, generator flags, producer
tool identities, target standard library, pair ID and all eight exact
artifact role/path/length/hash entries. The six distribution entries match
the declared manifest one-to-one and the directory has no extra files. The
raw Rust artifact and manifest are separate roles. The compile-only receipt
explicitly says browser runtime Not run; loading the pair, editing a document,
benchmarking, deployment or publishing are separate work.

## Current evidence

The [local evidence record](evidence/rel-002/README.md) retains exact
actual receipts and the evaluated source tree. On the reviewed Linux
amd64 worker, all three independent cold local dependency-cache lanes
passed: Bun 57 checked package + 16 editor receipt + 15 bootstrap tests;
native real debug workspace build and 13 named debug tests plus 311
optimized workspace tests across 44 suites; and the actual default ABI 1
WASM bootstrap artifact build with eight verified artifact roles. The
explicit local release-selected native proof leaves full debug workspace
tests Not run; it cannot satisfy the default both-profile CI receipt.
Each deliberate mismatched dependency manifest was refused without rewriting
the committed lock or admitting an artifact. The exact actual output is
recorded separately from the reusable commands.

The original local receipt did not qualify hosted CI. The subsequent
initial actual hosted runs failed; the narrowly scoped checkout correction
requires its own actual hosted rerun before a hosted Pass. Browser runtime,
deployment and publishing remain **Not run** in this release-engineering
scope. No broader platform, performance, release or production claim follows.
