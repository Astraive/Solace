import { useState, useEffect, useRef } from "react";
import { createRoot } from "react-dom/client";
import { createAgent, type AgentAction } from "@ui-sdk/react/agent";
import { ThemeProvider, type ResolvedTheme } from "../../src/ThemeProvider";
import { Dialog, type DialogRequest } from "../../src/Dialog";

type Key = "outer" | "nested" | "remove";
const requests: { id: Key; request: DialogRequest }[] = [];
const decisions: AgentAction[] = [];
let backgroundActivations = 0;
// Test-only negative: no SDK agent request has confirmation authority.
const agent = createAgent({ allow(step) { decisions.push(step); return false; } });

function Fixture() {
  const [theme,setTheme] = useState<ResolvedTheme>("light");
  const [outer,setOuter] = useState(false);
  const [nested,setNested] = useState(false);
  const [remove,setRemove] = useState(false);
  const [visible,setVisible] = useState(true);
  const fallback = useRef<HTMLButtonElement>(null);
  const nestedFallback = useRef<HTMLButtonElement>(null);
  const setters = { outer:setOuter, nested:setNested, remove:setRemove };
  const handle = (id: Key, request: DialogRequest) => {
    requests.push({id,request});
    setters[id](request.kind === "open");
  };
  useEffect(() => {
    window.dialogFixture = {
      setTheme,
      removeInvoker: () => setVisible(false),
      restoreInvoker: () => setVisible(true),
      closeOuterFromHost: () => setOuter(false),
      ledger: () => ({requests:[...requests],backgroundActivations,denied:[...decisions]}),
      async agentRefusal() {
        const prior=agent.snapshot();
        const matches=prior.filter(row=>row.label==="Discard local draft" && !row.offPage);
        if(matches.length!==1 || !matches[0]) throw new Error("fixture:agent-dialog");
        const ref=matches[0].ref;
        const result=await agent.act({steps:[{ref,action:"setOpen",args:[true]}]});
        return {prior,result,after:agent.snapshot(),request:{ref,action:"setOpen",args:[true]}};
      },
    };
  }, []);
  return <ThemeProvider preference={theme}>
    <main className="dialog-fixture">
      <button id="before" type="button" onClick={()=>backgroundActivations++}>Before dialogs</button>
      <button id="fallback" type="button" ref={fallback} onClick={()=>backgroundActivations++}>Return to outline</button>
      <section id="outer">
        <Dialog open={outer} intent="neutral" triggerLabel="Review local draft" title="Review this draft?"
          description="Review the local synthetic draft before accepting." cancelLabel="Cancel review"
          confirmLabel="Accept review" cancellable fallbackFocus={()=>fallback.current} onRequest={request=>handle("outer",request)}>
          <div id="nested">
            <button ref={nestedFallback} id="nested-fallback" type="button">Return to review</button>
            <Dialog open={nested} intent="destructive" triggerLabel="Discard nested preview"
              title="Discard this preview?" description="Only the synthetic nested preview is affected."
              cancelLabel="Keep preview" confirmLabel="Discard preview" cancellable
              fallbackFocus={()=>nestedFallback.current} onRequest={request=>handle("nested",request)}/>
          </div>
        </Dialog>
      </section>
      <section id="remove">
        <Dialog open={remove} intent="destructive" triggerLabel={visible?"Discard local draft":null}
          title="Discard this local draft?" description="Only the synthetic draft is affected."
          cancelLabel="Keep draft" confirmLabel="Discard draft" cancellable={false}
          fallbackFocus={()=>fallback.current} onRequest={request=>handle("remove",request)}/>
      </section>
      <button id="after" type="button" onClick={()=>backgroundActivations++}>After dialogs</button>
      <p id="authored" style={{color:"#c04521",backgroundColor:"#2546ac"}}>Original authored colors</p>
    </main>
  </ThemeProvider>;
}

declare global {
  interface Window {
    dialogFixture: {
      setTheme: (theme: ResolvedTheme) => void;
      removeInvoker: () => void;
      restoreInvoker: () => void;
      closeOuterFromHost: () => void;
      ledger: () => {requests: typeof requests; backgroundActivations: number; denied: typeof decisions};
      agentRefusal: () => Promise<unknown>;
    };
  }
}
const mount=document.getElementById("app");
if(!mount) throw new Error("fixture:root");
createRoot(mount,{identifierPrefix:"ui011-"}).render(<Fixture/>);
