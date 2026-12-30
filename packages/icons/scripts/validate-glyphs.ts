/** Static first-party SVG source admission, not a renderer or licence review.
 * Deliberately accepts a small, flat authoring grammar. Never parses via a
 * browser, evaluates markup, resolves a URI, or reads an unregistered path. */
import { createHash } from "node:crypto";
import { constants, closeSync, fstatSync, lstatSync, openSync, readSync, readdirSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const MAX_MANIFEST_BYTES = 1_048_576;
const MAX_SVG_BYTES = 65_536;
const MAX_CONCEPTS = 512;
const MAX_DRAWABLES = 128;
const MAX_GEOMETRY_TOKENS = 4096;
const MAX_JSON_DEPTH = 16;
const CONCEPT = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const VARIANTS = new Set(["default", "heavy", "filled"]);
const SVG_NS = "http://www.w3.org/2000/svg";

export class GlyphValidationError extends Error {
  constructor(readonly code: string, readonly glyph: string) {
    super(`${glyph}: ${code}`);
    this.name = "GlyphValidationError";
  }
}
function fail(code: string, glyph = "registry"): never {
  throw new GlyphValidationError(code, glyph);
}
const safeLabel = (s: string) => /^[A-Za-z0-9-]{1,64}$/.test(s) ? s : "invalid-name";
const whitespace = (c: string | undefined) => c !== undefined && /[ \t\r\n]/.test(c);
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

/** Parse bounded JSON without losing duplicate decoded keys. In particular
 * JSON.parse alone would silently overwrite repeated concept/variant keys.
 * The grammar is deliberately bounded before any recursive descent. */
function parseRegistry(text: string): unknown {
  let at = 0;
  const skip = () => { while (whitespace(text[at])) at++; };
  function string(): string {
    if (text[at] !== '"') return fail("invalid-manifest");
    const start = at++;
    while (at < text.length) {
      const c = text[at++];
      if (c === "\\") { at++; continue; }
      if (c === '"') {
        try { return JSON.parse(text.slice(start, at)) as string; }
        catch { return fail("invalid-manifest"); }
      }
    }
    return fail("invalid-manifest");
  }
  function label(path: string[], key: string): string {
    if (path[0] !== "glyphs") return "registry";
    if (path.length === 1) return safeLabel(key);
    if (path.length === 2) return `${safeLabel(path[1]!)}/${safeLabel(key)}`;
    return `${safeLabel(path[1]!)}/${safeLabel(path[2]!)}`;
  }
  function value(depth: number, path: string[]): unknown {
    if (depth > MAX_JSON_DEPTH) return fail("manifest-depth");
    skip();
    const first = text[at];
    if (first === '"') return string();
    if (first === "{") {
      at++; skip();
      const out: Record<string, unknown> = Object.create(null);
      if (text[at] === "}") { at++; return out; }
      for (;;) {
        skip();
        const k = string(); skip();
        if (Object.hasOwn(out, k)) return fail("duplicate-key", label(path, k));
        if (text[at++] !== ":") return fail("invalid-manifest");
        out[k] = value(depth + 1, [...path, k]);
        skip();
        const sep = text[at++];
        if (sep === "}") return out;
        if (sep !== ",") return fail("invalid-manifest");
      }
    }
    if (first === "[") {
      at++; skip();
      const out: unknown[] = [];
      if (text[at] === "]") { at++; return out; }
      for (;;) {
        out.push(value(depth + 1, path)); skip();
        const sep = text[at++];
        if (sep === "]") return out;
        if (sep !== ",") return fail("invalid-manifest");
      }
    }
    const literal = /^(?:true|false|null|-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?)/.exec(text.slice(at))?.[0];
    if (literal === undefined) return fail("invalid-manifest");
    at += literal.length;
    const result: unknown = JSON.parse(literal);
    if (typeof result === "number" && !Number.isFinite(result)) return fail("invalid-manifest");
    return result;
  }
  const out = value(0, []); skip();
  if (at !== text.length) return fail("invalid-manifest");
  return out;
}

function object(value: unknown, code: string, glyph: string): Record<string, unknown> {
  if (value === null || typeof value !== "object" || Array.isArray(value)) return fail(code, glyph);
  return value as Record<string, unknown>;
}
function exactKeys(obj: Record<string, unknown>, keys: readonly string[], code: string, glyph: string): void {
  if (Object.keys(obj).length !== keys.length || keys.some(k => !Object.hasOwn(obj, k))) fail(code, glyph);
}
function described(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0 && Buffer.byteLength(value) <= 2048;
}
function stringList(value: unknown): value is string[] {
  return Array.isArray(value) && value.length <= 32 && value.every(described);
}
function provenance(value: unknown, scope: string, glyph: string): void {
  const p = object(value, "invalid-provenance", glyph);
  exactKeys(p, ["origin", "author", "createdOn", "assistance", "construction", "permission", "obligations",
    "unresolvedRights", "grammarRevision", "direction", "review"], "invalid-provenance", glyph);
  if (p.origin !== "independent-original-solace" || p.grammarRevision !== "ICON-001@1"
    || !described(p.author) || !described(p.assistance) || !described(p.construction) || !described(p.permission)
    || typeof p.createdOn !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(p.createdOn)
    || !Number.isFinite(Date.parse(p.createdOn)) || new Date(p.createdOn).toISOString().slice(0, 10) !== p.createdOn
    || !["fixed", "logical-inline", "host-panel"].includes(p.direction as string)
    || !stringList(p.obligations) || !stringList(p.unresolvedRights) || p.unresolvedRights.length !== 0) fail("invalid-provenance", glyph);
  const review = object(p.review, "invalid-provenance", glyph);
  exactKeys(review, ["scope", "record", "visualTargets"], "invalid-provenance", glyph);
  if (review.scope !== (scope === "catalog" ? "source-reviewed" : "synthetic-source-only")
    || !described(review.record) || !["not-run", "recorded-separately"].includes(review.visualTargets as string)) fail("invalid-provenance", glyph);
}

/** A caller-chosen trusted local checkout, not a race-proof filesystem
 * sandbox. Require exact spelling and regular non-linked files; cap and
 * verify descriptor identity/extent before allocating/using source bytes. */
function rootedFile(root: string, locator: string, limit: number, glyph: string, expected?: number): Uint8Array {
  let current = root;
  const parts = locator.split("/");
  try {
    const rootStat = lstatSync(root);
    if (!rootStat.isDirectory() || rootStat.isSymbolicLink() || realpathSync(root) !== root) fail("source-path-refused", glyph);
    for (let i = 0; i < parts.length; i++) {
      const part = parts[i]!;
      if (!part || part === "." || part === ".." || part.includes("\\")) fail("source-path-refused", glyph);
      const names = readdirSync(current);
      if (!names.includes(part)) {
        if (names.some(n => n.toLowerCase() === part.toLowerCase())) fail("source-path-refused", glyph);
        fail("source-unavailable", glyph);
      }
      current = join(current, part);
      const stat = lstatSync(current);
      if (stat.isSymbolicLink() || (i === parts.length - 1 ? !stat.isFile() : !stat.isDirectory())) fail("source-path-refused", glyph);
    }
    if (realpathSync(current) !== current) fail("source-path-refused", glyph);
    const before = lstatSync(current);
    if (before.size > limit) fail("invalid-source-size", glyph);
    if (expected !== undefined && before.size !== expected) fail("source-size-mismatch", glyph);
    const fd = openSync(current, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
    try {
      const opened = fstatSync(fd);
      if (!opened.isFile() || opened.dev !== before.dev || opened.ino !== before.ino || opened.size !== before.size) fail("source-path-refused", glyph);
      const result = new Uint8Array(opened.size);
      let n = 0;
      while (n < result.byteLength) {
        const count = readSync(fd, result, n, result.byteLength - n, n);
        if (!count) fail("source-size-mismatch", glyph);
        n += count;
      }
      const after = fstatSync(fd);
      if (after.size !== opened.size || after.mtimeMs !== opened.mtimeMs || after.ctimeMs !== opened.ctimeMs) fail("source-size-mismatch", glyph);
      return result;
    } finally { closeSync(fd); }
  } catch (err) {
    if (err instanceof GlyphValidationError) throw err;
    return fail("source-unavailable", glyph);
  }
}
function decoded(bytes: Uint8Array, glyph: string, code = "invalid-markup"): string {
  try { return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes); }
  catch { return fail(code, glyph); }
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
function svg(source: string, variant: string, glyph: string): void {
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
  for (;;) {
    skip();
    if (source.startsWith("</svg>", at)) { at += 6; break; }
    if (at === source.length) fail("invalid-markup", glyph);
    const item = startTag();
    if (++count > MAX_DRAWABLES) fail("drawable-limit", glyph);
    geometry(item.name, item.attrs, glyph);
    if (!item.closed) {
      skip();
      const end = `</${item.name}>`;
      if (!source.startsWith(end, at)) fail("invalid-markup", glyph);
      at += end.length;
    }
  }
  skip();
  if (!count || at !== source.length) fail("invalid-markup", glyph);
}

/** Check registered source inventory without opening any unregistered file. */
function sourceInventory(root: string, registered: ReadonlySet<string>): void {
  try {
    const siblings = readdirSync(root);
    if (!siblings.includes("glyphs")) {
      if (siblings.some(n => n.toLowerCase() === "glyphs")) fail("source-path-refused");
      if (registered.size) fail("source-unavailable");
      return;
    }
    const directory = join(root, "glyphs"), stat = lstatSync(directory);
    if (!stat.isDirectory() || stat.isSymbolicLink() || realpathSync(directory) !== directory) fail("source-path-refused");
    const names = readdirSync(directory).sort();
    if (names.length > MAX_CONCEPTS * VARIANTS.size) fail("registry-limit");
    for (const name of names) {
      if (!registered.has("glyphs/" + name)) {
        const label = /^[A-Za-z0-9.-]{1,100}$/.test(name) ? name : "unregistered";
        fail("unregistered-source", label);
      }
    }
  } catch (err) {
    if (err instanceof GlyphValidationError) throw err;
    fail("source-unavailable");
  }
}

function canonical(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(canonical);
  if (value !== null && typeof value === "object") {
    const obj = value as Record<string, unknown>;
    return Object.fromEntries(Object.keys(obj).sort().map(key => [key, canonical(obj[key])]));
  }
  return value;
}
/** Return sorted canonical JSON only after complete source validation. No
 * partially accepted manifest output, writes, publication or render claim. */
export function validateGlyphRegistry(directory: string): string {
  const root = resolve(directory);
  const input = rootedFile(root, "glyphs.json", MAX_MANIFEST_BYTES, "registry");
  const top = object(parseRegistry(decoded(input, "registry", "invalid-manifest")), "invalid-manifest", "registry");
  exactKeys(top, ["schemaVersion", "scope", "glyphs"], "invalid-manifest", "registry");
  if (top.schemaVersion !== 1 || (top.scope !== "catalog" && top.scope !== "synthetic-fixture")) fail("invalid-manifest");
  const concepts = object(top.glyphs, "invalid-manifest", "registry"), names = Object.keys(concepts);
  if (names.length > MAX_CONCEPTS) fail("registry-limit");
  const paths = new Set<string>();
  for (const name of names.sort()) {
    if (name.length > 64 || !CONCEPT.test(name)) fail("invalid-concept", safeLabel(name));
    const variants = object(concepts[name], "invalid-variant", name), keys = Object.keys(variants);
    if (!keys.length || !Object.hasOwn(variants, "default")) {
      const first = keys.at(0);
      if (first && !VARIANTS.has(first)) fail("invalid-variant", `${name}/${safeLabel(first)}`);
      fail("invalid-variant", name);
    }
    for (const variant of keys.sort()) {
      const glyph = `${name}/${safeLabel(variant)}`;
      if (!VARIANTS.has(variant)) fail("invalid-variant", glyph);
      const e = object(variants[variant], "invalid-record", glyph);
      exactKeys(e, ["source", "revision", "bytes", "sha256", "provenance"], "invalid-record", glyph);
      if (!Number.isSafeInteger(e.revision) || (e.revision as number) < 1) fail("invalid-record", glyph);
      const expectedPath = `glyphs/${name}${variant === "default" ? "" : "-" + variant}.svg`;
      if (e.source !== expectedPath) fail("invalid-source-path", glyph);
      if (paths.has(expectedPath)) fail("duplicate-source-path", glyph);
      paths.add(expectedPath);
      if (!Number.isSafeInteger(e.bytes) || (e.bytes as number) <= 0 || (e.bytes as number) > MAX_SVG_BYTES) fail("invalid-source-size", glyph);
      if (typeof e.sha256 !== "string" || !/^[0-9a-f]{64}$/.test(e.sha256)) fail("invalid-record", glyph);
      provenance(e.provenance, top.scope, glyph);
      const source = rootedFile(root, expectedPath, MAX_SVG_BYTES, glyph, e.bytes as number);
      if (hash(source) !== e.sha256) fail("digest-mismatch", glyph);
      svg(decoded(source, glyph), variant, glyph);
    }
  }
  sourceInventory(root, paths);
  return JSON.stringify(canonical(top), null, 2) + "\n";
}
if (import.meta.main) {
  try { process.stdout.write(validateGlyphRegistry(fileURLToPath(new URL("../", import.meta.url)))); }
  catch (err) {
    console.error(err instanceof GlyphValidationError ? err.message : "registry: source-unavailable");
    process.exitCode = 1;
  }
}
