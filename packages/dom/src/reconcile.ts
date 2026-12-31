// Internal, read-only keyed display of an already admitted SDK projection.
// No document mutation, codec, selection mapping, or separate model authority.
import type { BindingContext, ChangeNotification, ProjectionBlock, ProjectionSnapshot } from "../../sdk/src/index.js";

type Delta = Extract<ChangeNotification, { kind: "delta" }>;
type Indexed = { readonly row: ProjectionBlock; readonly index: number; parent: string | null };
type Entry = { readonly wrapper: HTMLDivElement; readonly text: Text | null; row: ProjectionBlock; index: number; parent: string | null };
/** @internal A currently owned exact known leaf, not a selection authority. */
export type KeyedSelectionLeaf = Readonly<{ blockId: string; node: Text; text: string; index: number }>;
type Expected =
  | Readonly<{ type: "characterData"; target: Text; oldValue: string }>
  | Readonly<{ type: "childList"; target: Node; added: readonly Node[]; removed: readonly Node[] }>;
type Result = Readonly<{ kind: "applied"; mutations: readonly Expected[] }> | Readonly<{ kind: "unsupported" | "stale" }>;
const unsupported = (): Result => ({ kind: "unsupported" });
const stale = (): Result => ({ kind: "stale" });
const applied = (mutations: readonly Expected[]): Result => ({ kind: "applied", mutations });
const sameList = <T>(a: readonly T[], b: readonly T[]) => a.length === b.length && a.every((v, i) => v === b[i]);
const sameScope = (a: BindingContext, b: BindingContext) => a.documentId === b.documentId && a.lineageId === b.lineageId;
const known = (row: ProjectionBlock) => row.headingLevel === 0 && !row.markRuns.length && !row.properties.length &&
  (row.type === "group" ? row.text === "" : row.type === "paragraph" && !row.childIds.length);
const MAX_RENDERED_ROWS = 10_000; // finite local display profile, not an engine or memory quota

/** Match the actual local observer records to precisely the synchronous native
 * writes made by a successful plan; no persistent mutation-suppression flag. */
export function matchesKeyedMutationRecords(actual: MutationRecord[], expected: readonly Expected[]): boolean {
  return actual.length === expected.length && expected.every((want, i) => {
    const got = actual[i]!;
    if (got.type !== want.type || got.target !== want.target) return false;
    return want.type === "characterData" ? got.oldValue === want.oldValue
      : sameList([...got.addedNodes], want.added) && sameList([...got.removedNodes], want.removed);
  });
}

// The SDK already admitted the forest. Snapshots and single structural
// successors require a local index; validate only the finite renderer profile
// and its node ownership topology. This is not used on text-only successors.
function buildIndex(view: ProjectionSnapshot): Map<string, Indexed> | null {
  if (view.blocks.length > MAX_RENDERED_ROWS) return null;
  const rows = new Map<string, Indexed>();
  for (let i = 0; i < view.blocks.length; i++) {
    const row = view.blocks[i]!;
    if (!known(row) || rows.has(row.id)) return null;
    rows.set(row.id, { row, index: i, parent: null });
  }
  const linked = new Set<string>();
  const link = (id: string, parent: string | null) => {
    const value = rows.get(id);
    if (!value || linked.has(id)) return false;
    linked.add(id); value.parent = parent; return true;
  };
  for (const id of view.rootChildIds) if (!link(id, null)) return null;
  for (const value of rows.values()) for (const id of value.row.childIds) if (!link(id, value.row.id)) return null;
  // Exact accepted preorder also excludes detached groups/cycles.
  let at = 0;
  const stack = [...view.rootChildIds].reverse(), visited = new Set<string>();
  while (stack.length) {
    const id = stack.pop()!, value = rows.get(id);
    if (!value || visited.has(id) || view.blocks[at++] !== value.row) return null;
    visited.add(id);
    for (let i = value.row.childIds.length - 1; i >= 0; i--) stack.push(value.row.childIds[i]!);
  }
  return at === rows.size && linked.size === rows.size ? rows : null;
}

/** One registry for the already-owned mount child. It cannot subscribe or
 * dispatch, and is never a second root/session owner. */
export function createKeyedReconciler(root: HTMLElement) {
  const doc = root.ownerDocument;
  let entries = new Map<string, Entry>(), held: BindingContext | null = null, heldView: ProjectionSnapshot | null = null;
  function make(value: Indexed): Entry {
    const wrapper = doc.createElement("div");
    wrapper.setAttribute("data-solace-block-id", value.row.id);
    wrapper.setAttribute("data-solace-block-type", value.row.type);
    wrapper.tabIndex = -1; // explicit programmatic focus, not extra tab stops
    const text = value.row.type === "paragraph" ? doc.createTextNode(value.row.text) : null;
    if (text) wrapper.appendChild(text);
    return { wrapper, text, row: value.row, index: value.index, parent: value.parent };
  }
  function parentNode(parent: string | null): HTMLElement | null {
    if (parent === null) return root;
    const entry = entries.get(parent);
    return entry?.row.type === "group" ? entry.wrapper : null;
  }
  function oldChildren(parent: string | null): readonly string[] | null {
    return parent === null ? heldView?.rootChildIds ?? null : entries.get(parent)?.row.childIds ?? null;
  }
  function newChildren(view: ProjectionSnapshot, index: Map<string, Indexed>, parent: string | null): readonly string[] | null {
    return parent === null ? view.rootChildIds : index.get(parent)?.row.childIds ?? null;
  }
  function cleanParent(parent: string | null): HTMLElement | null {
    const node = parentNode(parent), ids = oldChildren(parent);
    if (!node || !ids || !root.contains(node) && node !== root || node.childNodes.length !== ids.length) return null;
    for (let i = 0; i < ids.length; i++) {
      const entry = entries.get(ids[i]!);
      if (!entry || entry.parent !== parent || node.childNodes[i] !== entry.wrapper) return null;
    }
    return node;
  }
  function cleanLeaf(entry: Entry): entry is Entry & { readonly text: Text } {
    return !!entry.text && entry.wrapper.parentNode === parentNode(entry.parent) && root.contains(entry.wrapper) &&
      entry.wrapper.childNodes.length === 1 && entry.wrapper.firstChild === entry.text && entry.text.data === entry.row.text;
  }
  function snapshot(context: BindingContext, view: ProjectionSnapshot): Result {
    const index = buildIndex(view);
    if (!index) return unsupported();
    const next = new Map<string, Entry>();
    // Build off-DOM before installing the authorized complete snapshot.
    for (const [id, value] of index) next.set(id, make(value));
    const fragment = doc.createDocumentFragment();
    for (const entry of next.values()) {
      const parent = entry.parent === null ? fragment : next.get(entry.parent)!.wrapper;
      parent.appendChild(entry.wrapper);
    }
    const removed = [...root.childNodes], added = [...fragment.childNodes];
    const mutations: Expected[] = [];
    if (removed.length || added.length) {
      root.replaceChildren(fragment);
      mutations.push({ type: "childList", target: root, added, removed });
    }
    entries = next; held = context; heldView = view;
    return applied(mutations);
  }
  function textDelta(event: Delta, view: ProjectionSnapshot): Result {
    // Stable preorder indices established by capture/structural admission.
    // No full view iteration, data serialization, or local text splice replay.
    if (event.rootListChanged || view.blocks.length !== entries.size) return stale();
    const affected = [...new Set(event.records.map(r => r.kind === "TextSplice" ? r.id : ""))];
    if (!sameList(affected, event.affectedIds)) return stale();
    const updates: { entry: Entry & { text: Text }; row: ProjectionBlock }[] = [];
    for (const id of affected) {
      const entry = entries.get(id), row = entry && view.blocks[entry.index];
      if (!entry || !row || row.id !== id || !cleanLeaf(entry)) return stale();
      if (!known(row) || row.type !== "paragraph") return unsupported();
      updates.push({ entry, row });
    }
    const mutations: Expected[] = [];
    for (const { entry, row } of updates) {
      if (entry.text.data !== row.text) {
        mutations.push({ type: "characterData", target: entry.text, oldValue: entry.text.data });
        entry.text.data = row.text;
      }
      entry.row = row;
    }
    held = event.context; heldView = view;
    return applied(mutations);
  }
  function structuralDelta(event: Delta, view: ProjectionSnapshot): Result {
    if (event.records.length !== 1) return unsupported();
    const record = event.records[0]!;
    if (record.kind !== "Insert" && record.kind !== "Move" && record.kind !== "Delete") return unsupported();
    const index = buildIndex(view);
    if (!index) return unsupported();
    const removed = record.kind === "Delete" ? new Set(record.removedPreorder) : new Set<string>();
    const inserted = record.kind === "Insert" ? record.id : null;
    if (index.size !== entries.size + (inserted === null ? 0 : 1) - removed.size || (inserted !== null && entries.has(inserted))) return stale();
    // Validate the final membership before any owned write, including all
    // removed identities. There is no general mixed-record replay here.
    for (const id of entries.keys()) if (index.has(id) === removed.has(id)) return stale();
    for (const id of index.keys()) if (!entries.has(id) && id !== inserted) return stale();
    const changed = new Set<string>();
    const mark = (id: string | null) => { if (id !== null) changed.add(id); };
    const mutations: Expected[] = [];
    let perform: () => void;
    if (record.kind === "Insert") {
      const value = index.get(record.id), parent = cleanParent(record.parent), before = oldChildren(record.parent), after = newChildren(view, index, record.parent);
      if (!value || !parent || !before || !after || value.parent !== record.parent || value.row.childIds.length || record.index > before.length) return stale();
      const order = [...before]; order.splice(record.index, 0, record.id);
      if (!sameList(order, after) || event.rootListChanged !== (record.parent === null)) return stale();
      mark(record.id); mark(record.parent);
      const entry = make(value), anchor = parent.childNodes[record.index] ?? null;
      perform = () => { parent.insertBefore(entry.wrapper, anchor); entries.set(record.id, entry); };
      mutations.push({ type: "childList", target: parent, added: [entry.wrapper], removed: [] });
    } else if (record.kind === "Move") {
      const entry = entries.get(record.id), value = index.get(record.id), from = cleanParent(record.oldParent), to = cleanParent(record.newParent);
      const prior = oldChildren(record.oldParent), destination = oldChildren(record.newParent);
      const finalPrior = newChildren(view, index, record.oldParent), finalDestination = newChildren(view, index, record.newParent);
      if (!entry || !value || !from || !to || !prior || !destination || !finalPrior || !finalDestination || entry.parent !== record.oldParent ||
          value.parent !== record.newParent || prior[record.oldIndex] !== record.id || entry.wrapper.contains(to)) return stale();
      const left = [...prior]; left.splice(record.oldIndex, 1);
      const right = record.oldParent === record.newParent ? left : [...destination];
      if (record.newIndex > right.length) return stale();
      right.splice(record.newIndex, 0, record.id);
      if (!sameList(left, finalPrior) || !sameList(right, finalDestination) ||
          event.rootListChanged !== (record.oldParent === null || record.newParent === null)) return stale();
      mark(record.id); mark(record.oldParent); mark(record.newParent);
      const following = right[record.newIndex + 1], anchor = following === undefined ? null : entries.get(following)?.wrapper;
      if (anchor === undefined || (anchor !== null && anchor.parentNode !== to)) return stale();
      if (from === to && entry.wrapper.nextSibling === anchor) perform = () => {};
      else {
        perform = () => { to.insertBefore(entry.wrapper, anchor); };
        mutations.push({ type: "childList", target: from, added: [], removed: [entry.wrapper] },
          { type: "childList", target: to, added: [entry.wrapper], removed: [] });
      }
    } else {
      const entry = entries.get(record.rootId), parent = cleanParent(record.parent), before = oldChildren(record.parent), after = newChildren(view, index, record.parent);
      if (!entry || !parent || !before || !after || entry.parent !== record.parent || before[record.index] !== record.rootId) return stale();
      const ids: string[] = [], stack = [record.rootId];
      while (stack.length) {
        const id = stack.pop()!, child = entries.get(id);
        if (!child || (child.row.type === "group" ? !cleanParent(id) : !cleanLeaf(child))) return stale();
        ids.push(id);
        for (let i = child.row.childIds.length - 1; i >= 0; i--) stack.push(child.row.childIds[i]!);
      }
      if (!sameList(ids, record.removedPreorder) || ids.length !== removed.size) return stale();
      const order = [...before]; order.splice(record.index, 1);
      if (!sameList(order, after) || event.rootListChanged !== (record.parent === null)) return stale();
      ids.forEach(mark); mark(record.parent);
      perform = () => { parent.removeChild(entry.wrapper); for (const id of ids) entries.delete(id); };
      mutations.push({ type: "childList", target: parent, added: [], removed: [entry.wrapper] });
    }
    if (!sameList([...changed], event.affectedIds)) return stale();
    perform();
    // Structural operations may shift preorder indices, not unrelated nodes.
    for (const [id, value] of index) {
      const entry = entries.get(id)!;
      entry.index = value.index; entry.parent = value.parent; entry.row = value.row;
    }
    held = event.context; heldView = view;
    return applied(mutations);
  }
  function delta(event: Delta, view: ProjectionSnapshot): Result {
    if (!held || !heldView || !sameScope(held, event.context) || event.baseRevision !== held.revision || event.context.revision === held.revision) return stale();
    if (event.records.length && event.records.every(r => r.kind === "TextSplice")) return textDelta(event, view);
    return structuralDelta(event, view);
  }
  function selectionLeaf(id: string): KeyedSelectionLeaf | null {
    const entry = entries.get(id);
    if (!entry || !heldView || heldView.blocks[entry.index] !== entry.row || !cleanLeaf(entry)) return null;
    return Object.freeze({ blockId: id, node: entry.text, text: entry.row.text, index: entry.index });
  }
  function selectionNode(node: Node): KeyedSelectionLeaf | null {
    // An attribute is only a stable-index locator: actual current owned Text
    // identity and exact accepted leaf are still required.
    if (node.nodeType !== 3 || node.ownerDocument !== doc || !node.isConnected) return null;
    const id = node.parentElement?.getAttribute("data-solace-block-id");
    const leaf = id === undefined || id === null ? null : selectionLeaf(id);
    return leaf?.node === node ? leaf : null;
  }
  return {
    get context() { return held; }, get view() { return heldView; },
    snapshot, delta, selectionLeaf, selectionNode,
    retire() { held = null; heldView = null; entries.clear(); },
  };
}
