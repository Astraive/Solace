import { StrictMode, useLayoutEffect, useRef } from "react";
import { createRoot, type Root } from "react-dom/client";
import { flushSync } from "react-dom";
import { SDK_SESSION_CONTRACT, openSession, type BindingContext, type BindingFactory,
  type BindingOperation, type BindingCommandReply, type CommandBatch, type CompactDeliveryV1,
  type ProjectionSnapshot, type ScopedSessionBinding, type BindingDelivery } from "../../sdk/src/index.js";
import { mountDom } from "../../dom/src/mount.js";
import { EditorSurface, type SurfaceErrorCode } from "../src/editor-surface.js";

type Literal = {revision:string;text:string};
type LiteralEdit = {base:string;next:string;byte:number;unit:number;insert:string;mappedByte:number;mappedUnit:number;mappedGrapheme:number};
type Case = {lineage:string;states:Literal[];edits:LiteralEdit[]};
type Fixture = {documentId:string;blockId:string;cases:Record<string,Case>};
type Bank={sourceFixture:{documentId:string;blockId:string};ports:Record<string,{lineageId:string;states:Literal[];edits:LiteralEdit[]}>};
type Delivery=BindingDelivery<CompactDeliveryV1>;
type Session=Awaited<ReturnType<typeof openSession<string,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>>>;
const same=(a:unknown,b:unknown)=>{if(JSON.stringify(a)!==JSON.stringify(b))throw Error("literal command mismatch");};
function deferred(){let release!:()=>void;const promise=new Promise<void>(r=>{release=r});return {promise,release};}
const nativeTypes=new Set(["beforeinput","input","paste","drop","compositionstart"]);
type NativeRow={id:number;node:HTMLElement;listeners:Map<string,Set<EventListenerOrEventListenerObject>>;adds:number;removes:number};
const nativeRows:NativeRow[]=[];
let peakConnectedNative=0;
function tracked(target:EventTarget,type:string):NativeRow|undefined {
  if(!(target instanceof HTMLElement)||!target.hasAttribute("data-solace-dom-root")||!nativeTypes.has(type))return;
  let row=nativeRows.find(r=>r.node===target);
  if(!row){row={id:nativeRows.length+1,node:target,listeners:new Map(),adds:0,removes:0};nativeRows.push(row);}
  peakConnectedNative=Math.max(peakConnectedNative,nativeRows.filter(x=>x.node.isConnected).length);
  return row;
}
// Test-only recording wrapper around actual platform event registration. No
// callback is replaced, no event is synthesized through the authority.
const nativeAdd=EventTarget.prototype.addEventListener,nativeRemove=EventTarget.prototype.removeEventListener;
EventTarget.prototype.addEventListener=function(type:string,listener:EventListenerOrEventListenerObject|null,options?:boolean|AddEventListenerOptions){
  nativeAdd.call(this,type,listener,options);
  if(!listener)return;
  const row=tracked(this,type);if(!row)return;
  let set=row.listeners.get(type);if(!set){set=new Set();row.listeners.set(type,set);}
  set.add(listener);row.adds++;
};
EventTarget.prototype.removeEventListener=function(type:string,listener:EventListenerOrEventListenerObject|null,options?:boolean|EventListenerOptions){
  nativeRemove.call(this,type,listener,options);
  if(!listener)return;
  const row=tracked(this,type);if(!row)return;
  row.listeners.get(type)?.delete(listener);row.removes++;
};
class LiteralPort implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>{
  readonly identity:BindingContext;
  revision:string;captures=0;calls=0;subscribes=0;detaches=0;releases=0;
  listener?: (event:Delivery)=>void;
  gate:ReturnType<typeof deferred>|null=null;
  readonly actualCommands:BindingOperation<CommandBatch>[]=[];
  constructor(readonly fixture:Fixture,readonly row:Case,held:boolean){
    this.revision=row.states[0]!.revision;this.identity=this.context(this.revision);
    if(held)this.gate=deferred();
  }
  context(revision:string):BindingContext{return {documentId:this.fixture.documentId,lineageId:this.row.lineage,revision};}
  model(revision:string):ProjectionSnapshot {
    const original=this.row.states.find(x=>x.revision===revision);
    if(!original)throw Error("unknown literal state");
    return {rootChildIds:[this.fixture.blockId],blocks:[{id:this.fixture.blockId,type:"paragraph",headingLevel:0,
      text:original.text,markRuns:[],properties:[],childIds:[]}]};
  }
  async capture(){this.captures++;if(this.gate)await this.gate.promise;return {context:this.context(this.revision),value:this.model(this.revision)};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply {
    this.calls++;this.actualCommands.push(request);
    const base=this.revision,e=this.row.edits.find(x=>x.base===base);
    if(!e)throw Error("unknown literal command");
    same(request.context,this.context(base));same(request.command.context,this.context(base));
    same(request.command.operations,[{kind:"replace-text",id:this.fixture.blockId,startByte:e.byte,endByte:e.byte,text:e.insert}]);
    same(request.command.selection,{kind:"caret",endpoint:{blockId:this.fixture.blockId,offset:{unit:"utf16-code-unit",position:e.unit},affinity:"after"}});
    same(request.command.history,{kind:"command"});this.revision=e.next;
    return {kind:"changed",context:this.context(e.next),baseRevision:base,changes:{rootListChanged:false,affectedIds:[this.fixture.blockId],
      records:[{kind:"TextSplice",id:this.fixture.blockId,startByte:e.byte,endByte:e.byte,insertedText:e.insert,markAdjustments:[]}],
      selection:{kind:"mapped-caret",endpoint:{blockId:this.fixture.blockId,utf8Byte:e.mappedByte,utf16CodeUnit:e.mappedUnit,
        graphemeOrdinal:e.mappedGrapheme,affinity:"after",adjusted:false,lastMechanicalByte:e.mappedByte}}}};
  }
  subscribe(listener:(event:Delivery)=>void){this.subscribes++;if(this.listener)throw Error("duplicate binding listener");
    this.listener=listener;return()=>{this.detaches++;this.listener=undefined;};}
  release(){this.releases++;}
}
type Slot="main"|"replacement"|"duplicate";
type Entry={root:Root;key:string;editable:boolean;label:string;strict:boolean};
const hosts=Object.fromEntries(["main","replacement","duplicate"].map(id=>[id,document.getElementById(id)!])) as Record<Slot,HTMLElement>;
let sessions:Record<string,Session>={},ports:Record<string,LiteralPort>={};
const entries:Partial<Record<Slot,Entry>>={};
const probe:Array<{slot:Slot;event:"setup"|"cleanup"}>=[];
const errors:Array<{slot:Slot;code:SurfaceErrorCode}>=[];
const readiness:Array<{slot:Slot;key:string;label:string}>=[];
const naiveFailures:string[]=[];
const events:Array<{slot:Slot;trusted:boolean;data:string|null;inputType:string;prevented:boolean;ranges:number}>=[];
for(const slot of Object.keys(hosts) as Slot[]){
  hosts[slot].addEventListener("beforeinput",event=>{
    const e=event as InputEvent;
    events.push({slot, trusted:e.isTrusted,data:e.data,inputType:e.inputType,prevented:e.defaultPrevented,ranges:e.getTargetRanges().length});
  });
}
function Probe({slot}:{slot:Slot}){
  useLayoutEffect(()=>{probe.push({slot,event:"setup"});return()=>{probe.push({slot,event:"cleanup"});}},[slot]);
  return null;
}
function paint(slot:Slot,entry:Entry){
  const session=sessions[entry.key];if(!session)throw Error("missing fixture session");
  const {key,label}=entry;
  const children=<><EditorSurface session={session} editable={entry.editable} label={label}
    onReady={()=>{readiness.push({slot,key,label});}}
    onMountError={code=>{errors.push({slot,code});}}/><Probe slot={slot}/></>;
  const tree=entry.strict?<StrictMode>{children}</StrictMode>:children;
  flushSync(()=>entry.root.render(tree));
}
function mount(slot:Slot,key:string,label:string,editable=true,strict=true){
  if(entries[slot])throw Error("slot already mounted");
  const root=createRoot(hosts[slot]);const entry={root,key,label,editable,strict};
  entries[slot]=entry;paint(slot,entry);
}
function change(slot:Slot,key:string,label:string,editable:boolean){
  const entry=entries[slot];if(!entry)throw Error("missing slot");
  entry.key=key;entry.label=label;entry.editable=editable;paint(slot,entry);
}
function unmount(slot:Slot){
  const entry=entries[slot];if(!entry)throw Error("missing slot");
  flushSync(()=>entry.root.unmount());delete entries[slot];
}
function native(slot:Slot):HTMLElement|null{return hosts[slot].querySelector("[data-solace-dom-root]");}
function snapshot(){
  const bindings=Object.fromEntries(Object.entries(ports).map(([key,p])=>[key,{
    revision:p.revision,text:p.model(p.revision).blocks[0]!.text,captures:p.captures,calls:p.calls,
    subscribes:p.subscribes,detaches:p.detaches,releases:p.releases,listenerActive:p.listener!==undefined,
    sessionState:sessions[key]!.state,lastAdmittedContext:sessions[key]!.lastAdmittedContext,
    commands:structuredClone(p.actualCommands)}]));
  const roots=Object.fromEntries((Object.keys(hosts) as Slot[]).map(slot=>{
    const node=native(slot),container=hosts[slot].querySelector<HTMLElement>("[data-solace-react-surface]");
    const selection=hosts[slot].ownerDocument.getSelection();
    return [slot,{reactContainerCount:hosts[slot].querySelectorAll("[data-solace-react-surface]").length,
      ownedCount:hosts[slot].querySelectorAll("[data-solace-dom-root]").length,
      surface:node?{id:nativeRows.find(x=>x.node===node)?.id??null,text:node.textContent,editable:node.isContentEditable,
        label:node.getAttribute("aria-label"),role:node.getAttribute("role"),connected:node.isConnected,
        focused:node.ownerDocument.activeElement===node,
        selectedUnit:selection?.anchorNode===node.firstChild?selection.anchorOffset:null}:null,
      containerConnected:container?.isConnected??false}];
  }));
  return {bindings,roots,nativeRows:nativeRows.map(r=>({id:r.id,connected:r.node.isConnected,text:r.node.textContent,
    label:r.node.getAttribute("aria-label"),adds:r.adds,removes:r.removes,
    listenerCounts:Object.fromEntries([...nativeTypes].map(t=>[t,r.listeners.get(t)?.size??0]))})),
    probe:[...probe],errors:[...errors],readiness:[...readiness],events:[...events],peakConnectedNative,naiveFailures:[...naiveFailures]};
}
// Separate test-only contrast: deliberately lacks any retired-own pending
// settlement handoff. The accepted guarded DOM/SDK must refuse the overlap;
// this component never enters the formal positive path or a production export.
function NaiveContrast({session}:{session:Session}){
  const ref=useRef<HTMLDivElement>(null);
  useLayoutEffect(()=>{
    const attachment=mountDom(ref.current!,session,{editable:true,label:"Naive contrast"});
    void attachment.ready.catch(error=>{naiveFailures.push((error as {code?:string}).code??"unknown");});
    return()=>attachment.dispose();
  },[session]);
  return <div ref={ref} data-solace-react-surface=""/>;
}
const fixtureApi={
  async initialize(bank:Bank){
    const fixture:Fixture={...bank.sourceFixture,cases:Object.fromEntries(Object.entries(bank.ports).map(([key,p])=>[key,
      {lineage:p.lineageId,states:p.states,edits:p.edits}]))};
    ports=Object.fromEntries(Object.entries(fixture.cases).map(([key,c])=>[key,new LiteralPort(fixture,c,key!=="B")]));
    const factory:BindingFactory<string,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
      contract:SDK_SESSION_CONTRACT,profile:"react001-original-recording-v1",open:request=>{
        const port=ports[request.input];if(!port)throw Error("wrong recording input");return port;
      }};
    for(const key of Object.keys(ports))sessions[key]=await openSession(factory,{kind:"open",documentId:bank.sourceFixture.documentId,input:key});
    return snapshot();
  },
  mount,change,unmount,snapshot,
  naiveMount(){
    const root=createRoot(hosts.main);
    entries.main={root,key:"A",editable:true,label:"Naive contrast",strict:true};
    flushSync(()=>root.render(<StrictMode><NaiveContrast session={sessions.A!}/><Probe slot="main"/></StrictMode>));
  },
  release(key:string){const p=ports[key];if(!p?.gate)throw Error("missing capture release");p.gate.release();p.gate=null;},
  caret(slot:Slot){
    const surface=native(slot),text=surface?.firstChild;
    if(!surface||text?.nodeType!==Node.TEXT_NODE)throw Error("missing current text");
    surface.focus();surface.ownerDocument.getSelection()!.collapse(text!,text!.textContent!.length);
  },
  oldInput(id:number){
    const row=nativeRows.find(x=>x.id===id);if(!row)throw Error("missing old native surface");
    const e=new InputEvent("beforeinput",{bubbles:true,cancelable:true,inputType:"insertText",data:"forged"});
    return {connected:row.node.isConnected,dispatch:row.node.dispatchEvent(e),prevented:e.defaultPrevented,trusted:e.isTrusted};
  },
  duplicateRoot(slot:Slot,key:string){
    const root=hosts[slot].querySelector<HTMLElement>("[data-solace-react-surface]")!;
    try{const unexpected=mountDom(root,sessions[key]!,{editable:true});unexpected.dispose();void unexpected.ready.catch(()=>{});return "unexpected";}
    catch(error){return (error as {code?:string}).code??"unknown";}
  },
  async finish(){
    for(const slot of Object.keys(entries) as Slot[])unmount(slot);
    for(const session of Object.values(sessions))await session.dispose();
    const final=snapshot();
    EventTarget.prototype.addEventListener=nativeAdd;
    EventTarget.prototype.removeEventListener=nativeRemove;
    return final;
  },
};
declare global {interface Window {reactFixture:typeof fixtureApi}}
window.reactFixture=fixtureApi;
