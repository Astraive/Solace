import { lstatSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

// Maintain a private, pinned, single-lock development workspace. This does
// not check editor artifacts or grant support for a consumer runtime.
const root = fileURLToPath(new URL("../", import.meta.url));
const lockNames = new Set([
  "bun.lock",
  "bun.lockb",
  "package-lock.json",
  "npm-shrinkwrap.json",
  "pnpm-lock.yaml",
  "pnpm-lock.yml",
  "yarn.lock",
]);

function fail(reason: string): never {
  console.error(reason);
  process.exit(1);
}

function regularFile(path: string, error: string) {
  try {
    const stat = lstatSync(path);
    if (!stat.isFile()) fail(error);
    return stat;
  } catch {
    return fail(error);
  }
}

function rootEntryExists(path: string): boolean {
  try {
    lstatSync(path);
    return true;
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") {
      return false;
    }
    return fail("Cannot inspect root lockfile inventory.");
  }
}

function gitOutput(args: string[]): string {
  try {
    const result = Bun.spawnSync(["git", ...args], {
      cwd: root,
      stdout: "pipe",
      stderr: "pipe",
    });
    if (result.exitCode !== 0) fail("Git inventory unavailable.");
    return new TextDecoder().decode(result.stdout);
  } catch {
    return fail("Git inventory unavailable.");
  }
}

const manifestPath = join(root, "package.json");
regularFile(manifestPath, "Expected a regular private workspace manifest.");
let manifest: unknown;
try {
  manifest = await Bun.file(manifestPath).json();
} catch {
  fail("Invalid workspace manifest JSON.");
}
if (typeof manifest !== "object" || manifest === null || Array.isArray(manifest)) {
  fail("Invalid workspace manifest.");
}
if (!("private" in manifest) || manifest.private !== true) {
  fail("Expected a private workspace package.");
}
if (!("packageManager" in manifest) || manifest.packageManager !== `bun@${Bun.version}`) {
  fail("Bun pin mismatch: use the exact version declared in packageManager.");
}
if (!("workspaces" in manifest) || !Array.isArray(manifest.workspaces)) {
  fail("Expected packages/* and apps/* workspace patterns.");
}
const workspaces: unknown[] = manifest.workspaces;
if (workspaces.length !== 2 || !workspaces.includes("packages/*") || !workspaces.includes("apps/*")) {
  fail("Expected packages/* and apps/* workspace patterns.");
}

const checkout = gitOutput(["rev-parse", "--show-toplevel"]).trim();
try {
  if (realpathSync(checkout) !== realpathSync(root)) {
    fail("Git inventory must refer to this checkout root.");
  }
} catch {
  fail("Git inventory unavailable for this checkout root.");
}
const visiblePaths = new Set(
  gitOutput(["ls-files", "--cached", "--others", "--exclude-standard", "-z"])
    .split("\0")
    .filter(Boolean),
);
const visibleLocks = [...visiblePaths].filter(path =>
  lockNames.has(path.split("/").at(-1) ?? ""),
);
const alternateRootLock = [...lockNames].some(name =>
  name !== "bun.lock" && rootEntryExists(join(root, name)),
);
if (visibleLocks.length !== 1 || visibleLocks[0] !== "bun.lock" || alternateRootLock) {
  fail("Expected exactly one root bun.lock and no alternate or nested Git-visible lockfile.");
}

const lockPath = join(root, "bun.lock");
const lockStat = regularFile(lockPath, "Expected a regular nonempty root bun.lock.");
if (lockStat.size === 0) fail("Expected a nonempty root bun.lock.");
let digest: string;
try {
  digest = new Bun.CryptoHasher("sha256")
    .update(new Uint8Array(await Bun.file(lockPath).arrayBuffer()))
    .digest("hex");
} catch {
  fail("Cannot read root bun.lock.");
}

console.log(`Bun ${Bun.version}; private workspace patterns checked; one root bun.lock SHA-256 ${digest}`);
