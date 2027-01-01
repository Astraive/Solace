# INT-006: additional framework adapter decision

**Status: optional S5 design decision, not a supported integration or
implementation.** Track [INT-006](https://github.com/Astraive/Solace/issues/74).
The hard prerequisites [SDK-001](https://github.com/Astraive/Solace/issues/58)
and [DOM-001](https://github.com/Astraive/Solace/issues/59) are both
closed/completed at the reviewed repository basis. The downstream
[INT-012](https://github.com/Astraive/Solace/issues/430) remains separately
qualified. No optional framework is installed, compiled or executed by
this decision; no dependency, package member, export, lock, license,
runtime, target or publication change is made. Actual optional-framework
target rows are **Not run**, and the supported set for this evaluation is
empty.

## Decision and implementation boundary

Defer all three optional adapter implementations. Preserve the vanilla
DOM path and its existing React lifecycle consumer as the initial
direction. If a separately authorized extra adapter is worth evaluating,
compare the smallest Vue, Svelte and Solid host lifecycle wrappers over
the **same independently admitted** SDK and DOM package contracts. Start
with a narrow, framework-owned outer container, not a new editing engine,
editor component library, server, workspace integration or another
mandatory layer. A host that only needs an editor can continue using the
accepted SDK/DOM architecture without any of these dependencies.

The [SDK/adapter graph](../architecture/sdk-and-adapters.md),
[SDK-001 authority](../architecture/adr/sdk-engine-boundary.md),
[DOM input authority](../architecture/adr/dom-input-contract.md) and
[workspace allowlist](../architecture/decisions/workspace-boundaries.md)
remain unchanged. The [composed editor](../architecture/adr/composed-editor-boundary.md)
is initially a different React composition boundary, not a package that
Vue/Svelte/Solid must import. [Product vision](../product/vision.md)
explicitly defers additional adapters. The proposed
[layout](../architecture/monorepo-layout.md) does not include their
production members. If one is adopted later, owner approval of its
actual name, public exports, dependencies and graph amendment is required
before changing that baseline.

| Authority | Future optional wrapper responsibility | Explicit exclusion |
| --- | --- | --- |
| Host | Own a compatible, already-open SDK session and current permission, root and selection/focus policy; explicitly choose binding, disposal, persistence and optional services. | No authority inferred from component props, native editability, a document ID, access to a root or a framework event. |
| Framework | Create one connected caller container with inert outer status/chrome; manage attachment generation, permission prop changes, explicit lifecycle and current-only ready/error notifications. | Never own or patch editable children, independently store/edit content, create a model, synthesize a checked revision, select/start/close a host-owned engine, or attach hidden global editing listeners. |
| DOM adapter | Sole browser event/selection translation and checked input projection owner; subscribe to accepted SDK changes, reconcile affected nodes and hold on gaps, dirtiness or stale context. | No framework re-render of the owned editable subtree, no DOM text as authority, guessed semantic deletion/grapheme, blind retry or full document clone per ordinary edit. |
| SDK and injected binding/Rust core | SDK coordinates checked opaque session/lineage/revision, exact commands and observation. Core is authoritative model, logical selection rules, revisions and atomic transactions/history. | No parallel document engine in stores/signals; no framework dependency, private native handle, or service/persistence/agent requirement in the headless package. |

A prospective consumer graph is application -> optional framework host
wrapper -> separately admitted DOM and SDK public interfaces; the
application supplies the approved binding independently. Use public
exports only, with one resolved instance of each owning package. The
framework host's compiler/runtime is chosen by that external host.
No existing package acquires a reverse edge. No new actual graph edge is
approved here; this is an evaluation shape for the future review.

## Current accepted source is not an installed DOM distribution

Reviewed normal main `24fbca79ca15e1c5a5cf20c7e81b2ab162687786`
(tree `919fc27a7fc58392ab8a19f3f20a29eed5a1f8b0`).
The precise source pins at the end are immutable to this decision.

- The [SDK private manifest](../../packages/sdk/package.json) currently
  labels `solace-sdk@0.0.0`, `private: true`, named root ESM/declaration
  exports. The [root source entry](../../packages/sdk/src/index.ts) has
  checked session/command/change/selection interfaces; historical
  [checked-command package](../release/evidence/sdk-004/README.md) and
  [headless import](../release/evidence/sdk-010/README.md) receipts are
  scoped private local artifacts and exact named targets, not registry
  distribution. Framework wrappers must not deep-import SDK internals.
- The accepted `packages/dom` source has **no package.json** and no
  independently installed DOM public distribution. Inspect the
  [mount source](../../packages/dom/src/mount.ts) and
  [DOM-002 evidence](../../packages/dom/tests/evidence/mount/README.md).
  `mountDom(root, session, options)`, `DomAttachment.ready/state/context`,
  `setEditable`, `recover` and `dispose` describe a genuine source
  seam, not guaranteed public installed signatures. The current internal
  relative source imports are repository implementation details, not
  example import instructions. Public DOM package/name/peer/export
  admission and independent clean consumer proof are prerequisites to
  an installed optional adapter.
- Current DOM-002 is one caller-connected light-DOM container, one
  owned child, one exact supplied session and known nonempty unmarked
  paragraph. Default only trusted cancelable non-IME collapsed
  `insertText` with exact registered native range; initial read-only
  baseline. Later [DOM-003](../../packages/dom/tests/evidence/keyed/README.md)
  has an opt-in known keyed **read-only** projection with stable affected
  identities; [DOM-004](../../packages/dom/tests/evidence/selection/README.md)
  has explicit checked selection mapping for that read-only profile.
  [DOM-006](../../packages/dom/tests/evidence/beforeinput/README.md)
  has a distinct opt-in checked single-paragraph native selected
  replacement and backward deletion with exact actual target range.
  Do not combine these into general rich/multiblock editing, IME, paste,
  history or arbitrary engine support. The listed DOM recordings used
  finite original local injected checked SDK ports; they do not qualify
  an actual engine in any extra framework.
- [React lifecycle source](../../packages/react/src/editor-surface.tsx)
  illustrates the generation fence, current callbacks, `setEditable`
  without remount, cancellation of retired waiters and a same-session
  readiness-settlement barrier. Session or attachment-level label
  changes may require explicit remount; an unrelated outer chrome label
  change does not authorize recreation of the editable subtree.
  [React private SSR/hydration evidence](../../packages/react/tests/evidence/ssr-hydration/README.md)
  separately pins private React artifact, exact injected genuine ordinary
  WASM read-only attach, particular DOM source and React pair; it precedes
  later DOM changes. It is neither public standalone DOM package admission
  nor cross-framework editing/SSR/engine evidence. In particular, do not
  assume client hydration, IME or native accessibility for any new host.

Passing a source or private package receipt is not a release or permission
to copy/stabilize internal exports. Review the
[public surface](../release/public-surface.md),
[naming/rights decisions](../release/package-naming.md) and
[claim status](../standards/claim-status.md) independently.

## Dated official version and peer metadata

Official public npm registry `/latest` and corresponding exact version
endpoints were read 2027-01-01 UTC. The extent/digest table below pins
the returned **JSON metadata**, not downloaded, verified or installed
package archives. The candidate versions are observed current tags, not
Solace version floors, selected dependencies or compatibility results.
Absence of a peer/engine field on a particular manifest does not prove
zero runtime requirements. Distinguish framework package metadata, web
renderer peer, optional host compiler/toolchain and eventual Solace peer
policy.

| Candidate host runtime | Exact published manifest observations | Proposed host lifecycle review |
| --- | --- | --- |
| Vue | [vue@3.5.49](https://registry.npmjs.org/vue/3.5.49): optional `typescript: *` peer, no declared Node engine; five direct dependency pins at 3.5.49: `@vue/compiler-dom`, `@vue/compiler-sfc`, `@vue/runtime-dom`, `@vue/server-renderer`, `@vue/shared`. | [Composition lifecycle](https://vuejs.org/api/composition-api-lifecycle.html), [template refs](https://vuejs.org/guide/essentials/template-refs.html) and [SSR](https://vuejs.org/guide/scaling-up/ssr). Wait for actual connected client template ref in `onMounted`; use `onBeforeUnmount` to retire before DOM removal. |
| Svelte | [svelte@5.64.0](https://registry.npmjs.org/svelte/5.64.0): no declared peers; Node >=18; twelve listed direct dependencies (including compiler and utility modules). | [Svelte 5 lifecycle](https://svelte.dev/docs/svelte/lifecycle-hooks), [element binding](https://svelte.dev/docs/svelte/bind). `bind:this` and client `onMount` with synchronous return of cleanup; explicit cleanup/retirement independent of asynchronous readiness. |
| Solid | [solid-js@2.0.6](https://registry.npmjs.org/solid-js/2.0.6): no declared peers; Node >=22.12.0, direct `@solidjs/signals ^2.0.6`, `seroval ^1.8.0`, `seroval-plugins ^1.8.0`. Separate [@solidjs/web@2.0.6](https://registry.npmjs.org/@solidjs/web/2.0.6), peer `solid-js ^2.0.6`, Node >=22.12.0. | [Solid 2 onSettled](https://docs.solidjs.com/reference/solid-js/lifecycle-actions/on-settled/), [custom primitives](https://docs.solidjs.com/guides/custom-primitives/), [integration with non-Solid code](https://docs.solidjs.com/guides/integrate-non-solid-code/). Use actual 2.x owner-bound client settle and synchronous returned cleanup, not 1.x `onMount` patterns. |

Current official docs consulted in the same dated review describe the
major-version lifecycle semantics, not a runtime verification of the
above exact patch versions. Pin and check the actual installed API
and compiled target before adopting any wrapper.

### Host tooling contrast (desk only)

For a later matched external build, Vite is one comparable tool candidate,
not a replacement for the repository's pinned Bun/Cargo or lock authority.
The following **exact metadata compatibility checks** show that a common
candidate version is plausible at the declared semver level; they do not
establish a resolved graph, compatible compiler binaries, successful
type-check/build or a browser result.

| Prospective host build tool | Exact peer ranges and Node engine | Desk disposition |
| --- | --- | --- |
| [Vite 8.4.6](https://registry.npmjs.org/vite/8.4.6) | Node `^20.19.0 \|\| >=22.12.0`; optional peers include Node types and various build/style tooling, no automatic requirement to install every optional peer. | Common comparison candidate; pin actual build and transitive closure later. |
| [@vitejs/plugin-vue 6.1.2](https://registry.npmjs.org/@vitejs/plugin-vue/6.1.2) | `vue ^3.2.25 \|\| ^3.6.0-rc.15`; `vite ^5.0.0 \|\| ^6.0.0 \|\| ^7.0.0 \|\| ^8.0.0`; Node `^20.19.0 \|\| >=22.12.0`. | 3.5.49 and 8.4.6 fall within declared branches. Actual SFC transform/client/SSR output and peer identity still unverified. |
| [@sveltejs/vite-plugin-svelte 7.4.0](https://registry.npmjs.org/@sveltejs/vite-plugin-svelte/7.4.0) | `svelte ^5.46.4`; `vite ^8.0.0-beta.7 \|\| ^8.0.0`; Node `^20.19 \|\| ^22.12 \|\| >=24`. | 5.64.0 and 8.4.6 in declared ranges. Match compile/runtime and actual target; Svelte 4 lifecycle is not the 5 contract. |
| [@solidjs/vite-plugin 3.0.1](https://registry.npmjs.org/@solidjs/vite-plugin/3.0.1) | `solid-js ^2.0.0`, `@solidjs/web ^2.0.0`, `vite ^8.0.0 \|\| ^9.0.0`; Node >=22.12.0. Optional Babel/build/dev/test peers are not universal requirements. Direct `@solidjs/compiler ^2.0.0`, current [compiler 2.0.5](https://registry.npmjs.org/@solidjs/compiler/2.0.5) lists six platform-specific optional binaries/packages. | 2.0.6 core and web, 8.4.6 Vite are within declared peer branches; actual compiler platform and bundle evidence needed. Compiler/Rust implementation is build tooling, not a second Solace editing engine; do not ship it in editing runtime by default. |
| [vite-plugin-solid 2.11.17](https://registry.npmjs.org/vite-plugin-solid/2.11.17), negative contrast | `solid-js ^1.7.2`; Vite range covers 8, but this does not satisfy Solid 2.0.6 peer. | **Reject this combination / Hold**. No force install, peer override, silent 1.x downgrade or fallback to private internals. |

Solid 2 separates web renderer/JSX types from `solid-js`, as documented
in its [manual setup](https://docs.solidjs.com/getting-started/manual-setup/)
and [migration from Solid 1](https://docs.solidjs.com/migration/from-solid-1/):
an eventual client JSX build needs the exact web runtime and matching
compiler configuration. For Solid 2 the proposed type import source is
`@solidjs/web`; `solid-js/web` and former compiler plugin assumptions
are not a substitute. Avoid an unreviewed build dependency or platform
binary; use separately approved clean lock, scripts policy, SRI and
tool provenance. All three candidates' future exact SDK and DOM peers
are **undecided** until those independently admitted distribution
contracts exist. Do not assign an arbitrary "^0.0.0" or broad framework
major support range from this table.

| Metadata URL (exact pin) | Returned JSON bytes | SHA-256 |
| --- | ---: | --- |
| [vue/3.5.49](https://registry.npmjs.org/vue/3.5.49) | 3208 | `b02b35b9686b5d53d63ff8a5c6d95e0a0306de463a7823a7a05d25b8a209999d` |
| [svelte/5.64.0](https://registry.npmjs.org/svelte/5.64.0) | 6838 | `6c52a3ab4a6845de5e23dd9d59c7f9b57f4e7eed5a235621df1abd8105f8935c` |
| [solid-js/2.0.6](https://registry.npmjs.org/solid-js/2.0.6) | 4197 | `769d2e2f1f66340956830b104b83a03086e6a2e3ed59293562f0bb61b22f0386` |
| [@solidjs/web/2.0.6](https://registry.npmjs.org/@solidjs/web/2.0.6) | 11577 | `afa5333f94f03493db16a55af273d6ee9066aac5fc35438696b2e7fb0a7f3da6` |
| [Vite/8.4.6](https://registry.npmjs.org/vite/8.4.6) | 5326 | `7efb2935387522a28e50459f32cec567ce686544981849af0bdbd8881e10d4c7` |
| [@vitejs/plugin-vue/6.1.2](https://registry.npmjs.org/@vitejs/plugin-vue/6.1.2) | 2590 | `fd55a5e77834b399e49628ba45509353b0f99d41ca9950980fb3814182755d24` |
| [@sveltejs/vite-plugin-svelte/7.4.0](https://registry.npmjs.org/@sveltejs/vite-plugin-svelte/7.4.0) | 2737 | `5ffb8886260b01eaef5c3ed76c07ff70d61d76f5ca6bd552989d27f24d0a22bf` |
| [@solidjs/vite-plugin/3.0.1](https://registry.npmjs.org/@solidjs/vite-plugin/3.0.1) | 3835 | `f8f8b139f94144f13645f38a47a6bb52c30d9dd7b8abc07b712f7c2eaeb79556` |
| [@solidjs/compiler/2.0.5](https://registry.npmjs.org/@solidjs/compiler/2.0.5) | 3260 | `38d598ea9f7a484115eb299a85ac409bd95937a2c5088b9002468e8869a08f2c` |
| [vite-plugin-solid/2.11.17](https://registry.npmjs.org/vite-plugin-solid/2.11.17) | 3683 | `dc352f781610a95ed056346b96d4a6c579c0395dddd9b7e0cc8a53ec1a66206a` |

Registry JSON and official guides can change; a later owner must
reverify provenance and exact immutable artifacts, not treat these
metadata hashes as package content or license permission. No package
tarball, dependency resolution, installation or compiler run was
performed for this decision.

## Candidate lifecycle sketches

All sketches below are conceptual owner steps, not executable code,
new exports or package/module import recipes. Reuse one explicitly
authorized current host/DOM attachment seam only when it is admitted.
Prefer a committed empty container and deterministic attachment
controller, not a framework-managed descendant tree. A ready promise
is not permission or a new document; do not query/restore unowned nodes.

Common order: (1) accept the actual connected root, current supplied
checked session and permission, (2) create exactly one DOM attachment
with a generation-bound callback ledger, initially non-editable until
the accepted projection arrives, (3) transfer actual permission via
`setEditable` only to that same generation, and (4) retire synchronously
before owner removal or switch. Keep disposal idempotent and remove
waiters/listeners/references. Reject overlapping same-root/session
mounts; no second session owner. Never hold an unqualified editable
surface open ahead of a committed/ready mount. Ready/error delivery
checks the identical live root/session/generation and current attachment
state. A rejected mount/stream gap displays a finite unavailable/held
state and requires the ordinary explicit recovery route. No implicit
new snapshot or authority retry for an unrelated framework update.

The host may switch A -> B -> A. A retired pending readiness operation
can belong to an uncancelable host-owned capture. Record only the
needed settlement rendezvous for that exact session; revoke/cancel
unstarted work, drop stale notifications and wait for actual settlement
before new same-session mount if the preceding operation is still busy.
Do not claim physical cancellation or undo of completed authority work.
Use an owner-local bounded rendezvous, not a global editor singleton,
no infinite retry, no perpetual callbacks retained by disposed roots.

### Vue candidate

A small Vue component/composable takes the caller's genuine session and
explicit permission and provides a stable ordinary HTML element via a
template ref. Register lifecycle synchronously in setup, allocate
only from the real client mount checkpoint (`onMounted`) after verifying
connected root. Retire in explicit pre-unmount lifecycle
(`onBeforeUnmount`), not after a stale root was reused; an unmounted
callback is cleanup, not a second attachment. Scope input changes to
the current owner. An explicit session-key transition revokes old
authority before mounting the new generation. Ordinary reactive
chrome updates and permission changes do not replace the DOM-owned
Text. A late watcher or async child must not restart retired work.
Use identity rather than deeply reactive proxies of session,
attachment or native nodes; avoid accidental framework ownership of
those objects. Test conditional ref removal/replacement and same-session
handoff independently; KeepAlive/transition/Suspense and async mounting
are unqualified unless their actual activation/deactivation paths pass.
In SSR, setup may run but must not touch native DOM or create a binding;
choose neutral server status and defer actual mount to committed client.

### Svelte candidate

Use an ordinary element bound to a component-local `bind:this` reference.
The synchronous `onMount` body makes an owner token and returns cleanup
immediately; readiness is separately observed, not an async callback
whose Promise accidentally replaces the cleanup function.
Use Svelte 5 reactive changes only to update current permission/status
or explicit session transitions, never to interpolate the editable
DOM. Svelte can instantiate a replacement component before old
destruction, and an outro may delay cleanup. Therefore a keyed component
is not proof of exclusive session ownership; retire/revoke at explicit
host transition, gate the new actual mount and exclude delayed outro
on the editable root until separately qualified. `onDestroy` may run
in SSR, so cleanup must tolerate no browser attachment and not acquire
one. Do not depend on legacy component-wide update hooks or assume
`tick` makes an authority command accepted. The client owner handles
one connected attachment and stale waits.

### Solid candidate

Use Solid **2.x** and the separately versioned web renderer. A ref can
be set during creation; do not infer that its node is connected or
that rendering has settled. Register the owned one-time setup/teardown
with `onSettled` and return the synchronous disposal function. It is
not a tracked session watcher and not a substitute for checking the
actual committed root. Changes to host permission/status and explicit
session identity require a deliberately scoped current-owner path;
do not assume component re-execution or create document authority
inside reactive signals. Fence suspended, replaced and abandoned
owners and old results. Owner disposal cleans the attachment; never
create a second owner in a ref callback, or attempt a 1.x
`onMount`/nested `onCleanup` shortcut. SSR remains inert and client
hydration must be independently verified with the actual web renderer.
No 1.x compatibility claim.

## Independent desk trace and design contrasts

The independently authored expected-only review
`solace.int006.independent-optional-adapter-decision-v1` is 14,528
UTF-8 bytes, SHA-256
`aee8304e1918260de4a3384ae60dae0844605697540364211d2c0ddc2494b913`.
It reviewed 23 exact accepted source pins before this decision.
The shared trace reuses the exact original synthetic
[mount fixture](../../packages/dom/tests/mount-expectations-v1.json):
1,157 bytes, SHA-256
`1c51d2a36a8cf2646751c9a0a1b14260be9eb08379be0da57f2306caaa0e5a8f`.
The original recording, expected checked envelope and historical
observations are not modified or represented as new framework output.

For each eventual separately approved consumer, same original
`dom-mount-recording` document label, block `P`, distinct session
lineages `mount-a` and `mount-b`. A starts at opaque revision `a0`
with literal `Aé`: UTF-8 bytes 41 C3 A9 (3), UTF-16 2, original desk
graphemes 2. Appending one native `!` at UTF-16 2/UTF-8 byte 3 is the
single current checked `replace-text` for P, start=end 3. Expected
successor `a1` is `Aé!` (41 C3 A9 21, 4 bytes; units and desk
graphemes 3), mapped caret u3/b4/g3. B has the same lexical document
label but **distinct** lineage `mount-b`, revision `b0`, literal
`sun`; B is never overwritten by stale A. This arithmetic is a
review of the chosen synthetic literal, not a local segmentation
implementation or actual browser observation. Use a separately verified
binding/reader before claiming real core canonical grapheme behavior.

| Independent row | Scoped expected observation for each later candidate; all actual Not run |
| --- | --- |
| `ssr-no-effects` | If SSR is in the claimed profile, matching neutral disabled placeholder/no native surface on server and initial client; no browser globals, engine selection, session inspection/open, capture, attach or current-ready callback in server render. Browser hydration only after independent actual host commit. Otherwise SSR stays explicitly unclaimed. |
| `commit-a` | Connected caller root with one live A attachment after actual ready; context `a0`, P `Aé`, one admitted initial snapshot; no parallel binding start or duplicate owner. |
| `trusted-edit-a` | Actual trusted cancelable keyboard native intent gives one exact admitted operation A/a0 -> A/a1; P `Aé!`, mapped caret u3/b4/g3; one accepted local projection update preserving Text identity, not framework text copy/full-document response. Instrument ordered input, binding invocation/confirmation/accepted delta and real native selection. |
| `unrelated-host-rerender` | Change unrelated host presentation/label outside the attachment; same root/attachment/Text identity, A/a1 and checked selection/focus, no additional capture/owner/command. Distinguish actual attachment option changes requiring explicit remount; no broad label API claim. |
| `revoke-editable` | Explicitly set current attachment permission false; subsequent trusted attempt and same-dispatch revoke/re-enable behavior must leave command count and A/a1 unchanged; actual native context and task barrier required, no assumed timing. |
| `switch-b` | Retire A attachment before B starts; B/b0 P `sun`, same lexical ID distinct lineage. No late A callback, stale selection, mutation or implicit SDK closure. |
| `late-settlement` | Separate deferred capture/readiness owner challenge A -> B -> A or removal; no old completion reattaches or invokes current-ready. Same-session handoff waits actual prior pending settlement/disposal; stale await cannot revive or modify replacement DOM. Measure bounded pending owner/waiters and no duplicate authority. |
| `teardown` | Explicit host lifecycle cleanup retires only own attachment/subscription/observer/listeners/queued work and preserves outer sentinel. No late events through removed old root. Caller separately authorizes and disposes its two sessions exactly once; capture/detach/release counters are observed, not guessed. |
| `duplicate-authority` | Propose a second framework Store/Signal model that edits first and syncs whole document back, a second WASM instance for same document authority, or private raw commands/selection/reconcile internals. **Design Reject**: authority/graph/public boundary violation, no fallback, no speculative DOM or storage edit. |
| `missing-public-artifact` | Public DOM artifact/export and compatible installed pair absent. **Hold** independent installed optional consumer; relative source/internal imports cannot stand in for a public package or supported integration. |
| `solid-old-plugin` | Solid2 plus old `vite-plugin-solid@2.11.17` violates actual manifest peer. **Hold/Reject** exact combination; choose separately reviewed 2.x tooling only for later experiment. |

Desk negative contrasts performed here: compare the proposed duplicate
ownership/private import graph against the existing exact direct
allowlist and public boundary; it is inadmissible even if a hypothetical
quick demo visually worked. Compare the declared old plugin's
`solid-js ^1.7.2` to exact `2.0.6`; major 2 is outside major 1.
Neither contrast executes source, creates a duplicate engine,
tests a runtime install or changes graph state. Record as design
refusals, not actual browser or tool failures.

## What would justify an independent support claim

Each candidate stays optional and separately accountable; no candidate
inherits another's evidence, current React or vanilla/native target rows.
The [example-entry plan](../../examples/optional-adapters/README.md)
names a future clean artifact/target proof, not an executable example.
Before any actual build, approve exact public SDK, DOM and compatible
binding distribution with owners and toolchain/rights. Pin each runtime,
compiler/peer, package condition, source/digest, public exported values
and declaration closure, complete frozen install, browser version,
OS, viewport and exact original fixture. Same approved single SDK/core
authority; reject private imports, duplicate peers/engine instances,
unadmitted network/workspace services or fallback routes.

| Evidence category | Observable future procedure | Expected qualification / required failure |
| --- | --- | --- |
| Artifact / dependency boundary | Actual clean separately installed frozen package tuple with named public imports only; inspect physical package roles and exact output graphs, no extra direct workspace edge or package copies, selected runtime and public declarations. | All roles/pins/peers exact; missing DOM artifact, bad peer, private subpath, second engine and mandatory framework dependency fail before browser. |
| Lifecycle and input | Replay the eight lifecycle/interaction desk rows as applicable in a real named sandbox browser per candidate, and perform the three separate graph/artifact/peer admission contrasts before browser entry. Capture actual trusted events, connected root/Text identity, authority/SDK operation/capture/subscription/settlement counts, current/revoked contexts, accepted state, no visual-ahead, native Selection, cleanup and host sentinels. | Single current accepted op with exact mapped result; no stale, duplicate, unowned or refused command; no observer leaks or ghost mount. Keep old actual failures separate from corrected proof. |
| Native/keyboard/selection | Actual TAB/focus/tab departure, names/read-only states, caret and directional selection against accepted current projection. For optional claimed marked/multi-root or cross-block selection, paste/drop, IME/composition/cancel, clipboard/history and keyboard shortcuts require independent exact compatible DOM/SDK/engine profiles. | Unqualified paths explicitly held, no independent Unicode or selection policy, no captured/forged generic browser events used as trusted input; current narrow trace alone cannot qualify those paths. |
| Accessible host | Actual browser accessibility tree with meaningful name/role, read-only/editable readiness, keyboard focus/return and outer status/focus unaffected, forced colors and reduced motion as relevant to host chrome. For a physical assistive technology claim, named actual AT/version/platform/device trace and independently checked announcement/focus/interaction. | No keyboard trap, hidden status ambiguity or loss of selection; actual browser AX is not a human heard-speech or screen-reader/device result. |
| SSR/hydration (only if claimed) | Clean server import/render under calibrated DOM and binding access traps, deterministic inert initial markup, actual client hydration and later compatible host-session adoption; retired pending and missing/incompatible binding cases. | Zero server native/binding operations; no hydration text mismatch or ghost attach; unqualified server/runtime tuple remains Hold/Not run. |
| Matched overhead | Compare each exact independently admitted production artifact against the same vanilla DOM baseline and equivalent framework shell without extension. Follow the [benchmark guide](../guides/benchmarking.md); graph and output role attribution, raw and compressed bytes, true startup/first usable edit, separate engine/bridge/DOM/wrapper timing axes, retained memory method. | Correctness before performance; no fabricated size/latency/relative ranking. Same features, source, tool/runtime, cache/load conditions, exact raw data, matched reset/repetition and error receipts. |
| Release | Independent review of each exact tuple and remaining gaps; separate owner approval of supported targets, peer ranges, name/rights/artifacts and release. | No claim by design closure, preview or successful import alone. Missing/stale/unreviewed evidence is Hold, not Pass. |

No bundle size can be inferred from registry unpacked extents, direct
dependency count, compiler architecture or framework marketing;
the actual selected/minified tree-shaken client entry, complete
paired SDK/DOM/WASM/artifacts, host shell and lazy chunks/SSR output
must be measured separately. A proposed common matched Vite toolchain
does not justify forcing Solace workspace or browser runtime changes.
Measure raw/minified/gzip (same deterministic compression settings) and
state graph including external/shared framework already in app vs
standalone incremental cost; distinguish build-time compiler/tool
footprint from downloaded browser bytes. Cold and warm startup
include explicit resource/load conditions and native responsive input
measurements with raw correctness/caret receipts. Do not subtract
unrelated compressed output sizes as a component-isolated result,
mix browser process memory with JS heap, or claim framework speed
from native core measurements. No performance claim has been
measured here.

| Candidate optional target | Actual install | Actual browser | Actual bundle/latency | Actual physical AT | Current supported |
| --- | --- | --- | --- | --- | --- |
| Vue 3.5.49 browser | Not run | Not run | Not run | Not run | No |
| Svelte 5.64.0 browser | Not run | Not run | Not run | Not run | No |
| Solid 2.0.6 + @solidjs/web 2.0.6 browser | Not run | Not run | Not run | Not run | No |

All native/desktop/WebView/service/agent and generalized editor
paths are outside this optional browser design. The
[target matrix](../quality/target-matrix.md) and
[delivery gates](../project/management/delivery/acceptance-gates.md)
are unchanged. No S5 release gate, product package, production import,
framework adoption or supported integration is added; this scope
satisfies the two decision-only review criteria, not downstream
qualification.

## Reviewed accepted source pins

The 23 independent original basis pins and supplemental directly consumed
source/decision/evidence/lock pins are listed below. This is read-only
source/fixture provenance, not a new execution. All were checked against
the actual normal Git basis and working copy. Source/package state and
both workspace lockfiles remain untouched.

| Accepted repository path | Bytes | SHA-256 |
| --- | ---: | --- |
| `Cargo.lock` | 4996 | `c24bade51d1e32018bf4493ce0e9be1c0fd07d5997799660869ac2b8c4fc9ef6` |
| `Cargo.toml` | 143 | `ab967e4171c6210fd2047e963292946ed910f9edcb5e3839f24263801033c46d` |
| `bun.lock` | 3477 | `cb1ddba46aaff304d3dbb3745d46a9c77dce05c45f6169c374927a7935912934` |
| `docs/architecture/adr/composed-editor-boundary.md` | 23262 | `734251ea8b4f2f2b5ad53958b07269b4cbdceb6c79b21b176439c62168a53af7` |
| `docs/architecture/adr/dom-input-contract.md` | 26617 | `bc53be9f2f61983a59e6703e4385c700b60ed32463965682ee39dee777ab51fb` |
| `docs/architecture/adr/sdk-engine-boundary.md` | 23533 | `27e32dc745c88fd3e891ebf3208629dd189446310e52c07e042e0046922cb8b4` |
| `docs/architecture/contracts/document-semantics.md` | 9729 | `2430bffd61866fc5003bb01600a932370ae3aac5336b392dbab97ef62d3e056d` |
| `docs/architecture/contracts/selection-offsets.md` | 13676 | `532d7f432e17ccb675c2b211d955d90d589b6248508fe962546c2f1583c10a17` |
| `docs/architecture/decisions/workspace-boundaries.md` | 12459 | `e88f24225bf401c11944c4b6641ab94fefe9ba372580d911993b1a68a8fa7ae8` |
| `docs/architecture/monorepo-layout.md` | 5481 | `a8d0361e6b80be4168399404cdd0b187afce03bf9b422b8f08d54d04e29fab85` |
| `docs/architecture/sdk-and-adapters.md` | 8867 | `beb921578bfa1b62509b3da6f1b709411f24d972db5c56376279da5d5268f023` |
| `docs/guides/benchmarking.md` | 4833 | `3b6a9bb4046201c447916d00c9c513004fcf8a0da013e0ebf7cc1e6760adac62` |
| `docs/product/vision.md` | 3830 | `e3b52ab40e78c9e4a5712c5d54f215dc64412fdbb38decae026665ef7cfc70d5` |
| `docs/project/management/delivery/acceptance-gates.md` | 3436 | `7763406a5f14180cc001d1465fca8bafc161d314ce80eeb2c8e3c417b3309ee1` |
| `docs/quality/target-matrix.md` | 15051 | `30dbde6e39948ad06051631a32376998bdbc23c78f449f8ac0afb91faf4bcbbe` |
| `docs/release/evidence/sdk-004/README.md` | 7405 | `d5c27326a202393cf334377f7185daeac2049c6a1ed7d02b47b67088cc3204f4` |
| `docs/release/evidence/sdk-010/README.md` | 6760 | `ec85b297f976a4193802dc67979097ba1a79023a6476756e2533c135e34a96e6` |
| `docs/release/package-naming.md` | 3796 | `269beecb40387382a00bf490c7b660dff8c6297d98596a0768c5d4ac4be0d021` |
| `docs/release/public-surface.md` | 10419 | `3822ab26fa6007186c5be163f21781f9ae6a5ebbcf0ff10abc5c295e7627e1d1` |
| `docs/standards/claim-status.md` | 4503 | `119fac26fb4f1a7507726fc41cb8f432a04ccf94a627f531d6836a92d33985df` |
| `package.json` | 471 | `b62eedfeae0c0d2e07451f95c03d032855b1f6277f70fedeab037d93dba2e454` |
| `packages/dom/src/input/before-input.ts` | 5942 | `8fd0c37b1c8f7141e6957c562a3e578de458637bd4d92f6ca374ce5e13b3565a` |
| `packages/dom/src/mount.ts` | 22951 | `320d34324daacac6283bf799d53906b3a53a15cd5f924bbd6534e936e26e3524` |
| `packages/dom/src/reconcile.ts` | 15312 | `d020e86deb402dc54b617cdffb7ccb71d462e0bf8420cc12e4e4193477f49079` |
| `packages/dom/src/selection-map.ts` | 17179 | `4cff40894e2a717d638829a5ecbdb673a03e09f13580a7b9ba02324b1f71c7ef` |
| `packages/dom/tests/beforeinput-expectations-v1.json` | 44446 | `550ea80e7da208126c70381e13c0ade3b3c6c41b1723372a156ef3c21f69ed91` |
| `packages/dom/tests/evidence/beforeinput/README.md` | 8098 | `ed5805e2afa818a294a17b0f3386e4705416e65b90aa87e61c8496a78003346a` |
| `packages/dom/tests/evidence/keyed/README.md` | 9729 | `b01d3ed3e973afa04fb8cb265950b274c005a5e16fbef1d5bd34111f0ddfdf81` |
| `packages/dom/tests/evidence/mount/README.md` | 9397 | `86fcc80822bb6d15f1b4500a89ff5d719755d12e027679a45493da2345127a2e` |
| `packages/dom/tests/evidence/selection/README.md` | 13820 | `214c53ea09265d18cd523a89fde285fa41b4543310f49f8ff3cebbc7354ce4c0` |
| `packages/dom/tests/mount-expectations-v1.json` | 1157 | `1c51d2a36a8cf2646751c9a0a1b14260be9eb08379be0da57f2306caaa0e5a8f` |
| `packages/react/packaging/manifest-v1.json` | 449 | `a95ef51b798d8d1ef7cbd4417aba3e01c3b80b805fd6a376f3aa1f4ced6cdb2e` |
| `packages/react/src/editor-surface.tsx` | 5138 | `a90e7cb33426c0cd12ffb48da8322d7b3b693553011e48adbd5b602611f99c26` |
| `packages/react/src/hydrated-surface.tsx` | 3032 | `516e7a3c7ef019bffebf86426ac52695aecafdce8fedf8e8762f43047eb11a12` |
| `packages/react/src/ssr-entry.ts` | 183 | `d5b0b6c6b0d2b0bb82791ca4dcef0e58db82dd57ab2badc20023607278c7f944` |
| `packages/react/tests/evidence/ssr-hydration/README.md` | 5455 | `f882fa3d2c938a373ba26bf907b0d03cc7712d90b6ead201a748b4b9effcaa70` |
| `packages/sdk/package.json` | 927 | `cc5228c0fc7eb9c0942d8016167889d5f149cb89922a15e9c51fbac6bd6698bd` |
| `packages/sdk/src/changes.ts` | 22039 | `1cdf78b801f52f158d8d0bf97bb583cb289bc57a5249043f66c9ae822bf9166f` |
| `packages/sdk/src/commands.ts` | 29319 | `23d894b05fa88c8a90b0e99c9c1f44c77d818b4baecdad5147d4191033d83ed8` |
| `packages/sdk/src/index.ts` | 3269 | `a2f535a22c7699f38085b2a4d9ef63fdc9448b1d342878d94acb68c9e5315cee` |
| `packages/sdk/src/selection.ts` | 21413 | `e27a4111d20518d2636b73aa9a4898435254b260beab6c45340ed1efac43655a` |
| `packages/sdk/src/session.ts` | 23103 | `1994cb59645a78a9609910c4af28ac33b442792239d1ba5a75b44b2a7e9180a0` |


### Subsequent accepted SDK source readback

After the original desk review was sealed, normal main advanced through
[PR 967](https://github.com/Astraive/Solace/pull/967) to
`f05cff26d74585ec1bc57f9607399b33cc2e315a` (tree
`8a3f29f07c5cb65f07fc50f9df07dd31d86dd1b9`). The 19 incoming SDK and
test paths do not touch either proposed decision document or the
existing DOM/React source, architecture, root manifests and lockfiles.
The original 42-pin table above, including all 23 original independent
bank pins, remains the original historical basis; 38 of those pins
are byte-identical at this newer normal main. The four actual changed
SDK files and new history module are listed below, not substituted into
the independent bank.

The root SDK manifest remains private `0.0.0` with the same named root
export boundary, adding a history declaration role. The accepted new
index exports an optional versioned local-history facade; only a
genuinely declared host binding capability can service those checked
operations. The session and command changes admit that distinct operation
and finite response metadata, preserving the source-only DOM public
distribution blocker and common ownership decision. A restored result
requires explicit authoritative snapshot recovery; it does not grant
framework state, a private helper import or a second engine mutation
path. No optional wrapper claims undo/redo from this source support,
nor replays the existing DOM/React or any framework receipt against new
inputs. [SDK-011](https://github.com/Astraive/Solace/issues/209) remains
open; the complete actual external consumer/compatible binding and
optional target qualification are separate. The shared fixture, original
review decisions, support exclusions and per-candidate Not run
dispositions are unchanged.

| Subsequent accepted repository path | Bytes | SHA-256 |
| --- | ---: | --- |
| `packages/sdk/package.json` | 948 | `5f5866d8b17499581fe1d439e99f9f12cf959654620a16085867f0d57c22c47f` |
| `packages/sdk/src/commands.ts` | 30834 | `731860fca7417d353ebce478d16765f41b72ef03b574b7c729b0f03407909e46` |
| `packages/sdk/src/history.ts` | 14189 | `a6484ced7933d0fd648893005800bbdffd65a00daf961b551965be1a5faa0b24` |
| `packages/sdk/src/index.ts` | 3716 | `a7976b7330c05e6c11b95698f8262514620299046c86dd8cbcc982fade16d455` |
| `packages/sdk/src/session.ts` | 27603 | `2fee15bb754d03738cc47afa29d2178207800fb28e787a13708a54c8ee51a7e0` |
