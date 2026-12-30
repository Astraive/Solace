import { expect, test } from "bun:test";
import * as entry from "solace-ui/tokens";
import {
  SEMANTIC_THEMES as dataThemes,
  SEMANTIC_TOKEN_ROLES as dataRoles,
  type GrayscaleColor,
  type SemanticTokenRole,
} from "../src/token-data";

test("the existing token entry shares one platform-neutral data registry", () => {
  expect(Object.keys(entry).sort()).toEqual([
    "SEMANTIC_THEMES", "SEMANTIC_TOKEN_ROLES", "validateSemanticTokens",
  ]);
  expect(entry.SEMANTIC_THEMES).toBe(dataThemes);
  expect(entry.SEMANTIC_TOKEN_ROLES).toBe(dataRoles);
  expect(dataRoles).toHaveLength(13);
  expect(Object.isFrozen(dataThemes)).toBe(true);
  for (const mode of ["light", "dark"] as const) {
    const serialized = JSON.parse(JSON.stringify(dataThemes[mode]));
    expect(Object.keys(serialized)).toEqual(Array.from<string>(dataRoles));
    expect(entry.validateSemanticTokens(serialized)).toEqual({
      ok: true, tokens: entry.SEMANTIC_THEMES[mode],
    });
    const sample: GrayscaleColor = dataThemes[mode].canvas;
    expect(sample).toBe(entry.SEMANTIC_THEMES[mode].canvas);
  }
});

test("a native consumer payload missing one role cannot silently resolve another state", () => {
  const role: SemanticTokenRole = "selection-mark";
  for (const mode of ["light", "dark"] as const) {
    const valid = entry.SEMANTIC_THEMES[mode];
    const missing: Partial<Record<SemanticTokenRole, GrayscaleColor>> = { ...valid };
    delete missing[role];
    const before = JSON.stringify(missing);
    const result = entry.validateSemanticTokens(missing);
    expect(result).toEqual({ ok: false, reason: "missing-role", role });
    expect(Object.hasOwn(result, "tokens")).toBe(false);
    expect(JSON.stringify(missing)).toBe(before);
    expect(entry.SEMANTIC_THEMES[mode]).toBe(valid);
  }
});
