import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyHeadless } from "../scripts/check-headless.ts";
import { SDK_SESSION_CONTRACT, type SdkSessionContract } from "../src/index.ts";
import * as publicIdentity from "../src/index.ts";

const sdkRoot = fileURLToPath(new URL("../", import.meta.url));
const temporary: string[] = [];
const exactSource = readFileSync(join(sdkRoot, "src/index.ts"), "utf8");
const exactCapabilitySource = readFileSync(join(sdkRoot, "src/binding-capabilities.ts"), "utf8");
const exactSessionSource = readFileSync(join(sdkRoot, "src/session.ts"), "utf8");
const exactChangesSource = readFileSync(join(sdkRoot, "src/changes.ts"), "utf8");
const exactSelectionSource = readFileSync(join(sdkRoot, "src/selection.ts"), "utf8");
const exactEffectsSource = readFileSync(join(sdkRoot, "src/effects.ts"), "utf8");
const exactDocumentIOSource = readFileSync(join(sdkRoot, "src/document-io.ts"), "utf8");
const exactHistorySource = readFileSync(join(sdkRoot, "src/history.ts"), "utf8");
const exactExtensionSource = readFileSync(join(sdkRoot, "src/extensions.ts"), "utf8");
const exactResolverSource = readFileSync(join(sdkRoot, "src/extension-resolution.ts"), "utf8");
const exactOptionsSource = readFileSync(join(sdkRoot, "src/extension-options.ts"), "utf8");
const exactCommandsSource = readFileSync(join(sdkRoot, "src/commands.ts"), "utf8");

function fixture(): string {
  const root = mkdtempSync(join(tmpdir(), "solace-sdk-headless-"));
  temporary.push(root);
  mkdirSync(join(root, "src"));
  for (const name of ["package.json", "tsconfig.json"]) {
    writeFileSync(join(root, name), readFileSync(join(sdkRoot, name)));
  }
  writeFileSync(join(root, "src/index.ts"), exactSource);
  writeFileSync(join(root, "src/binding-capabilities.ts"), exactCapabilitySource);
  writeFileSync(join(root, "src/session.ts"), exactSessionSource);
  writeFileSync(join(root, "src/commands.ts"), exactCommandsSource);
  writeFileSync(join(root, "src/changes.ts"), exactChangesSource);
  writeFileSync(join(root, "src/extensions.ts"), exactExtensionSource);
  writeFileSync(join(root, "src/extension-resolution.ts"), exactResolverSource);
  writeFileSync(join(root, "src/extension-options.ts"), exactOptionsSource);
  writeFileSync(join(root, "src/selection.ts"), exactSelectionSource);
  writeFileSync(join(root, "src/effects.ts"), exactEffectsSource);
  writeFileSync(join(root, "src/document-io.ts"), exactDocumentIOSource);
  writeFileSync(join(root, "src/history.ts"), exactHistorySource);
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

test.each([
  ['import { createElement } from "react";\n', "headless:source-import"],
  ['import type { ReactNode } from "react";\n', "headless:source-shape"],
  ['export type { ReactNode } from "react";\n', "headless:source-shape"],
  ['void import("react");\n', "headless:source-import"],
  ['const dep = require("node:fs");\n', "headless:source-shape"],
  ['/// <reference types="react" />\n', "headless:source-shape"],
  ['const dom = globalThis.document;\n', "headless:source-shape"],
])("refuses forbidden lifecycle-module syntax: %s", (prefix, diagnostic) => {
  const root = fixture();
  writeFileSync(join(root, "src/session.ts"), prefix + exactSessionSource);
  expect(() => verifyHeadless(root)).toThrow(diagnostic);
});

test("refuses another local edge or private lifecycle seam in the package entry", () => {
  const root = fixture();
  writeFileSync(join(root, "src/index.ts"), exactSource.replace("./session.js", "../editor/index.js"));
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
  writeFileSync(join(root, "src/index.ts"), exactSource.replace("  openSession,", "  openSession,\n  runSessionOperation,"));
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
});

test("checked command module admits only its explicit local lifecycle import", () => {
  const root = fixture();
  expect(verifyHeadless(root)).toBeUndefined();
  writeFileSync(join(root, "src/commands.ts"), 'import type { ReactNode } from "react";\n' + exactCommandsSource);
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
  writeFileSync(join(root, "src/commands.ts"), exactCommandsSource.replace("./session.js", "../editor/index.js"));
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
  writeFileSync(join(root, "src/commands.ts"), exactCommandsSource + '\nvoid import("react");');
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
});

 test("change stream admits only explicit owned imports and public entry", () => {
  const root = fixture();
  expect(verifyHeadless(root)).toBeUndefined();
  writeFileSync(join(root, "src/changes.ts"), 'import type { ReactNode } from "react";\n' + exactChangesSource);
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
  writeFileSync(join(root, "src/changes.ts"), exactChangesSource + '\nvoid import("react");');
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
});


test("extension module admits only its exact local imports and one portable codec identity literal", () => {
  const root = fixture(), path = join(root, "src/extensions.ts");
  expect(verifyHeadless(root)).toBeUndefined();
  for (const [extra, diagnostic] of [
    ['import type { ReactNode } from "react";', "headless:source-shape"],
    ['void import("react");', "headless:source-import"],
    ['const bad = globalThis.document;', "headless:source-shape"],
    ['const bad = document;', "headless:source-shape"],
    ['const repeated = "solace.document";', "headless:source-shape"],
    ['const bad = fetch;', "headless:source-shape"],
  ]) {
    writeFileSync(path, exactExtensionSource + "\n" + extra);
    expect(() => verifyHeadless(root)).toThrow(diagnostic!);
  }
  writeFileSync(path, exactExtensionSource.replace("./commands.js", "../editor/index.js"));
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
  writeFileSync(path, exactExtensionSource.replace('"solace.document"', '"wrong.format"'));
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
});

test("selection module admits only its explicit erased local type imports", () => {
  const root = fixture(), path = join(root, "src/selection.ts");
  expect(verifyHeadless(root)).toBeUndefined();
  for (const [extra, diagnostic] of [
    ['import type { ReactNode } from "react";', "headless:source-shape"],
    ['void import("react");', "headless:source-import"],
    ['const bad = globalThis.document;', "headless:source-shape"],
  ]) {
    writeFileSync(path, exactSelectionSource + "\n" + extra);
    expect(() => verifyHeadless(root)).toThrow(diagnostic!);
  }
  writeFileSync(path, exactSelectionSource.replace("./commands.js", "../editor/index.js"));
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
});

test("refuses a build manifest that omits the required built-output closure check", () => {
  const root = fixture();
  const manifest = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  manifest.scripts.build = "bun run check && bun build src/index.ts --dts --format=esm --target=browser --packages=external --outdir=dist";
  writeFileSync(join(root, "package.json"), JSON.stringify(manifest));
  expect(() => verifyHeadless(root)).toThrow("headless:manifest");
});


test("root publicly admits only the named opt-in effects entry, not private scheduler state", () => {
  expect(Object.keys(publicIdentity)).toContain("attachHostEffects");
  expect(Object.keys(publicIdentity)).not.toContain("offer");
});

test("host effects admits only its exact type-only local imports and public factory", () => {
  const root = fixture();
  expect(verifyHeadless(root)).toBeUndefined();
  const effectPath = join(root, "src/effects.ts");
  writeFileSync(effectPath, 'import type { ReactNode } from "react";\n' + exactEffectsSource);
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
  writeFileSync(effectPath, exactEffectsSource + '\nvoid import("react");');
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
  writeFileSync(effectPath, exactEffectsSource + '\nconst raw = globalThis.document;');
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
  writeFileSync(effectPath, exactEffectsSource + '\nexport const internal = true;');
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
});


test("public admits only named portable exchange values and no factory membership predicate", () => {
  for (const key of ["SDK_DOCUMENT_IO_VERSION", "PortableImportRefusal", "DocumentIOError", "createDocumentIO"])
    expect(Object.keys(publicIdentity)).toContain(key);
  expect(Object.keys(publicIdentity)).not.toContain("sessionHasFactory");
  expect(Object.keys(publicIdentity)).not.toContain("changeStreamHasFactory");
});

test("portable exchange admits exact local edges and two known identity clauses only", () => {
  const root = fixture(), path = join(root, "src/document-io.ts");
  expect(verifyHeadless(root)).toBeUndefined();
  for (const [extra, diagnostic] of [
    ['import type { ReactNode } from "react";', "headless:source-shape"],
    ['void import("react");', "headless:source-import"],
    ['const raw = globalThis.document;', "headless:source-shape"],
    ['const duplicate = "sdk-document-io-v1";', "headless:source-shape"],
    ['const duplicate = "solace.document";', "headless:source-shape"],
    ['export const internal = true;', "headless:source-shape"],
  ]) {
    writeFileSync(path, exactDocumentIOSource + "\n" + extra);
    expect(() => verifyHeadless(root)).toThrow(diagnostic!);
  }
  writeFileSync(path, exactDocumentIOSource.replace('"sdk-document-io-v1"', '"sdk-document-io-v2"'));
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
  writeFileSync(path, exactDocumentIOSource.replace('"solace.document"', '"wrong.format"'));
  expect(() => verifyHeadless(root)).toThrow("headless:source-shape");
  writeFileSync(path, exactDocumentIOSource.replace("./changes.js", "../editor/index.js"));
  expect(() => verifyHeadless(root)).toThrow("headless:source-import");
});

test("local history admits only its exact owned imports, version and named public entry", () => {
  const root=fixture(),path=join(root,"src/history.ts");
  expect(verifyHeadless(root)).toBeUndefined();
  for(const key of ["SDK_LOCAL_HISTORY_VERSION","readLocalHistory","replayLocalHistory","endLocalTypingRun"])
    expect(Object.keys(publicIdentity)).toContain(key);
  for(const key of ["runCheckedHistoryOperation","readHistorySelection","readHistoryDiagnostic"])
    expect(Object.keys(publicIdentity)).not.toContain(key);
  for(const [extra,diagnostic] of [
    ['import type { ReactNode } from "react";',"headless:source-shape"],
    ['void import("react");',"headless:source-import"],
    ['const raw = globalThis.document;',"headless:source-shape"],
    ['export const privateState = true;',"headless:source-shape"],
    ['const duplicate = "sdk-local-history-v1";',"headless:source-shape"],
  ]){
    writeFileSync(path,exactHistorySource+"\n"+extra);
    expect(()=>verifyHeadless(root)).toThrow(diagnostic!);
  }
  writeFileSync(path,exactHistorySource);
  const versionPath=join(root,"src/binding-capabilities.ts");
  writeFileSync(versionPath,exactCapabilitySource.replace('"sdk-local-history-v1"','"sdk-local-history-v2"'));
  expect(()=>verifyHeadless(root)).toThrow("headless:source-shape");
  writeFileSync(versionPath,exactCapabilitySource);
  writeFileSync(path,exactHistorySource.replace("./commands.js","../editor/index.js"));
  expect(()=>verifyHeadless(root)).toThrow("headless:source-import");
});

test("extension resolution admits only its exact root value and owned dependency edge", () => {
  expect(Object.keys(publicIdentity)).toContain("resolveExtensionPlan");
  for (const key of ["capture", "resolveCycles", "InvalidGraph"])
    expect(Object.keys(publicIdentity)).not.toContain(key);
  const root=fixture(),path=join(root,"src/extension-resolution.ts");
  expect(verifyHeadless(root)).toBeUndefined();
  for (const [extra,diagnostic] of [
    ['import { createElement } from "react";',"headless:source-import"],
    ['import type { ReactNode } from "react";',"headless:source-shape"],
    ['void import("react");',"headless:source-import"],
    ['const ambient = globalThis.document;',"headless:source-shape"],
    ['export const privateState = true;',"headless:source-shape"],
  ]){
    writeFileSync(path,exactResolverSource+"\n"+extra);
    expect(()=>verifyHeadless(root)).toThrow(diagnostic!);
  }
  writeFileSync(path,exactResolverSource.replace("./extensions.js","../editor/index.js"));
  expect(()=>verifyHeadless(root)).toThrow("headless:source-import");
  writeFileSync(path,exactResolverSource.replace("./session.js","../editor/index.js"));
  expect(()=>verifyHeadless(root)).toThrow("headless:source-shape");
  rmSync(path);
  symlinkSync(join(sdkRoot,"src/extension-resolution.ts"),path);
  expect(()=>verifyHeadless(root)).toThrow("headless:sources");
});

test("extension options admits only its exact public values and owned dependency edges", () => {
  for (const key of ["SDK_EXTENSION_OPTIONS_VERSION", "ExtensionOptionsError", "resolveExtensionOptions", "openConfiguredSession"])
    expect(Object.keys(publicIdentity)).toContain(key);
  for (const key of ["owners", "captureDefinitions", "catchRefusal", "applyOverrides"])
    expect(Object.keys(publicIdentity)).not.toContain(key);
  const root=fixture(),path=join(root,"src/extension-options.ts");
  expect(verifyHeadless(root)).toBeUndefined();
  for (const [extra,diagnostic] of [
    ['import { createElement } from "react";',"headless:source-import"],
    ['import type { ReactNode } from "react";',"headless:source-shape"],
    ['void import("react");',"headless:source-import"],
    ['const ambient = globalThis.document;',"headless:source-shape"],
    ['export const privateState = true;',"headless:source-shape"],
  ]){
    writeFileSync(path,exactOptionsSource+"\n"+extra);
    expect(()=>verifyHeadless(root)).toThrow(diagnostic!);
  }
  for (const edge of ["./extension-resolution.js","./extensions.js"]){
    writeFileSync(path,exactOptionsSource.replace(edge,"../editor/index.js"));
    expect(()=>verifyHeadless(root)).toThrow("headless:source-import");
  }
  for (const edge of ["./session.js","./commands.js"]){
    writeFileSync(path,exactOptionsSource.replace(edge,"../editor/index.js"));
    expect(()=>verifyHeadless(root)).toThrow("headless:source-shape");
  }
  rmSync(path);
  symlinkSync(join(sdkRoot,"src/extension-options.ts"),path);
  expect(()=>verifyHeadless(root)).toThrow("headless:sources");
});

test("negotiated capability owner has exact local edges and finite semantic literals", () => {
  const root=fixture(),path=join(root,"src/binding-capabilities.ts");
  expect(verifyHeadless(root)).toBeUndefined();
  for (const key of ["BindingCapabilityError","negotiateBindingCapabilities","matchNegotiatedFactory","openNegotiatedSession","readBindingCapabilities"])
    expect(Object.keys(publicIdentity)).toContain(key);
  for (const key of ["matchedFactoryOpen","genuinePlan","currentNegotiatedScope","owners","Runtime"])
    expect(Object.keys(publicIdentity)).not.toContain(key);
  for (const [extra,diagnostic] of [
    ['import { createElement } from "react";',"headless:source-import"],
    ['import type { ReactNode } from "react";',"headless:source-shape"],
    ['void import("react");',"headless:source-import"],
    ['const ambient = globalThis.document;',"headless:source-shape"],
    ['const ambient = document;',"headless:source-shape"],
    ['const ambient = fetch;',"headless:source-shape"],
    ['export const privateState = true;',"headless:source-shape"],
    ['const repeated = "document-text-bytes";',"headless:source-shape"],
    ['const repeated = "document-property-bytes";',"headless:source-shape"],
    ['const repeated = "solace.document";',"headless:source-shape"],
    ['const repeated = "sdk-session-v1";',"headless:source-shape"],
    ['const repeated = "sdk-local-history-v1";',"headless:source-shape"],
  ]){
    writeFileSync(path,exactCapabilitySource+"\n"+extra);
    expect(()=>verifyHeadless(root)).toThrow(diagnostic!);
  }
  for (const [original,replacement] of [
    ['"document-text-bytes":67108864','"document-text-bytes":1'],
    ['"document-property-bytes":16777216','"document-property-bytes":1'],
    ['"solace.document"','"wrong.format"'],
    ['"sdk-session-v1"','"sdk-session-v2"'],
  ]){
    expect(exactCapabilitySource).toContain(original!);
    writeFileSync(path,exactCapabilitySource.replace(original!,replacement!));
    expect(()=>verifyHeadless(root)).toThrow("headless:source-shape");
  }
  writeFileSync(path,exactCapabilitySource);
  for (const [module,source] of [["session",exactSessionSource],["history",exactHistorySource]] as const) {
    const ownerPath=join(root,"src/"+module+".ts");
    writeFileSync(ownerPath,source.replace("./binding-capabilities.js","../editor/index.js"));
    expect(()=>verifyHeadless(root)).toThrow("headless:source-import");
    writeFileSync(ownerPath,source+'\nconst repeated = "sdk-local-history-v1";');
    expect(()=>verifyHeadless(root)).toThrow("headless:source-shape");
    writeFileSync(ownerPath,source+'\nconst repeated = "sdk-session-v1";');
    expect(()=>verifyHeadless(root)).toThrow("headless:source-shape");
    writeFileSync(ownerPath,source);
  }
  rmSync(path);
  symlinkSync(join(sdkRoot,"src/binding-capabilities.ts"),path);
  expect(()=>verifyHeadless(root)).toThrow("headless:sources");
});
