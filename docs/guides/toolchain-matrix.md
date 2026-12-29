# Toolchain and target inventory

The original S0 candidate rows and dated tool availability observations
below are historical design evidence. For current runnable pinned local
contributor lanes and their observed scope, see [Build from source](build-from-source.md)
and the [locked verification matrix](../release/build-matrix.md). These scoped
setup results do not declare released platform support.

**Status: provisional design for [FND-002](https://github.com/Astraive/Solace/issues/45).**
This is a version-capture and qualification policy, not a supported-platform
or minimum-version declaration. Review after the prerequisite
[workspace boundaries decision](../architecture/decisions/workspace-boundaries.md)
(FND-001) is accepted. No product builds or editor runtime receipts exist
in this documentation baseline.

## Build inputs and pinning

Keep maintainers' build tools separate from the runtimes that consume a
built artifact:

| Build input | Selection and reproducibility rule | Capture at build time |
| --- | --- | --- |
| Bun | Primary TypeScript package manager, workspace scripts and supported local tests. At workspace creation, pin the exact version in root package-manager metadata and CI; keep the single root `bun.lock`. | `bun --version`, root metadata, lockfile digest, install command and exit status. Run `bun install --frozen-lockfile` after the lockfile exists. |
| Rust and Cargo | Compile and test Rust and its bridges with the pinned workspace toolchain. At scaffold time, record exact Rust channel/version, required components and targets in root `rust-toolchain.toml`. Use Cargo's resolved version and lock state; once the root `Cargo.lock` is tracked, use `--locked` for reproducibility checks. | `rustc -Vv`, `cargo -Vv`, `rustup show active-toolchain` and `rustup target list --installed` where managed by rustup; root toolchain/manifest/lock identities and actual host/target triples, features, profiles and compiler flags. |
| Browser WASM binding generator | Generate the browser binding from the Cargo-resolved dependency and matching tool. Record exact generator crate version and CLI version, e.g. `wasm-bindgen --version` and the corresponding `Cargo.lock` entry. If a wrapper such as wasm-pack or optimizer is chosen, pin its version and capture its flags too. | Target triple (candidate `wasm32-unknown-unknown`), generator mode and flags, generated JS/WASM hashes, wrapper/optimizer identity if used. A generated file alone is not a running browser. |
| TypeScript/browser build | Use the Bun-locked TypeScript compiler and browser bundler (Vite is planned) for the browser host. Record the resolved tool versions instead of treating Bun's version as the bundler version. | Frozen dependency lock identity, actual TypeScript, bundler and test harness versions, build mode, command, flags and output artifact hashes. |
| Native bridges and host packaging | Use Cargo and the reviewed platform compiler, SDK and build tools. Capture any native binding generator independently of Cargo; version and pin it if selected. | ABI/binding generation tool (or reviewed reason no generator is used), target, compiler/linker, Android SDK/NDK/JDK/Gradle or Xcode/Swift identities when relevant, package-manager inputs and build output hashes. |

Bun and Cargo are selected workspace authorities, not proposed substitutes
for each other. Version pins and available targets are not yet selected or
implemented; select exact usable revisions in
[FND-003](https://github.com/Astraive/Solace/issues/85) and the dependent
workspace and adapter slices after checking artifact/tool compatibility.
Do not infer a version floor from tools already installed on a developer
machine. Change pins and CI together and review lockfile, target and
artifact changes using the FND-001 upgrade/exception policy.

For every build capture the exact source commit, clean-tree status, root
configuration and lockfile digests (or explicitly missing inputs), build
host OS/architecture and runner image if applicable, tool command/output
and exit status, target configuration, and built artifact digest. Avoid
logging secrets, private paths, machine identifiers or user documents.
A maintainer build-tool revision says nothing by itself about where the
artifact will execute.

## Target inventory and support states

For each exact target/version combination record a **support state**
independent of its **run status**:

- **Candidate (not supported yet):** contemplated target, missing
  accepted release/support evidence. Local or test-environment success
  does not promote it automatically.
- **Supported:** a named released artifact and declared target/version
  combination have applicable accepted evidence and a release support
  record. The matrix has no Supported rows today.
- **Excluded / unsupported:** an explicitly excluded combination, with
  its scope/reason and decision link. An excluded or unavailable device
  that was not tested is still **Not run** for the unexecuted check.

Use the [verification receipt](../project/management/delivery/verification-receipts.md)
run statuses Pass, Fail, Not run, and Not applicable. Not applicable
requires a reviewed scope exclusion; it does not count as a Pass. A
missing tool, device, product artifact, or runtime identity means the
required check is Not run (or incomplete/failed if a run actually started);
never replace the missing target with a different target's Pass.

| Target class | Candidate / support state | Consumer/runtime identity required in addition to build inputs | Current verification |
| --- | --- | --- | --- |
| Local maintainer smoke: Bun | Candidate; not a consumer runtime | OS, architecture, Bun runtime/version, test command and fixture | Not run: workspace absent. |
| Native Rust test: local and CI | Candidate; local/CI are separate modalities | Actual native host target triple, OS/architecture, test binary identity; CI additionally records runner image and job identity | Not run: Cargo workspace and test artifact absent. |
| WASM bridge compilation | Candidate; compile-only | WASM target triple and artifact identity; no browser runtime claim | Not run: binding crate and generator absent. |
| Actual web browser: DOM, React, composed editor, workspace | Candidate; supported browsers/versions undecided | Browser product/channel and full version/build (plus vendor/managed revision or executable digest where applicable), OS/architecture, build mode, artifact digest, viewport/device scale and fixture | Not run: browser editor artifacts absent. |
| Actual desktop host: Tauri WebView on Windows/macOS/Linux | Candidate per OS/WebView, not inferred from a standalone browser | Desktop app artifact, Tauri version, actual WebView engine/version/build and OS, native platform/runtime identity | Not run: desktop host absent. |
| Android emulator / iOS simulator | Candidate for smoke/diagnostics only | Platform OS/API level, virtual-device/simulator image and architecture, emulator/simulator version, app/bridge artifact identities | Not run: no verified virtual-device execution. Does not qualify physical input/performance. |
| Real Android / iOS device (native editor) | Candidate per device/OS/ABI, not inferred from simulation | Device model, OS/build, ABI, React Native/Expo and native bridge versions, installed release-mode artifact, hardware/keyboard/accessibility context as applicable | Not run: no verified real-device run or released artifact. |
| Self-hosted workspace/service | Candidate; deployment environment separately qualified | Deployed binary/image digest, server OS/architecture, runtime/service versions, storage configuration and exact authorized scenario | Not run: self-hosted service and deployment absent. |

CI describes *where and how* work ran, not which target it verified. A CI
job with an actual browser can qualify that browser modality if its
receipt records both runner and browser identity; a CI compile cannot.
Browser emulation is a browser modality, not an emulator/device
substitute. An example device outside support scope, or an unavailable
physical device needed by a future gate, remains Not run until an
applicable test is actually executed. Never promote that row or omit its
gap because a different target passes.

## Record actual tool and runtime versions

Run version probes on the machine/job that builds the artifact. When
the browser test is later executed, also record the actual process
identity from that test: browser product and full running build, channel,
and driver or managed browser revision if available. Record the
executable identity/digest where needed to distinguish builds, not merely
a user-agent string (which can be reduced), a driver/tool version, or the
browser name in a test configuration. Record the actual platform runtime
separately even if the compiler and runner are on the same host.

One local tool availability check on 2026-12-28 08:13 UTC, at the
FND-001 documentation tip `26633d609da8aa3eb1128934e23f082f54215161`,
observed:

| Probe | Observation (not a pin or support declaration) |
| --- | --- |
| `uname -s -r -m`; OS release fields | Linux 6.18.64 x86_64; Debian 13 |
| `command -v bun cargo rustc rustup wasm-bindgen wasm-pack` (each separately) | None on PATH; no versions or Rust installed-target list obtained |
| `node --version` | v24.24.0; optional tooling observation, not the chosen workspace package manager |
| `playwright --version` | 1.62.0; harness only, not a browser build ID |
| `chromium --version` | Launcher failed: browser executable unavailable; no version obtained |
| `python3 --version`; `git --version` | Python 3.12.16; Git 2.56.1 (documentation tooling) |

This records availability only. Bun/Cargo/generator/browser runtime
versions remain unobserved, so product checks are Not run. Capturing these
unavailable inputs explicitly avoids inventing runnable toolchain pins.

## Desk-check the receipt split

Use the following two hypothetical receipt outlines to check the
reproducibility rule. Lettered identities are placeholders for values that
would have to be measured; neither case is an executed test.

| Required field | Fresh browser build and parity run | Native Rust test |
| --- | --- | --- |
| Source, procedure and fixture identity | Git commit, synthetic edit trace/digest and procedure commit | Same source and fixture for a parity comparison |
| Build tools | Exact Bun, Rust/Cargo and wasm-bindgen versions; optimizer/wrapper, TypeScript and bundler versions if used | Exact Rust/Cargo versions, host toolchain/target and applicable components |
| Build inputs and result | Root toolchain/manifest/lock digests, frozen install, Cargo build configuration, target triple, bridge JS/WASM and host bundle digests | Root toolchain/manifest/lock digests, profile/features/flags, compiled test binary digest and scoped Cargo test command |
| Runtime context | Actual browser product/channel/full running build, runtime OS/architecture, browser driver/managed revision, fixture and configuration | Native executed test target triple, OS/architecture, actual test binary; runner ID/image if CI |
| Recorded result | Expected vs actual portable edit trace, runtime receipt and review link when run | Expected vs actual native trace, test outcome and review link when run |
| Run status today | Not run: no product artifact or demonstrated browser runtime | Not run: no product artifact or Rust toolchain |

This split would permit comparing the same fixture on the native and
browser variants without conflating WASM compiler identity, bundler
identity and actual browser runtime. It cannot establish equivalence
until both required traces exist.

**Negative receipt desk-check:** remove only the full running browser
build identifier from the browser outline (even if the build, fixture,
driver and observed trace fields were otherwise populated). The receipt's
target identity is incomplete; reject it for S1 browser parity and require
a re-run or authenticated exact-run evidence establishing the missing
runtime identity. A WASM build, Playwright version, native test success,
or another browser receipt cannot fill that gap. Keep the affected
criterion unverified; never mark it Pass from inference.

This matrix records a design and its review scenarios, not a version
range or release promise. Track actual pinned builds in their own
tickets and preserve exact-artifact results for independently reviewed
[target gates](../project/management/delivery/acceptance-gates.md).
