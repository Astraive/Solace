# Native target and qualification matrix

**Status: planned targets; none is verified or supported yet.**
This matrix is part of [NAT-001](https://github.com/Astraive/Solace/issues/48)
and the [native ABI contract](native-abi.md). Apply the
[QA-001 target matrix](https://github.com/Astraive/Solace/blob/e46bedf53cbe52f81876d3efbd4ea7228ddca276/docs/quality/target-matrix.md)
for evidence modality and review. The existence of a vendor or Rust
target triple establishes only a possible build input, not a Solace
artifact, ABI proof, physical-device observation or supported platform.

## Intended initial 64-bit targets

| Platform class and Rust target | Distribution/actual run modality | Planned scope | Present run evidence |
| --- | --- | --- | --- |
| iOS/iPadOS arm64, `aarch64-apple-ios` | Device-target native binary and Swift consumer; release build on named physical arm64 iPhone/iPad | Required candidate; select device models and deployment target before qualification | Not run: no device-target artifact, app or physical-device receipt |
| iOS Simulator arm64, `aarch64-apple-ios-sim` | Separate simulator slice and Apple Silicon host/iOS simulator runtime | Planned simulator-only smoke and diagnostics; never a physical row | Not run: no simulator artifact or execution |
| Android ARM64, `aarch64-linux-android`, Android ABI `arm64-v8a` | Device-target native library and Kotlin/JNI consumer; release build on named physical arm64 Android device | Required candidate; select API floor and device/OS profile before qualification | Not run: no packaged library, app or physical-device receipt |
| Android x86-64, `x86_64-linux-android`, Android ABI `x86_64` | Emulator-target library and named x86-64 Android emulator image | Planned emulator-only smoke and diagnostics; an arm64 emulator can be reviewed as a separate supplemental row | Not run: no emulator artifact or execution |

Keep the OS version/API floor, minimum device capability, installed base
architectures, compiler/runtime versions, Expo/React Native and platform
bridge versions unresolved until exact toolchain and packaging proposals
are reviewed. The chosen 64-bit physical scope is not an iOS/iPadOS or
Android OS-version guarantee. No version floor follows from a developer
machine, an upstream compiler's target tier, or a simulator image.

## Explicit exclusions from the initial scope

| Mode/architecture | Disposition |
| --- | --- |
| iOS x86-64 Intel-host simulator (`x86_64-apple-ios`) | Excluded from initial planned artifacts pending reviewed demand and separate simulator build evidence. |
| Legacy 32-bit Apple targets and non-iOS Apple platforms, including Mac Catalyst | Excluded; different platform/width or host scope requires a reviewed ABI and packaging decision. |
| Android physical x86-64 | Excluded from physical-device support scope. An approved emulator result for that ABI proves emulator behavior only. |
| Android 32-bit `armeabi-v7a`, 32-bit x86 and unqualified other ABIs (including RISC-V) | Excluded from initial 64-bit native scope pending explicit support and ABI review; no fallback to another ABI. |
| Desktop browser viewport, mocked bridge, host-only Rust process, standalone WebView/WASM | Excluded as **mobile native evidence**. These may have separate planned gates; no one is an iOS/Android native target. |

Exclusion is a scope decision, not a Pass. Until actual execution, a
test against a missing/unavailable target remains Not run; a reviewed
exclusion may be Not applicable for a narrowed gate only with explicit
rationale. Do not remove a mandatory physical row or treat it as
qualified because another environment passes.

## Packaging and evidence identities

- Apple: produce independently identified device and simulator artifacts
  with matching C headers/module metadata, planned as appropriately
  separated XCFramework slices. Verify the selected binary platform
  as well as architecture, ABI/header digest and supported deployment
  target. An arm64 simulator slice is not a device slice even when the
  architecture string matches. Exact Xcode/SDK, Rust and Swift toolchain,
  build settings, signing/deployment requirements and minimum OS floors
  must be pinned by [NAT-010](https://github.com/Astraive/Solace/issues/269).
- Android: identify each candidate library's ABI and API constraints,
  package the exact `arm64-v8a` or supplemental `x86_64` variant with its
  ABI-matched native glue, and verify the actual loaded artifact digest,
  header/symbol version, NDK/toolchain, Gradle/JDK and selected app/runtime.
  Record alignment/page-size and linker requirements for the approved
  platform version in [NAT-011](https://github.com/Astraive/Solace/issues/272).
  Missing or wrong ABI is a controlled unavailable target, not permission
  to load a different slice.
- Both: record source commit, tool and lock identities, exact candidate
  artifact/header/bridge hashes, ABI major/minor negotiation and codec/
  validation/segmentation profile, exact build mode, actual hardware model
  class and OS build or simulator/emulator image, runtime environment,
  fixture identity/procedure, expected and observed outcomes. Avoid unique
  serials/device IDs or private account context. Record header layout checks,
  symbol availability and clean Swift/Kotlin consumer linking separately
  from executing the loaded native interface.

Primary target references:
[Rust Apple iOS targets](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html),
[Rust Android targets](https://doc.rust-lang.org/rustc/platform-support/android.html),
[Apple XCFramework packaging](https://developer.apple.com/documentation/xcode/creating-a-multiplatform-binary-framework-bundle),
and [Android NDK ABI definitions](https://developer.android.com/ndk/guides/abis).
These name architecture/platform distinctions; Solace's own artifact and
runtime qualification cannot be outsourced to their documentation.

## Required observations and review roles

| Criterion | Required execution modality | Evidence owner (independent role) |
| --- | --- | --- |
| Candidate C width, alignment, symbols, versions and header/library agreement | Exact built device/simulator variant, compiler/header checks and clean language consumer linkage; label build-only evidence | Native ABI reviewer |
| Open/edit/snapshot/close; incompatible ABI, invalid token and buffer ownership contrasts | Actual loaded device-target ABI on each required physical target, plus separate host-native tests and supplemental simulator runs | Native runtime/parity reviewer |
| Canonical edit and rejected edit, Unicode UTF-16/byte conversion, disposal and late result safety | Same pinned semantic fixture and revision checks through Swift/iOS and Kotlin/Android release path on named physical devices; compare core results | Native input and lifecycle reviewer |
| Software keyboard, typing/composition, focus/selection, scrolling and accessibility on native surface | Actual release app and physical-device input/assistive setup per QA-001 S3.1/S3.2; ABI-only tests do not qualify rendered behavior | Platform UI/accessibility reviewer |
| Performance claims, if later made | Matched named real hardware, build mode, refresh rate, workload and approved method; no emulator or host-only timing credited | Performance reviewer |

An independent qualified reviewer evaluates each actual criterion × target
configuration and the project owner records scoped gate decisions. A later
build or runtime Pass can apply only to its named identity and observed
criterion. Physical targets unavailable at the review hold that required
scope; new unapproved target combinations remain excluded or held.

**Contrast:** A correct arm64 Apple Silicon simulator smoke with
`aarch64-apple-ios-sim` is still simulator-only. It does not fill a
missing physical `aarch64-apple-ios` row, even with matching ABI header,
fixture and native text output. Keep the real iOS row Not run and S3
held for that scope until the exact device release artifact is exercised.
Likewise an Android x86-64 emulator or browser phone viewport cannot
qualify the required arm64 physical Android path. No target has a build,
runtime, screen-reader or benchmark receipt in this design.

Retain the reviewed artifact/target split, missing-target condition and
negative contrast. This does not deliver a binary, choose release/OS
floor, qualify an architecture or authorize a platform release.
