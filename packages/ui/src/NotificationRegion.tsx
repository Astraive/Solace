import { useLayoutEffect, useRef, type RefObject } from "react";
import { StatusContent } from "./StatusMessage";
import type { NotificationQueueState } from "./notification-state";

export interface NotificationRegionProps {
  readonly state: NotificationQueueState;
  readonly onDismiss: (id: string) => void;
  readonly showGlyphs?: boolean;
  /** Optional host-owned destination after a focused dismissal is committed. */
  readonly returnFocusRef?: RefObject<HTMLElement | null>;
}

/**
 * Passive controlled projection of the Solace queue. The two live regions
 * stay mounted; only their sequence-keyed text changes. The visible rows
 * are not themselves live. No independent queue, timers or shortcuts.
 */
export function NotificationRegion({ state, onDismiss, showGlyphs = true, returnFocusRef }: NotificationRegionProps) {
  const pendingFocus = useRef<{ id: string; button: HTMLButtonElement } | null>(null);
  useLayoutEffect(() => {
    const pending = pendingFocus.current;
    pendingFocus.current = null;
    if (!pending || state.items.some(item => item.id === pending.id)) return;
    const target = returnFocusRef?.current;
    const doc = pending.button.ownerDocument;
    // Restore only after that explicit, focused close is committed, and
    // never override focus the host or the user has already moved elsewhere.
    if (target?.isConnected && target.ownerDocument === doc
        && (doc.activeElement === pending.button || doc.activeElement === doc.body)) {
      target.focus({ preventScroll: true });
    }
  }, [state.items, returnFocusRef]);

  function dismiss(id: string, button: HTMLButtonElement) {
    pendingFocus.current = button.ownerDocument.activeElement === button ? { id, button } : null;
    try { onDismiss(id); }
    catch (error) { pendingFocus.current = null; throw error; }
  }

  const { polite, urgent } = state.announcements;
  return <section data-solace-notification-region="" aria-label="Notifications">
    <div data-solace-announcement="polite" role="status" aria-atomic="true">
      {polite && <span key={polite.sequence} data-solace-announcement-sequence={polite.sequence}>{polite.text}</span>}
    </div>
    <div data-solace-announcement="urgent" role="alert" aria-atomic="true">
      {urgent && <span key={urgent.sequence} data-solace-announcement-sequence={urgent.sequence}>{urgent.text}</span>}
    </div>
    <ul data-solace-notification-list="">
      {state.items.map(item => <li key={item.id} data-solace-notification-item=""
        data-solace-notification-id={item.id} data-solace-status-tone={item.tone}
        data-solace-status-urgency={item.urgency}>
        <span data-solace-notification-content=""><StatusContent tone={item.tone} text={item.text} showGlyph={showGlyphs} /></span>
        <button type="button" data-solace-notification-dismiss=""
          aria-label={`Dismiss ${item.label}: ${item.text}`}
          onClick={event => dismiss(item.id, event.currentTarget)}>Dismiss</button>
      </li>)}
    </ul>
  </section>;
}
