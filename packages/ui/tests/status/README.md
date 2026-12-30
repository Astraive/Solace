# UI-012: passive status and notification region

The private `solace-ui/status` web entry exposes `StatusMessage`,
`NotificationRegion`, and the immutable notification-queue functions and
types. Opt into `solace-ui/status.css` in an existing scoped Solace theme.
The renderer consumes caller-owned state and an explicit dismissal callback.
There is no document-engine, persistence, cross-tab dispatch or global
notification service here.

## Version-matched native fallback

The actual accepted installed `@ui-sdk/core` and `@ui-sdk/react` packages are
**0.1.0-beta.26**. The exact installed React Toast documentation
(`docs/components/toast.md`, SHA-256
`50dc42b565ae8ab233a41b9f224d97109f66773f8f236bd0cd6854029a625d19`)
and declaration (`dist/toast.d.ts`,
`e2b77d8a73053be034a7a0931735053f594a0bb468508738347bfc9adec177df`)
were reviewed. The documented Toast composition owns its queue, dismissal
lifetime, shared announcement regions, and focus/keyboard navigation. Its
persistent and shortcut-disable options do not remove the separate queue
and announcement ownership. Solace already owns the authoritative
controlled queue, so a second queue and announcement owner would work
against the duplicate and focus contracts. UI-012 therefore deliberately
selects native HTML/ARIA live regions, not an untested vendor Toast adapter.
The synchronous dismiss action is also deliberately a named native button:
the separately qualified UI-005 Button includes SDK Promise pending and
its own status announcement, which would add unwanted announcement owners
to these passive rows. No UI SDK module is imported by this status entry or
its actual isolated browser bundle. Vendor Toast and agent-action
integration are not qualified by this choice.

- Inline states carry readable Pending, Success or Error text and distinct
  optional decorative glyphs. Urgency is explicit and failure-only. Polite
  states use native `role=status`, urgent failures `role=alert`.
- The visible queue is not a live region. Two persistent, initially empty,
  atomic native status/alert regions carry only the selected channel's
  sequence-keyed text child. The native roles supply politeness; there is
  no redundant explicit `aria-live` on the alert. ARIA and mutation
  evidence is not a screen reader speech recording.
- An exact stable-ID replay preserves both announcement identities. A new
  accepted change advances just one channel, including same-text changes
  with distinct IDs and a reissue after dismissal. Dismissal does not create
  or clear an announcement. Old live text is historical output, not a
  current visible row. Batched React updates may coalesce; evidence covers
  separately committed fixture updates, not guaranteed speech or delivery
  of every intermediate batched event.
- The host owns updates and explicit dismissal. Passive notifications never
  focus an editor, row or button. A focused user dismissal can restore the
  host's connected `returnFocusRef` only after the row disappears and if
  focus did not move elsewhere. Ordinary native Tab and Enter operate a
  named button; no automatic dismissal timer or global key shortcut exists.
- Scoped grayscale CSS uses the accepted solid-surface/text pair for urgent
  chrome. The visible 2 CSS pixel outer focus outline has a clear 2 pixel
  offset: ordinary rows use `focus`, and inverse urgent rows use the
  opposite `solid-text` color against the actual adjacent row. The browser
  system Highlight takes precedence in forced colors. Reduced motion
  disables the button hover transition. Authored document colors are not
  rewritten; no global style reset is installed.

## Final joined actual evidence

The measured public-entry source is `5e15a9540467d87e6c7437541bb5c920b5c42870`,
tree `dbbdf794b9f02ce27fd319c724dee137c9cca4bb`, on actual accepted UI-005
main `88775e70f9efc6a81a045e1b359f6d3ad3ed9f8d`, tree
`2f4f33440bfeabbff2c8bdac7346efc90d076076`. The actual hosted dependency-only
ancestor is `d2560175c8a904da125a5d83708076de0b309ccd`, tree
`60a43fb66991416a6c83065c48dfa7f4de55dd3b`. No new dependency or root lock
change: exact frozen Bun lock
`2096a41173fc20fb06d95ad0f93bd9395f64083cf924c82ac18977f74adb8f57`.
The standard UI test command and web compiler now include the explicit
status entry and tests; prior native-compatible tokens and UI-005 exports
and dependencies are unchanged.

The [original synthetic staged oracle](expected-v1.json) and
[provenance](provenance.json) distinguish exact historical accepted source
and current inputs. The full [actual browser receipt](evidence/current/browser-receipt.json.gz)
is deterministic lossless gzip. Its uncompressed 66,841 bytes have SHA-256
`f5f8ca73a2a649c7cd5e0821a6fb199e750fd6a4904f7d42efdd7e62fb54041a`.
The independently verified actual pinned sandbox Chromium 156.0.8078.159
observed 16 separately committed normal stages plus one separate actual
forced-colors observation. Five polite and two urgent text-child additions
occurred at seven distinct accepted updates. Duplicate pending/urgent,
programmatic and keyboard dismissal, refused urgent pending, editor Escape,
theme change and deliberate focus navigation generated zero live-region
mutations. A dismissed/reissued save, a distinct ID with identical text and
the dark urgent reissue each produced a real intended replacement. Both
announcement containers remained identical and connected.

Actual region accessibility snapshots retain one status and one alert,
named native dismiss buttons and no decorative glyphs; the independent
inline example has two status roles and one alert, with readable text and
no decorative glyph in its accessibility snapshot. Real light Tab navigated
from the editor through urgent and ordinary dismissal controls; Enter
removed the urgent row and restored editor focus with selection `[2,7]`.
Passive updates preserved original editor value/focus/selection. Final
intentional dark Tab navigation left focus on the urgent dismiss control.
Computed focus contrast against the adjacent row was 16.44:1 (ordinary)
and 17.93:1 (urgent) in light, 15.46:1 and 17.32:1 in dark; actual width and
offset were both 2 pixels. The real forced-colors observation used the UA
system Highlight on both ordinary and inverse focused buttons, kept explicit
cues and native roles, and changed no underlying authored text/style or
announcement state. This does not assert a numeric result for arbitrary
system palettes. The actual reduced-motion duration was zero. All normal
computed status/button text pairs met 4.5:1. Original chromatic author and
unscoped inline values were not changed.

Inspect the real synthetic-host [light urgent](evidence/current/urgent-import-error.png),
[dark urgent keyboard focus](evidence/current/dark-keyboard-focus.png) and
[forced-colors focus](evidence/current/forced-focus.png) screenshots. These
are not production editor screenshots. The actual
[compiler metadata](evidence/current/client-metafile.json) shows 13 modules
including the public status entry, one browser output, no output imports,
and no vendor UI SDK import. All four traffic paths were local (`/`,
`/theme.css`, `/status.css`, `/client.js`); there were zero page and console
errors. The actual standard UI suite passed 31/31 (299 expectations), root
bootstrap 17/17, hooks 19/19 and exact [declared graph](evidence/current/declared-graph.json)
Pass, six members/three existing Cargo edges/no violations. Missing public
entry and outside-focus rule were genuine separate RED controls. The
[missing-browser](evidence/current/missing-browser-receipt.json) and
[optimized Python](evidence/current/optimized-python-receipt.json) actual
preflight refusals are `Not run`, not a runtime result. See the
[final scoped qualification](evidence/current/qualification-v1.json).

## Preserved provisional evidence (not reattributed)

The prior source-only measurement was exact local `8eb7ef8` on provisional
dependency-only source. Its original [browser receipt](evidence/browser-receipt.json),
[qualification](evidence/qualification-v1.json), [original stage oracle](evidence/provisional-source-expected-v1.json),
[original provenance](evidence/provisional-source-provenance.json) and
[archival original README text](evidence/provisional-source-README.txt) are
retained separately. It observed 14 stages, five polite and one urgent
addition, and did not qualify a public package entry. The final evidence
uses the new genuinely measured joined source, not a relabeling of that
provisional run. The archive text filename was normalized after measurement
without changing its bytes; the historical measured pin is retained in the
receipt and the final metadata records the path-only relocation.

To repeat the final scoped checks at the exact measured source, use the
previously verified frozen dependency cache (scripts ignored), pinned Bun
and Chromium, and the verified Python environment containing Playwright
1.62.0. The receipt directory must be a fresh external directory.

```sh
"$BUN_EXECUTABLE" check --no-script -p packages/ui/tests/status/tsconfig.json
"$BUN_EXECUTABLE" test packages/ui/tests/notification-state.test.ts packages/ui/tests/status.test.tsx
"$PYTHON_WITH_PLAYWRIGHT" packages/ui/tests/status/run-status-browser.py \
  --bun-executable "$BUN_EXECUTABLE" --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$RECEIPT_DIR"
```

No physical screen-reader speech, desktop WebView/native device, actual
editor, generic accessibility certification, external agent actions, or
public registry distribution is asserted.
