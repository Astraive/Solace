// Scoped SDK-011 external consumer. Adapted test-only host transfer/codec
// framing from accepted SDK-004 and SDK-007 fixtures. No second mutation
// engine and no private entry. Both imports are local *installed* packages.
import { initializeHistory } from "solace-wasm-local-fixture";
import {
  openSession, SDK_SESSION_CONTRACT, submitBatch, attachChanges, SDK_COMPACT_DELIVERY_VERSION,
  SDK_LOCAL_HISTORY_VERSION, readLocalHistory, replayLocalHistory, endLocalTypingRun,
  type LocalHistoryCapability, type LocalHistoryRequest, type BindingLocalHistoryReply,
  type BindingContext, type CommandBatch, type BindingCommandReply, type BindingDelivery, type BindingOperation,
  type ScopedSessionBinding, type EditingSession, type BindingSnapshot, type ProjectionSnapshot, type CompactDeliveryV1,
  type ChangeStream, type CompactChangeSet, type BindingFactory,
} from "solace-sdk";
import { createDocumentIO, SDK_DOCUMENT_IO_VERSION, PortableImportRefusal,
  type DocumentIOAuthority, type PortableImportRequest, type PortableExportRequest,
  type PortablePreviewBindingReply, type PortableExportBindingReply, type PortableCancelBindingReply
} from "solace-sdk";
import type {
  HistoryBinding, DispatchContext, DocumentHandle,
  PortableTarget, SnapshotCompletion, TransferStarted, IssuedPatchResult, ExchangeTransfer,
} from "solace-wasm-local-fixture";
const TARGET = { format:"solace.document",formatVersion:1,encoding:"utf8-json" } as const;
const MAX_FIXTURE = 1048576;
const dec = new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}), enc = new TextEncoder();
type Pin = {bytes:number;sha256:string};
type Inputs = { seed:Pin; expected:Pin; command:Pin; compact:Pin; lateDuplicate:Pin; bank:Pin };
type Approval = { manifest:{scope:string;abiRevision:number;actualFamilies:string[];
  artifacts:{kind:string;path:string;sizeBytes:number;sha256:string}[]} };
type SnapshotKey = "A0"|"B1"|"A2"|"B3"|"B0Fresh";
type HexPin=Pin&{hex:string};
type HistoryWireRow={id:string;action:number;baseRevision:number;currentRevision:number;request:HexPin;response:HexPin;undoGroups:number;redoGroups:number;logicalBytes:number};
type Bank = {
  ordinaryPositive: {affectedBlockIds:string[]; rootListChanged:boolean; mappedSelection:unknown; orderedCompactRecords:string[]};
  lateDuplicate: {browserCoreDiagnostic:unknown};
  snapshots: Record<SnapshotKey, {SPS1:HexPin;stamp:string;revision:string}>;
  views:Record<"A"|"B",ProjectionSnapshot>;historyRows:HistoryWireRow[];
};
type TraceExpected={id:string;authority:BindingContext;held:BindingContext|null;heldModel:"A"|"B"|null;streamState:string;expected:unknown;ledger:Ledger;eventCounts:{original:number;fresh:number};historyWireRow?:string};
type CombinedBank={fixture:Bank;trace:TraceExpected[];expectedFinal:{ledger:Ledger;originalEvents:string[];freshEvents:string[];historyCalls:number;nativeLiveAfterClose:number}};
type KnownModel = {documentId:string; rootChildIds:string[]; blocks:{
  blockId:string; type:"group"|"paragraph"|"heading"; text?:string;
  properties:{level?:number}; childIds:string[]; markRuns?:ProjectionSnapshot["blocks"][number]["markRuns"]}[]};
type Expectation = { bank:Bank; documentId:string; initial:ProjectionSnapshot; edited:ProjectionSnapshot;
  positiveWire:Uint8Array<ArrayBuffer>; negativeWire:Uint8Array<ArrayBuffer>; compactWire:Uint8Array<ArrayBuffer> };
function expectedModel(raw:Uint8Array):{documentId:string;projection:ProjectionSnapshot}{
  // Only independent portable fixture is converted to expected row format;
  // live rows come exclusively from the actual snapshot and compact result.
  const m=JSON.parse(dec.decode(raw)) as KnownModel;
  return {documentId:m.documentId,projection:{rootChildIds:m.rootChildIds,blocks:m.blocks.map(b=>({
    id:b.blockId,type:b.type,headingLevel:b.properties.level??0,text:b.text??"",
    markRuns:b.markRuns??[],properties:b.type==="heading"?[["level",b.properties.level!]]:[],childIds:b.childIds
  }))}};
}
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
const finite=(e:unknown)=>e instanceof Error&&/^[a-z][a-z0-9-]{0,100}$/.test(e.message)?e.message:"unexpected-fixture-error";
let lastDiagnostic:unknown=null;
export function readRunDiagnostic(){return lastDiagnostic;}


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
async function initialize(approved: Approval): Promise<HistoryBinding> {
  const manifest=approved.manifest;
  check(manifest.scope==="wasm015-history-replay-v1"&&manifest.abiRevision===6&&manifest.actualFamilies.length===22,"ordinary-explicit-abi6-profile");
  // Browser import map points only to actual installed public entry. The
  // ordinary wrapper verifies actual approved manifest and generated bytes.
  const ready=await initializeHistory({artifactBaseUrl:new URL("/wasm/dist/",location.origin).href,
    approvedRecord:approved,requestedFamilies:manifest.actualFamilies.slice()});
  if(ready.kind!=="ready"){lastDiagnostic={stage:"initialize",kind:ready.kind,diagnostic:ready.diagnostic};throw Error("actual-initialize");}
  return ready.binding;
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

// Actual checked command data, not canned wire output.
function encodeTrace(command: CommandBatch, actual: DispatchContext): Uint8Array<ArrayBuffer> {
  const body = new Writer();
  u64String(body, actual.stamp);
  body.string(command.context.documentId, 2);
  body.string(actual.schemaId, 2); body.num(actual.schemaVersion, 4);
  body.string(actual.validationProfile, 2); body.string(actual.segmentationProfile, 2);
  u64String(body, command.context.revision);
  check(command.history.kind === "command", "trace-history-scope"); body.u8(0);
  check(command.selection.kind === "caret", "trace-selection-scope"); body.u8(1);
  const ep = command.selection.endpoint;
  body.string(ep.blockId, 2);
  body.u8({ "utf8-byte": 0, "utf16-code-unit": 1, "grapheme-ordinal": 2 }[ep.offset.unit]);
  body.i64(ep.offset.position); body.u8(ep.affinity === "after" ? 1 : 0);
  body.num(command.operations.length, 2);
  for (const op of command.operations) {
    const w = new Writer();
    let opcode: number;
    if (op.kind === "insert") {
      opcode = 1;
      w.u8(op.parent.kind === "root" ? 0 : 1);
      if (op.parent.kind === "block") w.string(op.parent.id, 2);
      w.num(op.index, 4); w.string(op.id, 2);
      w.u8(op.block.type === "group" ? 0 : op.block.type === "paragraph" ? 1 : 2);
      w.u8(op.block.type === "heading" ? op.block.level : 0);
      w.string(op.block.type === "group" ? "" : op.block.text, 4);
      const runs = op.block.type === "group" ? [] : op.block.markRuns;
      check(runs.length === 0, "trace-empty-insert-marks");
      w.num(runs.length, 4);
    } else {
      check(op.kind === "replace-text", "trace-operation-scope");
      opcode = 4;
      w.string(op.id, 2); w.i64(op.startByte); w.i64(op.endByte); w.string(op.text, 4);
    }
    const bytes = w.result(); body.u8(opcode); body.num(bytes.length, 4); body.raw(bytes);
  }
  const data = body.result(), frame = new Writer();
  frame.raw(enc.encode("SDP1")); frame.num(1, 2); frame.num(0, 2); frame.num(data.length + 12, 4); frame.raw(data);
  return frame.result();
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
function receive(binding: HistoryBinding, start: TransferStarted, actual: DispatchContext) {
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


async function exactFrame(raw:Uint8Array<ArrayBuffer>, pin:Pin, label:string) {
  check(raw.length===pin.bytes&&await sha(raw)===pin.sha256,label);
}
type Delivery=BindingDelivery<CompactDeliveryV1>;
type Ledger={snapshots:number;exports:number;previews:number;accepts:number;cancels:number;invokes:number;opens:number;closes:number;detaches:number;adoptions:number;carries:number;historyControls:number};
type Captured={actual:DispatchContext;view:ProjectionSnapshot;completion:SnapshotCompletion;raw:Uint8Array<ArrayBuffer>;key:SnapshotKey};
type HistoryObservation={id:string;action:LocalHistoryRequest["action"];actualOwnerContext:ReturnType<typeof plainContext>;responseContext:ReturnType<typeof plainContext>;expectedRequestWitnessHex:string;actualResponseHex:string};
type Issued={actual:IssuedPatchResult;context:BindingContext;raw:Uint8Array<ArrayBuffer>;compact:CompactChangeSet;command:Uint8Array<ArrayBuffer>};
const copyLedger=(l:Ledger)=>({...l});

class HostPort implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity:BindingContext;
  readonly localHistory:LocalHistoryCapability;
  readonly token:DispatchContext["lineage"];
  private held:DispatchContext|null=null;
  private captureReceipt:Captured|null=null;
  private issued:Issued|null=null;
  private listener?: (event:Delivery)=>void;
  private closed=false;
  readonly captures:Captured[]=[];
  readonly historyObservations:HistoryObservation[]=[];
  readonly patches:Issued[]=[];
  readonly commands:Uint8Array<ArrayBuffer>[]=[];
  failure:{stage:string;reason:string;actualKind?:string;diagnostic?:unknown}|null=null;
  constructor(readonly binding:HistoryBinding,readonly handle:DocumentHandle,actual:DispatchContext,
              readonly ledger:Ledger,readonly bank:Expectation,readonly onClose:()=>void){
    this.token=actual.lineage;this.identity=this.context(actual);
    this.localHistory=Object.freeze({version:SDK_LOCAL_HISTORY_VERSION,control:(request:LocalHistoryRequest)=>this.historyControl(request)});
  }
  context(actual:DispatchContext):BindingContext {
    check(actual.lineage===this.token&&actual.stamp!==""&&actual.documentId===this.bank.documentId,"issued-live-lineage");
    return Object.freeze({documentId:actual.documentId,lineageId:actual.stamp,revision:actual.revision});
  }
  current():DispatchContext {
    check(!this.closed,"live-port");
    const actual=ok<DispatchContext>(this.binding.readContext(this.handle),"actual-current-context");
    this.context(actual);return actual;
  }
  async capture():Promise<BindingSnapshot<ProjectionSnapshot>>{
    try{
    check(!this.captureReceipt&&!this.issued,"no-unacknowledged-owner-result");
    const actual=this.current();this.ledger.snapshots++;
    const received=receive(this.binding,this.binding.beginSnapshot(this.handle),actual);
    check(received.completion!==null,"snapshot-completion");
    const view=decodeSnapshot(received.owned,actual);
    const pairs=Object.entries(this.bank.bank.snapshots) as [SnapshotKey,Bank["snapshots"][SnapshotKey]][];
    const matches=pairs.filter(([,row])=>row.stamp===actual.stamp&&row.revision===actual.revision);
    check(matches.length===1,"literal-snapshot-scope");
    const [key,expected]=matches[0]!;
    await exactFrame(received.owned,expected.SPS1,"actual-snapshot-frame");
    same(hex(received.owned),expected.SPS1.hex,"actual-snapshot-literal");
    this.captureReceipt={actual,view,completion:received.completion,raw:received.owned,key};
    this.captures.push(this.captureReceipt);
    // Return complete private stage first. The fixture explicitly acknowledges
    // genuine completion only after the actual SDK stream has installed it.
    return {context:this.context(actual),value:view};
    }catch(e){this.failure={stage:"capture",reason:finite(e)};throw e;}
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
    try{
    check(this.held&&!this.captureReceipt&&!this.issued,"direct-held-owner-context");
    const actual=this.current();
    // An independently-read live context has current-as-base. The genuine
    // carried compact transition retains its previous base. Keep the opaque
    // issued lineage capability, and compare all other exact live fields.
    check(actual.lineage===this.held.lineage,"checked-current-owner-lineage");
    same(plainContext(actual),{...plainContext(this.held),baseRevision:this.held.revision},"checked-current-owner");
    same(request.context,this.context(actual),"checked-call-context");
    same(request.command.context,request.context,"checked-command-context");
    const command=encodeTrace(request.command,actual);
    const want=actual.revision==="0"?this.bank.positiveWire:this.bank.negativeWire;
    check(sameBytes(command,want),"actual-typed-wire-exact");
    this.commands.push(command);this.ledger.invokes++;
    const result=this.binding.dispatch(this.handle,this.held.lineage,command);
    if(result.kind==="refused"){
      sameContext(this.current(),actual,"actual-rejected-context-unchanged");
      same(result.diagnostic,this.bank.bank.lateDuplicate.browserCoreDiagnostic,"actual-duplicate-diagnostic");
      return {kind:"rejected",context:this.context(actual),baseRevision:request.context.revision,diagnostic:result.diagnostic};
    }
    check(result.kind==="accepted"&&result.projection==="compact","actual-ordinary-compact");
    same(this.binding.checkPatchContinuity(this.held,result),{kind:"contiguous-to-stage"},"actual-patch-continuity");
    const raw=ok<Uint8Array>(this.binding.readPatchBytes(result),"actual-compact-bytes");
    const owned=new Uint8Array(raw);
    check(sameBytes(owned,this.bank.compactWire),"actual-compact-frame");
    const compact=ok(this.binding.readPatch(result),"actual-compact-decode");
    check(compact.kind==="changed","actual-change");
    const context=this.context(compact.context),changes:CompactChangeSet={rootListChanged:compact.rootListChanged,
      affectedIds:compact.affectedIds,records:compact.records,selection:compact.selection};
    same(changes.affectedIds,this.bank.bank.ordinaryPositive.affectedBlockIds,"actual-affected-ids");
    same(changes.rootListChanged,this.bank.bank.ordinaryPositive.rootListChanged,"actual-root-list");
    same(changes.selection,{kind:"mapped-caret",endpoint:this.bank.bank.ordinaryPositive.mappedSelection},"actual-selection-marker");
    same(changes.records.map(r=>{check(r.kind==="Insert","actual-insert-record");return [
      "insert",r.parent,r.index,r.id,r.block.type,"-","-",r.block.text||"-","-"].join("|");}),
      this.bank.bank.ordinaryPositive.orderedCompactRecords,"actual-ordered-records");
    same(compact.context.baseRevision,request.context.revision,"actual-transition-base");
    const current=this.current();check(current.lineage===compact.context.lineage,"actual-successor-lineage");
    same(plainContext(current),{...plainContext(compact.context),baseRevision:compact.context.revision},"actual-current-successor");
    this.issued={actual:result,context,raw:owned,compact:changes,command};this.patches.push(this.issued);
    this.listener?.({context,value:{version:SDK_COMPACT_DELIVERY_VERSION,baseRevision:request.context.revision,changes}});
    return {kind:"changed",context,baseRevision:request.context.revision,changes};
    }catch(e){this.failure={stage:"invoke",reason:finite(e)};throw e;}
  }
  async historyControl(request:LocalHistoryRequest):Promise<BindingLocalHistoryReply>{
    try{
      check(this.held&&!this.captureReceipt&&!this.issued,"history-held-owner-context");
      const actual=this.current();
      check(actual.lineage===this.held.lineage,"history-live-owner-lineage");
      same(plainContext(actual),{...plainContext(this.held),baseRevision:this.held.revision},"history-live-owner");
      same(request.context,this.context(actual),"history-request-context");
      const row=this.bank.bank.historyRows[this.ledger.historyControls];
      check(row,"history-declared-count");
      const action={read:0,undo:1,redo:2,"end-typing-run":3}[request.action];
      same([row.action,String(row.baseRevision)],[action,actual.revision],"history-action-base");
      // Independent expected request witness from the actual admitted
      // context/action. We do not intercept the wrapper's native SHQ1 bytes.
      const payload=new Writer();u64String(payload,actual.stamp);
      payload.string(actual.documentId,2);payload.string(actual.schemaId,2);payload.num(actual.schemaVersion,4);
      payload.string(actual.validationProfile,2);payload.string(actual.segmentationProfile,2);
      u64String(payload,actual.revision);payload.u8(action);
      const body=payload.result(),frame=new Writer();
      frame.raw(enc.encode("SHQ1"));frame.num(1,2);frame.num(0,2);frame.num(body.length+12,4);frame.raw(body);
      const expectedRequestWitness=frame.result();
      await exactFrame(expectedRequestWitness,row.request,"history-request-witness");
      same(hex(expectedRequestWitness),row.request.hex,"history-request-literal");
      this.ledger.historyControls++;
      const result=request.action==="read"?this.binding.readHistoryState(this.handle,actual):
        request.action==="end-typing-run"?this.binding.endTypingRun(this.handle,this.held):
        this.binding.replayHistory(this.handle,this.held,request.action);
      if(result.kind==="not-committed"||result.kind==="outcome-uncertain"||result.kind==="refused"){
        this.failure={stage:"history-control",reason:"actual-native-history-nonpass",actualKind:result.kind,diagnostic:result.diagnostic};
        if(result.kind==="refused")return {kind:"rejected",context:null,baseRevision:request.context.revision,diagnostic:result.diagnostic};
        return {kind:result.kind,diagnostic:result.diagnostic};
      }
      const response=ok<Uint8Array>(this.binding.readHistoryBytes(result),"actual-history-response");
      const owned=new Uint8Array(response);
      await exactFrame(owned,row.response,"actual-history-response-pin");
      same(hex(owned),row.response.hex,"actual-history-response-literal");
      check(result.context.lineage===actual.lineage,"history-response-owner-lineage");
      same([result.context.baseRevision,result.context.revision],[String(row.baseRevision),String(row.currentRevision)],"history-transition-revisions");
      const current=this.current();
      check(current.lineage===result.context.lineage,"history-current-owner-lineage");
      same(plainContext(current),{...plainContext(result.context),baseRevision:result.context.revision},"history-current-transition");
      this.historyObservations.push({id:row.id,action:request.action,actualOwnerContext:plainContext(actual),
        responseContext:plainContext(result.context),expectedRequestWitnessHex:hex(expectedRequestWitness),actualResponseHex:hex(owned)});
      const context=this.context(result.context),baseRevision=result.context.baseRevision;
      if(result.kind==="restored"){
        // No fake compact, context carry or ordinary notice. The SDK
        // receives the actual authoritative replay and must fence its view.
        if(result.summary===null){check(result.replay===null&&result.selection===null,"history-fallback-shape");
          return {kind:"restored",direction:result.direction,projection:result.projection,context,baseRevision,summary:null,replay:null,selection:null};}
        check(result.replay!==null&&result.selection!==null,"actual-history-restored-metadata");
        return {kind:"restored",direction:result.direction,projection:result.projection,context,baseRevision,
          summary:result.summary,replay:result.replay,selection:result.selection};
      }
      if(result.kind==="empty-history")return {kind:"empty-history",direction:result.direction,context,baseRevision,summary:result.summary};
      if(result.kind==="history-state")return {kind:"history-state",context,baseRevision,summary:result.summary};
      return {kind:"typing-run-ended",context,baseRevision,summary:result.summary};
    }catch(e){this.failure={stage:"history-control",reason:finite(e)};throw e;}
  }
  carry(stream:ChangeStream):void {
    check(this.issued&&this.held&&stream.state==="ready","sdk-patch-stage-ready");
    same(stream.context,this.issued.context,"sdk-patch-installed-context");same(stream.view,this.bank.edited,"sdk-patch-installed-view");
    const carried=ok<DispatchContext>(this.binding.carryPatchContext(this.held,this.issued.actual),"actual-carry-after-sdk-install");
    sameContext(carried,this.issued.actual.context,"actual-carried-transition");
    same(this.context(carried),stream.context,"actual-carried-context");
    this.held=carried;this.issued=null;this.ledger.carries++;
  }
  subscribe(deliver:(event:Delivery)=>void):()=>void { this.listener=deliver;return()=>{this.listener=undefined;this.ledger.detaches++;}; }
  release():void {
    check(!this.closed,"close-once");
    this.closed=true; // claim before the actual outcome; never retry a refused/uncertain release
    check(this.binding.close(this.handle).kind==="closed","actual-close");
    this.ledger.closes++;this.onClose();
  }
}
class HostAuthority implements DocumentIOAuthority{
  readonly version=SDK_DOCUMENT_IO_VERSION;
  readonly seed=Object.freeze({});
  readonly ledger:Ledger={snapshots:0,exports:0,previews:0,accepts:0,cancels:0,invokes:0,opens:0,closes:0,detaches:0,adoptions:0,carries:0,historyControls:0};
  readonly ports:HostPort[]=[];
  readonly live=new Map<string,HostPort>();
  readonly pending=new Set<object>();
  readonly previews:unknown[]=[];
  private seedUsed=false;
  readonly factory:BindingFactory<object,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"sdk011-packed-ordinary-abi6",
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
  constructor(readonly binding:HistoryBinding,readonly bank:Expectation,readonly initial:Uint8Array<ArrayBuffer>){}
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


const caret={kind:"caret",endpoint:{blockId:"P1",offset:{unit:"utf8-byte",position:5},affinity:"after"}} as const;
const history={kind:"command"} as const;
// Actual observations are compared to an independently authored expected-only
// sequence. No expected reply is used to fabricate a live SDK result.
function noInputMetadata(v:unknown):unknown {
  if(Array.isArray(v))return v.map(noInputMetadata);
  if(v&&typeof v==="object"){
    const x=v as Record<string,unknown>;
    if(typeof x.bytes==="number"&&typeof x.sha256==="string")return {bytes:x.bytes,sha256:x.sha256};
    return Object.fromEntries(Object.entries(x).map(([key,value])=>[key,noInputMetadata(value)]));
  }
  return v;
}
const rawPin=async(bytes:Uint8Array<ArrayBuffer>)=>({bytes:bytes.length,sha256:await sha(bytes)});
export async function runPackedHeadless({approvedRecord,inputs}:{approvedRecord:Approval;inputs:Inputs}){
  const seed=await fetched("/input/seed",inputs.seed),expected=await fetched("/input/expected",inputs.expected);
  const positiveWire=await fetched("/input/command",inputs.command),negativeWire=await fetched("/input/lateDuplicate",inputs.lateDuplicate);
  const compactWire=await fetched("/input/compact",inputs.compact);
  const combined=JSON.parse(dec.decode(await fetched("/input/bank",inputs.bank))) as CombinedBank;
  const bank=combined.fixture;
  const a=expectedModel(seed),b=expectedModel(expected);same(a.documentId,b.documentId,"fixture-same-doc");
  same(a.projection,bank.views.A,"independent-initial-model");same(b.projection,bank.views.B,"independent-edited-model");
  const witness:Expectation={bank,documentId:a.documentId,initial:a.projection,edited:b.projection,positiveWire,negativeWire,compactWire};
  const binding=await initialize(approvedRecord),host=new HostAuthority(binding,witness,seed),io=createDocumentIO(host);
  let teardownAttempted=false;
  let failureRecord:{stage:string;reason:string;actualCalls:Ledger;ports:unknown;cleanup?:unknown}|null=null;
  const originalEvents:string[]=[],freshEvents:string[]=[],trace:unknown[]=[];
  let lastVerifiedAuthority:BindingContext|null=null,activePort:HostPort|null=null,activeStream:ChangeStream|null=null;
  let pendingState:string|null=null,lastStageObservation:unknown=null;
  const stage=async(id:string,observed:unknown,historyWireRow?:string)=>{
    const row=combined.trace[trace.length];check(row&&row.id===id,"trace-order-"+id);
    if(activePort)lastVerifiedAuthority=activePort.context(activePort.current());
    check(lastVerifiedAuthority,"trace-authority-"+id);
    const held=activeStream?.context??null,view=activeStream?.view??null;
    const model=view===null?null:JSON.stringify(normalized(view))===JSON.stringify(normalized(witness.initial))?"A":
       JSON.stringify(normalized(view))===JSON.stringify(normalized(witness.edited))?"B":"unknown";
    const state=activeStream?.state??pendingState;
    const eventCounts={original:originalEvents.length,fresh:freshEvents.length};
    lastStageObservation={id,authority:lastVerifiedAuthority,authoritySource:activePort?"actual-live-readback":"last-verified-closed-context",
      held,heldModel:model,streamState:state,result:observed,ledger:copyLedger(host.ledger),eventCounts,
      ...(historyWireRow?{historyWireRow}: {})};
    same({authority:lastVerifiedAuthority,held,heldModel:model,streamState:state,ledger:copyLedger(host.ledger),eventCounts},
      {authority:row.authority,held:row.held,heldModel:row.heldModel,streamState:row.streamState,ledger:row.ledger,eventCounts:row.eventCounts},"trace-state-"+id);
    same(noInputMetadata(observed),noInputMetadata(row.expected),"trace-result-"+id);
    same(historyWireRow??null,row.historyWireRow??null,"trace-history-wire-"+id);
    trace.push(lastStageObservation);lastStageObservation=null;
  };
  const recordCapture=async(id:string,key:SnapshotKey,view:"A"|"B")=>{
    check(activePort&&activeStream,"capture-stage");
    same(activePort.captures.at(-1)?.key,key,"actual-capture-role");
    same(activeStream.view,bank.views[view],"actual-capture-model");
    activePort.adopt(activeStream);
    await stage(id,{kind:"captured",snapshot:key,view,nativeAdoptAfterSdkInstall:true});
  };
  const actualHistory=async(id:string,action:LocalHistoryRequest["action"],session:EditingSession<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>,context:BindingContext)=>{
    check(activePort,"history-stage");
    const historyResult=action==="read"?await readLocalHistory(session,context):
       action==="end-typing-run"?await endLocalTypingRun(session,context):await replayLocalHistory(session,context,action);
    const actualRow=activePort.historyObservations.at(-1);
    await stage(id,historyResult,actualRow?.id);return historyResult;
  };
  try{
    same(host.liveCount(),0,"initial-live");
    const original=await openSession(host.factory,{kind:"open",documentId:a.documentId,input:host.seed});
    const stream=await attachChanges(original),port=host.ports[0]!;
    activePort=port;activeStream=stream;stream.subscribe(n=>{originalEvents.push(n.kind);});
    await recordCapture("load-A","A0","A");
    const initialContext=stream.context!;
    await actualHistory("initial-history","read",original,initialContext);
    await actualHistory("empty-undo-initial","undo",original,initialContext);
    await actualHistory("empty-redo-initial","redo",original,initialContext);
    const beforeEdit=copyLedger(host.ledger);
    const positive:CommandBatch={context:initialContext,history,selection:caret,operations:[
      {kind:"insert",parent:{kind:"block",id:"G1"},index:1,id:"G3",block:{type:"group"}},
      {kind:"insert",parent:{kind:"block",id:"G3"},index:0,id:"P3",block:{type:"paragraph",text:"solar ink",markRuns:[]}}]};
    const changed=await submitBatch(original,positive);check(changed.kind==="changed","actual-checked-insert");
    same(stream.view,witness.edited,"installed-actual-compact");port.carry(stream);
    same(host.ledger,{...beforeEdit,invokes:beforeEdit.invokes+1,carries:beforeEdit.carries+1},"ordinary-no-implicit-full-capture");
    await stage("ordinary-nested-edit",{kind:changed.kind,context:changed.context,baseRevision:changed.baseRevision,
      rawCommand:await rawPin(port.commands[0]!),rawCompact:await rawPin(port.patches[0]!.raw)});
    const editContext=stream.context!,heldView=stream.view;
    const stale=await submitBatch(original,positive);
    await stage("stale-ordinary",stale);
    const invalid:CommandBatch={context:editContext,history,selection:caret,operations:[
      {kind:"replace-text",id:"P3",startByte:0,endByte:5,text:"lunar"},
      {kind:"insert",parent:{kind:"block",id:"G1"},index:1,id:"P2",block:{type:"paragraph",text:"keep",markRuns:[]}}]};
    const rejected=await submitBatch(original,invalid);check(rejected.kind==="rejected","actual-core-refusal");
    check(stream.view===heldView&&stream.context===editContext,"actual-late-refusal-held-identity");
    await stage("late-duplicate",{...rejected,rawCommand:await rawPin(port.commands[1]!)});
    const unsupported=await submitBatch(original,{...invalid,operations:[{kind:"undo"}]} as unknown as CommandBatch);
    await stage("fake-undo-command",unsupported);
    check(stream.view===heldView&&stream.context===editContext,"unsupported-held-identity");
    // Explicit after-refusal verification is distinct from the ordinary edit.
    const capture=await io.captureSnapshot(stream,editContext);check(capture.kind==="captured","explicit-after-reject-snapshot");
    await recordCapture("explicit-B1-rollback-contrast","B1","B");
    const heldB=stream.context!,viewB=stream.view;
    await actualHistory("read-B1","read",original,heldB);
    const beforeUndo=copyLedger(host.ledger);
    const undone=await actualHistory("undo-B1-A2","undo",original,heldB);
    check(undone.kind==="restored"&&stream.context===heldB&&stream.view===viewB,"undo-old-held-identity");
    same(host.ledger,{...beforeUndo,historyControls:beforeUndo.historyControls+1},"undo-no-implicit-capture");
    await stage("fenced-new-current-read",await readLocalHistory(original,undone.context));
    await stage("fenced-old-held-replay",await replayLocalHistory(original,heldB,"undo"));
    await stream.recover();await recordCapture("explicit-A2-recovery","A2","A");
    const heldA=stream.context!,viewA=stream.view;
    await actualHistory("read-A2","read",original,heldA);
    await actualHistory("empty-undo-keeps-redo","undo",original,heldA);
    const beforeRedo=copyLedger(host.ledger);
    const redone=await actualHistory("redo-A2-B3","redo",original,heldA);
    check(redone.kind==="restored"&&stream.context===heldA&&stream.view===viewA,"redo-old-held-identity");
    same(host.ledger,{...beforeRedo,historyControls:beforeRedo.historyControls+1},"redo-no-implicit-capture");
    await stage("fenced-redo-new-current-read",await readLocalHistory(original,redone.context));
    await stage("fenced-redo-old-held-replay",await replayLocalHistory(original,heldA,"redo"));
    await stream.recover();await recordCapture("explicit-B3-recovery","B3","B");
    const b3=stream.context!;
    await actualHistory("read-B3","read",original,b3);
    await actualHistory("explicit-inactive-typing-boundary","end-typing-run",original,b3);
    await actualHistory("empty-redo-final","redo",original,b3);
    const output=await io.exportPortable(stream,{context:b3,target:TARGET});
    check(output.kind==="exported"&&sameBytes(output.bytes,expected),"actual-explicit-export-B");
    await stage("export-B3",{kind:output.kind,portable:await rawPin(new Uint8Array(output.bytes))});
    const originalDone=original.dispose();check(original.dispose()===originalDone,"original-cleanup-once");
    await originalDone;activePort=null;
    await stage("close-original",{kind:stream.state,nativeLiveCount:host.liveCount()});
    check(sameBytes(output.bytes,expected),"old-owned-copy-after-close");
    const staged=await io.previewImport({documentId:a.documentId,target:TARGET,bytes:output.bytes});
    check(staged.kind==="pending"&&host.liveCount()===0,"actual-compatible-import-preview");
    await stage("preview-fresh-known-portable",{kind:staged.kind,portable:await rawPin(new Uint8Array(output.bytes)),
      lossDisposition:staged.report.lossDisposition,coverage:staged.report.assessment.coverage,outcome:staged.report.assessment.outcome});
    const reopened=await io.acceptImport(staged.pending);check(reopened.kind==="opened","actual-fresh-import-open");
    const freshPort=host.ports[1]!;activePort=freshPort;activeStream=null;pendingState=reopened.session.state;
    check(freshPort.token!==port.token,"distinct-actual-lineage-token");
    // Expected semantic stage label is accepted; retain literal SDK kind
    // opened independently, not an invented acceptance result.
    const acceptedRawKind=reopened.kind;
    await stage("accept-fresh-no-implicit-snapshot",{kind:"accepted",context:reopened.session.openContext,distinctNativeLineage:freshPort.token!==port.token});
    const fresh=await attachChanges(reopened.session);activeStream=fresh;pendingState=null;fresh.subscribe(n=>{freshEvents.push(n.kind);});
    await recordCapture("explicit-fresh-B0","B0Fresh","B");
    const freshContext=fresh.context!;
    await actualHistory("read-fresh-empty","read",reopened.session,freshContext);
    const freshExport=await io.exportPortable(fresh,{context:freshContext,target:TARGET});
    check(freshExport.kind==="exported"&&sameBytes(freshExport.bytes,expected),"fresh-byte-exact-reexport");
    await stage("fresh-reexport-B",{kind:freshExport.kind,portable:await rawPin(new Uint8Array(freshExport.bytes))});
    const freshDone=reopened.session.dispose();check(reopened.session.dispose()===freshDone,"fresh-cleanup-once");await freshDone;activePort=null;
    await stage("close-fresh",{kind:fresh.state,nativeLiveCount:host.liveCount()});
    same(trace.length,combined.trace.length,"trace-complete");
    same(host.ledger,combined.expectedFinal.ledger,"actual-final-ledger");same(originalEvents,combined.expectedFinal.originalEvents,"original-events");
    same(freshEvents,combined.expectedFinal.freshEvents,"fresh-events");
    same(host.liveCount(),0,"final-live-zero");teardownAttempted=true;check(binding.teardown().kind==="closed","actual-teardown");
    return {trace,originalEvents,freshEvents,acceptedRawKind,finalLedger:copyLedger(host.ledger),distinctFreshLineage:true,
      compact:port.patches[0]!.compact,stale,rejected,unsupported,
      commandHex:hex(port.commands[0]!),negativeHex:hex(port.commands[1]!),compactHex:hex(port.patches[0]!.raw),
      historyRows:[...port.historyObservations,...freshPort.historyObservations],
      snapshots:[...port.captures,...freshPort.captures].map(c=>({key:c.key,context:plainContext(c.actual),bytesHex:hex(c.raw)})),
      exportedHex:hex(output.bytes),freshExportHex:hex(freshExport.bytes),preview:staged.report,
      liveAfterClose:0,sourcePreserved:true,undoRedo:{status:"Pass",undoRevision:undone.context.revision,redoRevision:redone.context.revision,
        priorHeldViewsRetained:true,explicitSnapshotRequired:true,actualTeardownClosed:true}};
  }catch(e){
    failureRecord={stage:"trace",reason:finite(e),actualCalls:copyLedger(host.ledger),ports:host.ports.map(p=>p.failure)};
    lastDiagnostic={...failureRecord,trace,lastStageObservation,originalEvents,freshEvents};throw e;
  }finally{
    if(!teardownAttempted){
      teardownAttempted=true;
      try{const live=binding.liveDocumentCount(),cleanup=binding.teardown();
        if(failureRecord)failureRecord.cleanup={teardown:cleanup.kind,liveBefore:live.kind==="ok"?live.value:null};}
      catch(e){if(failureRecord)failureRecord.cleanup={status:"Inconclusive",reason:finite(e)};}
      if(failureRecord)lastDiagnostic={...failureRecord,trace,lastStageObservation,originalEvents,freshEvents};
    }
  }
}
