// Host React/renderer are intentionally loaded first. The named installed
// adapter import and all server renders run under calibrated named traps.
import React from "react";
import { renderToString } from "react-dom/server";
import { fileURLToPath } from "node:url";
const names = ["window","document","navigator","localStorage","sessionStorage","indexedDB","fetch","WebAssembly","XMLHttpRequest","WebSocket","Worker","SharedWorker"];
const saved = new Map(names.map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)]));
const attempts = [];
const check = (condition, code) => { if (!condition) throw Error(code); };
let result;
try {
  for (const name of names) Object.defineProperty(globalThis, name, { configurable: true, get() { attempts.push(name); throw Error("watchpoint:" + name); } });
  if (process.argv[2] === "calibrate") {
    for (const name of names) { try { void globalThis[name]; } catch (error) { check(error.message === "watchpoint:" + name, "calibration"); } }
    check(attempts.length === names.length, "calibration-count");
    result = { kind: "calibration", actualAttempts: attempts.slice(), adapterLoaded: false };
  } else {
    const resolved = fileURLToPath(import.meta.resolve("solace-react"));
    check(resolved.endsWith("/node_modules/solace-react/dist/ssr-entry.js"), "installed-named-runtime");
    const module = await import("solace-react");
    check(JSON.stringify(Object.keys(module)) === JSON.stringify(["HydratedEditorSurface"]), "root-value-inventory");
    const getterTrap = new Proxy({}, { get() { throw Error("server-read-session"); } });
    const cases = [undefined, {kind:"pending"}, {kind:"missing-binding"}, {kind:"incompatible-binding"}, {kind:"ready",session:getterTrap}];
    let callbacks = 0;
    const callback = () => { callbacks++; throw Error("server-callback"); };
    const markup = cases.map(binding => renderToString(React.createElement(module.HydratedEditorSurface, { binding, label:"Actual admitted document", editable:false, onReady:callback, onMountError:callback })));
    const expected = '<div data-solace-react-status="waiting" role="status" aria-disabled="true" aria-busy="true">Preparing editor.</div>';
    check(markup.every(html => html === expected) && callbacks === 0 && attempts.length === 0, "inert-deterministic-server-render");
    result = {kind:"actual-installed-server",resolvedRole:"node_modules/solace-react/dist/ssr-entry.js",exports:Object.keys(module),hostGlobalsObserved:attempts.slice(),callbacks,markup:markup[0],exactRenderCount:markup.length,engineSupplied:false};
  }
} finally {
  for (const [name, descriptor] of saved) {
    if (descriptor) Object.defineProperty(globalThis, name, descriptor); else delete globalThis[name];
  }
}
for (const [name, descriptor] of saved) {
  const current=Object.getOwnPropertyDescriptor(globalThis,name);
  check(JSON.stringify(current)===JSON.stringify(descriptor)&&current?.get===descriptor?.get&&current?.set===descriptor?.set, "watchpoint-restore");
}
console.log(JSON.stringify({...result, watchpoints:names, restored:true}));
