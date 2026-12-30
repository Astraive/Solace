import { useLayoutEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { ThemeProvider, type ThemePreference } from "../../src/ThemeProvider";
import { StatusMessage } from "../../src/StatusMessage";
import { NotificationRegion } from "../../src/NotificationRegion";
import { createNotificationQueue, dismissNotification, upsertNotification, type NotificationInput } from "../../src/notification-state";

// Original synthetic status fixture only. These controls are not package APIs.
const messages = {
  pending: { id: "save", text: "Saving changes", tone: "pending", urgency: "polite" },
  success: { id: "save", text: "Changes saved", tone: "success", urgency: "polite" },
  failure: { id: "import", text: "Import failed", tone: "failure", urgency: "urgent" },
  sameText: { id: "save-copy", text: "Changes saved", tone: "success", urgency: "polite" },
  invalid: { id: "invalid", text: "Invalid urgent pending", tone: "pending", urgency: "urgent" },
  sync: { id: "sync", text: "Sync pending", tone: "pending", urgency: "polite" },
} as const satisfies Record<string, NotificationInput>;
type MessageStep = keyof typeof messages | "dismiss-save" | "dark";
declare global {
  interface Window {
    statusFixture?: { apply: (step: MessageStep) => string };
  }
}

function Fixture() {
  const [state, setState] = useState(createNotificationQueue);
  const [theme, setTheme] = useState<ThemePreference>("light");
  const editor = useRef<HTMLTextAreaElement>(null);
  useLayoutEffect(() => {
    window.statusFixture = { apply(step) {
      if (step === "dark") {
        flushSync(() => setTheme("dark"));
        return "theme-changed";
      }
      const result = step === "dismiss-save" ? dismissNotification(state, "save") : upsertNotification(state, messages[step]);
      if (result.kind === "changed") flushSync(() => setState(result.state));
      return result.kind === "refused" ? result.reason : result.kind;
    } };
    return () => { delete window.statusFixture; };
  }, [state, theme]);
  return <>
    <ThemeProvider preference={theme}>
      <main id="test-scope" style={{ padding: "16px", backgroundColor: "var(--solace-canvas)", color: "var(--solace-text)" }}>
        <h1>Original synthetic status fixture</h1>
        <label htmlFor="editor">Editor</label>{" "}
        <textarea id="editor" ref={editor} defaultValue="Original user draft" />
        <p id="authored" style={{ color: "#c04521", backgroundColor: "#2546ac" }}>Original authored color</p>
        <aside id="inline-statuses" aria-label="Inline status examples">
          <StatusMessage tone="pending" text="Working" />{" "}
          <StatusMessage tone="success" text="Done" />{" "}
          <StatusMessage tone="failure" urgency="urgent" text="Failed" />
        </aside>
        <NotificationRegion state={state} returnFocusRef={editor}
          onDismiss={id => setState(previous => dismissNotification(previous, id).state)} />
      </main>
    </ThemeProvider>
    <p id="outside" style={{ color: "#a8258f", backgroundColor: "#2ab75d" }}>Original outside color</p>
  </>;
}

const root = document.getElementById("root");
if (!root) throw Error("missing original fixture root");
createRoot(root).render(<Fixture />);
