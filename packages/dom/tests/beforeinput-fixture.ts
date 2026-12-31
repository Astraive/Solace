import { SDK_SESSION_CONTRACT, SDK_SELECTION_READ_VERSION, openSession,
  type BindingContext, type BindingDelivery, type BindingFactory, type BindingOperation, type BindingCommandReply,
  type CommandBatch, type CompactDeliveryV1, type ProjectionSnapshot, type ScopedSessionBinding,
  type SelectionStateReader, type SelectionStateRequest, type SelectionStateReply } from "../../sdk/src/index.js";
import { mountDom, type DomAttachment } from "../src/mount.js";

type Stage = { id:string; operation?:CommandBatch|null; authorityReply?:BindingCommandReply;
  checkedReader?:{request:SelectionStateRequest;reply?:SelectionStateReply;pending?:boolean;predeclaredReply?:SelectionStateReply};
  externalDelivery?:BindingDelivery<CompactDeliveryV1> };
type Bank={fixtureId:string;fixture:{context:BindingContext;states:{revision:string;context:BindingContext;projection:ProjectionSnapshot}[]};trace:Stage[]};
type Session=Awaited<ReturnType<typeof openSession<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>>>;
function required<T>(value:T|null|undefined):T {if(value==null)throw Error("missing original fixture row");return value;}
function canonical(value:unknown):unknown {
  if(Array.isArray(value))return value.map(canonical);
  if(value&&typeof value==="object")return Object.fromEntries(Object.entries(value).sort(([a],[b])=>a<b?-1:a>b?1:0).map(([k,v])=>[k,canonical(v)]));
  return value;
}
function same(a:unknown,b:unknown){if(JSON.stringify(canonical(a))!==JSON.stringify(canonical(b)))throw Error("original literal mismatch");}
class Port implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>{
  readonly identity:BindingContext;revision:string;captures=0;subscribes=0;detaches=0;releases=0;commits=0;
  commands:BindingOperation<CommandBatch>[]=[];replies:BindingCommandReply[]=[];stage:Stage|null=null;
  listener?: (event:BindingDelivery<CompactDeliveryV1>)=>void;
  constructor(readonly bank:Bank){this.identity=bank.fixture.context;this.revision=this.identity.revision;}
  context(){return {...this.identity,revision:this.revision};}
  model(){return structuredClone(required(this.bank.fixture.states.find(s=>s.revision===this.revision)).projection);}
  capture(){this.captures++;return {context:this.context(),value:this.model()};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply{
    this.commands.push(structuredClone(request));const stage=required(this.stage);
    same(request,{context:this.context(),command:required(stage.operation)});
    const reply=structuredClone(required(stage.authorityReply));this.replies.push(reply);
    if(reply.kind==="changed"){this.revision=reply.context.revision;this.commits++;}
    return reply;
  }
  subscribe(listener:(event:BindingDelivery<CompactDeliveryV1>)=>void){this.subscribes++;this.listener=listener;return()=>{this.detaches++;this.listener=undefined;};}
  release(){this.releases++;}
  external(event:BindingDelivery<CompactDeliveryV1>){this.revision=event.context.revision;required(this.listener)(structuredClone(event));}
}
class Reader implements SelectionStateReader{
  readonly version=SDK_SELECTION_READ_VERSION;requests:SelectionStateRequest[]=[];replies:SelectionStateReply[]=[];settle:(()=>void)|null=null;
  constructor(readonly port:Port){}
  read(request:SelectionStateRequest):SelectionStateReply|Promise<SelectionStateReply>{
    this.requests.push(structuredClone(request));const row=required(required(this.port.stage).checkedReader);same(request,row.request);
    const reply=structuredClone(required(row.reply??row.predeclaredReply));this.replies.push(reply);
    if(row.pending)return new Promise(resolve=>{this.settle=()=>{this.settle=null;resolve(reply);};});
    return reply;
  }
}
const root=required(document.querySelector<HTMLElement>("#beforeinput-root"));
let bank:Bank,port:Port,reader:Reader,session:Session,mount:DomAttachment,text:Text;
let observer:MutationObserver,records:MutationRecord[]=[];const events:unknown[]=[];let revoke=false;
const selection=()=>required(root.ownerDocument.getSelection());
const block=(node:Node|null)=>node===text?"P":null;
function native(){const s=selection();return {anchorUtf16:s.anchorOffset,focusUtf16:s.focusOffset,collapsed:s.isCollapsed,
  ownedText:s.anchorNode===text&&s.focusNode===text?"P":null,activeOwner:root.ownerDocument.activeElement===mount.element};}
function observe(){
  const all=[...records,...observer.takeRecords()];records=[];
  return {context:mount.context,state:mount.state,editable:mount.editable,text:mount.element.textContent,detachedText:text.data,
    textIdentity:mount.element.firstChild===text,textConnected:text.isConnected,
    native:native(),model:port.model(),sessionState:session.state,profile:session.profile,
    commands:structuredClone(port.commands),authorityReplies:structuredClone(port.replies),readerRequests:structuredClone(reader.requests),readerReplies:structuredClone(reader.replies),
    readerPending:reader.settle!==null,commits:port.commits,captures:port.captures,subscribes:port.subscribes,detaches:port.detaches,releases:port.releases,
    lastOutcome:mount.lastOutcome,events:structuredClone(events),mutations:all.map(m=>({type:m.type,target:block(m.target),oldValue:m.oldValue,added:m.addedNodes.length,removed:m.removedNodes.length})),
    ownerCount:root.querySelectorAll("[data-solace-dom-root]").length,siblings:[root.querySelector("#before")?.textContent,root.querySelector("#after")?.textContent]};
}
root.addEventListener("beforeinput",event=>{
  if(event.target!==mount.element)return;
  const e=event as InputEvent;
  events.push({trusted:e.isTrusted,cancelable:e.cancelable,isComposing:e.isComposing,inputType:e.inputType,data:e.data,source:native(),
    targetRanges:e.getTargetRanges().map(t=>({startUtf16:t.startOffset,endUtf16:t.endOffset,ownedStartText:block(t.startContainer),ownedEndText:block(t.endContainer)})),
    defaultPrevented:e.defaultPrevented});
  if(revoke){revoke=false;mount.setEditable(false);mount.setEditable(true);}
});
const api={
  async begin(original:Bank){bank=original;port=new Port(bank);reader=new Reader(port);
    const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={contract:SDK_SESSION_CONTRACT,profile:bank.fixtureId,open:()=>port};
    session=await openSession(factory,{kind:"open",documentId:port.identity.documentId,input:null});
    mount=mountDom(root,session,{editable:true,input:{kind:"checked-beforeinput",reader}});
    await mount.ready;const node=required(mount.element.firstChild);if(node.nodeType!==Node.TEXT_NODE)throw Error("missing original Text");text=node as Text;
    observer=new MutationObserver(r=>records.push(...r));observer.observe(mount.element,{childList:true,characterData:true,characterDataOldValue:true,subtree:true});
    return observe();
  },
  prepare(id:string,a:number,f:number,doRevoke=false){
    port.stage=required(bank.trace.find(r=>r.id===id));revoke=doRevoke;mount.element.focus();selection().setBaseAndExtent(text,a,text,f);return native();
  },
  observe,
  pending(){return reader.settle!==null;},
  context(){return mount.context;},
  turn(){return new Promise<void>(resolve=>root.ownerDocument.defaultView!.setTimeout(resolve,0));},
  external(){const row=required(bank.trace.find(r=>r.id==="external-accepted-delta-during-read"));port.external(required(row.externalDelivery));return observe();},
  async settle(){required(reader.settle)();await this.turn();return observe();},
  async finish(){mount.dispose();await session.dispose();const result=observe();observer.disconnect();return result;}
};
declare global {interface Window {beforeinputFixture:typeof api}}
window.beforeinputFixture=api;
