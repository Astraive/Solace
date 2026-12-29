# Contributor preflight

For current executable setup and the independent cold verification lanes,
start with [Build from source](build-from-source.md). The original baseline
sections below preserve their scoped historical checks.

Use this guide before reporting a result for Solace. The [product vision](../product/vision.md) describes the intended editor and workspace, not a software release. Start from a fresh checkout or isolated branch and record the exact revision you tested.

## Before writing

1. Read the [documentation index](../README.md) and the relevant architecture boundary. Identify which layer owns the change.
2. For tracked work, link the issue, its acceptance criteria, and any dependencies. Follow the [project management guide](../project/management/README.md) rather than inventing an ID.
3. Follow [naming conventions](../standards/naming-conventions.md). Keep changes in reviewable slices and avoid publishing local test data, recordings, credentials, or reviewer notes.

## Native Cargo baseline

The initial [FND-003](https://github.com/Astraive/Solace/issues/85) slice
has one intentional workspace member, `crates/solace-core`, and one root
`Cargo.lock`. Do not create empty members to anticipate later crates.
The root `rust-toolchain.toml` pins Rust 1.101.0 with the minimal profile,
`rustfmt`, and `clippy`; a native host's standard library is sufficient for
this slice. The pin is not a released compatibility floor or a claim that
other targets or WASM bindings work.

Use the pinned Rust/Cargo installation in an isolated environment. If
using a standalone Rust distribution instead of the rustup proxy, select
its exact binaries for this invocation and verify the version rather than
assuming `rust-toolchain.toml` changes the executable. Run from the root:

```sh
rustc -Vv
cargo -Vv
cargo fmt --all -- --check
cargo clippy -p solace-core --all-targets --locked -- -D warnings
cargo test -p solace-core --locked
cargo test --workspace --locked
cargo metadata --no-deps --format-version 1 --locked
```

Record the expected Rust/Cargo version, actual native host/target, and
workspace member list in the receipt. During the first slice, metadata
must show only the real `solace-core` library member; later approved
members change that explicit expectation. For the negative preflight,
create a disposable copy of the checked tree, add an intentionally absent
member such as `crates/not-a-member` to that copy's root manifest, and run
the same metadata check. Require a nonzero exit identifying the missing
manifest. Do not alter the working checkout; discard only the disposable
copy after checking the original tree is unchanged. With this initial
no-dependency slice, the Cargo checks can also be run with `--offline`
where Cargo accepts that option. Keep local toolchains, caches and build
outputs outside tracked source. No global installation change is needed.

The revision bootstrap is an in-memory primitive, not a document engine,
transaction API, durable generation, codec, portable/wire representation,
WASM artifact or released package. Native test observations do not
establish browser, device, performance, storage or server behavior.

## Before opening a pull request

- Run `git status --short`, `git diff --check`, and `git diff --cached --check`. Compare the changed paths with the declared scope. Verify case-sensitive links and code examples against the delivered tree.
- Run the repository's checks for the affected files. The [hook guide](../../.githooks/README.md) documents optional local installation and how to run the checks manually. Do not change global Git configuration.
- Use the [Bun workspace preflight](#bun-workspace-preflight) for the frozen install and actual root tooling check. See the [monorepo plan](../architecture/monorepo-layout.md#bun-first-tooling).
- For product changes, list checks by layer: Rust, WASM, TypeScript, browser, actual mobile device, storage, and self-hosting as applicable. Name the tool and platform and classify each as passed, failed, not run, or inapplicable with a reason. Use the [toolchain and target inventory](toolchain-matrix.md) to record separate build-tool and actual runtime identities.
- For performance work, supply the exact workload and identity required by the [benchmarking guide](benchmarking.md). Verify editing correctness before interpreting a speed result.
- Keep the status of planned work explicit. A code review or a successful build does not prove a screen reader, mobile keyboard, offline restore, or deployed workspace works.

A concise receipt should say **what was checked, where, at which revision, the observed result, and what remains unverified**. Use synthetic fixtures or sanitized logs for public evidence. Do not attach real user documents or exposed access details.

## Bun workspace preflight

For the root maintainer tooling, use the exact Bun version declared by
`packageManager` in [package.json](../../package.json), currently Bun
**1.5.0**. Obtain that version from the
[official Bun release](https://github.com/oven-sh/bun/releases/tag/bun-v1.5.0)
for your actual maintainer platform; verify its release checksum and
source before running it. Use the same version for install and checks;
the root check rejects a mismatch. Git must be available on PATH. No
global install or Git settings change is required.

From a clean checkout at the repository root:

```sh
bun --version
bun install --frozen-lockfile
bun run check
bun run test:bootstrap
```

The frozen install must retain the exact tracked root
[bun.lock](../../bun.lock). Do not use npm, Yarn or pnpm to install this
workspace, generate a parallel lockfile, or fix a frozen error by updating
the lock silently. If an intentional reviewed dependency change requires
a new lock, generate it using the pinned Bun, inspect the lock diff and
resolved graph/integrity, then repeat the clean frozen install. The root
package remains private; the `packages/*` and `apps/*` workspace patterns
admit actual package manifests as their real uses land. The planned
`packages/mcp/README.md` is a design locator only, with no package
manifest or workspace membership. This bootstrap installs no placeholder
editor, application, runtime package, or MCP dependency.

The `check` command strictly type-checks and runs the actual
[root workspace checker](../../scripts/check-bun-workspace.ts) using
Bun's built-in checker and the locked, development-only `@types/bun`
declarations. It verifies the active version and private workspace
metadata, one nonempty regular root lock, no alternate root lock or
nested/alternate Git-visible lockfile, then prints the actual SHA-256
of that lock. It is read-only; notably the digest by itself is not
evidence of a successful frozen install. The
[bootstrap tests](../../tests/workspace/bun-bootstrap.test.ts) exercise
positive and negative controls in disposable Git fixtures, including a
valid additional local dependency causing a frozen-lockfile refusal
without modifying the original lock. Process-based fixtures use a
bounded test timeout because they invoke real Git/Bun subprocesses;
a timeout is a failed test, not a lock-drift success. Check the actual
command and failure, not merely its expected outcome.

For the existing repository hook tests, Git and Python 3.10+ with a
POSIX shell (Git Bash on Windows) must be available:

```sh
bun run check:hooks
```

This invokes the existing disposable hook fixture suite, not a runtime
test or an opt-in/global Git configuration change. The root TypeScript
configuration checks maintainer tooling only. Rust remains owned by
Cargo; these Bun commands neither create nor qualify a Rust, emitted
WASM, browser, desktop or mobile runtime. Record the actual maintainer
OS/architecture, exact Bun revision, clean checkout and lock digest,
commands and exit statuses, and separately any runtime or target
that was not run. The separate locked CI and target qualification lanes
must use matching reviewed toolchain identities before asserting support.


## Workspace dependency direction

After the Cargo and Bun baselines exist, check the actual declared
workspace graph using the
[boundary checker](../../scripts/check-workspace-boundaries.py) and the
[reviewed FND-001 ownership policy](../architecture/decisions/workspace-boundaries.md).
Use the pinned Cargo executable and Python 3.10+; the checker invokes
locked offline Cargo metadata, reads the root Bun manifest and actual
`packages/*` / `apps/*` package manifests, then prints a JSON receipt.
It does not create members, install dependencies, alter lockfiles or fix
violations.

```sh
python3 scripts/check-workspace-boundaries.py
python3 tests/workspace/test-workspace-boundaries.py
```

Review `presentMembers`, `plannedOmissions`, `edges`, `violations`,
manifest digests and rule/policy identity separately. A successful empty
internal edge set or omitted planned member is not support for that
component. An unavailable or invalid inventory fails rather than
reporting incomplete omissions as a complete graph. Root maintainer
tooling is separate from planned product members; a README-only planning
directory is not a member.

The checker enforces declared internal production edges including
optional, peer, build and conditional declarations; resolves actual
local member names/paths and aliases rather than assuming a registry
namespace; rejects ambiguous nonlocal references to an actual member.
Test-only dependencies cannot create cycles or reverse the reviewed
member direction; the explicit test-kit allowance is development-only
for TypeScript tests/harnesses. A new unreviewed internal test-only edge
requires a reviewed rule revision, not a hidden production import.
Cross-language host artifact edges are reviewed separately from source
dependencies. The optional MCP member has no internal production imports.
The policy's member, artifact and optional-edge markers must agree with
the checker, so an amended architecture table requires an explicit rule
review.

Use an individual case from the
[synthetic graph fixtures](../../tests/workspace/boundary-fixtures.json)
for a named negative control. For example, the following must exit
nonzero and name the prohibited source and target:

```sh
python3 scripts/check-workspace-boundaries.py --fixture sdk-to-workspace
```

The test suite also checks actual disposable Cargo metadata and package
manifests for hidden renamed/target-specific and alias/dependency-group
edges. These are manifest-graph checks, not source-import, artifact,
package licensing, external dependency, dynamic module, browser,
deployment or runtime qualification. Verify actual source imports,
transitive runtime bundles, emitted artifacts and target behavior in
the owning implementation/release checks.

## Scoped clean-checkout receipts

[FND-006](https://github.com/Astraive/Solace/issues/127) separates the native
Cargo, Bun maintainer, and actual emitted-browser artifact-build lanes. The
runner requires a clean Git root (the default is the current directory)
and a **fresh, nonexistent** receipt directory whose parent already exists
outside that checkout. It runs source commands in a disposable detached clone,
with isolation-local HOME, caches and build outputs, without editing the
contributor's Git settings, locks or tracked source. The summary records the exact source revision/tree and before/after
preservation checks, plus actual Git/Python identities. The original checkout
is inspected read-only; disposable clone/checkout do not inherit user Git
settings or global hooks. Existing
output is refused rather than reused or overwritten.

Prepare the approved standalone Rust 1.101.0 installation, including actual
native rustfmt and Clippy, and the separately identified wasm32 toolchain
and wasm-bindgen CLI 0.2.131 for the emitted-browser lane. Use the exact Bun
1.5.0 revision and reviewed locked dependency caches. See
[toolchain-matrix.md](toolchain-matrix.md) and the actual
[WASM bootstrap producer contract](../architecture/contracts/wasm-bootstrap.md).
Do not assume an installed Rustup proxy, matching version alone, or any
browser executable establishes the exact producer identity. The current
reviewed WASM producer has an exact host C compiler, binary and target std
identity, and rejects another producer identity rather than silently using it.
Use verified tools obtained by official checksum/signature paths; the runner
does not install tools or modify the machine.

Select the intended scope:

```sh
# Set these to exact, locally approved absolute paths. The parent must exist.
python3 scripts/run-scoped-preflight.py --scope native \
  --receipt-dir "$RECEIPTS/native" \
  --toolchain-dir "$RUST_BIN" --cargo-cache-dir "$CARGO_CACHE"

python3 scripts/run-scoped-preflight.py --scope browser \
  --receipt-dir "$RECEIPTS/browser" \
  --wasm-toolchain-dir "$WASM_RUST_BIN" --cargo-cache-dir "$CARGO_CACHE" \
  --wasm-bindgen-bin "$WASM_BINDGEN" --bun-bin "$BUN"

python3 scripts/run-scoped-preflight.py --scope all \
  --receipt-dir "$RECEIPTS/all" \
  --toolchain-dir "$RUST_BIN" --wasm-toolchain-dir "$WASM_RUST_BIN" \
  --cargo-cache-dir "$CARGO_CACHE" --wasm-bindgen-bin "$WASM_BINDGEN" \
  --bun-bin "$BUN" --bun-cache-dir "$BUN_CACHE"
```

The native and browser producer lanes copy registry archives and index into
isolated Cargo homes, check each actual locked registry package checksum,
and use locked/offline Cargo. The Bun lane requires an explicitly supplied
approved Bun cache; it copies dependency-cache data, checks internal links,
and performs an offline frozen install with lifecycle scripts disabled. The
runner does not copy Cargo credentials/config or install global dependencies.
It refuses an ambient compiler, linker, Git, Rustup, Cargo or Bun override
instead of quietly producing evidence for another toolchain. Override names,
not values, are recorded. Invoke it from a reviewed clean shell; do not
disable safety checks or use Python optimized mode.

The native lane runs fmt, strict all-target workspace Clippy, locked offline
workspace tests (with explicit build jobs and test-thread limits), metadata,
manifest graph and repository checks. The default `--native-profile both`
executes debug and optimized tests. Select `--native-profile debug` or
`--native-profile release` only when reviewing that explicit full-workspace
test profile (with `--scope native` or `--scope all`). The native row records
the selected profile(s) and individual outcomes; an unselected profile stays
`Not run` with reason `not-selected`. A scoped optimized Pass never claims
the debug suite passed or substitutes for a later verification lane that
requires both. It records actual
test suite counts and Cargo compiler-artifact output identities, including
nonempty test executables, paths relative to the fresh receipt directory,
exact extents and SHA-256. A filename without an actual compiler-artifact
record or a test executable is not enough. The Bun lane's frozen install,
root check and fixture test are separate observations.

The browser lane invokes the accepted WASM producer from the clean detached
source and validates actual emitted bytes using the separate approved-record
verifier. It keeps the original producer receipt under `browser-build/` and
writes a root `browser-build-receipt.json` with the same source/tree, locks,
pair, tool versions, artifact identities and original receipt digest; only
relative artifact/log paths are projected into the enclosing receipt
namespace. The root receipt includes all six distribution roles (module,
generated glue, generated JS types, generated WASM types, intentional wrapper,
wrapper types), the manifest and the producer's raw Rust WASM. Missing,
duplicate, mismatched, or symlink artifacts fail validation. Static/emitted
artifact-build Pass is **not** browser-runtime Pass: the compile-only
`browserRuntimeStatus` remains `Not run`. A real sandboxed browser check is a
separate observed runtime lane; full bridge dispatch/snapshot/lifetime,
renderer, device and release support are not inferred.

Read `preflight-summary.json` for separate row statuses, exact commands,
actual step/log identities and exit codes. Exit 0 requires every selected row
to pass; exit 4 means a selected prerequisite was unavailable and no other
selected row failed; exit 2 is failure. The summary may show a genuine
completed native row and a distinct browser row `Not run`. In a disposable
environment, omit the `--wasm-bindgen-bin` argument from the otherwise
qualified browser or combined command: the browser row must not fall through
to native success. A present but wrong tool or invalid actual artifact is
a failure, never a substitute build. For an absent prerequisite, the browser
receipt has no artifact rows. An incomplete source preservation check invalidates every otherwise
successful row's attribution, including a previously passed native profile
when a later native check failed. Actual step logs and historical observed
statuses remain, but inadmissible artifact rows are cleared, and there can
be no accepted root browser-build receipt.

Keep the original logs and exact file identities locally. Share concise,
sanitized receipt evidence and the intended limits, not machine paths,
cache contents, credentials, or user document fixtures. These review commands
do not modify repository settings, deploy software or establish a support
matrix.
