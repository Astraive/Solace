import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import {
  generateDocumentFixture,
  makeFixtureRecipe,
  canonicalWorkloadStats,
  WorkloadGeneratorError,
  type FixtureRecipe,
  type DocumentWorkloadPlan,
  type BlockCount,
  type WorkloadProfile,
} from "../src/document-generator.ts";

interface ReferencePin {
  fixtureId: string;
  fixtureRevision: number;
  generatorRevision: number;
  seed: number;
  profile: WorkloadProfile;
  blockCount: BlockCount;
  byteLength: number;
  sha256: string;
  stats: Record<string, number>;
}
// The independent S0 Python generator's checked six expected records; this
// file is a tiny source-pin capture, not the generated document payload.
const original = JSON.parse(readFileSync(new URL("../../../benchmarks/fixtures/s0-workload-reference-v1.json", import.meta.url), "utf8")) as {records: ReferencePin[]};
const enc = new TextEncoder();

function actualTree(plan: DocumentWorkloadPlan) {
  const table = new Map(plan.blocks.map((b) => [b.blockId, b] as const));
  assert.equal(table.size, plan.blocks.length);
  const seen = new Set<string>();
  const order: string[] = [];
  let depth = 0, maxChildren = 0, textBytes = 0, maxBlockTextBytes = 0, groupBlocks = 0, headingBlocks = 0, paragraphBlocks = 0, markRuns = 0;
  const stack = [...plan.rootChildIds].reverse().map(id => ({ id, level: 1 }));
  while (stack.length) {
    const { id, level } = stack.pop()!;
    assert.ok(!seen.has(id), "duplicate/cycle in child/root list");
    seen.add(id); order.push(id);
    const block = table.get(id);
    assert.ok(block, "missing referenced block");
    depth = Math.max(depth, level);
    maxChildren = Math.max(maxChildren, block.childIds.length);
    if (block.type === "group") {
      groupBlocks++;
      assert.ok(!("text" in block));
      for (const child of [...block.childIds].reverse()) stack.push({ id: child, level: level + 1 });
    } else {
      if (block.type === "heading") {
        headingBlocks++;
        assert.equal(block.properties.level, 2);
      } else {
        paragraphBlocks++;
        assert.equal(block.type, "paragraph");
      }
      assert.equal(block.childIds.length, 0);
      const bytes = enc.encode(block.text);
      textBytes += bytes.length; maxBlockTextBytes = Math.max(maxBlockTextBytes, bytes.length);
      for (const range of block.expectedMarks) {
        markRuns++;
        assert.ok(range.startByte >= 0 && range.startByte < range.endByte && range.endByte <= bytes.length);
        // Strict UTF-8 decode of both prefix boundaries: no cut across scalar.
        const decoder = new TextDecoder("utf-8", { fatal: true });
        decoder.decode(bytes.slice(0, range.startByte));
        decoder.decode(bytes.slice(0, range.endByte));
        assert.ok(range.marks.every(m => m === "bold" || m === "emphasis"));
      }
    }
  }
  assert.equal(seen.size, table.size);
  assert.deepEqual(order, plan.blocks.map(b => b.blockId));
  const reference = plan.referenceFirstEdit;
  const anchor = table.get(reference.blockId);
  assert.ok(anchor && anchor.type === "paragraph" && anchor.expectedMarks.length === 0);
  assert.equal(reference.sourceCaret.byteOffset, enc.encode(anchor.text).length);
  assert.equal(reference.expectedText, anchor.text + "!");
  assert.equal(reference.expectedCaret.byteOffset, reference.sourceCaret.byteOffset + 1);
  return { totalBlocks: seen.size, groupBlocks, headingBlocks, paragraphBlocks, depth, textBytes, maxBlockTextBytes, maxChildren, markRuns };
}

test("exact six independently pinned S0 semantic inputs regenerate byte-for-byte twice", { timeout: 180_000 }, async () => {
  assert.equal(original.records.length, 6);
  for (const pin of original.records) {
    const recipe: FixtureRecipe = makeFixtureRecipe(pin.profile, pin.blockCount);
    const first = await generateDocumentFixture(recipe);
    const second = await generateDocumentFixture(recipe);
    assert.equal(first.plan.fixtureId, pin.fixtureId);
    assert.equal(first.plan.fixtureRevision, pin.fixtureRevision);
    assert.equal(first.bytes.length, pin.byteLength, pin.fixtureId);
    assert.equal(first.sha256, pin.sha256, pin.fixtureId);
    assert.equal(second.sha256, pin.sha256, pin.fixtureId);
    assert.equal(second.bytes.length, first.bytes.length);
    assert.equal(Buffer.compare(first.bytes, second.bytes), 0, pin.fixtureId);
    assert.deepEqual(first.plan.stats, pin.stats);
    assert.deepEqual(second.plan.stats, first.plan.stats);
    const actual = actualTree(first.plan);
    const { maxChildren, markRuns, ...originalStats } = actual;
    assert.deepEqual(originalStats, pin.stats);
    if (pin.profile === "plain") {
      assert.equal(markRuns, 0);
      assert.equal(first.plan.rootChildIds.length, pin.blockCount);
      assert.equal(maxChildren, 0);
    } else {
      assert.ok(markRuns > 0);
      assert.equal(actual.groupBlocks, 32);
      assert.equal(actual.depth, 17);
      assert.equal(actual.maxBlockTextBytes, 65_536);
      assert.ok(actual.maxChildren >= 20);
    }
  }
});

test("canonical shape stats include independent distribution, root width and marks", { timeout: 180_000 }, async () => {
  for (const profile of ["plain", "rich"] as const) {
    const fixture = await generateDocumentFixture(makeFixtureRecipe(profile, 1000));
    const stats = canonicalWorkloadStats(fixture.plan);
    const actual = actualTree(fixture.plan);
    assert.equal(stats.core.totalBlocks, actual.totalBlocks);
    assert.equal(stats.maximumChildren, actual.maxChildren);
    assert.equal(stats.rootWidth, fixture.plan.rootChildIds.length);
    assert.equal(stats.markRuns, actual.markRuns);
    assert.equal(Object.values(stats.textLengthDistribution).reduce((a, b) => a + b, 0), actual.paragraphBlocks + actual.headingBlocks);
    assert.equal(stats.textLengthDistribution.over4096, profile === "rich" ? 1 : 0);
  }
});

test("distinct mixed-list intent bank exercises headings, both marks, ordered and bullet nested lists, exact all sizes", { timeout: 180_000 }, async () => {
  for (const size of [1000, 10000, 50000] as const) {
    const recipe = makeFixtureRecipe("mixed-lists", size);
    const first = await generateDocumentFixture(recipe);
    const second = await generateDocumentFixture(recipe);
    assert.equal(first.sha256, second.sha256);
    assert.equal(Buffer.compare(first.bytes, second.bytes), 0);
    assert.equal(first.plan.fixtureId, "qa006-benchmark-mixed-lists-" + size);
    assert.equal(first.plan.stats.totalBlocks, size);
    assert.equal(actualTree(first.plan).totalBlocks, size);
    assert.ok(first.plan.stats.headingBlocks > 0 && first.plan.stats.depth === 17);
    assert.ok(first.plan.blocks.some(b => b.type !== "group" && b.expectedMarks.some(m => m.marks.includes("bold"))));
    assert.ok(first.plan.blocks.some(b => b.type !== "group" && b.expectedMarks.some(m => m.marks.includes("emphasis"))));
    const intent = first.plan.listIntent;
    assert.ok(intent);
    assert.equal(intent.conversionDisposition, "requires-reviewed-list-schema");
    assert.ok(intent.lists.some(l => l.kind === "ordered") && intent.lists.some(l => l.kind === "bullet"));
    assert.ok(intent.lists.some(l => l.parent !== null));
    const table = new Map(first.plan.blocks.map(b => [b.blockId, b] as const));
    const items = new Set<string>();
    const byList = new Map(intent.lists.map(l => [l.listId, l] as const));
    for (const list of intent.lists) {
      const group = table.get(list.containerBlockId);
      assert.ok(group && group.type === "group");
      assert.ok(list.itemBlockIds.length > 1);
      for (const id of list.itemBlockIds) {
        assert.equal(table.get(id)?.type, "paragraph");
        assert.ok(group.childIds.includes(id));
        assert.ok(!items.has(id));
        items.add(id);
      }
      if (list.parent) {
        assert.ok(byList.get(list.parent.listId)?.itemBlockIds.includes(list.parent.itemBlockId));
      }
    }
    // Plan-level required list intent is not claimed as supported portable
    // block type; current CORE-001/CODEC-001 converter must refuse loss.
    assert.ok(first.plan.blocks.every(b => ["group", "paragraph", "heading"].includes(b.type)));
    assert.ok(intent.conversionContract.includes("refuse"));
    const stats = canonicalWorkloadStats(first.plan);
    assert.equal(stats.listIntent?.lists, intent.lists.length);
    assert.equal(stats.listIntent?.items, items.size);
    assert.ok(stats.listIntent!.nested > 0);
  }
});

test("modified seed needs explicit new immutable revision; generator revision/profile cannot alias original identity", { timeout: 180_000 }, async () => {
  const old = makeFixtureRecipe("plain", 1000);
  assert.throws(() => makeFixtureRecipe("plain", 1000, old.seed + 1, 1), (e) => e instanceof WorkloadGeneratorError && e.code === "stale-identity");
  const newer = makeFixtureRecipe("plain", 1000, old.seed + 1, 2);
  const a = await generateDocumentFixture(old);
  const b = await generateDocumentFixture(newer);
  assert.equal(newer.fixtureId, old.fixtureId);
  assert.equal(newer.fixtureRevision, 2);
  assert.notEqual(a.sha256, b.sha256);
  assert.notEqual(a.plan.seed, b.plan.seed);
  assert.throws(() => makeFixtureRecipe("plain", 1234 as BlockCount), WorkloadGeneratorError);
  await assert.rejects(() => generateDocumentFixture({ ...old, generatorRevision: 2 }), WorkloadGeneratorError);
  await assert.rejects(() => generateDocumentFixture({ ...old, seed: old.seed + 1 }), (e) => e instanceof WorkloadGeneratorError && e.code === "stale-identity");
  await assert.rejects(() => generateDocumentFixture({ ...old, fixtureId: "other" }), WorkloadGeneratorError);
  const listRecipe = makeFixtureRecipe("mixed-lists", 1000);
  assert.notEqual(listRecipe.fixtureId, makeFixtureRecipe("rich", 1000).fixtureId);
  assert.equal(listRecipe.generatorRevision, 2);
});

import {
  createGeneratedWorkloadBank,
  WorkloadBankError,
  workloadRegistryPolicy,
  virtualWorkloadPath,
} from "../src/workload-fixture-source.ts";
import {
  FixtureRegistry,
  FixtureAdmissionError,
  withAdmittedFixture,
  assertAppendOnlyRegistry,
  type FixtureByteSource,
} from "../src/fixture-registry.ts";
import { canonicalSemanticBytes, sha256Hex } from "../src/document-generator.ts";
import { createHash } from "node:crypto";

function seedBank(): any {
  return JSON.parse(readFileSync(new URL("../../../benchmarks/fixtures/workload-seeds.json", import.meta.url), "utf8"));
}
function admissionFailure(code: string): (error: unknown) => boolean {
  return (error) => error instanceof FixtureAdmissionError && error.code === code;
}

test("versioned bank admits all nine virtual generated recipe records with exact registry/hash/stats; no large committed input", { timeout: 180_000 }, async () => {
  const raw = seedBank();
  assert.equal(raw.records.length, 9);
  assert.equal(raw.generatedPathsAreVirtual, true);
  assert.equal(raw.status, "versioned-workload-input-plan");
  assert.equal(raw.actualBenchmarkStatus, "Not run");
  assert.match(raw.sourceContractRevision, /^[0-9a-f]{40}$/);
  assert.match(raw.generatorSourceRevision, /^[0-9a-f]{40}$/);
  assert.notEqual(raw.generatorSourceRevision, raw.sourceContractRevision);
  for (const fixture of raw.registryManifest.fixtures) {
    assert.equal(fixture.provenance.generation.sourceRevision, raw.generatorSourceRevision);
    assert.ok(fixture.provenance.source.includes(`generator source commit ${raw.generatorSourceRevision};`));
    assert.ok(fixture.provenance.source.includes(`accepted contract snapshot ${raw.sourceContractRevision};`));
  }
  const originalPythonHash = createHash("sha256").update(readFileSync(new URL("../../../scripts/generate-s0-benchmark-inputs.py", import.meta.url))).digest("hex");
  assert.equal(raw.s0OriginalPythonSourceSha256, originalPythonHash);
  const actualSourceHash = createHash("sha256").update(readFileSync(new URL("../src/document-generator.ts", import.meta.url))).digest("hex");
  assert.equal(raw.generatorSourceSha256, actualSourceHash);
  const bank = await createGeneratedWorkloadBank(raw);
  assert.equal(bank.registry.records().length, 9);
  let runs = 0;
  for (const record of bank.records) {
    const { recipe } = record;
    const received = await withAdmittedFixture(
      bank.registry, { id: recipe.fixtureId, revision: recipe.fixtureRevision, target: "bun" }, bank.source,
      (fixture) => {
        runs++;
        assert.equal(fixture.identity.id, recipe.fixtureId);
        assert.equal(fixture.inputs.length, 1);
        assert.equal(fixture.inputs[0]?.bytes.length, record.byteLength);
        assert.equal(fixture.inputs[0]?.identity.sha256, record.sha256);
        return fixture.identity.revision;
      },
    );
    assert.equal(received, recipe.fixtureRevision);
  }
  assert.equal(runs, 9);
  await assert.rejects(async () => bank.source.read("benchmarks/fixtures/generated/../outside.json", 0), admissionFailure("path-refused"));
  await assert.rejects(async () => bank.source.read("benchmarks/fixtures/generated/missing.json", 0), admissionFailure("input-unavailable"));
});

test("versioned bank refuses stale recipe, duplicate mapping and digest/parameter disagreement before generating", { timeout: 180_000 }, async () => {
  for (const alter of [
    (d: any) => { d.sourceContractRevision = "f".repeat(40); },
    (d: any) => { d.sourceContractRevision = d.generatorSourceRevision; },
    (d: any) => { d.generatorSourceRevision = "f".repeat(40); },
    (d: any) => { d.registryManifest.fixtures[0].provenance.generation.sourceRevision = d.sourceContractRevision; },
    (d: any) => { d.registryManifest.fixtures[0].provenance.source = d.generatorSourceSha256; },
    (d: any) => { d.records[0].recipe.seed++; },
    (d: any) => { d.records[0].recipe.generatorRevision = 2; },
    (d: any) => { d.records[0].recipe.fixtureId = "replacement"; },
    (d: any) => { d.records[0].virtualPath = "benchmarks/fixtures/generated/../escape.json"; },
    (d: any) => { d.records.push(d.records[0]); },
    (d: any) => { d.records[0].sha256 = "0".repeat(64); },
    (d: any) => { d.records[0].parametersSha256 = "0".repeat(64); },
    (d: any) => { d.records[0].portableConversionDisposition = "verified-supported"; },
    (d: any) => { d.registryManifest.fixtures.pop(); },
  ]) {
    const raw = seedBank(); alter(raw);
    await assert.rejects(() => createGeneratedWorkloadBank(raw), WorkloadBankError);
  }
});

test("changed seed bytes cannot be admitted under earlier fixture identity; no runner; append reviewed revision preserves old pins", { timeout: 180_000 }, async () => {
  const raw = seedBank();
  const originalRecord = raw.records[0];
  const original = await createGeneratedWorkloadBank(raw);
  const oldRecipe: FixtureRecipe = originalRecord.recipe;
  const newRecipe = makeFixtureRecipe(oldRecipe.profile, oldRecipe.blockCount, oldRecipe.seed + 1, 2);
  const newGenerated = await generateDocumentFixture(newRecipe);
  const badSource: FixtureByteSource = { read: () => newGenerated.bytes };
  let runs = 0;
  await assert.rejects(
    () => withAdmittedFixture(original.registry, { id: oldRecipe.fixtureId, revision: 1, target: "bun" }, badSource, () => { runs++; }),
    admissionFailure(newGenerated.bytes.length === originalRecord.byteLength ? "digest-mismatch" : "length-mismatch"),
  );
  assert.equal(runs, 0);
  const newPath = virtualWorkloadPath(newRecipe);
  const parametersSha256 = await sha256Hex(canonicalSemanticBytes(newRecipe));
  const updatedRecord = {
    ...originalRecord,
    recipe: newRecipe,
    virtualPath: newPath,
    byteLength: newGenerated.bytes.length,
    sha256: newGenerated.sha256,
    parametersSha256,
    canonicalStats: canonicalWorkloadStats(newGenerated.plan),
  };
  const oldFixture = raw.registryManifest.fixtures[0];
  const newFixture = structuredClone(oldFixture);
  newFixture.revision = 2;
  newFixture.inputs[0].path = newPath;
  newFixture.inputs[0].byteLength = newGenerated.bytes.length;
  newFixture.inputs[0].sha256 = newGenerated.sha256;
  newFixture.provenance.generation.seed = newRecipe.seed;
  newFixture.provenance.generation.parametersSha256 = parametersSha256;
  raw.records.push(updatedRecord);
  raw.registryManifest.fixtures.push(newFixture);

  const appended = await createGeneratedWorkloadBank(raw);
  assert.doesNotThrow(() => assertAppendOnlyRegistry(original.registry, appended.registry));
  assert.equal(appended.registry.lookup({ id: oldRecipe.fixtureId, revision: 1, target: "node" }).inputs[0]?.sha256, originalRecord.sha256);
  assert.equal(appended.registry.lookup({ id: oldRecipe.fixtureId, revision: 2, target: "node" }).inputs[0]?.sha256, newGenerated.sha256);
  for (const revision of [1, 2]) {
    await withAdmittedFixture(appended.registry, { id: oldRecipe.fixtureId, revision, target: "bun" }, appended.source, (fixture) => assert.equal(fixture.identity.revision, revision));
  }
  assert.equal(original.registry.records().length, 9);
  assert.throws(() => FixtureRegistry.fromManifest(raw.registryManifest), (e) => e instanceof FixtureAdmissionError && e.code === "provenance-refused");
});

test("canonical-stat drift does not reach runner even if input digest metadata still matches", { timeout: 180_000 }, async () => {
  const raw = seedBank();
  raw.records[0].canonicalStats.rootWidth++;
  const bank = await createGeneratedWorkloadBank(raw);
  let runs = 0;
  await assert.rejects(
    () => withAdmittedFixture(bank.registry, { id: raw.records[0].recipe.fixtureId, revision: 1, target: "browser" }, bank.source, () => { runs++; }),
    admissionFailure("input-unavailable"),
  );
  assert.equal(runs, 0);
  assert.deepEqual(workloadRegistryPolicy.allowedRoots, ["benchmarks/fixtures/generated"]);
});
