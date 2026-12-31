import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { Tooltip, type TooltipProps } from "../src/Tooltip";

const base = { label: "Review draft", hint: "Open a local review summary", onAction: () => {} } satisfies TooltipProps;

test("a native button has its own meaningful text, never a tooltip name override", () => {
  let calls = 0;
  const html = renderToString(<Tooltip {...base} onAction={() => { calls++; }} />);
  expect(html).toContain('type="button"');
  expect(html).toContain("Review draft</button>");
  expect(html).not.toContain("aria-labelledby");
  expect(calls).toBe(0);
});

test("blank names, nonsupplemental or excessive hints and an invalid side are refused", () => {
  expect(() => renderToString(<Tooltip {...base} label=" " />)).toThrow(TypeError);
  expect(() => renderToString(<Tooltip {...base} hint=" " />)).toThrow(TypeError);
  expect(() => renderToString(<Tooltip {...base} hint="Review draft" />)).toThrow(TypeError);
  expect(() => renderToString(<Tooltip {...base} hint={"x".repeat(161)} />)).toThrow(TypeError);
  expect(() => renderToString(<Tooltip {...base} side={"floating" as "top"} />)).toThrow(TypeError);
  expect(() => renderToString(<Tooltip {...base} onAction={undefined as never} />)).toThrow(TypeError);
});

test("the scoped source has no raw SDK controller or interactive content authority", () => {
  const typed: TooltipProps = {
    ...base,
    // @ts-expect-error no exposed SDK controller
    controller: true,
  };
  expect(Object.hasOwn(typed,"controller")).toBe(true); // compile-only negative; never rendered
  const content: TooltipProps = {
    ...base,
    // @ts-expect-error only plain supplemental hint is accepted
    children: <button type="button">Nested action</button>,
  };
  expect(Object.hasOwn(content,"children")).toBe(true); // compile-only negative; never rendered
});
