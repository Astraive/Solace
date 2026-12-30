import { lstatSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { fileURLToPath } from "node:url";

const manifest = {
  name: "solace-sdk",
  version: "0.0.0",
  private: true,
  type: "module",
  types: "./dist/index.d.ts",
  exports: { ".": {
    types: "./dist/index.d.ts",
    import: "./dist/index.js",
    default: "./dist/index.js",
  } },
  files: ["dist/index.js", "dist/index.d.ts"],
  scripts: {
    "check:boundary": "bun scripts/check-headless.ts",
    check: "bun run check:boundary && bun check --no-script -p tsconfig.json",
    build: "bun run check && bun build src/index.ts --dts --format=esm --target=browser --packages=external --outdir=dist",
    test: "bun run check && bun check --no-script -p tsconfig.test.json && bun test --timeout 60000 test",
    prepack: "bun run build",
  },
};
const compiler = {
  compilerOptions: {
    target: "ESNext",
    module: "Preserve",
    moduleResolution: "bundler",
    lib: ["ESNext"],
    types: [],
    strict: true,
    noEmit: true,
    noUncheckedIndexedAccess: true,
    skipLibCheck: false,
  },
  include: ["src/index.ts"],
};

// This first entry is deliberately a closed bootstrap grammar, not a generic
// TypeScript dependency analyzer. Expanding it requires a reviewed source
// boundary and actual import-fence controls alongside the next SDK ticket.
const bootstrap = 'export const SDK_SESSION_CONTRACT = "sdk-session-v1" as const;\nexport type SdkSessionContract = typeof SDK_SESSION_CONTRACT;';

function fail(code: string): never {
  throw new Error(`headless:${code}`);
}

function readRegular(path: string, code: string): string {
  try {
    if (!lstatSync(path).isFile()) fail(code);
    return new TextDecoder("utf-8", { fatal: true }).decode(readFileSync(path));
  } catch {
    return fail(code);
  }
}

function checkJson(path: string, expected: unknown, code: string): void {
  try {
    const source = readRegular(path, code);
    // Compare the complete admitted JSON token sequence (whitespace outside
    // strings excepted). No duplicate properties, aliases, or ambiguous
    // manifest/compiler fields may disappear through JSON.parse.
    const compact = source.replace(/"(?:\\.|[^"\\])*"|\s+/g, token => token.startsWith('"') ? token : "");
    if (!isDeepStrictEqual(JSON.parse(source), expected)
      || compact !== JSON.stringify(expected)) fail(code);
  } catch {
    fail(code);
  }
}

export function verifyHeadless(root: string): void {
  const src = join(root, "src");
  try {
    if (!lstatSync(root).isDirectory() || !lstatSync(src).isDirectory()
      || !isDeepStrictEqual(readdirSync(src), ["index.ts"])) fail("sources");
  } catch {
    fail("sources");
  }
  checkJson(join(root, "package.json"), manifest, "manifest");
  checkJson(join(root, "tsconfig.json"), compiler, "compiler");
  const source = readRegular(join(src, "index.ts"), "sources");
  let scan: ReturnType<Bun.Transpiler["scan"]>;
  try {
    scan = new Bun.Transpiler({ loader: "ts" }).scan(source);
  } catch {
    return fail("source-parse");
  }
  if (scan.imports.length !== 0) fail("source-import");
  // Bun's runtime import scan intentionally omits type-only references.
  // The complete admitted entry grammar rejects those and every other
  // source/host surface, even when the transpiler erases it.
  if (source.trim() !== bootstrap
    || !isDeepStrictEqual(scan.exports, ["SDK_SESSION_CONTRACT"])) fail("source-shape");
}

if (import.meta.main) {
  try {
    verifyHeadless(fileURLToPath(new URL("../", import.meta.url)));
    console.log("SDK headless boundary: private dependency-free bootstrap entry");
  } catch (error) {
    console.error(error instanceof Error ? error.message : "headless:invalid");
    process.exitCode = 1;
  }
}
