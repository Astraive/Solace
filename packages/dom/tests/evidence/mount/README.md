# DOM-002: Standalone vanilla mount and checked input

## Qualified boundary

`mountDom` is an explicitly narrow light-DOM attachment for a caller-owned
connected container and an injected public checked SDK session. The caller
retains ownership of the session. One owned child, one attached root/session
pair and one registered text node represent a nonempty, unmarked paragraph
from the admitted snapshot/stream. The surface starts non-editable until
that baseline and current host permission are established. The adapter owns
only its local listeners and mutation observer; it never installs a global
browser listener or edits unrelated host children. Disposal retires this
attachment and its subscription, not the caller-owned SDK session. Observed
removal or stale ownership fences the old attachment; the caller explicitly
disposes before remount. This is not automatic detection of an entirely
unobserved removal/reinsertion.

The only admitted ordinary edit route is a trusted, cancelable, non-IME
`insertText` with exactly one collapsed registered Text-node target and
matching owner-document Selection. Default prevention is synchronous. The
captured scalar UTF-16 prefix is encoded to an exact UTF-8 byte offset, and the
actual public SDK authorizes and dispatches the one checked command; it
owns accepted state and selection. No speculative DOM write, duplicate
document authority, arbitrary HTML import or inferred grapheme policy is
introduced. Accepted matching projection updates retain the owned text node;
explicit recovery can restore a dirty or gapped projection.

The original actual Chromium failure exposed a specific event-order issue:
a Promise microtask ran between native event listeners, so a later caller
root listener revoking permission could not prevent an already-entered
checked operation. The old raw Fail is retained. The correction offers the
captured ordinary proposal in one bounded owner-document zero-delay **task**,
not a Promise microtask inside listener dispatch. An unstarted queued task
is cancelled on revoke, hold or observed retirement/disposal. An independent
permission identity prevents revoke-then-reenable from reviving an old
proposal before the SDK's repeated immediate entry checks. An already
accepted result is not rolled back. A real owner-window task barrier is used
in the negative test before asserting no call; it is not a latency
measurement, heuristic IME completion, or general input-performance claim.

## Actual current qualification

The exact current clean measured revision is
`d3416662d3ca14d4382aec50a27c44b710132066`, tree
`68745bef4640d7c43a8e5220fb776dac4e5e7e0d`, on accepted normal main
`789dcd055db7268556c0ece4afa24a949567463e`. The original literal expectation
bank [mount-expectations-v1.json](../../mount-expectations-v1.json) is
byte-identical to the first original synthetic fixture. The supplemental
negative `y` is independently specified in the test procedure; it is not an
extra accepted edit or a changed expectation for `!`, `?` or `+`.

The actual pinned Chromium 156.0.8078.159 replay used **one local emitted
vanilla-browser module**, no external imports or requests, no React or Bun
runtime and no workspace service. Bun is the pinned build/check tool, not a
browser runtime dependency. The actual two sessions have the same invented
lexical document ID `dom-mount-recording`, distinct recorded lineages
`mount-a`/`mount-b`, and actual SDK binding profile
`dom002-original-recording-v1`. The injected deterministic recording
recognizes only the exact predeclared commands and returns their fixed
checked replies; it is deliberately not a Rust/WASM engine or general
model implementation. The full raw receipt retains the actual copied
binding-operation envelopes, including original contexts and commands,
not merely a self-reported accepted count.

| Actual observation | Outcome |
| --- | --- |
| Initial A snapshot held, independent B ready | A non-editable/calls 0 until release; both ready after actual admission; duplicate root or session refused |
| Trusted A insertion `!` | Actual `a0` at UTF-16 2 / UTF-8 byte 3; A `Aé` → `Aé!` at `a1`, B unchanged |
| Trusted B insertion `?` | Actual `b0` at UTF-16 3 / UTF-8 byte 3; B `sun` → `sun?` at `b1`, A unchanged |
| Later native host listener revokes `x` | Real trusted, prevented event, owner task barrier; A remains ready `a1`, non-editable, one actual binding call; B unchanged |
| Same listener revokes and restores permission for `y` | Real trusted, prevented event, owner task barrier; A remains ready `a1` and **editable**, one actual call; no stale `y` invocation |
| Untrusted `forged` event and B gap | No additional command; B dirty/gapped display held until explicit snapshot recovery `b3` |
| Remove root A, old event, dispose/release attachment | Actual disconnected old event unprevented; observed retirement and no additional command; host sentinel and host-owned session retained |
| Explicit remount A and trusted insertion `+` | New attachment, old detached event refused as an unowned route, exact `a1` at UTF-16 3 / UTF-8 byte 4; `Aé!` → `Aé!+` at `a2`, B remains `b3` |
| External unowned DOM mutation and recovery | No document command; A fenced then exact explicit snapshot recovery |
| Final host lifetime | Both attachments disposed, host sentinels preserved, A two and B one checked binding calls, two captures each (including recovery), one actual binding detach and release each only on explicit host session disposal |

All sixteen actual stages passed, with verified Chromium sandbox, zero
browser requests/console/page errors and exact current source before/after. Independent QA reviewed the exact current source,
actual copied commands, literal coordinates, native task barrier and all sixteen
actual states without repeating the runtime.
The actual browser graph has nine source inputs: the fixture, one DOM mount
and the seven accepted SDK entry/source modules. No package registration or
manifest/lock change belongs to this ticket. Its browser test imports the
public SDK source entry; this is not a claim for an installed DOM package.
The current root lock `cb1ddba46…` and Cargo/root/SDK manifest bytes remained
unchanged across a fresh pinned offline frozen install, strict DOM compiler
(105 files), root boundary check, bootstrap (17/125), SDK regression (128/940)
and repository check. The copied contained cache has 2,810 exact regular
files and 12 internal relative aliases, matching the prior approved local
cache. Wrong reviewed browser identity and optimized Python are actual
exit 4 Not run controls (no browser launch), not successful browser targets.

## Preserve the distinct actual history

The first original source attempt on accepted `44a21e4…` retained five exact
new uncommitted source files, a pinned original archive, and a real Fail
(`ready-state-a-a1`). The current source/lock differs from that historical
input. After restoring all five original source bytes on `789dcd05…`, the
strengthened test recorded the same actual current RED, including the
unexpected second authority invocation `a1`/`x`, with the original mount
source unchanged. The first corrective actual Pass and the supplemental
actual Pass had explicitly uncommitted scoped source/test files; their raw
receipts remain distinct. Only the final clean current replay is attributed
to `d341666…`. All five raw receipts are lossless gzip copies, and exact
source, bundle, compiler graph and raw extent/digest pins remain separately
identified. The original archived five source pins and archived actual first
failure are retained independently; the earlier first source is not claimed
as an accepted clean implementation. Incidental executor-local absolute path
log content is not published; original extent/hash is pinned and the raw
original was retained locally. No historical result is regenerated or
relabeled as a current success.

Excluded: generic document/mark/rendering or range/grapheme behavior, IME,
delete/paste/history/toolbar, concurrency/latency/throughput guarantees,
public installed DOM package, real ordinary ABI5/Rust authority, React or
other frameworks, desktop/mobile and physical assistive technology. The
actual target is the original local synthetic recording and a real browser,
not a production editor or application.

See [qualification-v1.json](qualification-v1.json) for exact source/target,
fixture admission, raw historical/current and verification-log pins. The
[DOM-001 contract](../../../../../docs/architecture/adr/dom-input-contract.md)
remains the reviewed boundary, not broader implementation evidence.

## Reproduce only this local scope

Use the verified exact pinned Bun, Chromium and Python interpreter with
Playwright 1.62.0, a clean isolated checkout of the measured source, an
approved contained local cache and an absent external receipt directory.
Do not disable Chromium's sandbox or replace the target with a simulator.

```sh
"$BUN" install --frozen-lockfile --offline --ignore-scripts
"$BUN" check --no-script -p packages/dom/tests/tsconfig.json
"$PYTHON_WITH_PLAYWRIGHT" -B packages/dom/tests/run-mount-browser.py \
  --bun "$BUN" --browser "$BROWSER_EXECUTABLE" \
  --receipt-dir "$FRESH_EXTERNAL_RECEIPT_DIR"
```

The current raw receipt can be audited independently:

```sh
gzip -dc current-browser-receipt.json.gz > "$EXACT_RAW_RECEIPT"
```
