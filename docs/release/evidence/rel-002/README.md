# REL-002 local verification evidence

Observed on December 29, 2026, using an isolated Linux amd64 Debian 13
worker (kernel 6.18.64, Python 3.12.16, Git 2.47.3), not a hosted CI job.
The exact evaluated local commit was
`43db7e7a845b3ce408515d31815e955e71eb5d03`, tree
`8a21af7410773ac68942d36c78edf96e93b63a54`, based on the accepted #130
normal merge `0c6bbdf7c6214aa923708279d11c6623001fecda`. The subsequent
evidence-only change does not change the evaluated scripts, workflow,
manifests, locks, engine or fixture bytes. The pull request records the
matching published topic tree; local and hosted commit identities need
not be the same.

[Manifest](manifest.json) binds the exact sanitized lane and observed tool
receipts to the evaluated source tree, lockfiles, manifests, Rust
configuration and both verification procedure hashes. Receipts contain
actual observations and exact original relative log and artifact paths,
sizes and SHA-256, not raw logs with machine-specific paths and not
published binary distributions.

| Actual local scope | Observed result | Receipt |
| --- | --- | --- |
| Bun cold frozen install, strict package types/test execution, root editor receipt tests, FND-006 | 57/57 checked package tests, 16/16 editor receipt tests, 15/15 bootstrap tests; frozen drift exit 1 | [Bun](bun-lane-receipt.json) |
| Native cold locked fetch and debug workspace build, named debug tests, selected full optimized FND-006 | Six workspace debug compiler artifacts; 3/3 build-and-load + 3/3 handles + 7/7 opaque-extension named debug tests; 311/311 optimized tests across 44 suites, zero failures and ignores, 49 scoped actual compiler artifacts; locked drift exit 101 | [Native](native-lane-receipt.json) |
| Browser cold locked fetch and actual default ABI 1 WASM003 bootstrap artifact build | Eight actual exact artifact roles, producer/independent verification and pair/manifest checks; locked drift exit 101; browser runtime Not run | [Browser](browser-lane-receipt.json) |

All three started from independent empty dependency caches and retained
exact committed source, both locks and original local Git configuration.
The actual isolated installed tool prefix was provisioned from explicitly
authorized exact immutable tool archive bytes; the [tool receipt](toolchain-receipt.json)
records eight actual archives and nine verified installed binaries. No
dependency-cache hit or previously compiled output was used. The Bun seed
and separately copied scoped input had the exact independently verified
cache identity (1,591 files and links). Each Cargo lane's 12 downloaded
registry archives matched the locked checksums, and its scoped producer or
native receipt matched that exact archive list. The two compiler invocation
names refer to one actual binary; linker identity is observed, not a
claim of a fully pinned operating-system closure.

The native workflow default remains both full profiles. Due to prior
interrupted long full-debug checks, the actual local replay expressly used
`--native-profile release`: full workspace debug tests are **Not run**
(not selected); the real debug workspace build and 13 named debug tests
are separately recorded. The selected full optimized workspace suite
passed. It is not a full default-CI receipt.

The browser receipt is an actual compile-only build of
`wasm003-bootstrap-v1`, not the separate ABI 2 handle profile or a browser
load. Actual generated module: 319,033 bytes, SHA-256
`c1278289622c86b3a3a70dac749f353871c83ee47d828a1bd0dfd929d2896d72`.
Actual build pair
`f60f5ee3e2ed40894be7fe3b8a7efc77ab73ee02d3251e1b5501dc9d6d176fca`,
actual manifest
`7958d79410ce90c08b2b141b6f49dab347b7be883aec718b637bb3903684a192`.
The verifier independently read all declared artifact bytes, canonical
manifest and approved record, exact projected/original producer receipt,
both build logs and the independent byte-verifier receipt. The coherent
alternate ABI 2 synthetic contrast was explicitly refused `manifest-scope`,
not treated as a substitute. The five synthetic receipt tests were
admission calibration only, not product runtime evidence.

## Drift contrast

The disposable Bun manifest removes only the locked `@types/bun`
dependency. Observed diagnostic excerpt:

```text
error: lockfile had changes, but lockfile is frozen
note: dependencies in package.json changed since bun.lock was saved: @types/bun was removed
```

Each separate disposable Cargo manifest removes the core Unicode dependency.
Observed diagnostic excerpt, with the private absolute checkout path omitted:

```text
error: cannot update the lock file [disposable checkout]/Cargo.lock because --locked was passed to prevent this
```

Each negative path records an expected refusal, unchanged committed lock
and an empty admitted artifact path list before legitimate clean verification.
It is not a release or a lock repair recipe. Raw log hashes and sizes remain
in the corresponding exact lane receipt. Independent source and receipt
audits verified the actual named command observations and artifact identities.

Local elapsed wall times were Bun 22 s, native 135 s and browser artifact
48 s; these overlapping host observations are not product performance
comparisons. Hosted CI, browser runtime, deployment and publishing in
this REL-002 evidence are all **Not run**.
