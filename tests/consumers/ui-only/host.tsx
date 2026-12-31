import { createRoot } from "react-dom/client";
import { useState } from "react";
import { Button } from "solace-ui/buttons";
import { ThemeProvider, type ResolvedTheme } from "solace-ui/theme";
// Explicit optional public styles. The independent browser baseline loads
// the actual emitted JS first, then the two exact installed CSS files.
import "solace-ui/theme.css";
import "solace-ui/buttons.css";

type FixtureController = Readonly<{ ledger: string[]; setLight: (mode: ResolvedTheme) => void }>;
const ledger: string[] = [];
declare global { interface Window { localUi015: FixtureController } }

function LocalHost() {
  const [light, setLight] = useState<ResolvedTheme>("light");
  window.localUi015 = { ledger, setLight };
  const canvas = {backgroundColor: "var(--solace-canvas, #f6f8fb)", color: "var(--solace-text, #243b55)",
                  padding: "12px", margin: "8px 0", border: "1px solid #8d8d8d"};
  const record = (id: string) => () => { ledger.push(id); };
  return <>
    <div id="light-root"><ThemeProvider preference={light}>
      <section data-local-canvas style={canvas}>
        <p id="light-authored" className="authored">Original authored sample</p>
        <div id="light-action" data-local-action-id>
          <Button label="Local light draft" onAction={record("light-action")}/>
        </div>
      </section>
    </ThemeProvider></div>
    <div id="dark-root"><ThemeProvider preference="dark">
      <section data-local-canvas style={canvas}>
        <p id="dark-authored" className="authored">Original authored sample</p>
        <div id="dark-action" data-local-action-id>
          <Button label="Local dark draft" onAction={record("dark-action")}/>
        </div>
        <div id="disabled-action" data-local-action-id>
          <Button label="Disabled local draft" disabled onAction={record("disabled-action")}/>
        </div>
      </section>
    </ThemeProvider></div>
  </>;
}
const mount = document.getElementById("local-host");
if (!mount) throw new Error("missing synthetic host");
createRoot(mount).render(<LocalHost />);
