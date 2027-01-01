import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as sdk from "../src/index.js";
import { verifyHeadless } from "../scripts/check-headless.js";

const packageRoot = fileURLToPath(new URL("../", import.meta.url));
const bank = JSON.parse(readFileSync(new URL("../../../tests/fixtures/sdk/binding-capabilities-entry-v1/independent-expectation-v1.json", import.meta.url), "utf8"));
const expected = bank.entryForecast.anticipatedFull;

test("SDK-030 admits exactly the new named capability values at the existing root", () => {
  expect(Object.keys(sdk).sort()).toEqual(expected.values);
  for (const name of bank.packageExpected.forbiddenRootPrivateNamesAbsent) {
    expect(Object.hasOwn(sdk, name)).toBe(false);
  }
});

test("SDK-030 declares exactly the current named types and private archive role", () => {
  const entry = readFileSync(new URL("../src/index.ts", import.meta.url), "utf8");
  const names = [...entry.matchAll(/^  type (\w+),$/gm)].map(match => match[1]).sort();
  expect(names).toEqual(expected.types);
  const manifest = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
  expect([...manifest.files, "package.json"].sort()).toEqual(expected.roles);
  expect(Object.keys(manifest.exports)).toEqual(["."]);
});

test("SDK-030 retains the existing finite headless admission fence", () => {
  expect(() => verifyHeadless(packageRoot)).not.toThrow();
});
