import { strict as assert } from "node:assert";
import { test } from "node:test";
import {
  FixtureRegistry,
  assertAppendOnlyRegistry,
} from "../src/fixture-registry.ts";

import { readManifest, scenario, request, fails } from "./fixture-test-helpers.ts";

function mutateManifest(change: (manifest: any) => void): unknown {
  const value: any = readManifest(); // deliberate malformed external metadata controls
  change(value);
  return value;
}

test("both pinned revisions resolve by exact ID, and ordered input identities differ", () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  const old = registry.lookup(request(1));
  const now = registry.lookup(request(2));
  assert.equal(old.revision, 1);
  assert.equal(now.revision, 2);
  assert.deepEqual(old.inputs.map((v) => v.label), ["payload"]);
  assert.deepEqual(now.inputs.map((v) => v.label), ["payload", "trailing"]);
  assert.equal(old.inputs[0]?.byteLength, 6);
  assert.equal(now.inputs[0]?.byteLength, 13);
  assert.equal(old.inputs[0]?.sha256, "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03");
  assert.equal(now.inputs[0]?.sha256, "2eb07c89ef6d5b92093c89367548936c3bfb8940c17a51c864bc1fc7fba01113");
  assert.equal(now.inputs[1]?.sha256, "4f6440205fd65cf8342050750c61aa7d7f417e82b2cee3c79f2e801565de842f");
});

test("unknown ID, unknown revision, invalid request revision and unadmitted target refuse explicitly", () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  assert.throws(() => registry.lookup({ ...request(), id: "other-fixture" }), fails("unknown-fixture"));
  assert.throws(() => registry.lookup(request(3)), fails("unknown-revision"));
  assert.throws(() => registry.lookup(request(0)), fails("unknown-revision"));
  assert.throws(() => registry.lookup(request(1.5)), fails("unknown-revision"));
  assert.throws(() => registry.lookup(request(2, "ios")), fails("target-mismatch"));
  assert.equal(registry.lookup(request(1, "node")).id, scenario);
  assert.equal(registry.lookup(request(2, "browser")).id, scenario);
});

test("schema, ID/revision, duplicate and malformed identity controls fail closed", () => {
  const controls: Array<(v: any) => void> = [
    (v) => { v.schemaVersion = 2; },
    (v) => { v.fixtures[0].id = "Bad Id"; },
    (v) => { v.fixtures[0].revision = 0; },
    (v) => { v.fixtures[0].revision = Number.MAX_SAFE_INTEGER + 1; },
    (v) => { v.fixtures.push(v.fixtures[0]); },
    (v) => { v.fixtures[1].revision = 3; },
    (v) => { v.fixtures.shift(); },
    (v) => { v.fixtures[0].inputs[0].byteLength = -1; },
    (v) => { v.fixtures[0].inputs[0].sha256 = "A".repeat(64); },
    (v) => { v.fixtures[0].inputs[0].sha256 = "0".repeat(63); },
    (v) => { v.fixtures[1].inputs[1].label = "payload"; },
    (v) => { v.fixtures[1].inputs[1].path = v.fixtures[1].inputs[0].path; },
    (v) => { v.fixtures[0].targets.push(v.fixtures[0].targets[0]); },
    (v) => { v.fixtures[0].expectation.checkpoint = ""; },
    (v) => { v.fixtures[0].inputs = []; },
    (v) => { v.fixtures[0].unexpected = true; },
  ];
  for (const control of controls) {
    assert.throws(() => FixtureRegistry.fromManifest(mutateManifest(control)), fails("manifest-invalid"));
  }
});

test("missing, disallowed, external/private or insufficient target permission is not digest evidence", () => {
  const controls: Array<(v: any) => void> = [
    (v) => { delete v.fixtures[0].provenance; },
    (v) => { v.fixtures[0].provenance.kind = "user-workspace"; },
    (v) => { v.fixtures[0].provenance.kind = "external"; },
    (v) => { v.fixtures[0].provenance.source = ""; },
    (v) => { v.fixtures[0].provenance.permissionRef = ""; },
    (v) => { v.fixtures[0].provenance.redistributionPermitted = false; },
    (v) => { v.fixtures[0].provenance.permittedPurpose = "other-purpose"; },
    (v) => { v.fixtures[0].provenance.permittedTargets = ["node"]; },
    (v) => { v.fixtures[0].provenance.generation.method = "untracked-generator"; },
    (v) => { v.fixtures[0].class = "private-export"; },
  ];
  for (const control of controls) {
    assert.throws(() => FixtureRegistry.fromManifest(mutateManifest(control)), fails("provenance-refused"));
  }
});

test("path escapes and ambiguous locators fail before any byte source can exist", () => {
  const paths = [
    "/etc/passwd", "../outside.txt", "tests/editor/inputs/../outside.txt",
    "tests/editor/inputs/./file.txt", "tests/editor/inputs//file.txt",
    "tests/editor/inputs/%2e%2e/outside.txt", "tests/editor/inputs/%252e%252e.txt",
    "tests\\editor\\inputs\\file.txt", "C:/user/file.txt", "\\\\server\\share\\file.txt",
    "https://fixture.invalid/file.txt", "tests/editor/inputs/file.txt?x=1",
    "tests/editor/inputs/file.txt#fragment", "tests/editor/inputs/file.txt\0",
    "tests/editor/inputs/file.txt.", "tests/editor/inputs/con.txt",
    "tests/editor/inputs/nul", "tests/editor/inputs/com1.txt",
    "tests/editor/inputs/", "tests/editor/inputs-evil/file.txt",
    "tests/fixtures/not-approved.txt", "tests/editor/inputs/NAME.txt",
  ];
  for (const path of paths) {
    assert.throws(
      () => FixtureRegistry.fromManifest(mutateManifest((v) => { v.fixtures[0].inputs[0].path = path; })),
      fails("path-refused"),
      path,
    );
  }
});

test("declared oversized aggregate, oversized input and target-label outside policy refuse", () => {
  assert.throws(() => FixtureRegistry.fromManifest(readManifest(), { maxFixtureBytes: 25 }), fails("budget-exceeded"));
  assert.throws(() => FixtureRegistry.fromManifest(readManifest(), { maxInputBytes: 5 }), fails("budget-exceeded"));
  assert.throws(() => FixtureRegistry.fromManifest(readManifest(), { maxRecords: 1 }), fails("budget-exceeded"));
  assert.throws(() => FixtureRegistry.fromManifest(readManifest(), { allowedTargets: ["node"] }), fails("target-mismatch"));
});

test("registry captures isolated immutable records; caller edits cannot alter admitted pins", () => {
  const external: any = readManifest();
  const registry = FixtureRegistry.fromManifest(external);
  external.fixtures[0].inputs[0].sha256 = "0".repeat(64);
  external.fixtures[0].targets.length = 0;
  const one = registry.lookup(request(1));
  assert.equal(one.inputs[0]?.sha256, "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03");
  assert.throws(() => { (one.inputs[0] as any).byteLength = 999; }, TypeError);
  assert.throws(() => { (one.targets as string[]).push("ios"); }, TypeError);
  assert.throws(() => { (one.provenance as any).permissionRef = "changed"; }, TypeError);
  assert.equal(registry.lookup(request(1)).inputs[0]?.byteLength, 6);
});

test("append-only guard preserves old versions and refuses replacing or removing historical pins", () => {
  const original: any = readManifest();
  const v1 = FixtureRegistry.fromManifest({ schemaVersion: 1, fixtures: [original.fixtures[0]] });
  const v2 = FixtureRegistry.fromManifest(original);
  assert.doesNotThrow(() => assertAppendOnlyRegistry(v1, v2));
  assert.throws(() => assertAppendOnlyRegistry(v2, v1), fails("history-changed"));
  const altered = FixtureRegistry.fromManifest(mutateManifest((v) => { v.fixtures[0].inputs[0].sha256 = "0".repeat(64); }));
  assert.throws(() => assertAppendOnlyRegistry(v1, altered), fails("history-changed"));
  const permissionChange = FixtureRegistry.fromManifest(mutateManifest((v) => { v.fixtures[0].provenance.permissionRef = "new claimed scope"; }));
  assert.throws(() => assertAppendOnlyRegistry(v1, permissionChange), fails("history-changed"));
  const checkpointChange = FixtureRegistry.fromManifest(mutateManifest((v) => { v.fixtures[0].expectation.checkpoint = "changed expectation"; }));
  assert.throws(() => assertAppendOnlyRegistry(v1, checkpointChange), fails("history-changed"));
});


test("future original-synthetic generated class/purpose requires explicit host approval and exact recipe pins", () => {
  const raw: any = readManifest();
  raw.fixtures = [raw.fixtures[0]];
  const fixture = raw.fixtures[0];
  fixture.class = "synthetic-document";
  fixture.purpose = "deterministic-engine-input";
  fixture.provenance.permittedPurpose = fixture.purpose;
  fixture.provenance.generation = {
    method: "deterministic-generator",
    generatorId: "plain-mixed-generator",
    sourceRevision: "12".repeat(20),
    version: "1",
    seed: 17,
    parametersSha256: "34".repeat(32),
    encoding: "utf-8",
    lineEndings: "LF",
  };
  const policy = { allowedClasses: ["synthetic-document"], allowedPurposes: ["deterministic-engine-input"] };
  assert.throws(() => FixtureRegistry.fromManifest(raw), fails("provenance-refused"));
  const registry = FixtureRegistry.fromManifest(raw, policy);
  const resolved = registry.lookup(request(1));
  assert.equal(resolved.class, "synthetic-document");
  assert.equal(resolved.purpose, "deterministic-engine-input");
  assert.equal(resolved.provenance.generation.method, "deterministic-generator");
  const mismatch = structuredClone(raw);
  mismatch.fixtures[0].provenance.permittedPurpose = "other-purpose";
  assert.throws(() => FixtureRegistry.fromManifest(mismatch, policy), fails("provenance-refused"));
  const unpinned = structuredClone(raw);
  unpinned.fixtures[0].provenance.generation.sourceRevision = "main";
  assert.throws(() => FixtureRegistry.fromManifest(unpinned, policy), fails("provenance-refused"));
});
