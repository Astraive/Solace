# DOM-006: checked native beforeinput, original local browser evidence

## Decision and supported scope

The caller can explicitly opt into
`mountDom(root, session, { editable: true, input: { kind: "checked-beforeinput", reader } })`
with a checked SDK `SelectionStateReader`. This is a single nonempty, unmarked
paragraph in the caller's owned light-DOM root. It does not add editing to the
keyed read-only projection, change the default collapsed insertion route,
register a package, or implement another editing engine.

A trusted cancelable non-composing owned `beforeinput` is synchronously
prevented. An admitted bounded `insertText` must match its actual single
`StaticRange` and current directional native selection; a collapsed
`deleteContentBackward` requires the actual nonempty same-Text target ending
at the live caret. Local scalar-to-byte conversion is mechanical. The
existing checked SDK reader must admit exactly the captured positions and
unadjusted directional result; it supplies canonical grapheme knowledge.
There is no browser-local segmentation, adjacent deletion guess, offset
clamping, or optimistic document mutation. The owner-document task and
captured permission/view/native checks fence the proposal before and after
the reader and again at checked command authority entry. A single accepted
`replace-text` command uses the original source selection roles and exact
target bytes. Authoritative compact publication updates the registered Text.
The ordinary `input` event is not a second command.

## Actual results

Measured clean source `bb803fc8e21d91925e1baf8395ac4c91f6ac8317`, tree
`ac03897a59415de6c0718a248d3cd4e16c51b059`, on accepted normal #229 main
`4ba526ae10de0c7d721f107d9497a32b1c3edc01`. All 66 intervening UI-only paths
were disjoint from the previous accepted #176 source, and all 12 original
fixture admission pins remained exact. Two source commits are followed only
by this evidence. Four actual Chromium local browser artifacts on this
same clean source passed, with actual verified sandbox arguments and no
network requests, console errors or page errors.

| Declared acceptance | Actual observed result |
| --- | --- |
| Trusted typing | Native end insertion `!`: one checked read, one accepted command, one authoritative characterData write, same original Text, mapped caret. |
| Directional selected replacement | Actual backward anchor u3→focus u1 over the first emoji; exact target u1..3 / bytes 1..5, one `Q` replacement and revision successor. Original roles, affinities and checked read recorded. |
| Grapheme-aware collapsed backward deletion | Actual trusted Backspace at u5 had real nonempty target u3..5 / bytes 3..7 (second emoji). Both exact target endpoints admitted by the checked recording, original source caret retained in one replacement command with empty inserted text. One committed revision and authoritative write. |
| Rejected or unhandled no visual-ahead | Chromium actually preserved scalar-interior native caret u4 but normalized the true target to u5; local mismatch refused without read/command/mutation. Distinct valid u7 original reader decline, definite current rejected command, owned Enter, and same-dispatch revoke→reenable each left model and Text unchanged. |
| In-flight stale work | Actual deferred checked read at r3, separate accepted external r4 delta, then settlement of old read: no stale command or old selection restoration. Explicit disposal removed only the owned child, sibling text preserved, one caller subscription/detach/release. |

All 13 actual stages record native source and target, all six reader
requests/replies, four checked command invocations (three accepted and one
definitely rejected), one initial capture, three ordinary and one separate
external authoritative writes, exact projection/context, native caret and
lifecycle observations. The binding is an independently authored original
finite recording through the actual public checked SDK, not a Rust engine,
ordinary ABI5 producer, packed DOM or editor application. Readers'
finite refused or mapped values are deliberately injected literal replies,
not independent claims about actual engine grapheme policy.

Fresh prior-scope regression profiles: default mount 16/16, keyed 17/17,
selection primary 32/32 plus 8/8 supplemental, with every actual stage
object exactly equal to their previous accepted #176 archived observations.
Only graph/source inventory pins add the new helper; no prior expectations
or assertions were altered. Current TypeScript strict checks, frozen offline
Bun workspace, root bootstrap 17/125, SDK 143/1175 and repository/diff checks
all exited zero. Both lockfiles and shared manifests remain unchanged.

## Distinct original actual failures and controls

- Before implementation, checked option strict TS2353 and genuine browser
  Fail: legacy one command without the required checked reader.
- Initial new source actual browser Fail at the fourth original desk row:
  actual source u4 retained but Chromium target u5, exactly refused
  before the reader. The original 44,446-byte independent expected bank is
  unchanged. A separately authorized independent 7,492-byte calibration
  replaces only that expectation and inserts a distinct valid endpoint with
  a finite injected reader decline; combined original 13-row verification
  is the new exact clean proof. There is **no** claim that Chromium sent a
  non-EGC target to the authority.
- First calibrated dirty procedure ran all 13 semantic assertions, but
  terminal Fail at the final source identity guard due a runner-local
  variable shadow; only that name changed before clean measurement.
- Missing browser and optimized Python actual prelaunch controls exit 4,
  Not run; no browser execution. The missing-browser private absolute path
  is omitted in the display; original digest and size are retained.

The three distinct earlier actual receipts, original runner variants and
actual graph metadata are archived losslessly, with original SHA-256
identities, not overwritten with a later pass. Independently authored
original literal fixture and separate calibration are pinned by the runner.
Current four exact raw receipts, build graph metadata, precise source and
tool/cache pin records, and logs with explicit path-only omission are
listed in [qualification-v1.json](qualification-v1.json).

## Reproduce the exact scoped source checks

From the repository root, select the pinned Bun 1.5.0 revision
`9749a871a`, verified Playwright 1.62.0 Python, actual
Chromium headless-shell 156.0.8078.159 and an isolated contained verified
Bun cache. Supply absolute tool paths; each receipt directory must be a
fresh external destination. No service, external content or browser
network is needed. The tool provenance is documented in
[tool-and-cache-identity.json](tool-and-cache-identity.json).

```sh
# BUN, PYTHON and CHROMIUM are the exact verified executables on the local host.
# BUN_INSTALL_CACHE_DIR names the isolated verified-cache copy.
"$BUN" install --offline --ignore-scripts --frozen-lockfile
for config in tsconfig.json tsconfig.keyed.json tsconfig.selection.json tsconfig.beforeinput.json
do
  "$BUN" check --no-script -p "packages/dom/tests/$config"
done
# Put the pinned Bun and chosen Python on PATH for the nested scripts.
"$BUN" run check
"$BUN" run test:bootstrap
(cd packages/sdk && "$BUN" run test)
"$PYTHON" scripts/check-repository.py
# OUT is an existing independent external root. These child paths must not exist.
for profile in beforeinput mount keyed selection
do
  "$PYTHON" "packages/dom/tests/run-$profile-browser.py" \
    --bun "$BUN" --browser "$CHROMIUM" --receipt-dir "$OUT/$profile"
done
```

No generalized browser/device/AT input support, real engine content
editing, multi-block or marked editing, IME, spellcheck, paste/drop, native
undo, package export, release or latency claim. Current actual accepted
caret observations do not imply arbitrary post-authority native-event
ordering or native Selection restoration atomicity. Already-entered
authority work is not promised reversible.
