import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { Button, IconButton } from "solace-ui/buttons";

const action = () => {};
const slot = <svg viewBox="0 0 8 8"><path d="M4 1V7M1 4H7" stroke="currentColor" /></svg>;

test("text actions retain a native button and meaningful visible label", () => {
  const html = renderToString(<Button label="Rename draft" onAction={action} />);
  expect(html).toContain("<button");
  expect(html).toContain('type="button"');
  expect(html).toContain('data-solace-variant="plain"');
  expect(html).toContain("Rename draft");
  expect(html).not.toContain('aria-label="Rename draft"');
});

test("a named icon action hides its decorative host slot", () => {
  const html = renderToString(<IconButton name="Insert block" icon={slot} onAction={action} />);
  expect(html).toContain('aria-label="Insert block"');
  expect(html).toContain('data-solace-icon');
  expect(html).toContain('aria-hidden="true"');
  expect(html).toContain("inert");
  expect(html).toContain('type="button"');
});

test("blank actual labels, names, pending text and absent slots refuse instead of mounting an unnamed action", () => {
  expect(() => renderToString(<Button label=" " onAction={action} />)).toThrow(TypeError);
  expect(() => renderToString(<IconButton name={"\n "} icon={slot} onAction={action} />)).toThrow(TypeError);
  expect(() => renderToString(<IconButton name="Insert block" icon={null} onAction={action} />)).toThrow(TypeError);
  expect(() => renderToString(<Button label="Save" pendingLabel=" " onAction={action} />)).toThrow(TypeError);
});

test("external busy has an explicit cue and native disabled wins over focusable busy", () => {
  const busy = renderToString(<Button label="Refresh" busy pendingLabel="Refreshing" onAction={action} />);
  expect(busy).toContain('aria-busy="true"');
  expect(busy).toContain('aria-disabled="true"');
  expect(busy).toContain('data-solace-external-busy');
  expect(busy).toContain("Refreshing");
  expect(busy).not.toContain(' disabled=""');
  const disabled = renderToString(<Button label="Unavailable save" disabled busy onAction={action} />);
  expect(disabled).toContain(' disabled=""');
  expect(disabled).toContain('type="button"');
});

test("destructive action has explicit cue as well as its meaningful name", () => {
  const html = renderToString(<Button label="Move draft to Trash" variant="destructive" onAction={action} />);
  expect(html).toContain('data-solace-variant="destructive"');
  expect(html).toContain('data-solace-destructive-cue');
  expect(html).toContain("Move draft to Trash");
});
