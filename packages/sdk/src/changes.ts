import { SessionLifecycleError, captureProjectedBaseline, deliverProjectionNotice, registerSessionProjection, sessionHasFactory,
  type BindingContext, type EditingSession } from "./session.js";
import { readCompactDelivery, readProjectionSnapshot,
  type BindingCommandReply, type CommandBatch, type CommandPropertyValue, type CompactBlock, type CompactChangeSet,
  type CompactMarkAdjustment, type CompactRecord, type MarkRunInput } from "./commands.js";

export const SDK_COMPACT_DELIVERY_VERSION = "sdk-compact-v1" as const;
export type CompactDeliveryV1 = Readonly<{
  version: typeof SDK_COMPACT_DELIVERY_VERSION;
  baseRevision: string;
  changes: CompactChangeSet;
}>;
export type ProjectionBlock = Readonly<CompactBlock & {
  id: string;
  properties: readonly (readonly [string, CommandPropertyValue])[];
  childIds: readonly string[];
}>;
export type ProjectionSnapshot = Readonly<{
  rootChildIds: readonly string[];
  blocks: readonly ProjectionBlock[];
}>;
type Delta = Readonly<{
  context: BindingContext;
  baseRevision: string;
  rootListChanged: boolean;
  affectedIds: readonly string[];
  records: readonly CompactRecord[];
}>;
export type ChangeNotification =
  | Readonly<{ kind: "snapshot"; context: BindingContext; view: ProjectionSnapshot }>
  | (Readonly<{ kind: "delta" }> & Delta)
  | Readonly<{ kind: "resnapshot-required"; heldContext: BindingContext | null; reason: "session-gap" | "subscriber-failure" }>;
export interface ChangeStream {
  readonly context: BindingContext | null;
  readonly view: ProjectionSnapshot | null;
  readonly state: "needs-snapshot" | "ready" | "disposed";
  subscribe(listener: (event: ChangeNotification) => void): () => void;
  recover(): Promise<void>;
}
type ProjectedSession = EditingSession<CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
type Prepared = Readonly<{ context: BindingContext; publish: () => void }>;
const streams = new WeakMap<ProjectedSession, ChangeStream>();
const streamSessions = new WeakMap<object, ProjectedSession>();

// Only an issued facade is a member; no structural stream getter or
// caller-supplied identity participates in this internal ownership check.
export function changeStreamHasFactory(stream: object, factory: object): boolean {
  const session = streamSessions.get(stream);
  return session !== undefined && sessionHasFactory(session, factory);
}
const refuse = (): never => { throw new SessionLifecycleError("baseline-refused"); };
const frozen = <T>(items: T[]): readonly T[] => Object.freeze(items);
const same = (a: BindingContext, b: BindingContext): boolean =>
  a.documentId === b.documentId && a.lineageId === b.lineageId && a.revision === b.revision;
const sameScope = (a: BindingContext, b: BindingContext): boolean =>
  a.documentId === b.documentId && a.lineageId === b.lineageId;
// Only admitted immutable plain values reach exact equality. Avoid a
// second full serialized copy just to compare a duplicate.
function equal(a: unknown, b: unknown): boolean {
  const stack: (readonly [unknown, unknown])[] = [[a, b]];
  while (stack.length) {
    const [left, right] = stack.pop()!;
    if (left === right) continue;
    if (!left || !right || typeof left !== "object" || typeof right !== "object"
        || Array.isArray(left) !== Array.isArray(right)) return false;
    const l = left as Record<string, unknown>, r = right as Record<string, unknown>;
    const lk = Object.keys(l), rk = Object.keys(r);
    if (lk.length !== rk.length || lk.some((k, i) => k !== rk[i])) return false;
    for (const k of lk) stack.push([l[k], r[k]]);
  }
  return true;
}
// These independent local charge ceilings count each value, key and
// UTF-16 code unit. They are neither memory estimates nor wire quotas.
const MAX_DELTA_CHARGE = 16 * 1024 * 1024;
const MAX_CAPTURE_CHARGE = 128 * 1024 * 1024;
function logicalCharge(value: unknown, maximum: number): number {
  let charge = 0;
  const stack = [value];
  while (stack.length) {
    const next = stack.pop();
    charge += 1;
    if (typeof next === "string") charge += next.length;
    else if (next && typeof next === "object") {
      const row = next as Record<string, unknown>;
      for (const key of Object.keys(row)) {
        charge += key.length + 1;
        stack.push(row[key]);
      }
    }
    if (charge > maximum) refuse();
  }
  return charge;
}
const unique = (values: readonly string[]): boolean => new Set(values).size === values.length;

// Scalar coordinate conversion only. Canonical grapheme boundaries and
// inherited formatting belong to the authority, not this cache.
function scalarOffsets(text: string): Map<number, number> {
  // Local bound for the declared known text-row profile. No authority
  // quota or Unicode-grapheme decision is made here.
  if (text.length > 64 * 1024) refuse();
  const offsets = new Map<number, number>([[0, 0]]);
  let bytes = 0, units = 0;
  for (const scalar of text) {
    const cp = scalar.codePointAt(0)!;
    if (cp >= 0xd800 && cp <= 0xdfff) refuse();
    bytes += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
    units += scalar.length;
    offsets.set(bytes, units);
  }
  return offsets;
}
function runsValid(runs: readonly MarkRunInput[], offsets: Map<number, number>, sparse: boolean,
  start = 0, end = Number.MAX_SAFE_INTEGER): void {
  let at = start;
  for (const run of runs) {
    if (run.startByte < at || run.endByte <= run.startByte || run.endByte > end
        || !offsets.has(run.startByte) || !offsets.has(run.endByte) || !unique(run.marks)
        || (sparse ? !run.marks.length : run.startByte !== at)) refuse();
    at = run.endByte;
  }
  if (!sparse && at !== end) refuse();
}
function run(startByte: number, endByte: number, marks: readonly string[]): MarkRunInput {
  return Object.freeze({ startByte, endByte, marks });
}
function normalizeRuns(runs: MarkRunInput[]): readonly MarkRunInput[] {
  runs.sort((a, b) => a.startByte - b.startByte);
  const sparse: MarkRunInput[] = [];
  for (const item of runs) {
    if (item.startByte >= item.endByte || !item.marks.length) continue;
    const last = sparse.at(-1);
    if (last && last.endByte > item.startByte) refuse();
    if (last && last.endByte === item.startByte && equal(last.marks, item.marks))
      sparse[sparse.length - 1] = run(last.startByte, item.endByte, last.marks);
    else sparse.push(item);
  }
  return frozen(sparse);
}
function applyAdjustments(runs: readonly MarkRunInput[], changes: readonly CompactMarkAdjustment[],
  offsets: Map<number, number>): readonly MarkRunInput[] {
  let lastEnd = 0;
  let current = runs;
  for (const a of changes) {
    if (a.startByte < lastEnd || a.endByte <= a.startByte || !offsets.has(a.startByte) || !offsets.has(a.endByte))
      refuse();
    runsValid(a.runs, offsets, false, a.startByte, a.endByte);
    const result: MarkRunInput[] = [];
    for (const item of current) {
      if (item.startByte < a.startByte) result.push(run(item.startByte, Math.min(item.endByte, a.startByte), item.marks));
      if (item.endByte > a.endByte) result.push(run(Math.max(item.startByte, a.endByte), item.endByte, item.marks));
    }
    current = normalizeRuns([...result, ...a.runs]);
    lastEnd = a.endByte;
  }
  runsValid(current, offsets, true);
  return current;
}
function splice(block: ProjectionBlock, record: Extract<CompactRecord, { kind: "TextSplice" }>): ProjectionBlock {
  if (block.type === "group") refuse();
  const offsets = scalarOffsets(block.text);
  const start = offsets.get(record.startByte), end = offsets.get(record.endByte);
  if (start === undefined || end === undefined || start > end) return refuse();
  const insertedExtent = [...scalarOffsets(record.insertedText).keys()].at(-1)!;
  const text = block.text.slice(0, start) + record.insertedText + block.text.slice(end);
  const delta = insertedExtent - (record.endByte - record.startByte);
  const mechanical: MarkRunInput[] = [];
  for (const item of block.markRuns) {
    if (item.startByte < record.startByte) mechanical.push(run(item.startByte, Math.min(item.endByte, record.startByte), item.marks));
    if (item.endByte > record.endByte) mechanical.push(run(Math.max(item.startByte, record.endByte) + delta, item.endByte + delta, item.marks));
  }
  const markRuns = applyAdjustments(normalizeRuns(mechanical), record.markAdjustments, scalarOffsets(text));
  return Object.freeze({ ...block, text, markRuns });
}
function propertiesFor(block: CompactBlock): ProjectionBlock["properties"] {
  return block.type === "heading" ? frozen([Object.freeze(["level", block.headingLevel] as const)]) : frozen([]);
}
function validateRow(block: ProjectionBlock): void {
  if (!unique(block.childIds) || (block.type !== "group" && block.childIds.length)
    || (block.type === "group" && (block.text || block.markRuns.length))
    || (block.type !== "heading" && block.headingLevel !== 0)
    || (block.type === "heading" && (block.headingLevel < 1 || block.headingLevel > 6))
    || !equal(block.properties, propertiesFor(block))) refuse();
  runsValid(block.markRuns, scalarOffsets(block.text), true);
}
type Forest = { roots: readonly string[]; rows: Map<string, ProjectionBlock>; parents: Map<string, string | null> };
function orderedRows(model: Forest): readonly ProjectionBlock[] {
  const ordered: ProjectionBlock[] = [], stack = [...model.roots].reverse();
  const visited = new Set<string>();
  while (stack.length) {
    const id = stack.pop()!;
    if (visited.has(id)) refuse();
    visited.add(id);
    const b = blockAt(model, id);
    ordered.push(b);
    for (let i = b.childIds.length - 1; i >= 0; i--) stack.push(b.childIds[i]!);
  }
  if (ordered.length !== model.rows.size) refuse();
  return frozen(ordered);
}
function forest(view: ProjectionSnapshot, validate: boolean): Forest {
  const rows = new Map<string, ProjectionBlock>(), parents = new Map<string, string | null>();
  for (const block of view.blocks) {
    if (rows.has(block.id)) refuse();
    if (validate) validateRow(block);
    rows.set(block.id, block);
  }
  const link = (id: string, parent: string | null) => {
    if (!rows.has(id) || parents.has(id)) refuse();
    parents.set(id, parent);
  };
  view.rootChildIds.forEach(id => link(id, null));
  for (const b of rows.values()) b.childIds.forEach(id => link(id, b.id));
  // A unique parent map alone permits detached cycles. The admitted
  // flat representation is exact root/child preorder.
  const model = { roots: view.rootChildIds, rows, parents };
  const ordered = orderedRows(model);
  if (parents.size !== rows.size || ordered.some((b, i) => b !== view.blocks[i])) refuse();
  return model;
}
function blockAt(model: Forest, id: string): ProjectionBlock {
  return model.rows.get(id) ?? refuse();
}
function children(model: Forest, parent: string | null): readonly string[] {
  if (parent === null) return model.roots;
  const b = blockAt(model, parent);
  if (b.type !== "group") refuse();
  return b.childIds;
}
function setChildren(model: Forest, parent: string | null, list: string[]): void {
  if (parent === null) model.roots = frozen(list);
  else model.rows.set(parent, Object.freeze({ ...blockAt(model, parent), childIds: frozen(list) }));
}
function removeAt(model: Forest, parent: string | null, index: number, id: string): void {
  const list = [...children(model, parent)];
  if (list[index] !== id || !model.parents.has(id) || model.parents.get(id) !== parent) refuse();
  list.splice(index, 1);
  setChildren(model, parent, list);
}
function insertAt(model: Forest, parent: string | null, index: number, id: string): void {
  const list = [...children(model, parent)];
  if (index > list.length) refuse();
  list.splice(index, 0, id);
  setChildren(model, parent, list);
  model.parents.set(id, parent);
}
function stagedView(view: ProjectionSnapshot, delta: Delta): ProjectionSnapshot {
  const model = forest(view, false);
  const affected = new Set<string>();
  let rootChanged = false;
  const mark = (id: string) => { affected.add(id); };
  const parentChanged = (id: string | null) => { if (id === null) rootChanged = true; else mark(id); };
  for (const record of delta.records) {
    switch (record.kind) {
      case "Insert": {
        if (model.rows.has(record.id)) refuse();
        const b = Object.freeze({ id: record.id, ...record.block, properties: propertiesFor(record.block), childIds: frozen<string>([]) });
        validateRow(b);
        model.rows.set(record.id, b);
        insertAt(model, record.parent, record.index, record.id);
        mark(record.id); parentChanged(record.parent);
        break;
      }
      case "Move": {
        blockAt(model, record.id);
        for (let at = record.newParent; at !== null; at = model.parents.get(at) ?? null) {
          if (!model.parents.has(at) || at === record.id) refuse();
        }
        removeAt(model, record.oldParent, record.oldIndex, record.id);
        insertAt(model, record.newParent, record.newIndex, record.id);
        mark(record.id); parentChanged(record.oldParent); parentChanged(record.newParent);
        break;
      }
      case "Delete": {
        const ids: string[] = [], stack = [record.rootId];
        while (stack.length) {
          const id = stack.pop()!;
          ids.push(id);
          const childIds = blockAt(model, id).childIds;
          for (let i = childIds.length - 1; i >= 0; i--) stack.push(childIds[i]!);
        }
        if (!equal(ids, record.removedPreorder)) refuse();
        removeAt(model, record.parent, record.index, record.rootId);
        for (const id of ids) { model.rows.delete(id); model.parents.delete(id); mark(id); }
        parentChanged(record.parent);
        break;
      }
      case "TextSplice":
        model.rows.set(record.id, splice(blockAt(model, record.id), record)); mark(record.id); break;
      case "MarkRuns": {
        const row = blockAt(model, record.id);
        if (row.type === "group") refuse();
        model.rows.set(record.id, Object.freeze({ ...row,
          markRuns: applyAdjustments(row.markRuns, [record.adjustment], scalarOffsets(row.text)) }));
        mark(record.id); break;
      }
      case "Properties": {
        const row = blockAt(model, record.id), entry = record.entries[0];
        // The declared known profile has one projected heading property.
        // Unsupported payload shapes need fresh authority, not guessed schema.
        if (row.type !== "heading" || record.entries.length !== 1 || entry?.[0] !== "level"
            || typeof entry[1] !== "number") return refuse();
        const next = Object.freeze({ ...row, headingLevel: entry[1], properties: record.entries });
        validateRow(next); model.rows.set(record.id, next); mark(record.id); break;
      }
      // Special identity transformations have no reviewed cache mapping in
      // this stream profile. They cause explicit recovery without replay.
      case "Split": case "Join": return refuse();
    }
  }
  if (!delta.records.length || rootChanged !== delta.rootListChanged || !equal([...affected], delta.affectedIds)) refuse();
  const result = Object.freeze({ rootChildIds: model.roots, blocks: orderedRows(model) });
  logicalCharge({ context: delta.context, view: result }, MAX_CAPTURE_CHARGE);
  forest(result, false);
  return result;
}

function projectionDelta(context: BindingContext, baseRevision: string, changes: CompactChangeSet): Delta {
  // Selection is caller-specific; an observer receives only model records.
  const delta = Object.freeze({ context, baseRevision, rootListChanged: changes.rootListChanged,
    affectedIds: changes.affectedIds, records: changes.records });
  logicalCharge(delta, MAX_DELTA_CHARGE);
  return delta;
}

export async function attachChanges(session: ProjectedSession): Promise<ChangeStream> {
  const existing = streams.get(session);
  if (existing) {
    if (existing.state !== "ready") await existing.recover();
    return existing;
  }
  let held: BindingContext | null = null, view: ProjectionSnapshot | null = null, last: Delta | null = null;
  let state: ChangeStream["state"] = "needs-snapshot";
  type Subscriber = { receive: (event: ChangeNotification) => void; noticedGap: boolean; cursor: BindingContext | null };
  const listeners = new Set<Subscriber>();
  let notifying = false, queuedGap = false;
  const gapEvent = () => Object.freeze({ kind: "resnapshot-required" as const, heldContext: held, reason: "session-gap" as const });
  const notifyOne = (sub: Subscriber, event: ChangeNotification) => {
    if (!listeners.has(sub) || state === "disposed") return;
    if (event.kind === "resnapshot-required") {
      if (sub.noticedGap) return;
      sub.noticedGap = true;
      // The stream's installed cursor may be newer than this subscriber's
      // last delivered value if an earlier listener interrupted dispatch.
      event = Object.freeze({ ...event, heldContext: sub.cursor });
    } else if (event.kind === "snapshot") sub.noticedGap = false;
    let failed = false;
    try {
      const result: unknown = sub.receive(event);
      // This observer profile does not await or queue asynchronous
      // application. A thenable return means the subscriber needs a fresh
      // local baseline; it must not block healthy synchronous observers.
      if (result && (typeof result === "object" || typeof result === "function")
          && typeof (result as { then?: unknown }).then === "function") {
        void Promise.resolve(result).catch(() => {});
        failed = true;
      }
    } catch { failed = true; }
    if (!failed) {
      if (event.kind !== "resnapshot-required") sub.cursor = event.context;
      return;
    }
    if (!listeners.delete(sub) || event.kind === "resnapshot-required") return;
    try {
      void Promise.resolve(sub.receive(Object.freeze({ kind: "resnapshot-required",
        heldContext: sub.cursor, reason: "subscriber-failure" }))).catch(() => {});
    } catch { /* Detached already. */ }
  };
  const drainGap = () => {
    if (!queuedGap) return;
    queuedGap = false;
    for (const sub of [...listeners]) notifyOne(sub, gapEvent());
  };
  const notify = (event: ChangeNotification) => {
    if (notifying) { if (event.kind === "resnapshot-required") queuedGap = true; return; }
    notifying = true;
    try {
      for (const sub of [...listeners]) {
        if (event.kind !== "resnapshot-required" && state !== "ready") break;
        notifyOne(sub, event);
      }
      drainGap();
    } finally { notifying = false; }
  };
  const gap = () => {
    if (state === "disposed" || state === "needs-snapshot") return;
    state = "needs-snapshot";
    last = null;
    notify(gapEvent());
  };
  const duplicate = (delta: Delta) => last !== null && equal(last, delta);
  const prepare = (delta: Delta, baseline: BindingContext): Prepared => {
    if (state !== "ready" || !held || !view || !same(held, baseline)
        || !sameScope(held, delta.context) || delta.baseRevision !== held.revision
        || delta.context.revision === delta.baseRevision) return refuse();
    const next = stagedView(view, delta);
    return { context: delta.context, publish: () => {
      held = delta.context; view = next; last = delta;
      notify(Object.freeze({ kind: "delta", ...delta }));
    } };
  };
  const stream: ChangeStream = Object.freeze({
    get context() { return held; }, get view() { return view; },
    get state() { return session.state === "fenced-needs-snapshot" ? "needs-snapshot" : state; },
    subscribe(listener: (event: ChangeNotification) => void) {
      if (state === "disposed") throw new SessionLifecycleError("disposed");
      if (typeof listener !== "function") throw new SessionLifecycleError("invalid-binding");
      if (listeners.size >= 16) throw new SessionLifecycleError("listener-limit");
      const sub: Subscriber = { receive: listener, noticedGap: false, cursor: null };
      // Registration and its initial fenced view are one synchronous step.
      deliverProjectionNotice(session, () => {
        listeners.add(sub);
        const prior = notifying;
        notifying = true;
        try {
          notifyOne(sub, state === "ready" && held && view
            ? Object.freeze({ kind: "snapshot", context: held, view }) : gapEvent());
          if (!prior) drainGap();
        } finally { notifying = prior; }
      });
      return () => { listeners.delete(sub); };
    },
    async recover() { await captureProjectedBaseline(session); },
  });
  registerSessionProjection(session, {
    prepareCapture(snapshot) {
      const next = readProjectionSnapshot(snapshot.value);
      logicalCharge({ context: snapshot.context, view: next }, MAX_CAPTURE_CHARGE);
      forest(next, true);
      return { context: snapshot.context, publish() {
        held = snapshot.context; view = next; state = "ready"; last = null;
        notify(Object.freeze({ kind: "snapshot", context: held, view }));
      } };
    },
    checkDelivery(delivery) {
      const d = readCompactDelivery(delivery);
      const delta = projectionDelta(d.context, d.value.baseRevision, d.value.changes);
      return { value: delta, charge: logicalCharge(delta, MAX_DELTA_CHARGE) };
    },
    prepareDelivery(value, baseline) {
      const delta = value as Delta;
      return duplicate(delta) ? null : prepare(delta, baseline);
    },
    prepareResult(value, pending, baseline, disposition) {
      const result = value as BindingCommandReply;
      if (disposition === "snapshot" && result.kind === "changed") {
        const delta = projectionDelta(result.context, result.baseRevision, result.changes);
        if (pending.some(p => !duplicate(p as Delta) && !equal(p, delta))) return refuse();
        return prepare(delta, baseline);
      }
      if (disposition !== "keep" || pending.some(p => !duplicate(p as Delta))) return refuse();
      return null;
    },
    gap,
    stop() { state = "disposed"; held = null; view = null; last = null; listeners.clear(); },
  });
  streams.set(session, stream);
  streamSessions.set(stream, session);
  await stream.recover();
  return stream;
}
