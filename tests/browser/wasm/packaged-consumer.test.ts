import { expect, test } from "bun:test";

const keys = ["SOLACE_PACKAGED_PRODUCER_ROOT", "SOLACE_PACKAGED_ARTIFACT_BUILD", "SOLACE_PACKAGED_BUN",
  "SOLACE_BROWSER_EXECUTABLE", "SOLACE_BROWSER_RECEIPT_DIR"] as const;

test("actual isolated installed package edits and refuses missing/mismatched WASM", async () => {
  const values = Object.fromEntries(keys.map(key => {
    const value = process.env[key];
    if (!value) throw Error("actual packaged consumer prerequisite missing: " + key);
    return [key, value];
  })) as Record<(typeof keys)[number], string>;
  const runner = new URL("./run-packaged-consumer-browser.py", import.meta.url).pathname;
  const result = Bun.spawnSync(["python3", runner, "--producer-root", values.SOLACE_PACKAGED_PRODUCER_ROOT,
    "--artifact-build", values.SOLACE_PACKAGED_ARTIFACT_BUILD, "--bun-bin", values.SOLACE_PACKAGED_BUN,
    "--browser-executable", values.SOLACE_BROWSER_EXECUTABLE, "--receipt-dir", values.SOLACE_BROWSER_RECEIPT_DIR]);
  expect(result.exitCode).toBe(0);
  const receipt = await Bun.file(values.SOLACE_BROWSER_RECEIPT_DIR + "/browser-run-receipt.json").json();
  expect(receipt.actualStatus).toBe("Pass");
  expect(receipt.producer.scope).toBe("wasm007-explicit-exchange-v1");
  expect(receipt.package.name).toBe("solace-wasm-local-fixture");
  expect(receipt.installs.frozenLockUnchanged).toBe(true);
  expect(receipt.resolver.rootResolved).toBe(true);
  expect(receipt.resolver.unexportedRefused).toBe(true);
  expect(receipt.declarationCheck.actualStatus).toBe("Pass");
  expect(receipt.sandboxActualArgsVerified).toBe(true);
  expect(receipt.observations.map((x: { case: string }) => x.case)).toEqual(
    ["installed-open-edit-exchange", "installed-missing-wasm", "installed-mismatched-wasm"]);
  expect(receipt.observations.every((x: { allRequestsLocal: boolean }) => x.allRequestsLocal)).toBe(true);
  expect(receipt.observations[1].actual.outcome).toEqual({ kind: "refused", diagnostic: { code: "artifact-missing" } });
  expect(receipt.observations[2].actual.outcome).toEqual({ kind: "refused", diagnostic: { code: "artifact-mismatch" } });
}, { timeout: 420000 });
