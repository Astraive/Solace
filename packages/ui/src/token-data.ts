/** Platform-neutral UI chrome only; no document, DOM, component or CSS import. */
export const SEMANTIC_TOKEN_ROLES = Object.freeze([
  "canvas", "surface", "surface-raised", "text", "text-secondary", "border",
  "focus", "hover", "pressed", "selection", "selection-mark", "solid-surface",
  "solid-text",
] as const);

export type SemanticTokenRole = (typeof SEMANTIC_TOKEN_ROLES)[number];
export type SemanticThemeMode = "light" | "dark";

type HexDigit = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
  | "a" | "b" | "c" | "d" | "e" | "f";
type HexByte = `${HexDigit}${HexDigit}`;
/** Canonical opaque six-digit sRGB hex, with equal red, green and blue bytes. */
export type GrayscaleColor = { [Byte in HexByte]: `#${Byte}${Byte}${Byte}` }[HexByte];
export type SemanticThemeTokens = Readonly<Record<SemanticTokenRole, GrayscaleColor>>;

export const SEMANTIC_THEMES = Object.freeze({
  light: Object.freeze({
    canvas: "#ffffff",
    surface: "#f5f5f5",
    "surface-raised": "#ebebeb",
    text: "#171717",
    "text-secondary": "#525252",
    border: "#666666",
    focus: "#171717",
    hover: "#e5e5e5",
    pressed: "#d4d4d4",
    selection: "#d4d4d4",
    "selection-mark": "#171717",
    "solid-surface": "#171717",
    "solid-text": "#ffffff",
  } satisfies SemanticThemeTokens),
  dark: Object.freeze({
    canvas: "#111111",
    surface: "#1d1d1d",
    "surface-raised": "#2a2a2a",
    text: "#f5f5f5",
    "text-secondary": "#c7c7c7",
    border: "#a0a0a0",
    focus: "#f5f5f5",
    hover: "#333333",
    pressed: "#414141",
    selection: "#414141",
    "selection-mark": "#f5f5f5",
    "solid-surface": "#f5f5f5",
    "solid-text": "#111111",
  } satisfies SemanticThemeTokens),
} satisfies Readonly<Record<SemanticThemeMode, SemanticThemeTokens>>);
