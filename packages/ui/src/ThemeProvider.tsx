import { useSyncExternalStore, type ReactNode } from "react";

export type ResolvedTheme = "light" | "dark";
export type ThemePreference = ResolvedTheme | "system";

export interface ThemeProviderProps {
  readonly preference: ThemePreference;
  /** The server's system resolution (also passed during hydration); defaults to light. */
  readonly initialSystemTheme?: ResolvedTheme;
  readonly children?: ReactNode;
}

const systemQuery = "(prefers-color-scheme: dark)";

function systemMedia(): MediaQueryList | undefined {
  return typeof window !== "undefined" && typeof window.matchMedia === "function"
    ? window.matchMedia(systemQuery)
    : undefined;
}

function subscribeToSystem(notify: () => void): () => void {
  const media = systemMedia();
  if (!media) return () => {};
  media.addEventListener("change", notify);
  return () => media.removeEventListener("change", notify);
}

function noSubscription(): () => void {
  return () => {};
}

/**
 * One independent UI scope. Import the opt-in theme stylesheet in the host.
 * Preference is controlled by the caller; this component never changes the
 * document, page-level attributes, stored preferences, or authored colors.
 */
export function ThemeProvider({
  preference,
  initialSystemTheme = "light",
  children,
}: ThemeProviderProps) {
  const serverTheme = preference === "system" ? initialSystemTheme : preference;
  const theme = useSyncExternalStore(
    preference === "system" ? subscribeToSystem : noSubscription,
    () => {
      if (preference !== "system") return preference;
      const media = systemMedia();
      return media ? (media.matches ? "dark" : "light") : initialSystemTheme;
    },
    () => serverTheme,
  );
  return <div data-solace-theme={theme}>{children}</div>;
}
