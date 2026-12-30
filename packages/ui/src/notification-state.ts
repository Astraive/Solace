/** Internal ephemeral UI notification state; no host or renderer effects. */
export type NotificationTone = "pending" | "success" | "failure";
export type NotificationUrgency = "polite" | "urgent";

export interface NotificationInput {
  readonly id: string;
  readonly text: string;
  readonly tone: NotificationTone;
  readonly urgency: NotificationUrgency;
}

const LABELS = Object.freeze({
  pending: "Pending",
  success: "Success",
  failure: "Error",
} as const satisfies Record<NotificationTone, string>);

export interface NotificationEntry extends NotificationInput {
  readonly label: (typeof LABELS)[NotificationTone];
}

/** Identity of one intended announcement, separate from visible queue rows. */
export interface NotificationAnnouncement {
  readonly id: string;
  readonly text: string;
  /** Monotonic event identity for this channel (not a timer or focus command). */
  readonly sequence: number;
}

export interface NotificationQueueState {
  readonly items: readonly NotificationEntry[];
  readonly announcements: Readonly<Record<NotificationUrgency, NotificationAnnouncement | null>>;
}

export type NotificationTransition =
  | { readonly kind: "changed" | "unchanged"; readonly state: NotificationQueueState }
  | {
      readonly kind: "refused";
      readonly state: NotificationQueueState;
      readonly reason: "invalid-id" | "missing-text" | "invalid-tone" | "invalid-urgency"
        | "announcement-sequence-exhausted";
    };

export function createNotificationQueue(): NotificationQueueState {
  return Object.freeze({
    items: Object.freeze([] as NotificationEntry[]),
    announcements: Object.freeze({ polite: null, urgent: null }),
  });
}

function nonempty(value: string): boolean {
  return typeof value === "string" && value.trim().length > 0;
}

/**
 * Insert a new notification or replace its existing stable-ID row.
 * An exact replay returns the original state, including the announcement
 * identities. Only a genuine accepted state change creates one new
 * announcement, on its declared channel. Urgent delivery is for failures.
 */
export function upsertNotification(
  state: NotificationQueueState,
  input: NotificationInput,
): NotificationTransition {
  if (!nonempty(input.id)) return { kind: "refused", reason: "invalid-id", state };
  if (!nonempty(input.text)) return { kind: "refused", reason: "missing-text", state };
  if (!Object.hasOwn(LABELS, input.tone)) return { kind: "refused", reason: "invalid-tone", state };
  if ((input.urgency !== "polite" && input.urgency !== "urgent")
      || (input.urgency === "urgent" && input.tone !== "failure")) {
    return { kind: "refused", reason: "invalid-urgency", state };
  }
  const index = state.items.findIndex(item => item.id === input.id);
  const previous = state.items[index];
  if (previous !== undefined && previous.text === input.text
      && previous.tone === input.tone && previous.urgency === input.urgency) {
    return { kind: "unchanged", state };
  }

  const priorAnnouncement = state.announcements[input.urgency];
  const priorSequence = priorAnnouncement === null ? 0 : priorAnnouncement.sequence;
  if (!Number.isSafeInteger(priorSequence) || priorSequence < 0
      || (priorAnnouncement !== null && priorSequence === 0)
      || priorSequence >= Number.MAX_SAFE_INTEGER) {
    return { kind: "refused", reason: "announcement-sequence-exhausted", state };
  }

  const entry = Object.freeze({
    id: input.id,
    text: input.text,
    tone: input.tone,
    urgency: input.urgency,
    label: LABELS[input.tone],
  });
  const items = [...state.items];
  if (index < 0) items.push(entry);
  else items[index] = entry;

  const announcement = Object.freeze({
    id: entry.id, text: `${entry.label}: ${entry.text}`, sequence: priorSequence + 1,
  });
  const announcements = Object.freeze({
    ...state.announcements,
    [entry.urgency]: announcement,
  });

  return {
    kind: "changed",
    state: Object.freeze({ items: Object.freeze(items), announcements }),
  };
}

/**
 * Remove one visible row. Dismissal never creates an announcement,
 * changes focus or starts a timer; an absent ID is an identity no-op.
 */
export function dismissNotification(state: NotificationQueueState, id: string): NotificationTransition {
  const index = state.items.findIndex(item => item.id === id);
  if (index < 0) return { kind: "unchanged", state };
  const items = state.items.filter((_, i) => i !== index);
  return {
    kind: "changed",
    state: Object.freeze({ items: Object.freeze(items), announcements: state.announcements }),
  };
}
