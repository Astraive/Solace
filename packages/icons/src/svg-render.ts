/** Framework-neutral instance construction from the shared bounded grammar.
 * The caller supplies its trusted document/factory and host theme. No raw
 * markup input, innerHTML, global document, renderer dependency or registry
 * import. Source provenance is established by the separate static validator. */
import { glyphParts, SVG_NS, type GlyphDefinition } from "./glyph-source.ts";

export type GlyphSize = 16 | 20 | 24;
export type SvgRenderOptions =
  | Readonly<{ mode: "decorative"; size: GlyphSize; label?: never }>
  | Readonly<{ mode: "meaningful"; size: GlyphSize; label: string }>;

export class GlyphRenderError extends Error {
  constructor(readonly code: "invalid-definition" | "invalid-options") {
    super(code);
    this.name = "GlyphRenderError";
  }
}

// Only the small native creation/attribute protocol is needed. The DOM
// adapter can pass its actual document; an ES-only consumer imports no
// browser global or DOM declaration. This is a host interface, not sandboxing.
export interface SvgInstanceNode<T> {
  setAttribute(name: string, value: string): void;
  appendChild<U extends T>(node: U): U;
}
export interface SvgInstanceDocument<T extends SvgInstanceNode<T>> {
  createElementNS(namespace: string, name: string): T;
}

function checkedOptions(value: unknown): SvgRenderOptions {
  const fail = (): never => { throw new GlyphRenderError("invalid-options"); };
  try {
    if (!value || typeof value !== "object" || Array.isArray(value)
        || ![Object.prototype, null].includes(Object.getPrototypeOf(value))) return fail();
    const own = Reflect.ownKeys(value);
    if (own.some(key => typeof key !== "string") || own.length > 3) return fail();
    const fields = Object.create(null) as Record<string, unknown>;
    for (const key of own as string[]) {
      if (!["mode", "size", "label"].includes(key)) return fail();
      const descriptor = Object.getOwnPropertyDescriptor(value, key);
      if (!descriptor || !("value" in descriptor) || !descriptor.enumerable) return fail();
      fields[key] = descriptor.value;
    }
    const {mode, size, label} = fields;
    if (size !== 16 && size !== 20 && size !== 24) return fail();
    if (mode === "decorative" && own.length === 2 && !Object.hasOwn(fields, "label")) {
      return Object.freeze({mode, size});
    }
    if (mode === "meaningful" && own.length === 3 && typeof label === "string"
        && label.trim().length > 0 && label.length <= 256 && !label.includes("\0")) {
      return Object.freeze({mode, size, label});
    }
    return fail();
  } catch {
    return fail();
  }
}

/** Return a fresh native SVG instance. Decorative graphics stay hidden and
 * nonfocusable inside a separately named host control. Meaningful graphics
 * must be standalone, explicitly named, and not become another Tab stop. */
export function renderSvg<T extends SvgInstanceNode<T>>(
  document: SvgInstanceDocument<T>, definition: GlyphDefinition, options: SvgRenderOptions,
): T {
  const parts = glyphParts(definition);
  if (!parts) throw new GlyphRenderError("invalid-definition");
  const selected = checkedOptions(options);
  // All definition/option refusals occur before creating a node.
  const svg = document.createElementNS(SVG_NS, "svg");
  for (const [name, value] of parts.rootAttributes) {
    // createElementNS supplies the namespace; never add a duplicate xmlns.
    if (name !== "xmlns") svg.setAttribute(name, value);
  }
  svg.setAttribute("width", String(selected.size));
  svg.setAttribute("height", String(selected.size));
  svg.setAttribute("focusable", "false");
  if (selected.mode === "decorative") svg.setAttribute("aria-hidden", "true");
  else {
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", selected.label);
  }
  for (const child of parts.drawables) {
    const node = document.createElementNS(SVG_NS, child.name);
    for (const [name, value] of child.attributes) node.setAttribute(name, value);
    svg.appendChild(node);
  }
  return svg;
}
