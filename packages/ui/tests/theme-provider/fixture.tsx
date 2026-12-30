import { useEffect } from "react";
import { ThemeProvider, type ThemePreference } from "solace-ui/theme";

export const rootNames = ["light", "dark", "system"] as const;
export type RootName = typeof rootNames[number];

// Original synthetic host-only colors and image; deliberately not UI tokens.
const authored = { color: "#c04521", backgroundColor: "#2546ac" };
function Contents({ name }: { name: string }) {
  return (
    <section id={name + "-scope"} className="sample">
      <p id={name + "-chrome"} className="chrome">{name} UI sample</p>
      <p id={name + "-authored"} style={authored}>Authored color</p>
      <img id={name + "-image"} src="/authored-swatch.svg" alt="Two colored bands" width={24} height={16} />
    </section>
  );
}

export function RootFixture({
  name, preference, onHydrated,
}: {
  name: RootName;
  preference: ThemePreference;
  onHydrated?: (name: RootName) => void;
}) {
  useEffect(() => { onHydrated?.(name); }, [name, onHydrated]);
  return (
    <ThemeProvider preference={preference} initialSystemTheme="light">
      <Contents name={name} />
      {name === "system" && <ThemeProvider preference="light"><Contents name="nested" /></ThemeProvider>}
    </ThemeProvider>
  );
}

export function OutsideFixture() {
  return <Contents name="outside" />;
}
