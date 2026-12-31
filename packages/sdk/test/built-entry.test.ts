import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { verifyBuiltEntry } from "../scripts/check-built-entry.ts";

const roots: string[] = [];
const manifest = {
  name: "solace-sdk", private:true, type:"module",
  types:"./dist/index.d.ts", exports:{".":{types:"./dist/index.d.ts",import:"./dist/index.js",default:"./dist/index.js"}},
  files:["dist/index.js","dist/index.d.ts","dist/session.d.ts","dist/extension.d.ts"],
};
function fixture() {
  const root=mkdtempSync(join(tmpdir(),"solace-sdk-built-entry-"));
  roots.push(root);mkdirSync(join(root,"dist"));
  writeFileSync(join(root,"package.json"),JSON.stringify(manifest));
  writeFileSync(join(root,"dist/index.js"),"export const value = 'headless';\n");
  writeFileSync(join(root,"dist/index.d.ts"),'export {type Session} from "./session.js";\nexport {type Registry} from "./extension.js";\n');
  writeFileSync(join(root,"dist/session.d.ts"),"export type Session = {readonly id: string};\n");
  writeFileSync(join(root,"dist/extension.d.ts"),'import type {Session} from "./session.js";\nexport type Registry = {owner: Session};\n');
  return root;
}
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true});});

test("built entry admits exact root and complete local declaration closure",()=>{
  const root=fixture();
  expect(verifyBuiltEntry(root)).toEqual({
    runtimeEntry:"dist/index.js",typeRoot:"dist/index.d.ts",
    declarations:["dist/extension.d.ts","dist/index.d.ts","dist/session.d.ts"],
    declarationEdges:[
      {from:"dist/extension.d.ts",to:"dist/session.d.ts"},
      {from:"dist/index.d.ts",to:"dist/extension.d.ts"},
      {from:"dist/index.d.ts",to:"dist/session.d.ts"},
    ],
  });
});

test("missing required generated declaration refuses without rebuilding",()=>{
  const root=fixture();const before=readFileSync(join(root,"dist/index.js"));
  rmSync(join(root,"dist/extension.d.ts"));
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:missing-declaration:dist/extension.d.ts");
  expect(readFileSync(join(root,"dist/index.js"))).toEqual(before);
});

test("declaring fewer files cannot hide a missing referenced declaration",()=>{
  const root=fixture();rmSync(join(root,"dist/extension.d.ts"));
  writeFileSync(join(root,"package.json"),JSON.stringify({...manifest,files:manifest.files.filter(x=>x!=="dist/extension.d.ts")}));
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:missing-declaration:dist/extension.d.ts");
});

test("unexpected output or unreachable declared private declaration refuses",()=>{
  const root=fixture(),privatePath=join(root,"dist/private.d.ts");
  writeFileSync(privatePath,"export type Private = string;\n");
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:dist-inventory");
  writeFileSync(join(root,"package.json"),JSON.stringify({...manifest,files:[...manifest.files,"dist/private.d.ts"]}));
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:unreachable-declaration");
});

test("root-only package exports and no dependency declaration are required",()=>{
  const root=fixture();
  writeFileSync(join(root,"package.json"),JSON.stringify({...manifest,exports:{...manifest.exports,"./private":"./dist/index.js"}}));
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:root-exports");
  writeFileSync(join(root,"package.json"),JSON.stringify({...manifest,dependencies:{react:"1.0.0"}}));
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:dependency");
});

test("nonlocal declaration references and symlink output are refused",()=>{
  const root=fixture(),path=join(root,"dist/extension.d.ts");
  const original=readFileSync(path);
  writeFileSync(path,'import type {ReactNode} from "react";\nexport type Registry = ReactNode;\n');
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:external-declaration-reference");
  writeFileSync(path,original);rmSync(path);symlinkSync(join(root,"dist/session.d.ts"),path);
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:nonregular-output:dist/extension.d.ts");
});

test("build only admits pinned Bun declaration auxiliary, never an installed public role",()=>{
  const root=fixture(),aux=join(root,"dist/index.aot.ts");
  expect(()=>verifyBuiltEntry(root,"build")).toThrow("built-entry:missing-output:dist/index.aot.ts");
  writeFileSync(aux,"export const value = 'headless';\n");
  expect(verifyBuiltEntry(root,"build").buildAuxiliary).toBe("dist/index.aot.ts");
  expect(()=>verifyBuiltEntry(root)).toThrow("built-entry:dist-inventory");
  writeFileSync(join(root,"dist/private.aot.ts"),"export {};\n");
  expect(()=>verifyBuiltEntry(root,"build")).toThrow("built-entry:dist-inventory");
  rmSync(join(root,"dist/private.aot.ts"));rmSync(aux);symlinkSync(join(root,"dist/index.js"),aux);
  expect(()=>verifyBuiltEntry(root,"build")).toThrow("built-entry:nonregular-output:dist/index.aot.ts");
});
