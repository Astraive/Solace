import { createRoot } from "react-dom/client";
import { useState } from "react";
import { ThemeProvider, type ResolvedTheme } from "solace-ui/theme";
import { Button } from "solace-ui/buttons";
import { Tooltip } from "solace-ui/tooltip";
import "solace-ui/theme.css";
import "solace-ui/buttons.css";
import "solace-ui/tooltip.css";

type Actor = Readonly<{target:string;type:string;trusted:boolean;key?:string;detail?:number}>;
const ledger:string[]=[];
const actorEvents:Actor[]=[];
declare global {
  interface Window {
    agent001:Readonly<{ledger:()=>string[];actors:()=>Actor[];setTheme:(mode:ResolvedTheme)=>void}>;
  }
}
for(const type of ["focusin","keydown","keyup","pointermove","pointerdown","pointerup","click"] as const){
  document.addEventListener(type,event=>{
    if(!(event.target instanceof Element))return;
    if(actorEvents.length>=500)throw Error("fixture actor extent");
    const owner=event.target.closest("[data-local-action]");
    const row:Actor={target:owner?.id??event.target.id??"",type:event.type,trusted:event.isTrusted,
      ...(event instanceof KeyboardEvent?{key:event.key}:{}),
      ...(event instanceof MouseEvent?{detail:event.detail}:{})};
    actorEvents.push(row);
  },true);
}
function LocalHost(){
  const [theme,setTheme]=useState<ResolvedTheme>("light");
  window.agent001=Object.freeze({ledger:()=>[...ledger],actors:()=>[...actorEvents],setTheme});
  const surface={backgroundColor:"var(--solace-canvas)",color:"var(--solace-text)",padding:"20px",minHeight:"136px",border:"1px solid var(--solace-border)"};
  return <>
    <div id="local-light"><ThemeProvider preference={theme}><section style={surface}>
      <h1>Local notes</h1>
      <div id="local-draft" data-local-action><Button label="Local draft" onAction={()=>{ledger.push("draft");}} /></div>
      <div id="disabled-draft" data-local-action><Button label="Disabled draft" disabled onAction={()=>{ledger.push("disabled");}} /></div>
    </section></ThemeProvider></div>
    <div id="local-dark"><ThemeProvider preference="dark"><section style={surface}>
      <h2>Local review</h2>
      <div id="review-note" data-local-action><Tooltip label="Review note" hint="Read local note" side="top" onAction={()=>{ledger.push("review");}} /></div>
      <p id="authored" style={{color:"#2B6E91"}}>Original authored sample</p>
    </section></ThemeProvider></div>
    <div id="outside">Outside the local UI</div>
  </>;
}
createRoot(document.getElementById("app")!).render(<LocalHost/>);
