# Build Solace from source

Use this setup for contribution and scoped local verification, not for released product support.

## Choose the verified setup

Read the [contributor preflight](contributor-preflight.md), [workspace ownership](../architecture/monorepo-layout.md), [toolchain inventory](toolchain-matrix.md), and [locked verification matrix](../release/build-matrix.md). The early baseline observations in those guides describe their dated first slices; the actual checked-out manifests, lockfiles and scoped procedures determine today's executable inventory.

For these pinned verification lanes use a Linux x86_64 Debian 13 host with Git, a POSIX shell, Python 3.12+ (including the tar data extraction filter), CA certificates, tar/xz/unzip, native C compiler/binutils and development libraries. The current native and browser verification lanes require the Debian GCC 14.2.0-19 version **and** binary identity in [the tool pins](../../scripts/toolchain-pins-v1.json); the [verification matrix](../release/build-matrix.md#pinned-worker-and-tools) names the separately reviewed container image and host package recipe. Being on Linux alone is not enough. Hosted execution, other operating systems, physical devices, browser support and release readiness are separate qualifications.

Use one dedicated clean POSIX shell for these blocks and stop on any unexpected nonzero exit. Choose a full reviewed source revision, not an uncommitted tree or someone else's build outputs. If working from an existing checkout, use a separate clean clone, never reset or remove another contributor's uncommitted changes.

```sh
set -eu
: "${approved_revision:?Set the full reviewed source revision first}"
git clone https://github.com/Astraive/Solace.git
cd Solace
git switch --detach "$approved_revision"
test "$(git rev-parse HEAD)" = "$approved_revision"
test -z "$(git status --porcelain=v1 --untracked-files=all)"
git rev-parse 'HEAD^{tree}'
base="$(mktemp -d)"
sha256sum Cargo.toml Cargo.lock package.json bun.lock rust-toolchain.toml > "$base/source-inputs.before"
```

Keep the temporary parent and its receipt children outside the checkout. No Solace account, private registry configuration, developer credentials, global Git configuration changes, deployment or package publication is needed. Internet access to the reviewed public release/package registries is needed for a cold seed. Do not use a higher-privilege container, omitted sandbox or different architecture to force a match.

## Provision exact tooling

| Tool | Pinned and checked identity |
| --- | --- |
| Bun | `package.json` declares `bun@1.5.0`; the selected Linux build has revision `1.5.0+9749a871a`. It is the only workspace package manager. |
| Rust/Cargo | `rust-toolchain.toml` pins 1.101.0 with rustfmt and Clippy; the native edition/target remain those of the actual workspace. |
| Browser binding build | `wasm32-unknown-unknown` matching installed Rust standard-library file inventory, locked wasm-bindgen Rust crate **0.2.131**, matching CLI 0.2.131, release profile and exact web generator flags. |
| Runtime harness | Actual browser product/version/executable identity and driver version when executing a browser. Provisioned build tools do **not** install or qualify a browser runtime. |

The native and browser receipts also record the observed linker identity; this is not a fully pinned OS dependency closure. The [provisioner](../../scripts/provision-verification-toolchain.py) checks each original tool archive's pinned size and SHA-256, then installed binaries. The source pin manifest records reviewed official release/signature provenance for Bun/Rust and published checksum for wasm-bindgen (not a new signature assertion). It does not change global defaults or rely on whichever compiler happens to be on PATH. An optional `--archive-cache /absolute/verified-archive-directory` supplies immutable previously obtained tool archives; every archive is still rehashed. It is not a dependency-cache shortcut.

Provision all three build-tool sets together into one absent child:

```sh
python3 scripts/provision-verification-toolchain.py --scope browser --output "$base/tools"
BUN="$base/tools/bun/bin/bun"
RUST_BIN="$base/tools/rust/bin"
WASM_BINDGEN="$base/tools/wasm-bindgen/bin/wasm-bindgen"
"$BUN" --version
"$BUN" --revision
"$RUST_BIN/rustc" -Vv
"$RUST_BIN/cargo" -Vv
"$WASM_BINDGEN" --version
PATH="$base/tools/bun/bin:/usr/bin:/bin" "$BUN" scripts/check-bun-workspace.ts
```

Use `--scope bun` for the Bun-only lane or `--scope cargo` for native-only tooling when running just that lane. The browser scope includes the other two tools. Verify `toolchain-receipt.json` in the tool directory. A failed archive, exact tool identity or unavailable target is not a successful provision. In a rustup-managed development shell, verify the active toolchain before ordinary development commands; the pinned lane uses its own real standalone binaries and no ambient rustup proxy.

## Reproduce the locked verification lanes

The root Bun workspace uses one tracked `bun.lock` and `packages/*` / `apps/*` real manifests. Cargo uses the root `Cargo.lock` and the actual admitted Rust workspace members. Planned or README-only directories are not members. Do not use npm, pnpm, Yarn or another lockfile in this repository, or fix a failed check by regenerating a lock.

Run the static receipt-validator controls separately, then each cold lane from the source root:

```sh
python3 scripts/test-locked-verification.py crates/solace-wasm/browser/bootstrap-contract.json
python3 scripts/run-locked-verification.py --repo "$PWD" \
  --lane bun --tools-dir "$base/tools" --receipt-dir "$base/bun"
python3 scripts/run-locked-verification.py --repo "$PWD" \
  --lane native --tools-dir "$base/tools" --receipt-dir "$base/native"
python3 scripts/run-locked-verification.py --repo "$PWD" \
  --lane browser --tools-dir "$base/tools" --receipt-dir "$base/browser"
```

Each new lane creates its own clean detached clone and empty dependency cache; previous compile output, dependency seeds, credentials and user registry configurations are not reused. Read its `lane-receipt.json`, `scoped/preflight-summary.json` and actual step logs. Exact source/tree, root manifests and locks, local Git configuration, toolchain, command exit, source preservation, and observed artifact roles must agree.

| Lane | What the actual commands check |
| --- | --- |
| Bun | Cold `bun install --frozen-lockfile --ignore-scripts`, a deliberately drifted disposable manifest refused with lock unchanged, strict test-kit project types, checked test-kit tests, editor receipt-validator tests, then independent copied-seed offline frozen install, root `bun run check` and `bun run test:bootstrap`. Test counts are actual observations, not a package or app release. |
| Native | Cold `cargo fetch --locked`, all registry archives checked against Cargo.lock, a deliberately drifted disposable manifest refused by `cargo metadata --locked --offline`, real locked offline workspace debug build, fmt, strict all-target Clippy, full debug and optimized workspace tests, locked metadata, manifest graph, and repository checks. Actual test executable bytes and profile observations are separate. |
| Browser artifact | Its own cold locked archive seed and lock-drift refusal, then the actual narrow default bootstrap build using `cargo build --locked --offline --release --target wasm32-unknown-unknown -p solace-wasm --jobs 2`, `wasm-bindgen --target web --out-name solace_wasm` with exact input/output paths, and independent approved-record artifact verification. It emits six distribution roles, the manifest and raw Rust WASM. Browser runtime status remains **Not run**. |

Default native means both full test profiles. If this local verification host is interrupted by a full debug suite, document the interruption separately; to check an explicitly narrower local replay use a freshly named receipt child:

```sh
python3 scripts/run-locked-verification.py --repo "$PWD" \
  --lane native --native-profile release --tools-dir "$base/tools" \
  --receipt-dir "$base/native-release"
```

That records a real workspace debug **build**, the named actual debug `solace-wasm/build_and_load`, `solace-wasm/handles`, and `solace-codec/opaque_extensions` tests, and full optimized workspace tests. It does not pass the unexecuted full debug suite or satisfy the default both-profile workflow requirement. Never relabel a narrower result.

For contributor troubleshooting, the following focused native setup checks reproduce the same pinned locked build inputs, graph, style, and named debug tests without attempting the entire verification lane. This is **not** a full native lane receipt, not a full debug or optimized suite, and cannot replace REL-002's independent full-profile evidence. Start with a new external cache and target directory; the locked fetch is the only networked step.

```sh
(
  set -eu
  PATH="$RUST_BIN:/usr/bin:/bin"
  CARGO_HOME="$base/native-focus-cache"
  CARGO_TARGET_DIR="$base/native-focus-target"
  export PATH CARGO_HOME CARGO_TARGET_DIR
  test ! -e "$CARGO_HOME"
  test ! -e "$CARGO_TARGET_DIR"
  mkdir "$CARGO_HOME"
  cargo fetch --locked
  cargo build --workspace --locked --offline --jobs 2
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked --offline --jobs 2 -- -D warnings
  cargo test -p solace-wasm --test build_and_load --locked --offline --jobs 2
  cargo test -p solace-wasm --test handles --locked --offline --jobs 2
  cargo test -p solace-codec --test opaque_extensions --locked --offline --jobs 2
  cargo metadata --no-deps --format-version 1 --locked --offline
  python3 scripts/check-workspace-boundaries.py
)
```

In a fresh shell with no user compiler/linker overrides (including `RUSTC` or `RUSTFLAGS`) or ambient `CARGO_*`, `RUSTUP_*`, `BUN_*` or `GIT_*` configuration overrides, these are diagnostic commands against the clean checkout. The full REL lane is preferred for audited clean source, actual registry archive identities and intentional frozen/locked metadata-drift refusal; focused commands alone do not provide that entire admission chain.

## Hooks, actual browser and parity are distinct checks

The [optional repository-local hooks](../../.githooks/README.md) and their disposable fixture suite check commit policy and staged integrity without changing global Git settings. Run their independent fixture suite from the clean source root:

```sh
PATH="$base/tools/bun/bin:/usr/bin:/bin" "$BUN" run check:hooks
```

A hooks Pass is not a Cargo/Bun workspace build, browser/host/IME/accessibility check, or product readiness.

The artifact lane above builds the narrow WASM-003 bootstrap, whose [artifact contract](../../crates/solace-wasm/browser/bootstrap-contract.json) is explicitly distinguished from the full bridge. Verify its emitted distribution using the accepted independent verifier if reviewing a separately transferred pair. Keep the original producer receipt, approved expected record, exact manifest and all eight recorded artifact roles. Do not construct an expected record from untrusted artifact bytes yourself and call that approval.

For an actual browser-run receipt, the same clean source commit as the pair, independent approved record and the exact admitted browser executable/harness are required. The accepted bootstrap harness expects Chromium headless shell build 156.0.8078.159 (exact reviewed executable SHA-256 in the runner) and Playwright 1.62.0 as the test harness, not as the browser identity. Obtain and verify that actual local executable independently; do not use a similarly numbered channel or other binary. If unavailable, leave runtime Not run. The harness requires its real browser sandbox; never disable it.

The independently tested Linux amd64 candidate came from the signed [Debian trixie-security](https://security.debian.org/debian-security/) package index: `chromium-headless-shell` and `chromium-common` version `156.0.8078.159-1~deb13u1`, package SHA-256 `496deb568e17afb86ffa43f3e248c8f8cd9dc36fad20a48d47a3c520e0d78733` and `7264f9917907ecb3494f75d4a1b854afe53e5c2727c39dcab7aefa1c8ab6e780` respectively. Verify the signed package index and package bytes before extracting/installing into the reviewed host; the producer's tool provisioner does not install these packages. The runner independently checks the actual headless executable SHA-256 `fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11` and actual running version. Compatible runtime libraries and sandbox capability are also required. If the exact package or harness is no longer available, report unavailable rather than substituting the current Debian package or treating the older observed version as a supported release.

```sh
# BROWSER_EXECUTABLE must be the approved genuine executable (absolute path).
artifact="$base/browser/scoped/browser-build"
python3 tests/browser/wasm/run-bootstrap-browser.py \
  --scope wasm003-bootstrap-v1 \
  --artifact-root "$artifact/dist" \
  --approved-record "$artifact/approved-build-candidate.json" \
  --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$base/bootstrap-runtime"
```

This optional named bootstrap runtime fixture checks known portable open/read/cleanup and artifact refusal controls, not the SDK, editor, full ABI, selection, dispatch, history, DOM, IME or devices. Product parity uses the actual admitted same-semantic-case native and browser artifacts and actual cross-target comparison receipts under the [QA target matrix](../quality/target-matrix.md). The [cross-target replay](https://github.com/Astraive/Solace/issues/136) and [independent parity reconciliation](https://github.com/Astraive/Solace/issues/137) own that qualification; these setup commands do not execute those suites. Do not claim parity from independent build receipts or a known-document bootstrap run. The independently versioned WASM-004 handle-only profile is not an alternate way to pass the ABI1 default lane; the REL-002 verifier refuses that otherwise coherent ABI2 scope. Its separate lifecycle contract and actual runtime qualification remain distinct from full bridge parity.

The reviewed [CI workflow](../../.github/workflows/verify.yml) has distinct pinned read-only Bun/native/browser-artifact lanes and runs the default native both-profile case, not the narrower local fallback. The dated [REL-002 local receipt record](../release/evidence/rel-002/README.md) shows separately attributed actual selected-lane observations. Hosted execution needs an actual workflow/job receipt on its runner/tool identities. A local reproduction does not mean a hosted CI run occurred.

## Negative setup checks and safe correction

Test the version guard without installing dependencies under the wrong runtime: use an independently checksum/signature-verified adjacent Bun executable in a disposable clean clone of the exact source. Record its actual version and the read-only checker exit/diagnostic, then correct by selecting the pinned executable. Never run an unlocked install.

```sh
# WRONG_BUN points to the separately verified incompatible executable.
if "$WRONG_BUN" scripts/check-bun-workspace.ts; then
  echo "unexpected wrong-version acceptance" >&2
  exit 1
else
  status=$?
  test "$status" -eq 1
fi
PATH="$base/tools/bun/bin:/usr/bin:/bin" "$BUN" scripts/check-bun-workspace.ts
```

The expected failure is `Bun pin mismatch: use the exact version declared in packageManager.`, not a generic process error. Compare lock and manifest hashes before/after; the safe correction is the exact pinned binary. A mismatch does not justify modifying `packageManager` or generating another lock.

When the browser generator/target is unavailable, report the actual scope that cannot run. To check the missing generator boundary without modifying the installed tool or original source, omit the explicit generator from the already verified dependency seed in a new scoped output. The direct scoped preflight also refuses ambient overrides, even an inherited `GIT_PAGER`, before checking tools. Its `ambient-overrides` diagnostic lists variable names, not values. Correct that condition by starting a clean dedicated invocation with the approved tool paths, never by disabling the guard:

```sh
mkdir "$base/clean-preflight-home"
if env -i PATH=/usr/bin:/bin HOME="$base/clean-preflight-home" \
  LANG=C.UTF-8 PYTHONDONTWRITEBYTECODE=1 \
  python3 scripts/run-scoped-preflight.py --scope browser \
  --receipt-dir "$base/missing-generator" \
  --toolchain-dir "$RUST_BIN" \
  --cargo-cache-dir "$base/browser/dependency-cache" \
  --bun-bin "$BUN"; then
  echo "unexpected missing-generator acceptance" >&2
  exit 1
else
  status=$?
  test "$status" -eq 4
fi
```

Check the actual row says Not run, no artifacts and no builder child. The correction is to select the exact Cargo-resolved generator/target from the verified provisioning procedure, not a different architecture, old distribution or mock. In the complete cold lane a missing prerequisite/failed provision is not Pass, and a wrong present tool is a failure, not automatically Not run. The deliberately changed manifest in each normal lane separately proves real frozen/locked refusal without updating the original lock.

| Symptom | Action |
| --- | --- |
| Wrong Bun | Select the verified pinned revision directly; never edit the manifest to match the installed executable. |
| Rust/component/target mismatch | Provision the exact Rust and target standard library; do not silently retarget or use a rustup proxy from elsewhere. |
| Frozen or locked dependency failure | Inspect exact lock and source identity; fetch the approved locked dependencies. Intentional dependency changes are separate reviewed source/lock changes. |
| Missing/mismatched binding generator or host compiler | Correct the verified candidate/tool and rerun into a fresh child. A different build identity cannot qualify the expected pair. |
| Browser absent/mismatched or artifact refusal | Record Not run or the actual failure as defined by the runner. Obtain the verified genuine runtime and matching pair; do not disable sandbox, simulate or promote compile evidence. |

## Check preservation and retain the receipt

```sh
sha256sum --check "$base/source-inputs.before"
test "$(git rev-parse HEAD)" = "$approved_revision"
test -z "$(git status --porcelain=v1 --untracked-files=all)"
git diff --check
```

Record actual guide/source commit and tree, host/native target and selected profile, tools and receipt digests, each actual command/exit/test observation, before/after source/lock/config identity, artifact roles and any runtime Not run, and wrong-tool/missing-target negative. See [verification receipts](../project/management/delivery/verification-receipts.md). Keep actual detailed local logs, but publish sanitized evidence with no private paths, credentials, machine identifiers or real user documents.

The dated independent clean-setup replay and its limits are tracked on [DOC-002](https://github.com/Astraive/Solace/issues/129). Refer to the actual measured source/guide revision and receipt rather than treating a later merge, local build, or the commands themselves as additional evidence.
