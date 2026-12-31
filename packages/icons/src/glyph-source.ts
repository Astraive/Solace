/** The existing ICON-002 flat SVG grammar, pure and inert.
 * Static registry validation and the internal instance renderer share this
 * exact parser. A token proves complete grammar/paint validation only;
 * file identity, provenance and catalog admission remain the separate
 * registry validator's responsibility. This is not a general sanitizer. */

export const MAX_SVG_BYTES = 65_536;
const MAX_DRAWABLES = 128;
const MAX_GEOMETRY_TOKENS = 4096;
export const SVG_NS = "http://www.w3.org/2000/svg";
export const whitespace = (c: string | undefined) => c !== undefined && /[ \t\r\n]/.test(c);

export class GlyphValidationError extends Error {
  constructor(readonly code: string, readonly glyph: string) {
    super(`${glyph}: ${code}`);
    this.name = "GlyphValidationError";
  }
}
export function fail(code: string, glyph = "registry"): never {
  throw new GlyphValidationError(code, glyph);
}
declare const definitionBrand: unique symbol;
export type GlyphDefinition = Readonly<{ [definitionBrand]: true }>;
type Attribute = readonly [string, string];
type Drawable = Readonly<{ name: string; attributes: readonly Attribute[] }>;
type GlyphParts = Readonly<{ rootAttributes: readonly Attribute[]; drawables: readonly Drawable[] }>;
const definitions = new WeakMap<GlyphDefinition, GlyphParts>();
function frozenAttributes(attrs: Map<string, string>): readonly Attribute[] {
  return Object.freeze([...attrs].map(([key, value]) => Object.freeze([key, value] as const)));
}

/** Internal definition access; a copy, raw string or fabricated object is
 * not a genuine token. The validated parts are recursively immutable. */
export function glyphParts(definition: unknown): GlyphParts | undefined {
  if (!definition || typeof definition !== "object") return undefined;
  return definitions.get(definition as GlyphDefinition);
}

/** Parse exact bounded UTF-8 source through the single original grammar.
 * Internal build/registry procedure, not a public arbitrary-markup entry. */
export function parseGlyphSource(bytes: Uint8Array, variant: string, glyph: string): GlyphDefinition {
  if (!(bytes instanceof Uint8Array) || bytes.byteLength < 1 || bytes.byteLength > MAX_SVG_BYTES) {
    return fail("invalid-source-size", glyph);
  }
  if (!["default", "heavy", "filled"].includes(variant)) return fail("invalid-variant", glyph);
  let text: string;
  try { text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes); }
  catch { return fail("invalid-markup", glyph); }
  return parseSvg(text, variant, glyph);
}

const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/;
function number(value: string | undefined, glyph: string): number {
  if (value === undefined || NUMBER.exec(value)?.[0] !== value || !Number.isFinite(Number(value))) return fail("invalid-geometry", glyph);
  return Number(value);
}
type Token = { command: string } | { value: number; raw: string };
/** Static subset of path/point numeric grammar. Explicit command tokens,
 * finite numeric groups, whitespace/comma separators or sign adjacency.
 * No arbitrary expression, CSS, entity or SVG runtime is consulted. */
function tokens(value: string, commands: boolean, glyph: string): Token[] {
  let at = 0;
  const out: Token[] = [];
  while (at < value.length) {
    const start = at;
    while (whitespace(value[at])) at++;
    if (at === value.length) break;
    const previous = out.at(-1);
    const comma = value[at] === ",";
    if (comma) {
      if (!previous || "command" in previous) fail("invalid-geometry", glyph);
      at++;
      while (whitespace(value[at])) at++;
    }
    const c = value[at] ?? "";
    if (commands && /^[MmLlHhVvCcSsQqTtAaZz]$/.test(c)) {
      if (comma) fail("invalid-geometry", glyph);
      out.push({ command: c }); at++;
    } else {
      if (at === start && !comma && previous && "value" in previous && c !== "+" && c !== "-") fail("invalid-geometry", glyph);
      const raw = NUMBER.exec(value.slice(at))?.[0];
      if (raw === undefined) fail("invalid-geometry", glyph);
      out.push({ raw, value: number(raw, glyph) }); at += raw.length;
    }
    if (out.length > MAX_GEOMETRY_TOKENS) fail("invalid-geometry", glyph);
  }
  if (!out.length) fail("invalid-geometry", glyph);
  return out;
}
const ARITY: Record<string, number> = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 };
function pathData(value: string, glyph: string): void {
  const list = tokens(value, true, glyph);
  let at = 0, drawn = false;
  while (at < list.length) {
    const item = list[at++];
    if (!item || !("command" in item)) fail("invalid-geometry", glyph);
    const command = item.command.toUpperCase(), arity = ARITY[command]!;
    if (at === 1 && command !== "M") fail("invalid-geometry", glyph);
    const begin = at;
    while (at < list.length && "value" in list[at]!) at++;
    const count = at - begin;
    if (arity === 0) { if (count !== 0) fail("invalid-geometry", glyph); continue; }
    if (!count || count % arity !== 0) fail("invalid-geometry", glyph);
    if (command === "A") {
      for (let i = begin; i < at; i += 7) {
        const group = list.slice(i, i + 7).map(x => {
          if (!("value" in x)) return fail("invalid-geometry", glyph);
          return x;
        });
        if (group[0]!.value < 0 || group[1]!.value < 0 ||
            !["0", "1"].includes(group[3]!.raw) || !["0", "1"].includes(group[4]!.raw)) fail("invalid-geometry", glyph);
      }
    }
    if (command !== "M" || count > 2) drawn = true;
  }
  if (!drawn) fail("invalid-geometry", glyph);
}
const REQUIRED_GEOMETRY: Record<string, readonly string[]> = {
  path: ["d"], line: ["x1", "y1", "x2", "y2"], polyline: ["points"], polygon: ["points"],
  rect: ["x", "y", "width", "height"], circle: ["cx", "cy", "r"], ellipse: ["cx", "cy", "rx", "ry"],
};
function geometry(name: string, attrs: Map<string, string>, glyph: string): void {
  if (!Object.hasOwn(REQUIRED_GEOMETRY, name)) fail("unsupported-element", glyph);
  const required = REQUIRED_GEOMETRY[name]!;
  const allowed = new Set(required.concat(name === "rect" ? ["rx", "ry"] : []));
  for (const key of attrs.keys()) if (!allowed.has(key)) fail("unsupported-attribute", glyph);
  if (required.some(k => !attrs.has(k))) fail("invalid-geometry", glyph);
  if (name === "path") return pathData(attrs.get("d")!, glyph);
  if (name === "polyline" || name === "polygon") {
    const p = tokens(attrs.get("points")!, false, glyph);
    if (p.length % 2 || p.length < (name === "polygon" ? 6 : 4)) fail("invalid-geometry", glyph);
    return;
  }
  const nums = new Map([...attrs].map(([k, v]) => [k, number(v, glyph)]));
  const positive = ["r", "width", "height", ...(name === "ellipse" ? ["rx", "ry"] : [])];
  for (const k of positive) if (nums.has(k) && nums.get(k)! <= 0) fail("invalid-geometry", glyph);
  if (name === "rect" && ["rx", "ry"].some(k => nums.has(k) && nums.get(k)! < 0)) fail("invalid-geometry", glyph);
  if (name === "line" && nums.get("x1") === nums.get("x2") && nums.get("y1") === nums.get("y2")) fail("invalid-geometry", glyph);
}

/** Flat XML subset. Exact root namespace; no prefixed names, DTD, entities,
 * declarations, nested containers, scripts, CSS, external resources, IDs,
 * or other markup. No browser or XML resource resolver is ever invoked. */
function parseSvg(source: string, variant: string, glyph: string): GlyphDefinition {
  let at = 0;
  const skip = () => { while (whitespace(source[at])) at++; };
  function startTag(): { name: string; attrs: Map<string, string>; closed: boolean } {
    if (source[at++] !== "<") return fail("invalid-markup", glyph);
    const name = /^[A-Za-z][A-Za-z0-9-]*/.exec(source.slice(at))?.[0];
    if (!name) return fail("invalid-markup", glyph);
    at += name.length;
    const attrs = new Map<string, string>();
    for (;;) {
      const before = at; skip();
      if (source.startsWith("/>", at)) { at += 2; return { name, attrs, closed: true }; }
      if (source[at] === ">") { at++; return { name, attrs, closed: false }; }
      if (at === before) return fail("invalid-markup", glyph);
      const attr = /^[A-Za-z][A-Za-z0-9-]*/.exec(source.slice(at))?.[0];
      if (!attr) return fail("invalid-markup", glyph);
      at += attr.length; skip();
      if (source[at++] !== "=") return fail("invalid-markup", glyph);
      skip();
      const quote = source[at++];
      if (quote !== '"' && quote !== "'") return fail("invalid-markup", glyph);
      const end = source.indexOf(quote, at);
      if (end < at) return fail("invalid-markup", glyph);
      const value = source.slice(at, end); at = end + 1;
      if (/[<>&\u0000-\u0008\u000B\u000C\u000E-\u001F]/.test(value)) return fail("invalid-markup", glyph);
      if (attrs.has(attr)) return fail("duplicate-attribute", glyph);
      attrs.set(attr, value);
      if (attrs.size > 16) return fail("invalid-markup", glyph);
    }
  }
  skip();
  const root = startTag();
  if (root.name !== "svg" || root.closed) fail("invalid-markup", glyph);
  const attrs = root.attrs, permitted = new Set(["xmlns", "viewBox", "fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin"]);
  for (const key of attrs.keys()) if (!permitted.has(key)) fail("unsupported-attribute", glyph);
  if (attrs.get("xmlns") !== SVG_NS) fail("unsupported-attribute", glyph);
  if (attrs.get("viewBox") !== "0 0 24 24") fail("invalid-viewbox", glyph);
  const filled = variant === "filled";
  if (attrs.get("fill") !== (filled ? "currentColor" : "none") || attrs.get("stroke") !== (filled ? "none" : "currentColor")) fail("invalid-paint", glyph);
  if (filled) {
    if (["stroke-width", "stroke-linecap", "stroke-linejoin"].some(k => attrs.has(k))) fail("invalid-paint", glyph);
  } else {
    if (attrs.get("stroke-width") !== (variant === "heavy" ? "2.5" : "2")
      || !["round", "butt", "square"].includes(attrs.get("stroke-linecap") ?? "")
      || !["round", "bevel", "miter"].includes(attrs.get("stroke-linejoin") ?? "")) fail("invalid-paint", glyph);
  }
  let count = 0;
  const drawables: Drawable[] = [];
  for (;;) {
    skip();
    if (source.startsWith("</svg>", at)) { at += 6; break; }
    if (at === source.length) fail("invalid-markup", glyph);
    const item = startTag();
    if (++count > MAX_DRAWABLES) fail("drawable-limit", glyph);
    geometry(item.name, item.attrs, glyph);
    drawables.push(Object.freeze({ name: item.name, attributes: frozenAttributes(item.attrs) }));
    if (!item.closed) {
      skip();
      const end = `</${item.name}>`;
      if (!source.startsWith(end, at)) fail("invalid-markup", glyph);
      at += end.length;
    }
  }
  skip();
  if (!count || at !== source.length) fail("invalid-markup", glyph);
  const definition = Object.freeze(Object.create(null)) as GlyphDefinition;
  definitions.set(definition, Object.freeze({ rootAttributes: frozenAttributes(attrs), drawables: Object.freeze(drawables) }));
  return definition;
}
