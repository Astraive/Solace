import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { FixtureRegistry } from "../../packages/test-kit/src/fixture-registry.ts";
import {
  ReceiptValidationError,
  ReceiptLedger,
  validateRunReceipt,
  type ReceiptContext,
  type ReceiptErrorCode,
} from "../../packages/test-kit/src/receipt-validator.ts";

// These are original synthetic checker controls, not observations of a
// product build, browser, physical phone, or actual editor transaction.
const parse = (url: URL): unknown => JSON.parse(readFileSync(url, "utf8"));
const root = new URL("../../", import.meta.url);
const registry = FixtureRegistry.fromManifest(parse(new URL("tests/editor/traces/registry.json", root)), {
  allowedClasses: ["synthetic-trace"],
  allowedPurposes: ["trace-comparator-calibration"],
  allowedRoots: ["tests/editor/traces"],
  allowedTargets: ["bun", "node"],
});
const fixtureId = "trace-observation-canonical-calibration";
const fixture = registry.lookup({ id: fixtureId, revision: 1, target: "bun" });
const syntheticCommit = "1".repeat(40);
const hash = (relative: string): string => createHash("sha256").update(readFileSync(new URL(relative, root))).digest("hex");
const procedurePath = "packages/test-kit/src/trace-assertions.ts";
const observation = fixture.inputs[1]!;
const context: ReceiptContext = {
  issue: "QA-009",
  criterion: "receipt-admission-calibration",
  evidenceClass: "synthetic-checker-control",
  subject: { kind: "artifact", id: "synthetic-calibration-candidate", sourceRevision: syntheticCommit, sha256: fixture.inputs[0]!.sha256 },
  target: { id: "hypothetical-browser-a", modality: "real browser", environmentRef: "synthetic-browser-config@1", buildMode: "release" },
  source: { kind: "fixture", registry, id: fixtureId, revision: 1, registryTarget: "bun" },
  procedure: { id: "synthetic-trace-procedure", revision: 1, sourceRevision: syntheticCommit, locator: procedurePath, sha256: hash(procedurePath) },
  expected: { text: "AB", documentRevision: 1 },
  requiredObservationKeys: ["text", "documentRevision"],
  expectedCapture: "complete",
  evidenceRefs: [{ id: "synthetic-observation@1", locator: observation.path, byteLength: observation.byteLength, sha256: observation.sha256 }],
  semanticResultRefs: ["synthetic-semantic-result"],
};

function receipt(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    documentType: "run-receipt", schemaVersion: 1, recordId: "synthetic-receipt-a", issue: context.issue,
    criterion: context.criterion, evidenceClass: context.evidenceClass,
    subject: { ...context.subject }, target: { ...context.target },
    fixtureRef: fixtureId + "@1", fixtureInputs: fixture.inputs.map(input => ({ ...input })), fixtureMetadata: fixtureMetadata(), decisionSource: null,
    procedureRef: context.procedure.id + "@1", procedureIdentity: { ...context.procedure },
    steps: ["Inspect the synthetic expected trace and matching hypothetical observation."],
    expected: { ...context.expected }, observed: { text: "AB", documentRevision: 1 },
    captureOutcome: "complete", status: "Pass", reason: "A synthetic lexical checker calibration.",
    limitations: "No product execution, real target, or independent gate approval.",
    capturedAt: "2026-12-28T10:00:00Z", recordedAt: "2026-12-28T10:01:00Z",
    evidenceRefs: context.evidenceRefs.map(ref => ({ ...ref })),
    semanticResultRefs: [...context.semanticResultRefs], exclusionRef: null, supersedes: null,
    ...overrides,
  };
}
function rejects(raw: unknown, expected: ReceiptErrorCode, field: string, approved = context) {
  assert.throws(() => validateRunReceipt(raw, approved),
    (e: unknown) => e instanceof ReceiptValidationError && e.code === expected && e.field === field);
}

test("exact synthetic run-receipt preserves Pass and complete Fail without qualification", () => {
  const raw = receipt();
  const checked = validateRunReceipt(raw, context);
  assert.equal(checked.record.status, "Pass");
  assert.equal(checked.record.evidenceClass, "synthetic-checker-control");
  assert.equal(checked.qualification, "not-established");
  assert.ok(Object.isFrozen(checked.record) && Object.isFrozen(checked.record.target));
  assert.ok(Object.isFrozen(checked.record.observed));
  const failed = validateRunReceipt(receipt({
    recordId: "synthetic-failure", status: "Fail", captureOutcome: "failed",
    observed: { text: "AX", documentRevision: 1 },
    reason: "The synthetic observed text conflicts.",
  }), context);
  assert.equal(failed.record.status, "Fail");
  assert.equal(failed.qualification, "not-established");
  assert.equal(failed.record.captureOutcome, "failed");
  assert.deepEqual(failed.record.observed, { text: "AX", documentRevision: 1 });
});

test("wrong type and unknown schema revision refuse instead of coercing", () => {
  rejects(receipt({ documentType: "gate-decision" }), "document-type", "documentType");
  rejects(receipt({ schemaVersion: 2 }), "schema-version", "schemaVersion");
});

test("wrong source/build and stale fixture bytes get distinct bounded reasons", () => {
  rejects(receipt({ subject: { ...context.subject, sourceRevision: "2".repeat(40) } }), "source-mismatch", "subject.sourceRevision");
  rejects(receipt({ subject: { ...context.subject, sha256: "b".repeat(64) } }), "build-digest-mismatch", "subject.sha256");
  rejects(receipt({ fixtureRef: fixtureId + "@2" }), "unknown-fixture-revision", "fixtureRef");
  rejects(receipt({ fixtureInputs: fixture.inputs.map((input, i) => i === 0 ? { ...input, sha256: "b".repeat(64) } : input) }), "fixture-digest-mismatch", "fixtureInputs");
});

test("procedure identity and simulator substitution do not match a real-target pin", () => {
  rejects(receipt({ procedureRef: context.procedure.id + "@2" }), "procedure-identity-mismatch", "procedureRef");
  rejects(receipt({ procedureIdentity: { ...context.procedure, sha256: "c".repeat(64) } }), "procedure-digest-mismatch", "procedureIdentity.sha256");
  rejects(receipt({ target: { ...context.target, modality: "simulator/emulator" } }), "target-modality-mismatch", "target.modality");
  rejects(receipt({ target: { ...context.target, environmentRef: "other-config@1" } }), "target-identity-mismatch", "target.environmentRef");
});

test("interrupted or failed trace cannot be labeled Pass", () => {
  rejects(receipt({ captureOutcome: "interrupted" }), "invalid-capture-status", "status");
  rejects(receipt({ captureOutcome: "failed" }), "invalid-capture-status", "status");
  const partial = validateRunReceipt(receipt({
    captureOutcome: "interrupted", status: "Not run", observed: { text: "A" },
    reason: "Synthetic capture interrupted before final checkpoint.",
  }), context);
  assert.equal(partial.record.status, "Not run");
  assert.equal(partial.record.captureOutcome, "interrupted");
  assert.deepEqual(partial.record.observed, { text: "A" });
});

test("complete receipt requires actual observation fields, nonempty limitations and evidence", () => {
  rejects(receipt({ observed: { text: "AB" } }), "observation-incomplete", "observed.documentRevision");
  rejects(receipt({ observed: null }), "observation-incomplete", "observed");
  rejects(receipt({ limitations: "" }), "record-invalid", "limitations");
  const missing = receipt();
  delete missing.limitations;
  rejects(missing, "record-invalid", "limitations");
  const noEvidence = { ...context, evidenceRefs: [] };
  rejects(receipt({ evidenceRefs: [] }), "observation-incomplete", "evidenceRefs", noEvidence);
});

test("only a captured intended refusal and unchanged state may support a recorded negative Pass", () => {
  rejects(receipt({ captureOutcome: "refused" }), "refusal-not-observed", "captureOutcome");
  const refusalContext: ReceiptContext = {
    ...context, expectedCapture: "refused", expectedRefusalCode: "invalid-range",
    requiredObservationKeys: ["refusalCode", "stateUnchanged"],
    expected: { refusalCode: "invalid-range", stateUnchanged: true },
  };
  const raw = receipt({
    captureOutcome: "refused", expected: refusalContext.expected,
    observed: { refusalCode: "invalid-range", stateUnchanged: true },
    reason: "Synthetic expected refusal and unchanged state captured.",
  });
  const valid = validateRunReceipt(raw, refusalContext);
  assert.equal(valid.record.status, "Pass");
  assert.equal(valid.qualification, "not-established");
  rejects({ ...raw, observed: { refusalCode: "other", stateUnchanged: true } }, "refusal-not-observed", "observed.refusalCode", refusalContext);
  rejects({ ...raw, observed: { refusalCode: "invalid-range", stateUnchanged: false } }, "refusal-not-observed", "observed.stateUnchanged", refusalContext);
  rejects({ ...raw, captureOutcome: "complete" }, "refusal-not-observed", "captureOutcome", refusalContext);
  const conflicting = validateRunReceipt({
    ...raw, status: "Fail", observed: { refusalCode: "invalid-range", stateUnchanged: false },
  }, refusalContext);
  assert.equal(conflicting.record.status, "Fail");
});

test("blocked receipt carries no fabricated observation, capture or artifact", () => {
  const blockedContext: ReceiptContext = {
    ...context, subject: { ...context.subject, sha256: null }, evidenceRefs: [], semanticResultRefs: [],
  };
  const blocked = receipt({
    status: "Not run", captureOutcome: "blocked", subject: blockedContext.subject,
    observed: null, capturedAt: null, evidenceRefs: [], semanticResultRefs: [],
    reason: "Synthetic candidate artifact unavailable.",
  });
  assert.equal(validateRunReceipt(blocked, blockedContext).record.status, "Not run");
  rejects({ ...blocked, observed: { text: "AB" } }, "invalid-capture-status", "observed", blockedContext);
  rejects({ ...blocked, capturedAt: "2026-12-28T10:00:00Z" }, "invalid-capture-status", "capturedAt", blockedContext);
  rejects({ ...blocked, status: "Pass" }, "invalid-capture-status", "status", blockedContext);
});

test("Not applicable requires exact separately reviewed exclusion rather than missing target", () => {
  const noCapture: ReceiptContext = { ...context, evidenceRefs: [], semanticResultRefs: [] };
  const excluded = receipt({
    status: "Not applicable", captureOutcome: "excluded", observed: null,
    capturedAt: null, evidenceRefs: [], semanticResultRefs: [],
    exclusionRef: "synthetic-exclusion@1", reason: "Synthetic scope exclusion.",
  });
  rejects(excluded, "exclusion-unreviewed", "exclusionRef", noCapture);
  const approved: ReceiptContext = { ...noCapture, exclusion: {
    ref: "synthetic-exclusion@1", issue: context.issue, criterion: context.criterion,
    targetId: context.target.id, scopeRevision: syntheticCommit, reviewEvidenceRef: "synthetic-reviewed-scope@1",
  } };
  assert.equal(validateRunReceipt(excluded, approved).record.status, "Not applicable");
  rejects({ ...excluded, exclusionRef: "some-other-exclusion@1" }, "exclusion-unreviewed", "exclusionRef", approved);
  rejects(excluded, "exclusion-unreviewed", "exclusionRef", { ...approved, exclusion: { ...approved.exclusion!, targetId: "other-target" } });
});

test("UTC capture and record times must be explicit, valid and ordered where observed", () => {
  rejects(receipt({ capturedAt: null }), "invalid-time", "capturedAt");
  rejects(receipt({ capturedAt: "2026-02-30T10:00:00Z" }), "invalid-time", "capturedAt");
  rejects(receipt({ recordedAt: "2026-12-28T10:00:01+01:00" }), "invalid-time", "recordedAt");
  rejects(receipt({ recordedAt: "2026-12-28T09:00:00Z" }), "invalid-time", "recordedAt");
});

test("pinned procedure/fixture/evidence/scope reference data cannot be silently substituted", () => {
  rejects(receipt({ evidenceRefs: [{ ...context.evidenceRefs[0], sha256: "d".repeat(64) }] }), "evidence-identity-mismatch", "evidenceRefs");
  rejects(receipt({ semanticResultRefs: ["unknown-result"] }), "semantic-reference-mismatch", "semanticResultRefs");
  rejects(receipt({ expected: { text: "different", documentRevision: 1 } }), "expectation-mismatch", "expected");
  rejects(receipt({ evidenceClass: "recorded-observation" }), "scope-mismatch", "receipt");
});

test("comparator calibration provenance cannot be promoted by labeling a record observed", () => {
  const fictitious: ReceiptContext = { ...context, evidenceClass: "recorded-observation" };
  rejects(receipt({ evidenceClass: "recorded-observation" }), "scope-mismatch", "evidenceClass", fictitious);
});

test("pinned decision review receipt is distinct from runtime artifact receipt", () => {
  const decision = {
    id: "synthetic-design-decision", sourceRevision: syntheticCommit,
    locator: "docs/quality/evidence-schema.md", sha256: hash("docs/quality/evidence-schema.md"),
  };
  const decisionContext: ReceiptContext = {
    ...context, subject: { kind: "decision", id: decision.id, sourceRevision: decision.sourceRevision, sha256: decision.sha256 },
    target: { id: "synthetic-decision-review", modality: "decision review", environmentRef: "review-context@1", buildMode: "design" },
    source: { kind: "decision", identity: decision },
  };
  const raw = receipt({ subject: decisionContext.subject, target: decisionContext.target,
    fixtureRef: null, fixtureInputs: [], fixtureMetadata: null, decisionSource: decision,
  });
  const v = validateRunReceipt(raw, decisionContext);
  assert.equal(v.record.target.modality, "decision review");
  assert.equal(v.record.fixtureRef, null);
  assert.equal(v.qualification, "not-established");
  rejects({ ...raw, decisionSource: { ...decision, sha256: "b".repeat(64) } }, "decision-identity-mismatch", "decisionSource", decisionContext);
  const forgedContext: ReceiptContext = { ...decisionContext, target: context.target };
  rejects({ ...raw, target: context.target }, "target-modality-mismatch", "target.modality", forgedContext);
});

test("immutable ledger stores Fail; altered same ID cannot turn into Pass", () => {
  const ledger = new ReceiptLedger();
  const raw = receipt({
    status: "Fail", captureOutcome: "failed", observed: { text: "AX", documentRevision: 1 },
  });
  const historical = ledger.add(raw, context);
  assert.equal(historical.record.status, "Fail");
  assert.equal(ledger.get("synthetic-receipt-a")?.record.status, "Fail");
  // The exact re-submission is idempotent; altering caller objects is not.
  assert.equal(ledger.add(raw, context), historical);
  (raw.observed as {text: string}).text = "changed later";
  assert.deepEqual(historical.record.observed, { text: "AX", documentRevision: 1 });
  assert.throws(() => ledger.add(receipt(), context), (e: unknown) =>
    e instanceof ReceiptValidationError && e.code === "history-changed" && e.field === "recordId");
  const rerun = ledger.add(receipt({
    recordId: "synthetic-rerun-b", supersedes: "synthetic-receipt-a",
  }), context);
  assert.equal(rerun.record.status, "Pass");
  assert.equal(rerun.qualification, "not-established");
  assert.deepEqual(ledger.records().map(r=>r.record.status), ["Fail","Pass"]);
  assert.ok(Object.isFrozen(ledger.records()) && Object.isFrozen(ledger.get("synthetic-receipt-a")!.record));
  assert.throws(() => ledger.add(receipt({ recordId: "synthetic-unknown-rerun", supersedes: "unknown" }), context), (e: unknown) =>
    e instanceof ReceiptValidationError && e.code === "unknown-superseded-record" && e.field === "supersedes");
});

test("malformed JSON shape is refused without invoking getters or exposing input content", () => {
  let accessed = false;
  const raw = receipt();
  Object.defineProperty(raw, "observed", { get() { accessed=true; return { private: "private-value" }; }, enumerable: true });
  rejects(raw, "record-invalid", "receipt");
  assert.equal(accessed, false);
  rejects(receipt({ observed: { text: "AB", documentRevision: Number.MAX_SAFE_INTEGER + 1 } }), "record-invalid", "receipt");
  rejects(receipt({ observed: { text: "AB", documentRevision: -0 } }), "record-invalid", "receipt");
  rejects(receipt({ observed: JSON.parse('{"__proto__":{"secret":"never echo"}}') }), "record-invalid", "receipt");
});

function fixtureMetadata() {
  const { id: _id, revision: _revision, inputs: _inputs, ...metadata } = fixture;
  return metadata;
}

test("fixture provenance/permission/expectation pin is distinct from identical input bytes", () => {
  const metadata = fixtureMetadata();
  const raw = receipt({ fixtureMetadata: metadata });
  const valid = validateRunReceipt(raw, context);
  assert.equal(valid.record.status, "Pass");
  rejects({ ...raw, fixtureMetadata: {
    ...metadata, provenance: { ...metadata.provenance, permissionRef: "changed-synthetic-permission" },
  } }, "fixture-provenance-mismatch", "fixtureMetadata");
  rejects({ ...raw, fixtureMetadata: {
    ...metadata, expectation: { ...metadata.expectation, limitation: "removed limitation" },
  } }, "fixture-provenance-mismatch", "fixtureMetadata");
});
