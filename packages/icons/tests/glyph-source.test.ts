import { afterEach, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { GlyphValidationError, validateGlyphRegistry } from "../scripts/validate-glyphs.ts";

const fixture = fileURLToPath(new URL("./fixtures/", import.meta.url));
const packageRoot = fileURLToPath(new URL("../", import.meta.url));
const originalManifest = readFileSync(join(fixture, "glyphs.json"), "utf8");
const originalSource = readFileSync(join(fixture, "glyphs/registry-proof.svg"), "utf8");
const tempRoots: string[] = [];
type Registry = {
  schemaVersion: number; scope: string;
  glyphs: Record<string, Record<string, {
    source: string; revision: number; bytes: number; sha256: string;
    provenance: Record<string, unknown>;
  }>>;
};
function manifest(): Registry { return JSON.parse(originalManifest) as Registry; }
function entry(m: Registry) { return m.glyphs["registry-proof"]!["default"]!; }
function writeManifest(root: string, m: Registry | string) {
  writeFileSync(join(root, "glyphs.json"), typeof m === "string" ? m : JSON.stringify(m));
}
function writeSource(root: string, m: Registry, source: string) {
  const e = entry(m);
  e.bytes = Buffer.byteLength(source);
  e.sha256 = createHash("sha256").update(source).digest("hex");
  writeFileSync(join(root, "glyphs/registry-proof.svg"), source);
  writeManifest(root, m);
}
function fresh(): string {
  const root = mkdtempSync(join(tmpdir(), "solace-icon-002-"));
  tempRoots.push(root);
  mkdirSync(join(root, "glyphs"));
  writeManifest(root, originalManifest);
  writeFileSync(join(root, "glyphs/registry-proof.svg"), originalSource);
  return root;
}
afterEach(() => { for (const p of tempRoots.splice(0)) rmSync(p, { recursive: true, force: true }); });
function refuses(root: string, code: string, glyph = "registry-proof/default") {
  try { validateGlyphRegistry(root); }
  catch (e) {
    expect(e).toBeInstanceOf(GlyphValidationError);
    expect((e as GlyphValidationError).code).toBe(code);
    expect((e as GlyphValidationError).glyph).toBe(glyph);
    return;
  }
  throw new Error("Expected the invalid glyph source or registry to be refused");
}
test("empty catalog is explicit and original synthetic fixture emits exact deterministic manifest", () => {
  expect(validateGlyphRegistry(packageRoot)).toBe(readFileSync(join(packageRoot, "glyphs.json"), "utf8"));
  expect(validateGlyphRegistry(fixture)).toBe(originalManifest);
  expect(validateGlyphRegistry(fixture)).toBe(originalManifest);
});
test("source map input order does not change canonical output; distinct original rows sort by concept", () => {
  const root = fresh(), m = manifest();
  const z = structuredClone(entry(m)); z.source = "glyphs/z-registry-proof.svg";
  z.provenance.construction = "Independently specified diagonal line from (4,4) to (20,20), test-only ordering contrast.";
  const zSource = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="4" y1="4" x2="20" y2="20"/></svg>';
  z.bytes = Buffer.byteLength(zSource);
  z.sha256 = createHash("sha256").update(zSource).digest("hex");
  writeFileSync(join(root, z.source), zSource);
  m.glyphs = { "z-registry-proof": { default: z }, ...m.glyphs };
  writeManifest(root, m);
  const first = validateGlyphRegistry(root);
  expect(Object.keys(JSON.parse(first).glyphs)).toEqual(["registry-proof", "z-registry-proof"]);
  writeManifest(root, { glyphs: { "registry-proof": m.glyphs["registry-proof"]!, "z-registry-proof": { default: z } }, scope: m.scope, schemaVersion: 1 });
  expect(validateGlyphRegistry(root)).toBe(first);
});
test("invalid concept names and variants are glyph-specific", () => {
  const root = fresh(), m = manifest();
  m.glyphs = { Invalid: m.glyphs["registry-proof"]! };
  writeManifest(root, m); refuses(root, "invalid-concept", "Invalid");
  m.glyphs = { "registry-proof": { arbitrary: entry(manifest()) } };
  writeManifest(root, m); refuses(root, "invalid-variant", "registry-proof/arbitrary");
});
test("duplicate decoded concept keys and duplicate variant keys cannot disappear in parsing", () => {
  const root = fresh(), m = manifest(), row = JSON.stringify(m.glyphs["registry-proof"]), e = JSON.stringify(entry(m));
  const escapeAlias = "registry-" + "\\u0070" + "roof";
  writeManifest(root, '{"schemaVersion":1,"scope":"synthetic-fixture","glyphs":{"registry-proof":'+row+',"'+escapeAlias+'":'+row+'}}');
  refuses(root, "duplicate-key", "registry-proof");
  writeManifest(root, '{"schemaVersion":1,"scope":"synthetic-fixture","glyphs":{"registry-proof":{"default":'+e+',"default":'+e+'}}}');
  refuses(root, "duplicate-key");
});
test("missing provenance, unresolved source rights and catalog/fixture mismatch refuse", () => {
  const root = fresh(), m = manifest();
  delete entry(m).provenance.author; writeManifest(root, m); refuses(root, "invalid-provenance");
  const m2 = manifest(); entry(m2).provenance.unresolvedRights = ["unverified"]; writeManifest(root, m2); refuses(root, "invalid-provenance");
  const m3 = manifest(); m3.scope = "catalog"; writeManifest(root, m3); refuses(root, "invalid-provenance");
});
test("wrong filename, missing file, same-length altered bytes and oversized claim refuse", () => {
  const root = fresh(), m = manifest();
  entry(m).source = "../outside.svg"; writeManifest(root, m); refuses(root, "invalid-source-path");
  writeManifest(root, manifest()); rmSync(join(root, "glyphs/registry-proof.svg")); refuses(root, "source-unavailable");
  writeFileSync(join(root, "glyphs/registry-proof.svg"), originalSource.replace("18", "17"));
  refuses(root, "digest-mismatch");
  const m2 = manifest(); entry(m2).bytes = 65537; writeManifest(root, m2); refuses(root, "invalid-source-size");
});
test("exact file identity refuses case mismatch and symlink without reading a linked source", () => {
  const root = fresh();
  rmSync(join(root, "glyphs/registry-proof.svg"));
  writeFileSync(join(root, "glyphs/Registry-proof.svg"), originalSource);
  refuses(root, "source-path-refused");
  rmSync(join(root, "glyphs/Registry-proof.svg"));
  const other = fresh();
  symlinkSync(join(other, "glyphs/registry-proof.svg"), join(root, "glyphs/registry-proof.svg"));
  refuses(root, "source-path-refused");
});
for (const [label, transform, code] of [
  ["non-square", (s: string) => s.replace("0 0 24 24", "0 0 24 23"), "invalid-viewbox"],
  ["noncanonical square", (s: string) => s.replace("0 0 24 24", "0 0 32 32"), "invalid-viewbox"],
  ["nonfinite geometry", (s: string) => s.replace('cx="18"', 'cx="NaN"'), "invalid-geometry"],
  ["zero radius", (s: string) => s.replace('r="3"', 'r="0"'), "invalid-geometry"],
  ["incomplete path", (s: string) => s.replace('L 12 10', 'L 12'), "invalid-geometry"],
  ["nonfinite path", (s: string) => s.replace('L 12 10', 'L 1e999 10'), "invalid-geometry"],
  ["path starts with drawing", (s: string) => s.replace('M 4 19', 'L 4 19'), "invalid-geometry"],
  ["path trailing separator", (s: string) => s.replace('L 12 10', 'L 12 10,'), "invalid-geometry"],
  ["hardcoded fill", (s: string) => s.replace('fill="none"', 'fill="#000000"'), "invalid-paint"],
  ["hardcoded stroke", (s: string) => s.replace('stroke="currentColor"', 'stroke="black"'), "invalid-paint"],
  ["unexpected stroke width", (s: string) => s.replace('stroke-width="2"', 'stroke-width="3"'), "invalid-paint"],
  ["namespace alias", (s: string) => s.replace('xmlns="http://www.w3.org/2000/svg"', 'xmlns="urn:fixture"'), "unsupported-attribute"],
  ["external reference", (s: string) => s.replace('<circle ', '<circle href="https://example.invalid/fixture.svg" '), "unsupported-attribute"],
  ["inline style", (s: string) => s.replace('<circle ', '<circle style="fill:url(https://example.invalid/fixture)" '), "unsupported-attribute"],
  ["instance ID", (s: string) => s.replace('<circle ', '<circle id="shared" '), "unsupported-attribute"],
  ["duplicate XML attribute", (s: string) => s.replace('cx="18"', 'cx="18" cx="18"'), "duplicate-attribute"],
  ["non-drawable element", (s: string) => s.replace('<circle cx="18" cy="7" r="3"/>', '<text/>'), "unsupported-element"],
  ["XML declaration", (s: string) => '<?xml version="1.0"?>' + s, "invalid-markup"],
  ["DTD declaration", (s: string) => '<!DOCTYPE svg>' + s, "invalid-markup"],
  ["entity in geometry", (s: string) => s.replace('cx="18"', 'cx="&#49;8"'), "invalid-markup"],
  ["unbalanced markup", (s: string) => s.replace("</svg>", ""), "invalid-markup"],
] as const) {
  test("refuse " + label + " even with the input's exact revised digest", () => {
    const root = fresh(); writeSource(root, manifest(), transform(originalSource)); refuses(root, code);
  });
}

test("duplicate source path across concept/variant boundaries refuses", () => {
  const root = fresh(), m = manifest();
  const heavy = structuredClone(entry(m)); heavy.source = "glyphs/registry-proof-heavy.svg";
  heavy.provenance.construction = "Synthetic same primitive shape using the explicit heavier stroke for variant-path admission calibration only.";
  const source = originalSource.replace('stroke-width="2"', 'stroke-width="2.5"');
  heavy.bytes = Buffer.byteLength(source); heavy.sha256 = createHash("sha256").update(source).digest("hex");
  writeFileSync(join(root, heavy.source), source);
  m.glyphs["registry-proof"]!["heavy"] = heavy;
  m.glyphs["registry-proof-heavy"] = { default: structuredClone(heavy) };
  writeManifest(root, m);
  refuses(root, "duplicate-source-path", "registry-proof-heavy/default");
});
test("unregistered SVG cannot enter the admitted source directory", () => {
  const root = fresh();
  writeFileSync(join(root, "glyphs/unregistered.svg"), originalSource);
  refuses(root, "unregistered-source", "unregistered.svg");
});
test("source directory link is refused before opening a path inside it", () => {
  const root = fresh(), other = fresh();
  rmSync(join(root, "glyphs"), { recursive: true });
  symlinkSync(join(other, "glyphs"), join(root, "glyphs"));
  refuses(root, "source-path-refused");
});
test("manifest is bounded and duplicate decoded keys nested in provenance refuse", () => {
  const root = fresh();
  writeManifest(root, originalManifest.replace('"author": "NeerajCodz"', '"author": "NeerajCodz", "a\\u0075thor": "NeerajCodz"'));
  refuses(root, "duplicate-key");
  writeManifest(root, '{"unrecognized":' + '['.repeat(18) + '0' + ']'.repeat(18) + '}');
  refuses(root, "manifest-depth", "registry");
  writeManifest(root, " ".repeat(1_048_577));
  refuses(root, "invalid-source-size", "registry");
});
test("unsupported ordinary element name is glyph-specific, not a JavaScript object property", () => {
  const root = fresh();
  writeSource(root, manifest(), originalSource.replace('<circle cx="18" cy="7" r="3"/>', '<constructor/>'));
  refuses(root, "unsupported-element");
});
for (const [label, markup, code] of [
  ["path arc flag", '<path d="M 4 4 A 3 3 0 2 0 12 12"/>', "invalid-geometry"],
  ["path arc negative radius", '<path d="M 4 4 A -3 3 0 0 1 12 12"/>', "invalid-geometry"],
  ["unsupported path command", '<path d="M 4 4 R 12 12"/>', "invalid-geometry"],
  ["empty path", '<path d="M 4 4"/>', "invalid-geometry"],
  ["incomplete polygon points", '<polygon points="4,4 10,4 10"/>', "invalid-geometry"],
  ["negative rectangle width", '<rect x="4" y="4" width="-5" height="5"/>', "invalid-geometry"],
  ["namespaced resource attribute", '<circle cx="6" cy="6" r="2" xlink:href="https://example.invalid/fixture.svg"/>', "invalid-markup"],
  ["unsupported use element", '<use/>', "unsupported-element"],
  ["unsupported animation element", '<animate/>', "unsupported-element"],
  ["unsupported foreign element", '<foreignObject/>', "unsupported-element"],
  ["shape overrides inherited foreground", '<circle cx="6" cy="6" r="2" fill="red"/>', "unsupported-attribute"],
] as const) {
  test("refuse " + label + " without interpreting linked or drawable content", () => {
    const root = fresh();
    writeSource(root, manifest(), originalSource.replace('<circle cx="18" cy="7" r="3"/>', markup));
    refuses(root, code);
  });
}
test("whitelisted original finite primitives and path commands validate together", () => {
  const root = fresh(), m = manifest();
  entry(m).provenance.construction = "Original synthetic controls for line, polygon, polyline, rectangle, ellipse, and finite curve/arc/closure parser; no visual approval.";
  const markup = [
    '<line x1="4" y1="4" x2="7" y2="4"/>',
    '<polygon points="3,5 9,5 6,9"/>',
    '<polyline points="12 15 16 15 16 19"/>',
    '<rect x="12" y="4" width="7" height="4" rx="1" ry="1"/>',
    '<ellipse cx="6" cy="18" rx="2" ry="1"/>',
    '<path d="M 3 10 h 4 v 2 C 9 12 9 14 11 14 S 13 14 15 12 Q 17 10 19 12 T 21 14 A 1 1 0 0 1 20 15 Z"/>',
  ].join("\n");
  // This synthetic geometry deliberately exercises parser shapes, not a rendered layout claim.
  writeSource(root, m, originalSource.replace('<circle cx="18" cy="7" r="3"/>', markup));
  expect(JSON.parse(validateGlyphRegistry(root)).glyphs["registry-proof"].default.bytes).toBe(entry(m).bytes);
});
