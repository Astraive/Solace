import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { Dialog, type DialogProps, type DialogRequest } from "solace-ui/dialog";

const base: DialogProps = {
  open: false, intent: "neutral", triggerLabel: "Review draft",
  title: "Review local draft", description: "Review the local-only synthetic note.",
  cancelLabel: "Cancel review", confirmLabel: "Accept review", cancellable: true,
  fallbackFocus: () => null, onRequest: () => {},
};

test("closed neutral dialog has a named native invocation and no open controls", () => {
  const html=renderToString(<Dialog {...base} />);
  expect(html).toContain("<button");
  expect(html).toContain('type="button"');
  expect(html).toContain(">Review draft</button>");
  expect(html).toContain('data-solace-dialog-intent="neutral"');
  expect(html).not.toContain('role="dialog"');
  expect(html).not.toContain("Accept review");
});

test("destructive dialog identifies its intent while remaining closed and passive", () => {
  const requests: DialogRequest[]=[];
  const html=renderToString(<Dialog {...base} intent="destructive" triggerLabel="Discard draft"
    title="Discard the draft?" description="This discards only the local synthetic draft."
    confirmLabel="Discard draft" onRequest={request=>requests.push(request)} />);
  expect(html).toContain('data-solace-dialog-intent="destructive"');
  expect(html).toContain(">Discard draft</button>");
  expect(html).not.toContain('role="alertdialog"');
  expect(requests).toEqual([]);
});

test("trigger may disappear; closed owner is still mounted with scoped host container", () => {
  const html=renderToString(<Dialog {...base} triggerLabel={null} />);
  expect(html).toContain("data-solace-dialog-portal");
  expect(html).not.toContain("<button");
});

test("unknown intent, ambiguous or blank labels, and missing fallback refuse", () => {
  expect(()=>renderToString(<Dialog {...base} intent={"unknown" as DialogProps["intent"]} />)).toThrow(TypeError);
  expect(()=>renderToString(<Dialog {...base} triggerLabel=" " />)).toThrow(TypeError);
  expect(()=>renderToString(<Dialog {...base} title=" " />)).toThrow(TypeError);
  expect(()=>renderToString(<Dialog {...base} description=" " />)).toThrow(TypeError);
  expect(()=>renderToString(<Dialog {...base} cancelLabel="" />)).toThrow(TypeError);
  expect(()=>renderToString(<Dialog {...base} confirmLabel=" " />)).toThrow(TypeError);
  expect(()=>renderToString(<Dialog {...base} cancelLabel="Same" confirmLabel="Same" />)).toThrow(TypeError);
  expect(()=>renderToString(<Dialog {...base} fallbackFocus={null as unknown as DialogProps["fallbackFocus"]} />)).toThrow(TypeError);
});

test("an initially open caller does not mount an unscoped server popup or issue an implicit confirmation", () => {
  const requests: DialogRequest[]=[];
  const html=renderToString(<Dialog {...base} open onRequest={request=>requests.push(request)} />);
  expect(html).toContain("data-solace-dialog-portal");
  expect(html).not.toContain("Accept review");
  expect(requests).toEqual([]);
});
