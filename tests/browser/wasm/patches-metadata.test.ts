// The unexpanded intentional template stays bootstrap-only.
import { expect, test } from "bun:test";
import * as template from "../../../crates/solace-wasm/browser/bootstrap.mjs";
const api=template as unknown as {
  initializePatches:(options:{artifactBaseUrl:string;approvedRecord:unknown;requestedFamilies:string[]})=>Promise<object>;
  decodeCompactPatch:(bytes:Uint8Array)=>object;
};
test("compact profile never initializes or parses through unexpanded bootstrap",async()=>{
  const result=await api.initializePatches({
    artifactBaseUrl:"http://127.0.0.1:1/dist/",
    approvedRecord:null,
    requestedFamilies:["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-compact-v1","read-compact-result-v1","check-patch-continuity-v1","carry-held-context-v1","close-handle-v1","teardown-handles-v1"],
  });
  expect(result).toEqual({kind:"refused",diagnostic:{code:"unsupported-bootstrap-family"}});
  expect(api.decodeCompactPatch(new Uint8Array([0]))).toEqual({kind:"refused",diagnostic:{code:"unsupported-bootstrap-family"}});
});
