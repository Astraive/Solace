// Explicit one-attempt actual target; the formal paired schedule invokes
// the Python runner directly and admits no implied timing from this test.
import {expect,test} from "bun:test";
const keys=["ARTIFACT_ROOT","APPROVED_RECORD","BROWSER_EXECUTABLE","FIXTURE_DIR","FIXTURE_MANIFEST",
  "RECEIPT_DIR","PROFILE","SCENARIO","SIZE","ATTEMPT_ID"] as const;
test("one exact verified boundary-cost attempt or explicit inconclusive refusal",async()=>{
  const values=Object.fromEntries(keys.map(key=>{
    const value=process.env["SOLACE_BOUNDARY_"+key];if(!value)throw Error("actual boundary prerequisite missing: "+key);return [key,value];
  })) as Record<(typeof keys)[number],string>;
  const runner=new URL("./run-boundary-cost-browser.py",import.meta.url).pathname;
  const run=Bun.spawnSync(["python3",runner,...keys.flatMap(key=>["--"+key.toLowerCase().replaceAll("_","-"),values[key]])]);
  const receipt=await Bun.file(values.RECEIPT_DIR+"/attempt-receipt.json").json();
  expect(run.exitCode).toBe(0);
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.browserExecuted).toBe(true);
  expect(receipt.identityUnchanged).toBe(true);
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.allRequestsLocal).toBe(true);
  expect(receipt.selectedCalls.length).toBeGreaterThan(0);
},{timeout:420000});
