import { SDK_SESSION_CONTRACT, openSession, submitBatch, type BindingContext, type BindingDelivery,
  type BindingFactory, type BindingOperation, type BindingCommandReply, type CommandBatch,
  type CompactChangeSet, type CompactDeliveryV1, type ProjectionBlock, type ProjectionSnapshot,
  type ScopedSessionBinding } from "../../sdk/src/index.js";
import { mountDom, type DomAttachment } from "../src/mount.js";

type State = {revision:string;rootIds:string[];p0500:string;p0501InG0:boolean;nestedIds:string[];n1:string;rowCount:number;textCount:number};
type Action = {base:string;next:string;operations:CommandBatch["operations"];changes:CompactChangeSet};
type Bank = {documentId:string;lineageId:string;profile:string;flatCount:number;before:string;after:string;n0:string;q:string;z:string;
  focus:{id:string;offset:number};states:State[];actions:Action[];gap:{baseRevision:string;next:string;changes:CompactChangeSet}};
type Session = Awaited<ReturnType<typeof openSession<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>>>;
const same = (a:unknown,b:unknown) => { if(JSON.stringify(a)!==JSON.stringify(b))throw Error("literal keyed recording mismatch"); };
const required = <T>(x:T|undefined|null):T => {if(x==null)throw Error("missing original keyed fixture row");return x;};
function defer(){let resolve!:()=>void;const promise=new Promise<void>(r=>{resolve=r;});return {promise,resolve};}
const paragraph = (id:string,text:string):ProjectionBlock => ({id,type:"paragraph",headingLevel:0,text,markRuns:[],properties:[],childIds:[]});
const group = (id:string,childIds:readonly string[]):ProjectionBlock => ({id,type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds});

// Independent literal recording, not a general authority or keyed renderer.
// Each known revision's expected topology is named in the original fixture.
class Recording implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity:BindingContext;revision="r0";captures=0;calls=0;detaches=0;releases=0;
  readonly commands:BindingOperation<CommandBatch>[]=[];gate:Promise<void>|null=null;
  listener?: (event:BindingDelivery<CompactDeliveryV1>)=>void;
  constructor(readonly bank:Bank){this.identity=this.context("r0");}
  context(revision:string):BindingContext{return {documentId:this.bank.documentId,lineageId:this.bank.lineageId,revision};}
  model(revision:string):ProjectionSnapshot {
    const s=required(this.bank.states.find(x=>x.revision===revision));
    const flat=Array.from({length:this.bank.flatCount},(_,i)=>"P"+String(i).padStart(4,"0")).filter(id=>id!=="P0501"||s.p0501InG0);
    const blocks:ProjectionBlock[]=[];
    const text=(id:string)=>id==="P0500"?s.p0500:id==="N0"?this.bank.n0:id==="N1"?s.n1:id==="Q"?this.bank.q:id==="Z"?this.bank.z:"row "+id.slice(1)+" é";
    for(const id of s.rootIds){
      if(id==="G0"){
        blocks.push(group(id,[...flat,"G1"]));for(const p of flat)blocks.push(paragraph(p,text(p)));
        blocks.push(group("G1",s.nestedIds));for(const p of s.nestedIds)blocks.push(paragraph(p,text(p)));
      }else blocks.push(paragraph(id,id==="Before"?this.bank.before:this.bank.after));
    }
    same(blocks.length,s.rowCount);return {rootChildIds:s.rootIds,blocks};
  }
  async capture(){this.captures++;if(this.gate)await this.gate;return {context:this.context(this.revision),value:this.model(this.revision)};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply{
    this.calls++;this.commands.push(request);const action=required(this.bank.actions.find(x=>x.base===this.revision));
    same(request,{context:this.context(action.base),command:{context:this.context(action.base),operations:action.operations,selection:{kind:"unrequested"},history:{kind:"command"}}});
    this.revision=action.next;return {kind:"changed",baseRevision:action.base,context:this.context(action.next),changes:action.changes};
  }
  subscribe(listener:(event:BindingDelivery<CompactDeliveryV1>)=>void){this.listener=listener;return()=>{this.detaches++;this.listener=undefined;};}
  release(){this.releases++;}
  gap(){same(this.revision,"r5");this.revision=this.bank.gap.next;this.listener?.({context:this.context(this.revision),value:{version:"sdk-compact-v1",baseRevision:this.bank.gap.baseRevision,changes:this.bank.gap.changes}});}
}
const root=required(document.querySelector<HTMLElement>("#keyed-root"));
let bank:Bank, port:Recording, session:Session,mount:DomAttachment,releaseGate:()=>void,observer:MutationObserver;
let previous=new Map<string,{wrapper:HTMLElement;text:Text|null}>(), pending:MutationRecord[]=[];
const tokens=new WeakMap<Node,number>();let nextToken=1;
function token(n:Node){let id=tokens.get(n);if(!id){id=nextToken++;tokens.set(n,id);}return id;}
function name(node:Node|null):string|null{
  if(!node)return null;if(node===mount.element)return "$root";if(node.nodeType===Node.TEXT_NODE)return node.parentElement?.getAttribute("data-solace-block-id")??"$text";
  return node instanceof HTMLElement?node.getAttribute("data-solace-block-id"):null;
}
function rows(){
  const map=new Map<string,{wrapper:HTMLElement;text:Text|null}>();
  const display=[...mount.element.querySelectorAll<HTMLElement>("[data-solace-block-id]")].map(wrapper=>{
    const id=required(wrapper.getAttribute("data-solace-block-id")),type=wrapper.getAttribute("data-solace-block-type");
    const leaf=wrapper.firstChild?.nodeType===Node.TEXT_NODE?wrapper.firstChild as Text:null;
    if(map.has(id))throw Error("duplicate actual wrapper");map.set(id,{wrapper,text:leaf});
    return {id,type,parent:wrapper.parentNode===mount.element?null:name(wrapper.parentNode),
      text:leaf?.data??"",childIds:[...wrapper.children].map(x=>x.getAttribute("data-solace-block-id")),
      shape:type==="paragraph"?wrapper.childNodes.length===1&&!!leaf:type==="group"&&wrapper.childNodes.length===wrapper.children.length,
      wrapperToken:token(wrapper),textToken:leaf?token(leaf):null};
  });
  let stableWrappers=0,stableTexts=0;const added:string[]=[],removed:string[]=[],replaced:string[]=[];
  for(const [id,item] of map){const old=previous.get(id);if(!old)added.push(id);else{if(old.wrapper===item.wrapper)stableWrappers++;else replaced.push(id);if(old.text&&old.text===item.text)stableTexts++;}}
  for(const id of previous.keys())if(!map.has(id))removed.push(id);
  previous=map;
  return {rows:display,roots:[...mount.element.children].map(x=>x.getAttribute("data-solace-block-id")),
    rootShape:mount.element.childNodes.length===mount.element.children.length,identities:{stableWrappers,stableTexts,added,removed,replaced}};
}
function observe(){
  const records=[...pending,...observer.takeRecords()];pending=[];
  const mutations=records.map(m=>({type:m.type,target:name(m.target),oldValue:m.oldValue,attribute:m.attributeName,
    added:[...m.addedNodes].map(name),removed:[...m.removedNodes].map(name)}));
  const sel=mount.element.ownerDocument.getSelection();const active=mount.element.ownerDocument.activeElement;
  return {status:mount.state,context:mount.context,editable:mount.editable,surfaceEditable:mount.element.isContentEditable,
    connected:mount.element.isConnected,rootOwnedCount:root.querySelectorAll("[data-solace-dom-root]").length,sentinel:root.querySelector("span")?.textContent??null,
    focus:name(active),selection:{anchor:name(sel?.anchorNode??null),focus:name(sel?.focusNode??null),anchorOffset:sel?.anchorOffset??null,focusOffset:sel?.focusOffset??null,collapsed:sel?.isCollapsed??null},
    display:rows(),mutations,authorityRevision:port.revision,sdkContext:session.lastAdmittedContext,profile:session.profile,
    commands:structuredClone(port.commands),calls:port.calls,captures:port.captures,detaches:port.detaches,releases:port.releases,sessionState:session.state};
}
function focusNested(){const wrapper=required(mount.element.querySelector<HTMLElement>(`[data-solace-block-id="${bank.focus.id}"]`));wrapper.focus();const text=required(wrapper.firstChild);required(document.getSelection()).collapse(text,bank.focus.offset);}
const api={
  async begin(original:Bank){bank=original;port=new Recording(bank);const gate=defer();port.gate=gate.promise;releaseGate=gate.resolve;
    const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={contract:SDK_SESSION_CONTRACT,profile:bank.profile,open:()=>port};
    session=await openSession(factory,{kind:"open",documentId:bank.documentId,input:null});
    mount=mountDom(root,session,{projection:"keyed-unmarked"});observer=new MutationObserver(records=>pending.push(...records));
    observer.observe(mount.element,{childList:true,subtree:true,characterData:true,characterDataOldValue:true,attributes:true,attributeFilter:["data-solace-block-id","data-solace-block-type","contenteditable","tabindex"]});
    for(let i=0;i<16&&port.captures===0;i++)await Promise.resolve();
    return observe();},
  async release(){releaseGate();await mount.ready;return observe();},
  read:observe,status(){return mount.state;},focus(){focusNested();return observe();},
  readonly(){mount.setEditable(true);return observe();},
  async command(base:string){const a=required(bank.actions.find(r=>r.base===base));const result=await submitBatch(session,{context:port.context(base),operations:a.operations,selection:{kind:"unrequested"},history:{kind:"command"}});return {result,actual:observe()};},
  gap(){port.gap();return observe();},
  async recover(){await mount.recover();return observe();},
  dirty(){const wrapper=required(mount.element.querySelector<HTMLElement>('[data-solace-block-id="N1"]'));(required(wrapper.firstChild) as Text).data="foreign display";},
  async finish(){mount.dispose();await session.dispose();const result=observe();observer.disconnect();return result;},
};
declare global {interface Window {keyedFixture:typeof api;}}
window.keyedFixture=api;
