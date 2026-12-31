import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { openSession, SDK_SESSION_CONTRACT, type BindingContext, type BindingFactory, type BindingOperation,
  type BindingSnapshot, type BindingDelivery, type ScopedSessionBinding, type EditingSession,
  attachChanges, SDK_COMPACT_DELIVERY_VERSION, submitBatch, type CommandBatch, type BindingCommandReply,
  type ProjectionSnapshot, type CompactDeliveryV1 } from "../src/index.ts";
import { createDocumentIO, SDK_DOCUMENT_IO_VERSION, PortableImportRefusal,
  type DocumentIOAuthority, type PortableExportRequest, type PortableImportRequest, type PortableAssessment,
  type PortablePreviewBindingReply, type PortableExportBindingReply, type PortableCancelBindingReply } from "../src/document-io.ts";

const root=new URL("../../../tests/fixtures/",import.meta.url);
const read=(name:string)=>new Uint8Array(readFileSync(new URL(name,root)));
const initial=read("codec/round-trip-v1/known/nested-canonical.json");
const unsupported=read("codec/round-trip-v1/known/unsupported-version-input.json");
const opaque=read("codec/import-preview-v1/qa-independent/opaque-nested-noncanonical-input.json");
const expectedEdited=()=>read("sdk/document-io-v1/nested-after-edit.json");
const documentId="qa-codec-roundtrip-nested";
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"} as const;
const identity={...target,schemaId:"solace.review-core",schemaVersion:1,validationProfile:"core-validation-v1",
  segmentationProfile:"uax29-17.0.0-default-egc",requiredFeatures:0,optionalFeatures:0} as const;
const ctx=(lineageId:string,revision:string):BindingContext=>({documentId,lineageId,revision});
const sameBytes=(a:Uint8Array,b:Uint8Array)=>a.length===b.length&&a.every((n,i)=>n===b[i]);
const sha=(a:Uint8Array)=>createHash("sha256").update(a).digest("hex");
const model:ProjectionSnapshot={rootChildIds:["G2","H1","G1"],blocks:[
  {id:"G2",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:["P3","G3"]},
  {id:"P3",type:"paragraph",headingLevel:0,text:"A\u200bB",markRuns:[{startByte:0,endByte:1,marks:["bold"]},{startByte:4,endByte:5,marks:["emphasis"]}],properties:[],childIds:[]},
  {id:"G3",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:["P2"]},
  {id:"P2",type:"paragraph",headingLevel:0,text:"e\u0301 👩‍💻",markRuns:[{startByte:0,endByte:3,marks:["emphasis"]},{startByte:4,endByte:15,marks:["bold","emphasis"]}],properties:[],childIds:[]},
  {id:"H1",type:"heading",headingLevel:2,text:"Résumé",markRuns:[{startByte:0,endByte:3,marks:["bold"]}],properties:[["level",2]],childIds:[]},
  {id:"G1",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:["P1"]},
  {id:"P1",type:"paragraph",headingLevel:0,text:'line\n"\\end',markRuns:[],properties:[],childIds:[]},
]};
const edited:ProjectionSnapshot={rootChildIds:model.rootChildIds,blocks:model.blocks.map(row=>row.id==="P1"?{...row,text:'line\n"\\end!'}:row)};
type PortSession=EditingSession<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Delivery=BindingDelivery<CompactDeliveryV1>;
const versionDiagnostic={code:"portable-rejected",class:"schema-mismatch",reason:"unsupported-format-version",profile:"portable-format-v1"} as const;
const lossDiagnostic={code:"preservation-required",class:"schema-mismatch",reason:"opaque-extension-preservation-required",profile:"portable-format-v1"} as const;
class Port implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>{
  readonly identity:BindingContext;
  context:BindingContext;
  model:ProjectionSnapshot;
  bytes:Uint8Array;
  captures=0;invokes=0;detaches=0;releases=0;
  listener?: (e:Delivery)=>void;
  constructor(lineage:string,bytes:Uint8Array){
    this.identity=this.context=ctx(lineage,"0");
    this.model=sameBytes(bytes,initial)?model:edited;this.bytes=bytes.slice();
  }
  capture():BindingSnapshot<ProjectionSnapshot>{this.captures++;return {context:this.context,value:this.model};}
  subscribe(receive:(e:Delivery)=>void){this.listener=receive;return()=>{this.detaches++;this.listener=undefined;};}
  release(){this.releases++;}
  command():CommandBatch{return {context:this.context,operations:[{kind:"replace-text",id:"P1",startByte:10,endByte:10,text:"!"}],
    history:{kind:"command"},selection:{kind:"unrequested"}};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply{
    expect(request.context).toEqual(this.context);expect(request.command).toEqual(this.command());
    if(this.context.revision!=="0"||!sameBytes(this.bytes,initial))throw Error("outside original recording bank");
    this.invokes++;const base=this.context.revision;this.context=ctx(this.context.lineageId,"1");this.model=edited;this.bytes=expectedEdited();
    const changes={rootListChanged:false,affectedIds:["P1"],records:[{kind:"TextSplice" as const,id:"P1",startByte:10,endByte:10,insertedText:"!",markAdjustments:[]}],
      selection:{kind:"unrequested" as const}};
    this.listener?.({context:this.context,value:{version:SDK_COMPACT_DELIVERY_VERSION,baseRevision:base,changes}});
    return {kind:"changed",context:this.context,baseRevision:base,changes};
  }
}
function assessment(size:number,patch:Partial<PortableAssessment>={}):PortableAssessment{return {
  outcome:"validated-compatible",coverage:"complete",sourceByteLength:size,digestStatus:"not-computed",
  findingCount:0,diagnostic:null,identity,reportLimit:null,hostAdmission:"known-pending",...patch};}
class Recording implements DocumentIOAuthority{
  readonly version=SDK_DOCUMENT_IO_VERSION;
  readonly seed=Object.freeze({});
  readonly opened:Port[]=[];
  readonly staged=new Map<object,Uint8Array>();
  previews=0;exports=0;accepts=0;cancels=0;
  previewHook?: (request:PortableImportRequest)=>PortablePreviewBindingReply|Promise<PortablePreviewBindingReply>;
  exportHook?: (request:PortableExportRequest)=>PortableExportBindingReply|Promise<PortableExportBindingReply>;
  acceptRefusal=false;
  cancelRefusal=false;
  readonly factory:BindingFactory<object,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"sdk007-recording",open:(request)=>{
      let bytes:Uint8Array;
      if(request.input===this.seed){bytes=initial;}
      else{
        const staged=this.staged.get(request.input);
        if(!staged)throw Error("invalid recording candidate");
        this.staged.delete(request.input);this.accepts++;
        if(this.acceptRefusal)throw new PortableImportRefusal(versionDiagnostic);
        bytes=staged;
      }
      expect(request.documentId).toBe(documentId);
      const port=new Port("recording-lineage-"+(this.opened.length+1),bytes);this.opened.push(port);return port;
    }
  };
  previewImport(request:PortableImportRequest):PortablePreviewBindingReply|Promise<PortablePreviewBindingReply>{
    this.previews++;
    if(this.previewHook)return this.previewHook(request);
    expect(request.target).toEqual(target);
    if(sameBytes(request.bytes,unsupported))return {kind:"previewed",assessment:assessment(request.bytes.length,{
      outcome:"rejected-unsupported",coverage:"partial",findingCount:1,hostAdmission:"not-admitted",identity:null,diagnostic:versionDiagnostic}),candidate:null};
    if(sameBytes(request.bytes,opaque))return {kind:"previewed",assessment:assessment(request.bytes.length,{
      outcome:"inspection-only-preserved",hostAdmission:"preservation-required",findingCount:3,
      identity:{...identity,optionalFeatures:3},diagnostic:null}),candidate:null};
    if(!sameBytes(request.bytes,initial)&&!sameBytes(request.bytes,expectedEdited()))throw Error("outside original recording bank");
    const token=Object.freeze({});this.staged.set(token,request.bytes.slice());
    return {kind:"previewed",assessment:assessment(request.bytes.length),candidate:token};
  }
  exportPortable(request:PortableExportRequest):PortableExportBindingReply|Promise<PortableExportBindingReply>{
    this.exports++;
    if(this.exportHook)return this.exportHook(request);
    const port=this.opened.find(p=>p.context.lineageId===request.context.lineageId)!;
    expect(request.context).toEqual(port.context);expect(request.target).toEqual(target);
    return {kind:"exported",context:port.context,target,bytes:port.bytes};
  }
  cancelImport(candidate:object):PortableCancelBindingReply{
    this.cancels++;
    if(this.cancelRefusal)return {kind:"refused",diagnostic:lossDiagnostic};
    expect(this.staged.delete(candidate)).toBe(true);return {kind:"canceled"};
  }
}
const importRequest=(bytes:Uint8Array)=>({documentId,target,bytes});
async function setup(){
  const authority=new Recording();const io=createDocumentIO(authority);
  const session=await openSession(authority.factory,{kind:"open",documentId,input:authority.seed});
  const stream=await attachChanges(session);const port=authority.opened[0]!;
  const events:string[]=[];stream.subscribe(e=>events.push(e.kind));
  return {authority,io,session,stream,port,events};
}
test("ordinary compact edit never captures a full view; explicit snapshot and separate portable export close and reopen exact nested identities",async()=>{
  const {authority,io,session,stream,port,events}=await setup();
  expect(sha(initial)).toBe("bf8d724a09515237e2d87ad18aee693f583cc64e4b4147a17ed12ab9a23270d7");
  expect(stream.view).toEqual(model);expect(port.captures).toBe(1);
  const bank=JSON.parse(readFileSync(new URL("sdk/document-io-v1/independent-expectation-v1.json",root),"utf8"));
  expect(sha(expectedEdited())).toBe(bank.Nplus.sha256);expect(edited).toEqual(bank.Nplus.projection);
  const changed=await submitBatch(session,port.command());expect(changed.kind).toBe("changed");
  expect(stream.context).toEqual(ctx("recording-lineage-1","1"));expect(stream.view).toEqual(edited);
  expect(port.captures).toBe(1);expect(port.invokes).toBe(1);expect(events).toEqual(["snapshot","delta"]);
  const captured=await io.captureSnapshot(stream,port.context);expect(captured.kind).toBe("captured");
  if(captured.kind!=="captured")throw Error("recorded capture");
  expect(captured.context).toEqual(port.context);expect(captured.view).toBe(stream.view!);
  expect(Object.isFrozen(captured.view)).toBe(true);expect(port.captures).toBe(2);expect(events).toEqual(["snapshot","delta","snapshot"]);
  const exported=await io.exportPortable(stream,{context:port.context,target});
  if(exported.kind!=="exported")throw Error("recorded export");
  expect(exported.bytes).toEqual(expectedEdited());expect(exported.bytes).not.toBe(port.bytes);
  expect(port.captures).toBe(2);expect(authority.exports).toBe(1);
  await session.dispose();expect(port.detaches).toBe(1);expect(port.releases).toBe(1);
  const prepared=await io.previewImport(importRequest(exported.bytes));
  if(prepared.kind!=="pending")throw Error("recorded pending");
  expect(prepared.report.lossDisposition).toBe("none");expect(prepared.report.assessment.outcome).toBe("validated-compatible");
  expect(authority.opened).toHaveLength(1);expect(authority.accepts).toBe(0);
  exported.bytes[0]=0; // caller-owned output and preview are independent
  const reopened=await io.acceptImport(prepared.pending);
  if(reopened.kind!=="opened")throw Error("recorded imported open");
  expect(reopened.session.state).toBe("open-needs-snapshot");expect(authority.accepts).toBe(1);
  expect(reopened.session.openContext).toEqual(ctx("recording-lineage-2","0"));
  const reopenedStream=await attachChanges(reopened.session);
  expect(reopenedStream.view).toEqual(edited);expect(reopenedStream.view).not.toBe(captured.view);
  expect(authority.opened[1]!.captures).toBe(1);expect(authority.opened[1]!.invokes).toBe(0);
  expect(await io.acceptImport(prepared.pending)).toEqual({kind:"host-refused",reason:"foreign-pending"});
  await reopened.session.dispose();expect(authority.opened[1]!.releases).toBe(1);expect(authority.opened[1]!.detaches).toBe(1);
  expect(captured.view).toEqual(edited);
});
test("unsupported version and opaque inspection preserve explicit report without opening or altering active session",async()=>{
  const {authority,io,session,stream,port,events}=await setup();const old=stream.view,context=stream.context;
  const refused=await io.previewImport(importRequest(unsupported));
  expect(refused).toEqual({kind:"not-admitted",report:{assessment:assessment(unsupported.length,{
    outcome:"rejected-unsupported",coverage:"partial",findingCount:1,hostAdmission:"not-admitted",identity:null,diagnostic:versionDiagnostic}),lossDisposition:"not-assessed"}});
  const preservation=await io.previewImport(importRequest(opaque));
  expect(preservation).toEqual({kind:"not-admitted",report:{assessment:assessment(opaque.length,{
    outcome:"inspection-only-preserved",hostAdmission:"preservation-required",findingCount:3,
    identity:{...identity,optionalFeatures:3},diagnostic:null}),lossDisposition:"opaque-preserved-inspection-only"}});
  expect(authority.opened).toHaveLength(1);expect(authority.staged.size).toBe(0);expect(authority.accepts).toBe(0);
  expect(stream.view).toBe(old);expect(stream.context).toBe(context);expect(session.state).toBe("ready");expect(events).toEqual(["snapshot"]);
  expect(port.captures).toBe(1);expect(port.invokes).toBe(0);expect(port.releases).toBe(0);await session.dispose();
});
test("one pending admission is opaque and cancel consumes it once; other live session remains untouched",async()=>{
  const {authority,io,session,stream,port}=await setup();const prior=stream.view;
  const result=await io.previewImport(importRequest(initial));if(result.kind!=="pending")throw Error("pending");
  expect(Object.keys(result.pending)).toEqual([]);expect(Object.isFrozen(result.pending)).toBe(true);
  expect(await io.previewImport(importRequest(initial))).toEqual({kind:"host-refused",reason:"busy"});
  expect(await io.acceptImport({} as typeof result.pending)).toEqual({kind:"host-refused",reason:"foreign-pending"});
  expect(await io.cancelImport(result.pending)).toEqual({kind:"canceled"});
  expect(await io.cancelImport(result.pending)).toEqual({kind:"host-refused",reason:"foreign-pending"});
  expect(await io.acceptImport(result.pending)).toEqual({kind:"host-refused",reason:"foreign-pending"});
  expect(authority.previews).toBe(1);expect(authority.cancels).toBe(1);expect(authority.opened).toHaveLength(1);expect(authority.staged.size).toBe(0);
  expect(stream.view).toBe(prior);expect(port.releases).toBe(0);await session.dispose();
});
test("wrong scope or stale revision refuses before authority, same-revision fresh view invalidates in-flight export",async()=>{
  const {authority,io,session,stream,port}=await setup();
  expect(await io.exportPortable(stream,{context:ctx("wrong","0"),target})).toEqual({kind:"host-refused",reason:"scope-mismatch"});
  expect(await io.exportPortable(stream,{context:ctx(port.context.lineageId,"old"),target})).toEqual({kind:"host-refused",reason:"wrong-revision"});
  expect(await io.captureSnapshot(stream,ctx(port.context.lineageId,"old"))).toEqual({kind:"host-refused",reason:"wrong-revision"});expect(port.captures).toBe(1);
  expect(authority.exports).toBe(0);
  let resolve!:(x:PortableExportBindingReply)=>void;
  authority.exportHook=()=>new Promise(r=>{resolve=r;});
  const before=stream.view;
  const pending=io.exportPortable(stream,{context:port.context,target});
  await stream.recover();expect(stream.context).toEqual(port.context);expect(stream.view).not.toBe(before);
  resolve({kind:"exported",context:port.context,target,bytes:initial});
  expect(await pending).toEqual({kind:"host-refused",reason:"stale-result"});expect(authority.exports).toBe(1);
  expect(port.captures).toBe(2);expect(port.invokes).toBe(0);
  await session.dispose();
});
test("preview rejects malformed candidate/assessment without releasing guessed authority and fences subsequent operations",async()=>{
  const {authority,io,session,stream,port}=await setup();const old=stream.view;
  authority.previewHook=request=>({kind:"previewed",assessment:assessment(request.bytes.length,{
    coverage:"partial",findingCount:1}),candidate:Object.freeze({})});
  expect(await io.previewImport(importRequest(initial))).toEqual({kind:"host-refused",reason:"binding-outcome-uncertain"});
  expect(await io.previewImport(importRequest(initial))).toEqual({kind:"host-refused",reason:"binding-outcome-uncertain"});
  expect(await io.exportPortable(stream,{context:port.context,target})).toEqual({kind:"host-refused",reason:"binding-outcome-uncertain"});
  expect(authority.previews).toBe(1);expect(authority.cancels).toBe(0);expect(authority.exports).toBe(0);expect(authority.opened).toHaveLength(1);
  expect(stream.view).toBe(old);expect(session.state).toBe("ready");await session.dispose();
});
test("definite staged open refusal consumes one token without mutating old stream; a later genuine preview can open",async()=>{
  const {authority,io,session,stream,port}=await setup();const old=stream.view;authority.acceptRefusal=true;
  const a=await io.previewImport(importRequest(initial));if(a.kind!=="pending")throw Error("pending");
  expect(await io.acceptImport(a.pending)).toEqual({kind:"refused",diagnostic:versionDiagnostic});
  expect(authority.accepts).toBe(1);expect(authority.staged.size).toBe(0);expect(authority.opened).toHaveLength(1);
  expect(stream.view).toBe(old);expect(port.releases).toBe(0);
  authority.acceptRefusal=false;
  const b=await io.previewImport(importRequest(initial));if(b.kind!=="pending")throw Error("pending");
  const newSession=await io.acceptImport(b.pending);if(newSession.kind!=="opened")throw Error("open");
  expect(newSession.session.openContext.lineageId).not.toBe(session.openContext.lineageId);
  expect(authority.opened).toHaveLength(2);expect(stream.view).toBe(old);
  await newSession.session.dispose();await session.dispose();
});
test("staged preview uses owned caller bytes before await and a refused cleanup cannot retry uncertain token",async()=>{
  const {authority,io,session,stream}=await setup();const old=stream.view;
  let resolve!:(x:PortablePreviewBindingReply)=>void,owned:Uint8Array|undefined;
  const source=initial.slice(),candidate=Object.freeze({});
  authority.previewHook=request=>{owned=request.bytes;return new Promise(r=>{resolve=r;});};
  const pending=io.previewImport(importRequest(source));source[0]=0;
  expect(owned).toEqual(initial);expect(owned).not.toBe(source);
  resolve({kind:"previewed",assessment:assessment(initial.length),candidate});const preview=await pending;
  if(preview.kind!=="pending")throw Error("pending");
  authority.cancelRefusal=true;
  expect(await io.cancelImport(preview.pending)).toEqual({kind:"refused",diagnostic:lossDiagnostic});
  expect(await io.cancelImport(preview.pending)).toEqual({kind:"host-refused",reason:"binding-outcome-uncertain"});
  expect(authority.cancels).toBe(1);expect(stream.view).toBe(old);await session.dispose();
});
test("malformed typed-array shadow and wrong transfer target refuse before authority",async()=>{
  const {authority,io,session,stream,port}=await setup();
  const shadow=initial.slice();Object.defineProperty(shadow,"byteLength",{value:1});
  expect(await io.previewImport(importRequest(shadow))).toEqual({kind:"host-refused",reason:"invalid-envelope"});
  expect(await io.previewImport({...importRequest(initial),target:{...target,formatVersion:2} as unknown as typeof target})).toEqual({kind:"host-refused",reason:"invalid-envelope"});
  expect(await io.exportPortable(stream,{context:port.context,target:{...target,formatVersion:2} as unknown as typeof target})).toEqual({kind:"host-refused",reason:"invalid-envelope"});
  expect(authority.previews).toBe(0);expect(authority.exports).toBe(0);await session.dispose();
});
test("changed adapter identity during preview fences returned token instead of publishing or guessing cancellation",async()=>{
  const {authority,io,session,stream}=await setup();const old=stream.view;
  let resolve!:(value:PortablePreviewBindingReply)=>void;
  authority.previewHook=()=>new Promise(r=>{resolve=r;});
  const pending=io.previewImport(importRequest(initial));
  Object.defineProperty(authority,"exportPortable",{value:()=>{throw Error("replacement must not run");}});
  resolve({kind:"previewed",assessment:assessment(initial.length),candidate:Object.freeze({})});
  expect(await pending).toEqual({kind:"host-refused",reason:"binding-outcome-uncertain"});
  expect(await io.previewImport(importRequest(initial))).toEqual({kind:"host-refused",reason:"binding-outcome-uncertain"});
  expect(authority.previews).toBe(1);expect(authority.cancels).toBe(0);expect(authority.opened).toHaveLength(1);expect(stream.view).toBe(old);
  await session.dispose();
});
test("adapter drift during actual admitted open closes only the new precise session, never its existing live peer",async()=>{
  const authority=new Recording(),originalOpen=authority.factory.open;
  let finish!:(value:Port)=>void;let create! : ()=>Port;
  Object.defineProperty(authority.factory,"open",{value:(request:Parameters<typeof originalOpen>[0])=>{
    if(request.input===authority.seed)return originalOpen(request);
    create=()=>originalOpen(request) as Port;
    return new Promise<Port>(r=>{finish=r;});
  }});
  const io=createDocumentIO(authority);
  const session=await openSession(authority.factory,{kind:"open",documentId,input:authority.seed});
  const stream=await attachChanges(session);const old=stream.view;
  const staged=await io.previewImport(importRequest(initial));if(staged.kind!=="pending")throw Error("pending");
  const opening=io.acceptImport(staged.pending);
  Object.defineProperty(authority,"exportPortable",{value:()=>{throw Error("replacement must not run");}});
  finish(create());
  expect(await opening).toEqual({kind:"host-refused",reason:"binding-outcome-uncertain"});
  expect(authority.opened).toHaveLength(2);expect(authority.opened[1]!.releases).toBe(1);expect(authority.opened[1]!.detaches).toBe(1);
  expect(authority.opened[0]!.releases).toBe(0);expect(authority.opened[0]!.detaches).toBe(0);
  expect(stream.view).toBe(old);expect(session.state).toBe("ready");await session.dispose();
});
test("accepted ordinary edit during independent recording export fences stale bytes without any full capture",async()=>{
  const {authority,io,session,stream,port}=await setup();
  let resolve!:(x:PortableExportBindingReply)=>void;
  authority.exportHook=()=>new Promise(r=>{resolve=r;});const original=port.context;
  const pending=io.exportPortable(stream,{context:original,target});
  expect((await submitBatch(session,port.command())).kind).toBe("changed");expect(port.captures).toBe(1);
  resolve({kind:"exported",context:original,target,bytes:initial});
  expect(await pending).toEqual({kind:"host-refused",reason:"stale-result"});
  expect(stream.view).toEqual(edited);expect(port.invokes).toBe(1);expect(port.captures).toBe(1);
  await session.dispose();
});
test("a contradictory inspection-only envelope cannot certify preserved opaque content",async()=>{
  const {authority,io,session,stream}=await setup();const old=stream.view;
  const validOpaque=assessment(opaque.length,{outcome:"inspection-only-preserved",hostAdmission:"preservation-required",
    findingCount:3,identity:{...identity,optionalFeatures:3}});
  const inconsistent:PortableAssessment[]=[
    {...validOpaque,diagnostic:lossDiagnostic},
    {...validOpaque,identity:null},
    {...validOpaque,identity:{...identity,optionalFeatures:0}},
    {...validOpaque,identity:{...identity,optionalFeatures:3,requiredFeatures:1}},
    {...validOpaque,identity:{...identity,optionalFeatures:3,formatVersion:2}},
    {...validOpaque,findingCount:0},
  ];
  for(const report of inconsistent){
    authority.previewHook=()=>({kind:"previewed",assessment:report,candidate:null});
    expect(await io.previewImport(importRequest(opaque))).toEqual({kind:"not-admitted",report:{assessment:report,lossDisposition:"not-assessed"}});
  }
  expect(authority.previews).toBe(inconsistent.length);expect(authority.opened).toHaveLength(1);expect(authority.accepts).toBe(0);
  expect(stream.view).toBe(old);await session.dispose();
});
