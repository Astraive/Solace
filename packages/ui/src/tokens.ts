/** Existing data-only token entry; validation and canonical data stay host-neutral. */
import {
  SEMANTIC_TOKEN_ROLES,
  type GrayscaleColor,
  type SemanticThemeTokens,
  type SemanticTokenRole,
} from "./token-data";

export {
  SEMANTIC_TOKEN_ROLES,
  SEMANTIC_THEMES,
  type GrayscaleColor,
  type SemanticThemeMode,
  type SemanticThemeTokens,
  type SemanticTokenRole,
} from "./token-data";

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
