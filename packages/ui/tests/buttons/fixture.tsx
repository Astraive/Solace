import { useLayoutEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { ThemeProvider } from "solace-ui/theme";
import { Button, IconButton } from "solace-ui/buttons";

type Theme = "light" | "dark";
type Action = "rename" | "insert" | "save" | "refresh" | "unavailable" | "disabled-busy" | "trash";
const actions: readonly Action[] = ["rename","insert","save","refresh","unavailable","disabled-busy","trash"];
function empty() {
  return { calls: Object.fromEntries(actions.map(x=>[x,0])) as Record<Action,number>,
    order: [] as Action[], submits:0 };
}
const ledger = {light:empty(),dark:empty()};
const gates = new Map<Theme, () => void>();
const setters = new Map<Theme, (value:boolean)=>void>();
const nativeEvents: {theme:string; control:string; type:string; key:string|null; trusted:boolean}[] = [];

function hit(theme:Theme,action:Action) {
  ledger[theme].calls[action]++;
  ledger[theme].order.push(action);
}
function save(theme:Theme) {
  hit(theme,"save");
  if(gates.has(theme)) throw new Error("fixture duplicate pending proposal");
  return new Promise<void>(resolve=>gates.set(theme,resolve));
}
function Fixture({theme}:{theme:Theme}) {
  const [busy,setBusy]=useState(true);
  useLayoutEffect(()=>{
    setters.set(theme,setBusy);
    return ()=> {setters.delete(theme);};
  },[theme]);
  return <ThemeProvider preference={theme}>
    <section data-fixture-theme={theme}>
      <h2>{theme === "light" ? "Light controls" : "Dark controls"}</h2>
      <form onSubmit={event=>{event.preventDefault();ledger[theme].submits++;}}>
        <button type="button" data-control="before">Before</button>
        <span data-control="rename"><Button label="Rename draft" onAction={()=>hit(theme,"rename")}/></span>
        <span data-control="insert"><IconButton name="Insert block" icon={
          <svg viewBox="0 0 8 8" fill="none" aria-label="Decorative fixture plus">
            <path d="M4 1V7M1 4H7" stroke="currentColor" strokeWidth="1"/>
          </svg>} onAction={()=>hit(theme,"insert")}/></span>
        <span data-control="save"><Button label="Save draft" variant="solid" pendingLabel="Saving draft" onAction={()=>save(theme)}/></span>
        <span data-control="refresh"><Button label="Refresh" busy={busy} pendingLabel="Refreshing" onAction={()=>hit(theme,"refresh")}/></span>
        <span data-control="unavailable"><Button label="Unavailable" disabled descriptionId={theme+"-disabled-description"}
          onAction={()=>hit(theme,"unavailable")}/></span>
        <span data-control="disabled-busy"><Button label="Unavailable save" busy disabled onAction={()=>hit(theme,"disabled-busy")}/></span>
        <span data-control="trash"><Button label="Move draft to Trash" variant="destructive" onAction={()=>hit(theme,"trash")}/></span>
        <button type="button" data-control="after">After</button>
      </form>
      <p id={theme+"-disabled-description"}>Unavailable in this fixture</p>
    </section>
  </ThemeProvider>;
}
declare global {
  interface Window {
    buttonFixture: {
      read:()=> typeof ledger;
      pending:(theme:Theme)=>boolean;
      resolve:(theme:Theme)=>void;
      setBusy:(theme:Theme,value:boolean)=>void;
      ready:()=>boolean;
      events:()=>typeof nativeEvents;
    };
  }
}
window.buttonFixture={
  read:()=>structuredClone(ledger),
  pending:(theme)=>gates.has(theme),
  resolve:(theme)=>{const resolve=gates.get(theme);if(!resolve)throw Error("fixture has no pending gate");gates.delete(theme);resolve();},
  setBusy:(theme,value)=>{const setter=setters.get(theme);if(!setter)throw Error("fixture not ready");setter(value);},
  ready:()=>setters.size===2,
  events:()=>structuredClone(nativeEvents),
};
for(const type of ["keydown","keyup","click"])document.addEventListener(type,event=>{
  const target=event.target;
  if(!(target instanceof Element))return;
  const row=target.closest("[data-control]"),scope=target.closest("[data-fixture-theme]");
  if(row&&scope)nativeEvents.push({theme:scope.getAttribute("data-fixture-theme")!,control:row.getAttribute("data-control")!,
    type,key:event instanceof KeyboardEvent?event.key:null,trusted:event.isTrusted});
},true);
const app=document.getElementById("app");
if(!app)throw Error("fixture root missing");
createRoot(app).render(<><Fixture theme="light"/><Fixture theme="dark"/></>);
