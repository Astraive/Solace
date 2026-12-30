import { expect, test } from "bun:test";
const keys=["SOLACE_BROWSER_ARTIFACT_ROOT","SOLACE_BROWSER_APPROVED_RECORD","SOLACE_BROWSER_EXECUTABLE","SOLACE_BROWSER_RECEIPT_DIR"] as const;
test("actual owned exchange buffers survive real matched WASM memory growth and detached input is refused",async()=>{
  const values=Object.fromEntries(keys.map(key=>{const value=process.env[key];if(!value)throw Error("actual browser prerequisite missing: "+key);return [key,value];})) as Record<(typeof keys)[number],string>;
  const runner=new URL("./run-buffer-lifetime-browser.py",import.meta.url).pathname;
  const result=Bun.spawnSync(["python3",runner,
    "--artifact-root",values.SOLACE_BROWSER_ARTIFACT_ROOT,"--approved-record",values.SOLACE_BROWSER_APPROVED_RECORD,
    "--browser-executable",values.SOLACE_BROWSER_EXECUTABLE,"--receipt-dir",values.SOLACE_BROWSER_RECEIPT_DIR]);
  expect(result.exitCode).toBe(0);
  const receipt=await Bun.file(values.SOLACE_BROWSER_RECEIPT_DIR+"/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.scope).toBe("wasm007-explicit-exchange-v1");
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.observation.allRequestsLocal).toBe(true);
  const actual=receipt.observation.actual;
  expect(actual.growth.afterBytes).toBeGreaterThan(actual.growth.beforeBytes);
  expect(actual.growth.oldViewAfterBytes).toBe(0);
  expect(actual.growth.invalidReuseObserved).toBe(true);
  expect(actual.owned.afterTeardown).toEqual(actual.owned.baseline);
  expect(actual.other.diagnostic.class).toBe("malformed-data");
  expect(actual.reopen.revision).toBe("0");
  expect(actual.actualLiveAfterTeardown).toBe(0);
},{timeout:420000});
