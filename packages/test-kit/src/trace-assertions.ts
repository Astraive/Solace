/**
 * Test-only semantic observation comparison. This module never applies an
 * operation, maps a selection, computes history, or substitutes an editor.
 * A runner captures these explicit observations from its production boundary.
 */
export type JsonValue = null | boolean | number | string | readonly JsonValue[] | { readonly [key: string]: JsonValue };
export type TraceRefusalClass =
  | "stale-revision" | "malformed-data" | "schema-mismatch"
  | "invalid-target" | "invalid-range" | "quota-rejected";

export interface TraceAnchor {
  readonly documentId: string;
  readonly revision: string;
  readonly blockId: string;
  readonly byteOffset: number;
  readonly affinity: "before" | "after";
}
export type TraceSelection =
  | { readonly kind: "absent"; readonly revision: string }
  | { readonly kind: "unresolved"; readonly revision: string; readonly reason: string; readonly endpoints: readonly ("anchor" | "focus")[] }
  | { readonly kind: "caret"; readonly anchor: TraceAnchor }
  | { readonly kind: "range"; readonly anchor: TraceAnchor; readonly focus: TraceAnchor; readonly direction: "forward" | "backward" | "collapsed"; readonly normalized: { readonly start: TraceAnchor; readonly end: TraceAnchor } };

export interface TraceMarkRun {
  readonly startByte: number;
  readonly endByte: number;
  readonly marks: readonly string[];
}
export interface TraceBlock {
  readonly id: string;
  readonly type: string;
  readonly properties: Readonly<Record<string, JsonValue>>;
  readonly childIds: readonly string[];
  readonly text: string | null;
  readonly markRuns: readonly TraceMarkRun[];
}
export interface TraceDocument {
  readonly documentId: string;
  readonly lineageId: string;
  readonly revision: string;
  readonly rootChildIds: readonly string[];
  readonly blocks: Readonly<Record<string, TraceBlock>>;
}
export interface TraceHistory {
  readonly undoGroupIds: readonly string[];
  readonly redoGroupIds: readonly string[];
  readonly openTypingRun: string | null;
  readonly barrier: string | null;
}
export interface TraceState {
  readonly document: TraceDocument;
  readonly selection: TraceSelection;
  readonly history: TraceHistory;
}

export type TraceEdit =
  | { readonly kind: "insert"; readonly parentId: string | null; readonly index: number; readonly block: TraceBlock }
  | { readonly kind: "move"; readonly blockId: string; readonly parentId: string | null; readonly index: number }
  | { readonly kind: "delete"; readonly blockId: string }
  | { readonly kind: "replace-text"; readonly blockId: string; readonly startByte: number; readonly endByte: number; readonly text: string }
  | { readonly kind: "set-mark"; readonly blockId: string; readonly startByte: number; readonly endByte: number; readonly mark: string; readonly active: boolean }
  | { readonly kind: "set-properties"; readonly blockId: string; readonly properties: Readonly<Record<string, JsonValue>> };

interface TraceOperationContext {
  readonly documentId: string;
  readonly lineageId: string;
  readonly baseRevision: string;
}
export type TraceOperation =
  | (TraceOperationContext & { readonly kind: "transaction"; readonly intent: { readonly kind: "typing" | "command" | "composition"; readonly typingRun: string | null }; readonly edits: readonly TraceEdit[] })
  | (TraceOperationContext & { readonly kind: "undo" | "redo" })
  | (TraceOperationContext & { readonly kind: "set-selection"; readonly selection: TraceSelection });

export interface TraceRefusal {
  readonly class: TraceRefusalClass;
  readonly reason: string;
  readonly profile: string;
  readonly operationIndex: number | null;
  readonly quota: { readonly limitId: string; readonly maximum: number } | null;
}
export interface TraceAcceptedEvent {
  readonly kind: "document-changed";
  readonly documentId: string;
  readonly lineageId: string;
  readonly baseRevision: string;
  readonly revision: string;
  readonly affectedBlockIds: readonly string[];
  readonly rootListChanged: boolean;
  readonly changeKinds: readonly ("insert" | "move" | "delete" | "text-splice" | "mark-runs" | "properties")[];
}
export interface TraceResult {
  readonly kind: "changed" | "no-change" | "rejected" | "empty-history" | "selection-only";
  readonly refusal: TraceRefusal | null;
  readonly acceptedEvents: readonly TraceAcceptedEvent[];
}
export interface TraceRecord {
  readonly id: string;
  readonly operation: TraceOperation;
  readonly before: TraceState;
  readonly result: TraceResult;
  readonly after: TraceState;
}
export interface TraceIdentity {
  readonly traceVersion: 1;
  readonly traceId: string;
  readonly fixtureRevision: number;
  readonly validationProfile: string;
  readonly segmentationProfile: string;
}
export interface TraceDefinition extends TraceIdentity {
  readonly steps: readonly TraceRecord[];
}
export interface TraceMismatch {
  readonly stepId: string | null;
  readonly stepIndex: number | null;
  readonly field: string;
  readonly code: "invalid-fixture" | "invalid-record" | "missing-field" | "unexpected-field" | "value-mismatch" | "missing-step" | "unexpected-step";
}
export interface TracePass {
  readonly status: "Pass";
  readonly identity: TraceIdentity;
  readonly records: readonly TraceRecord[];
}
export interface TraceFail {
  readonly status: "Fail";
  readonly identity: TraceIdentity | null;
  readonly records: readonly TraceRecord[];
  readonly mismatch: TraceMismatch;
}
export type TraceComparison = TracePass | TraceFail;

export class TraceAssertionError extends Error {
  readonly mismatch: TraceMismatch;
  constructor(mismatch: TraceMismatch) {
    super(`Trace assertion failed at ${mismatch.stepId ?? "trace header"}: ${mismatch.field} (${mismatch.code})`);
    this.name = "TraceAssertionError";
    this.mismatch = mismatch;
  }
}

type FieldCode = TraceMismatch["code"];
class InvalidField extends Error {
  readonly field: string;
  readonly code: FieldCode;
  constructor(field: string, code: FieldCode = "invalid-record") {
    super(code);
    this.field = field;
    this.code = code;
  }
}
const labelPattern = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$/;
const fieldPattern = /^[A-Za-z0-9_-][A-Za-z0-9_.:-]{0,127}$/;
const maxSteps = 1024;
function invalid(path: string, code?: FieldCode): never {
  throw new InvalidField(path, code);
}
function field(path: string, key: string): string {
  // Do not expose a caller-supplied path, text, or credential as a field name.
  const label = fieldPattern.test(key) ? key : "<invalid-key>";
  return path ? `${path}.${label}` : label;
}
function index(path: string, i: number): string {
  return `${path}[${i}]`;
}

function object(raw: unknown, path: string): Record<string, unknown> {
  if (raw === null || typeof raw !== "object" || Array.isArray(raw)) invalid(path);
  if (![Object.prototype, null].includes(Object.getPrototypeOf(raw))) invalid(path);
  if (!Object.values(Object.getOwnPropertyDescriptors(raw)).every(d => "value" in d)) invalid(path);
  return raw as Record<string, unknown>;
}
function exact(raw: unknown, path: string, keys: readonly string[]): Record<string, unknown> {
  const value = object(raw, path);
  for (const key of keys) if (!Object.hasOwn(value, key)) invalid(field(path, key), "missing-field");
  for (const key of Object.keys(value).sort()) if (!keys.includes(key)) invalid(path ? `${path}.<unexpected-field>` : "<unexpected-field>", "unexpected-field");
  return value;
}
function list(raw: unknown, path: string, limit = 100_000): readonly unknown[] {
  if (!Array.isArray(raw) || raw.length > limit) invalid(path);
  return raw;
}
function label(raw: unknown, path: string): string {
  if (typeof raw !== "string" || !labelPattern.test(raw)) invalid(path);
  return raw;
}
function nullableLabel(raw: unknown, path: string): string | null {
  return raw === null ? null : label(raw, path);
}
function text(raw: unknown, path: string): string {
  if (typeof raw !== "string" || !raw.isWellFormed()) invalid(path);
  // Preserve the exact Unicode scalar sequence, never NFC/NFD or case fold.
  return raw;
}
function int(raw: unknown, path: string, minimum = 0): number {
  if (typeof raw !== "number" || !Number.isSafeInteger(raw) || Object.is(raw, -0) || raw < minimum) invalid(path);
  return raw;
}
function bool(raw: unknown, path: string): boolean {
  if (typeof raw !== "boolean") invalid(path);
  return raw;
}
function choice<const T extends readonly string[]>(raw: unknown, path: string, choices: T): T[number] {
  if (typeof raw !== "string" || !choices.includes(raw)) invalid(path);
  return raw as T[number];
}
function labels(raw: unknown, path: string): readonly string[] {
  return list(raw, path).map((v, i) => label(v, index(path, i)));
}

function jsonValue(raw: unknown, path: string, enclosingDepth: number): JsonValue {
  if (raw === null || typeof raw === "boolean") return raw;
  if (typeof raw === "string") return text(raw, path);
  if (typeof raw === "number") {
    // Compare already-decoded semantic values only. The codec/runner must
    // still validate original numeric tokens before any lossy conversion.
    if (!Number.isSafeInteger(raw) || Object.is(raw, -0)) invalid(path);
    return raw;
  }
  const depth = enclosingDepth + 1;
  if (depth > 32) invalid(path);
  if (Array.isArray(raw)) return list(raw, path).map((v, i) => jsonValue(v, index(path, i), depth));
  return jsonRecord(raw, path, depth);
}
function jsonRecord(raw: unknown, path: string, depth = 1): Readonly<Record<string, JsonValue>> {
  if (depth > 32) invalid(path);
  const obj = object(raw, path);
  // Object key order has no semantic meaning. Arrays retain recorded order.
  return Object.fromEntries(Object.keys(obj).sort().map(key => {
    label(key, field(path, key));
    return [key, jsonValue(obj[key], field(path, key), depth)];
  }));
}

function anchor(raw: unknown, path: string): TraceAnchor {
  const v = exact(raw, path, ["documentId", "revision", "blockId", "byteOffset", "affinity"]);
  return {
    documentId: label(v.documentId, field(path, "documentId")),
    revision: label(v.revision, field(path, "revision")),
    blockId: label(v.blockId, field(path, "blockId")),
    byteOffset: int(v.byteOffset, field(path, "byteOffset")),
    affinity: choice(v.affinity, field(path, "affinity"), ["before", "after"]),
  };
}
function selection(raw: unknown, path: string): TraceSelection {
  const k = choice(object(raw, path).kind, field(path, "kind"), ["absent", "unresolved", "caret", "range"]);
  if (k === "absent") {
    const v = exact(raw, path, ["kind", "revision"]);
    return { kind: k, revision: label(v.revision, field(path, "revision")) };
  }
  if (k === "unresolved") {
    const v = exact(raw, path, ["kind", "revision", "reason", "endpoints"]);
    return {
      kind: k,
      revision: label(v.revision, field(path, "revision")),
      reason: label(v.reason, field(path, "reason")),
      endpoints: list(v.endpoints, field(path, "endpoints"), 2).map((e, i) =>
        choice(e, index(field(path, "endpoints"), i), ["anchor", "focus"])),
    };
  }
  if (k === "caret") {
    const v = exact(raw, path, ["kind", "anchor"]);
    return { kind: k, anchor: anchor(v.anchor, field(path, "anchor")) };
  }
  const v = exact(raw, path, ["kind", "anchor", "focus", "direction", "normalized"]);
  const normalized = exact(v.normalized, field(path, "normalized"), ["start", "end"]);
  return {
    kind: k,
    anchor: anchor(v.anchor, field(path, "anchor")),
    focus: anchor(v.focus, field(path, "focus")),
    direction: choice(v.direction, field(path, "direction"), ["forward", "backward", "collapsed"]),
    normalized: {
      start: anchor(normalized.start, field(field(path, "normalized"), "start")),
      end: anchor(normalized.end, field(field(path, "normalized"), "end")),
    },
  };
}
function markRun(raw: unknown, path: string): TraceMarkRun {
  const v = exact(raw, path, ["startByte", "endByte", "marks"]);
  const marks = labels(v.marks, field(path, "marks"));
  if (marks.length === 0 || new Set(marks).size !== marks.length ||
      marks.some(mark => mark !== "bold" && mark !== "emphasis")) invalid(field(path, "marks"));
  const startByte = int(v.startByte, field(path, "startByte"));
  const endByte = int(v.endByte, field(path, "endByte"));
  if (endByte <= startByte) invalid(field(path, "endByte"));
  // Capture CORE-010's sparse nonempty runs, not a separate explicit plain
  // coverage representation. Only mark-set member order is normalized.
  return { startByte, endByte, marks: [...marks].sort() };
}
function block(raw: unknown, path: string): TraceBlock {
  const v = exact(raw, path, ["id", "type", "properties", "childIds", "text", "markRuns"]);
  const textValue = v.text === null ? null : text(v.text, field(path, "text"));
  const runsPath = field(path, "markRuns");
  const runs = list(v.markRuns, runsPath).map((r, i) => markRun(r, index(runsPath, i)));
  if (runs.length > 0) {
    if (textValue === null) invalid(runsPath);
    const bytes = new TextEncoder().encode(textValue);
    const scalarBoundary = (offset: number): boolean => offset <= bytes.length &&
      (offset === bytes.length || ((bytes[offset]! & 0xc0) !== 0x80));
    for (const [i, run] of runs.entries()) {
      const p = index(runsPath, i);
      if (!scalarBoundary(run.startByte)) invalid(field(p, "startByte"));
      if (!scalarBoundary(run.endByte)) invalid(field(p, "endByte"));
      const previous = runs[i - 1];
      if (previous && previous.endByte > run.startByte) invalid(field(p, "startByte"));
      if (previous && previous.endByte === run.startByte &&
          previous.marks.length === run.marks.length && previous.marks.every((mark, j) => mark === run.marks[j])) {
        invalid(field(p, "marks"));
      }
    }
  }
  return {
    id: label(v.id, field(path, "id")),
    type: label(v.type, field(path, "type")),
    properties: jsonRecord(v.properties, field(path, "properties")),
    childIds: labels(v.childIds, field(path, "childIds")),
    text: textValue,
    markRuns: runs,
  };
}
function document(raw: unknown, path: string): TraceDocument {
  const v = exact(raw, path, ["documentId", "lineageId", "revision", "rootChildIds", "blocks"]);
  const entries = object(v.blocks, field(path, "blocks"));
  if (Object.keys(entries).length > 100_000) invalid(field(path, "blocks"));
  const blocks = Object.fromEntries(Object.keys(entries).sort().map(key => {
    const p = field(field(path, "blocks"), key);
    label(key, p);
    const parsed = block(entries[key], p);
    if (parsed.id !== key) invalid(field(p, "id"));
    return [key, parsed];
  }));
  return {
    documentId: label(v.documentId, field(path, "documentId")),
    lineageId: label(v.lineageId, field(path, "lineageId")),
    revision: label(v.revision, field(path, "revision")),
    rootChildIds: labels(v.rootChildIds, field(path, "rootChildIds")),
    blocks,
  };
}
function history(raw: unknown, path: string): TraceHistory {
  const v = exact(raw, path, ["undoGroupIds", "redoGroupIds", "openTypingRun", "barrier"]);
  return {
    undoGroupIds: labels(v.undoGroupIds, field(path, "undoGroupIds")),
    redoGroupIds: labels(v.redoGroupIds, field(path, "redoGroupIds")),
    openTypingRun: nullableLabel(v.openTypingRun, field(path, "openTypingRun")),
    barrier: nullableLabel(v.barrier, field(path, "barrier")),
  };
}
function state(raw: unknown, path: string): TraceState {
  const v = exact(raw, path, ["document", "selection", "history"]);
  return {
    document: document(v.document, field(path, "document")),
    selection: selection(v.selection, field(path, "selection")),
    history: history(v.history, field(path, "history")),
  };
}

function edit(raw: unknown, path: string): TraceEdit {
  const k = choice(object(raw, path).kind, field(path, "kind"), [
    "insert", "move", "delete", "replace-text", "set-mark", "set-properties",
  ]);
  // A negative input may be semantically invalid. Preserve signed integer
  // coordinates and all requested IDs; the comparator is not the validator.
  const coordinate = (v: unknown, name: string) => int(v, field(path, name), Number.MIN_SAFE_INTEGER);
  if (k === "insert") {
    const v = exact(raw, path, ["kind", "parentId", "index", "block"]);
    return { kind: k, parentId: nullableLabel(v.parentId, field(path, "parentId")), index: coordinate(v.index, "index"), block: block(v.block, field(path, "block")) };
  }
  if (k === "move") {
    const v = exact(raw, path, ["kind", "blockId", "parentId", "index"]);
    return { kind: k, blockId: label(v.blockId, field(path, "blockId")), parentId: nullableLabel(v.parentId, field(path, "parentId")), index: coordinate(v.index, "index") };
  }
  if (k === "delete") {
    const v = exact(raw, path, ["kind", "blockId"]);
    return { kind: k, blockId: label(v.blockId, field(path, "blockId")) };
  }
  if (k === "replace-text") {
    const v = exact(raw, path, ["kind", "blockId", "startByte", "endByte", "text"]);
    return { kind: k, blockId: label(v.blockId, field(path, "blockId")), startByte: coordinate(v.startByte, "startByte"), endByte: coordinate(v.endByte, "endByte"), text: text(v.text, field(path, "text")) };
  }
  if (k === "set-mark") {
    const v = exact(raw, path, ["kind", "blockId", "startByte", "endByte", "mark", "active"]);
    return { kind: k, blockId: label(v.blockId, field(path, "blockId")), startByte: coordinate(v.startByte, "startByte"), endByte: coordinate(v.endByte, "endByte"), mark: label(v.mark, field(path, "mark")), active: bool(v.active, field(path, "active")) };
  }
  const v = exact(raw, path, ["kind", "blockId", "properties"]);
  return { kind: k, blockId: label(v.blockId, field(path, "blockId")), properties: jsonRecord(v.properties, field(path, "properties")) };
}
function operation(raw: unknown, path: string): TraceOperation {
  const k = choice(object(raw, path).kind, field(path, "kind"), ["transaction", "undo", "redo", "set-selection"]);
  const keys = ["kind", "documentId", "lineageId", "baseRevision"];
  const v = exact(raw, path, k === "transaction" ? [...keys, "intent", "edits"] : k === "set-selection" ? [...keys, "selection"] : keys);
  const context = {
    documentId: label(v.documentId, field(path, "documentId")),
    lineageId: label(v.lineageId, field(path, "lineageId")),
    baseRevision: label(v.baseRevision, field(path, "baseRevision")),
  };
  if (k === "transaction") {
    const intent = exact(v.intent, field(path, "intent"), ["kind", "typingRun"]);
    return {
      kind: k, ...context,
      intent: {
        kind: choice(intent.kind, field(field(path, "intent"), "kind"), ["typing", "command", "composition"]),
        typingRun: nullableLabel(intent.typingRun, field(field(path, "intent"), "typingRun")),
      },
      edits: list(v.edits, field(path, "edits")).map((x, i) => edit(x, index(field(path, "edits"), i))),
    };
  }
  if (k === "set-selection") return { kind: k, ...context, selection: selection(v.selection, field(path, "selection")) };
  return { kind: k, ...context };
}

function refusal(raw: unknown, path: string): TraceRefusal {
  const v = exact(raw, path, ["class", "reason", "profile", "operationIndex", "quota"]);
  const q = v.quota === null ? null : exact(v.quota, field(path, "quota"), ["limitId", "maximum"]);
  return {
    class: choice(v.class, field(path, "class"), ["stale-revision", "malformed-data", "schema-mismatch", "invalid-target", "invalid-range", "quota-rejected"]),
    reason: label(v.reason, field(path, "reason")),
    profile: label(v.profile, field(path, "profile")),
    operationIndex: v.operationIndex === null ? null : int(v.operationIndex, field(path, "operationIndex")),
    quota: q === null ? null : {
      limitId: label(q.limitId, field(field(path, "quota"), "limitId")),
      maximum: int(q.maximum, field(field(path, "quota"), "maximum")),
    },
  };
}
function event(raw: unknown, path: string): TraceAcceptedEvent {
  const v = exact(raw, path, ["kind", "documentId", "lineageId", "baseRevision", "revision", "affectedBlockIds", "rootListChanged", "changeKinds"]);
  return {
    kind: choice(v.kind, field(path, "kind"), ["document-changed"]),
    documentId: label(v.documentId, field(path, "documentId")),
    lineageId: label(v.lineageId, field(path, "lineageId")),
    baseRevision: label(v.baseRevision, field(path, "baseRevision")),
    revision: label(v.revision, field(path, "revision")),
    affectedBlockIds: labels(v.affectedBlockIds, field(path, "affectedBlockIds")),
    rootListChanged: bool(v.rootListChanged, field(path, "rootListChanged")),
    changeKinds: list(v.changeKinds, field(path, "changeKinds")).map((x, i) =>
      choice(x, index(field(path, "changeKinds"), i), ["insert", "move", "delete", "text-splice", "mark-runs", "properties"])),
  };
}
function result(raw: unknown, path: string): TraceResult {
  const v = exact(raw, path, ["kind", "refusal", "acceptedEvents"]);
  return {
    kind: choice(v.kind, field(path, "kind"), ["changed", "no-change", "rejected", "empty-history", "selection-only"]),
    refusal: v.refusal === null ? null : refusal(v.refusal, field(path, "refusal")),
    acceptedEvents: list(v.acceptedEvents, field(path, "acceptedEvents")).map((e, i) => event(e, index(field(path, "acceptedEvents"), i))),
  };
}

function firstDifference(expected: unknown, actual: unknown, path: string): string | null {
  if (Object.is(expected, actual)) return null;
  if (Array.isArray(expected)) {
    if (!Array.isArray(actual)) return path;
    for (let i = 0; i < Math.min(expected.length, actual.length); i++) {
      const mismatch = firstDifference(expected[i], actual[i], index(path, i));
      if (mismatch !== null) return mismatch;
    }
    return expected.length === actual.length ? null : field(path, "length");
  }
  if (expected !== null && typeof expected === "object") {
    if (actual === null || typeof actual !== "object" || Array.isArray(actual)) return path;
    const e = expected as Record<string, unknown>;
    const a = actual as Record<string, unknown>;
    for (const key of Object.keys(e)) {
      const p = field(path, key);
      if (!Object.hasOwn(a, key)) return p;
      const mismatch = firstDifference(e[key], a[key], p);
      if (mismatch !== null) return mismatch;
    }
    for (const key of Object.keys(a)) if (!Object.hasOwn(e, key)) return path ? `${path}.<unexpected-key>` : "<unexpected-key>";
    return null;
  }
  return path;
}

function identity(raw: unknown): { identity: TraceIdentity; rawSteps: readonly unknown[] } {
  const v = exact(raw, "", ["traceVersion", "traceId", "fixtureRevision", "validationProfile", "segmentationProfile", "steps"]);
  if (v.traceVersion !== 1) invalid("traceVersion");
  return {
    identity: {
      traceVersion: 1,
      traceId: label(v.traceId, "traceId"),
      fixtureRevision: int(v.fixtureRevision, "fixtureRevision", 1),
      validationProfile: label(v.validationProfile, "validationProfile"),
      segmentationProfile: label(v.segmentationProfile, "segmentationProfile"),
    },
    rawSteps: list(v.steps, "steps", maxSteps),
  };
}
function record(raw: unknown): TraceRecord {
  const v = exact(raw, "", ["id", "operation", "before", "result", "after"]);
  return {
    id: label(v.id, "id"),
    operation: operation(v.operation, "operation"),
    before: state(v.before, "before"),
    result: result(v.result, "result"),
    after: state(v.after, "after"),
  };
}
function semanticDocument(d: TraceDocument) {
  // Only the observed revision token is excluded to detect a false
  // Changed expectation with no semantic effect. No operation is applied.
  return { documentId: d.documentId, lineageId: d.lineageId, rootChildIds: d.rootChildIds, blocks: d.blocks };
}

function validateExpected(record: TraceRecord, trace: TraceIdentity, previous: TraceState | null): void {
  const { before, after, operation: op, result: observed } = record;
  const sameDoc = before.document.documentId === after.document.documentId && before.document.lineageId === after.document.lineageId;
  if (!sameDoc) invalid("after.document", "invalid-fixture");
  if (previous) {
    const discontinuity = firstDifference(previous, before, "before");
    if (discontinuity !== null) invalid(discontinuity, "invalid-fixture");
  }
  if (observed.kind !== "rejected" && (
    before.document.documentId !== op.documentId || before.document.lineageId !== op.lineageId ||
    before.document.revision !== op.baseRevision
  )) invalid("operation.baseRevision", "invalid-fixture");
  if (observed.kind === "changed") {
    if (op.kind === "set-selection") invalid("operation.kind", "invalid-fixture");
    if (observed.refusal !== null) invalid("result.refusal", "invalid-fixture");
    if (firstDifference(semanticDocument(before.document), semanticDocument(after.document), "after.document") === null) {
      invalid("after.document", "invalid-fixture");
    }
    if (before.document.revision === after.document.revision) invalid("after.document.revision", "invalid-fixture");
    const accepted = observed.acceptedEvents[0];
    if (observed.acceptedEvents.length !== 1 || !accepted ||
        accepted.documentId !== after.document.documentId || accepted.lineageId !== after.document.lineageId ||
        accepted.baseRevision !== before.document.revision || accepted.revision !== after.document.revision) {
      invalid("result.acceptedEvents", "invalid-fixture");
    }
    if (accepted.changeKinds.length === 0) invalid("result.acceptedEvents[0].changeKinds", "invalid-fixture");
  } else {
    if (observed.acceptedEvents.length !== 0) invalid("result.acceptedEvents", "invalid-fixture");
    if (observed.kind === "empty-history" && op.kind !== "undo" && op.kind !== "redo") {
      invalid("operation.kind", "invalid-fixture");
    }
    if (observed.kind === "no-change" && op.kind !== "transaction") invalid("operation.kind", "invalid-fixture");
    if (observed.kind === "rejected") {
      if (observed.refusal === null || observed.refusal.profile !== trace.validationProfile ||
          (observed.refusal.class === "quota-rejected") !== (observed.refusal.quota !== null)) {
        invalid("result.refusal", "invalid-fixture");
      }
      const operationIndex = observed.refusal.operationIndex;
      if (operationIndex !== null && (op.kind !== "transaction" || operationIndex >= op.edits.length)) {
        invalid("result.refusal.operationIndex", "invalid-fixture");
      }
    } else if (observed.refusal !== null) invalid("result.refusal", "invalid-fixture");

    if (observed.kind === "selection-only") {
      if (op.kind !== "set-selection") invalid("operation.kind", "invalid-fixture");
      const d = firstDifference(before.document, after.document, "after.document");
      if (d !== null) invalid(d, "invalid-fixture");
      const h = firstDifference(
        { undo: before.history.undoGroupIds, redo: before.history.redoGroupIds, barrier: before.history.barrier },
        { undo: after.history.undoGroupIds, redo: after.history.redoGroupIds, barrier: after.history.barrier },
        "after.history",
      );
      if (h !== null) invalid(h, "invalid-fixture");
    } else {
      const changed = firstDifference(before, after, "after");
      if (changed !== null) invalid(changed, "invalid-fixture");
    }
  }
}

/** Compare ordered captured semantic observations to an independently pinned
 * trace. Invalid authored expectations, incomplete captures and mismatches
 * are failures. Raw unexpected values and platform diagnostics never escape.
 */
export function compareTrace(expected: unknown, actual: unknown): TraceComparison {
  let trace: TraceIdentity | null = null;
  const matched: TraceRecord[] = [];
  const fail = (stepId: string | null, stepIndex: number | null, field: string, code: FieldCode): TraceFail => ({
    status: "Fail", identity: trace, records: matched, mismatch: { stepId, stepIndex, field, code },
  });
  let expectedRecords: TraceRecord[];
  try {
    const header = identity(expected);
    trace = header.identity;
    expectedRecords = [];
    const seenIds = new Set<string>();
    const seenRevisions = new Set<string>();
    let previous: TraceState | null = null;
    if (header.rawSteps.length === 0) return fail(null, null, "steps", "invalid-fixture");
    for (const [i, raw] of header.rawSteps.entries()) {
      let stepId: string | null = null;
      try {
        const r = record(raw);
        stepId = r.id;
        if (seenIds.has(r.id)) invalid("id", "invalid-fixture");
        seenIds.add(r.id);
        if (i === 0) seenRevisions.add(r.before.document.revision);
        validateExpected(r, trace, previous);
        if (r.result.kind === "changed") {
          if (seenRevisions.has(r.after.document.revision)) invalid("after.document.revision", "invalid-fixture");
          seenRevisions.add(r.after.document.revision);
        }
        expectedRecords.push(r);
        previous = r.after;
      } catch (error) {
        if (error instanceof InvalidField) return fail(stepId, i, error.field, "invalid-fixture");
        throw error;
      }
    }
  } catch (error) {
    if (error instanceof InvalidField) return fail(null, null, error.field, "invalid-fixture");
    throw error;
  }

  try {
    const observed = identity(actual);
    const headerDifference = firstDifference(trace, observed.identity, "");
    if (headerDifference !== null) return fail(null, null, headerDifference, "value-mismatch");
    for (const [i, expectedRecord] of expectedRecords.entries()) {
      const raw = observed.rawSteps[i];
      if (raw === undefined) return fail(expectedRecord.id, i, "id", "missing-step");
      try {
        const v = exact(raw, "", ["id", "operation", "before", "result", "after"]);
        const id = label(v.id, "id");
        if (id !== expectedRecord.id) return fail(expectedRecord.id, i, "id", "value-mismatch");
        const candidateOperation = operation(v.operation, "operation");
        const opDiff = firstDifference(expectedRecord.operation, candidateOperation, "operation");
        if (opDiff !== null) return fail(id, i, opDiff, "value-mismatch");
        const candidateBefore = state(v.before, "before");
        const beforeDiff = firstDifference(expectedRecord.before, candidateBefore, "before");
        if (beforeDiff !== null) return fail(id, i, beforeDiff, "value-mismatch");
        const candidateResult = result(v.result, "result");
        const resultDiff = firstDifference(expectedRecord.result, candidateResult, "result");
        if (resultDiff !== null) return fail(id, i, resultDiff, "value-mismatch");
        const candidateAfter = state(v.after, "after");
        const afterDiff = firstDifference(expectedRecord.after, candidateAfter, "after");
        if (afterDiff !== null) return fail(id, i, afterDiff, "value-mismatch");
        matched.push({ id, operation: candidateOperation, before: candidateBefore, result: candidateResult, after: candidateAfter });
      } catch (error) {
        if (error instanceof InvalidField) return fail(expectedRecord.id, i, error.field, error.code);
        throw error;
      }
    }
    if (observed.rawSteps.length !== expectedRecords.length) {
      return fail(null, expectedRecords.length, "steps.length", "unexpected-step");
    }
    return { status: "Pass", identity: trace, records: matched };
  } catch (error) {
    if (error instanceof InvalidField) return fail(null, null, error.field, error.code);
    throw error;
  }
}

export function assertTrace(expected: unknown, actual: unknown): TracePass {
  const comparison = compareTrace(expected, actual);
  if (comparison.status === "Fail") throw new TraceAssertionError(comparison.mismatch);
  return comparison;
}

/** Stable report for admitted synthetic trace observations, not runtime metadata. */
export function serializeTraceResult(result: TraceComparison): string {
  return JSON.stringify(result, null, 2) + "\n";
}
