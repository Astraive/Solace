import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { GlyphValidationError, validateGlyphRegistry } from "../scripts/validate-glyphs.ts";

const root = fileURLToPath(new URL("../", import.meta.url));
const concepts = ["bold", "italic", "underline", "strikethrough", "inline-code", "link"] as const;
type Entry = { source: string; revision: number; bytes: number; sha256: string; provenance: {
  origin: string; author: string; construction: string; direction: string; grammarRevision: string;
  unresolvedRights: string[]; review: { scope: string };
}};
type Registry = { schemaVersion: number; scope: string; glyphs: Record<string, Record<string, Entry>> };
function registry(): Registry { return JSON.parse(validateGlyphRegistry(root)) as Registry; }

for (const concept of concepts) {
  test(`${concept} has one default original formatting source`, () => {
    const result = registry();
    expect(result.scope).toBe("catalog");
    const variants = result.glyphs[concept];
    expect(variants).toBeDefined();
    if (!variants) throw new Error(`missing formatting concept ${concept}`);
    expect(Object.keys(variants)).toEqual(["default"]);
    const entry = variants.default!;
    expect(entry.source).toBe(`glyphs/${concept}.svg`);
    expect(entry.revision).toBe(1);
    const actual = readFileSync(resolve(root, entry.source));
    expect(actual.byteLength).toBe(entry.bytes);
    expect(createHash("sha256").update(actual).digest("hex")).toBe(entry.sha256);
    expect(entry.provenance.origin).toBe("independent-original-solace");
    expect(entry.provenance.grammarRevision).toBe("ICON-001@1");
    expect(entry.provenance.author).toBe("NeerajCodz");
    expect(entry.provenance.direction).toBe("fixed");
    expect(entry.provenance.unresolvedRights).toEqual([]);
    expect(entry.provenance.review.scope).toBe("source-reviewed");
    expect(entry.provenance.construction.trim().length).toBeGreaterThan(45);
  });
}

test("formatting concepts have distinct exact authored source bytes", () => {
  const actual = registry();
  const hashes = concepts.map(concept => actual.glyphs[concept]?.default?.sha256);
  expect(hashes.every(value => typeof value === "string")).toBe(true);
  expect(new Set(hashes).size).toBe(concepts.length);
});

// A disposable contrast derived solely from the actual original inline-code
// source, with its digest recomputed, so the real paint guard must refuse the
// mismatched stroke (rather than succeeding by detecting a stale hash).
test("inline-code default rejects an independently re-pinned inconsistent weight", () => {
  const original = registry();
  const row = structuredClone(original.glyphs["inline-code"]!);
  const entry = row.default!;
  const source = readFileSync(resolve(root, entry.source), "utf8");
  const altered = source.replace('stroke-width="2"', 'stroke-width="3"');
  expect(altered).not.toBe(source);
  entry.bytes = Buffer.byteLength(altered);
  entry.sha256 = createHash("sha256").update(altered).digest("hex");
  const copy = mkdtempSync(resolve(tmpdir(), "solace-icon004-weight-"));
  try {
    mkdirSync(resolve(copy, "glyphs"));
    writeFileSync(resolve(copy, entry.source), altered);
    writeFileSync(resolve(copy, "glyphs.json"), JSON.stringify({
      schemaVersion: original.schemaVersion, scope: original.scope, glyphs: { "inline-code": row },
    }));
    try { validateGlyphRegistry(copy); }
    catch (error) {
      expect(error).toBeInstanceOf(GlyphValidationError);
      expect((error as GlyphValidationError).glyph).toBe("inline-code/default");
      expect((error as GlyphValidationError).code).toBe("invalid-paint");
      expect(readFileSync(resolve(root, entry.source), "utf8")).toBe(source);
      return;
    }
    throw new Error("Inconsistent default weight was admitted");
  } finally { rmSync(copy, { recursive: true, force: true }); }
});
