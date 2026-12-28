import { strict as assert } from "node:assert";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { FixtureRegistry, resolveFixture } from "../src/fixture-registry.ts";
import { createNodeFixtureSource } from "../src/fixture-registry-node.ts";
import {
  assertTrace,
  compareTrace,
  serializeTraceResult,
  TraceAssertionError,
} from "../src/trace-assertions.ts";

const root = new URL("../../../", import.meta.url);
const registryPath = new URL("tests/editor/traces/registry.json", root);
const policy = {
  allowedRoots: ["tests/editor/traces"],
  allowedClasses: ["synthetic-trace"],
  allowedPurposes: ["trace-comparator-calibration"],
  allowedTargets: ["bun", "node"],
};

// Tampering intentionally passes unknown/malformed values through the
// comparator's runtime input boundary. These vectors are never engine runs.
async function pinned(): Promise<{ expected: any; observed: any }> {
  const registry = FixtureRegistry.fromManifest(
    JSON.parse(readFileSync(registryPath, "utf8")),
    policy,
  );
  const source = await createNodeFixtureSource(fileURLToPath(root), policy);
  const result = await resolveFixture(registry, {
    id: "trace-observation-canonical-calibration",
    revision: 1,
    target: process.versions.bun ? "bun" : "node",
  }, source);
  assert.deepEqual(result.inputs.map(input => input.identity.label), ["trace", "observation"]);
  const utf8 = new TextDecoder("utf-8", { fatal: true });
  const [trace, observation] = result.inputs;
  assert.ok(trace && observation);
  const expected = JSON.parse(utf8.decode(trace.bytes));
  const observed = JSON.parse(utf8.decode(observation.bytes));
  for (const value of [expected, observed]) {
    assert.equal(value.traceId, result.identity.id);
    assert.equal(value.fixtureRevision, result.identity.revision);
  }
  return { expected, observed };
}

function step(trace: any, id: string) {
  const value = trace.steps.find((s: any) => s.id === id);
  assert.ok(value, id);
  return value;
}

async function tamper(
  id: string,
  mutate: (step: any, trace: any) => void,
  field: string,
) {
  const { expected, observed } = await pinned();
  mutate(step(observed, id), observed);
  const result = compareTrace(expected, observed);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.stepId, id);
  assert.ok(result.mismatch.field.startsWith(field), serializeTraceResult(result));
  return result;
}

test("pinned valid observation matches with stable semantic records", async () => {
  const { expected, observed } = await pinned();
  const pass = assertTrace(expected, observed);
  assert.equal(pass.status, "Pass");
  assert.equal(pass.records.length, 11);
  const rejection = pass.records.find(record => record.id === "reject-duplicate-after-stage");
  assert.ok(rejection);
  assert.deepEqual(rejection.before, rejection.after);
  assert.deepEqual(rejection.result.acceptedEvents, []);
  assert.equal(rejection.result.refusal?.operationIndex, 1);
  const noChange = pass.records.find(record => record.id === "legal-no-change");
  assert.ok(noChange);
  assert.deepEqual(noChange.before, noChange.after);
  assert.equal(noChange.result.kind, "no-change");
  assert.equal(serializeTraceResult(pass), serializeTraceResult(assertTrace(expected, expected)));
  assert.ok(!serializeTraceResult(pass).includes(fileURLToPath(root)));
});

test("success without the actual text effect is a semantic failure even with new revision", async () => {
  await tamper("typing-insert", value => {
    value.after.document.blocks.P1.text = value.before.document.blocks.P1.text;
    value.after.document.blocks.P1.markRuns = value.before.document.blocks.P1.markRuns;
  }, "after.document.blocks.P1.text");
});

test("reported NoChange cannot substitute for an expected Changed transaction", async () => {
  await tamper("typing-insert", value => {
    value.result = { kind: "no-change", refusal: null, acceptedEvents: [] };
  }, "result.kind");
});

test("dropped selection is located, not silently omitted", async () => {
  await tamper("typing-insert", value => { delete value.after.selection; }, "after.selection");
});

test("rejected work cannot leave partial text, revised snapshot or accepted event", async () => {
  await tamper("reject-duplicate-after-stage", value => {
    value.after.document.blocks.P1.text = "Zé!";
  }, "after.document.blocks.P1.text");
  await tamper("reject-duplicate-after-stage", value => {
    value.after.document.revision = "r999";
  }, "after.document.revision");
  await tamper("reject-duplicate-after-stage", (value, trace) => {
    value.result.acceptedEvents = step(trace, "typing-insert").result.acceptedEvents;
  }, "result.acceptedEvents");
});

test("refusal class, reason and failing operation index remain significant", async () => {
  await tamper("reject-duplicate-after-stage", value => {
    value.result.refusal.class = "schema-mismatch";
  }, "result.refusal.class");
  await tamper("reject-duplicate-after-stage", value => {
    value.result.refusal.reason = "unknown-block-type";
  }, "result.refusal.reason");
  await tamper("reject-duplicate-after-stage", value => {
    value.result.refusal.operationIndex = 0;
  }, "result.refusal.operationIndex");
});

test("tree and accepted-change order cannot be normalized away", async () => {
  await tamper("format-move", value => {
    value.after.document.blocks.G2.childIds.reverse();
  }, "after.document.blocks.G2.childIds");
  await tamper("format-move", value => {
    value.result.acceptedEvents[0].changeKinds.reverse();
  }, "result.acceptedEvents[0].changeKinds");
});

test("canonical mark set order is irrelevant but missing marks or changed boundaries fail", async () => {
  await tamper("format-move", value => {
    value.after.document.blocks.P1.markRuns[0].marks = ["emphasis"];
  }, "after.document.blocks.P1.markRuns[0].marks");
  await tamper("format-move", value => {
    value.after.document.blocks.P1.markRuns[0].endByte = 2;
  }, "after.document.blocks.P1.markRuns[0].endByte");
});

test("Unicode scalar text is compared exactly, not visually or NFC normalized", async () => {
  await tamper("typing-insert", value => {
    value.after.document.blocks.P1.text = "Ae\u0301!";
  }, "after.document.blocks.P1.text");
});

test("original anchor and focus roles and affinity survive normalized range ordering", async () => {
  await tamper("backward-selection", value => {
    const selection = value.after.selection;
    [selection.anchor, selection.focus] = [selection.focus, selection.anchor];
    selection.direction = "forward";
  }, "after.selection.anchor");
  await tamper("typing-insert", value => {
    value.after.selection.anchor.affinity = "before";
  }, "after.selection.anchor.affinity");
});

test("history stack order and deleted-anchor refusal are observable", async () => {
  await tamper("format-move", value => {
    value.after.history.undoGroupIds.reverse();
  }, "after.history.undoGroupIds");
  await tamper("undo-format-move", value => {
    value.after.history.redoGroupIds = [];
  }, "after.history.redoGroupIds");
  await tamper("delete-selected-block", value => {
    value.after.selection = {
      kind: "caret",
      anchor: { documentId: "doc-calibration", revision: "r15", blockId: "P2", byteOffset: 0, affinity: "after" },
    };
  }, "after.selection.kind");
});

test("wrong submitted operation and missing named step do not qualify a replay", async () => {
  await tamper("typing-insert", value => { value.operation.edits[0].text = "?"; }, "operation.edits[0].text");
  const { expected, observed } = await pinned();
  observed.steps.splice(1, 1);
  const result = compareTrace(expected, observed);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.stepId, "typing-insert");
  assert.equal(result.mismatch.field, "id");
});

test("unreviewed platform fields are rejected without echoing unstable paths", async () => {
  const rawPath = "C:\\synthetic-private-checkout\\capture.json";
  const failure = await tamper("typing-insert", value => {
    value.after.platformPath = rawPath;
  }, "after.<unexpected-field>");
  const rendered = serializeTraceResult(failure);
  assert.ok(!rendered.includes(rawPath));
  assert.ok(!rendered.includes("synthetic-private-checkout"));
});

test("invalid authored expectations are rejected rather than blessing false success", async () => {
  const { expected, observed } = await pinned();
  const changed = step(expected, "typing-insert");
  changed.after.document.blocks = structuredClone(changed.before.document.blocks);
  const result = compareTrace(expected, observed);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.code, "invalid-fixture");
  assert.equal(result.mismatch.stepId, "typing-insert");
});

test("assertion failure names first mismatching step and field, not a Boolean", async () => {
  const { expected, observed } = await pinned();
  step(observed, "typing-insert").after.document.blocks.P1.text = "Aé?";
  step(observed, "format-move").after.document.rootChildIds = [];
  assert.throws(() => assertTrace(expected, observed), error => {
    assert.ok(error instanceof TraceAssertionError);
    assert.equal(error.mismatch.stepId, "typing-insert");
    assert.equal(error.mismatch.field, "after.document.blocks.P1.text");
    return true;
  });
});

test("authored trace does not qualify document changes for selection-only intent", async () => {
  const { expected } = await pinned();
  const changed = step(expected, "typing-insert");
  changed.operation = {
    kind: "set-selection", documentId: changed.before.document.documentId,
    lineageId: changed.before.document.lineageId, baseRevision: changed.before.document.revision,
    selection: changed.before.selection,
  };
  const result = compareTrace(expected, expected);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.code, "invalid-fixture");
  assert.equal(result.mismatch.stepId, "typing-insert");
  assert.equal(result.mismatch.field, "operation.kind");
});

test("empty history and NoChange remain distinct, typed authored outcomes", async () => {
  let { expected } = await pinned();
  let first = step(expected, "undo-empty");
  first.operation = {
    kind: "transaction", documentId: first.before.document.documentId,
    lineageId: first.before.document.lineageId, baseRevision: first.before.document.revision,
    intent: { kind: "command", typingRun: null }, edits: [],
  };
  let result = compareTrace(expected, expected);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.stepId, "undo-empty");
  assert.equal(result.mismatch.field, "operation.kind");
  ({ expected } = await pinned());
  first = step(expected, "undo-empty");
  first.result.kind = "no-change";
  result = compareTrace(expected, expected);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.field, "operation.kind");
});

test("authored change without records or impossible refusal index cannot bless a false Pass", async () => {
  let { expected } = await pinned();
  step(expected, "typing-insert").result.acceptedEvents[0].changeKinds = [];
  let result = compareTrace(expected, expected);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.stepId, "typing-insert");
  assert.equal(result.mismatch.field, "result.acceptedEvents[0].changeKinds");
  ({ expected } = await pinned());
  step(expected, "reject-duplicate-after-stage").result.refusal.operationIndex = 99;
  result = compareTrace(expected, expected);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.field, "result.refusal.operationIndex");
});

test("version or fixture revision mismatch and extra records are detected", async () => {
  const { expected, observed } = await pinned();
  observed.fixtureRevision = 3;
  let result = compareTrace(expected, observed);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.field, "fixtureRevision");
  observed.fixtureRevision = 1;
  observed.steps.push(structuredClone(observed.steps[0]));
  result = compareTrace(expected, observed);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.code, "unexpected-step");
  assert.equal(result.mismatch.field, "steps.length");
});

test("matching unsafe, fractional and negative-zero properties never qualify a semantic trace", async () => {
  for (const value of [Number.MAX_SAFE_INTEGER + 1, 1.25, -0, NaN, Infinity, -Infinity]) {
    const { expected } = await pinned();
    for (const step of expected.steps) {
      step.before.document.blocks.H1.properties.level = value;
      step.after.document.blocks.H1.properties.level = value;
    }
    const result = compareTrace(expected, structuredClone(expected));
    assert.equal(result.status, "Fail", "invalid equal property must not Pass");
    if (result.status !== "Fail") throw new Error("false Pass");
    assert.equal(result.mismatch.code, "invalid-fixture");
    assert.match(result.mismatch.field, /properties\.level$/);
  }
});

test("observed tampered numeric value is an invalid record, not a rounded match", async () => {
  for (const value of [Number.MAX_SAFE_INTEGER + 1, 1.25, -0]) {
    const failure = await tamper("typing-insert", step => {
      step.after.document.blocks.H1.properties.level = value;
    }, "after.document.blocks.H1.properties.level");
    assert.equal(failure.mismatch.code, "invalid-record");
  }
});

test("matching property containers deeper than CORE-003 root-inclusive depth fail even if empty", async () => {
  let nested: unknown = [];
  for (let i = 0; i < 31; i++) nested = [nested];
  const { expected } = await pinned();
  for (const step of expected.steps) {
    step.before.document.blocks.H1.properties.nested = nested;
    step.after.document.blocks.H1.properties.nested = nested;
  }
  const result = compareTrace(expected, structuredClone(expected));
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.code, "invalid-fixture");
});

test("negative zero in decoded offsets is not a canonical trace coordinate", async () => {
  const { expected, observed } = await pinned();
  const changed = step(observed, "typing-insert");
  changed.operation.edits[0].startByte = -0;
  const result = compareTrace(expected, observed);
  assert.equal(result.status, "Fail");
  if (result.status !== "Fail") throw new Error("false Pass");
  assert.equal(result.mismatch.code, "invalid-record");
  assert.equal(result.mismatch.field, "operation.edits[0].startByte");
});

test("identical malformed captured mark runs cannot qualify even if expectations agree", async () => {
  const invalidRuns = [
    [{ startByte: 0, endByte: 5, marks: [] }],
    [{ startByte: 2, endByte: 1, marks: ["bold"] }],
    [{ startByte: 1, endByte: 1, marks: ["bold"] }],
    [{ startByte: 0, endByte: 6, marks: ["bold"] }],
    [{ startByte: 0, endByte: 3, marks: ["bold"] }, { startByte: 2, endByte: 5, marks: ["emphasis"] }],
    [{ startByte: 0, endByte: 2, marks: ["bold"] }, { startByte: 2, endByte: 5, marks: ["bold"] }],
    [{ startByte: 0, endByte: 5, marks: ["unreviewed-mark"] }],
  ];
  for (const runs of invalidRuns) {
    const { expected } = await pinned();
    for (const step of expected.steps) {
      step.before.document.blocks.H1.markRuns = runs;
      step.after.document.blocks.H1.markRuns = runs;
    }
    const failure = compareTrace(expected, structuredClone(expected));
    assert.equal(failure.status, "Fail", `invalid capture ${JSON.stringify(runs)}`);
    if (failure.status !== "Fail") throw new Error("false Pass");
    assert.equal(failure.mismatch.code, "invalid-fixture");
    assert.match(failure.mismatch.field, /document\.blocks\.H1\.markRuns/);
  }
});

test("captured mark endpoints cannot split UTF-8 scalars or attach text marks to groups", async () => {
  const { expected, observed } = await pinned();
  step(observed, "format-move").after.document.blocks.P1.markRuns[0].startByte = 2; // inside é
  let failure = compareTrace(expected, observed);
  assert.equal(failure.status, "Fail");
  if (failure.status !== "Fail") throw new Error("false Pass");
  assert.equal(failure.mismatch.code, "invalid-record");
  assert.equal(failure.mismatch.field, "after.document.blocks.P1.markRuns[0].startByte");
  const second = await pinned();
  step(second.observed, "format-move").after.document.blocks.G1.markRuns = [{ startByte: 0, endByte: 1, marks: ["bold"] }];
  failure = compareTrace(second.expected, second.observed);
  assert.equal(failure.status, "Fail");
  if (failure.status !== "Fail") throw new Error("false Pass");
  assert.equal(failure.mismatch.code, "invalid-record");
  assert.equal(failure.mismatch.field, "after.document.blocks.G1.markRuns");
});

test("unexpected structural fields and extra semantic keys are located without echoing their names", async () => {
  const unexpected = "syntheticCredentialLikeLabel99";
  const { expected, observed } = await pinned();
  step(observed, "typing-insert").after[unexpected] = "synthetic-private-value";
  let failure = compareTrace(expected, observed);
  assert.equal(failure.status, "Fail");
  if (failure.status !== "Fail") throw new Error("false Pass");
  assert.equal(failure.mismatch.field, "after.<unexpected-field>");
  assert.ok(!serializeTraceResult(failure).includes(unexpected));
  const second = await pinned();
  step(second.observed, "typing-insert").after.document.blocks.H1.properties[unexpected] = true;
  failure = compareTrace(second.expected, second.observed);
  assert.equal(failure.status, "Fail");
  if (failure.status !== "Fail") throw new Error("false Pass");
  assert.equal(failure.mismatch.field, "after.document.blocks.H1.properties.<unexpected-key>");
  assert.ok(!serializeTraceResult(failure).includes(unexpected));
});
