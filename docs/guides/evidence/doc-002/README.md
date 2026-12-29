# DOC-002 contributor setup replay

Observed December 29, 2026 on the reviewed Linux amd64 Debian 13 host.

[Replay receipt](replay-v1.json) records the actual independent clean checkout
of the guide source, newly provisioned verified tool bytes and independent
cold dependency seeds. The evaluated local guide commit was
`ac58e57f19ed9b735f78b79a51515c49cd1eb4ce`, tree
`489872b110202c2d24b5002e5ee841cc48f85b16`. The five tracked root inputs
and original local Git configuration were unchanged. The final documented
clean-shell correction is a distinct docs-only commit
`bb3ee1130cd7ffb6e8e530d2f9d50fbbc1397bfc`; its exact corrected command
was independently replayed in a separate clean checkout.

| Selected actual setup check | Result |
| --- | --- |
| Pinned tools and cold Bun lane | 8 exact tool archives, 9 installed binaries, 54 WASM target library files; checked 57 package + 16 editor receipt + 15 root bootstrap tests |
| Focused native cold setup | Locked fetch of 12 exact archives, real workspace build with 4 recorded library files, fmt, strict Clippy, named debug build-and-load 3/3, handles 3/3, opaque extensions 7/7, metadata and graph |
| Default ABI 1 browser artifact | Independent cold locked build, 8 actual artifact roles, exact pair and manifest verification; runtime Not run in the artifact lane |
| Optional actual ABI 1 browser runtime | Separate sandboxed Chromium 156.0.8078.159 / Playwright 1.62.0, actual 11/11 bootstrap cases with exact known document reads, disposal/refusals, local requests |
| Distinct controls | Hooks 19/19, synthetic receipt admission 5/5, signed adjacent Bun 1.4.5 actual refusal exit 1 and pinned Bun 1.5.0 actual correction exit 0; deliberate Bun and Cargo drift refused with unchanged lock |
| Unavailable prerequisite | An initial inherited-shell `GIT_PAGER` was refused as `ambient-overrides` (exit 2, not a missing-generator result). Explicit clean invocation then returned exit 4 / Not run for the omitted generator with no steps, artifacts or builder. Final corrected guide source independently reproduced that outcome. |

The selected independent native setup did not execute either complete native
test profile. The separately accepted [REL-002 evidence](../../../release/evidence/rel-002/README.md)
contains the actual owner full optimized 311/311 across 44 suites, and
explicitly leaves full native debug Not run. None of those earlier owner
observations is relabeled as an independent DOC-002 full-suite replay.

The historical REL-002 local evidence recorded hosted CI as Not run at its
measurement time. Subsequently, the actual
[PR verification run](https://github.com/Astraive/Solace/actions/runs/52442168721)
and [main push run](https://github.com/Astraive/Solace/actions/runs/52442211653)
both completed **Fail** in all three hosted lanes at the fresh-toolchain and
cold-verification step, after successful checkout and host utilities.
See the [observed failure follow-up](https://github.com/Astraive/Solace/pull/902#issuecomment-8173200118).
This local guide replay does not diagnose the hosted failure or qualify
those hosted lanes.

The local receipt records actual scopes, source/guide hashes, step and
artifact digests, and explicit unexecuted modalities. Raw local paths, logs
with machine paths, binary distributions or private data are not published.
The real optional known-bootstrap runtime result is not full bridge editing,
native/browser parity, hosted CI, device, release or deployment evidence.
