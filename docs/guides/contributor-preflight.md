# Contributor preflight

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
- Once the Bun workspace exists, use its documented frozen-lockfile installation and scripts. See the [monorepo plan](../architecture/monorepo-layout.md#bun-first-tooling).
- For product changes, list checks by layer: Rust, WASM, TypeScript, browser, actual mobile device, storage, and self-hosting as applicable. Name the tool and platform and classify each as passed, failed, not run, or inapplicable with a reason. Use the [toolchain and target inventory](toolchain-matrix.md) to record separate build-tool and actual runtime identities.
- For performance work, supply the exact workload and identity required by the [benchmarking guide](benchmarking.md). Verify editing correctness before interpreting a speed result.
- Keep the status of planned work explicit. A code review or a successful build does not prove a screen reader, mobile keyboard, offline restore, or deployed workspace works.

A concise receipt should say **what was checked, where, at which revision, the observed result, and what remains unverified**. Use synthetic fixtures or sanitized logs for public evidence. Do not attach real user documents or exposed access details.
