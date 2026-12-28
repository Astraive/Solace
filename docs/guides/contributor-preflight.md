# Contributor preflight

Use this guide before reporting a result for Solace. The [product vision](../product/vision.md) describes the intended editor and workspace, not a software release. Start from a fresh checkout or isolated branch and record the exact revision you tested.

## Before writing

1. Read the [documentation index](../README.md) and the relevant architecture boundary. Identify which layer owns the change.
2. For tracked work, link the issue, its acceptance criteria, and any dependencies. Follow the [project management guide](../project/management/README.md) rather than inventing an ID.
3. Follow [naming conventions](../standards/naming-conventions.md). Keep changes in reviewable slices and avoid publishing local test data, recordings, credentials, or reviewer notes.

## Before opening a pull request

- Run `git status --short`, `git diff --check`, and `git diff --cached --check`. Compare the changed paths with the declared scope. Verify case-sensitive links and code examples against the delivered tree.
- Run the repository's checks for the affected files. The [hook guide](../../.githooks/README.md) documents optional local installation and how to run the checks manually. Do not change global Git configuration.
- Once the Bun workspace exists, use its documented frozen-lockfile installation and scripts. See the [monorepo plan](../architecture/monorepo-layout.md#bun-first-tooling).
- For product changes, list checks by layer: Rust, WASM, TypeScript, browser, actual mobile device, storage, and self-hosting as applicable. Name the tool and platform and classify each as passed, failed, not run, or inapplicable with a reason. Use the [toolchain and target inventory](toolchain-matrix.md) to record separate build-tool and actual runtime identities.
- For performance work, supply the exact workload and identity required by the [benchmarking guide](benchmarking.md). Verify editing correctness before interpreting a speed result.
- Keep the status of planned work explicit. A code review or a successful build does not prove a screen reader, mobile keyboard, offline restore, or deployed workspace works.

A concise receipt should say **what was checked, where, at which revision, the observed result, and what remains unverified**. Use synthetic fixtures or sanitized logs for public evidence. Do not attach real user documents or exposed access details.
