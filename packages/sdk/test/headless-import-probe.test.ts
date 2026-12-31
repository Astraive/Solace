import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const roots: string[] = [];
const probe = fileURLToPath(new URL("./headless-entry/probe-import.mjs",import.meta.url));
function fixture(body:string,exposedPrivate=false):string {
  const root=mkdtempSync(join(tmpdir(),"solace-sdk010-import-"));
  roots.push(root);
  const pkg=join(root,"node_modules","solace-sdk");
  mkdirSync(join(pkg,"dist"),{recursive:true});
  writeFileSync(join(pkg,"package.json"),JSON.stringify({name:"solace-sdk",type:"module",
    exports:{".":"./dist/index.js",...(exposedPrivate?{"./dist/index.js":"./dist/index.js"}:{})}}));
  writeFileSync(join(pkg,"dist/index.js"),body);
  writeFileSync(join(pkg,"dist/index.d.ts"),"export declare const identity: string;\n");
  writeFileSync(join(root,"expected-values.json"),JSON.stringify(["identity"]));
  writeFileSync(join(root,"probe-import.mjs"),readFileSync(probe));
  return root;
}
function run(root:string,mode="installed") {
  const processResult=spawnSync(process.execPath,[join(root,"probe-import.mjs"),mode],{cwd:root,encoding:"utf8",timeout:10000});
  return {exit:processResult.status,stderr:processResult.stderr,receipt:JSON.parse(processResult.stdout)};
}
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true});});

test("no-side-effect synthetic package is imported with every guard installed and restored",()=>{
  const r=run(fixture('export const identity="synthetic";\n'));
  expect(r.exit).toBe(0);expect(r.stderr).toBe("");
  expect(r.receipt.actualStatus).toBe("Pass");expect(r.receipt.mode).toBe("installed");
  expect(r.receipt.domFreeBefore).toBe(true);expect(r.receipt.guardRestored).toBe(true);
  expect(r.receipt.valueExports).toEqual(["identity"]);
  expect(r.receipt.guardAttempts).toBe(0);expect(r.receipt.privateSubpaths.every((row:{refused:boolean})=>row.refused)).toBe(true);
  expect(r.receipt.factoryInvocations).toBe(0);
});

test("deliberately swallowed global fetch access is still observed and refuses",()=>{
  const r=run(fixture('try { void globalThis.fetch; } catch {}\nexport const identity="synthetic";\n'));
  expect(r.exit).toBe(1);expect(r.receipt.failureCode).toBe("import-side-effect");
  expect(r.receipt.guardAttempts).toBe(1);
  expect(r.receipt.watchpoints.find((p:{id:string})=>p.id==="fetch").attempts).toBe(1);
  expect(r.receipt.guardRestored).toBe(true);
});

test("calibration exercises every named trap without a real load, network or SDK import",()=>{
  const r=run(fixture('throw Error("calibration must not import");'),"calibration");
  expect(r.exit).toBe(0);expect(r.receipt.mode).toBe("calibration");
  expect(r.receipt.importExecuted).toBe(false);expect(r.receipt.guardRestored).toBe(true);
  expect(r.receipt.watchpoints.every((p:{attempts:number})=>p.attempts===1)).toBe(true);
});

test("actually exposed private subpath is a negative rather than a false import pass",()=>{
  const r=run(fixture('export const identity="synthetic";\n',true));
  expect(r.exit).toBe(1);expect(r.receipt.failureCode).toBe("private-subpath-admitted");
  expect(r.receipt.privateSubpaths.find((p:{specifier:string})=>p.specifier==="solace-sdk/dist/index.js").refused).toBe(false);
});
