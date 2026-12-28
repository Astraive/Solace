import { readFileSync } from "node:fs";
import { FixtureAdmissionError, type AdmissionCode, type FixtureRegistryManifest } from "../src/fixture-registry.ts";

export const manifestURL = new URL("../../../tests/editor/fixtures.json", import.meta.url);
export function readManifest(): FixtureRegistryManifest {
  return JSON.parse(readFileSync(manifestURL, "utf8")) as FixtureRegistryManifest;
}
export const scenario = "registry-admission-calibration";
export const request = (revision = 2, target = "bun") => ({ id: scenario, revision, target });
export function fails(code: AdmissionCode): (error: unknown) => boolean {
  return (error) => error instanceof FixtureAdmissionError && error.code === code;
}
