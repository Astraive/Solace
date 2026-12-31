import { SDK_SESSION_CONTRACT, SDK_SELECTION_READ_VERSION, openSession, submitBatch,
  type BindingContext, type BindingDelivery, type BindingFactory, type BindingOperation, type BindingCommandReply,
  type CommandBatch, type CommandOperation, type CommandSelection, type CompactChangeSet, type CompactDeliveryV1,
  type CompactSelection, type ProjectionBlock, type ProjectionSnapshot, type ScopedSessionBinding,
  type SelectionStateReader, type SelectionStateRequest, type SelectionStateReply } from "../../sdk/src/index.js";
import { mountDom, type DomAttachment } from "../src/mount.js";
import { attachDomSelection, DomSelectionMappingError, type DomSelectionMapper, type DomMappingToken, type DomPoint, type PortableSelection,
  type DomMapResult, type DomRestoreResult } from "../src/selection-map.js";

type Affinity = "before" | "after";
type Expected = { kind?: string; selection?: CompactSelection; diagnostic?: {code:string;reason:string}; tokenRestoreReaderDelta?: number };
type Stage = { id: string; currentRevision: string; expectedReaderCallsDelta: number; expectedAuthorityInvokesDelta: number;
  expectedReaderRequest: CommandSelection | null; expected: Expected; expectedCumulative: {readerCalls:number;authorityInvokes:number;captures:number} };
type Bank = { fixtureId: string; fixture: {context:BindingContext;foreignContext:BindingContext;rootChildren:string[];blocks:ProjectionBlock[];
  foreignRoot:{rootChildren:string[];block:ProjectionBlock};expectedBeforePreorder:string[];expectedAfterMovePreorder:string[];
  move:{contextRevision:string;operations:CommandOperation[];selection:CommandSelection;history:{kind:"command"};
    expectedTransition:{baseRevision:string;contextRevision:string;record:CompactChangeSet["records"][number];affectedIds:string[];rootListChanged:boolean;GChildren:string[]}}};
  authorityReply:{activeMarks:string[];availability:{undo:boolean;redo:boolean}};trace:Stage[] };
type Session = Awaited<ReturnType<typeof openSession<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>>>;
const same = (a:unknown,b:unknown) => { if(JSON.stringify(a)!==JSON.stringify(b))throw Error("original selection fixture mismatch"); };
const required=<T>(x:T|undefined|null):T=>{if(x==null)throw Error("missing original selection fixture row");return x;};
function defer<T>(){let resolve!:(v:T)=>void;const promise=new Promise<T>(r=>{resolve=r;});return {promise,resolve};}
const caret=(blockId:string,utf8Byte:number,utf16CodeUnit:number,graphemeOrdinal:number,affinity:Affinity):CompactSelection=>
  ({kind:"mapped-caret",endpoint:{blockId,utf8Byte,utf16CodeUnit,graphemeOrdinal,affinity,adjusted:false,lastMechanicalByte:utf8Byte}});

// Exact original finite injected recording. It recognizes one separately
// authorized checked move; no editing or canonical Unicode algorithm in test.
class Port implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity:BindingContext;revision:string;captures=0;invokes=0;subscribes=0;detaches=0;releases=0;
  readonly commands:BindingOperation<CommandBatch>[]=[];
  listener?: (event:BindingDelivery<CompactDeliveryV1>)=>void;
  constructor(readonly bank:Bank,readonly foreign:boolean){this.identity=foreign?bank.fixture.foreignContext:bank.fixture.context;this.revision=this.identity.revision;}
  context(revision=this.revision):BindingContext{return {...this.identity,revision};}
  model():ProjectionSnapshot {
    const f=this.bank.fixture;
    if(this.foreign)return structuredClone({rootChildIds:f.foreignRoot.rootChildren,blocks:[f.foreignRoot.block]});
    const order=this.revision==="r0"?f.expectedBeforePreorder:f.expectedAfterMovePreorder;
    const blocks=order.map(id=>{const row=structuredClone(required(f.blocks.find(x=>x.id===id)));return id==="G"&&this.revision==="r1"?{...row,childIds:[...f.move.expectedTransition.GChildren]}:row;});
    return {rootChildIds:[...f.rootChildren],blocks};
  }
  capture(){this.captures++;return {context:this.context(),value:this.model()};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply{
    this.invokes++;this.commands.push(structuredClone(request));if(this.foreign||this.revision!=="r0")throw Error("unqualified original move");
    const m=this.bank.fixture.move,context=this.context();same(request,{context,command:{context,operations:m.operations,selection:m.selection,history:m.history}});
    this.revision=m.expectedTransition.contextRevision;return {kind:"changed",baseRevision:m.expectedTransition.baseRevision,context:this.context(),changes:{rootListChanged:m.expectedTransition.rootListChanged,affectedIds:m.expectedTransition.affectedIds,records:[m.expectedTransition.record],selection:{kind:"unrequested"}}};
  }
  subscribe(listener:(event:BindingDelivery<CompactDeliveryV1>)=>void){this.subscribes++;this.listener=listener;return()=>{this.detaches++;this.listener=undefined;};}
  release(){this.releases++;}
}
class Reader implements SelectionStateReader {
  readonly version=SDK_SELECTION_READ_VERSION;
  readonly requests:SelectionStateRequest[]=[];
  readonly replies:SelectionStateReply[]=[];
  stage:Stage|null=null;
  releaseRead:(()=>void)|null=null;
  constructor(readonly bank:Bank,readonly port:Port){}
  read(request:SelectionStateRequest):SelectionStateReply|Promise<SelectionStateReply>{
    this.requests.push(structuredClone(request));const row=required(this.stage);
    same(request,{context:this.port.context(),selection:row.expectedReaderRequest});
    const context=request.context;
    let reply:SelectionStateReply;
    if(row.expected.kind==="authority-refused")reply={kind:"refused",context,diagnostic:required(row.expected.diagnostic)};
    else {
      let selection:CompactSelection;
      if(row.id==="malformed-adjusted")selection={kind:"mapped-caret",endpoint:{blockId:"A",utf8Byte:3,utf16CodeUnit:3,graphemeOrdinal:3,affinity:"after",adjusted:true,lastMechanicalByte:3}};
      else if(row.id==="malformed-mechanical-numbers")selection=caret("Z",12,5,2,"after");
      else if(row.id==="async-stale")selection=caret("A",3,3,3,"after");
      else selection=required(row.expected.selection);
      reply={kind:"read",context,selection,activeMarks:this.bank.authorityReply.activeMarks,availability:this.bank.authorityReply.availability};
    }
    this.replies.push(structuredClone(reply));
    if(row.id==="async-stale") {const gate=defer<SelectionStateReply>();this.releaseRead=()=>gate.resolve(reply);return gate.promise;}
    return reply;
  }
}
const host=required(document.querySelector<HTMLElement>("#selection-root"));
const foreignHost=required(document.querySelector<HTMLElement>("#foreign-root"));
const decoration=required(document.querySelector<HTMLElement>("#decoration"));
const tokens=new WeakMap<Node,number>();let nextToken=1;
function token(n:Node){let v=tokens.get(n);if(!v){v=nextToken++;tokens.set(n,v);}return v;}
let bank:Bank,port:Port,foreignPort:Port,reader:Reader,session:Session,foreignSession:Session,mount:DomAttachment,foreignMount:DomAttachment,mapper:DomSelectionMapper;
let oldToken:DomMappingToken|null=null, currentToken:DomMappingToken|null=null, oldText:Text|null=null;
let observer:MutationObserver,pending:MutationRecord[]=[];
const selection=()=>required(host.ownerDocument.getSelection());
function wrapper(id:string,foreign=false){return required((foreign?foreignMount:mount).element.querySelector<HTMLElement>(`[data-solace-block-id="${id}"]`));}
function leaf(id:string,foreign=false):Text {const n=required(wrapper(id,foreign).firstChild);if(n.nodeType!==Node.TEXT_NODE)throw Error("not actual Text");return n as Text;}
function point(n:Node|null,u:number){
  if(!n)return {owner:"none",blockId:null,nodeType:null,token:null,utf16Offset:u};
  const parent=n.nodeType===Node.TEXT_NODE?n.parentElement:n instanceof HTMLElement?n:null;
  const owner=mount.element.contains(n)?"primary":foreignMount.element.contains(n)?"foreign":n.isConnected?"outside":"detached";
  return {owner,blockId:parent?.getAttribute("data-solace-block-id")??null,nodeType:n.nodeType,token:token(n),utf16Offset:u};
}
function native(){const s=selection();return {anchor:point(s.anchorNode,s.anchorOffset),focus:point(s.focusNode,s.focusOffset),collapsed:s.isCollapsed};}
function name(n:Node){if(n===mount.element)return "$root";return n.nodeType===Node.TEXT_NODE?n.parentElement?.getAttribute("data-solace-block-id")??"$text":n instanceof HTMLElement?n.getAttribute("data-solace-block-id"):null;}
function display(){return {roots:[...mount.element.children].map(n=>n.getAttribute("data-solace-block-id")),rows:[...mount.element.querySelectorAll<HTMLElement>("[data-solace-block-id]")].map(w=>{
  const t=w.firstChild?.nodeType===Node.TEXT_NODE?w.firstChild as Text:null;
  return {id:w.getAttribute("data-solace-block-id"),type:w.getAttribute("data-solace-block-type"),parent:w.parentNode===mount.element?null:w.parentElement?.getAttribute("data-solace-block-id")??null,
    text:t?.data??"",children:[...w.children].map(n=>n.getAttribute("data-solace-block-id")),wrapperToken:token(w),textToken:t?token(t):null};})};}
function ledger(p:Port,s:Session){return {revision:p.revision,context:s.lastAdmittedContext,state:s.state,captures:p.captures,invokes:p.invokes,detaches:p.detaches,releases:p.releases,commands:structuredClone(p.commands)};}
function observe(){const all=[...pending,...observer.takeRecords()];pending=[];return {native:native(),display:display(),mountState:mount.state,mountContext:mount.context,editable:mount.editable,
  primary:ledger(port,session),foreign:ledger(foreignPort,foreignSession),readerRequests:structuredClone(reader.requests),readerReplies:structuredClone(reader.replies),
  mutations:all.map(m=>({type:m.type,target:name(m.target),oldValue:m.oldValue,added:[...m.addedNodes].map(name),removed:[...m.removedNodes].map(name)})),
  primaryOwned:host.querySelectorAll("[data-solace-dom-root]").length,foreignOwned:foreignHost.querySelectorAll("[data-solace-dom-root]").length,
  siblings:[decoration.textContent,document.getElementById("after")?.textContent]};}
function setNative(selectionRequest:CommandSelection){if(selectionRequest.kind==="caret"){const e=selectionRequest.endpoint;selection().collapse(leaf(e.blockId),e.offset.position);}
  else if(selectionRequest.kind==="range"){const {anchor:a,focus:f}=selectionRequest;selection().setBaseAndExtent(leaf(a.blockId),a.offset.position,leaf(f.blockId),f.offset.position);}
  else throw Error("unqualified native fixture selection");}
function captureRequest(request:CommandSelection){if(request.kind==="caret")return mapper.captureNative({kind:"caret",affinity:request.endpoint.affinity});
  if(request.kind==="range")return mapper.captureNative({kind:"range",anchorAffinity:request.anchor.affinity,focusAffinity:request.focus.affinity});throw Error("unqualified capture request");}
function portable(r:CommandSelection):PortableSelection {const p=(e:Extract<CommandSelection,{kind:"caret"}>["endpoint"])=>({blockId:e.blockId,utf8Byte:e.offset.position,affinity:e.affinity});
  if(r.kind==="caret")return {kind:"caret",endpoint:p(r.endpoint)};if(r.kind==="range")return {kind:"range",anchor:p(r.anchor),focus:p(r.focus)};throw Error("unqualified portable request");}
function raw(node:Node,utf16Offset:number,affinity:Affinity="after"):DomPoint{return {node,utf16Offset,affinity};}
async function setup(original:Bank){bank=original;port=new Port(bank,false);foreignPort=new Port(bank,true);reader=new Reader(bank,port);
  const factory=(p:Port):BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>=>({contract:SDK_SESSION_CONTRACT,profile:bank.fixtureId,open:()=>p});
  session=await openSession(factory(port),{kind:"open",documentId:port.identity.documentId,input:null});foreignSession=await openSession(factory(foreignPort),{kind:"open",documentId:foreignPort.identity.documentId,input:null});
  mount=mountDom(host,session,{projection:"keyed-unmarked"});foreignMount=mountDom(foreignHost,foreignSession,{projection:"keyed-unmarked"});
  observer=new MutationObserver(r=>pending.push(...r));observer.observe(mount.element,{childList:true,subtree:true,characterData:true,characterDataOldValue:true});
  await mount.ready;await foreignMount.ready;mapper=attachDomSelection(mount,reader);return {actual:observe()};}
async function runStage(id:string){
  const row=required(bank.trace.find(x=>x.id===id));reader.stage=row;
  const req=row.expectedReaderRequest;let result:DomMapResult|DomRestoreResult|CommandBatch|unknown=null;let restored:DomRestoreResult|null=null;
  let beforeNative=native(),beforeRestore:ReturnType<typeof native>|null=null,completionNative:ReturnType<typeof native>|null=null;
  let nativeMidSurrogateObserved:boolean|null=null,oldTextDetached:boolean|null=null,beforeCaller:unknown=null,disposedRead:DomMapResult|null=null;
  if(id==="authorized-move"){
    const m=bank.fixture.move;result=await submitBatch(session,{context:port.context(),operations:m.operations,selection:m.selection,history:m.history});
  }else if(id==="stale-old-token")result=mapper.restore(required(oldToken));
  else if(id==="same-revision-old-token")result=mapper.restore(required(currentToken));
  else if(id==="reverse-stale-context")result=await mapper.resolvePortable(bank.fixture.context,{kind:"caret",endpoint:{blockId:"Z",utf8Byte:12,affinity:"after"}});
  else if(id==="reverse-invalid-midbyte")result=await mapper.resolvePortable(port.context(),{kind:"caret",endpoint:{blockId:"Z",utf8Byte:2,affinity:"after"}});
  else if(id==="foreign-decoration"){selection().collapse(required(decoration.firstChild),1);beforeNative=native();result=await mapper.captureNative({kind:"caret",affinity:"after"});}
  else if(id==="group-point"||id==="paragraph-element"){selection().collapse(wrapper(id==="group-point"?"G":"A"),0);beforeNative=native();result=await mapper.captureNative({kind:"caret",affinity:"after"});}
  else if(id==="cross-owner"){selection().setBaseAndExtent(leaf("A"),1,leaf("A",true),2);beforeNative=native();result=await mapper.captureNative({kind:"range",anchorAffinity:"before",focusAffinity:"after"});}
  else if(id==="foreign-owner"){selection().collapse(leaf("A",true),2);beforeNative=native();result=await mapper.captureNative({kind:"caret",affinity:"after"});}
  else if(id==="detached-text")result=await mapper.mapDom({kind:"caret",endpoint:raw(document.createTextNode("plain"),1)});
  else if(id==="same-revision-old-raw-node")result=await mapper.mapDom({kind:"caret",endpoint:raw(required(oldText),2,"before")});
  else if(id==="native-mid-surrogate"){
    selection().collapse(leaf("Z"),2);beforeNative=native();nativeMidSurrogateObserved=selection().anchorNode===leaf("Z")&&selection().anchorOffset===2;
    result=nativeMidSurrogateObserved?await mapper.captureNative({kind:"caret",affinity:"after"}):await mapper.mapDom({kind:"caret",endpoint:raw(leaf("Z"),2)});
  }else if(id==="async-stale"){
    setNative(required(req));beforeNative=native();oldText=leaf("C");const read=captureRequest(required(req));
    for(let i=0;i<16&&reader.releaseRead===null;i++)await Promise.resolve();const finish=required(reader.releaseRead);
    await mount.recover();oldTextDetached=!oldText.isConnected;completionNative=native();finish();result=await read;
  }else if(id==="dispose"){
    mount.dispose();foreignMount.dispose();beforeCaller={primary:ledger(port,session),foreign:ledger(foreignPort,foreignSession)};
    result=mapper.restore(required(currentToken));disposedRead=await mapper.mapDom({kind:"caret",endpoint:raw(required(oldText),1)});
    await session.dispose();await foreignSession.dispose();
  }else if(req){
    if(id.startsWith("reverse-")||id==="fresh-recovered-reverse"){
      beforeNative=native();result=await mapper.resolvePortable(port.context(),portable(req));
    }else {setNative(req);beforeNative=native();result=await captureRequest(req);}
    const mapped=result as DomMapResult;
    if(mapped.kind==="mapped"){
      if(id==="keep-old-token")oldToken=mapped.token;
      if(id==="same-roles-forward-reordered"||id==="fresh-recovered-reverse")currentToken=mapped.token;
      if(row.expected.tokenRestoreReaderDelta===0){selection().collapse(leaf("A"),0);beforeRestore=native();restored=mapper.restore(mapped.token);}
    }
  }else throw Error("unknown original selection fixture stage");
  const actual=observe();if(id==="dispose")observer.disconnect();
  return {actual,result,restored,beforeNative,beforeRestore,completionNative,nativeMidSurrogateObserved,oldTextDetached,beforeCaller,disposedRead};
}
// Separate original approved pending-native/forged/duplicate owner controls.
// No primary counter or oracle mutation, no extra edit, and a distinct lineage.
type Supplemental = {fixture:{context:BindingContext};trace:{id:string;expectedReaderRequest?:CommandSelection;readerSettles?:CompactSelection;readerResult?:CompactSelection}[]};
type SupplementApi = { step(id:string):Promise<unknown> };
let supplemental:SupplementApi|null=null;
async function setupSupplement(original:Bank,extra:Supplemental){
  const standalone:Bank={...original,fixture:{...original.fixture,context:extra.fixture.context}};
  const p=new Port(standalone,false),factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={contract:SDK_SESSION_CONTRACT,profile:original.fixtureId+"-pending",open:()=>p};
  const s=await openSession(factory,{kind:"open",documentId:p.identity.documentId,input:null}),m=mountDom(host,s,{projection:"keyed-unmarked"});
  const changes:MutationRecord[]=[];const monitor=new MutationObserver(r=>changes.push(...r));monitor.observe(m.element,{childList:true,subtree:true,characterData:true,characterDataOldValue:true});
  const requests:SelectionStateRequest[]=[],replies:SelectionStateReply[]=[];let finish:(()=>void)|null=null,stage="";
  const source:SelectionStateReader={version:SDK_SELECTION_READ_VERSION,read(req){
    requests.push(structuredClone(req));const expected=required(extra.trace.find(x=>x.id===stage));
    same(req,{context:extra.fixture.context,selection:expected.expectedReaderRequest});
    const selection=stage==="defer-native-A"?required(extra.trace.find(x=>x.id==="native-changed-while-pending")?.readerSettles):required(expected.readerResult);
    const reply:SelectionStateReply={kind:"read",context:extra.fixture.context,selection,activeMarks:[],availability:{undo:false,redo:false}};replies.push(structuredClone(reply));
    if(stage==="defer-native-A"){const gate=defer<SelectionStateReply>();finish=()=>gate.resolve(reply);return gate.promise;}return reply;
  }};
  await m.ready;const map=attachDomSelection(m,source);
  let pendingResult:Promise<DomMapResult>|null=null,settled=false,genuine:DomMappingToken|null=null;
  const leaf=(id:string):Text=>{const n=required(required(m.element.querySelector<HTMLElement>(`[data-solace-block-id="${id}"]`)).firstChild);if(n.nodeType!==3)throw Error("missing supplemental Text");return n as Text;};
  const native=()=>{const n=selection();const point=(node:Node|null,offset:number)=>({id:node?.parentElement?.getAttribute("data-solace-block-id")??null,token:node?token(node):null,utf16Offset:offset,owned:!!node&&m.element.contains(node)});
    return {anchor:point(n.anchorNode,n.anchorOffset),focus:point(n.focusNode,n.focusOffset),collapsed:n.isCollapsed};};
  const view=()=>[...m.element.querySelectorAll<HTMLElement>("[data-solace-block-id]")].map(w=>({id:w.getAttribute("data-solace-block-id"),type:w.getAttribute("data-solace-block-type"),parent:w.parentNode===m.element?null:w.parentElement?.getAttribute("data-solace-block-id")??null,
      text:w.firstChild?.nodeType===3?(w.firstChild as Text).data:"",wrapperToken:token(w),textToken:w.firstChild?.nodeType===3?token(w.firstChild):null,children:[...w.children].map(n=>n.getAttribute("data-solace-block-id"))}));
  const state=()=>{const rows=[...changes,...monitor.takeRecords()];changes.length=0;return {native:native(),rows:view(),roots:[...m.element.children].map(n=>n.getAttribute("data-solace-block-id")),
    mutations:rows.map(r=>({type:r.type,target:r.target===m.element?"$root":r.target.nodeType===3?r.target.parentElement?.getAttribute("data-solace-block-id"):r.target instanceof HTMLElement?r.target.getAttribute("data-solace-block-id"):null})),
    context:m.context,mountState:m.state,ledger:{...ledger(p,s),subscribes:p.subscribes},requests:structuredClone(requests),replies:structuredClone(replies),owned:host.querySelectorAll("[data-solace-dom-root]").length,siblings:[decoration.textContent,document.getElementById("after")?.textContent]};};
  async function step(id:string){stage=id;let result:unknown=null,restored:DomRestoreResult|null=null,beforeNative=native(),beforeRestore:ReturnType<typeof native>|null=null,beforeDuplicate:unknown=null,duplicateCreated:boolean|null=null,beforeCaller:unknown=null;
    if(id==="defer-native-A"){
      selection().collapse(leaf("A"),3);beforeNative=native();pendingResult=map.captureNative({kind:"caret",affinity:"after"});void pendingResult.then(()=>{settled=true;});
      for(let i=0;i<16&&finish===null;i++)await Promise.resolve();required(finish);
    }else if(id==="native-changed-while-pending"){
      selection().collapse(leaf("C"),2);beforeNative=native();required(finish)();result=await required(pendingResult);
    }else if(id==="map-current-C"){
      selection().collapse(leaf("C"),2);beforeNative=native();const value=await map.captureNative({kind:"caret",affinity:"before"});result=value;
      if(value.kind==="mapped"){genuine=value.token;selection().collapse(leaf("A"),0);beforeRestore=native();restored=map.restore(genuine);}
    }else if(id==="forged-token-shape")result=map.restore(structuredClone(required(genuine)));
    else if(id==="genuine-token-still-usable")restored=map.restore(required(genuine));
    else if(id==="duplicate-current-mapper"){
      beforeDuplicate={readers:requests.length,invokes:p.invokes,captures:p.captures,subscribes:p.subscribes,native:native(),context:m.context};
      try{const duplicate=attachDomSelection(m,source);duplicateCreated=true;duplicate.dispose();}
      catch(error){duplicateCreated=false;result=error instanceof DomSelectionMappingError?{kind:"refused",reason:error.code}:{kind:"unexpected-error"};}
      restored=map.restore(required(genuine));
    }else if(id==="cleanup"){
      m.dispose();beforeCaller={detaches:p.detaches,releases:p.releases};result=map.restore(required(genuine));await s.dispose();
    }else if(id!=="native-ready")throw Error("unknown supplemental stage");
    const actual=state();if(id==="cleanup")monitor.disconnect();return {actual,result,restored,beforeNative,beforeRestore,pendingSettled:settled,beforeDuplicate,duplicateCreated,beforeCaller};
  }
  supplemental={step};return step("native-ready");
}
const api={setup,runStage,setupSupplement,runSupplement(id:string){return required(supplemental).step(id);}};
declare global{interface Window{selectionFixture:typeof api}}
window.selectionFixture=api;
