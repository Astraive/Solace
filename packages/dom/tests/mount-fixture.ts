import { SDK_SESSION_CONTRACT, openSession, type BindingContext, type BindingDelivery, type BindingFactory,
  type BindingOperation, type BindingCommandReply, type CommandBatch, type CompactDeliveryV1,
  type ProjectionSnapshot, type ScopedSessionBinding } from "../../sdk/src/index.ts";
import { mountDom, type DomAttachment } from "../src/mount.ts";

type Literal = {revision:string;text:string};
type LiteralEdit = {base:string;next:string;byte:number;unit:number;insert:string;mappedByte:number;mappedUnit:number;mappedGrapheme:number};
type Case = {lineage:string;states:Literal[];edits:LiteralEdit[]};
type Fixture = {documentId:string;blockId:string;a:Case;b:Case};
type Delivery = BindingDelivery<CompactDeliveryV1>;
type Session = Awaited<ReturnType<typeof openSession<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>>>;
const same = (a: unknown, b: unknown) => {
  if (JSON.stringify(a)!==JSON.stringify(b)) throw Error("literal recording mismatch");
};
const wait = () => Promise.resolve();
async function turns(){for(let i=0;i<12;i++)await wait();}
function deferred(){let release!:()=>void; const promise=new Promise<void>(r=>{release=r;});return {promise,release};}

class LiteralPort implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity:BindingContext;
  revision:string; captures=0; calls=0; detaches=0; releases=0;
  captureGate:Promise<void>|null=null;
  listener?: (e:Delivery)=>void;
  readonly actualCommands:BindingOperation<CommandBatch>[]=[];
  constructor(readonly fixture:Fixture,readonly row:Case) {
    this.revision=row.states[0]!.revision;
    this.identity=this.context(this.revision);
  }
  context(revision:string):BindingContext {return {documentId:this.fixture.documentId,lineageId:this.row.lineage,revision};}
  model(revision:string):ProjectionSnapshot {
    const original=this.row.states.find(x=>x.revision===revision);
    if(!original)throw Error("unknown fixture state");
    return {rootChildIds:[this.fixture.blockId],blocks:[{id:this.fixture.blockId,type:"paragraph",headingLevel:0,
      text:original.text,markRuns:[],properties:[],childIds:[]}]};
  }
  async capture(){this.captures++; if(this.captureGate)await this.captureGate; return {context:this.context(this.revision),value:this.model(this.revision)};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply {
    this.calls++; this.actualCommands.push(request);
    const base=this.revision, e=this.row.edits.find(x=>x.base===base);
    if(!e)throw Error("unrecognized literal command");
    same(request.context,this.context(base));
    same(request.command.context,this.context(base));
    same(request.command.operations,[{kind:"replace-text",id:this.fixture.blockId,startByte:e.byte,endByte:e.byte,text:e.insert}]);
    same(request.command.selection,{kind:"caret",endpoint:{blockId:this.fixture.blockId,offset:{unit:"utf16-code-unit",position:e.unit},affinity:"after"}});
    same(request.command.history,{kind:"command"}); this.revision=e.next;
    return {kind:"changed",context:this.context(e.next),baseRevision:base,changes:{rootListChanged:false,affectedIds:[this.fixture.blockId],
      records:[{kind:"TextSplice",id:this.fixture.blockId,startByte:e.byte,endByte:e.byte,insertedText:e.insert,markAdjustments:[]}],
      selection:{kind:"mapped-caret",endpoint:{blockId:this.fixture.blockId,utf8Byte:e.mappedByte,utf16CodeUnit:e.mappedUnit,
        graphemeOrdinal:e.mappedGrapheme,affinity:"after",adjusted:false,lastMechanicalByte:e.mappedByte}}}};
  }
  subscribe(listener:(event:Delivery)=>void){this.listener=listener;return()=>{this.detaches++;this.listener=undefined;};}
  release(){this.releases++;}
  gap(){
    if(this.row.lineage!=="mount-b"||this.revision!=="b1")throw Error("wrong gap stage");
    this.revision="b3";
    this.listener?.({context:this.context("b3"),value:{version:"sdk-compact-v1",baseRevision:"b2",
      changes:{rootListChanged:false,affectedIds:[this.fixture.blockId],records:[{kind:"TextSplice",id:this.fixture.blockId,
        startByte:4,endByte:4,insertedText:"*",markAdjustments:[]}],selection:{kind:"unrequested"}}}});
  }
}
async function open(port:LiteralPort):Promise<Session>{
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"dom002-original-recording-v1",open:()=>port};
  return openSession(factory,{kind:"open",documentId:port.fixture.documentId,input:null});
}
type Row={root:HTMLElement;port:LiteralPort;session:Session;mount:DomAttachment;node:ChildNode|null};
type EventRow={root:string;type:string;trusted:boolean;cancelable:boolean;prevented:boolean;inputType:string;data:string|null;ranges:number};
const rootA=document.querySelector<HTMLElement>("#a")!, rootB=document.querySelector<HTMLElement>("#b")!;
const hosts={a:rootA,b:rootB};
let rows:Record<"a"|"b",Row>, old:HTMLElement|null=null, releaseCapture:(()=>void)|null=null;
const observed:EventRow[]=[];
let revoke: "hold" | "reenable" | null = null;
for(const [key,root] of Object.entries(hosts)){
  root.addEventListener("beforeinput",event=>{
    const e=event as InputEvent;
    observed.push({root:key,type:e.type,trusted:e.isTrusted,cancelable:e.cancelable,prevented:e.defaultPrevented,
      inputType:e.inputType,data:e.data,ranges:e.getTargetRanges().length});
    if(revoke && key==="a") {
      const mode=revoke;revoke=null;rows.a.mount.setEditable(false);
      if(mode==="reenable")rows.a.mount.setEditable(true);
    }
  });
}
function read(key:"a"|"b"){
  const r=rows[key], status=r.mount.state, selection=r.mount.element.ownerDocument.getSelection();
  return {status,focus:r.mount.element.ownerDocument.activeElement===r.mount.element,
    selectionInside:selection?.anchorNode===r.mount.element.firstChild && selection?.focusNode===r.mount.element.firstChild,
    selectionUnit:selection?.anchorNode===r.mount.element.firstChild?selection.anchorOffset:null,context:r.mount.context,editable:r.mount.editable,surfaceEditable:r.mount.element.isContentEditable,
    text:r.mount.element.textContent,visibleStable:r.node===r.mount.element.firstChild,
    rootConnected:r.root.isConnected,rootOwnedCount:r.root.querySelectorAll("[data-solace-dom-root]").length,
    sentinel:r.root.querySelector("span")?.textContent??null,model:r.port.model(r.port.revision),
    calls:r.port.calls,commands:structuredClone(r.port.actualCommands),profile:r.session.profile,
    captures:r.port.captures,detaches:r.port.detaches,releases:r.port.releases,sessionState:r.session.state};
}
function caret(key:"a"|"b"){
  const owner=rows[key].mount.element, text=owner.firstChild;
  if(!text||text.nodeType!==Node.TEXT_NODE)throw Error("missing owned text");
  owner.focus();
  const selection=owner.ownerDocument.getSelection()!;
  selection.collapse(text,text.textContent!.length);
}
function synthetic(node:HTMLElement,data:string){
  const e=new InputEvent("beforeinput",{bubbles:true,cancelable:true,inputType:"insertText",data});
  return {dispatch:node.dispatchEvent(e),prevented:e.defaultPrevented,trusted:e.isTrusted};
}
const fixtureApi={
  async begin(fixture:Fixture){
    const a=new LiteralPort(fixture,fixture.a),b=new LiteralPort(fixture,fixture.b),gate=deferred();a.captureGate=gate.promise;releaseCapture=gate.release;
    const as=await open(a),bs=await open(b);
    const am=mountDom(rootA,as,{editable:true}),bm=mountDom(rootB,bs,{editable:true});
    rows={a:{root:rootA,port:a,session:as,mount:am,node:null},b:{root:rootB,port:b,session:bs,mount:bm,node:null}};
    await bm.ready;rows.b.node=bm.element.firstChild;
    return {a:read("a"),b:read("b")};
  },
  async release(){releaseCapture?.();await rows.a.mount.ready;rows.a.node=rows.a.mount.element.firstChild;return this.read();},
  read(){return {a:read("a"),b:read("b"),events:[...observed]};},
  caret,
  async synthetic(key:"a"|"b",data:string){const r=synthetic(rows[key].mount.element,data);await turns();return r;},
  duplicate(){
    const values:string[]=[];
    try{mountDom(rootA,rows.b.session,{editable:true});values.push("unexpected");}catch(error){values.push((error as {code?:string}).code??"unknown");}
    const unused=document.createElement("div");document.body.append(unused);
    try{mountDom(unused,rows.a.session,{editable:true});values.push("unexpected");}catch(error){values.push((error as {code?:string}).code??"unknown");}
    unused.remove();return values;
  },
  revokeNext(){revoke="hold";},
  revokeAndEnableNext(){revoke="reenable";},
  enable(key:"a"|"b"){rows[key].mount.setEditable(true);},
  dirty(){rows.a.mount.element.textContent="unowned native mutation";},
  async recover(key:"a"|"b"){await rows[key].mount.recover();rows[key].node=rows[key].mount.element.firstChild;return this.read();},
  gap(){rows.b.port.gap();},
  async detachA(){
    old=rows.a.mount.element;rootA.remove();
    const result=synthetic(old,"stale");await turns();
    const detached=read("a");rows.a.mount.dispose();const released=read("a");
    return {result,detached,released};
  },
  async remount(){
    document.body.append(rootA);
    rows.a.mount=mountDom(rootA,rows.a.session,{editable:true});await rows.a.mount.ready;rows.a.node=rows.a.mount.element.firstChild;
    if(!old)throw Error("old surface missing");
    const stale=synthetic(old,"obsolete");await turns();
    return {stale,...this.read()};
  },
  async finish(){
    rows.a.mount.dispose();rows.b.mount.dispose();await rows.a.session.dispose();await rows.b.session.dispose();
    return this.read();
  }
};
declare global {interface Window {mountFixture:typeof fixtureApi;}}
window.mountFixture=fixtureApi;
