import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { validateGlyphRegistry } from "../scripts/validate-glyphs";

const root = fileURLToPath(new URL("..", import.meta.url));
const suite: { entries: { concept: string; label: string }[]; pairs: string[][] } =
  JSON.parse(readFileSync(new URL("./visual/navigation.json", import.meta.url), "utf8"));

test("navigation originals have exact logical or host-specific direction and separate labels", () => {
  const manifest = JSON.parse(validateGlyphRegistry(root));
  const concepts = ["chevron-end", "chevron-down", "close", "more", "search", "panel-toggle"];
  const directions = ["logical-inline", "fixed", "fixed", "fixed", "fixed", "host-panel"];
  expect(suite.entries.slice(0, 6).map(({ concept }) => concept)).toEqual(concepts);
  expect(suite.entries.slice(0, 6).map(({ label }) => label)).toEqual([
    "Next section", "Expand section", "Close menu", "More actions", "Search documents", "Hide left panel",
  ]);
  expect(Object.keys(manifest.glyphs).filter(key => key === "chevron-right")).toEqual([]);
  const digests = new Set<string>();
  for (const [index, concept] of concepts.entries()) {
    const variants = manifest.glyphs[concept];
    expect(Object.keys(variants ?? {}), `missing or extra navigation source for ${concept}`).toEqual(["default"]);
    const row = variants.default;
    expect(row.source).toBe(`glyphs/${concept}.svg`);
    expect(row.provenance.direction).toBe(directions[index]);
    expect(row.provenance.review.scope).toBe("source-reviewed");
    const markup = readFileSync(`${root}/${row.source}`, "utf8");
    expect(markup).toContain('viewBox="0 0 24 24"');
    expect(markup).toContain('fill="none"');
    expect(markup).toContain('stroke="currentColor"');
    expect(markup).toContain('stroke-width="2"');
    expect(markup).not.toMatch(/aria-|<title|<text|tabindex|focusable/i);
    digests.add(row.sha256);
  }
  expect(digests.size).toBe(6);
  expect(manifest.glyphs["drag-handle"].default.sha256).not.toBe(manifest.glyphs.more.default.sha256);
  expect(suite.pairs).toContainEqual(["more", "drag-handle"]);
});
