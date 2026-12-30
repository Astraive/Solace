import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { StatusMessage } from "../src/StatusMessage";
import { NotificationRegion } from "../src/NotificationRegion";
import { createNotificationQueue, upsertNotification, dismissNotification } from "../src/notification-state";

const add = upsertNotification;

test("inline status exposes explicit text, distinct decorative glyphs and declared live semantics", () => {
  const markup = renderToStaticMarkup(<>
    <StatusMessage tone="pending" text="Saving changes" />
    <StatusMessage tone="success" text="Changes saved" />
    <StatusMessage tone="failure" urgency="urgent" text="Import failed" />
    <StatusMessage tone="success" text="No decoration" showGlyph={false} />
  </>);
  expect(typeof document).toBe("undefined");
  expect(markup.match(/role="status"/g)).toHaveLength(3);
  expect(markup.match(/role="alert"/g)).toHaveLength(1);
  expect(markup.match(/aria-atomic="true"/g)).toHaveLength(4);
  expect(markup.match(/aria-hidden="true"/g)).toHaveLength(3);
  for (const label of ["Pending:", "Success:", "Error:"]) expect(markup).toContain(label);
  for (const text of ["Saving changes", "Changes saved", "Import failed", "No decoration"]) expect(markup).toContain(text);
  const glyphs = Array.from(markup.matchAll(/data-solace-status-glyph="" aria-hidden="true">([^<]+)</g), match => match[1]);
  expect(glyphs).toHaveLength(3);
  expect(new Set(glyphs).size).toBe(3);
});

test("notification region starts with persistent empty independent channels and no focusable dismissals", () => {
  const markup = renderToStaticMarkup(<NotificationRegion state={createNotificationQueue()} onDismiss={() => { throw Error("SSR must not dismiss"); }} />);
  expect(markup).toContain('aria-label="Notifications"');
  expect(markup).toContain('data-solace-announcement="polite" role="status" aria-atomic="true"></div>');
  expect(markup).toContain('data-solace-announcement="urgent" role="alert" aria-atomic="true"></div>');
  expect(markup).not.toContain("<button");
});

test("queue visuals are not live; exact replay and dismissal retain single independent channel identity", () => {
  const initial = createNotificationQueue();
  const save = { id: "save", text: "Saved", tone: "success", urgency: "polite" } as const;
  const failure = { id: "import", text: "Import failed", tone: "failure", urgency: "urgent" } as const;
  const state = add(add(initial, save).state, failure).state;
  const render = (s: typeof state) => renderToStaticMarkup(<NotificationRegion state={s} onDismiss={() => {}} />);
  const markup = render(state);
  expect(markup.match(/role="status"/g)).toHaveLength(1);
  expect(markup.match(/role="alert"/g)).toHaveLength(1);
  expect(markup.match(/data-solace-notification-item=""/g)).toHaveLength(2);
  expect(markup.match(/type="button"/g)).toHaveLength(2);
  expect(markup).toContain('aria-label="Dismiss Success: Saved"');
  expect(markup).toContain('aria-label="Dismiss Error: Import failed"');
  expect(markup).toContain('data-solace-announcement-sequence="1">Success: Saved</span>');
  expect(markup).toContain('data-solace-announcement-sequence="1">Error: Import failed</span>');
  expect(render(add(state, save).state)).toBe(markup);
  const dismissed = render(dismissNotification(state, "save").state);
  expect(dismissed.match(/data-solace-notification-item=""/g)).toHaveLength(1);
  expect(dismissed).toContain('data-solace-announcement-sequence="1">Success: Saved</span>');
  expect(dismissed).not.toContain('aria-label="Dismiss Success: Saved"');
});
