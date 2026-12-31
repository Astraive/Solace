import { useLayoutEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { ThemeProvider } from "../../src/ThemeProvider.tsx";
import { Toolbar, type ToolbarProps, type ToolbarGroupDescriptor } from "../../src/Toolbar.tsx";
import type { SelectionState } from "../../src/selection-control";

// Exact original synthetic QA bank labels/IDs and controlled values. No
// editor, engine, command routing or document selection authority here.
type Row = { id:string; label:string; group:"inspect"|"display"; kind:"action"|"selection"; disabled:boolean; state?:SelectionState };
const initial: readonly Row[] = [
  {id:"read-note",label:"Read note",group:"inspect",kind:"action",disabled:false},
  {id:"pin-note",label:"Pin note",group:"inspect",kind:"action",disabled:true},
  {id:"show-grid",label:"Show grid",group:"inspect",kind:"selection",disabled:false,state:false},
  {id:"open-details",label:"Open details",group:"display",kind:"action",disabled:false},
  {id:"show-guide",label:"Show guide",group:"display",kind:"selection",disabled:false,state:"mixed"},
];
type Config = Pick<ToolbarProps,"mode"|"orientation"|"direction"|"loop">;
type Ledger = Readonly<{id:string;kind:"action"|"selection";proposed?:boolean}>;
type Change = "adopt-grid"|"remove-pin"|"reorder-inspect"|"remove-details"|"disable-guide"|"remove-read"|"disable-grid"|"enable-grid";
declare global { interface Window { toolbarFixture?: {
  reset: (config:Config)=>void; apply: (change:Change)=>void; ledger:()=>readonly Ledger[];
  focusEvents:()=>readonly {id:string|null;trusted:boolean}[]; clearFocus:()=>void;
  capture: (id:string)=>void; captured:()=>{connected:boolean;sameActive:boolean};
}; } }
function focusedId(el: Element|null): string|null {
  return el instanceof HTMLElement ? el.dataset.solaceToolbarTool ?? (el.id || null) : null;
}
function Fixture() {
  const [rows,setRows]=useState<Row[]>(()=>initial.map(x=>({...x}))), [config,setConfig]=useState<Config>({mode:"roving",orientation:"horizontal",direction:"ltr",loop:true});
  const [generation,setGeneration]=useState(0);
  const fallback=useRef<HTMLButtonElement>(null), logs=useRef<Ledger[]>([]), focuses=useRef<{id:string|null;trusted:boolean}[]>([]), captured=useRef<Element|null>(null);
  useLayoutEffect(()=>{
    const focus=(event:FocusEvent)=>{if(focuses.current.length<256)focuses.current.push({id:focusedId(event.target instanceof Element?event.target:null),trusted:event.isTrusted});};
    document.addEventListener("focusin",focus);
    window.toolbarFixture={
      reset(next){flushSync(()=>{setRows(initial.map(x=>({...x})));setConfig(next);setGeneration(x=>x+1);logs.current=[];focuses.current=[];captured.current=null;});},
      apply(change){flushSync(()=>setRows(previous=>{
        if(change==="adopt-grid")return previous.map(x=>x.id==="show-grid"?{...x,state:true}:x);
        if(change==="remove-pin")return previous.filter(x=>x.id!=="pin-note");
        if(change==="reorder-inspect")return [...previous.filter(x=>x.id==="show-grid"),...previous.filter(x=>x.id!=="show-grid")];
        if(change==="remove-details")return previous.filter(x=>x.id!=="open-details");
        if(change==="disable-guide")return previous.map(x=>x.id==="show-guide"?{...x,disabled:true}:x);
        if(change==="remove-read")return previous.filter(x=>x.id!=="read-note");
        if(change==="disable-grid")return previous.map(x=>x.id==="show-grid"?{...x,disabled:true}:x);
        if(change==="enable-grid")return previous.map(x=>x.id==="show-grid"?{...x,disabled:false}:x);
        return previous;
      }));},
      ledger:()=>[...logs.current],focusEvents:()=>[...focuses.current],clearFocus:()=>{focuses.current=[];},
      capture(id){captured.current=[...document.querySelectorAll<HTMLElement>("[data-solace-toolbar-tool]")].find(x=>x.dataset.solaceToolbarTool===id)??null;},
      captured:()=>({connected:captured.current?.isConnected===true,sameActive:captured.current!==null&&captured.current===document.activeElement}),
    };
    return()=>{document.removeEventListener("focusin",focus);delete window.toolbarFixture;};
  },[]);
  const groups:ToolbarGroupDescriptor[]=[{id:"inspect",label:"Inspect"},{id:"display",label:"Display"}].map(g=>({...g,
    tools:rows.filter(row=>row.group===g.id).map(row=>row.kind==="action"
      ?{id:row.id,label:row.label,disabled:row.disabled,kind:"action" as const,onAction:()=>{logs.current.push({id:row.id,kind:"action"});}}
      :{id:row.id,label:row.label,disabled:row.disabled,kind:"selection" as const,state:row.state!,onChange:(proposed:boolean)=>{logs.current.push({id:row.id,kind:"selection",proposed});}}),
  }));
  return <ThemeProvider preference="light"><main className="fixture-scope">
    <h1>Original toolbar fixture</h1>
    <button id="before-tools" type="button">Before tools</button>
    <Toolbar key={generation} label="Review tools" groups={groups} {...config} fallbackFocus={()=>fallback.current} />
    <button id="after-tools" type="button">After tools</button>
    <button id="return-to-review" ref={fallback} type="button">Return to review</button>
    <p id="original-note" style={{color:"#2B6E91"}}>Original sample note</p>
  </main></ThemeProvider>;
}
const root=document.getElementById("app");if(!root)throw Error("missing original fixture root");createRoot(root).render(<Fixture />);
