// Genuine ordinary diagnostics in the emitted ABI4 product. The private
// pure normalizer test is distinct; no injected internal browser failure.
import { expect, test } from "bun:test";
const keys=["SOLACE_BROWSER_ARTIFACT_ROOT","SOLACE_BROWSER_APPROVED_RECORD","SOLACE_BROWSER_EXECUTABLE","SOLACE_BROWSER_RECEIPT_DIR"] as const;
const values=()=>Object.fromEntries(keys.map(key=>{const value=process.env[key];if(!value)throw Error("actual browser prerequisite missing: "+key);return [key,value];})) as Record<(typeof keys)[number],string>;
const runner=new URL("./run-bridge-errors-browser.py",import.meta.url).pathname;
function execute(env:ReturnType<typeof values>, executable:string, receiptDir:string){
  return Bun.spawnSync(["python3",runner,"--artifact-root",env.SOLACE_BROWSER_ARTIFACT_ROOT,"--approved-record",env.SOLACE_BROWSER_APPROVED_RECORD,"--browser-executable",executable,"--receipt-dir",receiptDir]);
}
test("actual typed model, stale, ABI, malformed, disposed and portable outcomes",async()=>{
  const env=values();const result=execute(env,env.SOLACE_BROWSER_EXECUTABLE,env.SOLACE_BROWSER_RECEIPT_DIR);
  expect(result.exitCode).toBe(0);
  const receipt=await Bun.file(env.SOLACE_BROWSER_RECEIPT_DIR+"/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.scope).toBe("wasm006-compact-patches-v1");
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.observations.map((x:{case:string})=>x.case)).toEqual(["model-stale-wire-disposed","known-portable-refusal","profile-abi-mismatch"]);
  expect(receipt.observations.every((x:{allRequestsLocal:boolean;pageErrorCount:number;consoleCount:number})=>x.allRequestsLocal&&x.pageErrorCount===0&&x.consoleCount===0)).toBe(true);
},{timeout:240000});
test("actual setup with absent runtime stays Not run",async()=>{
  const env=values(),receiptDir=env.SOLACE_BROWSER_RECEIPT_DIR+"-missing-runtime";
  const absent=receiptDir+"/absent-browser-executable";
  expect(await Bun.file(absent).exists()).toBe(false);
  const result=execute(env,absent,receiptDir);
  expect(result.exitCode).toBe(4);
  const receipt=await Bun.file(receiptDir+"/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Not run");
  expect(receipt.productStatus).toBe("Not run");
  expect(receipt.failureCode).toBe("browser-unavailable");
  expect(receipt.observations).toEqual([]);
},{timeout:60000});
test("optimized evidence checker cannot skip browser verification",async()=>{
  const env=values(),receiptDir=env.SOLACE_BROWSER_RECEIPT_DIR+"-optimized";
  const result=Bun.spawnSync(["python3","-O",runner,"--artifact-root",env.SOLACE_BROWSER_ARTIFACT_ROOT,"--approved-record",env.SOLACE_BROWSER_APPROVED_RECORD,"--browser-executable",env.SOLACE_BROWSER_EXECUTABLE,"--receipt-dir",receiptDir]);
  expect(result.exitCode).toBe(4);
  const receipt=await Bun.file(receiptDir+"/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Not run");
  expect(receipt.failureCode).toBe("optimized-python-refused");
  expect(receipt.observations).toEqual([]);
},{timeout:60000});
test("actual sandbox local pure calibration is distinct from product runtime",async()=>{
  const env=values(),receiptDir=env.SOLACE_BROWSER_RECEIPT_DIR+"-pure";
  const pureRunner=new URL("./run-bridge-errors-pure-browser.py",import.meta.url).pathname;
  const result=Bun.spawnSync(["python3",pureRunner,"--browser-executable",env.SOLACE_BROWSER_EXECUTABLE,"--receipt-dir",receiptDir]);
  expect(result.exitCode).toBe(0);
  const receipt=await Bun.file(receiptDir+"/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.productStatus).toBe("Not applicable; no emitted product or session");
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.observations.map((x:{name:string})=>x.name)).toEqual(["pure-read-sentinel","pure-dispatch-sentinel","pure-malformed-value","pure-loader-sentinel"]);
  expect(receipt.networkRequestCount).toBe(0);
  expect(receipt.pageErrorCount).toBe(0);
  expect(receipt.consoleCount).toBe(0);
},{timeout:60000});
