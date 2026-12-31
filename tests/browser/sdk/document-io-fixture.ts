// Test-only scoped ordinary ABI5 host. No product SDK binding dependency or
// second document mutation engine. Actual public entry admission is pending
// the serialized SDK registration; this isolated source is not runtime proof.
import {
  openSession, SDK_SESSION_CONTRACT, submitBatch, attachChanges, SDK_COMPACT_DELIVERY_VERSION,
  type BindingContext, type CommandBatch, type BindingCommandReply, type BindingDelivery, type BindingOperation,
  type ScopedSessionBinding, type BindingSnapshot, type ProjectionSnapshot, type CompactDeliveryV1,
  type ChangeStream, type CompactChangeSet, type BindingFactory,
} from "../../../packages/sdk/src/index.ts";
import { createDocumentIO, SDK_DOCUMENT_IO_VERSION, PortableImportRefusal,
  type DocumentIOAuthority, type PortableImportRequest, type PortableExportRequest,
  type PortablePreviewBindingReply, type PortableExportBindingReply, type PortableCancelBindingReply
} from "../../../packages/sdk/src/document-io.ts";
import type {
  ExchangeBinding, ExchangeInitializationOptions, ExchangeInitialization, DispatchContext, DocumentHandle,
  PortableTarget, SnapshotCompletion, TransferStarted, IssuedPatchResult, ExchangeTransfer,
} from "../../../crates/solace-wasm/browser/exchange.d.mts";
const TARGET = { format:"solace.document",formatVersion:1,encoding:"utf8-json" } as const;
const MAX_FIXTURE = 1048576;
const dec = new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}), enc = new TextEncoder();
type Pin = {bytes:number;sha256:string};
type Inputs = { initial:Pin; edited:Pin; unsupported:Pin; opaque:Pin; bank:Pin };
type Approval = { manifest:{scope:string;abiRevision:number;actualFamilies:string[];
  artifacts:{kind:string;path:string;sizeBytes:number;sha256:string}[]} };
type Frame = Pin & {hex:string};
type Bank = {
  identity:{documentId:string};
  Nplus:{projection:ProjectionSnapshot;oldText:string;newText:string;typedExpectedCompact:CompactChangeSet};
  wireExpectations:{frames:Record<string,Frame>};
  previousActualContrastExpectations:{badVersion:{expectedOriginalAbi5Summary:unknown};opaque:{expectedOriginalAbi5Summary:unknown}};
};
function check(condition: unknown, label: string): asserts condition {
  if (!condition) throw Error(label);
}
function normalized(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(normalized);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).sort(([a], [b]) =>
    a < b ? -1 : a > b ? 1 : 0).map(([k, x]) => [k, normalized(x)]));
  return value;
}
function same(a: unknown, b: unknown, label: string): void {
  check(JSON.stringify(normalized(a)) === JSON.stringify(normalized(b)), label);
}
function ok<T>(result: { kind: string; value?: T }, label: string): T {
  check(result.kind === "ok" && "value" in result, label);
  return result.value as T;
}
const hex = (raw: Uint8Array) => [...raw].map(x => x.toString(16).padStart(2, "0")).join("");
const sha = async (raw: Uint8Array<ArrayBuffer>) => hex(new Uint8Array(await crypto.subtle.digest("SHA-256", raw)));
const sameBytes = (a: Uint8Array, b: Uint8Array) => a.length === b.length && a.every((v, i) => v === b[i]);

async function fetched(path: string, pin: Pin): Promise<Uint8Array<ArrayBuffer>> {
  check(pin.bytes > 0 && pin.bytes <= MAX_FIXTURE, "fixture-input-bound");
  const response = await fetch(path, { cache: "no-store", credentials: "omit", redirect: "error" });
  check(response.ok && response.body, "fixture-input-fetch");
  const bytes = new Uint8Array(pin.bytes);
  const reader = response.body.getReader();
  let total = 0;
  try {
    for (;;) {
      const part = await reader.read();
      if (part.done) break;
      check(total + part.value.length <= bytes.length, "fixture-input-size");
      bytes.set(part.value, total); total += part.value.length;
    }
  } finally { reader.releaseLock(); }
  check(total === bytes.length && await sha(bytes) === pin.sha256, "fixture-input-digest");
  return bytes;
}
async function initialize(approved: Approval): Promise<ExchangeBinding> {
  const manifest = approved.manifest;
  check(manifest.scope === "wasm007-explicit-exchange-v1" && manifest.abiRevision === 5, "actual-ordinary-profile");
  const row = manifest.artifacts.find(r => r.kind === "js-wrapper");
  check(row && row.path === "solace-bootstrap.mjs", "wrapper-role");
  const code = await fetched("/dist/" + row.path, { bytes: row.sizeBytes, sha256: row.sha256 });
  const blob = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
  try {
    const module = await import(blob) as { initializeExchange(options: ExchangeInitializationOptions): Promise<ExchangeInitialization> };
    check(typeof module.initializeExchange === "function" && !("runSealedParityFixture" in module), "ordinary-families");
    const ready = await module.initializeExchange({ artifactBaseUrl: new URL("/dist/", location.origin).href,
      approvedRecord: approved, requestedFamilies: manifest.actualFamilies.slice() });
    check(ready.kind === "ready", "actual-initialize");
    return ready.binding;
  } finally { URL.revokeObjectURL(blob); }
}
function plainContext(c: DispatchContext) {
  return { stamp: c.stamp, documentId: c.documentId, schemaId: c.schemaId, schemaVersion: c.schemaVersion,
    validationProfile: c.validationProfile, segmentationProfile: c.segmentationProfile,
    baseRevision: c.baseRevision, revision: c.revision };
}
function sameContext(a: DispatchContext, b: DispatchContext, label: string) {
  check(a.lineage === b.lineage, label + "-lineage"); same(plainContext(a), plainContext(b), label);
}

class Writer {
  private parts: number[] = [];
  u8(n: number) { check(Number.isInteger(n) && n >= 0 && n <= 255, "wire-u8"); this.parts.push(n); }
  num(n: number, bytes: number) {
    check(Number.isSafeInteger(n) && n >= 0 && BigInt(n) < (1n << BigInt(bytes * 8)), "wire-unsigned");
    this.big(BigInt(n), bytes);
  }
  big(n: bigint, bytes: number) {
    for (let i = 0; i < bytes; i++) { this.u8(Number(n & 255n)); n >>= 8n; }
  }
  i64(n: number) { check(Number.isSafeInteger(n), "wire-i64"); this.big(BigInt.asUintN(64, BigInt(n)), 8); }
  raw(raw: Uint8Array) { for (const byte of raw) this.u8(byte); }
  string(s: string, lengthBytes: number) {
    const bytes = enc.encode(s);
    if (lengthBytes === 2) check(bytes.length > 0 && bytes.length <= 256, "wire-identity-bound");
    this.num(bytes.length, lengthBytes); this.raw(bytes);
  }
  result() { return new Uint8Array(this.parts); }
}
function u64String(w: Writer, value: string) {
  check(/^(?:0|[1-9][0-9]*)$/.test(value) && BigInt(value) < 1n << 64n, "actual-stamp-revision");
  w.big(BigInt(value), 8);
}

// One authored operation only; actual checked command input supplies every
// field. Independently authored SDP1 bytes are the assertion, not the input.
function encodeAppend(command: CommandBatch, actual: DispatchContext): Uint8Array<ArrayBuffer> {
  const body=new Writer();
  u64String(body,actual.stamp);body.string(command.context.documentId,2);
  body.string(actual.schemaId,2);body.num(actual.schemaVersion,4);
  body.string(actual.validationProfile,2);body.string(actual.segmentationProfile,2);u64String(body,command.context.revision);
  check(command.history.kind==="command"&&command.selection.kind==="unrequested"&&command.operations.length===1,"ordinary-command-profile");
  body.u8(0);body.u8(0);body.num(command.operations.length,2);
  const op=command.operations[0]!;check(op.kind==="replace-text","ordinary-command-kind");
  const data=new Writer();data.string(op.id,2);data.i64(op.startByte);data.i64(op.endByte);data.string(op.text,4);
  const bytes=data.result();body.u8(4);body.num(bytes.length,4);body.raw(bytes);
  const payload=body.result(),frame=new Writer();frame.raw(enc.encode("SDP1"));frame.num(1,2);frame.num(0,2);
  frame.num(payload.length+12,4);frame.raw(payload);return frame.result();
}

// Test-only complete known snapshot framing. Preserve actual text/marks and
// stable child/row order; never derive document changes or selection here.
function decodeSnapshot(raw:Uint8Array<ArrayBuffer>, actual:DispatchContext):ProjectionSnapshot {
  const source=new DataView(raw.buffer,raw.byteOffset,raw.byteLength);let at=0;
  const take=(n:number)=>{check(Number.isSafeInteger(n)&&n>=0&&at+n<=raw.length,"sps-extent");const old=at;at+=n;return old;};
  const u8=()=>source.getUint8(take(1)),u16=()=>source.getUint16(take(2),true),u32=()=>source.getUint32(take(4),true);
  const u64=()=>source.getBigUint64(take(8),true).toString(),str=(n:number)=>dec.decode(raw.subarray(take(n),at));
  const id=()=>{const n=u16();check(n>0&&n<=256,"sps-id");return str(n);};
  same([str(4),u16(),u16(),u32()],["SPS1",1,0,raw.length],"sps-frame");
  same([u64(),id(),id(),u32(),id(),id(),u64()],[actual.stamp,actual.documentId,actual.schemaId,actual.schemaVersion,
    actual.validationProfile,actual.segmentationProfile,actual.revision],"sps-context");
  const rootCount=u32();check(rootCount<=100000,"sps-root-count");const rootChildIds=Array.from({length:rootCount},id);
  const blockCount=u32();check(blockCount<=100000,"sps-block-count");const blocks:ProjectionSnapshot["blocks"][number][]=[];
  for(let i=0;i<blockCount;i++){
    const blockId=id(),tag=u8(),headingLevel=u8(),childCount=u32();check(tag<=2&&childCount<=100000,"sps-type-child-count");
    const childIds=Array.from({length:childCount},id),length=u32();check(length<=MAX_FIXTURE,"sps-text");
    const text=str(length),runCount=u32();check(runCount<=length,"sps-run-count");
    const markRuns=[];
    for(let j=0;j<runCount;j++){
      const startByte=u32(),endByte=u32(),bits=u8();check(bits>0&&bits<=3,"sps-run-bits");
      markRuns.push({startByte,endByte,marks:[...(bits&1?["bold"]:[]),...(bits&2?["emphasis"]:[])]});
    }
    if(tag===0)check(headingLevel===0&&length===0&&runCount===0,"sps-group");
    blocks.push({id:blockId,type:(["group","paragraph","heading"] as const)[tag]!,headingLevel,text,markRuns,
      properties:tag===2?[["level",headingLevel]]:[],childIds});
  }
  check(at===raw.length,"sps-complete");return {rootChildIds,blocks};
}
function receive(binding: ExchangeBinding, start: TransferStarted, actual: DispatchContext) {
  check(start.kind === "started" && start.context && start.total > 0 && start.total <= MAX_FIXTURE, "actual-transfer");
  sameContext(start.context, actual, "actual-transfer-scope");
  const owned = new Uint8Array(start.total);
  let offset = 0, index = 0;
  while (offset < start.total) {
    const chunk = binding.readChunk(start.transfer, index);
    check(chunk.kind === "chunk" && chunk.index === index && chunk.total === start.total, "actual-chunk");
    const length = Math.min(1048576, start.total - offset);
    check(chunk.bytes.length === length && chunk.end === (offset + length === start.total), "actual-chunk-extent");
    owned.set(chunk.bytes, offset); offset += length; index++;
  }
  const finish = binding.completeTransfer(start.transfer);
  check(finish.kind === "complete" && finish.total === start.total, "actual-transfer-complete");
  sameContext(finish.context, actual, "actual-transfer-complete-context");
  return { owned, completion: finish.completion, chunks: index };
}


async function exactFrame(raw:Uint8Array<ArrayBuffer>, pin:Frame, label:string) {
  check(raw.length===pin.bytes&&hex(raw)===pin.hex&&await sha(raw)===pin.sha256,label);
}
type Delivery=BindingDelivery<CompactDeliveryV1>;
type Ledger={snapshots:number;exports:number;previews:number;accepts:number;cancels:number;invokes:number;opens:number;closes:number;detaches:number;adoptions:number;carries:number};
type Captured={actual:DispatchContext;view:ProjectionSnapshot;completion:SnapshotCompletion;raw:Uint8Array<ArrayBuffer>};
type Issued={actual:IssuedPatchResult;context:BindingContext;raw:Uint8Array<ArrayBuffer>;compact:CompactChangeSet;command:Uint8Array<ArrayBuffer>};
const copyLedger=(l:Ledger)=>({...l});

class HostPort implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity:BindingContext;
  readonly token:DispatchContext["lineage"];
  private held:DispatchContext|null=null;
  private captureReceipt:Captured|null=null;
  private issued:Issued|null=null;
  private listener?: (event:Delivery)=>void;
  private closed=false;
  readonly captures:Captured[]=[];
  readonly patches:Issued[]=[];
  constructor(readonly binding:ExchangeBinding,readonly handle:DocumentHandle,actual:DispatchContext,
              readonly ledger:Ledger,readonly bank:Bank,readonly onClose:()=>void){
    this.token=actual.lineage;this.identity=this.context(actual);
  }
  context(actual:DispatchContext):BindingContext {
    check(actual.lineage===this.token&&actual.stamp!==""&&actual.documentId===this.bank.identity.documentId,"issued-live-lineage");
    return Object.freeze({documentId:actual.documentId,lineageId:actual.stamp,revision:actual.revision});
  }
  current():DispatchContext {
    check(!this.closed,"live-port");
    const actual=ok<DispatchContext>(this.binding.readContext(this.handle),"actual-current-context");
    this.context(actual);return actual;
  }
  async capture():Promise<BindingSnapshot<ProjectionSnapshot>>{
    check(!this.captureReceipt&&!this.issued,"no-unacknowledged-owner-result");
    const actual=this.current();this.ledger.snapshots++;
    const received=receive(this.binding,this.binding.beginSnapshot(this.handle),actual);
    check(received.completion!==null,"snapshot-completion");
    const view=decodeSnapshot(received.owned,actual);
    const key=actual.stamp==="1"?(actual.revision==="0"?"N0_stamp1_r0":"Nplus_stamp1_r1"):"Nplus_stamp2_r0";
    check((actual.stamp==="1"&&["0","1"].includes(actual.revision))||(actual.stamp==="2"&&actual.revision==="0"),"literal-snapshot-scope");
    await exactFrame(received.owned,this.bank.wireExpectations.frames[key]!,"actual-snapshot-frame");
    this.captureReceipt={actual,view,completion:received.completion,raw:received.owned};
    this.captures.push(this.captureReceipt);
    // Return complete private stage first. The fixture explicitly acknowledges
    // genuine completion only after the actual SDK stream has installed it.
    return {context:this.context(actual),value:view};
  }
  adopt(stream:ChangeStream):void{
    check(this.captureReceipt&&stream.state==="ready","capture-stage-ready");
    const receipt=this.captureReceipt;
    same(stream.context,this.context(receipt.actual),"sdk-capture-installed-context");
    same(stream.view,receipt.view,"sdk-capture-installed-view");
    const adopted=ok<DispatchContext>(this.binding.adoptSnapshot(this.handle,receipt.completion),"actual-adopt-after-sdk-install");
    sameContext(adopted,receipt.actual,"adopt-exact-capture");this.held=adopted;this.captureReceipt=null;this.ledger.adoptions++;
  }
  async invoke(request:BindingOperation<CommandBatch>):Promise<BindingCommandReply>{
    check(this.held&&!this.captureReceipt&&!this.issued,"direct-held-owner-context");
    const actual=this.current();sameContext(actual,this.held,"checked-current-owner");
    same(request.context,this.context(actual),"checked-call-context");
    same(request.command.context,request.context,"checked-command-context");
    const command=encodeAppend(request.command,actual);
    await exactFrame(command,this.bank.wireExpectations.frames.append_P1_stamp1_base0_SDP1!,"actual-command-bytes");
    this.ledger.invokes++;
    const result=this.binding.dispatch(this.handle,this.held.lineage,command);
    check(result.kind==="accepted"&&result.projection==="compact","actual-ordinary-compact");
    same(this.binding.checkPatchContinuity(this.held,result),{kind:"contiguous-to-stage"},"actual-patch-continuity");
    const raw=ok<Uint8Array>(this.binding.readPatchBytes(result),"actual-compact-bytes");
    const owned=new Uint8Array(raw);
    await exactFrame(owned,this.bank.wireExpectations.frames.append_P1_stamp1_base0_r1_SCP1_predicted!,"actual-compact-frame");
    const compact=ok(this.binding.readPatch(result),"actual-compact-decode");
    check(compact.kind==="changed","actual-change");
    const context=this.context(compact.context),changes:CompactChangeSet={rootListChanged:compact.rootListChanged,
      affectedIds:compact.affectedIds,records:compact.records,selection:compact.selection};
    same(changes,this.bank.Nplus.typedExpectedCompact,"actual-compact-records");
    same(compact.context.baseRevision,request.context.revision,"actual-transition-base");
    this.issued={actual:result,context,raw:owned,compact:changes,command};this.patches.push(this.issued);
    this.listener?.({context,value:{version:SDK_COMPACT_DELIVERY_VERSION,baseRevision:request.context.revision,changes}});
    return {kind:"changed",context,baseRevision:request.context.revision,changes};
  }
  carry(stream:ChangeStream):void {
    check(this.issued&&this.held&&stream.state==="ready","sdk-patch-stage-ready");
    same(stream.context,this.issued.context,"sdk-patch-installed-context");same(stream.view,this.bank.Nplus.projection,"sdk-patch-installed-view");
    const carried=ok<DispatchContext>(this.binding.carryPatchContext(this.held,this.issued.actual),"actual-carry-after-sdk-install");
    same(this.context(carried),stream.context,"actual-carried-context");
    this.held=carried;this.issued=null;this.ledger.carries++;
  }
  subscribe(deliver:(event:Delivery)=>void):()=>void { this.listener=deliver;return()=>{this.listener=undefined;this.ledger.detaches++;}; }
  release():void {
    check(!this.closed,"close-once");
    check(this.binding.close(this.handle).kind==="closed","actual-close");
    this.closed=true;this.ledger.closes++;this.onClose();
  }
}
class HostAuthority implements DocumentIOAuthority{
  readonly version=SDK_DOCUMENT_IO_VERSION;
  readonly seed=Object.freeze({});
  readonly ledger:Ledger={snapshots:0,exports:0,previews:0,accepts:0,cancels:0,invokes:0,opens:0,closes:0,detaches:0,adoptions:0,carries:0};
  readonly ports:HostPort[]=[];
  readonly live=new Map<string,HostPort>();
  readonly pending=new Set<object>();
  readonly previews:unknown[]=[];
  private seedUsed=false;
  readonly factory:BindingFactory<object,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"sdk007-ordinary-abi5",
    open:(request)=>{
      let opened;
      if(request.input===this.seed){
        check(!this.seedUsed,"seed-once");this.seedUsed=true;opened=this.binding.openKnownPortable(this.initial);
      }else{
        check(this.pending.delete(request.input),"genuine-staged-token");
        this.ledger.accepts++;opened=this.binding.acceptImport(request.input as ExchangeTransfer);
      }
      if(opened.kind==="refused")throw new PortableImportRefusal(opened.diagnostic);
      check(opened.kind==="opened","actual-open");
      try{
        const actual=ok<DispatchContext>(this.binding.readContext(opened.handle),"fresh-live-context");
        check(actual.documentId===request.documentId&&!this.live.has(actual.stamp),"fresh-factory-scope");
        const port=new HostPort(this.binding,opened.handle,actual,this.ledger,this.bank,()=>this.live.delete(actual.stamp));
        this.live.set(actual.stamp,port);this.ports.push(port);this.ledger.opens++;
        return port;
      }catch(error){check(this.binding.close(opened.handle).kind==="closed","failed-open-cleanup");throw error;}
    }
  };
  constructor(readonly binding:ExchangeBinding,readonly bank:Bank,readonly initial:Uint8Array<ArrayBuffer>){}
  exportPortable(request:PortableExportRequest):PortableExportBindingReply{
    const port=this.live.get(request.context.lineageId);check(port,"actual-export-port");
    const actual=port.current();same(port.context(actual),request.context,"actual-export-context");this.ledger.exports++;
    const start=this.binding.beginExport(port.handle,request.target);
    if(start.kind==="refused")return start;
    const received=receive(this.binding,start,actual);
    check(received.completion===null,"export-is-not-snapshot");
    return {kind:"exported",context:port.context(actual),target:request.target,bytes:received.owned};
  }
  previewImport(request:PortableImportRequest):PortablePreviewBindingReply {
    this.ledger.previews++;
    const start=this.binding.beginImport(request.target,request.bytes.length);
    if(start.kind==="refused")return start;
    check(start.kind==="started"&&start.total===request.bytes.length&&start.context===null,"actual-import-stage");
    let pushed=0,index=0;
    try{
      while(pushed<request.bytes.length){
        const bytes=request.bytes.slice(pushed,pushed+1048576);
        const reply=ok(this.binding.pushImportChunk(start.transfer,index++,bytes),"actual-upload");
        pushed+=bytes.length;same(reply,{received:pushed,total:request.bytes.length,end:pushed===request.bytes.length},"actual-upload-progress");
      }
      const result=this.binding.previewImport(start.transfer);
      if(result.kind==="refused")return result;
      check(result.kind==="previewed","actual-preview");
      this.previews.push(result.summary);
      if(result.pending){check(result.pending===start.transfer,"same-actual-staged-token");this.pending.add(result.pending);}
      return {kind:"previewed",assessment:result.summary,candidate:result.pending};
    }catch(error){this.binding.cancelTransfer(start.transfer);throw error;}
  }
  cancelImport(candidate:object):PortableCancelBindingReply{
    check(this.pending.delete(candidate),"genuine-cancel-token");this.ledger.cancels++;
    return this.binding.cancelTransfer(candidate as ExchangeTransfer);
  }
  liveCount():number {return ok<number>(this.binding.liveDocumentCount(),"actual-live-count");}
}

export async function runSdkDocumentIO({approvedRecord,inputs}:{approvedRecord:Approval;inputs:Inputs}){
  const seed=await fetched("/input/initial",inputs.initial),expected=await fetched("/input/edited",inputs.edited);
  const unsupported=await fetched("/input/unsupported",inputs.unsupported),opaque=await fetched("/input/opaque",inputs.opaque);
  const bank=JSON.parse(dec.decode(await fetched("/input/bank",inputs.bank))) as Bank;
  check(bank.identity.documentId.length>0,"independent-bank-identity");
  const initialProjection:ProjectionSnapshot={rootChildIds:bank.Nplus.projection.rootChildIds,
    blocks:bank.Nplus.projection.blocks.map(b=>b.id==="P1"?{...b,text:bank.Nplus.oldText}:b)};
  const binding=await initialize(approvedRecord),host=new HostAuthority(binding,bank,seed),io=createDocumentIO(host);
  const request=(bytes:Uint8Array)=>({documentId:bank.identity.documentId,target:TARGET,bytes});
  let tornDown=false;
  try{
    same(host.liveCount(),0,"initial-live");
    const original=await openSession(host.factory,{kind:"open",documentId:bank.identity.documentId,input:host.seed});
    const stream=await attachChanges(original),port=host.ports[0]!;
    same(stream.view,initialProjection,"actual-nested-initial");
    port.adopt(stream);const events:string[]=[];stream.subscribe(n=>{events.push(n.kind);});
    const beforeEdit=copyLedger(host.ledger),initialContext=stream.context!;
    const batch:CommandBatch={context:initialContext,history:{kind:"command"},selection:{kind:"unrequested"},
      operations:[{kind:"replace-text",id:"P1",startByte:10,endByte:10,text:"!"}]};
    const changed=await submitBatch(original,batch);check(changed.kind==="changed","actual-checked-edit");
    same(stream.view,bank.Nplus.projection,"actual-usdk-compact-model");port.carry(stream);
    const afterEdit=copyLedger(host.ledger);
    same(afterEdit,{...beforeEdit,invokes:beforeEdit.invokes+1,carries:beforeEdit.carries+1},"ordinary-no-full-capture-export-or-import");
    same(events,["snapshot","delta"],"one-visible-delta");
    const editContext=stream.context!;
    const captured=await io.captureSnapshot(stream,editContext);check(captured.kind==="captured","explicit-snapshot");
    same(captured.context,editContext,"snapshot-no-revision-advance");same(captured.view,bank.Nplus.projection,"explicit-snapshot-model");
    port.adopt(stream);
    const output=await io.exportPortable(stream,{context:editContext,target:TARGET});
    check(output.kind==="exported"&&sameBytes(output.bytes,expected),"actual-explicit-canonical-export");
    const afterExplicit=copyLedger(host.ledger),heldView=stream.view;
    const staged=await io.previewImport(request(output.bytes));check(staged.kind==="pending","actual-compatible-preview");
    same(host.liveCount(),1,"preview-no-admission");same(stream.view,heldView,"preview-old-view");
    check((await io.cancelImport(staged.pending)).kind==="canceled","actual-cancel-staged");
    same(await io.acceptImport(staged.pending),{kind:"host-refused",reason:"foreign-pending"},"consumed-cancel-token");
    const beforeNegative=copyLedger(host.ledger),unsupportedPin=await sha(unsupported),opaquePin=await sha(opaque);
    const bad=await io.previewImport(request(unsupported));check(bad.kind==="not-admitted","unsupported-no-pending");
    same(bad.report.assessment,bank.previousActualContrastExpectations.badVersion.expectedOriginalAbi5Summary,"actual-unsupported-assessment");
    same(bad.report.lossDisposition,"not-assessed","unsupported-not-loss");
    const preserved=await io.previewImport(request(opaque));check(preserved.kind==="not-admitted","opaque-no-editable-candidate");
    same(preserved.report.assessment,bank.previousActualContrastExpectations.opaque.expectedOriginalAbi5Summary,"actual-opaque-assessment");
    same(preserved.report.lossDisposition,"opaque-preserved-inspection-only","opaque-explicit-not-admit");
    check(stream.view===heldView,"negative-no-projection-reset");same(stream.context,editContext,"negative-unchanged-revision");
    same(await sha(unsupported),unsupportedPin,"unsupported-owned-source");same(await sha(opaque),opaquePin,"opaque-owned-source");
    same(host.liveCount(),1,"negative-no-open");same(host.ledger,{...beforeNegative,previews:beforeNegative.previews+2},"negative-no-other-authority");
    const again=await io.exportPortable(stream,{context:editContext,target:TARGET});
    check(again.kind==="exported"&&sameBytes(again.bytes,expected),"negative-unchanged-canonical");
    const afterNegative=copyLedger(host.ledger);
    await original.dispose();await original.dispose();same(host.liveCount(),0,"close-before-reopen");
    check(sameBytes(output.bytes,expected),"historical-owned-export-after-close");
    same(await io.exportPortable(stream,{context:editContext,target:TARGET}),{kind:"host-refused",reason:"disposed"},"disposed-no-export");
    const finalPreview=await io.previewImport(request(output.bytes));check(finalPreview.kind==="pending","independent-reopen-preview");
    const reopened=await io.acceptImport(finalPreview.pending);check(reopened.kind==="opened","actual-independent-open");
    same(reopened.session.state,"open-needs-snapshot","no-implicit-open-capture");same(host.liveCount(),1,"one-fresh-live");
    const fresh=await attachChanges(reopened.session),freshPort=host.ports[1]!;
    same(fresh.view,bank.Nplus.projection,"fresh-identities-marks-unicode");freshPort.adopt(fresh);
    const freshContext=fresh.context!;
    same([initialContext.lineageId,initialContext.revision,editContext.lineageId,editContext.revision,
      freshContext.lineageId,freshContext.revision],["1","0","1","1","2","0"],"actual-fresh-stamp-revision");
    check(port.token!==freshPort.token,"actual-distinct-lineage-token");
    const freshExport=await io.exportPortable(fresh,{context:freshContext,target:TARGET});
    check(freshExport.kind==="exported"&&sameBytes(freshExport.bytes,expected),"fresh-canonical-byte-equality");
    await reopened.session.dispose();await reopened.session.dispose();
    same(host.liveCount(),0,"fresh-close");check(binding.teardown().kind==="closed","actual-teardown");tornDown=true;
    return {initialContext,editContext,freshContext,distinctFreshLineage:true,beforeEdit,afterEdit,afterExplicit,beforeNegative,afterNegative,
      finalLedger:copyLedger(host.ledger),events,actualCompact:port.patches[0]!.compact,commandHex:hex(port.patches[0]!.command),
      compactHex:hex(port.patches[0]!.raw),snapshots:[...port.captures,...freshPort.captures].map(c=>({context:plainContext(c.actual),bytesHex:hex(c.raw)})),
      exportedHex:hex(output.bytes),afterNegativeHex:hex(again.bytes),freshExportHex:hex(freshExport.bytes),knownPreview:staged.report,
      unsupported:bad.report,opaque:preserved.report,liveAfterClose:0,sourcePreserved:true,oldProjectionUnchanged:true};
  }finally{
    if(!tornDown)binding.teardown();
  }
}
