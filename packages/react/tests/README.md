# REACT-001 standalone surface lifecycle (source verification)

The caller owns an already opened, checked SDK session. This narrow adapter
owns only one attached vanilla mountDom for its committed React container.
It never renders document text through JSX, creates a duplicate model or
automatically disposes the caller session. Dev StrictMode and real browser
lifetime transitions are separate from a package release or actual Rust
authority, and no DOM/UI/shared manifest changes belong to this ticket.

The original independent expectation bank reuses admitted literal A and B
commands in new explicit recording identities, plus distinct held C and D
sessions with no permitted edit. The fixture captures real SDK binding
operations, actual native listener registrations/removals (calling the real
browser methods), connected DOM ownership and actual React development
effect/ready counts. This is not introspection of a private ChangeStream's
listeners or an invented renderer/model. Actual native trusted input is
translated solely by the accepted DOM/SDK path.

Status: **Not run** until exact actual strict and browser receipts exist.

## Qualified implementation boundary

The thin browser-only EditorSurface accepts a caller-owned checked session,
the two forwarded native DOM options (editable permission and meaningful label),
an optional no-argument current-ready notification, and a finite mount-error
notification. No raw attachment or new authority interface is exposed. It
reads the committed container ref in a layout effect, updates permission in
a separate commit-phase effect without replacing the native node, and explicitly
remounts on a label or supplied-session change. A callback error cannot change
attachment ownership. A stale or disconnected attachment cannot publish a
current-ready/error notification. An unsupported DOM projection is not
reported as ready; the narrower DOM-002 accepted nonempty unmarked paragraph
route remains the only qualified document behavior.

React development StrictMode can clean up and set up a surface while the
caller's async SDK baseline is unresolved. The actual direct-effect contrast
observed the second capture being refused while the first was pending, so
immediate remount is not sufficient. The implementation observes only a
previously owned attachment's unresolved readiness settlement after its
synchronous exact cleanup. A weak per-exact-session record holds cancellable
current effect waiters; cleanup removes its waiter even when the caller
capture never settles. It neither starts a capture, polls, queues a document
edit, holds another session owner nor cancels a caller-owned operation.
Different supplied sessions do not wait on that record. Any resumption
rechecks the actual currently committed connected ref. Unmount never disposes
the caller session.

## Exact actual local source qualification

Measured source: 489e57b2acf6335e08419c4344d58f2037eb112f, tree
61a64eb7d93061fe7b13c735ff57134b7a9a4ffd, accepted source
52f0216ccf8c46ad9237d6f0aabe75211a79a619/tree
e01869b6e696dbd3450964f7030f5f60b03bf817. The root workspace and accepted
DOM, SDK and UI files are unchanged. The independently authored 23-row
synthetic expectation bank is input, not a result.

The fixture builds the exact source-only React/DOM/SDK copies in an external
compiler directory. It projects only six full raw already accepted React,
React DOM, type, scheduler and csstype registry records and an external
fixture workspace row. The observed actual frozen offline install verified
all 123 physical external files against the exact copied approved cache.
This is not a new registry resolver result, a root workspace registration
or an installed/packed React adapter. The actual bundle graph contains 21
inputs, explicitly React 19.3.1 development modules and the original guarded
DOM/SDK source; no emitted output imports. Strict actual positive 113 files
passed; three separate actual typed refusals reject the unforwarded
projection option, JSX document children and a raw attachment callback
argument. No DOM option is silently inherited from future DOM changes.

The real independent local Chromium 156.0.8078.159 browser trace passed
23 actual stages, including:

- Actual dev StrictMode setup/cleanup/setup and held A capture. Switching to
  B while A is held and switching back before release yields no extra A
  capture and no old callback. The current ready notification sequence is
  exactly B, A, revised A, B, C.
- Actual native trusted collapsed insertText on A and B: exactly the three
  checked authority recording commands for !, + and ?, with matching
  admitted revision, original literal visible text and measured caret.
  Host permission off/on retains the native element, and the separate
  detached old-element synthetic event invokes no command.
- Actual duplicate same-session adapter and already-owned root refusals;
  one connected current native attachment per scoped observation, no
  duplicate authority invocation. The fixture instruments actual event
  registration/removal on the owned DOM elements and samples peak connected
  ownership at registration and at each stage, not continuous arbitrary
  browser monitoring. Eight observed owned elements each registered and
  finally removed exactly the five native listeners.
- Real root C unmount/remount while its original capture is held. Only the
  current replacement attaches after release. Real D unmount before
  release produces no callback, owned child or command after settlement.
  Four caller-owned binding captures and subscriptions occur once each;
  invokes A/B/C/D are 2/1/0/0. Each caller binding detaches/releases once
  only on the explicit final caller-owned disposal.

The separate fresh actual diagnostic page retains the original guarded
direct-effect overlap failure (baseline-refused, then detached after first
capture settlement). It is a test-only contrast, not a second production
adapter. The earlier strict missing-implementation refusal and actual first
browser-driver keyword-argument failure are retained as distinct actual
Fail receipts. Wrong-browser and optimized checker controls had actual
exit 4 Not run. Both fresh actual positive/diagnostic page contexts served
only the exact local HTML and JS; two React DevTools informational messages
are retained, no warning or page error. The two actual native-text PNGs
are not product design or physical assistive-technology claims.

The browser recording is an original finite synthetic checked binding, not
actual Rust/WASM, a new document engine, rich block reconciliation, keyboard
scope beyond these inputs, desktop/mobile, SSR, IME, product performance
or browser general accessibility qualification. A later accepted DOM or
SDK source change must be explicitly assessed and requalified if relevant.

## Reproduce

Use the exact measured fixture source, pinned Bun and Chromium, explicitly
selected Playwright interpreter and an authorized exact preserved cache.
Supply a fresh external receipt directory:

```sh
"$PYTHON_WITH_PLAYWRIGHT" -B packages/react/tests/run-react-browser.py \
  --bun-executable "$BUN_EXECUTABLE" \
  --browser-executable "$BROWSER_EXECUTABLE" \
  --cache-dir "$VERIFIED_BUN_CACHE" \
  --receipt-dir "$FRESH_EXTERNAL_RECEIPT_DIR"
```

See [the exact qualification](evidence/qualification-v1.json) and compressed
current/historical receipts, actual graph metadata, safe raw logs and actual
synthetic screenshots. No compiled third-party code or public package
archive is tracked here.

Subsequent accepted #219 UI-only main d0a3c04356ad921ff1d2c075727664ebbb3b858e
is separately observed. Its 36 intervening paths are disjoint from the
measured React source; relevant DOM, SDK, root scripts and lock are
unchanged. Although the historical fixture's UI package manifest context
changed with the later UI export registration, the dependency groups and
the root lock remain exact. The separate isolated projected index
ea5dfc26b2ea3994ead38f0439599c1e0e77ea9f was not committed or hosted.
Actual pinned frozen offline root installation and root checker passed,
with complete declared graph 7 members / 3 edges / 0 violations and exact
index/working tree/lock before-after. The initial root-check attempt in
an uninstalled source-only fixture genuinely refused absent Bun types
(TS2688); its original output remains separately retained. This later root
check is not a browser rerun or a newer-source adapter qualification.
