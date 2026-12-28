/**
 * Test-only recipe-backed byte source. Generated locators are virtual,
 * never filesystem names or URLs to fetch. The independent fixture registry
 * remains the byte admission boundary before any runner is invoked.
 */
import {
  type FixtureRecipe,
  type WorkloadProfile,
  type BlockCount,
  type CanonicalWorkloadStats,
  makeFixtureRecipe,
  generateDocumentFixture,
  canonicalSemanticBytes,
  canonicalWorkloadStats,
  sha256Hex,
} from "./document-generator.ts";
import {
  FixtureAdmissionError,
  FixtureRegistry,
  requireFixtureLocator,
  normalizeFixturePolicy,
  type FixtureByteSource,
  type FixtureRegistryPolicy,
} from "./fixture-registry.ts";

export const workloadRegistryPolicy: FixtureRegistryPolicy = normalizeFixturePolicy({
  allowedClasses: ["synthetic-document"],
  allowedPurposes: ["deterministic-engine-input"],
  allowedRoots: ["benchmarks/fixtures/generated"],
  allowedTargets: ["bun", "node", "browser"],
  maxInputBytes: 16_777_216,
  maxFixtureBytes: 16_777_216,
  maxRecords: 64,
  maxInputsPerFixture: 1,
});

export type WorkloadBankErrorCode = "bank-invalid" | "recipe-mismatch" | "identity-mismatch" | "stats-invalid";
export class WorkloadBankError extends Error {
  readonly code: WorkloadBankErrorCode;
  constructor(code: WorkloadBankErrorCode) { super(code); this.name = "WorkloadBankError"; this.code = code; }
}
function refuse(code: WorkloadBankErrorCode): never { throw new WorkloadBankError(code); }
function asRecord(value: unknown, code: WorkloadBankErrorCode = "bank-invalid"): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) refuse(code);
  const prototype = Object.getPrototypeOf(value);
  if (prototype !== Object.prototype && prototype !== null) refuse(code);
  if (!Object.values(Object.getOwnPropertyDescriptors(value)).every(d => "value" in d)) refuse(code);
  return value as Record<string, unknown>;
}
function keys(record: Record<string, unknown>, expected: readonly string[], code: WorkloadBankErrorCode = "bank-invalid"): void {
  if (Object.keys(record).length !== expected.length || expected.some(k => !Object.hasOwn(record, k))) refuse(code);
}
function natural(value: unknown, code: WorkloadBankErrorCode): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) refuse(code);
  return value;
}
const isSha256 = (x: unknown): x is string => typeof x === "string" && /^[0-9a-f]{64}$/.test(x);
const isRevision = (x: unknown): x is string => typeof x === "string" && /^[0-9a-f]{40}$/.test(x);

export function virtualWorkloadPath(recipe: FixtureRecipe): string {
  return "benchmarks/fixtures/generated/" + recipe.fixtureId + "-v" + recipe.fixtureRevision + ".json";
}

export interface WorkloadSeedRecord {
  readonly recipe: FixtureRecipe;
  readonly virtualPath: string;
  readonly byteLength: number;
  readonly sha256: string;
  readonly parametersSha256: string;
  readonly canonicalStats: CanonicalWorkloadStats;
  readonly portableConversionDisposition: "planned-known-core-mapping-not-run" | "hold-required-list-schema";
}
export interface GeneratedWorkloadBank {
  readonly registry: FixtureRegistry;
  readonly source: FixtureByteSource;
  readonly records: readonly WorkloadSeedRecord[];
}

function parseRecipe(raw: unknown): FixtureRecipe {
  const value = asRecord(raw, "recipe-mismatch");
  keys(value, ["fixtureId", "fixtureRevision", "generatorRevision", "seed", "profile", "blockCount"], "recipe-mismatch");
  if (typeof value.profile !== "string" || typeof value.blockCount !== "number") refuse("recipe-mismatch");
  let recipe: FixtureRecipe;
  try {
    recipe = makeFixtureRecipe(
      value.profile as WorkloadProfile, value.blockCount as BlockCount,
      natural(value.seed, "recipe-mismatch"), natural(value.fixtureRevision, "recipe-mismatch"),
    );
  } catch {
    refuse("recipe-mismatch");
  }
  if (recipe.fixtureId !== value.fixtureId || recipe.generatorRevision !== value.generatorRevision) refuse("recipe-mismatch");
  return recipe;
}

function parseStats(raw: unknown, recipe: FixtureRecipe): CanonicalWorkloadStats {
  const code = "stats-invalid";
  const stats = asRecord(raw, code);
  keys(stats, ["core", "rootWidth", "maximumChildren", "markRuns", "markedTextBlocks", "textLengthDistribution", "listIntent"], code);
  const core = asRecord(stats.core, code);
  keys(core, ["totalBlocks", "groupBlocks", "headingBlocks", "paragraphBlocks", "depth", "textBytes", "maxBlockTextBytes"], code);
  const parsedCore = Object.freeze({
    totalBlocks: natural(core.totalBlocks, code),
    groupBlocks: natural(core.groupBlocks, code),
    headingBlocks: natural(core.headingBlocks, code),
    paragraphBlocks: natural(core.paragraphBlocks, code),
    depth: natural(core.depth, code),
    textBytes: natural(core.textBytes, code),
    maxBlockTextBytes: natural(core.maxBlockTextBytes, code),
  });
  if (parsedCore.totalBlocks !== recipe.blockCount ||
      parsedCore.groupBlocks + parsedCore.headingBlocks + parsedCore.paragraphBlocks !== parsedCore.totalBlocks) refuse(code);
  const distribution = asRecord(stats.textLengthDistribution, code);
  keys(distribution, ["zero", "oneTo32", "thirtyThreeTo256", "twoFiftySevenTo4096", "over4096"], code);
  const parsedDistribution = Object.freeze({
    zero: natural(distribution.zero, code),
    oneTo32: natural(distribution.oneTo32, code),
    thirtyThreeTo256: natural(distribution.thirtyThreeTo256, code),
    twoFiftySevenTo4096: natural(distribution.twoFiftySevenTo4096, code),
    over4096: natural(distribution.over4096, code),
  });
  if (Object.values(parsedDistribution).reduce((sum, n) => sum + n, 0) !== parsedCore.headingBlocks + parsedCore.paragraphBlocks) refuse(code);
  let listIntent: CanonicalWorkloadStats["listIntent"] = null;
  if (recipe.profile === "mixed-lists") {
    const intent = asRecord(stats.listIntent, code);
    keys(intent, ["lists", "items", "ordered", "bullet", "nested"], code);
    listIntent = Object.freeze({
      lists: natural(intent.lists, code),
      items: natural(intent.items, code),
      ordered: natural(intent.ordered, code),
      bullet: natural(intent.bullet, code),
      nested: natural(intent.nested, code),
    });
    if (!listIntent.lists || !listIntent.items || !listIntent.ordered || !listIntent.bullet || !listIntent.nested ||
        listIntent.ordered + listIntent.bullet !== listIntent.lists) refuse(code);
  } else if (stats.listIntent !== null) refuse(code);
  return Object.freeze({
    core: parsedCore,
    rootWidth: natural(stats.rootWidth, code),
    maximumChildren: natural(stats.maximumChildren, code),
    markRuns: natural(stats.markRuns, code),
    markedTextBlocks: natural(stats.markedTextBlocks, code),
    textLengthDistribution: parsedDistribution, listIntent,
  });
}

function parseSeedRecord(raw: unknown): WorkloadSeedRecord {
  const value = asRecord(raw);
  keys(value, ["recipe", "virtualPath", "byteLength", "sha256", "parametersSha256", "canonicalStats", "portableConversionDisposition"]);
  const recipe = parseRecipe(value.recipe);
  const path = virtualWorkloadPath(recipe);
  if (value.virtualPath !== path) refuse("identity-mismatch");
  const byteLength = natural(value.byteLength, "identity-mismatch");
  if (!byteLength || byteLength > workloadRegistryPolicy.maxInputBytes ||
      !isSha256(value.sha256) || !isSha256(value.parametersSha256)) refuse("identity-mismatch");
  const portableConversionDisposition = recipe.generatorRevision === 1 ? "planned-known-core-mapping-not-run" : "hold-required-list-schema";
  if (value.portableConversionDisposition !== portableConversionDisposition) refuse("bank-invalid");
  return Object.freeze({
    recipe, virtualPath: path, byteLength, sha256: value.sha256,
    parametersSha256: value.parametersSha256, canonicalStats: parseStats(value.canonicalStats, recipe),
    portableConversionDisposition,
  });
}

export async function createGeneratedWorkloadBank(raw: unknown): Promise<GeneratedWorkloadBank> {
  const bank = asRecord(raw);
  keys(bank, [
    "schemaVersion", "bankId", "bankRevision", "status", "actualBenchmarkStatus",
    "sourceContractRevision", "generatorSourceRevision", "generatorSourcePath", "generatorSourceSha256",
    "s0OriginalPythonSourceSha256", "s0IndependentReferencePath", "generatedPathsAreVirtual",
    "conversionContract", "records", "registryManifest",
  ]);
  if (bank.schemaVersion !== 1 || bank.bankId !== "qa006-deterministic-workload-recipes" ||
      !natural(bank.bankRevision, "bank-invalid") || bank.status !== "versioned-workload-input-plan" ||
      bank.actualBenchmarkStatus !== "Not run" || bank.generatedPathsAreVirtual !== true ||
      !isRevision(bank.sourceContractRevision) || !isRevision(bank.generatorSourceRevision) ||
      bank.sourceContractRevision === bank.generatorSourceRevision || !isSha256(bank.generatorSourceSha256) ||
      !isSha256(bank.s0OriginalPythonSourceSha256) ||
      bank.generatorSourcePath !== "packages/test-kit/src/document-generator.ts" ||
      bank.s0IndependentReferencePath !== "benchmarks/fixtures/s0-workload-reference-v1.json") refuse("bank-invalid");
  const conversion = asRecord(bank.conversionContract);
  keys(conversion, ["semanticEncoding", "knownCoreMapping", "mixedListIntent", "benchmark"]);
  if (Object.values(conversion).some(x => typeof x !== "string" || !x.trim())) refuse("bank-invalid");
  if (!Array.isArray(bank.records) || bank.records.length === 0 || bank.records.length > workloadRegistryPolicy.maxRecords) refuse("bank-invalid");

  let registry: FixtureRegistry;
  try {
    registry = FixtureRegistry.fromManifest(bank.registryManifest, workloadRegistryPolicy);
  } catch {
    refuse("identity-mismatch");
  }
  if (registry.records().length !== bank.records.length) refuse("identity-mismatch");
  const records = bank.records.map((raw: unknown) => parseSeedRecord(raw));
  const byPath = new Map<string, WorkloadSeedRecord>();
  for (const record of records) {
    if (byPath.has(record.virtualPath)) refuse("identity-mismatch");
    byPath.set(record.virtualPath, record);
    const recipe = record.recipe;
    const paramsHash = await sha256Hex(canonicalSemanticBytes(recipe));
    if (paramsHash !== record.parametersSha256) refuse("recipe-mismatch");
    let fixture;
    try {
      fixture = registry.lookup({ id: recipe.fixtureId, revision: recipe.fixtureRevision, target: "bun" });
    } catch {
      refuse("identity-mismatch");
    }
    if (fixture.targets.length !== workloadRegistryPolicy.allowedTargets.length ||
        workloadRegistryPolicy.allowedTargets.some(target => !fixture.targets.includes(target)) ||
        fixture.inputs.length !== 1 || fixture.inputs[0]?.label !== "semantic-plan" ||
        fixture.inputs[0]?.path !== record.virtualPath ||
        fixture.inputs[0]?.byteLength !== record.byteLength || fixture.inputs[0]?.sha256 !== record.sha256) refuse("identity-mismatch");
    const generation = fixture.provenance.generation;
    if (generation.method !== "deterministic-generator" ||
        generation.generatorId !== "solace-document-workload" ||
        generation.sourceRevision !== bank.generatorSourceRevision ||
        generation.version !== (recipe.generatorRevision === 1 ? "s0-semantic-v1" : "qa006-list-intent-v2") ||
        generation.seed !== recipe.seed || generation.parametersSha256 !== record.parametersSha256 ||
        generation.encoding !== "utf-8" || generation.lineEndings !== "LF" ||
        // Check internal metadata consistency; admission never fetches Git or
        // claims to authenticate a caller-provided replacement manifest.
        !fixture.provenance.source.includes(`accepted contract snapshot ${bank.sourceContractRevision as string};`) ||
        !fixture.provenance.source.includes(`generator source commit ${bank.generatorSourceRevision as string};`) ||
        !fixture.provenance.source.includes(bank.generatorSourceSha256 as string)) refuse("recipe-mismatch");
  }

  const source: FixtureByteSource = Object.freeze({
    read: async (path: string, expectedByteLength: number): Promise<Uint8Array> => {
      const locator = requireFixtureLocator(path, workloadRegistryPolicy.allowedRoots, workloadRegistryPolicy.maxPathCharacters);
      const record = byPath.get(locator);
      if (!record) throw new FixtureAdmissionError("input-unavailable");
      if (expectedByteLength !== record.byteLength) throw new FixtureAdmissionError("length-mismatch");
      try {
        const generated = await generateDocumentFixture(record.recipe);
        const observedStats = canonicalWorkloadStats(generated.plan);
        // The parsed metadata has a stable field order. Stats must still match
        // independently from the byte SHA; this cannot make a bad byte Pass.
        if (JSON.stringify(observedStats) !== JSON.stringify(record.canonicalStats)) throw new FixtureAdmissionError("input-unavailable");
        return generated.bytes; // registry independently checks length and SHA
      } catch (error) {
        if (error instanceof FixtureAdmissionError) throw error;
        throw new FixtureAdmissionError("input-unavailable");
      }
    },
  });
  return Object.freeze({ registry, source, records: Object.freeze(records) });
}
