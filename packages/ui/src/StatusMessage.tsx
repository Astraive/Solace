import type { NotificationTone } from "./notification-state";

const labels = {
  pending: "Pending",
  success: "Success",
  failure: "Error",
} as const satisfies Record<NotificationTone, string>;
const glyphs = {
  pending: "…",
  success: "✓",
  failure: "!",
} as const satisfies Record<NotificationTone, string>;

interface StatusContentProps {
  readonly tone: NotificationTone;
  readonly text: string;
  readonly showGlyph?: boolean;
}

/** Non-live visual content shared with the controlled notification rows. */
export function StatusContent({ tone, text, showGlyph = true }: StatusContentProps) {
  return <>
    {showGlyph && <span data-solace-status-glyph="" aria-hidden="true">{glyphs[tone]}</span>}
    <span data-solace-status-label="">{labels[tone]}:</span>{" "}
    <span data-solace-status-text="">{text}</span>
  </>;
}

export type StatusMessageProps = StatusContentProps & (
  | { readonly tone: "pending" | "success"; readonly urgency?: "polite" }
  | { readonly tone: "failure"; readonly urgency?: "polite" | "urgent" }
);

/** An inline native status. Urgent announcement is explicit and failure-only. */
export function StatusMessage({ tone, text, showGlyph, urgency = "polite" }: StatusMessageProps) {
  const urgent = tone === "failure" && urgency === "urgent";
  return <span data-solace-status-message="" data-solace-status-tone={tone}
    data-solace-status-urgency={urgent ? "urgent" : "polite"}
    role={urgent ? "alert" : "status"} aria-atomic="true">
    <StatusContent tone={tone} text={text} showGlyph={showGlyph} />
  </span>;
}
