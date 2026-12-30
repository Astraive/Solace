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
  files: ["dist/index.js", "dist/index.d.ts", "dist/session.d.ts"],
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
  include: ["src/index.ts", "src/session.ts"],
};

// Closed package entry and one owned, dependency-free module. The runtime
// scan sees actual value edges; the conservative source-token refusal also
// covers erased type references and unscanned dependency syntax. This is a
// scoped source/package fence, not a general hostile-code sandbox.
const publicEntry = "export {\n  SDK_SESSION_CONTRACT,\n  SessionLifecycleError,\n  openSession,\n  type SdkSessionContract,\n  type BindingContext,\n  type SessionOpenRequest,\n  type BindingSnapshot,\n  type BindingDelivery,\n  type BindingOperation,\n  type ScopedSessionBinding,\n  type BindingFactory,\n  type SessionLifecycleState,\n  type SessionLifecycleCode,\n  type EditingSession,\n} from \"./session.js\";";
const publicValues = ["SDK_SESSION_CONTRACT", "SessionLifecycleError", "openSession"];
const ownedValues = [
  "SDK_SESSION_CONTRACT", "SessionLifecycleError", "captureSessionBaseline",
  "openSession", "runSessionOperation", "subscribeSessionBinding",
];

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
      || !isDeepStrictEqual(readdirSync(src).sort(), ["index.ts", "session.ts"])) fail("sources");
  } catch {
    fail("sources");
  }
  checkJson(join(root, "package.json"), manifest, "manifest");
  checkJson(join(root, "tsconfig.json"), compiler, "compiler");
  const source = readRegular(join(src, "index.ts"), "sources");
  const owned = readRegular(join(src, "session.ts"), "sources");
  let scan: ReturnType<Bun.Transpiler["scan"]>;
  let ownedScan: ReturnType<Bun.Transpiler["scan"]>;
  try {
    const transpiler = new Bun.Transpiler({ loader: "ts" });
    scan = transpiler.scan(source);
    ownedScan = transpiler.scan(owned);
  } catch {
    return fail("source-parse");
  }
  if (!isDeepStrictEqual(scan.imports, [{ kind: "import-statement", path: "./session.js" }])
    || ownedScan.imports.length !== 0) fail("source-import");
  if (source.trim() !== publicEntry || !isDeepStrictEqual(scan.exports.sort(), publicValues))
    fail("source-shape");
  // The owned module admits no dependency syntax at all, including erased
  // declarations, ambient references, dynamic loaders, or escaped tokens.
  // The ES-only strict library compiler is an independent positive check.
  if (/\b(?:import|require|from|eval|Function|globalThis|window|document|navigator|fetch|WebSocket|process|Bun|Deno|Buffer)\b|\\u|<reference\b/.test(owned)
    || !isDeepStrictEqual(ownedScan.exports.sort(), ownedValues)) fail("source-shape");
}

if (import.meta.main) {
  try {
    verifyHeadless(fileURLToPath(new URL("../", import.meta.url)));
    console.log("SDK headless boundary: private dependency-free entry and lifecycle module");
  } catch (error) {
    console.error(error instanceof Error ? error.message : "headless:invalid");
    process.exitCode = 1;
  }
}
