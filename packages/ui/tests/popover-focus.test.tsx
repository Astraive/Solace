import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { fileURLToPath } from "node:url";
import { Popover, type PopoverProps } from "solace-ui/popover";

test("closed SSR is one native, meaningful non-submit trigger, not an exposed panel", () => {
  const html = renderToString(<Popover label="Review properties" title="Document properties"
    description="Adjust local details"><button type="button">Apply locally</button></Popover>);
  expect(html).toContain("<button");
  expect(html).toContain('type="button"');
  expect(html).toContain('aria-expanded="false"');
  expect(html).toContain("Review properties");
  expect(html).not.toContain("Apply locally");
  expect(html).not.toContain('aria-modal="true"');
});

test("unavailable anchor renders no substitute focusable trigger or open content", () => {
  const html = renderToString(<Popover label="Review properties" title="Document properties" anchorAvailable={false}>
    <button type="button">Apply locally</button>
  </Popover>);
  expect(html).not.toContain("<button");
  expect(html).not.toContain("Apply locally");
});

test("disabled trigger is natively disabled, meaningful, and closed", () => {
  const html = renderToString(<Popover label="Review properties" title="Document properties" disabled />);
  expect(html).toContain(' disabled=""');
  expect(html).toContain('aria-expanded="false"');
  expect(html).toContain("Review properties");
  expect(html).not.toContain('aria-modal="true"');
});

test("blank names, panel titles, close names and supplied descriptions are refused", () => {
  expect(() => renderToString(<Popover label="  " title="Details" />)).toThrow(TypeError);
  expect(() => renderToString(<Popover label="Details" title={"\n"} />)).toThrow(TypeError);
  expect(() => renderToString(<Popover label="Details" title="Details" closeLabel="" />)).toThrow(TypeError);
  expect(() => renderToString(<Popover label="Details" title="Details" description="  " />)).toThrow(TypeError);
});

test("exact named private popover and opt-in CSS resolve without a raw vendor/modal entry", () => {
  const props:PopoverProps={label:"Review properties",title:"Details"};
  expect(props.label).toBe("Review properties");
  expect(Bun.resolveSync("solace-ui/popover",import.meta.dir)).toBe(fileURLToPath(new URL("../src/Popover.tsx",import.meta.url)));
  expect(Bun.resolveSync("solace-ui/popover.css",import.meta.dir)).toBe(fileURLToPath(new URL("../src/popover.css",import.meta.url)));
  expect(Bun.resolveSync("solace-ui/theme.css",import.meta.dir)).toBe(fileURLToPath(new URL("../src/theme.css",import.meta.url)));
  expect(()=>Bun.resolveSync("solace-ui/src/Popover.tsx",import.meta.dir)).toThrow();
  const refused:PopoverProps={...props,
    // @ts-expect-error The scoped popover does not expose vendor modal authority.
    modal:true};
  expect("modal" in refused).toBe(true); // compile-only negative; never rendered
});
