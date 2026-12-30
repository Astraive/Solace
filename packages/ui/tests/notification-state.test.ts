import { expect, test } from "bun:test";
import {
  createNotificationQueue,
  upsertNotification,
  dismissNotification,
  type NotificationInput,
  type NotificationQueueState,
  type NotificationTransition,
} from "../src/notification-state";

function changed(result: NotificationTransition): NotificationQueueState {
  expect(result.kind).toBe("changed");
  if (result.kind !== "changed") throw new Error("expected a notification state change");
  return result.state;
}

const pending = {
  id: "save", text: "Saving page", tone: "pending", urgency: "polite",
} as const satisfies NotificationInput;
const success = {
  id: "save", text: "Page saved", tone: "success", urgency: "polite",
} as const satisfies NotificationInput;
const failure = {
  id: "import", text: "Couldn't import page", tone: "failure", urgency: "urgent",
} as const satisfies NotificationInput;

test("each independent queue starts empty and publishes explicit status text in one channel", () => {
  const empty = createNotificationQueue();
  const other = createNotificationQueue();
  expect(empty.items).toEqual([]);
  expect(empty.announcements).toEqual({ polite: null, urgent: null });
  const first = changed(upsertNotification(empty, pending));
  expect(first.items).toEqual([{ ...pending, label: "Pending" }]);
  expect(first.announcements.polite).toEqual({ id: "save", text: "Pending: Saving page" });
  expect(first.announcements.urgent).toBeNull();
  const second = changed(upsertNotification(first, failure));
  expect(second.items.map(row => row.label)).toEqual(["Pending", "Error"]);
  expect(second.announcements.polite).toBe(first.announcements.polite);
  expect(second.announcements.urgent).toEqual({ id: "import", text: "Error: Couldn't import page" });
  expect(other.items).toEqual([]);
  expect(other.announcements).toEqual({ polite: null, urgent: null });
});

test("replaying an identical same-ID tuple is unchanged by identity and never re-announces", () => {
  const state = changed(upsertNotification(createNotificationQueue(), pending));
  const repeated = upsertNotification(state, { ...pending });
  expect(repeated.kind).toBe("unchanged");
  expect(repeated.state).toBe(state);
  expect(repeated.state.items).toBe(state.items);
  expect(repeated.state.items).toHaveLength(1);
  expect(repeated.state.announcements).toBe(state.announcements);
  expect(repeated.state.announcements.polite).toBe(state.announcements.polite);
  expect(repeated.state.announcements.urgent).toBe(state.announcements.urgent);
});

test("a changed same-ID status replaces its row in place and changes only its intended announcement", () => {
  const first = changed(upsertNotification(createNotificationQueue(), pending));
  const before = changed(upsertNotification(first, failure));
  const oldFailure = before.items[1];
  const after = changed(upsertNotification(before, success));
  expect(after.items.map(item => item.id)).toEqual(["save", "import"]);
  expect(after.items[0]).toEqual({ ...success, label: "Success" });
  expect(after.items[1]).toBe(oldFailure);
  expect(after.announcements.polite).toEqual({ id: "save", text: "Success: Page saved" });
  expect(after.announcements.polite).not.toBe(before.announcements.polite);
  expect(after.announcements.urgent).toBe(before.announcements.urgent);
  expect(before.items[0]).toEqual({ ...pending, label: "Pending" });
  expect(upsertNotification(after, { ...success }).state).toBe(after);
});

test("a failure can move to the urgent channel without recreating the other channel", () => {
  const polite = { ...failure, urgency: "polite" } as const;
  const before = changed(upsertNotification(createNotificationQueue(), polite));
  const after = changed(upsertNotification(before, failure));
  expect(after.items).toEqual([{ ...failure, label: "Error" }]);
  expect(after.announcements.polite).toBe(before.announcements.polite);
  expect(after.announcements.urgent).toEqual({ id: failure.id, text: "Error: " + failure.text });
  expect(upsertNotification(after, { ...failure }).state).toBe(after);
});

test("dismissal removes only the requested item and issues no new announcement or focus action", () => {
  const state = changed(upsertNotification(changed(upsertNotification(createNotificationQueue(), pending)), failure));
  const after = changed(dismissNotification(state, pending.id));
  expect(after.items).toEqual([{ ...failure, label: "Error" }]);
  expect(after.items[0]).toBe(state.items[1]);
  expect(after.announcements).toBe(state.announcements);
  expect(Object.keys(after)).toEqual(["items", "announcements"]);
  expect(dismissNotification(after, "absent")).toEqual({ kind: "unchanged", state: after });
  expect(dismissNotification(after, "absent").state).toBe(after);
  const reissued = changed(upsertNotification(after, pending));
  expect(reissued.items.map(item => item.id)).toEqual(["import", "save"]);
  expect(reissued.announcements.polite).not.toBe(after.announcements.polite);
  expect(reissued.announcements.urgent).toBe(after.announcements.urgent);
});

test("invalid ordinary status inputs refuse explicitly without replacing state", () => {
  const state = changed(upsertNotification(createNotificationQueue(), pending));
  const invalid = [
    [{ ...pending, id: " " }, "invalid-id"],
    [{ ...pending, text: " " }, "missing-text"],
    [{ ...pending, urgency: "urgent" }, "invalid-urgency"],
  ] as const;
  for (const [input, reason] of invalid) {
    const result = upsertNotification(state, input);
    expect(result).toEqual({ kind: "refused", reason, state });
    expect(result.state).toBe(state);
  }
});

test("input text and historical snapshots remain immutable and unnormalized", () => {
  const input: NotificationInput = { ...pending, id: "save 42", text: "  Saving page… " };
  const before = JSON.stringify(input);
  const state = changed(upsertNotification(createNotificationQueue(), input));
  expect(JSON.stringify(input)).toBe(before);
  expect(state.items[0]!.id).toBe(input.id);
  expect(state.items[0]!.text).toBe(input.text);
  expect(state.announcements.polite!.text).toBe("Pending: " + input.text);
  expect(Object.isFrozen(state)).toBe(true);
  expect(Object.isFrozen(state.items)).toBe(true);
  expect(Object.isFrozen(state.items[0])).toBe(true);
  expect(Object.isFrozen(state.announcements)).toBe(true);
  expect(Object.isFrozen(state.announcements.polite)).toBe(true);
});
