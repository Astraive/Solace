import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { createAgent, type AgentAction } from "@ui-sdk/react/agent";
import { ThemeProvider, type ResolvedTheme } from "solace-ui/theme";
import { Tooltip, type TooltipSide } from "solace-ui/tooltip";

// Exact packed named component and opt-in CSS graph.
import "solace-ui/theme.css";
import "solace-ui/tooltip.css";

const entries = [
  ["review-draft","Review draft","Open a local review summary","top"],
  ["save-note","Save note","Keep this note in the draft","top"],
  ["top-hint","Top hint","Read the supplemental edge hint","top"],
  ["right-hint","Right hint","Read the supplemental edge hint","right"],
  ["bottom-hint","Bottom hint","Read the supplemental edge hint","bottom"],
  ["left-hint","Left hint","Read the supplemental edge hint","left"],
] as const;
type Id=typeof entries[number][0];
const actions:Id[]=[];
type Actor={id:string;target:"anchor"|"hint"|"outside";type:string;trusted:boolean;key?:string;pointerType?:string;detail?:number;x?:number;y?:number};
const actorEvents:Actor[]=[];
const decisions:{step:AgentAction;allowed:boolean}[]=[];
let allowedRef:string|null=null;
const agent=createAgent({allow(step){
  const allowed=step.ref===allowedRef && step.component==="tooltip" && step.label==="Review draft"
    && step.action==="setOpen" && step.args.length===1 && step.args[0]===true && !step.confirm;
  decisions.push({step,allowed});return allowed;
}});
const mode=new URL(location.href).searchParams.get("mode")==="edges" ? "edges" : "normal";
function Fixture(){
  const [theme,setTheme]=useState<ResolvedTheme>("light");
  useEffect(()=>{
    window.tooltipFixture={
      setTheme,
      ledger:()=>({actions:[...actions],actorEvents:[...actorEvents],decisions:[...decisions]}),
      async agentOpen(){
        const prior=agent.snapshot();
        const candidates=prior.filter(x=>x.component==="tooltip"&&x.label==="Review draft"&&!x.offPage);
        if(candidates.length!==1||!candidates[0])throw Error("fixture:agent-tooltip-identity");
        const ref=candidates[0].ref;allowedRef=ref;
        try{
          const request={ref,action:"setOpen",args:[true]};
          const result=await agent.act({steps:[request]});
          return {prior,request,result,after:agent.snapshot()};
        }finally{allowedRef=null;}
      },
    };
  },[]);
  const pick=mode==="edges"?entries.slice(2):entries.slice(0,2);
  return <ThemeProvider preference={theme}>
    <main className={"fixture-scope "+mode}>
      <h1>Original tooltip fixture</h1>
      <button id="before-hints" type="button">Before hints</button>
      {pick.map(([id,label,hint,side])=><div id={id} className={"fixture-anchor "+(mode==="edges"?side:"row")} key={id}>
        <ThemeProvider preference={id==="save-note"?"dark":theme}><Tooltip label={label} hint={hint}
          side={side satisfies TooltipSide} onAction={()=>actions.push(id)} /></ThemeProvider>
      </div>)}
      <button id="after-hints" type="button">After hints</button>
      <p id="authored" style={{color:"#2B6E91"}}>Original sample note</p>
      <span id="system-probe" style={{color:"CanvasText",backgroundColor:"Canvas"}} aria-hidden="true">System probe</span>
      <span id="highlight-probe" style={{position:"absolute",visibility:"hidden",outline:"2px solid Highlight"}} aria-hidden="true">System focus probe</span>
    </main>
  </ThemeProvider>;
}
for(const type of ["focusin","keydown","pointermove","pointerdown","click"] as const){
  document.addEventListener(type,e=>{
    const target=e.target;
    if(!(target instanceof Element))return;
    const host=target.closest(".fixture-anchor");
    if(actorEvents.length>=500)throw Error("fixture:actor-extent");
    const kind=target.closest(".solace-tooltip-trigger")?"anchor":target.closest(".solace-tooltip-content")?"hint":"outside";
    const row:Actor={id:host?.id||target.id||"outside",target:kind,type:e.type,trusted:e.isTrusted};
    if(e instanceof KeyboardEvent)row.key=e.key;
    if(e instanceof PointerEvent){row.pointerType=e.pointerType;row.x=e.clientX;row.y=e.clientY;}
    if(e instanceof MouseEvent)row.detail=e.detail;
    actorEvents.push(row);
  },true);
}
declare global {
  interface Window{
    tooltipFixture:{
      setTheme:(v:ResolvedTheme)=>void;
      ledger:()=>unknown;
      agentOpen:()=>Promise<unknown>;
    };
  }
}
createRoot(document.getElementById("app")!).render(<Fixture/>);
