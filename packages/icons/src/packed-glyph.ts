/** Internal adapter for generated per-glyph modules. The original static
 * validator identifies every packed source; package exports expose only one
 * bound renderer per declared glyph, never this raw build adapter. */
import { parseGlyphSource } from "./glyph-source.ts";
import { renderSvg, type SvgInstanceDocument, type SvgInstanceNode, type SvgRenderOptions } from "./svg-render.ts";
export type { GlyphSize, SvgInstanceDocument, SvgInstanceNode, SvgRenderOptions } from "./svg-render.ts";
export type BoundGlyph = <T extends SvgInstanceNode<T>>(document: SvgInstanceDocument<T>, options: SvgRenderOptions) => T;
export function bindPackedGlyph(source: string, variant: string, id: string): BoundGlyph {
  const definition = parseGlyphSource(new TextEncoder().encode(source), variant, id);
  return (document, options) => renderSvg(document, definition, options);
}
