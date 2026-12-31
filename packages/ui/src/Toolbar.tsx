import { useCallback, useLayoutEffect, useRef, type FocusEvent, type KeyboardEvent } from "react";
import { Toolbar as SdkToolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator } from "@ui-sdk/react/toolbar";
import { selectionCue, type SelectionState } from "./selection-control";

export type ToolbarTool = Readonly<{ id: string; label: string; disabled?: boolean }> & (
  | Readonly<{ kind: "action"; onAction: () => void }>
  | Readonly<{ kind: "selection"; state: SelectionState; onChange: (next: boolean) => void }>
);
export type ToolbarGroupDescriptor = Readonly<{ id: string; label: string; tools: readonly ToolbarTool[] }>;
export type ToolbarProps = Readonly<{
  label: string;
  groups: readonly ToolbarGroupDescriptor[];
  mode?: "roving" | "tab";
  orientation?: "horizontal" | "vertical";
  direction?: "ltr" | "rtl";
  loop?: boolean;
  /** Explicit, connected host destination if the last eligible owned tool disappears. */
  fallbackFocus?: () => HTMLElement | null;
}>;

type Focused = Readonly<{ id: string; element: HTMLButtonElement }>;
type Register = (id: string, next: HTMLButtonElement | null, previous: HTMLButtonElement | null) => void;
const navigationKeys = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End"]);
const activationKeys = new Set(["Enter", " "]);
function nonblank(value: unknown): value is string { return typeof value === "string" && !!value.trim(); }
function stableId(value: unknown): value is string {
  return typeof value === "string" && /^[a-zA-Z][a-zA-Z0-9_-]{0,127}$/.test(value);
}
function validate(props: ToolbarProps): readonly ToolbarTool[] {
  if (!nonblank(props.label) || !Array.isArray(props.groups)
      || (props.mode !== undefined && props.mode !== "roving" && props.mode !== "tab")
      || (props.orientation !== undefined && props.orientation !== "horizontal" && props.orientation !== "vertical")
      || (props.direction !== undefined && props.direction !== "ltr" && props.direction !== "rtl")
      || (props.loop !== undefined && typeof props.loop !== "boolean")
      || (props.fallbackFocus !== undefined && typeof props.fallbackFocus !== "function")) {
    throw new TypeError("Solace toolbar requires named finite controls and orientation");
  }
  const ids = new Set<string>(), groupIds = new Set<string>(), tools: ToolbarTool[] = [];
  for (const group of props.groups) {
    if (!group || !stableId(group.id) || groupIds.has(group.id) || !nonblank(group.label) || !Array.isArray(group.tools))
      throw new TypeError("Solace toolbar requires distinct named groups");
    groupIds.add(group.id);
    for (const tool of group.tools) {
      if (!tool || !stableId(tool.id) || ids.has(tool.id) || !nonblank(tool.label)
          || (tool.disabled !== undefined && typeof tool.disabled !== "boolean"))
        throw new TypeError("Solace toolbar requires distinct named tools");
      if (tool.kind === "selection") {
        selectionCue(tool.label, tool.state);
        if (typeof tool.onChange !== "function") throw new TypeError("Solace toolbar requires a host selection proposal");
      } else if (tool.kind !== "action" || typeof tool.onAction !== "function") {
        throw new TypeError("Solace toolbar requires a host action");
      }
      ids.add(tool.id); tools.push(tool);
    }
  }
  return tools;
}
function validFocus(element: HTMLElement | null, doc: Document): element is HTMLElement {
  return !!element && element.ownerDocument === doc && element.isConnected
    && !element.matches(":disabled,[aria-disabled='true']") && !element.closest("[hidden],[inert],[aria-hidden='true']")
    && element.getClientRects().length > 0 && doc.defaultView?.getComputedStyle(element).visibility === "visible"
    && (element.tabIndex >= 0 || element.hasAttribute("tabindex"));
}
function validTool(element: HTMLButtonElement | null, doc: Document): element is HTMLButtonElement {
  // The SDK's current tab stop may temporarily be -1 during the repair;
  // a native enabled owned button can still receive programmatic focus.
  return !!element && element.ownerDocument === doc && element.isConnected && !element.disabled
    && !element.closest("[hidden],[inert],[aria-hidden='true']") && element.getClientRects().length > 0
    && doc.defaultView?.getComputedStyle(element).visibility === "visible";
}

function Tool({ tool, roving, register }: { tool: ToolbarTool; roving: boolean; register: Register }) {
  const element = useRef<HTMLButtonElement | null>(null);
  const bind = useCallback((next: HTMLButtonElement | null) => {
    const previous = element.current; element.current = next;
    register(tool.id, next, previous);
  }, [register, tool.id]);
  const selection = tool.kind === "selection" ? tool.state : undefined;
  const content = <>
    {tool.kind === "selection" && <span data-solace-toolbar-cue="" aria-hidden="true">{selectionCue(tool.label, tool.state)}</span>}
    <span>{tool.label}</span>
  </>;
  const props = { ref: bind, type: "button" as const, className: "solace-toolbar-tool", disabled: tool.disabled ?? false,
    "data-solace-toolbar-tool": tool.id, "data-solace-toolbar-kind": tool.kind,
    "aria-pressed": selection,
    onClick: () => {
      if (tool.disabled) return;
      if (tool.kind === "action") tool.onAction();
      else tool.onChange(tool.state !== true);
    },
  };
  // Do not auto-enroll the standalone SDK Toggle here: beta.26's toolbar
  // membership makes disabled toggles focusable. One explicit toolbar part
  // per tool preserves both skipped-disabled traversal and controlled cue.
  return roving ? <ToolbarButton {...props} focusableWhenDisabled={false}>{content}</ToolbarButton>
    : <button {...props}>{content}</button>;
}

/** Wrapper for named local tool proposals. No editor mutation, selection
 * authority, raw SDK controller, arbitrary nested control or agent API. */
export function Toolbar(props: ToolbarProps) {
  const tools = validate(props);
  const { label, groups, mode = "roving", orientation = "horizontal", direction = "ltr", loop = true, fallbackFocus } = props;
  const roving = mode === "roving";
  const root = useRef<HTMLDivElement>(null);
  const elements = useRef(new Map<string, HTMLButtonElement>());
  const held = useRef<Focused | null>(null);
  const priorOrder = useRef<readonly string[]>([]);
  const register: Register = useCallback((id, next, previous) => {
    if (next) elements.current.set(id,next);
    else if (elements.current.get(id) === previous) elements.current.delete(id);
  }, []);
  function onFocus(event: FocusEvent<HTMLDivElement>) {
    for (const [id, element] of elements.current) if (Object.is(event.target, element)) {
      held.current = { id, element }; return;
    }
    held.current = null;
  }
  function onBlur(event: FocusEvent<HTMLDivElement>) {
    const owner = root.current, recorded = held.current;
    if (!owner || !recorded) return;
    if (event.relatedTarget && !owner.contains(event.relatedTarget)) { held.current = null; return; }
    if (!event.relatedTarget) {
      // A removal can blur without a relatedTarget. Let the layout commit
      // make the narrow ownership decision first. A connected ordinary
      // blur afterwards clears the old claim, so a later edit can't steal.
      queueMicrotask(() => {
        if (held.current === recorded && recorded.element.isConnected && !recorded.element.disabled
            && recorded.element.ownerDocument.activeElement !== recorded.element) held.current = null;
      });
    }
  }
  function onKey(event: KeyboardEvent<HTMLDivElement>) {
    const native = event.nativeEvent;
    if (!native.isComposing && native.keyCode !== 229) return;
    if (!navigationKeys.has(event.key) && !activationKeys.has(event.key)) return;
    // SDK roving doesn't qualify composing input in beta.26. Leave native
    // composition navigation defaults alone, but do not let the vendor
    // move focus or a composing Enter/Space turn into an action click.
    event.stopPropagation();
    if (activationKeys.has(event.key)) event.preventDefault();
  }
  useLayoutEffect(() => {
    const oldOrder = priorOrder.current;
    priorOrder.current = tools.map(tool => tool.id);
    const focused = held.current, owner = root.current;
    if (!focused || !owner) return;
    const doc = owner.ownerDocument, current = doc.activeElement;
    const currentTool = tools.find(tool => tool.id === focused.id);
    const currentNode = elements.current.get(focused.id) ?? null;
    if (currentTool && !currentTool.disabled && currentNode === focused.element && validTool(currentNode, doc)) return;
    // Only recover from removal/disable of an actually held focus. An
    // unrelated focus destination (including one reached during the commit)
    // wins; a remembered tab stop is never a claim to external focus.
    if (current && current !== focused.element && current !== doc.body) { held.current = null; return; }
    const eligible = (tool: ToolbarTool | undefined): HTMLButtonElement | null => {
      if (!tool || tool.disabled) return null;
      const node = elements.current.get(tool.id) ?? null;
      return validTool(node, doc) ? node : null;
    };
    const oldIndex = oldOrder.indexOf(focused.id);
    const at = Math.max(0, Math.min(oldIndex, tools.length));
    // A still-named valid replacement may have been remounted by a host group
    // change. Otherwise first eligible at the old index/forward, then back.
    let next = eligible(currentTool);
    for (let i = at; !next && i < tools.length; i++) next = eligible(tools[i]);
    for (let i = at - 1; !next && i >= 0; i--) next = eligible(tools[i]);
    held.current = null;
    if (next) { next.focus({ preventScroll: true }); return; }
    try {
      const fallback = fallbackFocus?.() ?? null;
      if (validFocus(fallback, doc) && !owner.contains(fallback)) fallback.focus({ preventScroll: true });
    } catch { /* A failing host fallback cannot invent an editor target. */ }
  });
  useLayoutEffect(() => () => { held.current = null; }, []);

  const nonempty = groups.filter(group => group.tools.length > 0);
  const items = nonempty.map((group,index) => {
    const content = group.tools.map(tool => <Tool key={tool.id} tool={tool} roving={roving} register={register} />);
    const body = roving ? <ToolbarGroup aria-label={group.label} className="solace-toolbar-group">{content}</ToolbarGroup>
      : <div role="group" aria-label={group.label} className="solace-toolbar-group">{content}</div>;
    const separator = roving ? <ToolbarSeparator className="solace-toolbar-separator" />
      : <div role="separator" aria-orientation={orientation === "vertical" ? "horizontal" : "vertical"} className="solace-toolbar-separator" />;
    return <div key={group.id} className="solace-toolbar-section">{index > 0 && separator}{body}</div>;
  });
  const local = { ref: root, className: "solace-toolbar", dir: direction, "aria-label": label,
    "data-solace-toolbar-mode": mode, onFocusCapture: onFocus, onBlurCapture: onBlur, onKeyDownCapture: onKey };
  return roving ? <SdkToolbar {...local} orientation={orientation} loop={loop}>{items}</SdkToolbar>
    : <div {...local} role="group" data-orientation={orientation}>{items}</div>;
}
