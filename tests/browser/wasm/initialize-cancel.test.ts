import { expect, test } from "bun:test";

const keys = ["SOLACE_CANCEL_PRODUCER_ROOT", "SOLACE_CANCEL_ARTIFACT_BUILD",
  "SOLACE_BROWSER_EXECUTABLE", "SOLACE_BROWSER_RECEIPT_DIR"] as const;

test("actual canceled initialization releases partial sessions and cannot publish late", async () => {
  const values = Object.fromEntries(keys.map(key => {
    const value = process.env[key];
    if (!value) throw Error("actual cancellation prerequisite missing: " + key);
    return [key, value];
  })) as Record<(typeof keys)[number], string>;
  const runner = new URL("./run-initialize-cancel-browser.py", import.meta.url).pathname;
  const result = Bun.spawnSync(["python3", runner, "--producer-root", values.SOLACE_CANCEL_PRODUCER_ROOT,
    "--artifact-build", values.SOLACE_CANCEL_ARTIFACT_BUILD, "--browser-executable",
    values.SOLACE_BROWSER_EXECUTABLE, "--receipt-dir", values.SOLACE_BROWSER_RECEIPT_DIR]);
  expect(result.exitCode).toBe(0);
  const receipt = await Bun.file(values.SOLACE_BROWSER_RECEIPT_DIR + "/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.browserExecuted).toBe(true);
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.producer.scope).toBe("wasm007-explicit-exchange-v1");
  expect(receipt.observations.map((x: { case: string }) => x.case)).toEqual(
    ["cancel-before-handle", "cancel-after-handle", "fresh-repeat"]);
  expect(receipt.observations.every((x: { allRequestsLocal: boolean }) => x.allRequestsLocal)).toBe(true);
  expect(receipt.observations[0].actual.canceledOpenCount).toBe(0);
  expect(receipt.observations[0].actual.currentTextAfterLateCompletion).toBe("new");
  expect(receipt.observations[1].actual.canceledOpenCount).toBe(1);
  expect(receipt.observations[1].actual.currentTextAfterLateCompletion).toBe("new");
  expect(receipt.observations[1].actual.canceledNativeLiveAfterClose).toBe(0);
  expect(receipt.observations[2].actual.closedAttempts).toBe(3);
}, { timeout: 210000 });
