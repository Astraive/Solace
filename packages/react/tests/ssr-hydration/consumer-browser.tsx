import { useEffect, useState, createElement } from "react";
import { hydrateRoot } from "react-dom/client";
import { HydratedEditorSurface, type HydrationBinding, type HydrationSession } from "solace-react";
import { openSession, attachChanges, SDK_SESSION_CONTRACT,
  type BindingContext, type BindingFactory, type BindingOperation, type BindingSnapshot, type BindingDelivery,
  type CommandBatch, type BindingCommandReply, type CompactDeliveryV1, type ProjectionSnapshot,
  type ScopedSessionBinding, type ChangeStream } from "solace-sdk";
import type { ExchangeBinding, ExchangeInitialization, ExchangeInitializationOptions, DispatchContext, DocumentHandle, SnapshotCompletion } from "solace-wasm-local-fixture";

type Pin={bytes:number;sha256:string};
type Bank={model:{context:Omit<DispatchContext,"lineage">;completeSPS1:Pin&{hex:string};rootChildIds:string[];blocks:ProjectionSnapshot["blocks"];portableCanonical:Pin};
  proposedProducerReuse:{actualApprovedRecord:Pin}};
type Approval={manifest:{scope:string;abiRevision:number;actualFamilies:string[];artifacts:{kind:string;path:string;sizeBytes:number;sha256:string}[]}};
function check(ok:unknown,code:string):asserts ok { if(!ok)throw Error(code); }
const canon=(x:unknown):unknown => Array.isArray(x)?x.map(canon):x&&typeof x==="object"?Object.fromEntries(Object.entries(x).sort(([a],[b])=>a<b?-1:a>b?1:0).map(([k,v])=>[k,canon(v)])):x;
const same=(a:unknown,b:unknown,code:string)=>check(JSON.stringify(canon(a))===JSON.stringify(canon(b)),code);
function ok<T>(r:{kind:string;value?:T},code:string):T {check(r.kind==="ok"&&"value" in r,code);return r.value as T;}
const fromHex=(data:Uint8Array)=>[...data].map(x=>x.toString(16).padStart(2,"0")).join("");
const pin=async(raw:Uint8Array<ArrayBuffer>)=>({bytes:raw.length,sha256:fromHex(new Uint8Array(await crypto.subtle.digest("SHA-256",raw)))});
const decoder=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
async function fetched(url:string,want?:Pin) {
  const r=await fetch(url,{cache:"no-store",credentials:"omit",redirect:"error"});
  check(r.ok && r.body,"fixture-fetch");const n=Number(r.headers.get("content-length"));
  check(Number.isSafeInteger(n)&&n>0&&n<=2*1024*1024&&(!want||n===want.bytes),"fixture-fetch-extent");
  const bytes=new Uint8Array(n);const reader=r.body.getReader();let offset=0;
  try {for(;;){const x=await reader.read();if(x.done)break;check(offset+x.value.length<=n,"fixture-overflow");bytes.set(x.value,offset);offset+=x.value.length;}}finally{reader.releaseLock();}
  check(offset===n,"fixture-short");if(want)same(await pin(bytes),want,"fixture-digest");return bytes;
}
const plain=(c:DispatchContext)=>({stamp:c.stamp,documentId:c.documentId,schemaId:c.schemaId,schemaVersion:c.schemaVersion,
  validationProfile:c.validationProfile,segmentationProfile:c.segmentationProfile,baseRevision:c.baseRevision,revision:c.revision});
function sameContext(a:DispatchContext,b:DispatchContext) {check(a.lineage===b.lineage,"actual-owner-lineage");same(plain(a),plain(b),"actual-context");}
function decodeSnapshot(raw:Uint8Array<ArrayBuffer>,actual:DispatchContext):ProjectionSnapshot {
  const view=new DataView(raw.buffer,raw.byteOffset,raw.byteLength);let at=0;
  const take=(n:number)=>{check(Number.isSafeInteger(n)&&n>=0&&at+n<=raw.length,"snapshot-extent");const p=at;at+=n;return p;};
  const u8=()=>view.getUint8(take(1)),u16=()=>view.getUint16(take(2),true),u32=()=>view.getUint32(take(4),true);
  const u64=()=>view.getBigUint64(take(8),true).toString(),str=(n:number)=>decoder.decode(raw.subarray(take(n),at));
  const id=()=>{const n=u16();check(n>0&&n<=256,"sps-id");return str(n);};
  same([str(4),u16(),u16(),u32()],["SPS1",1,0,raw.length],"snapshot-frame");
  same([u64(),id(),id(),u32(),id(),id(),u64()],[actual.stamp,actual.documentId,actual.schemaId,actual.schemaVersion,actual.validationProfile,actual.segmentationProfile,actual.revision],"snapshot-context");
  const roots=u32();check(roots===1,"fixture-root-count");const rootChildIds=[id()];
  check(u32()===1,"fixture-block-count");const blockId=id(),kind=u8(),headingLevel=u8();
  check(kind===1&&headingLevel===0&&u32()===0,"fixture-paragraph");
  const n=u32();check(n>0&&n<=64,"fixture-text-bound");const text=str(n);check(u32()===0&&at===raw.length,"fixture-unmarked-complete");
  return {rootChildIds,blocks:[{id:blockId,type:"paragraph",headingLevel,text,markRuns:[],properties:[],childIds:[]}]};
}
const rootCandidate=document.getElementById("root");check(rootCandidate,"server-root");const target:HTMLElement=rootCandidate;
const initialMarkup=target.innerHTML;
const events:string[]=[];
const recoverable:string[]=[];
const ledger={hostLoaderCalls:0,nativeBindings:0,nativeOpens:0,captures:0,adopts:0,invokes:0,subscriptions:0,detaches:0,closes:0,teardowns:0,ready:0};
let currentHost:HydrationBinding={kind:"pending"};
let setHost:((b:HydrationBinding)=>void)|null=null,committed=false;
let binding:ExchangeBinding|null=null,session:HydrationSession|null=null,stream:ChangeStream|null=null,port:HostPort|null=null;
let bank:Bank|null=null,effectWitness:null|{actual:ReturnType<typeof plain>;raw:Pin;hex:string;chunks:number;view:ProjectionSnapshot}=null, initDiagnostic:string|null=null;
function App(){
  const [state,setState]=useState<HydrationBinding>({kind:"pending"});
  useEffect(()=>{setHost=setState;committed=true;events.push("client-effect");return()=>{setHost=null;committed=false;events.push("client-cleanup");};},[]);
  return createElement(HydratedEditorSurface,{binding:state,editable:false,label:"Actual admitted document",
    onReady:()=>{ledger.ready++;events.push("dom-ready");},onMountError:code=>events.push("mount-error:"+code)});
}
const root=hydrateRoot(target,createElement(App),{onRecoverableError:e=>recoverable.push(e instanceof Error?e.message:String(e))});
const native=()=>[...target.querySelectorAll("[data-solace-dom-root]")];
const status=()=>target.querySelector("[data-solace-react-status]")?.getAttribute("data-solace-react-status")??null;
function supply(next:HydrationBinding){check(setHost&&committed,"committed-client");currentHost=next;setHost(next);}
function observation(){return {initialMarkup,markup:target.innerHTML,committed,status:status(),bindingKind:currentHost.kind,nativeCount:native().length,
  text:native()[0]?.textContent??null,editable:native()[0]?.getAttribute("contenteditable")??null,role:native()[0]?.getAttribute("role")??null,label:native()[0]?.getAttribute("aria-label")??null,
  ledger:{...ledger},events:events.slice(),recoverable:recoverable.slice(),initDiagnostic,sourceWitness:effectWitness,
  nativeLive:binding?ok(binding.liveDocumentCount(),"actual-live-count"):null,sessionState:session?.state??null,streamState:stream?.state??null};}
class HostPort implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>{
  readonly identity:BindingContext;
  private completion:SnapshotCompletion|null=null;
  private captured:ProjectionSnapshot|null=null;
  private closed=false;
  constructor(readonly owner:ExchangeBinding,readonly handle:DocumentHandle,readonly actual:DispatchContext,readonly fixture:Bank){
    this.identity={documentId:actual.documentId,lineageId:actual.stamp,revision:actual.revision};
  }
  async capture():Promise<BindingSnapshot<ProjectionSnapshot>>{
    check(!this.closed&&!this.completion&&ledger.captures===0,"one-owned-capture");
    const actual=ok<DispatchContext>(this.owner.readContext(this.handle),"actual-capture-context");sameContext(actual,this.actual);ledger.captures++;
    const start=this.owner.beginSnapshot(this.handle);check(start.kind==="started"&&start.context&&start.total===this.fixture.model.completeSPS1.bytes,"actual-snapshot-start");sameContext(start.context,actual);
    const owned=new Uint8Array(start.total);
    let index=0,offset=0;
    while(offset<start.total){const c=this.owner.readChunk(start.transfer,index);check(c.kind==="chunk"&&c.index===index&&c.total===start.total,"actual-snapshot-chunk");
      const length=Math.min(1048576,start.total-offset);check(c.bytes.length===length&&c.end===(offset+length===start.total),"actual-snapshot-chunk-extent");owned.set(c.bytes,offset);offset+=length;index++;}
    const end=this.owner.completeTransfer(start.transfer);check(end.kind==="complete"&&end.completion&&end.total===start.total,"actual-complete-snapshot");sameContext(end.context,actual);
    const bytes=await pin(owned);same(bytes,{bytes:this.fixture.model.completeSPS1.bytes,sha256:this.fixture.model.completeSPS1.sha256},"actual-snapshot-digest");check(fromHex(owned)===this.fixture.model.completeSPS1.hex,"actual-snapshot-exact-bytes");
    const decoded=decodeSnapshot(owned,actual);same(decoded,{rootChildIds:this.fixture.model.rootChildIds,blocks:this.fixture.model.blocks},"actual-decoded-model");
    this.completion=end.completion;this.captured=decoded;effectWitness={actual:plain(actual),raw:bytes,hex:fromHex(owned),chunks:index,view:decoded};
    events.push("native-capture-completed");return {context:this.identity,value:decoded};
  }
  adopt(installed:ChangeStream){
    check(this.completion&&this.captured&&installed.state==="ready"&&ledger.adopts===0,"actual-sdk-install-before-adopt");
    same(installed.context,this.identity,"installed-scope");same(installed.view,this.captured,"installed-view");
    const actual=ok<DispatchContext>(this.owner.adoptSnapshot(this.handle,this.completion),"actual-explicit-adoption");sameContext(actual,this.actual);
    this.completion=null;ledger.adopts++;events.push("native-adopt-after-sdk-install");
  }
  invoke(_request:BindingOperation<CommandBatch>):BindingCommandReply{ledger.invokes++;throw Error("unqualified-edit-not-entered");}
  subscribe(_deliver:(value:BindingDelivery<CompactDeliveryV1>)=>void){ledger.subscriptions++;let done=false;return()=>{check(!done,"host-detach-once");done=true;ledger.detaches++;events.push("host-detach");};}
  release(){check(!this.closed,"host-close-once");this.closed=true;check(this.owner.close(this.handle).kind==="closed","actual-host-close");ledger.closes++;events.push("native-close-by-host");}
}
async function initialize(mode:"positive"|"mismatch"){
  check(committed&&ledger.hostLoaderCalls===0&&!binding&&!session&&native().length===0,"host-initialize-once-after-hydration");
  ledger.hostLoaderCalls++;events.push("host-loader-enter");
  bank=JSON.parse(decoder.decode(await fetched("/bank.json"))) as Bank;
  const approved=JSON.parse(decoder.decode(await fetched("/approved.json",bank.proposedProducerReuse.actualApprovedRecord))) as Approval;
  check(approved.manifest.scope==="wasm007-explicit-exchange-v1"&&approved.manifest.abiRevision===5,"exact-ordinary-profile");
  const row=approved.manifest.artifacts.find(x=>x.kind==="js-wrapper");check(row&&row.path==="solace-bootstrap.mjs","installed-entry-role");
  const prefix=mode==="positive"?"/dist/":"/mismatch/dist/";
  const bytes=await fetched(prefix+row.path,{bytes:row.sizeBytes,sha256:row.sha256});
  const url=URL.createObjectURL(new Blob([bytes],{type:"text/javascript"}));
  let result:ExchangeInitialization;
  try {const module=await import(url) as {initializeExchange(o:ExchangeInitializationOptions):Promise<ExchangeInitialization>};
    check(typeof module.initializeExchange==="function"&&!("runSealedParityFixture" in module),"actual-installed-ordinary-entry");
    result=await module.initializeExchange({artifactBaseUrl:new URL(prefix,location.origin).href,approvedRecord:approved,requestedFamilies:approved.manifest.actualFamilies.slice()});
  } finally {URL.revokeObjectURL(url);}
  if(mode==="mismatch"){
    check(result.kind==="refused"&&result.diagnostic.code==="artifact-mismatch","typed-actual-mismatch");
    initDiagnostic=result.diagnostic.code;events.push("actual-artifact-mismatch-refused");supply({kind:"incompatible-binding"});return;
  }
  check(result.kind==="ready","actual-ordinary-ready");binding=result.binding;ledger.nativeBindings++;events.push("native-binding-ready");
  check(ok(binding.liveDocumentCount(),"before-open")===0,"native-live-before-open");
  const source=await fetched("/portable.json",bank.model.portableCanonical);
  const owner=binding,fixture=bank;
  const factory:BindingFactory<Uint8Array,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"react004-ordinary-abi5-readonly",
    open(request){check(ledger.nativeOpens===0&&request.kind==="open"&&request.input===source&&request.documentId==="doc-w","exact-host-open");
      const opened=owner.openKnownPortable(source);check(opened.kind==="opened","actual-native-open");ledger.nativeOpens++;events.push("native-open");
      const actual=ok<DispatchContext>(owner.readContext(opened.handle),"actual-open-context");same(plain(actual),fixture.model.context,"actual-open-context-fields");
      port=new HostPort(owner,opened.handle,actual,fixture);return port;}
  };
  session=await openSession(factory,{kind:"open",documentId:"doc-w",input:source});
  stream=await attachChanges(session);check(port&&stream.state==="ready","actual-sdk-checked-stream");(port as HostPort).adopt(stream);
  check(ok(owner.liveDocumentCount(),"after-open")===1,"one-actual-native-owner");events.push("host-supplies-checked-session");supply({kind:"ready",session});
}
function missing(){check(ledger.hostLoaderCalls===0&&native().length===0,"missing-no-authority");supply({kind:"missing-binding"});events.push("explicit-missing-binding");}
function unmount(){root.unmount();events.push("react-unmount");check(native().length===0,"react-only-owned-dom-cleanup");if(binding)check(ok(binding.liveDocumentCount(),"after-react-unmount")===1&&ledger.closes===0,"caller-retains-native-owner");}
async function closeHost(){check(binding&&session&&native().length===0&&ledger.closes===0,"explicit-host-close-only");await session.dispose();check(ledger.detaches===1&&Number(ledger.closes)===1&&ok(binding.liveDocumentCount(),"native-after-caller-close")===0,"actual-native-zero-before-teardown");
  check(binding.teardown().kind==="closed","native-teardown");ledger.teardowns++;events.push("native-teardown-by-host");check(ok(binding.liveDocumentCount(),"after-teardown")===0,"closed-facade-zero");}
Object.assign(window,{react004:{observation,initialize,missing,unmount,closeHost}});
