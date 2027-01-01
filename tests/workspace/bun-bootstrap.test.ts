import { afterEach, expect, test } from "bun:test";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const rootManifest = join(root, "package.json");
const rootLock = join(root, "bun.lock");
const checkPath = "scripts/check-bun-workspace.ts";
const temporary: string[] = [];
const decoder = new TextDecoder();

function run(args: string[], cwd: string, env?: Record<string, string | undefined>) {
  const result = Bun.spawnSync(args, { cwd, env, stdout: "pipe", stderr: "pipe" });
  return {
    code: result.exitCode,
    output: decoder.decode(result.stdout) + decoder.decode(result.stderr),
  };
}

function fixture() {
  const outer = mkdtempSync(join(tmpdir(), "solace-bun-bootstrap-"));
  temporary.push(outer);
  const cwd = join(outer, "checkout with spaces");
  const home = join(outer, "home");
  const template = join(outer, "empty-git-template");
  const cache = join(outer, "bun-cache");
  for (const path of [cwd, home, template, cache]) mkdirSync(path);
  const env = Object.fromEntries(
    Object.entries(process.env).filter(([key]) => !key.startsWith("GIT_")),
  );
  Object.assign(env, {
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_GLOBAL: join(outer, "gitconfig"),
    GIT_TEMPLATE_DIR: template,
    HOME: home,
    XDG_CONFIG_HOME: home,
    BUN_INSTALL_CACHE_DIR: cache,
    CI: "1",
    NO_COLOR: "1",
  });

  function write(path: string, contents: string) {
    const destination = join(cwd, path);
    mkdirSync(dirname(destination), { recursive: true });
    writeFileSync(destination, contents);
  }

  for (const file of ["package.json", "bun.lock", checkPath]) {
    const source = join(root, file);
    expect(existsSync(source)).toBe(true);
    const destination = join(cwd, file);
    mkdirSync(dirname(destination), { recursive: true });
    copyFileSync(source, destination);
  }
  write(".gitignore", "node_modules/\n");
  expect(run(["git", "init", "--quiet"], cwd, env).code).toBe(0);
  expect(run(["git", "add", "--all"], cwd, env).code).toBe(0);

  function editManifest(change: (value: Record<string, unknown>) => void) {
    const path = join(cwd, "package.json");
    const value: Record<string, unknown> = JSON.parse(readFileSync(path, "utf8"));
    change(value);
    write("package.json", JSON.stringify(value, null, 2) + "\n");
  }

  function check() {
    return run([process.execPath, checkPath], cwd, env);
  }
  return { cwd, env, write, editManifest, check };
}

afterEach(() => {
  for (const path of temporary.splice(0)) rmSync(path, { recursive: true, force: true });
});

test("root declares the exact Bun pin and a genuine strict tooling dependency", () => {
  expect(existsSync(rootManifest)).toBe(true);
  expect(existsSync(rootLock)).toBe(true);
  const manifest = JSON.parse(readFileSync(rootManifest, "utf8"));
  expect(manifest.private).toBe(true);
  expect(manifest.packageManager).toBe(`bun@${Bun.version}`);
  expect(manifest.workspaces).toEqual(["packages/*", "apps/*"]);
  expect(manifest.devDependencies["@types/bun"]).toBe("1.5.0");
});

test("documented root check runs on the actual checkout and reports its lock digest", () => {
  const before = readFileSync(rootLock);
  const expected = new Bun.CryptoHasher("sha256").update(before).digest("hex");
  const result = run([process.execPath, "run", "check"], root);
  expect(result.code).toBe(0);
  expect(result.output).toContain(`Bun ${Bun.version}`);
  expect(result.output).toContain(expected);
  expect(readFileSync(rootLock)).toEqual(before);
}, 30_000);

test("README-only planned MCP directory is not a registered workspace member", () => {
  const f = fixture();
  f.write("packages/mcp/README.md", "# Planning only — no package manifest\n");
  const value = f.check();
  expect(value.code).toBe(0);
  expect(value.output).toContain("root bun.lock");
  expect(existsSync(join(f.cwd, "packages/mcp/package.json"))).toBe(false);
});

test("rejects an unpinned or wrong active Bun version", () => {
  const f = fixture();
  f.editManifest(value => { value.packageManager = "bun@0.0.0"; });
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("Bun pin mismatch");
});

test("rejects a nonprivate root package", () => {
  const f = fixture();
  f.editManifest(value => { value.private = false; });
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("private workspace");
});

test("rejects unexpected workspace roots", () => {
  const f = fixture();
  f.editManifest(value => { value.workspaces = ["packages/*", "../outside/*"]; });
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("workspace patterns");
});

test("rejects missing root text lock", () => {
  const f = fixture();
  rmSync(join(f.cwd, "bun.lock"));
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("root bun.lock");
});

test("rejects an alternate untracked root lock", () => {
  const f = fixture();
  f.write("package-lock.json", "{}\n");
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("root bun.lock");
});

test("rejects a nested Bun lock in an actual package directory", () => {
  const f = fixture();
  f.write("packages/real-member/bun.lock", "not a root lock\n");
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("root bun.lock");
});

test("rejects an empty root lock instead of reporting a successful digest", () => {
  const f = fixture();
  f.write("bun.lock", "");
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("root bun.lock");
});

test.skipIf(process.platform === "win32")("rejects a linked lock instead of reading other bytes", () => {
  const f = fixture();
  f.write("other-fixture.txt", "not the root lock");
  const lock = join(f.cwd, "bun.lock");
  rmSync(lock);
  symlinkSync(join(f.cwd, "other-fixture.txt"), lock);
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("root bun.lock");
});

test("rejects an alternate root lock even if an ignore rule hides it", () => {
  const f = fixture();
  f.write(".gitignore", "node_modules/\npackage-lock.json\n");
  f.write("package-lock.json", "{}\n");
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("root bun.lock");
});

test("rejects a malformed package manifest", () => {
  const f = fixture();
  f.write("package.json", "{ invalid");
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("workspace manifest");
});

test("fails closed when the fixture is not a Git checkout", () => {
  const f = fixture();
  rmSync(join(f.cwd, ".git"), { recursive: true });
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("Git inventory");
});

test("frozen install rejects a new local dependency without altering the original lock", () => {
  const f = fixture();
  const lock = join(f.cwd, "bun.lock");
  const before = readFileSync(lock);
  f.write("drift-fixture/package.json", JSON.stringify({
    name: "synthetic-lock-drift",
    version: "0.0.0",
    private: true,
  }));
  f.editManifest(value => {
    const dependencies = value.devDependencies as Record<string, string>;
    dependencies["synthetic-lock-drift"] = "file:./drift-fixture";
  });
  const result = run([process.execPath, "install", "--frozen-lockfile"], f.cwd, f.env);
  expect(result.code).not.toBe(0);
  expect(result.output).toContain("lockfile is frozen");
  expect(result.output).toContain("synthetic-lock-drift");
  expect(readFileSync(lock)).toEqual(before);
  for (const name of ["package-lock.json", "npm-shrinkwrap.json", "yarn.lock", "pnpm-lock.yaml", "bun.lockb"]) {
    expect(existsSync(join(f.cwd, name))).toBe(false);
  }
}, 30_000);

test("root check runs the headless SDK boundary for a visible package", () => {
  const f = fixture();
  for (const name of ["package.json", "tsconfig.json", "src/index.ts", "src/session.ts", "src/commands.ts", "src/changes.ts", "src/extensions.ts", "src/selection.ts", "src/effects.ts", "src/document-io.ts", "src/history.ts", "src/extension-resolution.ts", "src/extension-options.ts", "src/binding-capabilities.ts", "scripts/check-headless.ts"]) {
    f.write(`packages/sdk/${name}`, readFileSync(join(root, "packages/sdk", name), "utf8"));
  }
  const accepted = f.check();
  expect(accepted.code).toBe(0);
  expect(accepted.output).toContain("SDK headless boundary");
  f.write("packages/sdk/src/index.ts",
    'import { createElement } from "react";\n' + readFileSync(join(root, "packages/sdk/src/index.ts"), "utf8"));
  const forbidden = f.check();
  expect(forbidden.code).toBe(1);
  expect(forbidden.output).toContain("headless:source-import");
});

test.skipIf(process.platform === "win32")("root check refuses a linked SDK tooling directory", () => {
  const f = fixture();
  f.write("packages/sdk/package.json", "{}");
  const source = mkdtempSync(join(tmpdir(), "solace-sdk-checker-"));
  temporary.push(source);
  writeFileSync(join(source, "check-headless.ts"), 'console.log("SDK headless boundary: private dependency-free bootstrap entry");');
  symlinkSync(source, join(f.cwd, "packages/sdk/scripts"));
  const result = f.check();
  expect(result.code).toBe(1);
  expect(result.output).toContain("SDK headless boundary checker path");
});
