import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { validateGlyphRegistry } from "../scripts/validate-glyphs";

const root = fileURLToPath(new URL("..", import.meta.url));
const suite: { entries: { concept: string; label: string }[]; pairs: string[][] } =
  JSON.parse(readFileSync(new URL("./visual/block-picker.json", import.meta.url), "utf8"));
const concepts = ["paragraph", "heading", "list-bulleted", "list-numbered", "quote",
  "code-block", "table", "image"];

test("each block picker concept owns a unique default original in the validated catalog", () => {
  const manifest = JSON.parse(validateGlyphRegistry(root));
  expect(suite.entries.map(({ concept }) => concept)).toEqual(concepts);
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
  expect(digests.size).toBe(8);
  expect(suite.pairs).toContainEqual(["paragraph", "code-block"]);
  expect(suite.pairs).toContainEqual(["list-bulleted", "list-numbered"]);
  expect(suite.pairs).toContainEqual(["quote", "table"]);
});
