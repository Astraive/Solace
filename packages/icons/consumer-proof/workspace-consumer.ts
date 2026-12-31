/** Direct private workspace public entry, not a relative source import. */
import { render, type SvgInstanceDocument, type SvgInstanceNode, type SvgRenderOptions } from "solace-icons/undo";
class LocalElement implements SvgInstanceNode<LocalElement> {
  readonly attrs: Record<string,string> = Object.create(null);
  readonly children: LocalElement[] = [];
  constructor(readonly ns:string, readonly tag:string) {}
  setAttribute(name:string,value:string){ this.attrs[name]=value; }
  appendChild<U extends LocalElement>(node:U){this.children.push(node);return node;}
}
const host: SvgInstanceDocument<LocalElement> = {createElementNS:(ns,tag)=>new LocalElement(ns,tag)};
const options: SvgRenderOptions = {mode:"meaningful",size:24,label:"Original local workspace undo"};
const result=render(host,options);
const expected=["M 8 6 L 4 10 L 8 14","M 4 10 H 13 C 17 10 20 12 20 15.5 C 20 18.5 17.5 20 14 20"];
const paths=result.children.map(c=>c.attrs.d);
if(result.tag!=="svg" || result.ns!=="http://www.w3.org/2000/svg" || result.attrs.role!=="img" || result.attrs["aria-label"]!==options.label || result.attrs.width!=="24" || result.attrs.focusable!=="false" || JSON.stringify(paths)!==JSON.stringify(expected)) throw new Error("workspace-undo-expected-geometry");
console.log(JSON.stringify({scope:"direct private workspace recording factory only",rendered:true,paths,attrs:result.attrs}));
