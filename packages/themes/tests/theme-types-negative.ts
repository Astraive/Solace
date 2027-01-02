/** Unsuppressed independent negative compiler inputs; this file must not typecheck. */
import { defineTheme } from "../src/define-theme";
import { authoredTheme, themeFixture as f } from "./theme-fixture";

const { canvas: omittedCanvas, ...withoutCanvas } = f.tokens.colors;
void omittedCanvas;
// missing-required-role
defineTheme({ ...f, tokens: { ...f.tokens, colors: withoutCanvas } });
// unknown-unqualified-role
defineTheme({ ...f, tokens: { ...f.tokens, colors: { ...f.tokens.colors, accent: "#777777" } } });
// wrong-unit
defineTheme({ ...f, tokens: { ...f.tokens, spacing: { ...f.tokens.spacing, medium: { unit: "ms", value: 8 } } } });
// alias-unknown
defineTheme({ ...f, tokens: { ...f.tokens, spacing: { ...f.tokens.spacing, "lab.gap": { kind: "alias", role: "lab.unregistered" } } } });
// alias-cross-family
defineTheme({ ...f, tokens: { ...f.tokens, spacing: { ...f.tokens.spacing, "lab.gap": { kind: "alias", role: "lab.ink" } } } });
// raw-string-alias
defineTheme({ ...f, tokens: { ...f.tokens, spacing: { ...f.tokens.spacing, "lab.gap": "medium" } } });
// nested-color-unknown
defineTheme({ ...f, tokens: { ...f.tokens, surfaces: { ...f.tokens.surfaces, "lab.panel": { ...f.tokens.surfaces["lab.panel"], foreground: { kind: "color-ref", role: "lab.unregistered" } } } } });
// reserved-namespace
defineTheme({ ...f, tokens: { ...f.tokens, colors: { ...f.tokens.colors, "solace.extra": "#777777" } } });
// chromatic-literal
defineTheme({ ...f, tokens: { ...f.tokens, colors: { ...f.tokens.colors, canvas: "#ff0000" } } });
// readonly-write
authoredTheme.tokens.colors.canvas = "#000000";
