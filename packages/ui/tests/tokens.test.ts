import { describe, expect, test } from "bun:test";
import {
  SEMANTIC_TOKEN_ROLES,
  SEMANTIC_THEMES,
  validateSemanticTokens,
  type SemanticTokenRole,
} from "../src/tokens";

const EXPECTED = {
  light: {
    canvas: "#ffffff", surface: "#f5f5f5", "surface-raised": "#ebebeb",
    text: "#171717", "text-secondary": "#525252", border: "#666666",
    focus: "#171717", hover: "#e5e5e5", pressed: "#d4d4d4", selection: "#d4d4d4",
    "selection-mark": "#171717", "solid-surface": "#171717", "solid-text": "#ffffff",
  },
  dark: {
    canvas: "#111111", surface: "#1d1d1d", "surface-raised": "#2a2a2a",
    text: "#f5f5f5", "text-secondary": "#c7c7c7", border: "#a0a0a0",
    focus: "#f5f5f5", hover: "#333333", pressed: "#414141", selection: "#414141",
    "selection-mark": "#f5f5f5", "solid-surface": "#f5f5f5", "solid-text": "#111111",
  },
} as const;

const ROLES = Object.keys(EXPECTED.light);
const MODES = ["light", "dark"] as const;

function luminance(color: string): number {
  const channels = [1, 3, 5].map(offset => parseInt(color.slice(offset, offset + 2), 16) / 255)
    .map(value => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
  return 0.2126 * channels[0]! + 0.7152 * channels[1]! + 0.0722 * channels[2]!;
}

function contrast(a: string, b: string): number {
  const x = luminance(a);
  const y = luminance(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

describe("UI-001 semantic grayscale registry", () => {
  test("exact two variants, thirteen ordered roles, immutable serializable data", () => {
    expect(Array.from<string>(SEMANTIC_TOKEN_ROLES)).toEqual(ROLES);
    expect(Object.keys(SEMANTIC_THEMES)).toEqual([...MODES]);
    expect(SEMANTIC_THEMES).toEqual(EXPECTED);
    expect(Object.isFrozen(SEMANTIC_TOKEN_ROLES)).toBe(true);
    expect(Object.isFrozen(SEMANTIC_THEMES)).toBe(true);
    for (const mode of MODES) {
      expect(Object.keys(SEMANTIC_THEMES[mode])).toEqual(ROLES);
      expect(Object.isFrozen(SEMANTIC_THEMES[mode])).toBe(true);
      expect(validateSemanticTokens(SEMANTIC_THEMES[mode])).toEqual({
        ok: true, tokens: EXPECTED[mode],
      });
    }
    expect(JSON.parse(JSON.stringify(SEMANTIC_THEMES))).toEqual(EXPECTED);
  });

  test("normalizes exact opaque uppercase hex without altering source or role order", () => {
    const uppercase = Object.fromEntries(Object.entries(EXPECTED.light).reverse()
      .map(([role, value]) => [role, value.toUpperCase()]));
    const before = JSON.stringify(uppercase);
    const result = validateSemanticTokens(uppercase);
    expect(result).toEqual({ ok: true, tokens: EXPECTED.light });
    if (!result.ok) throw new Error("valid registry unexpectedly refused");
    expect(Object.keys(result.tokens)).toEqual(ROLES);
    expect(Object.isFrozen(result.tokens)).toBe(true);
    expect(result.tokens).not.toBe(uppercase);
    expect(JSON.stringify(uppercase)).toBe(before);
  });

  test("refuses one chromatic UI role exactly, without treating authored content as UI", () => {
    const tokens = { ...EXPECTED.light, focus: "#224466" };
    const documentContent = { text: "Original synthetic colored text", color: "#224466" };
    const before = JSON.stringify(documentContent);
    expect(validateSemanticTokens(tokens)).toEqual({ ok: false, reason: "chromatic-role", role: "focus" });
    expect(tokens.focus).toBe("#224466");
    expect(JSON.stringify(documentContent)).toBe(before);
    expect(validateSemanticTokens(EXPECTED.light).ok).toBe(true);
  });

  test("rejects missing, extra and malformed semantic roles explicitly", () => {
    const missing = { ...EXPECTED.dark } as Record<string, unknown>;
    delete missing.border;
    expect(validateSemanticTokens(missing)).toEqual({ ok: false, reason: "missing-role", role: "border" });
    expect(validateSemanticTokens({ ...EXPECTED.dark, accent: "#aaaaaa" })).toEqual({
      ok: false, reason: "unknown-role", role: "accent",
    });
    for (const illegal of [null, 42, "#fff", "#111111ff", "rgb(17,17,17)", "#111111\n", "#zzzzzz"]) {
      expect(validateSemanticTokens({ ...EXPECTED.dark, text: illegal })).toEqual({
        ok: false, reason: "invalid-color", role: "text",
      });
    }
    for (const invalid of [null, [], 12, "not a registry"]) {
      expect(validateSemanticTokens(invalid)).toEqual({ ok: false, reason: "invalid-registry" });
    }
  });

  test("CSS declares exactly the same variables under only two theme attributes", async () => {
    const css = await Bun.file(new URL("../src/theme.css", import.meta.url)).text();
    const blocks = Array.from(css.matchAll(/\[data-solace-theme="(light|dark)"\]\s*\{([^}]*)\}/g));
    expect(blocks.map(match => match[1])).toEqual([...MODES]);
    expect(css.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\[data-solace-theme="(?:light|dark)"\]\s*\{[^}]*\}/g, "").trim()).toBe("");
    for (const [index, mode] of MODES.entries()) {
      const contents = blocks[index]![2]!;
      const declarations = contents.trim().split(";").map(line => line.trim()).filter(Boolean);
      expect(declarations).toEqual(ROLES.map(role => `--solace-${role}: ${EXPECTED[mode][role as SemanticTokenRole]}`));
    }
  });

  test("all 37 accepted contrast input pairs meet their unrounded thresholds per variant", () => {
    const ordinary = ["canvas", "surface", "surface-raised", "hover", "pressed", "selection"] as const;
    const minimums = {
      text: 4.5, "text-secondary": 4.5, border: 3,
      focus: 3, "selection-mark": 3, "solid-surface": 3,
    } as const;
    for (const mode of MODES) {
      const theme = SEMANTIC_THEMES[mode];
      let count = 0;
      for (const [foreground, minimum] of Object.entries(minimums)) {
        for (const background of ordinary) {
          expect(contrast(theme[foreground as SemanticTokenRole], theme[background])).toBeGreaterThanOrEqual(minimum);
          count++;
        }
      }
      expect(contrast(theme["solid-text"], theme["solid-surface"])).toBeGreaterThanOrEqual(4.5);
      expect(count + 1).toBe(37);
    }
  });
});
