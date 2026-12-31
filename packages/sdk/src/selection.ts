import { type BindingContext } from "./session.js";
import { type CommandEndpoint, type CommandSelection, type CompactSelection, type MappedEndpoint } from "./commands.js";
import { type ChangeNotification, type ChangeStream, type ProjectionSnapshot } from "./changes.js";

export const SDK_SELECTION_READ_VERSION = "sdk-selection-read-v1" as const;
export type SelectionStateRequest = Readonly<{ context: BindingContext; selection: CommandSelection }>;
export type CommandAvailability = Readonly<{ undo: boolean; redo: boolean }>;
export type SelectionReadDiagnostic = Readonly<{ code: string; reason?: string }>;
export type SelectionStateReply =
  | Readonly<{ kind: "read"; context: BindingContext; selection: CompactSelection;
      activeMarks: readonly string[]; availability: CommandAvailability }>
  | Readonly<{ kind: "refused"; context: BindingContext; diagnostic: SelectionReadDiagnostic }>;
export interface SelectionStateReader {
  readonly version: typeof SDK_SELECTION_READ_VERSION;
  // Host-injected read-only authority. This never delegates to command
  // dispatch, invents history, applies marks, or resolves native positions locally.
  read(request: SelectionStateRequest): SelectionStateReply | Promise<SelectionStateReply>;
}
export type SelectionReadReason = "invalid-envelope" | "not-ready" | "scope-mismatch" | "wrong-revision"
  | "busy" | "disposed" | "stale-read" | "read-failed" | "invalid-binding-result";
export type SelectionReadResult = SelectionStateReply | Readonly<{ kind: "host-refused"; reason: SelectionReadReason }>;
export type SelectionUnavailableReason =
  | "initial-read" | "revision-advanced" | "stream-gap" | "block-removed" | "selection-unresolved" | "disposed";
type Unavailable = Readonly<{ kind: "unavailable"; context: BindingContext | null; reason: SelectionUnavailableReason }>;
type Known<T> = Readonly<{ kind: "known"; context: BindingContext; value: T }>;
export type LostSelectionRole = Readonly<{ role: "caret" | "anchor" | "focus"; blockId: string }>;
export type LostSelection = Readonly<{ kind: "lost"; context: BindingContext; reason: "block-removed";
  affected: readonly LostSelectionRole[] }>;
export interface SelectionChannelValues {
  readonly selection: Known<CompactSelection> | LostSelection | Unavailable;
  readonly marks: Known<readonly string[]> | Unavailable;
  readonly availability: Known<CommandAvailability> | Unavailable;
}
export type SelectionChannel = keyof SelectionChannelValues;
export interface SelectionObserver {
  state<K extends SelectionChannel>(channel: K): SelectionChannelValues[K];
  subscribe<K extends SelectionChannel>(channel: K, listener: (value: SelectionChannelValues[K]) => void): () => void;
  read(request: SelectionStateRequest): Promise<SelectionReadResult>;
  dispose(): void;
}
export class SelectionStateError extends Error {
  constructor(readonly code: "unsupported-reader" | "invalid-channel" | "invalid-listener" | "listener-limit" | "disposed") {
    super(code);
    this.name = "SelectionStateError";
  }
}

const CHANNELS = ["selection", "marks", "availability"] as const;
const MAX_LISTENERS = 16;
// Finite host presentation shape; not engine or transport quotas.
const MAX_READ_STRING_UNITS = 4096;
const MAX_MARKS = 128;
type Row = Record<string, unknown>;
const malformed = (): never => { throw new Error("invalid-selection-shape"); };
function row(value: unknown, keys: readonly string[], optional: readonly string[] = []): Row {
  if (!value || typeof value !== "object" || Array.isArray(value)
      || ![Object.prototype, null].includes(Object.getPrototypeOf(value))) return malformed();
  const own = Reflect.ownKeys(value);
  if (own.some(k => typeof k !== "string" || (!keys.includes(k) && !optional.includes(k)))
      || keys.some(k => !own.includes(k))) return malformed();
  const result: Row = Object.create(null);
  for (const key of own as string[]) {
    const item = Object.getOwnPropertyDescriptor(value, key);
    if (!item || !("value" in item) || !item.enumerable) return malformed();
    result[key] = item.value;
  }
  return result;
}
function tag(value: unknown): string {
  if (!value || typeof value !== "object") return malformed();
  const item = Object.getOwnPropertyDescriptor(value, "kind");
  return item && "value" in item ? string(item.value) : malformed();
}
function string(value: unknown): string {
  return typeof value === "string" && value.length > 0 && value.length <= MAX_READ_STRING_UNITS ? value : malformed();
}
function token(value: unknown): string {
  const text = string(value);
  return text.length <= 128 && /^[a-z0-9][a-z0-9-]*$/.test(text) ? text : malformed();
}
function integer(value: unknown, nonnegative = false): number {
  return typeof value === "number" && Number.isSafeInteger(value) && (!nonnegative || value >= 0) ? value : malformed();
}
function bool(value: unknown): boolean { return typeof value === "boolean" ? value : malformed(); }
function one<T extends string>(value: unknown, choices: readonly T[]): T {
  return typeof value === "string" && (choices as readonly string[]).includes(value) ? value as T : malformed();
}
function array<T>(value: unknown, maximum: number, parse: (item: unknown) => T): readonly T[] {
  if (!Array.isArray(value) || Object.getPrototypeOf(value) !== Array.prototype
      || value.length > maximum || Reflect.ownKeys(value).length !== value.length + 1) return malformed();
  const result: T[] = [];
  for (let i = 0; i < value.length; i++) {
    const item = Object.getOwnPropertyDescriptor(value, String(i));
    if (!item || !("value" in item)) return malformed();
    result.push(parse(item.value));
  }
  return Object.freeze(result);
}
function context(value: unknown): BindingContext {
  const v = row(value, ["documentId", "lineageId", "revision"]);
  return Object.freeze({ documentId: string(v.documentId), lineageId: string(v.lineageId), revision: string(v.revision) });
}
const sameScope = (a: BindingContext, b: BindingContext): boolean =>
  a.documentId === b.documentId && a.lineageId === b.lineageId;
const same = (a: BindingContext, b: BindingContext): boolean => sameScope(a, b) && a.revision === b.revision;
const equal = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
function inputEndpoint(value: unknown): CommandEndpoint {
  const v = row(value, ["blockId", "offset", "affinity"]);
  const offset = row(v.offset, ["unit", "position"]);
  return Object.freeze({ blockId: string(v.blockId), offset: Object.freeze({
    unit: one(offset.unit, ["utf8-byte", "utf16-code-unit", "grapheme-ordinal"]), position: integer(offset.position),
  }), affinity: one(v.affinity, ["before", "after"]) });
}
function inputSelection(value: unknown): CommandSelection {
  switch (tag(value)) {
    case "unrequested": row(value, ["kind"]); return Object.freeze({ kind: "unrequested" });
    case "caret": {
      const v = row(value, ["kind", "endpoint"]); return Object.freeze({ kind: "caret", endpoint: inputEndpoint(v.endpoint) });
    }
    case "range": {
      const v = row(value, ["kind", "anchor", "focus"]);
      return Object.freeze({ kind: "range", anchor: inputEndpoint(v.anchor), focus: inputEndpoint(v.focus) });
    }
    default: return malformed();
  }
}
function checkedRequest(value: unknown): SelectionStateRequest {
  const v = row(value, ["context", "selection"]);
  return Object.freeze({ context: context(v.context), selection: inputSelection(v.selection) });
}
type EndpointRole = LostSelectionRole["role"];
function requestedEndpoint(selection: CommandSelection, role: EndpointRole): CommandEndpoint | null {
  if (selection.kind === "caret" && role === "caret") return selection.endpoint;
  if (selection.kind === "range" && (role === "anchor" || role === "focus")) return selection[role];
  return null;
}
function endpoint(value: unknown, requested: CommandEndpoint | null, view: ProjectionSnapshot): MappedEndpoint {
  const v = row(value, ["blockId", "utf8Byte", "utf16CodeUnit", "graphemeOrdinal", "affinity", "adjusted", "lastMechanicalByte"]);
  const id = string(v.blockId);
  const block = view.blocks.find(b => b.id === id);
  if (requested?.blockId !== id || requested.affinity !== v.affinity || !block || block.type === "group") return malformed();
  // Numeric units and affinity are actual authority results. No offset
  // conversion or grapheme/mark computation belongs in this layer.
  return Object.freeze({ blockId: id, utf8Byte: integer(v.utf8Byte, true), utf16CodeUnit: integer(v.utf16CodeUnit, true),
    graphemeOrdinal: integer(v.graphemeOrdinal, true), affinity: one(v.affinity, ["before", "after"]),
    adjusted: bool(v.adjusted), lastMechanicalByte: integer(v.lastMechanicalByte, true) });
}
function outputSelection(value: unknown, request: CommandSelection, view: ProjectionSnapshot): CompactSelection {
  switch (tag(value)) {
    case "unrequested":
      row(value, ["kind"]);
      return request.kind === "unrequested" ? Object.freeze({ kind: "unrequested" }) : malformed();
    case "mapped-caret": {
      const v = row(value, ["kind", "endpoint"]);
      return Object.freeze({ kind: "mapped-caret", endpoint: endpoint(v.endpoint, requestedEndpoint(request, "caret"), view) });
    }
    case "mapped-range": {
      const v = row(value, ["kind", "anchor", "focus", "direction"]);
      return Object.freeze({ kind: "mapped-range", anchor: endpoint(v.anchor, requestedEndpoint(request, "anchor"), view),
        focus: endpoint(v.focus, requestedEndpoint(request, "focus"), view), direction: one(v.direction, ["forward", "backward", "collapsed"]) });
    }
    case "unresolved": {
      const v = row(value, ["kind", "affected", "surviving"]);
      const affected = array(v.affected, 2, item => {
        const r = row(item, ["role", "reason"]);
        const role = one(r.role, ["caret", "anchor", "focus"]);
        if (requestedEndpoint(request, role) === null) return malformed();
        return Object.freeze({ role, reason: token(r.reason) });
      });
      if (!affected.length || new Set(affected.map(a => a.role)).size !== affected.length) return malformed();
      let surviving: Extract<CompactSelection, {kind: "unresolved"}>["surviving"] = null;
      if (v.surviving !== null) {
        const r = row(v.surviving, ["role", "endpoint"]);
        const role = one(r.role, ["anchor", "focus"]);
        if (affected.some(a => a.role === role) || request.kind !== "range" || affected.length !== 1) return malformed();
        surviving = Object.freeze({ role, endpoint: endpoint(r.endpoint, requestedEndpoint(request, role), view) });
      } else if (request.kind === "range" && affected.length !== 2) return malformed();
      return Object.freeze({ kind: "unresolved", affected, surviving });
    }
    default: return malformed();
  }
}
function checkedReply(value: unknown, request: SelectionStateRequest, view: ProjectionSnapshot): SelectionStateReply {
  if (tag(value) === "refused") {
    const v = row(value, ["kind", "context", "diagnostic"]);
    const c = context(v.context), d = row(v.diagnostic, ["code"], ["reason"]);
    if (!same(c, request.context)) return malformed();
    return Object.freeze({ kind: "refused", context: c, diagnostic: Object.freeze({
      code: token(d.code), ...("reason" in d ? { reason: token(d.reason) } : {}),
    }) });
  }
  const v = row(value, ["kind", "context", "selection", "activeMarks", "availability"]);
  if (v.kind !== "read") return malformed();
  const c = context(v.context);
  if (!same(c, request.context)) return malformed();
  const selection = outputSelection(v.selection, request.selection, view);
  const activeMarks = array(v.activeMarks, MAX_MARKS, token);
  if (new Set(activeMarks).size !== activeMarks.length
      || ((selection.kind === "unresolved" || selection.kind === "unrequested") && activeMarks.length)) return malformed();
  const a = row(v.availability, ["undo", "redo"]);
  return Object.freeze({ kind: "read", context: c, selection, activeMarks, availability: Object.freeze({
    undo: bool(a.undo), redo: bool(a.redo),
  }) });
}

const unavailable = (context: BindingContext | null, reason: SelectionUnavailableReason): Unavailable =>
  Object.freeze({ kind: "unavailable", context, reason });
const known = <T>(context: BindingContext, value: T): Known<T> => Object.freeze({ kind: "known", context, value });
const refusal = (reason: SelectionReadReason): SelectionReadResult => Object.freeze({ kind: "host-refused", reason });
function roles(selection: CompactSelection): readonly LostSelectionRole[] {
  switch (selection.kind) {
    case "mapped-caret": return [{ role: "caret", blockId: selection.endpoint.blockId }];
    case "mapped-range": return [{ role: "anchor", blockId: selection.anchor.blockId }, { role: "focus", blockId: selection.focus.blockId }];
    case "unresolved": return selection.surviving ? [{ role: selection.surviving.role, blockId: selection.surviving.endpoint.blockId }] : [];
    case "unrequested": return [];
  }
}
type MutableValues = { -readonly [K in SelectionChannel]: SelectionChannelValues[K] };
type Sub = { channel: SelectionChannel; deliver: (value: SelectionChannelValues[SelectionChannel]) => void;
  last: SelectionChannelValues[SelectionChannel] | null };
export function observeSelection(stream: ChangeStream, reader: SelectionStateReader): SelectionObserver {
  if (!reader || reader.version !== SDK_SELECTION_READ_VERSION || typeof reader.read !== "function")
    throw new SelectionStateError("unsupported-reader");
  let closed = false, busy = false, emitting = false, inReaderEntry = false;
  let streamEpoch = 0, publication = 0;
  let observedContext: BindingContext | null = null;
  let observedView: ProjectionSnapshot | null = null;
  let values: MutableValues = {
    selection: unavailable(null, "initial-read"), marks: unavailable(null, "initial-read"),
    availability: unavailable(null, "initial-read"),
  };
  const subscribers = new Set<Sub>();
  const isClosed = () => closed || stream.state === "disposed";
  const current = <K extends SelectionChannel>(name: K): SelectionChannelValues[K] => {
    if (isClosed()) return unavailable(null, "disposed");
    const c = stream.context;
    if (stream.state !== "ready") {
      const prior = values[name];
      return prior.kind === "unavailable" && prior.reason === "stream-gap"
        ? prior : unavailable(observedContext, "stream-gap");
    }
    // A prior document subscriber can run after atomic view publication but
    // before this observer's callback. Never present the old state as ready.
    if (!c || !observedContext || !same(c, observedContext))
      return unavailable(c, "revision-advanced");
    // A new explicit capture can retain the same opaque revision. Its
    // admitted immutable view identity still represents a separate reset.
    if (stream.view !== observedView) return unavailable(c, "initial-read");
    return values[name];
  };
  const channel = (name: unknown): name is SelectionChannel =>
    typeof name === "string" && (CHANNELS as readonly string[]).includes(name);
  const emit = () => {
    if (emitting || inReaderEntry || isClosed()) return;
    emitting = true;
    try {
      let version: number;
      do {
        version = publication;
        for (const sub of [...subscribers]) {
          if (isClosed() || version !== publication) break;
          if (!subscribers.has(sub)) continue;
          const value = current(sub.channel);
          if (equal(sub.last, value)) continue;
          sub.last = value;
          try {
            const result: unknown = sub.deliver(value);
            if (result && (typeof result === "object" || typeof result === "function")
                && typeof (result as { then?: unknown }).then === "function") {
              subscribers.delete(sub);
              void Promise.resolve(result).catch(() => {});
            }
          } catch { subscribers.delete(sub); }
        }
      } while (!isClosed() && version !== publication);
    } finally { emitting = false; }
  };
  const publish = (next: MutableValues) => {
    if (isClosed()) return;
    values = next;
    publication++;
    emit();
  };
  const onStream = (event: ChangeNotification): void => {
    if (isClosed()) return;
    streamEpoch++;
    observedContext = event.kind === "resnapshot-required" ? event.heldContext : event.context;
    observedView = event.kind === "resnapshot-required" ? null : stream.view;
    if (event.kind === "resnapshot-required") {
      const u = unavailable(event.heldContext, "stream-gap");
      publish({ selection: u, marks: u, availability: u });
      return;
    }
    if (event.kind === "snapshot") {
      const u = unavailable(event.context, "initial-read");
      publish({ selection: u, marks: u, availability: u });
      return;
    }
    const u = unavailable(event.context, "revision-advanced");
    const next: MutableValues = { selection: u, marks: u, availability: u };
    if (values.selection.kind === "known") {
      const view = stream.view;
      const affected = roles(values.selection.value).filter(r => !view?.blocks.some(b => b.id === r.blockId));
      if (affected.length) {
        next.selection = Object.freeze({ kind: "lost", context: event.context, reason: "block-removed",
          affected: Object.freeze(affected.map(r => Object.freeze(r))) });
        next.marks = unavailable(event.context, "block-removed");
      }
    }
    // No prior selection/availability result applies to a new revision.
    publish(next);
  };
  const detach = stream.subscribe(onStream);
  const observer: SelectionObserver = Object.freeze({
    state<K extends SelectionChannel>(name: K): SelectionChannelValues[K] {
      if (!channel(name)) throw new SelectionStateError("invalid-channel");
      return current(name);
    },
    subscribe<K extends SelectionChannel>(name: K, listener: (value: SelectionChannelValues[K]) => void) {
      if (isClosed()) throw new SelectionStateError("disposed");
      if (!channel(name)) throw new SelectionStateError("invalid-channel");
      if (typeof listener !== "function") throw new SelectionStateError("invalid-listener");
      if (subscribers.size >= MAX_LISTENERS) throw new SelectionStateError("listener-limit");
      const sub: Sub = { channel: name, deliver: value => listener(value as SelectionChannelValues[K]), last: null };
      subscribers.add(sub);
      publication++;
      emit();
      return () => { subscribers.delete(sub); };
    },
    async read(input: SelectionStateRequest): Promise<SelectionReadResult> {
      if (isClosed()) return refusal("disposed");
      if (busy || emitting) return refusal("busy");
      let request: SelectionStateRequest;
      try { request = checkedRequest(input); }
      catch { return refusal("invalid-envelope"); }
      const c = stream.context, view = stream.view;
      if (stream.state !== "ready" || !c || !view || !observedContext
          || !same(c, observedContext) || view !== observedView) return refusal("not-ready");
      if (!sameScope(c, request.context)) return refusal("scope-mismatch");
      if (c.revision !== request.context.revision) return refusal("wrong-revision");
      const epoch = streamEpoch;
      const stillCurrent = () => stream.state === "ready" && stream.context !== null
        && same(stream.context, request.context) && streamEpoch === epoch
        && stream.view === view && observedView === view;
      busy = true;
      try {
        let pending: SelectionStateReply | Promise<SelectionStateReply>;
        try {
          inReaderEntry = true;
          pending = reader.read(request);
        } catch {
          return refusal(isClosed() ? "disposed" : !stillCurrent() ? "stale-read" : "read-failed");
        } finally { inReaderEntry = false; emit(); }
        let raw: SelectionStateReply;
        try { raw = await pending; }
        catch { return refusal(isClosed() ? "disposed" : !stillCurrent() ? "stale-read" : "read-failed"); }
        if (isClosed()) return refusal("disposed");
        if (!stillCurrent()) return refusal("stale-read");
        let result: SelectionStateReply;
        try { result = checkedReply(raw, request, view); }
        catch { return refusal("invalid-binding-result"); }
        if (isClosed()) return refusal("disposed");
        if (!stillCurrent()) return refusal("stale-read");
        if (result.kind === "read") {
          const availability = known(result.context, result.availability);
          // Unrequested selection is an opt-in availability-only read,
          // not an instruction to erase the current same-revision caret.
          if (result.selection.kind === "unrequested") publish({ ...values, availability });
          else publish({
            selection: known(result.context, result.selection),
            marks: result.selection.kind === "mapped-caret" || result.selection.kind === "mapped-range"
              ? known(result.context, result.activeMarks) : unavailable(result.context, "selection-unresolved"),
            availability,
          });
        }
        return result;
      } finally { busy = false; }
    },
    dispose() {
      if (closed) return;
      closed = true;
      observedContext = null;
      observedView = null;
      subscribers.clear();
      detach();
      const u = unavailable(null, "disposed");
      values = { selection: u, marks: u, availability: u };
    },
  });
  return observer;
}
