import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { createAgent, type AgentAction } from "@ui-sdk/react/agent";
import { ThemeProvider, type ResolvedTheme } from "../../src/ThemeProvider";
import { ToggleButton } from "../../src/ToggleButton";
import { Checkbox } from "../../src/Checkbox";
import type { SelectionState } from "../../src/selection-control";

const entries = [
  ["t0", "toggle", "Bold", false, false, true],
  ["t1", "toggle", "Italic", true, false, true],
  ["tm", "toggle", "Underline", "mixed", false, true],
  ["td", "toggle", "Unavailable format", true, true, false],
  ["th", "toggle", "Locked style", false, false, false],
  ["c0", "checkbox", "Show notes", false, false, true],
  ["c1", "checkbox", "Show hints", true, false, true],
  ["cm", "checkbox", "Select group", "mixed", false, true],
  ["cd", "checkbox", "Archived option", "mixed", true, false],
  ["ch", "checkbox", "Locked preview", false, false, false],
] as const;
type Id = typeof entries[number][0];
type Proposal = { id: Id; next: boolean; adopted: boolean };
const initial = () => Object.fromEntries(entries.map(([id, , , state]) => [id, state])) as Record<Id, SelectionState>;
const proposals: Proposal[] = [];
const decisions: { step: AgentAction; allowed: boolean }[] = [];
const authorized = new Map<string, { label: string; component: string; action: string }>();
// Fixed original synthetic fixture only. No agent tools, network or product
// authority; independently checks the version-matched primitive's local path.
const agent = createAgent({
  allow(step) {
    const match = authorized.get(step.ref);
    const allowed = !!match && match.component === step.component && match.label === step.label
      && match.action === step.action && step.args.length === 1 && step.args[0] === true && !step.confirm;
    decisions.push({ step, allowed });
    return allowed;
  },
});

function Fixture() {
  const [states, setStates] = useState(initial);
  const [theme, setTheme] = useState<ResolvedTheme>("light");
  useEffect(() => {
    window.selectionFixture = {
      setTheme,
      reset: () => setStates(initial()),
      ledger: () => ({ proposals: [...proposals], decisions: [...decisions] }),
      async agentCase(which) {
        const prior = agent.snapshot();
        const one = (id: Id) => {
          const entry = entries.find(row => row[0] === id)!;
          const matches = prior.filter(row => row.label === entry[2] && row.component === entry[1] && !row.offPage);
          if (matches.length !== 1 || !matches[0]) throw new Error("fixture:control-identity");
          return matches[0];
        };
        authorized.clear();
        for (const id of ["t0", "c0"] as const) {
          const row = one(id);
          authorized.set(row.ref, {
            label: row.label!, component: id === "t0" ? "toggle" : "checkbox",
            action: id === "t0" ? "setPressed" : "setChecked",
          });
        }
        const id = which === "toggle" ? "t0" : which === "checkbox" ? "c0"
          : which === "disabled" ? "td" : which === "held" ? "ch" : "t0";
        const ref = one(id).ref;
        const action = which === "wrong" ? "setChecked"
          : which === "toggle" || which === "disabled" ? "setPressed" : "setChecked";
        const result = await agent.act({ steps: [{ ref, action, args: [true] }] });
        return { prior, request: { ref, action, args: [true] }, result, after: agent.snapshot() };
      },
    };
  }, []);
  return <ThemeProvider preference={theme}>
    <main className="fixture">
      <button id="before" type="button">Before controls</button>
      <section aria-label="Formatting controls">
        {entries.filter(row => row[1] === "toggle").map(([id, , label, , disabled, adopted]) =>
          <div id={id} key={id}><ToggleButton label={label} state={states[id]} disabled={disabled}
            onChange={next => {
              proposals.push({ id, next, adopted });
              if (adopted) setStates(old => ({ ...old, [id]: next }));
            }} /></div>)}
      </section>
      <section aria-label="Preview preferences">
        {entries.filter(row => row[1] === "checkbox").map(([id, , label, , disabled, adopted]) =>
          <div id={id} key={id}><Checkbox label={label} state={states[id]} disabled={disabled}
            onChange={next => {
              proposals.push({ id, next, adopted });
              if (adopted) setStates(old => ({ ...old, [id]: next }));
            }} /></div>)}
      </section>
      <button id="after" type="button">After controls</button>
      <p id="authored" style={{color:"#c04521", backgroundColor:"#2546ac"}}>Original authored colors</p>
    </main>
  </ThemeProvider>;
}

declare global {
  interface Window {
    selectionFixture: {
      setTheme: (theme: ResolvedTheme) => void;
      reset: () => void;
      ledger: () => {proposals: Proposal[]; decisions: typeof decisions};
      agentCase: (which: "toggle" | "checkbox" | "disabled" | "held" | "wrong") => Promise<unknown>;
    };
  }
}

const target = document.getElementById("app");
if (!target) throw new Error("fixture:root");
createRoot(target, { identifierPrefix: "ui007-" }).render(<Fixture />);
