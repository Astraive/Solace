import { SessionLifecycleError, runCheckedSessionOperation,
  type BindingContext, type EditingSession } from "./session.js";

// Semantic caller values, independent of an emitted transport's wire layout.
export type BlockParent = { readonly kind: "root" } | { readonly kind: "block"; readonly id: string };
export type MarkRunInput = Readonly<{ startByte: number; endByte: number; marks: readonly string[] }>;
export type InsertBlockInput =
  | { readonly type: "group" }
  | { readonly type: "paragraph"; readonly text: string; readonly markRuns: readonly MarkRunInput[] }
  | { readonly type: "heading"; readonly level: number; readonly text: string; readonly markRuns: readonly MarkRunInput[] };
export type CommandPropertyValue = null | boolean | number | string | readonly CommandPropertyValue[]
  | { readonly record: readonly (readonly [string, CommandPropertyValue])[] };
export type PropertyEntry =
  | { readonly kind: "set"; readonly key: string; readonly value: CommandPropertyValue }
  | { readonly kind: "unset"; readonly key: string };
export type CommandOperation =
  | { readonly kind: "insert"; readonly parent: BlockParent; readonly index: number; readonly id: string; readonly block: InsertBlockInput }
  | { readonly kind: "delete"; readonly target: BlockParent }
  | { readonly kind: "move"; readonly target: BlockParent; readonly parent: BlockParent; readonly index: number }
  | { readonly kind: "replace-text"; readonly id: string; readonly startByte: number; readonly endByte: number; readonly text: string }
  | { readonly kind: "mark-edit"; readonly id: string; readonly startByte: number; readonly endByte: number; readonly mark: string; readonly action: "apply" | "remove" }
  | { readonly kind: "property-patch"; readonly id: string; readonly entries: readonly PropertyEntry[] }
  | { readonly kind: "split"; readonly id: string; readonly splitByte: number; readonly secondId: string; readonly secondType: "group" | "paragraph" | "heading" }
  | { readonly kind: "join"; readonly left: string; readonly right: string; readonly survivor: string };
export type CommandOffset = Readonly<{
  unit: "utf8-byte" | "utf16-code-unit" | "grapheme-ordinal";
  position: number;
}>;
export type CommandEndpoint = Readonly<{ blockId: string; offset: CommandOffset; affinity: "before" | "after" }>;
export type CommandSelection =
  | { readonly kind: "unrequested" }
  | { readonly kind: "caret"; readonly endpoint: CommandEndpoint }
  | { readonly kind: "range"; readonly anchor: CommandEndpoint; readonly focus: CommandEndpoint };
export type CommandHistory =
  | { readonly kind: "command" | "composition-commit" | "external" }
  | { readonly kind: "typing"; readonly runId: string };
export type CommandBatch = Readonly<{
  context: BindingContext;
  operations: readonly CommandOperation[];
  selection: CommandSelection;
  history: CommandHistory;
}>;
export type SingleCommand = Readonly<Omit<CommandBatch, "operations"> & { operation: CommandOperation }>;
export type CommandOptions = Readonly<{ authorize?: () => boolean; cancelled?: () => boolean }>;

export interface CommandDiagnostic {
  readonly code: string;
  readonly phase?: "wire" | "core" | "projection";
  readonly class?: string;
  readonly reason?: string;
  readonly profile?: string;
  readonly operationIndex?: number;
  readonly limit?: { readonly id: string; readonly maximum: number };
}
export type CompactMarkAdjustment = Readonly<{ startByte: number; endByte: number; runs: readonly MarkRunInput[] }>;
export type CompactBlock = Readonly<{
  type: "group" | "paragraph" | "heading"; headingLevel: number; text: string; markRuns: readonly MarkRunInput[];
}>;
export type CompactRecord =
  | { readonly kind: "Insert"; readonly id: string; readonly parent: string | null; readonly index: number; readonly block: CompactBlock }
  | { readonly kind: "Move"; readonly id: string; readonly oldParent: string | null; readonly oldIndex: number; readonly newParent: string | null; readonly newIndex: number }
  | { readonly kind: "Delete"; readonly rootId: string; readonly parent: string | null; readonly index: number; readonly removedPreorder: readonly string[] }
  | { readonly kind: "TextSplice"; readonly id: string; readonly startByte: number; readonly endByte: number; readonly insertedText: string; readonly markAdjustments: readonly CompactMarkAdjustment[] }
  | { readonly kind: "MarkRuns"; readonly id: string; readonly adjustment: CompactMarkAdjustment }
  | { readonly kind: "Properties"; readonly id: string; readonly entries: readonly (readonly [string, CommandPropertyValue])[] }
  | { readonly kind: "Split"; readonly firstId: string; readonly secondId: string; readonly parent: string | null; readonly secondIndex: number; readonly splitByte: number; readonly trimEndByte: number; readonly firstAdjustments: readonly CompactMarkAdjustment[]; readonly second: CompactBlock }
  | { readonly kind: "Join"; readonly left: string; readonly right: string; readonly survivor: string; readonly parent: string | null; readonly survivorIndex: number; readonly oldLeftByteExtent: number; readonly removed: string; readonly removedIndex: number; readonly startByte: number; readonly endByte: number; readonly insertedText: string; readonly markAdjustments: readonly CompactMarkAdjustment[] };
export type MappedEndpoint = Readonly<{
  blockId: string; utf8Byte: number; utf16CodeUnit: number; graphemeOrdinal: number;
  affinity: "before" | "after"; adjusted: boolean; lastMechanicalByte: number;
}>;
export type CompactSelection =
  | { readonly kind: "unrequested" }
  | { readonly kind: "mapped-caret"; readonly endpoint: MappedEndpoint }
  | { readonly kind: "mapped-range"; readonly anchor: MappedEndpoint; readonly focus: MappedEndpoint; readonly direction: "forward" | "backward" | "collapsed" }
  | { readonly kind: "unresolved"; readonly affected: readonly { readonly role: "caret" | "anchor" | "focus"; readonly reason: string }[];
    readonly surviving: { readonly role: "anchor" | "focus"; readonly endpoint: MappedEndpoint } | null };
export type CompactChangeSet = Readonly<{
  rootListChanged: boolean; affectedIds: readonly string[]; records: readonly CompactRecord[]; selection: CompactSelection;
}>;
type RevisionOutcome = Readonly<{ context: BindingContext; baseRevision: string }>;
export type BindingCommandReply =
  | (RevisionOutcome & { readonly kind: "changed" | "no-change"; readonly changes: CompactChangeSet })
  | (RevisionOutcome & { readonly kind: "rejected"; readonly diagnostic: CommandDiagnostic })
  | (RevisionOutcome & { readonly kind: "snapshot-required"; readonly reason: string })
  | { readonly kind: "outcome-uncertain"; readonly diagnostic: CommandDiagnostic };
export type HostCommandReason = "invalid-envelope" | "wrong-revision" | "scope-mismatch" | "not-ready" | "busy" | "disposed" | "cancelled" | "unauthorized" | "foreign-session";
export type CommandOutcome = BindingCommandReply | { readonly kind: "host-refused"; readonly reason: HostCommandReason };

// These helpers admit data shape, not model semantics. Signed offsets and
// schema input deliberately reach the authority without JS normalization.
// A separate finite structural copy budget prevents hostile object graphs;
// it is not the native wire/semantic byte quota.
const MAX_FIELDS = 300000;
const MAX_DEPTH = 64;
const MAX_OPERATIONS = 1024;
class ShapeError extends Error {}
type Row = Record<string, unknown>;
type Budget = { left: number };
const bad = (): never => { throw new ShapeError(); };
function spend(b: Budget, n = 1): void { b.left -= n; if (b.left < 0) bad(); }
function row(value: unknown, required: readonly string[], optional: readonly string[] = []): Row {
  if (typeof value !== "object" || value === null || Array.isArray(value)
      || ![Object.prototype, null].includes(Object.getPrototypeOf(value))) return bad();
  const keys = Reflect.ownKeys(value);
  if (keys.some(k => typeof k !== "string" || (!required.includes(k) && !optional.includes(k)))
      || required.some(k => !keys.includes(k))) return bad();
  const result: Row = Object.create(null);
  for (const key of keys as string[]) {
    const item = Object.getOwnPropertyDescriptor(value, key);
    if (!item || !("value" in item) || !item.enumerable) return bad();
    result[key] = item.value;
  }
  return result;
}
function string(value: unknown, nonempty = false): string {
  if (typeof value !== "string" || (nonempty && !value.length)) return bad();
  return value;
}
function integer(value: unknown, nonnegative = false): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || (nonnegative && value < 0)) return bad();
  return value;
}
function boolean(value: unknown): boolean { return typeof value === "boolean" ? value : bad(); }
function one<T extends string>(value: unknown, values: readonly T[]): T {
  return typeof value === "string" && (values as readonly string[]).includes(value) ? value as T : bad();
}
function array<T>(value: unknown, budget: Budget, parse: (item: unknown) => T, maximum = MAX_FIELDS): readonly T[] {
  if (!Array.isArray(value) || Object.getPrototypeOf(value) !== Array.prototype || value.length > maximum) return bad();
  spend(budget, value.length);
  if (Reflect.ownKeys(value).length !== value.length + 1) return bad();
  const output: T[] = [];
  for (let i = 0; i < value.length; i++) {
    const item = Object.getOwnPropertyDescriptor(value, String(i));
    if (!item || !("value" in item)) return bad();
    output.push(parse(item.value));
  }
  return Object.freeze(output);
}
function context(value: unknown): BindingContext {
  const v = row(value, ["documentId", "lineageId", "revision"]);
  return Object.freeze({ documentId: string(v.documentId, true), lineageId: string(v.lineageId, true), revision: string(v.revision, true) });
}
function kind(value: unknown): string {
  if (!value || typeof value !== "object") return bad();
  const descriptor = Object.getOwnPropertyDescriptor(value, "kind");
  return descriptor && "value" in descriptor ? string(descriptor.value, true) : bad();
}
function parent(value: unknown): BlockParent {
  if (kind(value) === "root") { row(value, ["kind"]); return Object.freeze({ kind: "root" }); }
  const v = row(value, ["kind", "id"]);
  return Object.freeze({ kind: one(v.kind, ["block"]), id: string(v.id, true) });
}
function markRun(value: unknown, b: Budget): MarkRunInput {
  const v = row(value, ["startByte", "endByte", "marks"]);
  return Object.freeze({ startByte: integer(v.startByte), endByte: integer(v.endByte),
    marks: array(v.marks, b, m => string(m, true)) });
}
function inserted(value: unknown, b: Budget): InsertBlockInput {
  const tag = Object.getOwnPropertyDescriptor(value as object, "type")?.value;
  if (tag === "group") { row(value, ["type"]); return Object.freeze({ type: "group" }); }
  if (tag === "paragraph") {
    const v = row(value, ["type", "text", "markRuns"]);
    return Object.freeze({ type: "paragraph", text: string(v.text), markRuns: array(v.markRuns, b, m => markRun(m, b)) });
  }
  const v = row(value, ["type", "level", "text", "markRuns"]);
  return Object.freeze({ type: one(v.type, ["heading"]), level: integer(v.level),
    text: string(v.text), markRuns: array(v.markRuns, b, m => markRun(m, b)) });
}
function property(value: unknown, b: Budget, depth = 0): CommandPropertyValue {
  spend(b);
  if (depth > MAX_DEPTH) return bad();
  if (value === null || typeof value === "boolean" || typeof value === "string") return value;
  if (typeof value === "number") return integer(value);
  if (Array.isArray(value)) return array(value, b, v => property(v, b, depth + 1));
  const v = row(value, ["record"]);
  return Object.freeze({ record: array(v.record, b, item => propertyPair(item, b, depth + 1)) });
}
function propertyPair(item: unknown, b: Budget, depth = 0): readonly [string, CommandPropertyValue] {
  // An ordered key/value pair is inspected without normalizing duplicate keys.
  const parts = array(item, b, x => x, 2);
  if (parts.length !== 2) return bad();
  return Object.freeze([string(parts[0], true), property(parts[1], b, depth)] as const);
}
function entry(value: unknown, b: Budget): PropertyEntry {
  if (kind(value) === "set") {
    const v = row(value, ["kind", "key", "value"]);
    return Object.freeze({ kind: "set", key: string(v.key, true), value: property(v.value, b) });
  }
  const v = row(value, ["kind", "key"]);
  return Object.freeze({ kind: one(v.kind, ["unset"]), key: string(v.key, true) });
}
function operation(value: unknown, b: Budget): CommandOperation {
  switch (kind(value)) {
    case "insert": {
      const v = row(value, ["kind", "parent", "index", "id", "block"]);
      return Object.freeze({ kind: "insert", parent: parent(v.parent), index: integer(v.index, true), id: string(v.id, true), block: inserted(v.block, b) });
    }
    case "delete": {
      const v = row(value, ["kind", "target"]); return Object.freeze({ kind: "delete", target: parent(v.target) });
    }
    case "move": {
      const v = row(value, ["kind", "target", "parent", "index"]);
      return Object.freeze({ kind: "move", target: parent(v.target), parent: parent(v.parent), index: integer(v.index, true) });
    }
    case "replace-text": {
      const v = row(value, ["kind", "id", "startByte", "endByte", "text"]);
      return Object.freeze({ kind: "replace-text", id: string(v.id, true), startByte: integer(v.startByte), endByte: integer(v.endByte), text: string(v.text) });
    }
    case "mark-edit": {
      const v = row(value, ["kind", "id", "startByte", "endByte", "mark", "action"]);
      return Object.freeze({ kind: "mark-edit", id: string(v.id, true), startByte: integer(v.startByte), endByte: integer(v.endByte),
        mark: string(v.mark, true), action: one(v.action, ["apply", "remove"]) });
    }
    case "property-patch": {
      const v = row(value, ["kind", "id", "entries"]);
      return Object.freeze({ kind: "property-patch", id: string(v.id, true), entries: array(v.entries, b, x => entry(x, b)) });
    }
    case "split": {
      const v = row(value, ["kind", "id", "splitByte", "secondId", "secondType"]);
      return Object.freeze({ kind: "split", id: string(v.id, true), splitByte: integer(v.splitByte),
        secondId: string(v.secondId, true), secondType: one(v.secondType, ["group", "paragraph", "heading"]) });
    }
    case "join": {
      const v = row(value, ["kind", "left", "right", "survivor"]);
      return Object.freeze({ kind: "join", left: string(v.left, true), right: string(v.right, true), survivor: string(v.survivor, true) });
    }
    default: return bad();
  }
}
function endpoint(value: unknown): CommandEndpoint {
  const v = row(value, ["blockId", "offset", "affinity"]);
  const o = row(v.offset, ["unit", "position"]);
  return Object.freeze({ blockId: string(v.blockId, true), offset: Object.freeze({
    unit: one(o.unit, ["utf8-byte", "utf16-code-unit", "grapheme-ordinal"]), position: integer(o.position),
  }), affinity: one(v.affinity, ["before", "after"]) });
}
function selection(value: unknown): CommandSelection {
  switch (kind(value)) {
    case "unrequested": row(value, ["kind"]); return Object.freeze({ kind: "unrequested" });
    case "caret": { const v = row(value, ["kind", "endpoint"]); return Object.freeze({ kind: "caret", endpoint: endpoint(v.endpoint) }); }
    case "range": { const v = row(value, ["kind", "anchor", "focus"]); return Object.freeze({ kind: "range", anchor: endpoint(v.anchor), focus: endpoint(v.focus) }); }
    default: return bad();
  }
}
function history(value: unknown): CommandHistory {
  if (kind(value) === "typing") {
    const v = row(value, ["kind", "runId"]);
    return Object.freeze({ kind: "typing", runId: string(v.runId, true) });
  }
  const v = row(value, ["kind"]);
  return Object.freeze({ kind: one(v.kind, ["command", "composition-commit", "external"]) });
}
function checkedBatch(value: unknown): CommandBatch {
  const v = row(value, ["context", "operations", "selection", "history"]);
  const b = { left: MAX_FIELDS };
  return Object.freeze({ context: context(v.context), operations: array(v.operations, b, x => operation(x, b), MAX_OPERATIONS),
    selection: selection(v.selection), history: history(v.history) });
}
function diagnosticToken(value: unknown): string {
  const token = string(value, true);
  if (token.length > 128 || !/^[a-z0-9][a-z0-9-]*$/.test(token)) return bad();
  return token;
}
function diagnostic(value: unknown): CommandDiagnostic {
  const v = row(value, ["code"], ["phase", "class", "reason", "profile", "operationIndex", "limit"]);
  const output: { -readonly [K in keyof CommandDiagnostic]: CommandDiagnostic[K] } = { code: diagnosticToken(v.code) };
  if ("phase" in v) output.phase = one(v.phase, ["wire", "core", "projection"]);
  if ("class" in v) output.class = diagnosticToken(v.class);
  if ("reason" in v) output.reason = diagnosticToken(v.reason);
  if ("profile" in v) output.profile = diagnosticToken(v.profile);
  if ("operationIndex" in v) output.operationIndex = integer(v.operationIndex, true);
  if ("limit" in v) {
    const l = row(v.limit, ["id", "maximum"]);
    output.limit = Object.freeze({ id: diagnosticToken(l.id), maximum: integer(l.maximum, true) });
  }
  // The binding's bounded typed diagnostic is preserved, not reformatted.
  return Object.freeze(output);
}
const nullableId = (value: unknown) => value === null ? null : string(value, true);
const id = (value: unknown) => string(value, true);
const index = (value: unknown) => integer(value, true);
function adjustment(value: unknown, b: Budget): CompactMarkAdjustment {
  const v = row(value, ["startByte", "endByte", "runs"]);
  return Object.freeze({ startByte: index(v.startByte), endByte: index(v.endByte), runs: array(v.runs, b, x => markRun(x, b)) });
}
function compactBlock(value: unknown, b: Budget): CompactBlock {
  const v = row(value, ["type", "headingLevel", "text", "markRuns"]);
  return Object.freeze({ type: one(v.type, ["group", "paragraph", "heading"]), headingLevel: index(v.headingLevel),
    text: string(v.text), markRuns: array(v.markRuns, b, m => markRun(m, b)) });
}
function compactRecord(value: unknown, b: Budget): CompactRecord {
  switch (kind(value)) {
    case "Insert": {
      const v = row(value, ["kind", "id", "parent", "index", "block"]);
      return Object.freeze({ kind: "Insert", id: id(v.id), parent: nullableId(v.parent), index: index(v.index), block: compactBlock(v.block, b) });
    }
    case "Move": {
      const v = row(value, ["kind", "id", "oldParent", "oldIndex", "newParent", "newIndex"]);
      return Object.freeze({ kind: "Move", id: id(v.id), oldParent: nullableId(v.oldParent), oldIndex: index(v.oldIndex),
        newParent: nullableId(v.newParent), newIndex: index(v.newIndex) });
    }
    case "Delete": {
      const v = row(value, ["kind", "rootId", "parent", "index", "removedPreorder"]);
      return Object.freeze({ kind: "Delete", rootId: id(v.rootId), parent: nullableId(v.parent), index: index(v.index),
        removedPreorder: array(v.removedPreorder, b, id) });
    }
    case "TextSplice": {
      const v = row(value, ["kind", "id", "startByte", "endByte", "insertedText", "markAdjustments"]);
      return Object.freeze({ kind: "TextSplice", id: id(v.id), startByte: index(v.startByte), endByte: index(v.endByte),
        insertedText: string(v.insertedText), markAdjustments: array(v.markAdjustments, b, x => adjustment(x, b)) });
    }
    case "MarkRuns": {
      const v = row(value, ["kind", "id", "adjustment"]);
      return Object.freeze({ kind: "MarkRuns", id: id(v.id), adjustment: adjustment(v.adjustment, b) });
    }
    case "Properties": {
      const v = row(value, ["kind", "id", "entries"]);
      return Object.freeze({ kind: "Properties", id: id(v.id), entries: array(v.entries, b, x => propertyPair(x, b)) });
    }
    case "Split": {
      const v = row(value, ["kind", "firstId", "secondId", "parent", "secondIndex", "splitByte", "trimEndByte", "firstAdjustments", "second"]);
      return Object.freeze({ kind: "Split", firstId: id(v.firstId), secondId: id(v.secondId), parent: nullableId(v.parent),
        secondIndex: index(v.secondIndex), splitByte: index(v.splitByte), trimEndByte: index(v.trimEndByte),
        firstAdjustments: array(v.firstAdjustments, b, x => adjustment(x, b)), second: compactBlock(v.second, b) });
    }
    case "Join": {
      const v = row(value, ["kind", "left", "right", "survivor", "parent", "survivorIndex", "oldLeftByteExtent", "removed", "removedIndex",
        "startByte", "endByte", "insertedText", "markAdjustments"]);
      return Object.freeze({ kind: "Join", left: id(v.left), right: id(v.right), survivor: id(v.survivor),
        parent: nullableId(v.parent), survivorIndex: index(v.survivorIndex), oldLeftByteExtent: index(v.oldLeftByteExtent),
        removed: id(v.removed), removedIndex: index(v.removedIndex), startByte: index(v.startByte), endByte: index(v.endByte),
        insertedText: string(v.insertedText), markAdjustments: array(v.markAdjustments, b, x => adjustment(x, b)) });
    }
    default: return bad();
  }
}
// Source-internal snapshot shape copy for the opt-in reconciler. This
// checks only host representation; the authority owns model admission.
export function readProjectionSnapshot(value: unknown) {
  const v = row(value, ["rootChildIds", "blocks"]);
  const b = { left: MAX_FIELDS };
  return Object.freeze({
    rootChildIds: array(v.rootChildIds, b, id),
    blocks: array(v.blocks, b, x => {
      const r = row(x, ["id", "type", "headingLevel", "text", "markRuns", "properties", "childIds"]);
      const block = compactBlock({ type: r.type, headingLevel: r.headingLevel, text: r.text, markRuns: r.markRuns }, b);
      return Object.freeze({ id: id(r.id), ...block, properties: array(r.properties, b, x => propertyPair(x, b)),
        childIds: array(r.childIds, b, id) });
    }),
  });
}

function mappedEndpoint(value: unknown): MappedEndpoint {
  const v = row(value, ["blockId", "utf8Byte", "utf16CodeUnit", "graphemeOrdinal", "affinity", "adjusted", "lastMechanicalByte"]);
  return Object.freeze({ blockId: id(v.blockId), utf8Byte: index(v.utf8Byte), utf16CodeUnit: index(v.utf16CodeUnit),
    graphemeOrdinal: index(v.graphemeOrdinal), affinity: one(v.affinity, ["before", "after"]), adjusted: boolean(v.adjusted),
    lastMechanicalByte: index(v.lastMechanicalByte) });
}
function compactSelection(value: unknown, b: Budget): CompactSelection {
  switch (kind(value)) {
    case "unrequested": row(value, ["kind"]); return Object.freeze({ kind: "unrequested" });
    case "mapped-caret": {
      const v = row(value, ["kind", "endpoint"]);
      return Object.freeze({ kind: "mapped-caret", endpoint: mappedEndpoint(v.endpoint) });
    }
    case "mapped-range": {
      const v = row(value, ["kind", "anchor", "focus", "direction"]);
      return Object.freeze({ kind: "mapped-range", anchor: mappedEndpoint(v.anchor), focus: mappedEndpoint(v.focus),
        direction: one(v.direction, ["forward", "backward", "collapsed"]) });
    }
    case "unresolved": {
      const v = row(value, ["kind", "affected", "surviving"]);
      const affected = array(v.affected, b, x => {
        const r = row(x, ["role", "reason"]);
        return Object.freeze({ role: one(r.role, ["caret", "anchor", "focus"]), reason: id(r.reason) });
      });
      let surviving = null;
      if (v.surviving !== null) {
        const r = row(v.surviving, ["role", "endpoint"]);
        surviving = Object.freeze({ role: one(r.role, ["anchor", "focus"]), endpoint: mappedEndpoint(r.endpoint) });
      }
      return Object.freeze({ kind: "unresolved", affected, surviving });
    }
    default: return bad();
  }
}
// Separate finite history metadata admission uses the existing selection
// field copier without weakening ordinary compact admission.
export function readHistorySelection(value: unknown): CompactSelection {
  const selection = compactSelection(value, { left: 2 });
  const endpoint = (item: MappedEndpoint) => {
    if (item.blockId.length > 1024 || [item.utf8Byte,item.utf16CodeUnit,item.graphemeOrdinal,item.lastMechanicalByte]
      .some(n => n > 0xffffffff)) return bad();
  };
  if (selection.kind === "mapped-caret") endpoint(selection.endpoint);
  else if (selection.kind === "mapped-range") { endpoint(selection.anchor); endpoint(selection.focus); }
  else if (selection.kind === "unresolved") {
    const items = selection.affected;
    if (!items.length || items.length > 2 || items.some(x => !["deleted-block","deleted-ancestor","specialized-mapping-unavailable","history-restore-unavailable"].includes(x.reason)))
      return bad();
    if (items.length === 2 && (items[0]?.role !== "anchor" || items[1]?.role !== "focus" || selection.surviving !== null))
      return bad();
    if (selection.surviving) {
      if (items.length !== 1 || items[0]?.role === "caret" || items[0]?.role === selection.surviving.role) return bad();
      endpoint(selection.surviving.endpoint);
    }
  }
  return selection;
}
export function readHistoryDiagnostic(value: unknown): CommandDiagnostic {
  const observed = diagnostic(value);
  if (observed.operationIndex !== undefined) return bad();
  return observed;
}
export function readCompactChanges(value: unknown): CompactChangeSet {
  const v = row(value, ["rootListChanged", "affectedIds", "records", "selection"]);
  const b = { left: MAX_FIELDS };
  return Object.freeze({ rootListChanged: boolean(v.rootListChanged), affectedIds: array(v.affectedIds, b, id),
    records: array(v.records, b, x => compactRecord(x, b)), selection: compactSelection(v.selection, b) });
}
export function readCompactDelivery(value: unknown) {
  const v = row(value, ["context", "value"]);
  const d = row(v.value, ["version", "baseRevision", "changes"]);
  return Object.freeze({ context: context(v.context), value: Object.freeze({
    version: one(d.version, ["sdk-compact-v1"]), baseRevision: id(d.baseRevision),
    changes: readCompactChanges(d.changes),
  }) });
}
function sameScope(a: BindingContext, b: BindingContext): boolean {
  return a.documentId === b.documentId && a.lineageId === b.lineageId;
}
type Evaluated = { readonly value: BindingCommandReply; readonly disposition: "keep" | "snapshot" | "fence" };
function uncertain(code: string): BindingCommandReply {
  return Object.freeze({ kind: "outcome-uncertain", diagnostic: Object.freeze({ code }) });
}
function evaluate(value: BindingCommandReply, expected: BindingContext): Evaluated {
  try {
    const tag = kind(value);
    if (tag === "outcome-uncertain") {
      const v = row(value, ["kind", "diagnostic"]);
      return { value: Object.freeze({ kind: "outcome-uncertain", diagnostic: diagnostic(v.diagnostic) }), disposition: "fence" };
    }
    const extra = tag === "changed" || tag === "no-change" ? "changes"
      : tag === "rejected" ? "diagnostic" : tag === "snapshot-required" ? "reason" : bad();
    const v = row(value, ["kind", "context", "baseRevision", extra]);
    const c = context(v.context);
    const baseRevision = id(v.baseRevision);
    if (!sameScope(c, expected) || baseRevision !== expected.revision) return bad();
    const same = c.revision === baseRevision;
    switch (tag) {
      case "changed":
      case "no-change": {
        const result = readCompactChanges(v.changes);
        if (tag === "changed" ? same || !result.records.length
          : !same || result.records.length || result.affectedIds.length || result.rootListChanged) return bad();
        return { value: Object.freeze({ kind: tag, context: c, baseRevision, changes: result }),
          disposition: tag === "changed" ? "snapshot" : "keep" };
      }
      case "rejected": {
        const d = diagnostic(v.diagnostic);
        if (!same && d.class !== "stale-revision") return bad();
        return { value: Object.freeze({ kind: "rejected", context: c, baseRevision, diagnostic: d }),
          disposition: same && d.class !== "stale-revision" ? "keep" : "fence" };
      }
      case "snapshot-required":
        if (same) return bad();
        return { value: Object.freeze({ kind: "snapshot-required", context: c, baseRevision, reason: diagnosticToken(v.reason) }), disposition: "fence" };
      default: return bad();
    }
  } catch {
    // Authority may already have committed. Never transform an invalid
    // handoff into a definite noncommit, retry, or successful projection.
    return { value: uncertain("invalid-binding-result"), disposition: "fence" };
  }
}
const hostRefused = (reason: HostCommandReason): CommandOutcome => Object.freeze({ kind: "host-refused", reason });

function beforeEntry(options: CommandOptions): void {
  try { if (options.cancelled?.()) throw new SessionLifecycleError("cancelled"); }
  catch { throw new SessionLifecycleError("cancelled"); }
  try { if (options.authorize && !options.authorize()) throw new SessionLifecycleError("unauthorized"); }
  catch { throw new SessionLifecycleError("unauthorized"); }
}

export async function submitBatch<View, Event>(
  session: EditingSession<CommandBatch, BindingCommandReply, View, Event>,
  input: CommandBatch,
  options: CommandOptions = {},
): Promise<CommandOutcome> {
  let batch: CommandBatch;
  let checked: CommandOptions;
  try {
    batch = checkedBatch(input);
    const controls = row(options, [], ["authorize", "cancelled"]);
    if ("cancelled" in controls && typeof controls.cancelled !== "function") return bad();
    if ("authorize" in controls && typeof controls.authorize !== "function") return bad();
    checked = Object.freeze({ authorize: controls.authorize as CommandOptions["authorize"],
      cancelled: controls.cancelled as CommandOptions["cancelled"] });
  } catch {
    return hostRefused("invalid-envelope");
  }
  try {
    beforeEntry(checked);
    return await runCheckedSessionOperation(session, batch.context, batch,
      () => beforeEntry(checked), reply => evaluate(reply, batch.context));
  } catch (error) {
    if (error instanceof SessionLifecycleError
      && ["wrong-revision", "scope-mismatch", "not-ready", "busy", "disposed", "cancelled", "unauthorized", "foreign-session"].includes(error.code))
      return hostRefused(error.code as HostCommandReason);
    return uncertain("dispatch-outcome-uncertain");
  }
}

export function submitCommand<View, Event>(
  session: EditingSession<CommandBatch, BindingCommandReply, View, Event>,
  request: SingleCommand,
  options: CommandOptions = {},
): Promise<CommandOutcome> {
  try {
    const v = row(request, ["context", "operation", "selection", "history"]);
    return submitBatch(session, { context: v.context, operations: [v.operation], selection: v.selection, history: v.history } as CommandBatch, options);
  } catch {
    return Promise.resolve(hostRefused("invalid-envelope"));
  }
}
