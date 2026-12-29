// The unexpanded template is explicitly bootstrap-only.
import { expect, test } from "bun:test";
import * as template from "../../../crates/solace-wasm/browser/bootstrap.mjs";
const initializeDispatch=(template as unknown as {initializeDispatch:(options:{artifactBaseUrl:string;approvedRecord:unknown;requestedFamilies:string[]})=>Promise<object>}).initializeDispatch;
test("dispatch scope never falls back to the unexpanded bootstrap", async () => {
  const result = await initializeDispatch({
    artifactBaseUrl: "http://127.0.0.1:1/dist/",
    approvedRecord: null,
    requestedFamilies: ["open-projected-known-portable-v1", "read-known-handle-state-v1", "read-dispatch-context-v1", "dispatch-control-v1", "close-handle-v1", "teardown-handles-v1"],
  });
  expect(result).toEqual({kind:"refused",diagnostic:{code:"unsupported-bootstrap-family"}});
  expect(Object.hasOwn(result,"binding")).toBe(false);
});
