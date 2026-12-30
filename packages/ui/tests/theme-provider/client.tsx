import { hydrateRoot, type Root } from "react-dom/client";
import { type ThemePreference } from "solace-ui/theme";
import { rootNames, RootFixture, type RootName } from "./fixture";

const roots = new Map<RootName, Root>();
const hydrated = new Set<RootName>();
const recoverableErrors: string[] = [];
function reportHydration(name: RootName) {
  hydrated.add(name);
}
function start() {
  for (const name of rootNames) {
    const element = document.getElementById("root-" + name);
    if (!(element instanceof HTMLElement)) throw new Error("missing-host-root");
    roots.set(name, hydrateRoot(element,
      <RootFixture name={name} preference={name} onHydrated={reportHydration} />,
      { onRecoverableError: () => { recoverableErrors.push("hydration-recoverable-error"); } },
    ));
  }
}
function setPreference(name: RootName, preference: ThemePreference) {
  const root = roots.get(name);
  if (!root || !hydrated.has(name)) throw new Error("root-not-hydrated");
  root.render(<RootFixture name={name} preference={preference} onHydrated={reportHydration} />);
}
function dispose(name: RootName) {
  const root = roots.get(name);
  if (!root) throw new Error("root-not-live");
  root.unmount();
  roots.delete(name);
}
declare global {
  interface Window {
    themeFixture: {
      setPreference: typeof setPreference;
      dispose: typeof dispose;
      state: () => { hydrated: RootName[]; live: RootName[]; recoverableErrors: string[] };
    };
  }
}
window.themeFixture = {
  setPreference,
  dispose,
  state: () => ({ hydrated: [...hydrated], live: [...roots.keys()], recoverableErrors: [...recoverableErrors] }),
};
start();
