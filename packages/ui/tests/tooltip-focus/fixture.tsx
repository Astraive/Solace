import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { createAgent, type AgentAction } from "@ui-sdk/react/agent";
import { ThemeProvider, type ResolvedTheme } from "../../src/ThemeProvider";
import { Tooltip, type TooltipSide } from "../../src/Tooltip";

const entries = [
  ["review","Review draft","Open a local review summary","top"],
  ["save","Save note","Keep this note in the draft","bottom"],
  ["top","Top hint","Read the supplemental edge hint","top"],
  ["right","Right hint","Read the supplemental edge hint","right"],
  ["bottom","Bottom hint","Read the supplemental edge hint","bottom"],
  ["left","Left hint","Read the supplemental edge hint","left"],
] as const;
type Id=typeof entries[number][0];
const actions:Id[]=[];
const actorEvents:{id:string;type:string;trusted:boolean;key?:string;pointerType?:string;detail?:number}[]=[];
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
  const [hintChanged,setHintChanged]=useState(false);
  useEffect(()=>{
    window.tooltipFixture={
      setTheme,
      changeHint:()=>setHintChanged(true),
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
      <button id="before" type="button">Before controls</button>
      {pick.map(([id,label,hint,side])=><div id={id} className={"fixture-anchor "+(mode==="edges"?id:"row")} key={id}>
        <Tooltip label={label} hint={hintChanged && id==="review"?"Review the current local summary":hint}
          side={side satisfies TooltipSide} onAction={()=>actions.push(id)} />
      </div>)}
      <button id="after" type="button">After controls</button>
      <p id="authored" style={{color:"#c04521",backgroundColor:"#2546ac"}}>Original authored colors</p>
      <span id="system-probe" style={{color:"CanvasText",backgroundColor:"Canvas"}} aria-hidden="true">System probe</span>
    </main>
  </ThemeProvider>;
}
for(const type of ["focusin","keydown","pointerdown","click"] as const){
  document.addEventListener(type,e=>{
    const target=e.target;
    if(!(target instanceof Element))return;
    const host=target.closest(".fixture-anchor");
    if(!host)return;
    const row:{id:string;type:string;trusted:boolean;key?:string;pointerType?:string;detail?:number}={id:host.id,type:e.type,trusted:e.isTrusted};
    if(e instanceof KeyboardEvent)row.key=e.key;
    if(e instanceof PointerEvent)row.pointerType=e.pointerType;
    if(e instanceof MouseEvent)row.detail=e.detail;
    actorEvents.push(row);
  },true);
}
declare global {
  interface Window{
    tooltipFixture:{
      setTheme:(v:ResolvedTheme)=>void;
      changeHint:()=>void;
      ledger:()=>unknown;
      agentOpen:()=>Promise<unknown>;
    };
  }
}
createRoot(document.getElementById("app")!).render(<Fixture/>);
