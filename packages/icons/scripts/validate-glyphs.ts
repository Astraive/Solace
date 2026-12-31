/** Static first-party SVG source admission, not a renderer or licence review.
 * Deliberately accepts a small, flat authoring grammar. Never parses via a
 * browser, evaluates markup, resolves a URI, or reads an unregistered path. */
import { createHash } from "node:crypto";
import { constants, closeSync, fstatSync, lstatSync, openSync, readSync, readdirSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { GlyphValidationError, fail, MAX_SVG_BYTES, parseGlyphSource, whitespace } from "../src/glyph-source.ts";
export { GlyphValidationError } from "../src/glyph-source.ts";

const MAX_MANIFEST_BYTES = 1_048_576;
const MAX_CONCEPTS = 512;
const MAX_JSON_DEPTH = 16;
const CONCEPT = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const VARIANTS = new Set(["default", "heavy", "filled"]);

const safeLabel = (s: string) => /^[A-Za-z0-9-]{1,64}$/.test(s) ? s : "invalid-name";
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
      parseGlyphSource(source, variant, glyph);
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
