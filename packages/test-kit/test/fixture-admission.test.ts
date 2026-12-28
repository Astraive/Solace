import { strict as assert } from "node:assert";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import {
  FixtureRegistry,
  FixtureAdmissionError,
  resolveFixture,
  withAdmittedFixture,
  createMapFixtureSource,
  type FixtureByteSource,
} from "../src/fixture-registry.ts";
import { manifestURL, readManifest, request, fails } from "./fixture-test-helpers.ts";

const rootURL = new URL("../../../", import.meta.url);
const replacement = new TextEncoder();
const payloadV1 = "tests/editor/inputs/registry-calibration-v1.txt";
const payloadV2 = "tests/editor/inputs/registry-calibration-v2.txt";
const tailV2 = "tests/editor/inputs/registry-calibration-tail-v2.txt";
function inputMap(): Map<string, Uint8Array> {
  const map = new Map<string, Uint8Array>();
  for (const record of readManifest().fixtures) {
    for (const input of record.inputs) {
      map.set(input.path, new Uint8Array(readFileSync(new URL(input.path, rootURL))));
    }
  }
  return map;
}

test("reader admits both exact original revisions and delivers ordered independent byte copies", async () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  const source = createMapFixtureSource(inputMap());
  const old = await resolveFixture(registry, request(1), source);
  const now = await resolveFixture(registry, request(2), source);
  assert.equal(old.identity.id, "registry-admission-calibration");
  assert.equal(old.identity.revision, 1);
  assert.equal(now.identity.revision, 2);
  assert.deepEqual(old.inputs.map((input) => [input.identity.label, new TextDecoder().decode(input.bytes)]), [["payload", "hello\n"]]);
  assert.deepEqual(now.inputs.map((input) => [input.identity.label, new TextDecoder().decode(input.bytes)]), [["payload", "hello Solace\n"], ["trailing", "second-input\n"]]);
  assert.equal(now.inputs[0]?.identity.sha256, "2eb07c89ef6d5b92093c89367548936c3bfb8940c17a51c864bc1fc7fba01113");
  assert.equal(now.inputs[1]?.identity.sha256, "4f6440205fd65cf8342050750c61aa7d7f417e82b2cee3c79f2e801565de842f");
  const bytes = now.inputs[0]?.bytes;
  assert.ok(bytes);
  bytes[0] = 0;
  const again = await resolveFixture(registry, request(2), source);
  assert.equal(new TextDecoder().decode(again.inputs[0]?.bytes), "hello Solace\n");
  assert.equal(new TextDecoder().decode(inputMap().get(payloadV2)), "hello Solace\n");
});

test("raw source mutation after admission never mutates resolved receipt bytes", async () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  const raw = replacement.encode("hello\n");
  const source: FixtureByteSource = { read: async () => raw };
  const admitted = await resolveFixture(registry, request(1), source);
  raw[0] = 0;
  assert.equal(new TextDecoder().decode(admitted.inputs[0]?.bytes), "hello\n");
  await assert.rejects(() => resolveFixture(registry, request(1), source), fails("digest-mismatch"));
});

test("runner invoked once only after both inputs have matching bytes", async () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  const memory = createMapFixtureSource(inputMap());
  const order: string[] = [];
  const traced: FixtureByteSource = {
    read: async (path, expectedLength) => {
      order.push(path);
      return memory.read(path, expectedLength);
    },
  };
  const result = await withAdmittedFixture(registry, request(), traced, (fixture) => {
    order.push("runner");
    assert.equal(fixture.inputs.length, 2);
    return fixture.identity.revision;
  });
  assert.equal(result, 2);
  assert.deepEqual(order, [payloadV2, tailV2, "runner"]);
});

test("same-length changed digest and missing final LF reject without running the fixture", async () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  let runnerCalls = 0;
  const runner = () => { runnerCalls++; };
  const changed = inputMap();
  changed.set(payloadV1, replacement.encode("jello\n"));
  await assert.rejects(
    () => withAdmittedFixture(registry, request(1), createMapFixtureSource(changed), runner),
    fails("digest-mismatch"),
  );
  const truncated = inputMap();
  truncated.set(payloadV1, replacement.encode("hello"));
  await assert.rejects(
    () => withAdmittedFixture(registry, request(1), createMapFixtureSource(truncated), runner),
    fails("length-mismatch"),
  );
  assert.equal(runnerCalls, 0);
});

test("missing or altered second input never dispatches runner after valid first", async () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  const missing = inputMap();
  missing.delete(tailV2);
  const wrong = inputMap();
  wrong.set(tailV2, replacement.encode("second-inXut\n"));
  let runCalls = 0;
  for (const [map, code] of [[missing, "input-unavailable"], [wrong, "digest-mismatch"]] as const) {
    const observed: string[] = [];
    const memory = createMapFixtureSource(map);
    const source: FixtureByteSource = { read: async (path, n) => { observed.push(path); return memory.read(path, n); } };
    await assert.rejects(() => withAdmittedFixture(registry, request(), source, () => { runCalls++; }), fails(code));
    assert.deepEqual(observed, [payloadV2, tailV2]);
  }
  assert.equal(runCalls, 0);
});

test("unknown, target mismatch and malformed request never reach source or runner", async () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  let loads = 0;
  let runs = 0;
  const source: FixtureByteSource = { read: () => { loads++; return replacement.encode("hello\n"); } };
  const runner = () => { runs++; };
  await assert.rejects(() => withAdmittedFixture(registry, request(99), source, runner), fails("unknown-revision"));
  await assert.rejects(() => withAdmittedFixture(registry, request(2, "ios"), source, runner), fails("target-mismatch"));
  await assert.rejects(() => withAdmittedFixture(registry, { ...request(), id: "unknown" }, source, runner), fails("unknown-fixture"));
  assert.equal(loads, 0);
  assert.equal(runs, 0);
});

test("loader failure is typed sanitized; non-byte source representations fail admission", async () => {
  const registry = FixtureRegistry.fromManifest(readManifest());
  const sensitive = "external-loader-private-absolute-path";
  const source: FixtureByteSource = { read: () => { throw new Error(sensitive); } };
  await assert.rejects(() => resolveFixture(registry, request(1), source), (error) => {
    assert.ok(error instanceof FixtureAdmissionError);
    assert.equal(error.code, "input-unavailable");
    assert.equal(error.message, "input-unavailable");
    assert.equal(error.context.fixtureId, "registry-admission-calibration");
    assert.equal(error.context.inputLabel, "payload");
    assert.ok(!JSON.stringify(error).includes(sensitive));
    return true;
  });
  const malformed = { read: () => ({ byteLength: 6, 0: 104 }) } as unknown as FixtureByteSource;
  await assert.rejects(() => resolveFixture(registry, request(1), malformed), fails("input-unavailable"));
});

test("byte source map validates every locator and captures its own bytes; no arbitrary URL access", async () => {
  const original = inputMap();
  const source = createMapFixtureSource(original);
  original.get(payloadV1)![0] = 0;
  const registry = FixtureRegistry.fromManifest(readManifest());
  const old = await resolveFixture(registry, request(1, "browser"), source);
  assert.equal(new TextDecoder().decode(old.inputs[0]?.bytes), "hello\n");
  assert.throws(() => createMapFixtureSource(new Map([["https://fixture.invalid/file", new Uint8Array(0)]])), fails("path-refused"));
  await assert.rejects(() => Promise.resolve(source.read("tests/editor/inputs/../other.txt", 0)), fails("path-refused"));
  await assert.rejects(() => Promise.resolve(source.read("tests/editor/inputs/missing.txt", 0)), fails("input-unavailable"));
});

test("empty pinned bytes are valid; unknown or oversized lengths refuse", async () => {
  const manifest: any = readManifest();
  manifest.fixtures = [manifest.fixtures[0]];
  manifest.fixtures[0].inputs[0].byteLength = 0;
  manifest.fixtures[0].inputs[0].sha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
  const registry = FixtureRegistry.fromManifest(manifest);
  const source = createMapFixtureSource(new Map([[payloadV1, new Uint8Array(0)]]));
  const admitted = await resolveFixture(registry, request(1), source);
  assert.equal(admitted.inputs[0]?.bytes.length, 0);
  await assert.rejects(() => Promise.resolve(source.read(payloadV1, 65_537)), fails("budget-exceeded"));
});
