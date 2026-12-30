import { expect, test } from "bun:test";
import { runSealedParityFixture } from "./parity-fixture-loader.mjs";

test("sealed loader never accepts caller document, command, or replay authority", async () => {
  for (const extra of [{document:new Uint8Array([1])},{command:"undo"},{step:1},{handle:{}}]) {
    const result = await runSealedParityFixture({artifactBaseUrl:"http://127.0.0.1/dist/",approvedRecord:{},...extra});
    expect(result).toEqual({kind:"refused",code:"sealed-options"});
  }
});

test("malformed expected record refuses before any resource fetch or initialization", async () => {
  const result = await runSealedParityFixture({artifactBaseUrl:"http://127.0.0.1/dist/",approvedRecord:{}});
  expect(result).toEqual({kind:"refused",code:"sealed-approved-record"});
});

test("getter-shaped expected record cannot run caller callbacks during admission", async () => {
  let called = false;
  const record = {get schema(){called=true;return "wrong";},manifestSha256:"",manifestSizeBytes:0,manifest:{}};
  const result = await runSealedParityFixture({artifactBaseUrl:"http://127.0.0.1/dist/",approvedRecord:record});
  expect(result.kind).toBe("refused");
  expect(called).toBe(false);
});
