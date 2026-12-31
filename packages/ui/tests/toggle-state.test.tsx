import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { ToggleButton, Checkbox, type SelectionState } from "solace-ui/selection-controls";
import * as publicEntry from "solace-ui/selection-controls";

const states: readonly [SelectionState, string, string][] = [
  [false, "false", "Off"],
  [true, "true", "On"],
  ["mixed", "mixed", "Mixed"],
];
const change = () => {};

for (const [state, aria, cue] of states) {
  test(`toggle ${cue} exposes the matching stable state and explicit visible cue`, () => {
    const html = renderToString(<ToggleButton label="Bold" state={state} onChange={change} />);
    expect(html).toContain("<button");
    expect(html).toContain('type="button"');
    expect(html).toContain(`aria-pressed="${aria}"`);
    expect(html).toContain('data-solace-selection-kind="toggle"');
    expect(html).toContain(`data-solace-selection="${cue.toLowerCase()}"`);
    expect(html).toContain('data-solace-selection-cue=""');
    expect(html).toContain('aria-hidden="true"');
    expect(html).toContain(`>${cue}</span>`);
    expect(html).toContain(">Bold</span>");
  });

  test(`checkbox ${cue} exposes the matching stable state and explicit visible cue`, () => {
    const html = renderToString(<Checkbox label="Show notes" state={state} onChange={change} />);
    expect(html).toContain('role="checkbox"');
    expect(html).toContain(`aria-checked="${aria}"`);
    expect(html).toContain('type="button"');
    expect(html).toContain('data-solace-selection-kind="checkbox"');
    expect(html).toContain(`data-solace-selection="${cue.toLowerCase()}"`);
    expect(html).toContain('data-solace-selection-cue=""');
    expect(html).toContain('aria-hidden="true"');
    expect(html).toContain(`>${cue}</span>`);
    expect(html).toContain(">Show notes</span>");
  });
}

test("disabled controls retain selected state without accepting activation", () => {
  const toggle = renderToString(<ToggleButton label="Bold" state="mixed" disabled onChange={change} />);
  const checkbox = renderToString(<Checkbox label="Show notes" state={true} disabled onChange={change} />);
  expect(toggle).toContain('aria-pressed="mixed"');
  expect(checkbox).toContain('aria-checked="true"');
  expect(toggle).toContain('disabled=""');
  expect(checkbox).toContain('disabled=""');
});

test("invalid labels and invalid controlled values refuse before rendering", () => {
  for (const Control of [ToggleButton, Checkbox]) {
    expect(() => renderToString(<Control label=" " state={true} onChange={change} />)).toThrow(TypeError);
    expect(() => renderToString(<Control label="Meaningful" state={"maybe" as SelectionState} onChange={change} />)).toThrow(TypeError);
  }
});

test("rendering is passive and never asks the host to transition", () => {
  const proposed: boolean[] = [];
  for (const Control of [ToggleButton, Checkbox]) {
    for (const [state] of states) {
      renderToString(<Control label="Meaningful" state={state} onChange={next => proposed.push(next)} />);
    }
  }
  expect(proposed).toEqual([]);
});

test("public entry exposes only the two Solace selection wrappers", () => {
  expect(Object.keys(publicEntry).sort()).toEqual(["Checkbox", "ToggleButton"]);
});
