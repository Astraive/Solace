# Mobile host verification and target matrix

**Status: proposed criterion-by-target plan.** This implements the
design evidence requirements of
[MOBILE-001](https://github.com/Astraive/Solace/issues/62), not product
tests or platform support. Use the
[mobile lifecycle contract](mobile-host-contract.md),
[native ABI target inventory](native-target-matrix.md),
[headless SDK session contract](adr/sdk-engine-boundary.md) and
[QA-001 target matrix](../quality/target-matrix.md). Every row below is
Not run; there is no installed/verified mobile editor or artifact.

## Release target classes

| Target class | Intended modality | Current state / exclusion |
| --- | --- | --- |
| iOS/iPadOS physical arm64, native device slice `aarch64-apple-ios` | Actual named iPhone/iPad running the release-mode app with compatible embedded native artifact and Swift text surface. | Planned required candidate, Not run. Device/OS floor, Swift/Xcode/SDK and exact RN/Expo build pins remain unresolved. |
| Android physical arm64, `aarch64-linux-android` / `arm64-v8a` | Actual named Android device running the release-mode app with matching Kotlin/JNI and Rust library. | Planned required candidate, Not run. Device/API floor, Android SDK/NDK/JDK/Gradle and RN/Expo build pins remain unresolved. |
| Apple Silicon iOS Simulator, `aarch64-apple-ios-sim` | Separate compiled simulator artifact and named simulator runtime. | Planned supplemental, Not run. Never physical iOS input/accessibility/performance evidence. |
| Android emulator x86-64, `x86_64-linux-android` / `x86_64` | Named emulator image with distinct matching library; any approved arm64 emulator listed separately. | Planned supplemental, Not run. Never physical Android evidence. |
| Host-only Rust/Swift/Kotlin tests, development builds, synthetic IME events or screenshots | Build/integration smoke or model/control review at their exact identity. | Supplemental, Not run for this design. No release-device or actual assistive/keyboard claim. |
| Desktop browser emulated mobile viewport, ordinary Expo Go without custom module, DOM/WebView/WASM substitute | Other modality or unavailable native artifact. | Excluded **as native editor qualification**. A screenshot cannot fill any required physical row. |

Inherit NAT-001's initial 64-bit exclusions (including unqualified
32-bit variants, physical x86-64 Android, Intel iOS simulator initial
scope and other Apple platforms). Other configurations can be proposed
with a reviewed scope/target decision. No silent downgrade to a
different slice, browser adapter or development-only target.

For each actual required device/configuration, prepare a separate
[verification receipt](../project/management/delivery/verification-receipts.md):
source commit; installed app, module and Rust ABI artifact/header
digests; exact Expo/RN/runtime and update identities; Rust and
platform toolchains; physical device model class and OS/API/build;
release build mode, display settings, actual keyboard/input method,
language/direction and accessibility configuration; SDK/NAT/codec/
validation/Unicode identities; pinned
[fixture](../quality/fixture-conventions.md), procedure and preconditions,
expected and actual observation, status, limitations and independent
reviewer. No unique device/account IDs or private document content.
Record compilation/link, simulator, development build and real release
observations separately. In particular, a real device running a debug
build is not a receipt for the release build.

## Planned observation ledger

Each template below expands into distinct rows for every approved
physical iOS and Android target (QA-001 S3.1/S3.2), with separate
supplemental simulator/emulator observations where applicable.
The named independent reviewer role is proposed; no approval
identity, fixture registration or actual receipt is asserted here.

| Criterion / procedure plan | Required observation (real release device unless stated) | Proposed independent review role |
| --- | --- | --- |
| MOB-P1 Artifact admission + incompatible control | Install compatible packaged native library; actual ABI/capability/module/runtime check opens fresh session. Attempt missing or mismatched artifact/profile/update variant; no editing session, data reset or JS/browser fallback, existing checkpoint preserved. Keep build/link evidence separate. | Native ABI reviewer |
| MOB-P2 Native keyboard and committed edit | On actual platform keyboard/input method, type, delete and commit text through native surface + SDK/native binding while offline. Exact canonical revision, compact changed IDs, displayed marks/text, selection and prior unaffected state match fixture. No full-document per-edit or controlled JS shadow model. | Native input and parity reviewer |
| MOB-P3 Unicode, touch selection and IME | Exercise combining mark, supplementary/ZWJ emoji, backward mixed-direction selection, cross-block selection and composition begin/update/commit/cancel on actual native widgets. Record exact endpoints, affinity, caret, focus, accepted-change/history outcomes; reject interior surrogate/stale coordinates. Provisional updates/cancel do not create committed edits. | Platform keyboard/selection reviewer |
| MOB-P4 Native focus/scroll/keyboard | Navigate to page, input focus with software keyboard, scroll and select, switch chrome/toolbar focus, navigate away/re-attach. Observe actual focus/keyboard state, retained visible caret/selection as declared, no unintended text/history mutation from focus only. Include keyboard alternative and viewport/orientation where approved. | Platform UI/input reviewer |
| MOB-P5 Accessibility and chrome | On iOS actual VoiceOver and on Android actual TalkBack, verify labels/roles/state and action access, navigation, selection/caret feedback, native focus and text scaling/high contrast per UI-001. Control disabled/read-only/destructive states have meaningful non-color cues and appropriate semantic protection. Distinguish actual assistive observation from accessibility markup or screenshot. | Accessibility reviewer |
| MOB-P6 Detach/reattach and stale response | Start valid edit, detach or stop while pending using a controlled barrier, and rebind/reopen. Verify old-generation events cannot repaint/modify replacement, SDK cleanup/close and output ownership settle, new ready projection/revision and explicit selection. Test missed change requiring resnapshot. | Native lifecycle/resource reviewer |
| MOB-P7 Suspension and recovery | Independently exercise app inactive/background/resume with process retained and cold relaunch after process loss, with pending edit before execution versus started, and uncommitted IME state. No replay of stale intent; capture authoritative retained session or a verified durable checkpoint under new lineage, acknowledge unknown outcome honestly. If no verified persistence capability exists, recovery beyond original source remains Not run/held, not asserted from an RN value. | Lifecycle/recovery reviewer |
| MOB-P8 Draft durability/refusal (conditional) | When a reviewed mobile persistence authority exists, capture accepted snapshot/opaque sidecar/asset closure, wait for its verified generation acknowledgement, test denied/unknown commit and restart or incompatible open without data loss. Memory working state stays distinct. | Storage/recovery reviewer |
| MOB-P9 Offline + chrome independence | Disable network/account/service in approved local fixture; navigate, edit/undo where supported and use toolbar through checked local session. Verify no login dependency or remote acknowledgement; host chrome and native projection share canonical engine without direct mutations. | SDK/native integration reviewer |
| MOB-P10 Interaction measurement (only if claiming performance) | Matching release-device keyboard/edit workloads, actual input-to-paint, frame and memory receipts separately from engine/bridge time, correctness and matched conditions per [QA-003](../quality/performance-protocol.md). Include actual refresh/power/thermal state and observed latency distribution. | Performance reviewer |

MOB-P8 cannot imply a shipped or durable mobile store from the proposed
desktop/browser/server datastore choices; select and qualify explicit
mobile persistence later. If mobility scope intentionally excludes
durable draft recovery, record that approved exclusion and do not offer
the recovery promise. All other required rows remain held until exact
target selection and observations. Independent review and project
owner disposition are separate from build, scope design or issue merge.

## Controls and missing evidence

1. Review the mixed-text native edit, selection, detach/reload reference
   in the [mobile host contract](mobile-host-contract.md). Compare only
   exact revision/context; no screen repaint alone qualifies the edit.
2. Review an incompatible native artifact or update: even if the RN
   shell renders its menus, the native editor is unavailable until a
   matching artifact/profiles are checked. Preserve data. An ordinary
   Expo Go run, JS-only demonstration or signed app binary alone does
   not show the injected native editor.
3. Review the deliberately invalid design of one controlled JavaScript
   input per block and desktop phone-size viewport image. Reject as
   architecture and modality substitution; it lacks the native session/
   widget/engine path and physical IME/keyboard/assistive/resume proof.
4. A successful arm64 Simulator or x86-64 emulator cannot fill a
   missing real-device row. Keep physical required row Not run and
   hold S3 for that scope. A denied or unavailable store likewise
   cannot prove restart persistence. Review a narrowed support claim
   explicitly instead of converting missing evidence into Pass.

Record actual candidate artifact versions and hardware/OS before
execution. Target-specific typed implementation, platform qualification,
APK/IPA distribution and any release claim require later evidence and
authorizations. This matrix contains no executed receipt.
