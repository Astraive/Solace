import { describe, expect, test } from "bun:test";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { buildGlyphExports } from "../scripts/build-exports.ts";
import type { SvgInstanceDocument, SvgInstanceNode, SvgRenderOptions } from "../src/svg-render.ts";

const catalog = fileURLToPath(new URL("../", import.meta.url));
const concepts = ["bold", "check", "chevron-down", "chevron-end", "close", "code-block", "drag-handle", "error", "heading", "image", "inline-code", "insert-block", "italic", "link", "list-bulleted", "list-numbered", "lock", "more", "panel-toggle", "paragraph", "quote", "redo", "remove-block", "search", "strikethrough", "table", "trash", "underline", "undo", "warning"];
const fresh = () => mkdtempSync(join(tmpdir(), "solace-icon009-test-"));
const entries = (root: string, prefix = ""): string[] => readdirSync(join(root, prefix), { withFileTypes: true }).flatMap(e => e.isDirectory() ? entries(root, join(prefix, e.name)) : [join(prefix, e.name)]).sort();
const read = (p: string) => readFileSync(p, "utf8");
class RecordingNode implements SvgInstanceNode<RecordingNode> {
  readonly attrs = new Map<string, string>();
  readonly children: RecordingNode[] = [];
  constructor(readonly ns: string, readonly name: string) {}
  setAttribute(name: string, value: string) { this.attrs.set(name, value); }
  appendChild<U extends RecordingNode>(node: U) { this.children.push(node); return node; }
}
const document: SvgInstanceDocument<RecordingNode> = { createElementNS: (ns, name) => new RecordingNode(ns, name) };

describe("exact generated local glyph artifact", () => {
  test("all 30 explicit defaults, per-entry source isolation, actual shared renderer and reproducibility", async () => {
    const temp = fresh();
    try {
      const first = join(temp, "first"), second = join(temp, "second");
      const result = buildGlyphExports(catalog, first);
      const repeat = buildGlyphExports(catalog, second);
      expect(result).toEqual(repeat);
      const manifest = JSON.parse(read(join(first, "package.json")));
      expect(manifest.name).toBe("solace-icons"); expect(manifest.private).toBe(true);
      expect(manifest.dependencies).toBeUndefined(); expect(manifest.peerDependencies).toBeUndefined();
      expect(Object.keys(manifest.exports)).toEqual(concepts.map(n => "./" + n));
      expect(entries(first)).toEqual(entries(second));
      expect(entries(first).filter(n => n.endsWith(".js"))).toHaveLength(31);
      expect(entries(first).filter(n => n.endsWith(".aot.ts") || n.endsWith(".svg") || n.startsWith("src/"))).toEqual([]);
      for (const path of entries(first)) expect(readFileSync(join(first, path))).toEqual(readFileSync(join(second, path)));
      for (const name of concepts) {
        const entry = manifest.exports["./" + name];
        expect(entry).toEqual({ types: `./dist/glyphs/${name}/default.d.ts`, import: `./dist/glyphs/${name}/default.js`, default: `./dist/glyphs/${name}/default.js` });
        const source = read(join(catalog, "glyphs", name + ".svg"));
        const output = read(join(first, entry.import));
        expect(output).toContain(JSON.stringify(source));
        expect(output).toContain("../../internal/packed-glyph.js");
        const raw = read(join(first, entry.types)); expect(raw).toContain("BoundGlyph");
        if (name !== "redo") expect(output).not.toContain(JSON.stringify(read(join(catalog, "glyphs/redo.svg"))));
      }
      const mod = await import(pathToFileURL(join(first, manifest.exports["./undo"].import)).href) as { render(doc: SvgInstanceDocument<RecordingNode>, opts: SvgRenderOptions): RecordingNode };
      expect(Object.keys(mod)).toEqual(["render"]);
      const firstNode = mod.render(document, { mode: "decorative", size: 16 });
      const secondNode = mod.render(document, { mode: "meaningful", size: 24, label: "History <before> & draft" });
      expect(firstNode).not.toBe(secondNode); expect(firstNode.children[0]).not.toBe(secondNode.children[0]);
      expect(firstNode.ns).toBe("http://www.w3.org/2000/svg"); expect(firstNode.attrs.get("aria-hidden")).toBe("true");
      expect(firstNode.attrs.get("width")).toBe("16"); expect(firstNode.attrs.has("id")).toBe(false);
      expect(secondNode.attrs.get("aria-label")).toBe("History <before> & draft"); expect(secondNode.attrs.get("focusable")).toBe("false");
      expect(secondNode.children.map(n => n.attrs.get("d"))).toEqual(["M 8 6 L 4 10 L 8 14", "M 4 10 H 13 C 17 10 20 12 20 15.5 C 20 18.5 17.5 20 14 20"]);
    } finally { rmSync(temp, { recursive: true, force: true }); }
  }, 45_000);
  test("non-admitted source and occupied destinations refuse without partial artifact", () => {
    const temp = fresh();
    try {
      const bad = join(temp, "catalog"); mkdirSync(bad); cpSync(join(catalog, "glyphs"), join(bad, "glyphs"), { recursive: true }); cpSync(join(catalog, "glyphs.json"), join(bad, "glyphs.json"));
      const out = join(temp, "out");
      const undo = join(bad, "glyphs/undo.svg"); writeFileSync(undo, read(undo).replace("M 8 6", "M 9 6"));
      expect(() => buildGlyphExports(bad, out)).toThrow("digest-mismatch"); expect(existsSync(out)).toBe(false);
      writeFileSync(undo, read(join(catalog, "glyphs/undo.svg")));
      const registry = join(bad, "glyphs.json"); writeFileSync(registry, read(registry).replace('"scope": "catalog"', '"scope": "synthetic-fixture"').replaceAll('"scope": "source-reviewed"', '"scope": "synthetic-source-only"'));
      expect(() => buildGlyphExports(bad, out)).toThrow("catalog-only"); expect(existsSync(out)).toBe(false);
      mkdirSync(out); writeFileSync(join(out, "sentinel.txt"), "unchanged\n");
      expect(() => buildGlyphExports(catalog, out)).toThrow("output-exists"); expect(entries(out)).toEqual(["sentinel.txt"]); expect(read(join(out, "sentinel.txt"))).toBe("unchanged\n");
    } finally { rmSync(temp, { recursive: true, force: true }); }
  });
});
