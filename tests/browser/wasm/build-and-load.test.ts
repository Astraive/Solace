// Private candidate actual integration test, not run before real accepted
// product artifact/decoder fixture. No mock, skip, or synthetic product pass.
import {expect,test} from "bun:test";
const required = [
  "SOLACE_BROWSER_ARTIFACT_ROOT","SOLACE_BROWSER_APPROVED_RECORD",
  "SOLACE_BROWSER_EXECUTABLE",
  "SOLACE_BROWSER_RECEIPT_DIR",
] as const;
test("real pinned bootstrap opens and reads known document, refuses wrong artifacts and cleans up", async()=>{
  const values=Object.fromEntries(required.map(key=>{
    const v=process.env[key];if(!v)throw new Error("product browser prerequisite not provided: "+key);
    return [key,v];
  })) as Record<(typeof required)[number], string>;
  const runner=new URL("./run-bootstrap-browser.py",import.meta.url).pathname;
  const result=Bun.spawnSync(["python3",runner,
    "--artifact-root",values.SOLACE_BROWSER_ARTIFACT_ROOT,
    "--approved-record",values.SOLACE_BROWSER_APPROVED_RECORD,
    "--browser-executable",values.SOLACE_BROWSER_EXECUTABLE,
    "--receipt-dir",values.SOLACE_BROWSER_RECEIPT_DIR]);
  expect(result.exitCode).toBe(0);
  const receipt=await Bun.file(values.SOLACE_BROWSER_RECEIPT_DIR+"/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.observations.map((x:{case:string})=>x.case)).toEqual([
    "positive","missing-module","wrong-module","wrong-glue","wrong-wrapper","invalid-manifest","full-host-required","mutable-expected-record","shared-spoof","intrinsic-getter-read","open-negative-recovery",
  ]);
  expect(receipt.observations.every((x:{allRequestsLocal:boolean})=>x.allRequestsLocal)).toBe(true);
}, {timeout:180000});
