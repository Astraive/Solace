import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { createAgent, type AgentAction } from "@ui-sdk/react/agent";
import { ThemeProvider, type ResolvedTheme } from "solace-ui/theme";
import { Menu, type MenuGroupDescriptor } from "solace-ui/menu";

// Explicit packed named CSS roles; no source fallback.
import "solace-ui/theme.css";
import "solace-ui/menu.css";

const mixed=[
  {id:"review",label:"Review",items:[{id:"read-note",label:"Read note"},{id:"pin-note",label:"Pin note",disabled:true}]},
  {id:"edit",label:"Edit",items:[{id:"rename-note",label:"Rename note"},{id:"archive-note",label:"Archive note"}]},
] as const satisfies readonly MenuGroupDescriptor[];
const allDisabled=[{id:"unavailable",label:"Unavailable",items:[
  {id:"read-draft",label:"Read draft",disabled:true},{id:"archive-draft",label:"Archive draft",disabled:true}
]}] as const satisfies readonly MenuGroupDescriptor[];
const actions:string[]=[];
let outsideActions=0;
let preventNextRenameEnter=false;
let lastNestedKey:KeyboardEvent|null=null;
const staleAttempts:{priorPhase:number;priorCurrentTargetNull:boolean;before:number;after:number}[]=[];
const nestedAttempts:{nativeTrusted:boolean;nativePhase:number;samePanel:boolean;before:number;after:number;prevented:boolean}[]=[];
const actorEvents:{owner:string;target:string;type:string;trusted:boolean;defaultPrevented:boolean;key?:string;pointerType?:string;button?:number;detail?:number}[]=[];
const decisions:{step:AgentAction;allowed:boolean}[]=[];
let allowed:{ref:string;component:string;label:string;action:string}|null=null;
const agent=createAgent({allow(step){
  const ok=allowed!==null&&step.ref===allowed.ref&&step.component===allowed.component&&step.label===allowed.label&&
    step.action===allowed.action&&!step.confirm&&
    (step.action==="setOpen"?step.args.length===1&&step.args[0]===true:step.action==="press"&&step.args.length===1&&step.args[0]==="Read note");
  decisions.push({step,allowed:ok});return ok;
}});
function Fixture(){
  const [theme,setTheme]=useState<ResolvedTheme>("light");
  const [anchor,setAnchor]=useState(true);
  useEffect(()=>{
    window.menuFixture={
      setTheme,hideInvoker:()=>setAnchor(false),restoreInvoker:()=>setAnchor(true),
      preventNextEnter:()=>{preventNextRenameEnter=true;},
      armNestedEnter:()=>{
        const panel=document.querySelector<HTMLElement>("#document-actions .solace-menu-content");
        const row=panel?.querySelector<HTMLElement>('[data-solace-menu-id="rename-note"][data-highlighted]');
        if(!panel||!row||document.activeElement!==row)throw Error("fixture:nested-owner");
        panel.addEventListener("keydown",e=>{
          if(!e.isTrusted||e.key!=="Enter"||e.target!==row||e.defaultPrevented)throw Error("fixture:nested-key");
          lastNestedKey=e;
          const before=actions.length,phase=e.eventPhase,samePanel=e.currentTarget===panel;
          row.click();e.preventDefault();
          nestedAttempts.push({nativeTrusted:e.isTrusted,nativePhase:phase,samePanel,before,after:actions.length,prevented:e.defaultPrevented});
        },{capture:true,once:true});
      },
      staleScript:()=>{
        const row=document.querySelector<HTMLElement>('#document-actions [data-solace-menu-id="rename-note"][data-highlighted]');
        const old=lastNestedKey;
        if(!row||document.activeElement!==row||!old)throw Error("fixture:stale-owner");
        const priorPhase=old.eventPhase,priorCurrentTargetNull=old.currentTarget===null,before=actions.length;
        row.click();staleAttempts.push({priorPhase,priorCurrentTargetNull,before,after:actions.length});
        lastNestedKey=null;
      },
      ledger:()=>({actions:[...actions],outsideActions,actorEvents:[...actorEvents],decisions:[...decisions],nestedAttempts:[...nestedAttempts],staleAttempts:[...staleAttempts]}),
      async agentAttempt(action){
        // Exact installed beta.26 agent exposes the owning menu component,
        // with a press argument for its item label, not a standalone item ref.
        const name="Document actions";
        const prior=agent.snapshot();
        const rows=prior.filter(r=>r.component==="menu"&&r.label===name&&!r.offPage&&r.actions.includes(action)
          &&r.open===(action==="press"));
        if(rows.length!==1||!rows[0])throw Error("fixture:agent-menu-identity:"+action);
        const row=rows[0];allowed={ref:row.ref,component:row.component,label:name,action};
        try{const request={ref:row.ref,action,args:action==="setOpen"?[true]:["Read note"]};
          const result=await agent.act({steps:[request]});
          return {prior,request,result,after:agent.snapshot()};}finally{allowed=null;}
      }
    };
  },[]);
  return <ThemeProvider preference={theme}>
    <main className="fixture-scope">
      <h1>Original command menu fixture</h1>
      <button id="before-menu" type="button" onClick={()=>outsideActions++}>Before menu</button>
      <section id="document-actions">
        <Menu label="Document actions" groups={mixed} anchorAvailable={anchor} onAction={id=>actions.push(id)}/>
      </section>
      <section id="unavailable-actions">
        <ThemeProvider preference="dark"><Menu label="Unavailable actions" groups={allDisabled} onAction={id=>actions.push(id)}/></ThemeProvider>
      </section>
      <button id="outside-focus" type="button" onClick={()=>outsideActions++}>Outside focus</button>
      <button id="after-menu" type="button" onClick={()=>outsideActions++}>After menu</button>
      <p id="authored" style={{color:"#2B6E91"}}>Original sample note</p>
      <span id="system" style={{color:"HighlightText",backgroundColor:"Highlight",outline:"2px solid Highlight"}} aria-hidden="true">System selected</span>
    </main>
  </ThemeProvider>;
}
for(const type of ["focusin","keydown","pointermove","pointerdown","pointerup","click"] as const){
  document.addEventListener(type,e=>{
    const target=e.target;if(!(target instanceof Element))return;
    const owner=target.closest("section");
    const targetId=target.closest("[data-solace-menu-id]")?.getAttribute("data-solace-menu-id")||
      (target.closest(".solace-menu-trigger")?"trigger": target.closest(".solace-menu-content")?"content":target.id);
    if(!owner&&!["before-menu","outside-focus","after-menu"].includes(target.id))return;
    if(actorEvents.length>=1000)throw Error("fixture:actor-overflow");
    if(preventNextRenameEnter&&owner?.id==="document-actions"&&targetId==="rename-note"&&
       e instanceof KeyboardEvent&&e.type==="keydown"&&e.key==="Enter"&&e.isTrusted){
      preventNextRenameEnter=false;e.preventDefault();
    }
    const row:{owner:string;target:string;type:string;trusted:boolean;defaultPrevented:boolean;key?:string;pointerType?:string;button?:number;detail?:number}={
      owner:owner?.id??"outside",target:targetId,type:e.type,trusted:e.isTrusted,defaultPrevented:e.defaultPrevented};
    if(e instanceof KeyboardEvent)row.key=e.key;
    if(e instanceof PointerEvent){row.pointerType=e.pointerType;row.button=e.button;}
    if(e instanceof MouseEvent)row.detail=e.detail;
    actorEvents.push(row);
  },true);
}
declare global {
  interface Window{
    menuFixture:{
      setTheme:(theme:ResolvedTheme)=>void;
      hideInvoker:()=>void;
      restoreInvoker:()=>void;
      preventNextEnter:()=>void;
      armNestedEnter:()=>void;
      staleScript:()=>void;
      ledger:()=>unknown;
      agentAttempt:(action:"setOpen"|"press")=>Promise<unknown>;
    };
  }
}
createRoot(document.getElementById("app")!).render(<Fixture/>);
