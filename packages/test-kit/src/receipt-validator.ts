/**
 * Structural admission of independently pinned run-receipt@1 metadata.
 * The host supplies the trusted exact scope, identities and existing fixture
 * registry; candidate receipt fields are never their own authority. This
 * pure test-kit validator does not fetch bytes, execute a trace, validate
 * unseen facts, decide correctness, approve a gate or qualify a release.
 */
import { FixtureAdmissionError, FixtureRegistry, type FixtureInput, type FixtureRecord } from "./fixture-registry.ts";

export type JsonValue = null | boolean | number | string | readonly JsonValue[] | Readonly<{ [key: string]: JsonValue }>;
type JsonObject = Readonly<{ [key: string]: JsonValue }>;
export type RunStatus = "Pass" | "Fail" | "Not run" | "Not applicable";
export type CaptureOutcome = "complete" | "failed" | "refused" | "interrupted" | "blocked" | "excluded";
export type EvidenceClass = "synthetic-checker-control" | "recorded-observation";
export type TargetModality = "decision review" | "native Rust" | "real browser" | "real device" | "simulator/emulator" | "self-host deployment" | "independent consumer/build";
export interface ReceiptSubject {
  readonly kind: "artifact" | "decision";
  readonly id: string;
  readonly sourceRevision: string;
  /** Null only when no candidate bytes exist; never invent an artifact. */
  readonly sha256: string | null;
}
export interface ReceiptTarget {
  readonly id: string;
  readonly modality: TargetModality;
  readonly environmentRef: string;
  readonly buildMode: string;
}
export interface PinnedProcedure {
  readonly id: string;
  readonly revision: number;
  readonly sourceRevision: string;
  readonly locator: string;
  readonly sha256: string;
}
export interface EvidenceRef {
  readonly id: string;
  readonly locator: string;
  readonly byteLength: number;
  readonly sha256: string;
}
export interface PinnedDecision {
  readonly id: string;
  readonly sourceRevision: string;
  readonly locator: string;
  readonly sha256: string;
}
export type ReceiptSource =
  | { readonly kind: "fixture"; readonly registry: FixtureRegistry; readonly id: string; readonly revision: number; readonly registryTarget: string }
  | { readonly kind: "decision"; readonly identity: PinnedDecision };
export interface ReviewedExclusion {
  readonly ref: string;
  readonly issue: string;
  readonly criterion: string;
  readonly targetId: string;
  readonly scopeRevision: string;
  readonly reviewEvidenceRef: string;
}
/** Independently supplied exact expected record context, not read from a
 * receipt. The fixture registry is already admitted under QA-005 policy.
 * Reference metadata is pinned; independent review must still verify bytes,
 * actual observation, correctness, target and authority. */
export interface ReceiptContext {
  readonly issue: string;
  readonly criterion: string;
  readonly evidenceClass: EvidenceClass;
  readonly subject: ReceiptSubject;
  readonly target: ReceiptTarget;
  readonly source: ReceiptSource;
  readonly procedure: PinnedProcedure;
  readonly expected: JsonObject;
  readonly requiredObservationKeys: readonly string[];
  readonly expectedCapture: "complete" | "refused";
  readonly expectedRefusalCode?: string;
  readonly evidenceRefs: readonly EvidenceRef[];
  readonly semanticResultRefs: readonly string[];
  readonly exclusion?: ReviewedExclusion;
}
export interface RunReceiptV1 {
  readonly documentType: "run-receipt";
  readonly schemaVersion: 1;
  readonly recordId: string;
  readonly issue: string;
  readonly criterion: string;
  readonly evidenceClass: EvidenceClass;
  readonly subject: ReceiptSubject;
  readonly target: ReceiptTarget;
  readonly fixtureRef: string | null;
  readonly fixtureInputs: readonly FixtureInput[];
  /** Immutable fixture permission, provenance and expectation identity. */
  readonly fixtureMetadata: Omit<FixtureRecord, "id" | "revision" | "inputs"> | null;
  readonly decisionSource: PinnedDecision | null;
  readonly procedureRef: string;
  readonly procedureIdentity: PinnedProcedure;
  readonly steps: readonly string[];
  readonly expected: JsonObject;
  readonly observed: JsonObject | null;
  readonly captureOutcome: CaptureOutcome;
  readonly status: RunStatus;
  readonly reason: string;
  readonly limitations: string;
  readonly capturedAt: string | null;
  readonly recordedAt: string;
  readonly evidenceRefs: readonly EvidenceRef[];
  readonly semanticResultRefs: readonly string[];
  readonly exclusionRef: string | null;
  readonly supersedes: string | null;
}
export interface CheckedRunReceipt {
  readonly record: RunReceiptV1;
  readonly qualification: "not-established";
}
export type ReceiptErrorCode =
  | "document-type" | "schema-version" | "record-invalid" | "scope-mismatch"
  | "source-mismatch" | "build-digest-mismatch" | "subject-identity-mismatch"
  | "target-identity-mismatch" | "target-modality-mismatch"
  | "unknown-fixture" | "unknown-fixture-revision" | "fixture-target-mismatch"
  | "fixture-identity-mismatch" | "fixture-input-mismatch" | "fixture-digest-mismatch" | "fixture-provenance-mismatch"
  | "decision-identity-mismatch" | "procedure-identity-mismatch" | "procedure-digest-mismatch"
  | "expectation-mismatch" | "evidence-identity-mismatch" | "semantic-reference-mismatch"
  | "invalid-capture-status" | "observation-incomplete" | "invalid-time"
  | "refusal-not-observed" | "exclusion-unreviewed" | "history-changed" | "unknown-superseded-record";
export class ReceiptValidationError extends Error {
  readonly code: ReceiptErrorCode;
  readonly field: string;
  constructor(code: ReceiptErrorCode, field: string) {
    super(code); // bounded validator-owned reason/field, no caller raw data.
    this.name = "ReceiptValidationError";
    this.code = code;
    this.field = field;
  }
}
function refuse(code: ReceiptErrorCode, field: string): never { throw new ReceiptValidationError(code, field); }
const sha = /^[0-9a-f]{64}$/;
const commit = /^[0-9a-f]{40}$/;
const stable = /^[a-zA-Z0-9]+(?:[-._][a-zA-Z0-9]+)*$/;
const reference = /^[a-zA-Z0-9]+(?:[-._][a-zA-Z0-9]+)*(?:@[1-9][0-9]*)?$/;
const segment = /^[a-zA-Z0-9](?:[a-zA-Z0-9._-]*[a-zA-Z0-9])?$/;
const forbiddenField = new Set(["__proto__", "constructor", "prototype"]);
const maxString = 4096;
const maxArray = 128;
const maxKeys = 128;
const maxNodes = 8192;
const maxDepth = 32;

/** Snapshot an unknown input as bounded JSON, preserving scalar content and
 * avoiding getters, cycles, unsafe numbers, and raw keys in errors. Sorted
 * object keys normalize record spelling, not any semantic array or text. */
function snapshot(value: unknown, field: string): JsonValue {
  let nodes = 0;
  const active = new Set<object>();
  function visit(raw: unknown, depth: number): JsonValue {
    if (++nodes > maxNodes || depth > maxDepth) refuse("record-invalid", field);
    if (raw === null || typeof raw === "boolean") return raw;
    if (typeof raw === "string") {
      if (raw.length > maxString || /[\uD800-\uDFFF]/u.test(raw)) refuse("record-invalid", field);
      return raw;
    }
    if (typeof raw === "number") {
      if (!Number.isFinite(raw) || Math.abs(raw) > Number.MAX_SAFE_INTEGER || Object.is(raw, -0)) refuse("record-invalid", field);
      return raw;
    }
    if (typeof raw !== "object" || active.has(raw)) refuse("record-invalid", field);
    active.add(raw);
    try {
      if (Object.getOwnPropertySymbols(raw).length) refuse("record-invalid", field);
      if (Array.isArray(raw)) {
        if (raw.length > maxArray || Object.getOwnPropertyNames(raw).length !== raw.length + 1) refuse("record-invalid", field);
        const result: JsonValue[] = [];
        for (let i = 0; i < raw.length; i++) {
          const d = Object.getOwnPropertyDescriptor(raw, String(i));
          if (!d || !("value" in d) || !d.enumerable) refuse("record-invalid", field);
          result.push(visit(d.value, depth + 1));
        }
        return Object.freeze(result);
      }
      const prototype = Object.getPrototypeOf(raw);
      if (prototype !== Object.prototype && prototype !== null) refuse("record-invalid", field);
      const keys = Object.getOwnPropertyNames(raw).sort();
      if (keys.length > maxKeys) refuse("record-invalid", field);
      const result: Record<string, JsonValue> = {};
      for (const key of keys) {
        if (key.length > 128 || forbiddenField.has(key) || /[\uD800-\uDFFF]/u.test(key)) refuse("record-invalid", field);
        const d = Object.getOwnPropertyDescriptor(raw, key);
        if (!d || !("value" in d) || !d.enumerable) refuse("record-invalid", field);
        Object.defineProperty(result, key, { value: visit(d.value, depth + 1), enumerable: true });
      }
      return Object.freeze(result);
    } finally { active.delete(raw); }
  }
  return visit(value, 0);
}
function object(value: JsonValue | undefined, field: string): JsonObject {
  if (typeof value !== "object" || value === null || Array.isArray(value)) refuse("record-invalid", field);
  return value as JsonObject;
}
function array(value: JsonValue | undefined, field: string): readonly JsonValue[] {
  if (!Array.isArray(value)) refuse("record-invalid", field);
  return value;
}
function fields(value: JsonObject, expected: readonly string[], field: string): void {
  for (const key of expected) {
    if (!Object.hasOwn(value, key)) refuse("record-invalid", field === "receipt" ? key : field + "." + key);
  }
  if (Object.keys(value).length !== expected.length) refuse("record-invalid", field);
}
function text(value: JsonValue | undefined, field: string): string {
  if (typeof value !== "string" || !value.trim()) refuse("record-invalid", field);
  return value;
}
function match(value: JsonValue | undefined, pattern: RegExp, field: string): string {
  const s = text(value, field);
  if (s.length > 128 || !pattern.test(s)) refuse("record-invalid", field);
  return s;
}
function loc(value: JsonValue | undefined, field: string): string {
  const s = text(value, field);
  if (s.length > 512 || !s.split("/").every(p => p !== "." && p !== ".." && segment.test(p))) refuse("record-invalid", field);
  return s;
}
function positive(value: JsonValue | undefined, field: string): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value <= 0) refuse("record-invalid", field);
  return value;
}
function size(value: JsonValue | undefined, field: string): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) refuse("record-invalid", field);
  return value;
}
function equals(actual: JsonValue | undefined, expected: unknown, code: ReceiptErrorCode, field: string): void {
  if (actual === undefined || JSON.stringify(actual) !== JSON.stringify(snapshot(expected, field))) refuse(code, field);
}
function identifiedProcedure(value: JsonValue | undefined, approved: PinnedProcedure): void {
  const field = "procedureIdentity";
  const v = object(value, field);
  fields(v, ["id","revision","sourceRevision","locator","sha256"], field);
  if (match(v.id, stable, field + ".id") !== approved.id ||
      positive(v.revision, field + ".revision") !== approved.revision ||
      match(v.sourceRevision, commit, field + ".sourceRevision") !== approved.sourceRevision ||
      loc(v.locator, field + ".locator") !== approved.locator) refuse("procedure-identity-mismatch", field);
  if (match(v.sha256, sha, field + ".sha256") !== approved.sha256) refuse("procedure-digest-mismatch", field + ".sha256");
}
function fixtureSource(v: JsonObject, approved: ReceiptSource): void {
  if (approved.kind === "decision") {
    if (v.fixtureRef !== null || v.fixtureMetadata !== null || array(v.fixtureInputs,"fixtureInputs").length !== 0) refuse("decision-identity-mismatch", "fixtureRef");
    const decision = object(v.decisionSource, "decisionSource");
    fields(decision, ["id","sourceRevision","locator","sha256"], "decisionSource");
    match(decision.id, stable, "decisionSource.id");
    match(decision.sourceRevision, commit, "decisionSource.sourceRevision");
    match(decision.sha256, sha, "decisionSource.sha256");
    loc(decision.locator, "decisionSource.locator");
    equals(decision, approved.identity, "decision-identity-mismatch", "decisionSource");
    return;
  }
  if (v.decisionSource !== null) refuse("fixture-identity-mismatch","decisionSource");
  const ref = match(v.fixtureRef, reference, "fixtureRef");
  const m = /^([a-z0-9]+(?:-[a-z0-9]+)*)@([1-9][0-9]*)$/.exec(ref);
  if (!m) refuse("fixture-identity-mismatch","fixtureRef");
  const id = m[1]!;
  const rev = Number(m[2]);
  if (!Number.isSafeInteger(rev)) refuse("unknown-fixture-revision","fixtureRef");
  let found;
  try {
    found = approved.registry.lookup({ id, revision: rev, target: approved.registryTarget });
  } catch (error) {
    if (error instanceof FixtureAdmissionError) {
      if (error.code === "unknown-fixture") refuse("unknown-fixture","fixtureRef");
      if (error.code === "unknown-revision") refuse("unknown-fixture-revision","fixtureRef");
      if (error.code === "target-mismatch") refuse("fixture-target-mismatch","fixtureRef");
    }
    return refuse("fixture-identity-mismatch", "fixtureRef");
  }
  if (id !== approved.id || rev !== approved.revision) refuse("fixture-identity-mismatch","fixtureRef");
  // QA-005 reader calibration and QA-007 trace comparator calibration have
  // a deliberately non-product permitted purpose. A caller cannot turn
  // those records into actual editor/device observations by relabeling
  // even the supplied expectation's evidence class.
  if (["fixture-reader-calibration","trace-comparator-calibration"].includes(found.purpose) &&
      v.evidenceClass !== "synthetic-checker-control") refuse("scope-mismatch","evidenceClass");
  // Identical input bytes alone are insufficient when a reviewed usage
  // permission, provenance, generation, expectation or target changes.
  const {id: _id, revision: _revision, inputs: _inputs, ...metadata} = found;
  equals(v.fixtureMetadata,metadata,"fixture-provenance-mismatch","fixtureMetadata");
  const inputs = array(v.fixtureInputs, "fixtureInputs");
  if (inputs.length !== found.inputs.length) refuse("fixture-input-mismatch","fixtureInputs");
  for (let i=0;i<inputs.length;i++) {
    const pin = object(inputs[i], "fixtureInputs");
    fields(pin, ["label","path","byteLength","sha256"], "fixtureInputs");
    const expected = found.inputs[i]!;
    if (match(pin.label, stable, "fixtureInputs.label") !== expected.label ||
        loc(pin.path, "fixtureInputs.path") !== expected.path ||
        size(pin.byteLength, "fixtureInputs.byteLength") !== expected.byteLength) refuse("fixture-input-mismatch","fixtureInputs");
    if (match(pin.sha256,sha,"fixtureInputs.sha256") !== expected.sha256) refuse("fixture-digest-mismatch","fixtureInputs");
  }
}
function evidence(v: JsonObject, approved: ReceiptContext): void {
  const refs = array(v.evidenceRefs,"evidenceRefs");
  const ids = new Set<string>();
  for (const raw of refs) {
    const pin = object(raw,"evidenceRefs");
    fields(pin,["id","locator","byteLength","sha256"],"evidenceRefs");
    const id = match(pin.id,reference,"evidenceRefs.id");
    if (ids.has(id)) refuse("evidence-identity-mismatch","evidenceRefs");
    ids.add(id); loc(pin.locator,"evidenceRefs.locator");size(pin.byteLength,"evidenceRefs.byteLength");match(pin.sha256,sha,"evidenceRefs.sha256");
  }
  equals(refs,approved.evidenceRefs,"evidence-identity-mismatch","evidenceRefs");
  const joins = array(v.semanticResultRefs,"semanticResultRefs");
  const unique = new Set(joins.map(j=>match(j,reference,"semanticResultRefs")));
  if (unique.size !== joins.length) refuse("semantic-reference-mismatch","semanticResultRefs");
  equals(joins,approved.semanticResultRefs,"semantic-reference-mismatch","semanticResultRefs");
}
function utc(value: JsonValue | undefined, field: string): number {
  if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{3})?Z$/.test(value)) refuse("invalid-time",field);
  const epoch = Date.parse(value);
  const canonical = value.length === 20 ? value.slice(0,-1) + ".000Z" : value;
  if (!Number.isFinite(epoch) || new Date(epoch).toISOString() !== canonical) refuse("invalid-time",field);
  return epoch;
}
function completeObservation(v: JsonObject, approved: ReceiptContext): JsonObject {
  if (v.observed === null) refuse("observation-incomplete","observed");
  const observed = object(v.observed,"observed");
  if (array(v.evidenceRefs,"evidenceRefs").length === 0) refuse("observation-incomplete","evidenceRefs");
  if (approved.requiredObservationKeys.length > maxKeys) refuse("record-invalid","observationPolicy");
  for (const key of approved.requiredObservationKeys) {
    // The key comes from the separately reviewed host expectation, never
    // from an untrusted extra input property or raw observation value.
    if (typeof key !== "string" || key.length > 128 || !stable.test(key) || forbiddenField.has(key)) refuse("record-invalid","observationPolicy");
    if (!Object.hasOwn(observed,key)) refuse("observation-incomplete","observed."+key);
  }
  return observed;
}
function capture(v: JsonObject, approved: ReceiptContext): void {
  const status = v.status;
  const outcome = v.captureOutcome;
  const observed = outcome === "complete" || outcome === "failed" || outcome === "refused";
  const interrupted = outcome === "interrupted";
  const excluded = outcome === "excluded";
  const valid =
    (outcome === "complete" && status === "Pass") ||
    (outcome === "failed" && status === "Fail") ||
    (outcome === "refused" && (status === "Pass" || status === "Fail")) ||
    ((outcome === "blocked" || interrupted) && status === "Not run") ||
    (excluded && status === "Not applicable");
  if (!valid) refuse("invalid-capture-status","status");
  const recorded = utc(v.recordedAt,"recordedAt");
  if (observed || interrupted) {
    const captured = utc(v.capturedAt,"capturedAt");
    if (captured > recorded) refuse("invalid-time","recordedAt");
    if (approved.subject.sha256 === null) refuse("invalid-capture-status","subject.sha256");
  } else {
    // Missing prerequisite or reviewed exclusion is not an observation.
    if (v.observed !== null) refuse("invalid-capture-status","observed");
    if (v.capturedAt !== null) refuse("invalid-capture-status","capturedAt");
    if (array(v.semanticResultRefs,"semanticResultRefs").length !== 0) refuse("invalid-capture-status","semanticResultRefs");
  }
  if (excluded) {
    const decision = approved.exclusion;
    if (!decision || v.exclusionRef !== decision.ref ||
        decision.issue !== approved.issue || decision.criterion !== approved.criterion ||
        decision.targetId !== approved.target.id ||
        !commit.test(decision.scopeRevision) || !reference.test(decision.reviewEvidenceRef)) refuse("exclusion-unreviewed","exclusionRef");
  } else if (v.exclusionRef !== null) refuse("exclusion-unreviewed","exclusionRef");
  if (array(v.steps,"steps").length === 0) refuse("observation-incomplete","steps");
  if (observed) {
    const data = completeObservation(v,approved);
    if (status === "Pass") {
      if (outcome !== approved.expectedCapture) refuse("refusal-not-observed","captureOutcome");
      if (outcome === "refused") {
        if (!approved.expectedRefusalCode || data.refusalCode !== approved.expectedRefusalCode) refuse("refusal-not-observed","observed.refusalCode");
        if (data.stateUnchanged !== true) refuse("refusal-not-observed","observed.stateUnchanged");
      }
    }
  } else if (interrupted && v.observed !== null) {
    // Partial observations are retained only as an explicitly nonpassing
    // capture. Their identity must still be attributable.
    if (array(v.evidenceRefs,"evidenceRefs").length === 0) refuse("observation-incomplete","evidenceRefs");
  }
}
const receiptFields = [
  "documentType","schemaVersion","recordId","issue","criterion","evidenceClass","subject","target",
  "fixtureRef","fixtureInputs","fixtureMetadata","decisionSource","procedureRef","procedureIdentity","steps","expected","observed",
  "captureOutcome","status","reason","limitations","capturedAt","recordedAt","evidenceRefs","semanticResultRefs",
  "exclusionRef","supersedes",
] as const;
const modalities = new Set<string>(["decision review","native Rust","real browser","real device","simulator/emulator","self-host deployment","independent consumer/build"]);

/** Validate a full immutable record against separately scoped matching
 * identities. Neither fixture/evidence identities nor a structural valid
 * Pass are attestation of execution, correctness or gate eligibility. */
export function validateRunReceipt(raw: unknown, approved: ReceiptContext): CheckedRunReceipt {
  const v = object(snapshot(raw,"receipt"),"receipt");
  if (v.documentType !== "run-receipt") refuse("document-type","documentType");
  if (v.schemaVersion !== 1) refuse("schema-version","schemaVersion");
  fields(v,receiptFields,"receipt");
  match(v.recordId,stable,"recordId");
  if (match(v.issue,stable,"issue") !== approved.issue || match(v.criterion,stable,"criterion") !== approved.criterion ||
      (v.evidenceClass !== "synthetic-checker-control" && v.evidenceClass !== "recorded-observation") ||
      v.evidenceClass !== approved.evidenceClass) refuse("scope-mismatch","receipt");
  const subject = object(v.subject,"subject");
  fields(subject,["kind","id","sourceRevision","sha256"],"subject");
  if ((subject.kind !== "artifact" && subject.kind !== "decision") || subject.kind !== approved.subject.kind ||
      match(subject.id,stable,"subject.id") !== approved.subject.id) refuse("subject-identity-mismatch","subject");
  if (match(subject.sourceRevision,commit,"subject.sourceRevision") !== approved.subject.sourceRevision) refuse("source-mismatch","subject.sourceRevision");
  if ((subject.sha256 === null ? null : match(subject.sha256,sha,"subject.sha256")) !== approved.subject.sha256) refuse("build-digest-mismatch","subject.sha256");
  const target = object(v.target,"target");
  fields(target,["id","modality","environmentRef","buildMode"],"target");
  if (!modalities.has(text(target.modality,"target.modality")) || target.modality !== approved.target.modality) refuse("target-modality-mismatch","target.modality");
  if ((approved.source.kind === "decision" || subject.kind === "decision") &&
      target.modality !== "decision review") refuse("target-modality-mismatch","target.modality");
  for (const key of ["id","environmentRef","buildMode"] as const) {
    if (match(target[key],reference,"target."+key) !== approved.target[key]) refuse("target-identity-mismatch","target."+key);
  }
  fixtureSource(v,approved.source);
  if (match(v.procedureRef,reference,"procedureRef") !== approved.procedure.id + "@" + approved.procedure.revision) refuse("procedure-identity-mismatch","procedureRef");
  identifiedProcedure(v.procedureIdentity,approved.procedure);
  equals(object(v.expected,"expected"),approved.expected,"expectation-mismatch","expected");
  if (v.observed !== null) object(v.observed,"observed");
  array(v.steps,"steps").forEach(s=>text(s,"steps"));
  text(v.reason,"reason");text(v.limitations,"limitations");text(v.recordedAt,"recordedAt");
  if (v.capturedAt !== null) text(v.capturedAt,"capturedAt");
  if (v.exclusionRef !== null) match(v.exclusionRef,reference,"exclusionRef");
  if (v.supersedes !== null) match(v.supersedes,stable,"supersedes");
  if (!["Pass","Fail","Not run","Not applicable"].includes(text(v.status,"status")) ||
      !["complete","failed","refused","interrupted","blocked","excluded"].includes(text(v.captureOutcome,"captureOutcome"))) refuse("invalid-capture-status","status");
  evidence(v,approved);
  capture(v,approved);
  return Object.freeze({record: v as unknown as RunReceiptV1,qualification:"not-established"});
}

/** Small in-memory append-only record collection. It is not a persistent
 * evidence service, independent review, or newest-result-wins gate.
 * Exact re-submissions are idempotent. Corrections preserve the old
 * immutable result and use a new record ID and explicit supersedes link. */
export class ReceiptLedger {
  #entries = new Map<string, CheckedRunReceipt>();
  add(raw: unknown, approved: ReceiptContext): CheckedRunReceipt {
    const checked = validateRunReceipt(raw,approved);
    const id = checked.record.recordId;
    const previous = this.#entries.get(id);
    if (previous) {
      if (JSON.stringify(previous.record) !== JSON.stringify(checked.record)) refuse("history-changed","recordId");
      return previous;
    }
    if (checked.record.supersedes !== null) {
      const old = this.#entries.get(checked.record.supersedes);
      if (!old) refuse("unknown-superseded-record","supersedes");
      // A correction can pin a different source/build or procedure, but
      // must not imply replacing another criterion or target's result.
      if (old.record.issue !== checked.record.issue || old.record.criterion !== checked.record.criterion ||
          old.record.target.id !== checked.record.target.id ||
          old.record.target.modality !== checked.record.target.modality) refuse("history-changed","supersedes");
    }
    this.#entries.set(id,checked);
    return checked;
  }
  get(id: string): CheckedRunReceipt | undefined { return this.#entries.get(id); }
  records(): readonly CheckedRunReceipt[] { return Object.freeze([...this.#entries.values()]); }
}
