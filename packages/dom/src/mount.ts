// First explicitly narrow standalone DOM attachment. The caller supplies the
// session; the SDK owns accepted state, dispatch and stream continuity.
import { attachChanges, submitBatch, observeSelection, SDK_SELECTION_READ_VERSION, type SelectionStateReader, type SelectionObserver, type BindingContext, type BindingCommandReply,
  type CommandBatch, type CommandOutcome, type CompactDeliveryV1, type EditingSession,
  type ChangeStream, type ChangeNotification, type ProjectionSnapshot } from "../../sdk/src/index.js";
import { createKeyedReconciler, matchesKeyedMutationRecords, type KeyedSelectionLeaf } from "./reconcile.js";
import { captureBeforeInput, admitsBeforeInput, sameNativeInput } from "./input/before-input.js";

type Session = EditingSession<CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
export type DomMountState = "mounting" | "ready" | "needs-snapshot" | "unsupported" | "detached" | "disposed";
export class DomMountError extends Error {
  constructor(readonly code: "invalid-root" | "root-in-use" | "session-in-use" | "baseline-refused" | "detached") {
    super(code); this.name = "DomMountError";
  }
}
export interface DomAttachment {
  readonly element: HTMLElement;
  readonly ready: Promise<void>;
  readonly state: DomMountState;
  /** Current admitted ready context, not an inferred authority revision. */
  readonly context: BindingContext | null;
  readonly editable: boolean;
  readonly lastOutcome: CommandOutcome | null;
  setEditable(value: boolean): void;
  recover(): Promise<void>;
  /** Retires only this attachment; the caller owns the injected session. */
  dispose(): void;
}
export type DomMountOptions = Readonly<{
  editable?: boolean; label?: string;
  /** Explicit read-only stable projection; does not qualify multi-block input. */
  projection?: "keyed-unmarked";
  /** Opt in to a checked authority read before one admitted native replacement. */
  input?: Readonly<{ kind: "checked-beforeinput"; reader: SelectionStateReader }>;
}>;
type Held = Readonly<{ context: BindingContext; view: ProjectionSnapshot; blockId: string; text: Text; value: string }>;
const roots = new WeakMap<HTMLElement, object>(), sessions = new WeakMap<Session, object>();
const marker = "data-solace-dom-root";
/** @internal Scoped selection-map registration only; no new document owner. */
export type KeyedSelectionAccess = Readonly<{
  stream: ChangeStream; context: BindingContext; view: ProjectionSnapshot; element: HTMLElement;
  leafById(id: string): KeyedSelectionLeaf | null; leafByNode(node: Node): KeyedSelectionLeaf | null;
}>;
type SelectionClaim = Readonly<{kind: "claimed"; current(): KeyedSelectionAccess | null; release(): void}>
  | Readonly<{kind: "refused"; reason: "unsupported-mount" | "not-ready" | "already-attached"}>;
const selectionOwners = new WeakMap<DomAttachment, (retire: () => void) => SelectionClaim>();
/** @internal The explicit selection mapper may claim only a genuine keyed mount. */
export function claimKeyedSelectionOwner(attachment: DomAttachment, retire: () => void): SelectionClaim {
  return selectionOwners.get(attachment)?.(retire) ?? {kind: "refused", reason: "unsupported-mount"};
}
const same = (a: BindingContext, b: BindingContext) =>
  a.documentId === b.documentId && a.lineageId === b.lineageId && a.revision === b.revision;

function scalars(value: string): boolean {
  for (const ch of value) { const cp = ch.codePointAt(0)!; if (cp >= 0xd800 && cp <= 0xdfff) return false; }
  return true;
}
function byteOffset(value: string, unit: number): number | null {
  if (!Number.isSafeInteger(unit) || unit < 0 || unit > value.length) return null;
  const prefix = value.slice(0, unit);
  return scalars(prefix) ? new TextEncoder().encode(prefix).length : null;
}
function plain(view: ProjectionSnapshot) {
  const b = view.blocks[0];
  return view.blocks.length === 1 && view.rootChildIds.length === 1 && b
    && view.rootChildIds[0] === b.id && b.type === "paragraph" && b.headingLevel === 0
    && b.markRuns.length === 0 && b.properties.length === 0 && b.childIds.length === 0
    && b.text.length > 0 && b.text.length <= 64 * 1024 && scalars(b.text) && !/[\r\n]/.test(b.text) ? b : null;
}

/**
 * Mount one nonempty, unmarked paragraph in a light-DOM caller container.
 * Only a trusted cancelable, collapsed non-IME insertText with an exact
 * single registered Text-node target and matching live selection is admitted.
 * Unsupported/dirty routes never become document operations. Explicit
 * disposal is required before host removal/remount; every observed disconnected
 * checkpoint retires input ownership. No global parent observer is installed.
 * The optional keyed-unmarked mode renders admitted group/paragraph structure
 * read-only, with the same root/session ownership and no native input mapping.
 * Explicit checked-beforeinput additionally admits a native selected replacement
 * and a collapsed backward delete with an actual exact target range; the caller
 * supplies the canonical reader. It does not infer graphemes or IME intent.
 */
export function mountDom(root: HTMLElement, session: Session, options: DomMountOptions = {}): DomAttachment {
  const doc = root.ownerDocument, win = doc.defaultView;
  if (!win || !(root instanceof win.HTMLElement) || !root.isConnected || root.getRootNode() !== doc
      || root === doc.body || root === doc.documentElement || root.isContentEditable)
    throw new DomMountError("invalid-root");
  if (roots.has(root)) throw new DomMountError("root-in-use");
  if (sessions.has(session)) throw new DomMountError("session-in-use");
  if (session.state === "disposed" || session.state === "disposing") throw new DomMountError("invalid-root");
  for (let p: HTMLElement | null = root.parentElement; p; p = p.parentElement) {
    if (roots.has(p)) throw new DomMountError("root-in-use");
  }
  if (root.querySelector("[" + marker + "]")) throw new DomMountError("root-in-use");
  const keyed = options.projection === "keyed-unmarked";
  const checked = options.input;
  if ((checked !== undefined && (keyed || !checked || checked.kind !== "checked-beforeinput"
      || !checked.reader || checked.reader.version !== SDK_SELECTION_READ_VERSION || typeof checked.reader.read !== "function"))
      || (options.projection !== undefined && !keyed) || (keyed && options.editable === true)
      || (options.editable !== undefined && typeof options.editable !== "boolean")
      || (options.label !== undefined && (typeof options.label !== "string" || !options.label.trim())))
    throw new DomMountError("invalid-root");

  const owner = Object.freeze({}), ownerWindow = win;
  roots.set(root, owner); sessions.set(session, owner);
  const element = doc.createElement("div");
  element.setAttribute(marker, "");
  element.setAttribute("role", keyed ? "region" : "textbox");
  if (!keyed) element.setAttribute("aria-multiline", "false");
  element.setAttribute("aria-label", options.label ?? (keyed ? "Document projection" : "Document editing surface"));
  element.contentEditable = "false";
  const renderer = keyed ? createKeyedReconciler(element) : null;
  let state: DomMountState = "mounting", allowed = options.editable === true;
  let stream: ChangeStream | null = null, unsubscribe: (() => void) | null = null;
  let held: Held | null = null, work: object | null = null, last: CommandOutcome | null = null;
  let queuedTimer: number | null = null, permission = Object.freeze({});
  let observer: MutationObserver | null = null;
  let inputObserver: SelectionObserver | null = null;
  let selectionOwner: { readonly token: object; readonly retire: () => void } | null = null;

  const terminal = () => state === "disposed" || state === "detached";
  function cancelUnstarted(): void {
    if (queuedTimer === null) return;
    ownerWindow.clearTimeout(queuedTimer);
    queuedTimer = null; work = null;
  }
  function retire(next: "detached" | "disposed"): void {
    if (state === "disposed" || (state === "detached" && next === "detached")) return;
    cancelUnstarted(); state = next; work = null; held = null; renderer?.retire();
    const selection = selectionOwner; selectionOwner = null;
    try { selection?.retire(); } catch { /* Retirement cannot prevent owned DOM cleanup. */ }
    inputObserver?.dispose(); inputObserver = null;
    element.removeEventListener("beforeinput", beforeInput);
    element.removeEventListener("input", input);
    element.removeEventListener("paste", unsupported);
    element.removeEventListener("drop", unsupported);
    element.removeEventListener("compositionstart", composing);
    observer?.disconnect(); observer = null;
    const detach = unsubscribe; unsubscribe = null; detach?.();
    if (roots.get(root) === owner) roots.delete(root);
    if (sessions.get(session) === owner) sessions.delete(session);
    // Host explicitly disposes only this child. Retirement on disconnected
    // input never writes a stale detached editor.
    if (next === "disposed" && element.parentNode === root) root.removeChild(element);
  }
  function connected(): boolean {
    if (terminal()) return false;
    if (!root.isConnected || !element.isConnected || element.parentNode !== root
        || root.getRootNode() !== doc || roots.get(root) !== owner || sessions.get(session) !== owner
        || session.state === "disposing" || session.state === "disposed") { retire("detached"); return false; }
    return true;
  }
  function cleanDom(value: Held): boolean {
    return element.childNodes.length === 1 && element.firstChild === value.text && value.text.data === value.value;
  }
  function current(): Held | null {
    if (!connected() || state !== "ready" || session.state !== "ready" || stream?.state !== "ready"
        || !held || !stream.context || !same(stream.context, held.context) || stream.view !== held.view) return null;
    return held;
  }
  function currentKeyed(): BindingContext | null {
    if (!renderer || !connected() || state !== "ready" || session.state !== "ready" || stream?.state !== "ready"
        || !renderer.context || !stream.context || !same(renderer.context, stream.context) || renderer.view !== stream.view) return null;
    return renderer.context;
  }
  function paintEditable(value: boolean): void {
    if (!connected()) return;
    const next = value ? "true" : "false";
    if (element.contentEditable !== next) {
      element.contentEditable = next;
      observer?.takeRecords(); // only the just-completed owned synchronous write
    }
  }
  function hold(next: "needs-snapshot" | "unsupported"): void {
    if (!connected()) return;
    cancelUnstarted(); state = next; paintEditable(false);
  }
  function detect(records: MutationRecord[]): void {
    if (!connected()) return;
    if (records.some(r => r.target === element || element.contains(r.target))
        || (held && !cleanDom(held))) hold("needs-snapshot");
  }
  function drain(): void { if (observer) detect(observer.takeRecords()); }
  function editableNow(): boolean {
    drain();
    if (renderer) { paintEditable(false); return false; }
    const c = current();
    if (c && !cleanDom(c)) { hold("needs-snapshot"); return false; }
    if (!c) { paintEditable(false); return false; }
    const enabled = allowed && (!checked || inputObserver !== null);
    paintEditable(enabled);
    return enabled;
  }

  function accept(snapshot: boolean): void {
    if (!connected() || !stream) return;
    if (!snapshot) {
      drain();
      if (state !== "ready" || !held || !cleanDom(held)) { hold("needs-snapshot"); return; }
    }
    const view = stream.view, context = stream.context;
    if (stream.state !== "ready" || session.state !== "ready" || !view || !context) { hold("needs-snapshot"); return; }
    const row = plain(view);
    if (!row) { hold("unsupported"); return; }
    // Explicit admitted snapshots may restore a previously dirty subtree.
    // A normal delta can only update the already registered Text node.
    let text: Text;
    if (held && element.childNodes.length === 1 && element.firstChild === held.text) text = held.text;
    else if (snapshot) { text = doc.createTextNode(row.text); element.replaceChildren(text); }
    else { hold("needs-snapshot"); return; }
    if (text.data !== row.text) text.data = row.text;
    held = Object.freeze({ context, view, blockId: row.id, text, value: row.text });
    observer?.takeRecords();
    state = "ready"; paintEditable(allowed && (!checked || inputObserver !== null));
  }
  function acceptKeyed(event: Exclude<ChangeNotification, { kind: "resnapshot-required" }>): void {
    if (!connected() || !renderer || !stream || stream.state !== "ready" || session.state !== "ready" || !stream.view || !stream.context
        || !same(event.context, stream.context)) { hold("needs-snapshot"); return; }
    if (event.kind === "delta") {
      drain();
      if (state !== "ready") return;
    } else {
      // Only an actual admitted complete recovery may replace a dirty display.
      if (event.view !== stream.view) { hold("needs-snapshot"); return; }
      observer?.takeRecords();
    }
    try {
      const result = event.kind === "snapshot" ? renderer.snapshot(event.context, event.view) : renderer.delta(event, stream.view);
      if (result.kind !== "applied") {
        hold(event.kind === "snapshot" && result.kind === "unsupported" ? "unsupported" : "needs-snapshot"); return;
      }
      if (!matchesKeyedMutationRecords(observer?.takeRecords() ?? [], result.mutations)) { hold("needs-snapshot"); return; }
      state = "ready"; paintEditable(false);
    } catch { hold("needs-snapshot"); }
  }
  function receive(event: ChangeNotification): void {
    if (!connected()) return;
    if (event.kind === "resnapshot-required") { hold("needs-snapshot"); return; }
    if (!stream || !stream.context || !same(event.context, stream.context)) { hold("needs-snapshot"); return; }
    if (renderer) acceptKeyed(event); else accept(event.kind === "snapshot");
  }
  async function connect(): Promise<void> {
    try {
      const attached = await attachChanges(session);
      if (!connected()) throw new DomMountError("detached");
      stream = attached;
      const detach = stream.subscribe(receive);
      if (terminal()) { detach(); throw new DomMountError("detached"); }
      unsubscribe = detach;
      if (checked) { inputObserver = observeSelection(stream, checked.reader); editableNow(); }
    } catch (error) {
      if (!terminal()) hold("needs-snapshot");
      if (error instanceof DomMountError) throw error;
      throw new DomMountError("baseline-refused");
    }
  }

  function restoreCaret(result: CommandOutcome): void {
    if (result.kind !== "changed" || result.changes.selection.kind !== "mapped-caret"
        || doc.activeElement !== element || !editableNow()) return;
    const c = current(), endpoint = result.changes.selection.endpoint;
    if (!c || !same(c.context, result.context) || endpoint.blockId !== c.blockId
        || byteOffset(c.value, endpoint.utf16CodeUnit) !== endpoint.utf8Byte) return;
    const selected = doc.getSelection();
    if (selected) selected.collapse(c.text, endpoint.utf16CodeUnit);
  }
  function beforeInput(event: Event): void {
    if (!connected() || event.target !== element) return;
    // Do not let native defaults create document state, even on refusal.
    if (!event.cancelable) { hold("needs-snapshot"); return; }
    event.preventDefault();
    const e = event as InputEvent;
    if (checked) { checkedInput(e); return; }
    if (!e.isTrusted || e.isComposing || e.inputType !== "insertText" || work || !editableNow()) return;
    const data = e.data;
    if (typeof data !== "string" || !data.length || data.length > 1024 || !scalars(data)
        || new TextEncoder().encode(data).length > 1024 || /[\r\n]/.test(data)) return;
    const c = current(), selected = doc.getSelection();
    if (!c || !selected || doc.activeElement !== element || !selected.isCollapsed
        || selected.anchorNode !== c.text || selected.focusNode !== c.text) return;
    const ranges = e.getTargetRanges();
    if (ranges.length !== 1) return;
    const target = ranges[0]!;
    const start = selected.anchorOffset;
    if (selected.focusOffset !== start || target.startContainer !== c.text || target.endContainer !== c.text
        || target.startOffset !== start || target.endOffset !== start) return;
    const byte = byteOffset(c.value, start);
    if (byte === null) return;
    const batch: CommandBatch = {
      context: c.context, operations: [{ kind: "replace-text", id: c.blockId, startByte: byte, endByte: byte, text: data }],
      selection: { kind: "caret", endpoint: { blockId: c.blockId, offset: { unit: "utf16-code-unit", position: start }, affinity: "after" } },
      history: { kind: "command" },
    };
    const token = Object.freeze({}), capturedPermission = permission; work = token;
    const cancelled = () => !connected() || work !== token;
    const authorize = () => {
      drain();
      return !cancelled() && allowed && permission === capturedPermission && current() === c && cleanDom(c);
    };
    // A native dispatch can run Promise microtasks between listeners. One
    // owner-document task offers the already captured ordinary proposal after
    // dispatch, so a later host listener can revoke it before authority entry.
    // No timer guesses an IME result and no latency guarantee is implied.
    // The actual SDK repeats both checks immediately before authority entry.
    try {
      queuedTimer = ownerWindow.setTimeout(() => {
        if (work !== token) return;
        queuedTimer = null;
        void (async () => {
          try {
            if (!authorize()) return;
            const result = await submitBatch(session, batch, { cancelled, authorize });
            if (cancelled()) return;
            last = result;
            if (result.kind === "snapshot-required" || result.kind === "outcome-uncertain") hold("needs-snapshot");
            else restoreCaret(result);
          } catch { if (connected()) hold("needs-snapshot"); }
          finally { if (work === token) work = null; }
        })();
      }, 0);
    } catch { if (work === token) work = null; hold("needs-snapshot"); }
  }
  function checkedInput(event: InputEvent): void {
    if (work || !editableNow() || !inputObserver) return;
    const c = current();
    if (!c) return;
    const intent = captureBeforeInput(event, element, c, byteOffset);
    if (!intent) return;
    const reader = inputObserver, token = Object.freeze({}), capturedPermission = permission; work = token;
    const cancelled = () => !connected() || work !== token;
    const authorize = () => {
      drain();
      return !cancelled() && allowed && permission === capturedPermission && inputObserver === reader
        && current() === c && cleanDom(c) && sameNativeInput(element, c, intent);
    };
    // As with the default input route, offer only after the native dispatch
    // task; a later owner listener may retire/revoke this exact proposal.
    try {
      queuedTimer = ownerWindow.setTimeout(() => {
        if (work !== token) return;
        queuedTimer = null;
        void (async () => {
          try {
            if (!authorize()) return;
            const result = await reader.read(intent.request);
            if (!authorize() || !admitsBeforeInput(result, c, intent, byteOffset)) return;
            const outcome = await submitBatch(session, intent.batch, { cancelled, authorize });
            if (cancelled()) return;
            last = outcome;
            if (outcome.kind === "snapshot-required" || outcome.kind === "outcome-uncertain") hold("needs-snapshot");
            else if (allowed && permission === capturedPermission) restoreCaret(outcome);
          } catch { if (connected()) hold("needs-snapshot"); }
          finally { if (work === token) work = null; }
        })();
      }, 0);
    } catch { if (work === token) work = null; hold("needs-snapshot"); }
  }
  function input(): void { drain(); } // never a second command
  function unsupported(event: Event): void {
    if (!connected()) return;
    if (event.cancelable) event.preventDefault(); else hold("needs-snapshot");
  }
  function composing(): void { if (connected()) hold("needs-snapshot"); }

  root.appendChild(element);
  observer = new win.MutationObserver(detect);
  observer.observe(root, { childList: true });
  if (renderer) {
    observer.observe(element, { childList: true, characterData: true, characterDataOldValue: true, subtree: true,
      attributes: true, attributeFilter: ["contenteditable", "data-solace-block-id", "data-solace-block-type", "tabindex"] });
  } else {
    observer.observe(element, { childList: true, characterData: true, subtree: true, attributes: true, attributeFilter: ["contenteditable"] });
    element.addEventListener("beforeinput", beforeInput);
    element.addEventListener("input", input);
    element.addEventListener("paste", unsupported);
    element.addEventListener("drop", unsupported);
    element.addEventListener("compositionstart", composing);
  }
  const ready = connect();
  const attachment: DomAttachment = Object.freeze({
    element, ready,
    get state() { connected(); return state; },
    get context() { return renderer ? currentKeyed() : current()?.context ?? null; },
    get editable() { return editableNow(); },
    get lastOutcome() { return last; },
    setEditable(value: boolean) {
      if (!connected()) return;
      if (renderer) { editableNow(); return; } // keyed projection remains read-only
      allowed = value === true;
      if (!allowed) { permission = Object.freeze({}); cancelUnstarted(); }
      editableNow();
    },
    async recover() {
      if (!connected()) throw new DomMountError("detached");
      hold("needs-snapshot");
      if (!stream) await connect(); else await stream.recover();
      if (!connected()) throw new DomMountError("detached");
    },
    dispose() { retire("disposed"); },
  });
  if (renderer) {
    const currentSelectionAccess = (): KeyedSelectionAccess | null => {
      drain(); // observed external changes must fence explicit mapping too
      const context = currentKeyed(), view = renderer.view;
      if (!context || !view || !stream) return null;
      return Object.freeze({ stream, context, view, element, leafById: renderer.selectionLeaf, leafByNode: renderer.selectionNode });
    };
    selectionOwners.set(attachment, retireMapper => {
      if (!currentSelectionAccess()) return {kind: "refused", reason: "not-ready"};
      if (selectionOwner) return {kind: "refused", reason: "already-attached"};
      const token = Object.freeze({}); selectionOwner = { token, retire: retireMapper };
      return Object.freeze({kind: "claimed", current: () => selectionOwner?.token === token ? currentSelectionAccess() : null,
        release: () => { if (selectionOwner?.token === token) selectionOwner = null; }});
    });
  }
  return attachment;
}
