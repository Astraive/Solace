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

No typography, logo or global palette migration, no runtime persistence,
no React wrappers, and no production editor or device qualification are
in scope. The [approved branding](../../docs/branding/README.md) remains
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
