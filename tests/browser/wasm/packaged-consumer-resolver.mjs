// Copied unchanged into an external consumer; no project source import.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";

const name = "solace-wasm-local-fixture";
const expected = join(process.cwd(), "node_modules", name, "dist", "solace-bootstrap.mjs");
const resolved = fileURLToPath(import.meta.resolve(name));
if (resolved !== expected || realpathSync(resolved) !== expected) throw Error("installed-root-resolution");
const loader = await import(name);
if (typeof loader.initializeExchange !== "function" || typeof loader.decodeCompactPatch !== "function") {
  throw Error("installed-root-exports");
}
let unexportedRefused = false;
try { await import(name + "/dist/generated/solace_wasm.js"); } catch { unexportedRefused = true; }
if (!unexportedRefused) throw Error("unexported-subpath");
console.log(JSON.stringify({ rootResolved: true, packageRelativePath: "dist/solace-bootstrap.mjs",
  rootModuleImported: true, unexportedRefused }));
