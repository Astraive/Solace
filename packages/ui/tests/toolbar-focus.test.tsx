import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { fileURLToPath } from "node:url";
import { Toolbar, type ToolbarGroupDescriptor, type ToolbarProps } from "solace-ui/toolbar";

const groups = [{ id: "inspect", label: "Inspect", tools: [
  { id: "read-note", kind: "action", label: "Read note", onAction: () => {} },
  { id: "pin-note", kind: "action", label: "Pin note", disabled: true, onAction: () => {} },
  { id: "show-grid", kind: "selection", label: "Show grid", state: false, onChange: () => {} },
] }, { id: "display", label: "Display", tools: [
  { id: "show-guide", kind: "selection", label: "Show guide", state: "mixed", onChange: () => {} },
] }] as const satisfies readonly ToolbarGroupDescriptor[];

test("roving server markup is a named horizontal toolbar with named groups and a separator", () => {
  const html = renderToString(<Toolbar label="Review tools" groups={groups} />);
  expect(html).toContain('role="toolbar"'); expect(html).toContain('aria-label="Review tools"');
  expect(html).toContain('aria-orientation="horizontal"'); expect(html).toContain('role="group"');
  expect(html).toContain('aria-label="Inspect"'); expect(html).toContain('aria-label="Display"');
  expect(html).toContain('role="separator"'); expect(html).toContain('aria-orientation="vertical"');
  expect(html).toContain('aria-pressed="mixed"'); expect(html).toContain("Mixed");
  expect(html).toContain('type="button"'); expect(html).toContain(' disabled=""');
  expect((html.match(/tabindex="0"/g) ?? []).length).toBe(1);
});

test("ordinary tab mode is a labeled group with no roving toolbar attribute", () => {
  const html = renderToString(<Toolbar label="Review tools" groups={groups} mode="tab" direction="rtl" orientation="vertical" />);
  expect(html).not.toContain('role="toolbar"'); expect(html).toContain('role="group"');
  expect(html).toContain('aria-label="Review tools"'); expect(html).toContain('dir="rtl"');
  expect(html).not.toContain('tabindex="-1"'); expect(html).toContain(' disabled=""');
  expect(html).toContain('aria-orientation="horizontal"');
});

test("blank labels and duplicate stable groups/tools refuse before rendering", () => {
  expect(() => renderToString(<Toolbar label=" " groups={groups} />)).toThrow(TypeError);
  expect(() => renderToString(<Toolbar label="Review tools" groups={[groups[0],groups[0]]} />)).toThrow(TypeError);
  expect(() => renderToString(<Toolbar label="Review tools" groups={[groups[0],{ ...groups[1],tools:[groups[0].tools[0]] }]} />)).toThrow(TypeError);
  expect(() => renderToString(<Toolbar label="Review tools" groups={[{id:"blank",label:" ",tools:[]}]} />)).toThrow(TypeError);
});

test("empty or all disabled groups do not manufacture an enabled roving tool", () => {
  const empty = renderToString(<Toolbar label="Review tools" groups={[]} />);
  expect(empty).toContain('role="toolbar"'); expect(empty).not.toContain("<button");
  const disabled = renderToString(<Toolbar label="Review tools" groups={[{id:"only",label:"Only tools",tools:[groups[0].tools[1]]}]} />);
  expect(disabled).toContain(' disabled=""'); expect(disabled).not.toContain('tabindex="0"');
});

test("named private toolbar and opt-in CSS resolve without a raw vendor/controller entry", () => {
  const props:ToolbarProps={label:"Review tools",groups};
  expect(props.label).toBe("Review tools");
  expect(Bun.resolveSync("solace-ui/toolbar",import.meta.dir)).toBe(fileURLToPath(new URL("../src/Toolbar.tsx",import.meta.url)));
  expect(Bun.resolveSync("solace-ui/toolbar.css",import.meta.dir)).toBe(fileURLToPath(new URL("../src/toolbar.css",import.meta.url)));
  expect(Bun.resolveSync("solace-ui/theme.css",import.meta.dir)).toBe(fileURLToPath(new URL("../src/theme.css",import.meta.url)));
  expect(()=>Bun.resolveSync("solace-ui/src/Toolbar.tsx",import.meta.dir)).toThrow();
  const refused:ToolbarProps={...props,
    // @ts-expect-error The scoped toolbar has no vendor controller authority.
    controller:true};
  expect("controller" in refused).toBe(true); // compile-only negative; never rendered
});
