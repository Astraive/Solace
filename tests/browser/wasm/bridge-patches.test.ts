// Genuine emitted compact profile in the actual sandboxed browser, no fallback.
import { expect, test } from "bun:test";
const keys=["SOLACE_BROWSER_ARTIFACT_ROOT","SOLACE_BROWSER_APPROVED_RECORD","SOLACE_BROWSER_EXECUTABLE","SOLACE_BROWSER_RECEIPT_DIR"] as const;
test("actual compact patches, independent staged replay, gap and bounded accepted recovery",async()=>{
  const values=Object.fromEntries(keys.map(key=>{const value=process.env[key];if(!value)throw Error("actual browser prerequisite missing: "+key);return [key,value];})) as Record<(typeof keys)[number],string>;
  const runner=new URL("./run-bootstrap-browser.py",import.meta.url).pathname;
  const result=Bun.spawnSync(["python3",runner,"--scope","wasm006-compact-patches-v1","--artifact-root",values.SOLACE_BROWSER_ARTIFACT_ROOT,"--approved-record",values.SOLACE_BROWSER_APPROVED_RECORD,"--browser-executable",values.SOLACE_BROWSER_EXECUTABLE,"--receipt-dir",values.SOLACE_BROWSER_RECEIPT_DIR]);
  expect(result.exitCode).toBe(0);
  const receipt=await Bun.file(values.SOLACE_BROWSER_RECEIPT_DIR+"/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.scope).toBe("wasm006-compact-patches-v1");
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.observations.map((x:{case:string})=>x.case)).toEqual(["locality-gap-ownership","mixed-and-refusal","selection-and-leading-scalar","actual-dense-limit-and-recovery","profile-mismatch"]);
  expect(receipt.observations.every((x:{allRequestsLocal:boolean})=>x.allRequestsLocal)).toBe(true);
},{timeout:240000});
