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

export type SemanticTokenValidation =
  | { readonly ok: true; readonly tokens: SemanticThemeTokens }
  | { readonly ok: false; readonly reason: "invalid-registry" }
  | { readonly ok: false; readonly reason: "unknown-role"; readonly role: string }
  | {
      readonly ok: false;
      readonly reason: "missing-role" | "invalid-color" | "chromatic-role";
      readonly role: SemanticTokenRole;
    };

const ROLE_SET: ReadonlySet<string> = new Set(SEMANTIC_TOKEN_ROLES);

function isGrayscale(value: string): value is GrayscaleColor {
  const byte = value.slice(1, 3);
  return value.length === 7 && /^#[0-9a-f]{6}$/.test(value)
    && byte === value.slice(3, 5) && byte === value.slice(5, 7);
}

/**
 * Validate an explicitly supplied UI token record, never user document data.
 * Accept six-digit opaque hex (either casing), return a canonical frozen copy.
 * A refusal identifies the first violated role in deterministic order.
 */
export function validateSemanticTokens(input: unknown): SemanticTokenValidation {
  if (typeof input !== "object" || input === null || Array.isArray(input)) {
    return { ok: false, reason: "invalid-registry" };
  }
  const prototype = Object.getPrototypeOf(input);
  if ((prototype !== Object.prototype && prototype !== null)
      || Object.getOwnPropertySymbols(input).length !== 0) {
    return { ok: false, reason: "invalid-registry" };
  }
  for (const role of SEMANTIC_TOKEN_ROLES) {
    if (!Object.hasOwn(input, role)) {
      return { ok: false, reason: "missing-role", role };
    }
  }
  // Unknown own names are sorted so insertion order never changes a refusal.
  const extra = Object.getOwnPropertyNames(input).filter(role => !ROLE_SET.has(role)).sort()[0];
  if (extra !== undefined) {
    return { ok: false, reason: "unknown-role", role: extra };
  }
  const tokens: Partial<Record<SemanticTokenRole, GrayscaleColor>> = {};
  for (const role of SEMANTIC_TOKEN_ROLES) {
    const field = Object.getOwnPropertyDescriptor(input, role);
    const value: unknown = field?.value;
    if (!field?.enumerable || !("value" in field) || typeof value !== "string"
        || value.length !== 7 || !/^#[0-9a-fA-F]{6}$/.test(value)) {
      return { ok: false, reason: "invalid-color", role };
    }
    const normalized = value.toLowerCase();
    if (!isGrayscale(normalized)) {
      return { ok: false, reason: "chromatic-role", role };
    }
    tokens[role] = normalized;
  }
  return { ok: true, tokens: Object.freeze(tokens as Record<SemanticTokenRole, GrayscaleColor>) };
}
