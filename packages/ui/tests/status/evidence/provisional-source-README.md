# UI-012: passive status and notification region

This scoped implementation provides an inline `StatusMessage`, a controlled
`NotificationRegion`, and the immutable Solace notification queue. The
renderer consumes a caller-owned queue and explicit dismissal callback.
It is a web DOM primitive, not document engine state or distributed delivery.
There are no release, registry, desktop WebView, or native-device claims.

## Version-matched native fallback

The reviewed, actually installed packages are `@ui-sdk/core` and
`@ui-sdk/react` **0.1.0-beta.26**. The exact installed React Toast documentation
(`docs/components/toast.md`, SHA-256
`50dc42b565ae8ab233a41b9f224d97109f66773f8f236bd0cd6854029a625d19`) and
its declaration (`dist/toast.d.ts`,
`e2b77d8a73053be034a7a0931735053f594a0bb468508738347bfc9adec177df`)
were reviewed. The documented Toast composition owns its queue, dismissal
lifetime, shared announcement regions, and focus/keyboard navigation. Its
persistent and shortcut-disable options do not remove the separate queue
and announcement ownership. Putting it alongside the actual Solace
controlled queue would make duplicate delivery and focus behavior harder
to guarantee. UI-012 therefore deliberately selects the native HTML/ARIA
fallback, not an untested vendor Toast adapter. No UI SDK module is imported
by these components or the actual isolated browser bundle. Vendor Toast and
agent-action integration are **not qualified** by this choice.

- Inline states carry readable Pending, Success, or Error text and distinct
  optional decorative glyphs. Urgency must be requested explicitly for a
  failure; polite states use `role=status`, urgent failures `role=alert`.
- The visible queue is not a live region. Two persistent, initially empty,
  atomic native status/alert regions carry only the selected channel's
  sequence-keyed text child. There is no extra explicit `aria-live` on the
  alert; the native role supplies its politeness. ARIA and mutation evidence
  is not a screen reader speech recording.
- Exact stable-ID replay preserves both announcement identities. Distinct
  accepted changes create a new sequence on just one channel (even if the
  text is identical); dismissal does not create or clear an announcement.
  The old live text is historical output, not a current visible queue item.
  A host should deliver ordinary distinct changes at committed render steps;
  React batching can coalesce updates, so this does not promise every
  intermediate event is spoken or physically notified.
- A caller owns queue updates and explicit dismissal. Passive notifications
  do not focus the editor, a notification, or a button. A focused user
  dismissal can restore the host-owned connected `returnFocusRef` only after
  the row disappears and only if focus has not moved elsewhere. The region
  installs no auto-dismiss timer or global keyboard shortcuts. A named
  `button` is keyboard reachable by normal native Tab navigation.
- `status.css` contains only the new Solace-owned attributes and grayscale
  role variables. Urgent chrome uses the accepted solid-surface/text pair;
  authored colors are not rewritten. The button's small hover transition
  is disabled when reduced motion is requested. Consumers must opt into
  their own existing scoped theme and these styles; no global reset.

## Exact measured provisional source

The measured source `8eb7ef8d9af85be307a40eb60aa90e1d37ec0d8b`
(tree `6289407afc59dd73094cbb34baf95f7beba07619`) uses the exact
reviewed dependency-only `f3b48fc7ee60d87f426920c4c929a276af0de044`
(tree `60a43fb66991416a6c83065c48dfa7f4de55dd3b`) with frozen Bun lock
`2096a41173fc20fb06d95ad0f93bd9395f64083cf924c82ac18977f74adb8f57`.
The new components were exercised through scoped local source imports; this
measurement is not an exported package entry qualification. Integration of
package registration/exports is a separate serial step on actual accepted
main. No shared manifest, lock, theme, provider or existing compiler config
was changed by this measured UI-012 source.

The [original synthetic stage oracle](expected-v1.json), [exact provenance](provenance.json)
and [actual browser receipt](evidence/browser-receipt.json) retain the
specific admitted fixture. The pinned real sandbox Chromium 156.0.8078.159
observed all 14 separately committed stages. There were exactly five polite
and one urgent text-child additions in six observer callbacks. Exact duplicate
pending/urgent replay, programmatic and keyboard dismissal, refused urgent
pending, editor Escape and theme change generated no live-region mutation.
A dismissed/reissued save and a distinct ID with identical text each created
one real replacement. Both channel containers stayed connected and identical.
The actual region AX tree retained one status and one alert, named native
dismiss buttons and no decorative glyphs. Real Tab to the first dismiss
button showed focus-visible outline; Enter removed the error row and restored
the editor's original selection 2..7. All other observations retained that
editor focus and selection. Light/dark monochrome status/button text exceeded
4.5:1 on the actual computed surfaces; the separate authored and unscoped
chromatic inline values stayed byte/visually unchanged. Reduced motion
produced an actual zero button transition duration. The [light urgent](evidence/urgent-import-error.png)
and [dark](evidence/dark-opt-in.png) screenshots show only the original test
host, not a proposed production editor layout.

The exact client closure was 12 modules, one browser output, no output
imports, and no vendor UI SDK import; the [compiler metadata](evidence/client-metafile.json)
records the actual closure. All four browser traffic paths were local
(`/`, `/theme.css`, `/status.css`, `/client.js`), with zero page/console
errors. The native source type and recording/SSR tests passed 12/12, existing
UI regression 13/13 and root bootstrap 17/17. Prior missing component RED
was retained by exact log digest, followed by genuine tests. Missing browser
and optimized Python are separate actual [Not run](evidence/missing-browser-receipt.json)
and [Not run](evidence/optimized-python-receipt.json) controls, not runtime
qualification. See [scoped qualification](evidence/qualification-v1.json).

To repeat against the pinned source, use the previously verified frozen local
Bun/dependency cache (no scripts), Playwright 1.62.0 Python and Chromium paths.
Use a new external receipt directory. These commands do not publish anything:

```sh
"$BUN_EXECUTABLE" check --no-script -p packages/ui/tests/status/tsconfig.json
"$BUN_EXECUTABLE" test packages/ui/tests/notification-state.test.ts packages/ui/tests/status.test.tsx
"$PYTHON_WITH_PLAYWRIGHT" packages/ui/tests/status/run-status-browser.py \
  --bun-executable "$BUN_EXECUTABLE" --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$RECEIPT_DIR"
```
