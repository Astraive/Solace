// Unexpanded and older profiles must refuse the explicit exchange family.
import { expect, test } from "bun:test";
import * as template from "../../../crates/solace-wasm/browser/bootstrap.mjs";

test("unexpanded bootstrap does not expose exchange initialization", async () => {
  const api=template as unknown as {
    initializeExchange:(options:{artifactBaseUrl:string;approvedRecord:unknown;requestedFamilies:string[]})=>Promise<object>
  };
  expect(await api.initializeExchange({
    artifactBaseUrl:"http://127.0.0.1:1/dist/", approvedRecord:null,
    requestedFamilies:["begin-snapshot-v1","preview-import-v1"]
  })).toEqual({kind:"refused",diagnostic:{code:"unsupported-bootstrap-family"}});
});
