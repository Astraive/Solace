import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { GlyphValidationError, validateGlyphRegistry } from "../scripts/validate-glyphs.ts";
import { parseGlyphSource, type GlyphDefinition } from "../src/glyph-source.ts";
import { renderSvg, GlyphRenderError, type SvgRenderOptions } from "../src/svg-render.ts";

const packageRoot = fileURLToPath(new URL("..", import.meta.url));
const namespace = "http://www.w3.org/2000/svg";
function original(name: "undo" | "warning") {
  const registry = JSON.parse(validateGlyphRegistry(packageRoot));
  const selected = registry.glyphs[name].default;
  expect(selected.source).toBe(`glyphs/${name}.svg`);
  return new Uint8Array(readFileSync(new URL(`../${selected.source}`, import.meta.url)));
}
class RecordedNode {
  readonly attributes = new Map<string, string>();
  readonly children: RecordedNode[] = [];
  constructor(readonly namespace: string, readonly name: string) {}
  setAttribute(name: string, value: string) { this.attributes.set(name, value); }
  appendChild<T extends RecordedNode>(child: T): T { this.children.push(child); return child; }
}
function recordHost() {
  const nodes: RecordedNode[] = [];
  return {
    nodes,
    createElementNS(ns: string, name: string) {
      const node = new RecordedNode(ns, name); nodes.push(node); return node;
    },
  };
}
function refuses(run: () => unknown, reason: GlyphRenderError["code"]) {
  try { run(); throw Error("expected refusal"); }
  catch (err) {
    expect(err).toBeInstanceOf(GlyphRenderError);
    expect((err as GlyphRenderError).code).toBe(reason);
  }
}
const decorative = { mode: "decorative", size: 16 } as const;
const meaningful = { mode: "meaningful", size: 24, label: "History <previous> & draft" } as const;

test("actual admitted catalog source produces separate recording nodes and explicit semantic attributes", () => {
  const source = original("undo");
  const glyph = parseGlyphSource(source, "default", "undo/default");
  expect(Object.isFrozen(glyph)).toBe(true);
  // The admitted definition owns its parsed immutable data, not a source borrow.
  source.fill(0);
  const host = recordHost();
  const a = renderSvg(host, glyph, decorative);
  const b = renderSvg(host, glyph, meaningful);
  expect(a).not.toBe(b);
  expect(a.namespace).toBe(namespace);
  expect(b.namespace).toBe(namespace);
  expect(a.name).toBe("svg");
  expect(b.name).toBe("svg");
  expect(Object.fromEntries(a.attributes)).toEqual({
    viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", "stroke-width": "2",
    "stroke-linecap": "round", "stroke-linejoin": "round",
    width: "16", height: "16", focusable: "false", "aria-hidden": "true",
  });
  expect(Object.fromEntries(b.attributes)).toEqual({
    viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", "stroke-width": "2",
    "stroke-linecap": "round", "stroke-linejoin": "round",
    width: "24", height: "24", focusable: "false", role: "img", "aria-label": "History <previous> & draft",
  });
  expect(a.children.map(x => [x.namespace, x.name, ...x.attributes])).toEqual([
    [namespace, "path", ["d", "M 8 6 L 4 10 L 8 14"]],
    [namespace, "path", ["d", "M 4 10 H 13 C 17 10 20 12 20 15.5 C 20 18.5 17.5 20 14 20"]],
  ]);
  expect(b.children.map(x => [x.namespace, x.name, ...x.attributes])).toEqual(
    a.children.map(x => [x.namespace, x.name, ...x.attributes]),
  );
  expect(a.children[0]).not.toBe(b.children[0]);
  a.children[0]!.setAttribute("d", "M 1 1");
  a.setAttribute("width", "99");
  expect(b.children[0]!.attributes.get("d")).toBe("M 8 6 L 4 10 L 8 14");
  const c = renderSvg(host, glyph, {mode:"decorative", size:20});
  expect(c.children[0]!.attributes.get("d")).toBe("M 8 6 L 4 10 L 8 14");
  expect(c.attributes.get("width")).toBe("20");
  expect(host.nodes.every(node => !node.attributes.has("id") && node.name !== "title"
    && !node.attributes.has("tabindex"))).toBe(true);
});

test("runtime rejects absent or blank names, decorative naming, unknown size and attribute injection before creation", () => {
  const glyph = parseGlyphSource(original("warning"), "default", "warning/default");
  const host = recordHost();
  let getterCalls = 0;
  const accessor = {mode:"meaningful",size:20,get label(){getterCalls++;return "Warning";}};
  const invalid: unknown[] = [
    {mode:"meaningful",size:20}, {mode:"meaningful",size:20,label:"  \t "},
    {mode:"meaningful",size:20,label:7}, {mode:"meaningful",size:20,label:"x".repeat(257)},
    {mode:"decorative",size:16,label:"unwanted"},
    {mode:"decorative",size:17}, {mode:"decorative",size:"16"},
    {mode:"decorative",size:16,id:"generated"}, {mode:"meaningful",size:24,label:"Warning",tabindex:0},
    {mode:"decorative",size:16,style:"color: red"}, accessor, null,
  ];
  for (const input of invalid) refuses(() => renderSvg(host, glyph, input as SvgRenderOptions), "invalid-options");
  expect(getterCalls).toBe(0);
  expect(host.nodes).toHaveLength(0);
});

test("raw markup, forged or copied token and invalid grammar are not renderable definitions", () => {
  const originalBytes = original("undo");
  const glyph = parseGlyphSource(originalBytes, "default", "undo/default");
  const host = recordHost();
  for (const impostor of [new TextDecoder().decode(originalBytes), {}, {...glyph}, null]) {
    refuses(() => renderSvg(host, impostor as GlyphDefinition, decorative), "invalid-definition");
  }
  const marked = new TextDecoder().decode(originalBytes).replace("<path ", '<path id="ambiguous" ');
  expect(() => parseGlyphSource(new TextEncoder().encode(marked), "default", "undo/default"))
    .toThrow(GlyphValidationError);
  expect(() => parseGlyphSource(new Uint8Array(65_537), "default", "oversize/default"))
    .toThrow(GlyphValidationError);
  expect(host.nodes).toHaveLength(0);
});

// Compiler contracts are separate from runtime refusal. Never run this branch.
if (false) {
  const host = recordHost();
  const glyph = parseGlyphSource(original("undo"), "default", "undo/default");
  // @ts-expect-error meaningful requires its host name
  renderSvg(host, glyph, {mode:"meaningful",size:20});
  // @ts-expect-error decorative does not take a name
  renderSvg(host, glyph, {mode:"decorative",size:16,label:"wrong"});
  // @ts-expect-error only reviewed finite sizes
  renderSvg(host, glyph, {mode:"decorative",size:17});
  // @ts-expect-error no raw markup as input
  renderSvg(host, "<svg/>", decorative);
}
