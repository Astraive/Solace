// The browser supplies exact native ranges. Only the checked SDK reader
// admits the canonical grapheme endpoints; this module has no grapheme policy.
import type { CommandBatch, CommandEndpoint, CommandSelection, MappedEndpoint,
  SelectionStateRequest, SelectionReadResult } from "../../../sdk/src/index.js";

type Position = Readonly<{ anchor: number; focus: number }>;
type Leaf = Readonly<{ context: CommandBatch["context"]; blockId: string; text: Text; value: string }>;
type MechanicalByte = (value: string, unit: number) => number | null;
type Intent = Readonly<{ source: Position; request: SelectionStateRequest; batch: CommandBatch }>;

function native(element: HTMLElement, leaf: Leaf): Position | null {
  const owner = element.ownerDocument, s = owner.getSelection();
  if (owner.activeElement !== element || !s || s.rangeCount !== 1 || s.anchorNode !== leaf.text
      || s.focusNode !== leaf.text || s.isCollapsed !== (s.anchorOffset === s.focusOffset)) return null;
  return { anchor: s.anchorOffset, focus: s.focusOffset };
}

export function sameNativeInput(element: HTMLElement, leaf: Leaf, intent: Intent): boolean {
  const value = native(element, leaf);
  return value !== null && value.anchor === intent.source.anchor && value.focus === intent.source.focus;
}

/** Only exact trusted insertText/replacement or collapsed backward deletion
 * of an actual nonempty browser StaticRange within one admitted Text leaf. */
export function captureBeforeInput(event: InputEvent, element: HTMLElement, leaf: Leaf,
    byteOffset: MechanicalByte): Intent | null {
  if (!event.isTrusted || !event.cancelable || event.isComposing || event.target !== element) return null;
  const position = native(element, leaf);
  if (!position) return null;
  const ranges = event.getTargetRanges();
  if (ranges.length !== 1) return null;
  const range = ranges[0]!;
  if (range.startContainer !== leaf.text || range.endContainer !== leaf.text) return null;
  const start = range.startOffset, end = range.endOffset;
  const startByte = byteOffset(leaf.value, start), endByte = byteOffset(leaf.value, end);
  if (startByte === null || endByte === null || startByte > endByte || endByte - startByte > 1024) return null;
  const endpoint = (unit: number, affinity: "before" | "after"): CommandEndpoint =>
    ({ blockId: leaf.blockId, offset: { unit: "utf16-code-unit", position: unit }, affinity });
  const source: CommandSelection = position.anchor === position.focus
    ? { kind: "caret", endpoint: endpoint(position.anchor, "after") }
    : { kind: "range", anchor: endpoint(position.anchor, "before"), focus: endpoint(position.focus, "after") };
  let checked = source, inserted: string;
  if (event.inputType === "insertText") {
    const value = event.data;
    if (typeof value !== "string" || !value.length || value.length > 1024 || /[\r\n]/.test(value)) return null;
    const bytes = byteOffset(value, value.length);
    if (bytes === null || bytes > 1024 || start !== Math.min(position.anchor, position.focus) || end !== Math.max(position.anchor, position.focus)) return null;
    inserted = value;
  } else if (event.inputType === "deleteContentBackward") {
    // Never infer an adjacent character from a collapsed caret/key. The
    // exact target's end is the original live caret; both endpoints must be
    // admitted by the same checked authority before one replacement.
    if (event.data !== null || position.anchor !== position.focus || end !== position.focus || start === end) return null;
    checked = { kind: "range", anchor: endpoint(start, "before"), focus: endpoint(end, "after") };
    inserted = "";
  } else return null;
  // The already admitted single-paragraph scope must stay nonempty/bounded.
  const units = leaf.value.length - (end - start) + inserted.length;
  if (units < 1 || units > 64 * 1024) return null;
  return { source: position, request: { context: leaf.context, selection: checked },
    batch: { context: leaf.context, operations: [{ kind: "replace-text", id: leaf.blockId, startByte, endByte, text: inserted }],
      selection: source, history: { kind: "command" } } };
}

function exactEndpoint(endpoint: MappedEndpoint, expected: CommandEndpoint, leaf: Leaf, mechanical: MechanicalByte): boolean {
  const byte = mechanical(leaf.value, expected.offset.position);
  return byte !== null && endpoint.blockId === leaf.blockId && endpoint.affinity === expected.affinity
    && endpoint.utf16CodeUnit === expected.offset.position && endpoint.utf8Byte === byte
    && endpoint.adjusted === false && endpoint.lastMechanicalByte === byte;
}

/** No offset coercion, clamp, adjusted endpoint, or grapheme interpretation.
 * The SDK checks the reply shape/current view; locally require exact
 * agreement with the browser scalar positions and original direction. */
export function admitsBeforeInput(result: SelectionReadResult, leaf: Leaf, intent: Intent, mechanical: MechanicalByte): boolean {
  if (result.kind !== "read" || result.activeMarks.length !== 0
      || result.context.documentId !== leaf.context.documentId || result.context.lineageId !== leaf.context.lineageId
      || result.context.revision !== leaf.context.revision) return false;
  const requested = intent.request.selection, mapped = result.selection;
  if (requested.kind === "caret" && mapped.kind === "mapped-caret")
    return exactEndpoint(mapped.endpoint, requested.endpoint, leaf, mechanical);
  if (requested.kind !== "range" || mapped.kind !== "mapped-range") return false;
  const forward = requested.anchor.offset.position < requested.focus.offset.position;
  return mapped.direction === (forward ? "forward" : "backward")
    && exactEndpoint(mapped.anchor, requested.anchor, leaf, mechanical)
    && exactEndpoint(mapped.focus, requested.focus, leaf, mechanical)
    && (forward ? mapped.anchor.graphemeOrdinal < mapped.focus.graphemeOrdinal : mapped.anchor.graphemeOrdinal > mapped.focus.graphemeOrdinal);
}
