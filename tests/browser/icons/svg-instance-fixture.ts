import undoSource from "../../../packages/icons/glyphs/undo.svg" with { type: "text" };
import warningSource from "../../../packages/icons/glyphs/warning.svg" with { type: "text" };
import { parseGlyphSource, type GlyphDefinition } from "../../../packages/icons/src/glyph-source";
import { renderSvg, GlyphRenderError, type SvgRenderOptions } from "../../../packages/icons/src/svg-render";

const undo = parseGlyphSource(new TextEncoder().encode(undoSource), "default", "undo/default");
const warning = parseGlyphSource(new TextEncoder().encode(warningSource), "default", "warning/default");
function host(id: string): HTMLElement {
  const result = document.getElementById(id);
  if (!result) throw new Error("missing-original-fixture-host");
  return result;
}
type HostSpec = readonly [id: string, glyph: GlyphDefinition, options: SvgRenderOptions];
const specs: readonly HostSpec[] = [
  ["undo-a", undo, {mode:"decorative",size:16}],
  ["undo-b", undo, {mode:"decorative",size:20}],
  ["warning-button", warning, {mode:"decorative",size:24}],
  ["undo-meaningful", undo, {mode:"meaningful",size:24,label:"History <before> & draft"}],
  ["undo-meaningful-b", undo, {mode:"meaningful",size:16,label:"Previous action cue"}],
  ["warning-meaningful", warning, {mode:"meaningful",size:20,label:"Warning: Local review"}],
];
const calls: { id: string; trusted: boolean }[] = [];
for (const [id,glyph,options] of specs) {
  const owner = host(id);
  // This is actual native DOM creation, not a second React/HTML renderer.
  const svg = renderSvg(document,glyph,options);
  if (!(svg instanceof SVGSVGElement)) throw new Error("wrong-native-svg");
  owner.appendChild(svg);
  if (owner instanceof HTMLButtonElement) {
    owner.addEventListener("click", event => calls.push({id,trusted:event.isTrusted}));
  }
}
function negatives() {
  let creationCalls = 0;
  const trackedDocument = {
    createElementNS(namespace: string, name: string) {
      creationCalls++;
      return document.createElementNS(namespace, name);
    },
  };
  const attempts: readonly [string, unknown, unknown][] = [
    ["missing-meaningful-name",undo,{mode:"meaningful",size:20}],
    ["blank-meaningful-name",undo,{mode:"meaningful",size:20,label:"   "}],
    ["decorative-name",undo,{mode:"decorative",size:16,label:"Unwanted"}],
    ["unknown-size",undo,{mode:"decorative",size:17}],
    ["extra-id",undo,{mode:"decorative",size:16,id:"duplicate"}],
    ["copied-token",{...undo},{mode:"decorative",size:16}],
    ["raw-markup",undoSource,{mode:"decorative",size:16}],
  ];
  const before = document.querySelectorAll("svg").length;
  const rows = [];
  for (const [id,glyph,options] of attempts) {
    const prior = creationCalls;
    try {
      const value = renderSvg(trackedDocument,glyph as GlyphDefinition,options as SvgRenderOptions);
      rows.push({id,status:"Unexpected accepted",created:creationCalls-prior,namespace:value.namespaceURI});
    } catch (err) {
      if (!(err instanceof GlyphRenderError)) throw err;
      rows.push({id,status:"Refused",code:err.code,created:creationCalls-prior});
    }
  }
  return {before,after:document.querySelectorAll("svg").length,creationCalls,rows};
}
function isolatedUpdate() {
  const target = host("undo-a");
  const next = renderSvg(document,undo,{mode:"decorative",size:24});
  const old = target.querySelector("svg");
  if (!old) throw new Error("missing-prior-instance");
  target.replaceChildren(next);
  target.dataset.inverse = "true";
  return {priorDetached:!old.isConnected,otherUntouched:host("undo-b").querySelector("svg")!==next};
}
declare global {
  interface Window {
    svgInstanceFixture: {
      negatives: typeof negatives;
      isolatedUpdate: typeof isolatedUpdate;
      readCalls: () => readonly {id:string;trusted:boolean}[];
    };
  }
}
window.svgInstanceFixture={negatives,isolatedUpdate,readCalls:()=>calls.map(row=>({...row}))};
