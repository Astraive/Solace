// Exact clean installed module loads only; no component invocation or CSS execution.
import { relative } from "node:path";
const js={},css={};
for(const name of ["tokens","theme","buttons","selection-controls","status","dialog","popover","toolbar","tooltip","menu"]){
  const spec="solace-ui/"+name;
  const module=await import(spec);
  const path=Bun.resolveSync(spec,import.meta.dir);
  js[name]={entry:relative(import.meta.dir,path),exports:Object.keys(module).sort()};
}
for(const name of ["theme.css","buttons.css","selection-controls.css","status.css","dialog.css","popover.css","toolbar.css","tooltip.css","menu.css"]){
  const path=Bun.resolveSync("solace-ui/"+name,import.meta.dir);
  const raw=new Uint8Array(await Bun.file(path).arrayBuffer());
  css[name]={entry:relative(import.meta.dir,path),pin:{bytes:raw.byteLength,sha256:new Bun.CryptoHasher("sha256").update(raw).digest("hex")}};
}
console.log(JSON.stringify({js,css}));
