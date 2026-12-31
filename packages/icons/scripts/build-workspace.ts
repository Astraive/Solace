/** Explicit local build for the private workspace member. No arbitrary
 * output CLI path, source manifest rewrite, registry publish or deletion
 * of an existing dist. This is a trusted serialized build, not a racing
 * filesystem sandbox; noncooperating external writers are outside scope. */
import { createHash } from "node:crypto";
import { closeSync, constants, fstatSync, lstatSync, mkdtempSync, openSync, readFileSync, readSync, readdirSync, realpathSync, renameSync, rmSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildGlyphExports } from "./build-exports.ts";

const owner = resolve(fileURLToPath(new URL("../", import.meta.url)));
const repo = resolve(fileURLToPath(new URL("../../../", import.meta.url)));
const scripts = { check: "bun check --no-script -p tsconfig.json", build: "bun scripts/build-workspace.ts", test: "bun run check && bun test --check tests/*.test.ts" };
const json = (x: unknown) => JSON.stringify(x, null, 2) + "\n";
const pin = (bytes: Uint8Array) => ({ bytes: bytes.byteLength, sha256: createHash("sha256").update(bytes).digest("hex") });
const refuse = (code: string): never => { throw new Error(code); };

/** Read only a regular owned manifest, bounded before allocating bytes. The
 * trusted serialized checkout remains the scope; no broad filesystem claim. */
export function readWorkspaceManifest(directory: string): Buffer {
  const root=resolve(directory), path=join(root,"package.json");
  try {
    if (realpathSync(root)!==root || !lstatSync(root).isDirectory()) refuse("workspace-source-manifest-refused");
    const before=lstatSync(path);
    if (!before.isFile() || before.isSymbolicLink() || realpathSync(path)!==path || before.size<=0 || before.size>1_048_576) refuse("workspace-source-manifest-refused");
    const fd=openSync(path,constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
    try {
      const opened=fstatSync(fd);
      if (!opened.isFile() || opened.dev!==before.dev || opened.ino!==before.ino || opened.size!==before.size) refuse("workspace-source-manifest-refused");
      const bytes=Buffer.alloc(opened.size); let at=0;
      while (at<bytes.length) { const n=readSync(fd,bytes,at,bytes.length-at,at); if (!n) refuse("workspace-source-manifest-refused"); at+=n; }
      const after=fstatSync(fd);
      if (after.size!==opened.size || after.mtimeMs!==opened.mtimeMs || after.ctimeMs!==opened.ctimeMs) refuse("workspace-source-manifest-refused");
      return bytes;
    } finally { closeSync(fd); }
  } catch { return refuse("workspace-source-manifest-refused"); }
}

/** The committed private source manifest is the generated exact artifact
 * export/file manifest plus these fixed local scripts, with no other fields. */
export function verifyWorkspaceManifest(source: string, generated: string): void {
  let value: unknown;
  try { value = JSON.parse(generated); } catch { return refuse("generated-manifest"); }
  if (!value || typeof value !== "object" || Array.isArray(value)) return refuse("generated-manifest");
  const artifact = value as Record<string, unknown>;
  if (Object.keys(artifact).join(",") !== "name,version,private,type,exports,files" ||
      artifact.name !== "solace-icons" || artifact.version !== "0.0.0" || artifact.private !== true || artifact.type !== "module" ||
      json(artifact) !== generated) refuse("generated-manifest");
  if (source !== json({...artifact, scripts})) refuse("workspace-manifest-drift");
}

/** Use the owning checkout's actual Git tracked/ignore inventory, never a
 * caller-nominated deletion or a generated role tracked in source history. */
export function requireIgnoredDist(directory: string): void {
  const root = resolve(directory);
  if (realpathSync(root) !== root || !lstatSync(root).isDirectory()) refuse("workspace-source-path");
  const tracked = Bun.spawnSync(["git", "-C", root, "ls-files", "-z", "--", "dist"], {stdout:"pipe", stderr:"pipe"});
  if (tracked.exitCode !== 0) refuse("dist-inventory-unavailable");
  if (tracked.stdout.byteLength) refuse("dist-tracked");
  const ignored = Bun.spawnSync(["git", "-C", root, "check-ignore", "--no-index", "--", "dist/.solace-build-probe"], {stdout:"pipe", stderr:"pipe"});
  if (ignored.exitCode !== 0) refuse("dist-not-ignored");
}

function absent(path: string): boolean {
  try { lstatSync(path); return false; }
  catch (err) {
    if (err && typeof err === "object" && "code" in err && err.code === "ENOENT") return true;
    throw err;
  }
}
function snapshot(directory: string) {
  const root = resolve(directory), rootStat = lstatSync(root);
  if (!rootStat.isDirectory() || rootStat.isSymbolicLink() || realpathSync(root) !== root) refuse("dist-path-refused");
  const dirs: string[] = [], files = new Map<string, Buffer>();
  let seen = 0, total = 0;
  const scan = (prefix: string, depth: number) => {
    if (depth > 8) refuse("dist-inventory-limit");
    for (const name of readdirSync(join(root,prefix)).sort()) {
      if (++seen > 4096 || !name || name === "." || name === ".." || name.includes("\\")) refuse("dist-inventory-limit");
      const rel = prefix ? `${prefix}/${name}` : name, path=join(root,rel), stat=lstatSync(path);
      if (stat.isSymbolicLink() || realpathSync(path) !== path) refuse("dist-path-refused");
      if (stat.isDirectory()) { dirs.push(rel); scan(rel, depth+1); }
      else if (stat.isFile()) {
        if (stat.size > 4*1024*1024 || (total += stat.size) > 128*1024*1024) refuse("dist-inventory-limit");
        const bytes=readFileSync(path); if (bytes.length!==stat.size) refuse("dist-changed"); files.set(rel,bytes);
      } else refuse("dist-path-refused");
    }
  };
  scan("",0);
  return {dirs:dirs.sort(),files};
}
function same(a: ReturnType<typeof snapshot>, b: ReturnType<typeof snapshot>): boolean {
  return json(a.dirs) === json(b.dirs) && a.files.size === b.files.size && [...a.files].every(([name,bytes]) => b.files.get(name)?.equals(bytes));
}
const within = (parent: string, child: string) => { const path = relative(parent,child); return !path || (!path.startsWith("../") && !isAbsolute(path)); };

/** Internal activation helper for trusted generated and owned destinations.
 * A fresh complete same-device move, or exact existing bytes as a no-op.
 * Never remove or replace an existing destination. */
export function activateVerifiedDist(generated: string, destination: string): "activated" | "unchanged" {
  const from=resolve(generated), to=resolve(destination), parent=dirname(to);
  if (within(from,to) || within(to,from) || realpathSync(parent)!==parent || !lstatSync(parent).isDirectory()) refuse("dist-path-refused");
  const expected=snapshot(from);
  if (!expected.files.size) refuse("empty-generated-dist");
  if (!absent(to)) {
    if (!same(expected,snapshot(to))) refuse("dist-drift");
    return "unchanged";
  }
  if (lstatSync(from).dev!==lstatSync(parent).dev || !absent(to)) refuse("dist-destination-refused");
  // A cooperating build owns this ordinary isolated workspace. Portable
  // rename cannot promise no-clobber against a hostile racing empty dir.
  renameSync(from,to);
  if (!same(expected,snapshot(to))) refuse("dist-activation-changed");
  return "activated";
}

function buildWorkspace() {
  if (Bun.argv.slice(2).length) refuse("usage: build-workspace.ts");
  requireIgnoredDist(owner);
  const source=readWorkspaceManifest(owner);
  const parent=dirname(repo);
  if (realpathSync(repo)!==repo || realpathSync(parent)!==parent || lstatSync(parent).dev!==lstatSync(owner).dev) refuse("workspace-stage-device");
  const stage=mkdtempSync(join(parent,".solace-icon009-workspace-"));
  try {
    const artifact=join(stage,"artifact"), output=buildGlyphExports(owner,artifact), manifest=readFileSync(join(artifact,"package.json"));
    if (!source.equals(readWorkspaceManifest(owner))) refuse("workspace-source-manifest-changed");
    if (json(pin(manifest))!==json(output.pins["package.json"])) refuse("generated-manifest-changed");
    verifyWorkspaceManifest(source.toString("utf8"),manifest.toString("utf8"));
    const generated=join(artifact,"dist"), files=snapshot(generated).files;
    const expected=Object.fromEntries(Object.entries(output.pins).filter(([path])=>path.startsWith("dist/")));
    const observed=Object.fromEntries([...files].map(([path,bytes])=>["dist/"+path,pin(bytes)] as const).sort(([a],[b])=>a<b?-1:a>b?1:0));
    if (Object.keys(expected).length!==files.size || Object.entries(observed).some(([path,v])=>json(v)!==json(expected[path]))) refuse("generated-dist-changed");
    requireIgnoredDist(owner);
    const status=activateVerifiedDist(generated,join(owner,"dist"));
    return {schema:"solace.icon009-workspace-dist.v1",status,sourceManifest:pin(source),artifactManifest:pin(manifest),distFiles:observed};
  } finally { rmSync(stage,{recursive:true,force:true}); }
}
if (import.meta.main) {
  try { process.stdout.write(json(buildWorkspace())); }
  catch (error) { console.error(error instanceof Error ? error.message : "workspace-build-refused"); process.exitCode=1; }
}
