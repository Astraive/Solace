import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { validateGlyphRegistry } from "../scripts/validate-glyphs";

const root = fileURLToPath(new URL("..", import.meta.url));
const suite: { entries: { concept: string; label: string }[]; pairs: string[][] } =
  JSON.parse(readFileSync(new URL("./visual/edit-actions.json", import.meta.url), "utf8"));

test("the five initial editing actions have independent registered default sources", () => {
  const manifest = JSON.parse(validateGlyphRegistry(root));
  expect(suite.entries.map(({ concept }) => concept)).toEqual([
    "undo", "redo", "insert-block", "remove-block", "drag-handle",
  ]);
  const digests = new Set<string>();
  for (const { concept, label } of suite.entries) {
    expect(label.length).toBeGreaterThan(2);
    const variants = manifest.glyphs[concept];
    expect(Object.keys(variants ?? {})).toEqual(["default"]);
    const row = variants.default;
    expect(row.source).toBe(`glyphs/${concept}.svg`);
    expect(row.provenance.direction).toBe("fixed");
    expect(row.provenance.review.scope).toBe("source-reviewed");
    digests.add(row.sha256);
  }
  expect(digests.size).toBe(5);
  expect(suite.pairs).toEqual([["undo", "redo"], ["insert-block", "remove-block"]]);
});
