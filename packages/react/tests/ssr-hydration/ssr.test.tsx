import { expect, test } from "bun:test";
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { HydratedEditorSurface, type HydrationBinding } from "../../src/ssr-entry.js";

const EXPECTED = '<div data-solace-react-status="waiting" role="status" aria-disabled="true" aria-busy="true">Preparing editor.</div>';

test("named SSR surface returns the same disabled placeholder for every host state", () => {
  const trap = new Proxy({}, { get() { throw Error("server-read-session"); } });
  const ready = { kind: "ready", session: trap } as unknown as HydrationBinding;
  const states: (HydrationBinding | undefined)[] = [undefined, { kind: "pending" }, { kind: "missing-binding" }, { kind: "incompatible-binding" }, ready];
  for (const binding of states) {
    const html = renderToString(createElement(HydratedEditorSurface, { binding, editable: true, label: "Actual document" }));
    expect(html).toBe(EXPECTED);
    expect(html).not.toContain("contenteditable");
    expect(html).not.toContain("data-solace-dom-root");
    expect(html).not.toContain("Actual document");
  }
});

test("server render never invokes a caller callback", () => {
  let called = 0;
  const callback = () => { called++; throw Error("server-called-host"); };
  expect(renderToString(createElement(HydratedEditorSurface, {
    binding: { kind: "missing-binding" }, onReady: callback, onMountError: callback,
  }))).toBe(EXPECTED);
  expect(called).toBe(0);
});
