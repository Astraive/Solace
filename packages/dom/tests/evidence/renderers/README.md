# DOM-015: Explicit registered paragraph decorations

## Qualified source boundary

`attachRegisteredParagraphDecoration` in [renderers.ts](../../../src/renderers.ts)
is an explicit trusted-host, source-only integration. The caller supplies
the genuine SDK registry, its exact selected presentation owner and
descriptor ID, the already-ready caller-owned checked session and real
DOM attachment, a stable known paragraph ID and a separate connected
light-DOM host slot. The SDK checks registry/owner/known descriptor
before the adapter inspects the supplied surface. The adapter separately
checks current admitted stream and DOM context, the known unmarked
paragraph row, physical scope and ownership edges. This is the host's
explicit association; it is not a new registry/session security identity
predicate. Unsupported rows and targets are not custom schema support.

The registered `present` callback receives a bounded frozen copy of
the exact admitted context and paragraph row, never the session,
dispatcher, selection mapper, editing root or a separately granted
network/file capability. Only that callback's plain finite controller
may mount/update/dispose the host-created noneditable decoration child.
One same-realm Promise may defer controller acquisition. Controller
methods are synchronous functions, with no required `this` binding.
A late acquired controller whose generation, exact revision or slot/root
has been revoked is disposed once without mounting. A claimed cleanup
is not retried even if it throws. An unresolved caller Promise is not
cancelled or promised to have released resources before it settles.

The host slot is exterior to the editing root and any editable ancestor,
has one exact owned child, and its pre-existing siblings remain untouched.
The adapter watches only direct captured ownership edges and the two
owned wrapper attributes, not the editor subtree. The explicit
attachment state read and observed ownership-edge callbacks recheck the
held actual checked stream and current DOM attachment. For example, a
real dirty native Text can independently fence the DOM; the decoration
then falls back at the explicit checkpoint without repairing or changing
that text or document authority. This is not a guarantee of observing
unrelated unobserved intermediate mutations or immediately detecting
arbitrary host changes without such a checkpoint.

With a still-valid owned slot a failed or unsupported admitted
presentation is replaced only inside its own child with a finite
diagnostic and visible `role=status` message “Renderer unavailable”.
Preflight unsafe/foreign/unknown/unsupported descriptor/duplicate-slot
refusals do not claim or alter a slot or invoke presentation. A detached
or mutated owned container retires instead of appending a fallback to
an invalid owner. Explicit disposal removes only the exact child, even
if the controller's claimed disposal throws. No raw callback error
message is surfaced. The host owns the actual DOM attachment and session
lifetime and must dispose them explicitly.

This is trusted host JavaScript, **not a sandbox** or a mechanism for
confining ambient DOM/network access by arbitrary JS. No custom block
schema, marked/property rows, media, engine commands, new package entry,
native/WASM engine, installed package, external registry, assistive
technology/device, performance or general editing/selection claim is
qualified.

## Actual scoped browser qualification

The current measured source is clean local
`76ed056ff8f7440ffd478745f0e5429bc0a6d954`, tree
`8d85c0a0822936d33de4647fb6eaa8c6b2e18cc8`, based on actual
accepted main `29b4b8ce4d82a7041c3b355ff2af0979b4db1536` /
`6bf9841e550cd6983855846e0d274f637848ae63` (#178).
No existing SDK, DOM mount/input, package, project configuration or
lock was changed. The original independent 16-case bank was authored on
accepted `774167f2…`, before product implementation. The two additional
expected-only scenarios and the separate current joined admission
preserve that bank; 12/13 prior basis roles are byte-identical, and the
one changed consumed mount plus new before-input helper are pinned
exactly in the current admission. The helper is in the actual bundle
graph, although this read-only keyed fixture does not exercise its
separate editing policy.

- [Original independent expected-only bank](../../renderer-expectations-v1.json):
  39,324 B, `a47a420a…`, 16 cases.
- [Separate original stale/container supplemental bank](../../renderer-stale-container-expectations-v1.json):
  23,890 B, `5d32fdd5…`, two cases.
- [Independent joined current admission](../../renderer-joined-admission-v1.json):
  7,252 B, `f81cb89d…`, exact current 14 basis and historical 13 roles.
  All banks remain “Not run” as expectation/provenance, not runtime
  evidence.
- [Actual browser receipt, gzip](formal-browser-receipt.json.gz):
  266,819 raw B, `d7e8890c…`, **Pass: 18 fresh browser scenarios,
  62 observed stages**, actual source-only 13-input bundle, no external
  output imports, local inline HTML/module and no network requests,
  page errors or console messages. Pinned Bun 1.5.0 and sandbox-verified
  Chromium 156.0.8078.159, Playwright 1.62.0.
- Genuine earlier two-case [focused guard RED](focused-red-browser-receipt.json.gz):
  39,009 raw B, `a329c46a…`, actual old guard in joined
  `8fabb0b…` / `1001c9c6…`, both calibrated failures. Before correction
  the dirty editor mount was needs-snapshot but decoration was ready;
  removing the child marker hid its marked count but actual captured
  child remained in slot. No formal original whole-bank run is invented.
  The current sole formal run includes both corrected scenarios.
- The original pre-implementation local missing-source Bun build
  really exited 1 on `8536e94…` / `50fae771…`, **browser Not run**.
  Original strict compiler errors, corrected strict results and
  adjacent SDK test logs remain distinct. The actual current strict
  compiler checked 109 files, and the four adjacent SDK test files
  passed 50 tests/358 assertions. No complete engine/workspace suite
  claim follows.

The successful lifecycle uses actual registered SDK callbacks in the
exterior slot, exact copied P “ink” then “ink!” after one separately
host-authorized checked command, the same owned child, same text nodes,
sibling Q “sky”, sibling control and backward native selection. A
matching duplicate notification does not invoke a second update.
Across 18 independent fresh recording sessions the observed host ledger
has 18 opens/captures/subscriptions, just three deliberate checked
commands (success, deferred stale, update-throw), 18 detaches/releases,
and zero owned decoration children after each finish. Presentation
has no command route. Each throwing/unsupported contrast retains the
expected authority revision and document model except for the separately
authorized host edit: actual visible fallback and finite diagnostics,
including one claimed cleanup after mount/update failure and no retry on
dispose failure. Wrong owner/unknown/heading descriptor makes zero
caller surface inspections. Deferred valid mount, stale changed revision,
destroyed root, removed slot, duplicate claim, missing target, dirty
native Text and mutated wrapper are distinct actual controls.

Reproduce on the exact reviewed measured content tree, with the approved
pinned tools and a fresh external output directory. A new source commit
identity produces a new receipt; no later source is reattributed to the
historical evidence.

```sh
bun check --no-script -p packages/dom/tests/tsconfig.renderers.json
bun test packages/sdk/test/extensions.test.ts packages/sdk/test/changes.test.ts packages/sdk/test/extension-stream.test.ts packages/sdk/test/selection.test.ts
python3 packages/dom/tests/run-renderers-browser.py --bun <pinned-bun> --browser <pinned-chromium-headless-shell> --receipt-dir <fresh-external-dir>
```

The exact prior joined source with its obsolete guard and unchanged
supplement admits the separate `--focused-red` procedure, expected
actual exit 1 and both explicit mismatch paths, not a Pass. All exact
source, emitted artifact, independent expectation, retained raw receipt,
metafile and verification-log identities are in
[qualification-v1.json](qualification-v1.json). The one machine-path-bearing
original log is represented by its exact digest and size rather than
publishing its environment path.
