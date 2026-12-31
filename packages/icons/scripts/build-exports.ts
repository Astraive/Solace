/** Build-only exact local per-glyph package. No registry publish, catalog
 * mutation, wildcard export, eager runtime barrel, or workspace install. */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { validateGlyphRegistry } from "./validate-glyphs.ts";

const owner = fileURLToPath(new URL("../", import.meta.url));
const repo = resolve(fileURLToPath(new URL("../../../", import.meta.url)));
const pin = (bytes: Uint8Array) => ({ bytes: bytes.byteLength, sha256: createHash("sha256").update(bytes).digest("hex") });
const json = (value: unknown) => JSON.stringify(value, null, 2) + "\n";
const refuse = (code: string): never => { throw new Error(code); };
type Registry = { scope: string; glyphs: Record<string, Record<string, { source: string; bytes: number; sha256: string; revision: number }>> };
interface Entry { name: string; variant: string; subpath: string; source: string; bytes: number; sha256: string; revision: number; literal: string; js: string; types: string }

function sourceRows(catalogRoot: string): Entry[] {
  // The original validator checks the complete bounded path/geometry/digest/
  // provenance inventory. Consume only its exact admitted result.
  const registry = JSON.parse(validateGlyphRegistry(catalogRoot)) as Registry;
  if (registry.scope !== "catalog") refuse("catalog-only");
  const rows: Entry[] = [];
  for (const name of Object.keys(registry.glyphs).sort()) {
    const variants = registry.glyphs[name]!;
    for (const variant of Object.keys(variants).sort()) {
      const record = variants[variant]!;
      const path = join(catalogRoot, record.source), stat = lstatSync(path);
      if (!stat.isFile() || stat.isSymbolicLink() || realpathSync(path) !== path || stat.size !== record.bytes) refuse("source-changed");
      const bytes = readFileSync(path), checked = pin(bytes);
      if (checked.bytes !== record.bytes || checked.sha256 !== record.sha256) refuse("source-changed");
      const source = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
      if (!Buffer.from(new TextEncoder().encode(source)).equals(bytes)) refuse("source-changed");
      const subpath = `./${name}${variant === "default" ? "" : "/" + variant}`;
      const entry = `dist/glyphs/${name}/${variant}`;
      rows.push({ name, variant, subpath, source: record.source, bytes: record.bytes, sha256: record.sha256, revision: record.revision, literal: source, js: entry + ".js", types: entry + ".d.ts" });
    }
  }
  if (!rows.length) refuse("empty-catalog");
  return rows;
}

function assertDestination(target: string): void {
  if (existsSync(target)) refuse("output-exists");
  try { lstatSync(target); refuse("output-exists"); } catch (error) {
    if (!(error && typeof error === "object" && "code" in error && error.code === "ENOENT")) throw error;
  }
  const inside = relative(repo, target);
  if (!inside || (!inside.startsWith("../") && !isAbsolute(inside))) refuse("external-output-required");
  const parent = dirname(target);
  if (realpathSync(parent) !== parent || !lstatSync(parent).isDirectory()) refuse("output-parent");
}

function buildRuntime(stage: string): string[] {
  const runtime = join(stage, "runtime"), graphPath = join(stage, "runtime-meta.json");
  mkdirSync(runtime);
  const built = Bun.spawnSync([process.execPath, "build", "src/packed-glyph.ts", "--dts", "--format=esm", "--target=browser", "--packages=external", `--outdir=${runtime}`, `--metafile=${graphPath}`], { cwd: owner, stdout: "pipe", stderr: "pipe" });
  if (built.exitCode !== 0) throw new Error("runtime-build: " + new TextDecoder().decode(built.stderr));
  const metadata = JSON.parse(readFileSync(graphPath, "utf8")) as { inputs: Record<string, unknown>; outputs: Record<string, { imports?: unknown[] }> };
  const inputs = Object.keys(metadata.inputs).sort();
  const wanted = ["src/glyph-source.ts", "src/packed-glyph.ts", "src/svg-render.ts"];
  if (JSON.stringify(inputs) !== JSON.stringify(wanted)) refuse("runtime-graph");
  const outputs = Object.values(metadata.outputs);
  if (outputs.length !== 1 || outputs.some(o => (o.imports?.length ?? 0) !== 0)) refuse("runtime-graph");
  return inputs;
}

export function buildGlyphExports(catalogDirectory: string, externalOutput: string) {
  const catalog = resolve(catalogDirectory), target = resolve(externalOutput);
  assertDestination(target);
  const rows = sourceRows(catalog);
  const stage = mkdtempSync(join(dirname(target), ".solace-icon009-stage-"));
  try {
    const runtimeInputs = buildRuntime(stage);
    const root = join(stage, "artifact"), internal = join(root, "dist/internal");
    mkdirSync(internal, { recursive: true });
    const runtimeFiles = readdirSync(join(stage, "runtime")).sort();
    const expected = ["glyph-source.d.ts", "packed-glyph.d.ts", "packed-glyph.js", "svg-render.d.ts"];
    // Bun declaration emission also produces .aot.ts intermediates; they
    // must never enter the staged local dependency-free consumer package.
    const accepted = runtimeFiles.filter(n => !n.endsWith(".aot.ts"));
    if (JSON.stringify(accepted) !== JSON.stringify(expected)) refuse("runtime-inventory:" + accepted.join(","));
    const files: string[] = [];
    for (const name of expected) {
      const path = `dist/internal/${name}`;
      writeFileSync(join(internal, name), readFileSync(join(stage, "runtime", name)));
      files.push(path);
    }
    const exports: Record<string, { types: string; import: string; default: string }> = {};
    for (const row of rows) {
      if (Object.hasOwn(exports, row.subpath)) refuse("export-collision");
      mkdirSync(dirname(join(root, row.js)), { recursive: true });
      writeFileSync(join(root, row.js), `import { bindPackedGlyph } from "../../internal/packed-glyph.js";\nexport const render = bindPackedGlyph(${JSON.stringify(row.literal)}, ${JSON.stringify(row.variant)}, ${JSON.stringify(`${row.name}/${row.variant}`)});\n`);
      writeFileSync(join(root, row.types), `import type { BoundGlyph } from "../../internal/packed-glyph.js";\nexport type { GlyphSize, SvgInstanceDocument, SvgInstanceNode, SvgRenderOptions } from "../../internal/packed-glyph.js";\nexport declare const render: BoundGlyph;\n`);
      exports[row.subpath] = { types: "./" + row.types, import: "./" + row.js, default: "./" + row.js };
      files.push(row.js, row.types);
    }
    files.sort();
    const manifest = { name: "solace-icons", version: "0.0.0", private: true, type: "module", exports, files };
    writeFileSync(join(root, "package.json"), json(manifest));
    const pins = Object.fromEntries(["package.json", ...files].map(path => [path, pin(readFileSync(join(root, path)))]));
    const result = { schema: "solace.icon009-local-artifact.v1", catalog: pin(readFileSync(join(catalog, "glyphs.json"))), runtimeInputs, glyphs: rows.map(({ literal: _literal, ...row }) => row), pins };
    // The destination was required absent; only our own private stage can
    // be removed on failure. Do not replace an existing nominated artifact.
    assertDestination(target); renameSync(root, target);
    return result;
  } finally { rmSync(stage, { recursive: true, force: true }); }
}

if (import.meta.main) {
  try {
    const args = Bun.argv.slice(2);
    if (args.length !== 1 || !args[0]) refuse("usage: build-exports.ts <fresh external artifact path>");
    process.stdout.write(json(buildGlyphExports(owner, args[0]!)));
  } catch (error) { console.error(error instanceof Error ? error.message : "build-exports-failed"); process.exitCode = 1; }
}
