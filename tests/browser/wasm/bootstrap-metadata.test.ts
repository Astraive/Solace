import { expect, test } from "bun:test";
import { initializeBootstrap } from "../../../crates/solace-wasm/browser/bootstrap.mjs";

test("bootstrap rejects a full bridge host before any artifact or session", async () => {
  const result = await initializeBootstrap({
    artifactBaseUrl: "http://127.0.0.1:1/dist/",
    approvedRecord: null,
    requestedFamilies: ["open", "dispatch", "explicit-snapshot", "close"],
  });
  expect(result).toEqual({kind:"refused", diagnostic:{code:"unsupported-bootstrap-family"}});
  expect(Object.hasOwn(result, "binding")).toBe(false);
});

test("bootstrap rejects malformed independently expected manifest before loading", async () => {
  const result = await initializeBootstrap({
    artifactBaseUrl: "http://127.0.0.1:1/dist/",
    approvedRecord: null,
    requestedFamilies: ["open-known-portable-v1","read-known-state-v1","cleanup-bootstrap-v1"],
  });
  expect(result).toEqual({kind:"refused",diagnostic:{code:"expected-record-shape"}});
  expect(Object.hasOwn(result, "binding")).toBe(false);
});
