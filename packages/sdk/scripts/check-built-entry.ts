// Verify the narrow Bun-generated headless package output. This is an output
// inventory/declared local declaration-closure check, not an arbitrary TS
// parser or JavaScript security sandbox. The installed strict compiler and
// source boundary checker independently qualify actual resolution.
import { lstatSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const LIMIT_FILE = 1024 * 1024;
const LIMIT_DECLARATIONS = 32;
const RUNTIME = "dist/index.js";
const TYPE_ROOT = "dist/index.d.ts";
// Bun 1.5 --dts emits this additional typed compiler output. It is not
// declared, packed, installed or supported as a public runtime/type role.
const BUILD_AUXILIARY = "dist/index.aot.ts";
const DECLARATION = /^dist\/[a-z][a-z0-9-]*\.d\.ts$/;
const LOCAL_TYPE_REF = /^\.\/([a-z][a-z0-9-]*)\.js$/;
type Row = Record<string, unknown>;
type Edge = Readonly<{ from: string; to: string }>;

export type BuiltEntryReceipt = Readonly<{
  runtimeEntry: string;
  typeRoot: string;
  declarations: readonly string[];
  declarationEdges: readonly Edge[];
  buildAuxiliary?: typeof BUILD_AUXILIARY;
}>;

function fail(code: string): never {
  throw new Error("built-entry:" + code);
}
function row(value: unknown): Row {
  if (!value || typeof value !== "object" || Array.isArray(value)) return fail("manifest-shape");
  return value as Row;
}
function exactKeys(value: Row, keys: readonly string[]): boolean {
  return JSON.stringify(Object.keys(value).sort()) === JSON.stringify([...keys].sort());
}
function ordinaryDirectory(path: string, reason: string): void {
  try { if (lstatSync(path).isDirectory()) return; } catch { /* Finite refusal below. */ }
  fail(reason);
}
function regularText(root: string, relative: string): string {
  let info;
  try { info = lstatSync(join(root, relative)); }
  catch {
    return fail((DECLARATION.test(relative) ? "missing-declaration:" : "missing-output:") + relative);
  }
  if (!info.isFile()) return fail("nonregular-output:" + relative);
  if (info.size < 1 || info.size > LIMIT_FILE) return fail("output-extent:" + relative);
  const bytes = readFileSync(join(root, relative));
  if (bytes.length !== info.size || bytes.length > LIMIT_FILE) return fail("output-extent:" + relative);
  try { return new TextDecoder("utf-8", {fatal:true}).decode(bytes); }
  catch { return fail("output-encoding:" + relative); }
}
function references(source: string): Set<string> {
  // The reviewed emitted profile uses ordinary literal static imports/
  // reexports and may use an inline import type. Do not try to understand
  // arbitrary declaration syntax. Strict installed type checking is separate.
  if (/^\s*\/\/\/\s*<reference\b|\bdeclare\s+module\s+["']/m.test(source))
    return fail("external-declaration-reference");
  const refs = new Set<string>();
  const patterns = [
    /\bfrom\s+(["'])([^"'\r\n]+)\1/g,
    /\bimport\s*\(\s*(["'])([^"'\r\n]+)\1/g,
    /(?:^|\n)\s*import\s*(["'])([^"'\r\n]+)\1/g,
  ];
  for (const pattern of patterns) {
    for (const match of source.matchAll(pattern)) {
      const local = LOCAL_TYPE_REF.exec(match[2]!);
      if (!local) return fail("external-declaration-reference");
      refs.add("dist/" + local[1] + ".d.ts");
    }
  }
  return refs;
}

export function verifyBuiltEntry(root: string, mode: "installed" | "build" = "installed"): BuiltEntryReceipt {
  if (mode !== "installed" && mode !== "build") fail("mode");
  ordinaryDirectory(root, "package-root");
  ordinaryDirectory(join(root, "dist"), "dist-directory");
  let manifest: Row;
  try { manifest = row(JSON.parse(regularText(root, "package.json"))); }
  catch { return fail("manifest-shape"); }
  if (manifest.name !== "solace-sdk" || manifest.private !== true || manifest.type !== "module"
      || manifest.types !== "./" + TYPE_ROOT) return fail("manifest-shape");
  const exports = row(manifest.exports);
  if (!exactKeys(exports, ["."])) return fail("root-exports");
  const entry = row(exports["."]);
  if (!exactKeys(entry, ["types","import","default"]) || entry.types !== "./" + TYPE_ROOT
      || entry.import !== "./" + RUNTIME || entry.default !== "./" + RUNTIME) return fail("root-exports");
  for (const group of ["dependencies","devDependencies","peerDependencies","optionalDependencies","bundledDependencies"])
    if (Object.hasOwn(manifest, group)) return fail("dependency");
  const files = manifest.files;
  if (!Array.isArray(files) || files.length < 2 || files.length > LIMIT_DECLARATIONS + 1
      || files.some(path => typeof path !== "string" || (path !== RUNTIME && !DECLARATION.test(path))))
    return fail("manifest-files");
  const wanted = new Set<string>(files);
  if (wanted.size !== files.length || !wanted.has(RUNTIME) || !wanted.has(TYPE_ROOT))
    return fail("manifest-files");
  const declarations = [...wanted].filter(path=>DECLARATION.test(path)).sort();
  regularText(root, RUNTIME);
  const sources = new Map(declarations.map(path=>[path,regularText(root,path)]));
  if (mode === "build") regularText(root, BUILD_AUXILIARY);
  const expectedNames = [...wanted, ...(mode === "build" ? [BUILD_AUXILIARY] : [])]
    .map(path=>path.slice("dist/".length)).sort();
  if (JSON.stringify(readdirSync(join(root,"dist")).sort()) !== JSON.stringify(expectedNames))
    return fail("dist-inventory");
  const edges: Edge[] = [];
  const adjacency = new Map<string,Set<string>>();
  for (const path of declarations) {
    const refs = references(sources.get(path)!);
    for (const to of [...refs].sort()) {
      if (!sources.has(to)) return fail("missing-declaration:" + to);
      edges.push(Object.freeze({from:path,to}));
    }
    adjacency.set(path, refs);
  }
  const seen = new Set<string>();
  const pending = [TYPE_ROOT];
  while (pending.length) {
    const path = pending.pop()!;
    if (seen.has(path)) continue;
    seen.add(path);
    for (const next of adjacency.get(path)!) pending.push(next);
  }
  if (seen.size !== declarations.length) return fail("unreachable-declaration");
  return Object.freeze({runtimeEntry:RUNTIME,typeRoot:TYPE_ROOT,
    declarations:Object.freeze(declarations),declarationEdges:Object.freeze(edges),
    ...(mode === "build" ? {buildAuxiliary: BUILD_AUXILIARY} : {})});
}

if (import.meta.main) {
  try {
    if (process.argv.length > 3) fail("arguments");
    const root = process.argv[2] ?? fileURLToPath(new URL("../",import.meta.url));
    console.log(JSON.stringify(verifyBuiltEntry(root, process.argv[2] === undefined ? "build" : "installed")));
  } catch(error) {
    console.error(error instanceof Error ? error.message : "built-entry:invalid");
    process.exitCode = 1;
  }
}
