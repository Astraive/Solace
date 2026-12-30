import { renderToString } from "react-dom/server";
import { OutsideFixture, rootNames, RootFixture } from "./fixture";

// The genuine server process has no browser DOM or storage requirement.
if (typeof window !== "undefined" || typeof document !== "undefined") {
  throw new Error("expected-server-runtime");
}
const roots = rootNames.map(name =>
  `<div id="root-${name}">${renderToString(<RootFixture name={name} preference={name} />)}</div>`,
).join("");
const outside = renderToString(<OutsideFixture />);
console.log(`<!doctype html><html lang="en"><head><meta charset="utf-8">
<title>Isolated theme scope fixture</title><link rel="stylesheet" href="/theme.css">
<style>
body{margin:16px;font:14px system-ui,sans-serif}
main{display:grid;grid-template-columns:repeat(2,minmax(220px,1fr));gap:12px}
.sample{padding:8px;border:1px solid #999}
.chrome{margin:0 0 6px;padding:8px;background:var(--solace-canvas,transparent);color:var(--solace-text,inherit)}
.sample p:not(.chrome){width:max-content;padding:2px;margin:6px 0}
.sample img{display:block}
</style></head><body><main>${roots}${outside}</main></body></html>`);
