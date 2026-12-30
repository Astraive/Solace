import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyHeadless } from "../scripts/check-headless.ts";
import { SDK_SESSION_CONTRACT, type SdkSessionContract } from "../src/index.ts";

const sdkRoot = fileURLToPath(new URL("../", import.meta.url));
const temporary: string[] = [];
const exactSource = 'export const SDK_SESSION_CONTRACT = "sdk-session-v1" as const;\nexport type SdkSessionContract = typeof SDK_SESSION_CONTRACT;\n';

function fixture(): string {
  const root = mkdtempSync(join(tmpdir(), "solace-sdk-headless-"));
  temporary.push(root);
  mkdirSync(join(root, "src"));
  for (const name of ["package.json", "tsconfig.json"]) {
    writeFileSync(join(root, name), readFileSync(join(sdkRoot, name)));
  }
  writeFileSync(join(root, "src/index.ts"), exactSource);
  return root;
}

afterEach(() => {
  for (const path of temporary.splice(0)) rmSync(path, { recursive: true });
});

test("advertises only the admitted semantic identity", () => {
  const identity: SdkSessionContract = SDK_SESSION_CONTRACT;
  expect(identity).toBe("sdk-session-v1");
  expect(verifyHeadless(sdkRoot)).toBeUndefined();
});

test("admits a dependency-free entry and refuses presentation imports", () => {
  const root = fixture();
  expect(verifyHeadless(root)).toBeUndefined();
  writeFileSync(join(root, "src/index.ts"), 'import { createElement } from "react";\n' + exactSource);
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
});

test.each([
  ['import type { ReactNode } from "react";\n', "headless:source-shape"],
  ['export * from "../../editor/src/index.ts";\n', "headless:source-import"],
  ['void import("react");\n', "headless:source-import"],
  ['/// <reference types="react" />\n', "headless:source-shape"],
  ['const create = require("node:fs");\n', "headless:source-shape"],
  ['const dom = globalThis.document;\n', "headless:source-shape"],
])("refuses another entry surface: %s", (prefix, diagnostic) => {
  const root = fixture();
  writeFileSync(join(root, "src/index.ts"), prefix + exactSource);
  expect(() => verifyHeadless(root)).toThrow(diagnostic);
});

test.each(["dependencies", "devDependencies", "peerDependencies", "optionalDependencies", "bundledDependencies"])("refuses manifest dependency group %s", (group) => {
  const root = fixture();
  const manifest = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  manifest[group] = group === "bundledDependencies" ? ["react"] : { react: "1.0.0" };
  writeFileSync(join(root, "package.json"), JSON.stringify(manifest));
  expect(() => verifyHeadless(root)).toThrow("headless:manifest");
});

test("refuses source aliases and extra/symlink source files", () => {
  const root = fixture();
  const compiler = JSON.parse(readFileSync(join(root, "tsconfig.json"), "utf8"));
  compiler.compilerOptions.paths = { react: ["../editor"] };
  writeFileSync(join(root, "tsconfig.json"), JSON.stringify(compiler));
  expect(() => verifyHeadless(root)).toThrow("headless:compiler");
  writeFileSync(join(root, "tsconfig.json"), readFileSync(join(sdkRoot, "tsconfig.json")));
  writeFileSync(join(root, "src/renderer.ts"), "export const chrome = true;");
  expect(() => verifyHeadless(root)).toThrow("headless:sources");
  rmSync(join(root, "src/renderer.ts"));
  rmSync(join(root, "src/index.ts"));
  symlinkSync(join(sdkRoot, "src/index.ts"), join(root, "src/index.ts"));
  expect(() => verifyHeadless(root)).toThrow("headless:sources");
});

test("refuses ambiguous manifest fields", () => {
  const root = fixture();
  const original = readFileSync(join(root, "package.json"), "utf8");
  writeFileSync(join(root, "package.json"), original.replace('  "private": true,', '  "private": false,\n  "private": true,'));
  expect(() => verifyHeadless(root)).toThrow("headless:manifest");
});
