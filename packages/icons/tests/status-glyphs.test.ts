import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { validateGlyphRegistry } from "../scripts/validate-glyphs";

const root = fileURLToPath(new URL("..", import.meta.url));
const suite: { entries: { concept: string; label: string }[]; pairs: string[][] } =
  JSON.parse(readFileSync(new URL("./visual/status.json", import.meta.url), "utf8"));

test("original status concepts are registered default outlines with separate host labels", () => {
  const manifest = JSON.parse(validateGlyphRegistry(root));
  const concepts = ["check", "warning", "error", "lock", "trash"];
  expect(suite.entries.slice(0, 5).map(({ concept }) => concept)).toEqual(concepts);
  expect(suite.entries.slice(0, 5).map(({ label }) => label)).toEqual([
    "Success", "Warning", "Error", "Read-only", "Move page to Trash",
  ]);
  const digests = new Set<string>();
  for (const concept of concepts) {
    const variants = manifest.glyphs[concept];
    expect(Object.keys(variants ?? {}), `missing or extra status source for ${concept}`).toEqual(["default"]);
    const row = variants.default;
    expect(row.source).toBe(`glyphs/${concept}.svg`);
    expect(row.provenance.direction).toBe("fixed");
    expect(row.provenance.review.scope).toBe("source-reviewed");
    const markup = readFileSync(`${root}/${row.source}`, "utf8");
    expect(markup).toContain('viewBox="0 0 24 24"');
    expect(markup).toContain('fill="none"');
    expect(markup).toContain('stroke="currentColor"');
    expect(markup).toContain('stroke-width="2"');
    expect(markup).not.toMatch(/aria-|<title|<text|tabindex|focusable/i);
    digests.add(row.sha256);
  }
  expect(digests.size).toBe(5);
  expect(manifest.glyphs["remove-block"].default.sha256).not.toBe(manifest.glyphs.trash.default.sha256);
  expect(suite.pairs.length).toBe(11);
  expect(suite.pairs).toContainEqual(["trash", "remove-block"]);
});
