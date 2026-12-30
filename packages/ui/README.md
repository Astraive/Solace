# Solace UI semantic tokens

This is the first narrow implementation of the [UI-001 semantic token
contract](../../docs/design/monochrome-token-contract.md), under
[UI-002](https://github.com/Astraive/Solace/issues/211). It is a private
workspace member, not a published package or component library.

## Use the data without a UI framework

```ts
import { SEMANTIC_THEMES, SEMANTIC_TOKEN_ROLES } from "solace-ui/tokens";

const colors = SEMANTIC_THEMES.dark;
const text = colors.text;
```

The separately exported token entry has no dependencies, React, DOM,
component, document-engine or CSS imports. Both frozen token objects have
the same thirteen semantic properties. Values are canonical opaque
six-digit grayscale sRGB hex. The `GrayscaleColor`,
`SemanticThemeTokens`, `SemanticThemeMode` and `SemanticTokenRole` types
allow a host to consume the data independently of a renderer. This does
not establish a native-runtime support claim or authorize a new package
dependency edge.

The optional `validateSemanticTokens(input)` helper checks a plain
serializable **UI-only** token record. It refuses missing and extra roles,
invalid colors, and chromatic values with a structured reason and the
affected role when applicable. It accepts six-digit hex only, normalizes
case, and returns a new frozen record in the declared role order. It
doesn't change the source record. It is not a document color validator,
a CSS parser, or a user-data admission boundary.

## Native-compatible data resolver

[UI-003](https://github.com/Astraive/Solace/issues/212) keeps the
canonical role and color table in the internal, platform-neutral
`src/token-data.ts`. The existing public-within-workspace
`solace-ui/tokens` subpath re-exports that exact data with the unchanged
UI-only validator. It does not add native, DOM, React or stylesheet
dependencies. Both modes can be serialized as plain role-to-color
records and consumed by a host's own renderer.

An absent role is an invalid **whole** candidate. The validator reports
`missing-role` and names the missing semantic role; it does not create
a replacement value, select a neighboring state or silently inherit from
the other theme. A host can retain a previously validated whole snapshot
or explicitly decline the invalid input. A document's user-authored
colors are not part of this validation.

The original UI-003 fixture builds a single local JavaScript artifact
from the actual token entry using the pinned Bun. The actual emitted
entrypoint manifest records its direct and transitive module closure
and confirms a single JavaScript output without external imports.
Separate synthetic
native-style and actual browser CSSOM resolvers load those same bytes.
They resolve both themes and compare all 26 role names, canonical values
and numerical sRGB relative luminance (absolute tolerance 1e-12).
A missing `selection-mark` in either theme is a typed refusal with no
replacement snapshot; the earlier valid snapshot stays unchanged.
The browser observes actual computed color values, whereas the native-
style fixture runs in Bun with no renderer or CSS dependency. This is
not an actual React Native/device run, platform font comparison, npm
tarball or package release.

To reproduce the focused verification, use the pinned Bun and explicitly
selected verified Playwright interpreter/browser from the scoped fixture
toolchain; supply a fresh external receipt directory:

```sh
bun run --cwd packages/ui test
bun test packages/ui/tests/native-token-entry.test.ts
"$PYTHON_WITH_PLAYWRIGHT" packages/ui/tests/run-native-token-resolvers.py \
  --bun-executable "$BUN_EXECUTABLE" \
  --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$RECEIPT_DIR"
```

## Opt into CSS explicitly

A web host that chooses the stylesheet can explicitly import
`solace-ui/theme.css` (or link the stylesheet as an asset) and set
`data-solace-theme="light"` or `data-solace-theme="dark"` on its own UI
scope.

```html
<section data-solace-theme="light">
  <button type="button" style="color:var(--solace-text);
      background-color:var(--solace-surface)">Example label</button>
</section>
```

The stylesheet declares **only** `--solace-<role>` custom properties under
the two theme attributes. There are no global selectors or direct style
rules. An explicit nested theme overrides inherited variables; unrelated
siblings and unscoped hosts do not acquire those values. Hosts use the
variables for their authored chrome. Theme selection does not rewrite,
normalize or serialize a document's own inline colors, images or content.
Do not apply this UI validator to user content.

The role data and CSS use the exact accepted UI-001 values. The 37
required opaque contrast pairs per mode are audited using unrounded sRGB
relative luminance. This arithmetic and the scoped browser fixture do not
qualify focus affordances, controls, real assistive technology, desktop
WebView, native surfaces, or component-level WCAG conformance. The
stylesheet does not disable the browser's forced-color adjustment;
actual component state cues and system-role mapping are future work.

## Verification and boundaries

The original synthetic local fixture exercises an unscoped host, two
sibling theme scopes and a nested scope. It first observes the absence
of token variables without opt-in CSS, then switches the parent and
nested theme, removes the nested theme to confirm inheritance, and
restores the parent. It checks all thirteen computed variables and
explicit UI color pairs, and preserves the text and exact inline colors
of four chromatic authored-content controls across ordinary modes.
In forced-colors mode the browser is free to choose display colors;
the authored inline declarations remain untouched.

The original UI-002 token/CSS fixture did not include React wrappers.
No typography, logo or global palette migration, runtime persistence,
production editor or device qualification is in scope here. The [approved branding](../../docs/branding/README.md) remains
separate.

Reproduce focused checks with the exact workspace-pinned Bun and the
reviewed local Chromium and Playwright. Set `PYTHON_WITH_PLAYWRIGHT`,
`BROWSER_EXECUTABLE` and `RECEIPT_DIR` to the verified interpreter,
verified executable and a fresh external output directory respectively.
The system Python is not assumed to contain Playwright.

```sh
bun run --cwd packages/ui test
bun packages/ui/tests/token-observations.ts
"$PYTHON_WITH_PLAYWRIGHT" packages/ui/tests/run-theme-browser.py \
  --browser-executable "$BROWSER_EXECUTABLE" \
  --receipt-dir "$RECEIPT_DIR"
```

The actual qualification receipt records the reviewed source identity,
observations and exclusions; source-level promises are not a rendered
application, released API or broader platform claim.


## Scoped React theme preference (UI-004)

The separate local web entry `solace-ui/theme` supplies a controlled
`ThemeProvider` with `preference="light" | "dark" | "system"`. The host
explicitly imports the existing `solace-ui/theme.css` and uses its semantic
variables for chrome. The provider renders only its own scoped wrapper; it
does not set a theme on the host page or rewrite content.

For SSR, supply the same `initialSystemTheme="light" | "dark"` on the server
and first client render when the host already knows its system preference.
The deterministic fallback is light. Explicit preferences ignore that hint.
A system-controlled scope reads the real media preference after hydration
and subscribes to its changes; switching that scope to an explicit mode
or unmounting removes the media listener. No observer is registered for
explicit preferences. Each root has its own controlled preference. The
entry does not read global document or storage at import, persist a setting,
or establish a global theme.

```tsx
import { ThemeProvider } from "solace-ui/theme";
import "solace-ui/theme.css";

<ThemeProvider preference="system" initialSystemTheme="light">
  <section style={{ color: "var(--solace-text)", background: "var(--solace-canvas)" }}>
    Editor chrome
  </section>
</ThemeProvider>
```

This private, source-only web entry has an exact React 19.3.1 peer and uses
React itself. ReactDOM 19.3.1 and the exact matching type-development pins
are test-host dependencies only; the platform-neutral `./tokens` export
and standalone CSS are unchanged. The UI-004 local test does not establish
desktop WebView, native, published package, Vercel UI SDK or actual editor
support. See the [exact synthetic SSR/hydration qualification](tests/theme-provider/evidence/README.md).

### Web-only button actions

`solace-ui/buttons` exposes the named native Button and IconButton wrappers.
Opt into `solace-ui/buttons.css` with the existing theme scope. See the
[button contract, supported local evidence, and exact beta dependency scope](tests/buttons/evidence/README.md).
The token subpath remains independent of these web controls.
