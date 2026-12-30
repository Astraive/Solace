/**
 * Shared verification-only comparator of the actual sealed WASM-010 native
 * and emitted browser observations. Does not execute an editor, simulate
 * replay, reconstruct history, or substitute a portable projection.
 */
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,resolve} from "node:path";
import {compareTrace} from "../../../packages/test-kit/src/trace-assertions";
import {adoption,check,diagnostic,exactKeys,hexBytes,InvalidWitness,normalized,request,response,selection,snapshot} from "./wire";

import {admitTarget} from "./registry";

const maxReceipt=1024*1024;
const SCOPE="wasm010-sealed-parity-fixture-v1";
const ID="wasm010-core026-portable-history";
const DOC="doc-native-mixed";
const LIN="sealed-lineage-1";
const PROFILE="core-validation-v1";
const SEGMENTATION="uax29-17.0.0-default-egc";
const SCHEMA={id:"solace.review-core",version:1};
const oraclePath=new URL("./expected-v1.json",import.meta.url);
const fixturePath=new URL("../../fixtures/wasm/parity-v1/",import.meta.url);
const oracleRaw=readFileSync(oraclePath);
const oracle=JSON.parse(oracleRaw.toString("utf8"));
const hash=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");
const bytesEqual=(a:Uint8Array,b:Uint8Array)=>a.length===b.length&&a.every((v,i)=>v===b[i]);
// Strict JSON admission: reject duplicate keys and excessive depth BEFORE
// standard JSON.parse loses duplicate member information. This scanner is
// bounded by the receipt cap and only observes syntax; it is not a codec.
export function parseReceipt(raw:Uint8Array):unknown {
 check(raw.length>0&&raw.length<=maxReceipt,"receipt.extent");
 let source:string;
 try{source=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(raw)}catch{throw new InvalidWitness("receipt.utf8")}
 let at=0;
 const white=()=>{while(/[\t\r\n ]/.test(source[at]??"x"))at++};
 function string():string{
  white();check(source[at]==='"',"receipt.string");const start=at++;
  while(at<source.length){
   const c=source[at++];
   if(c==='"'){
    try{const s=JSON.parse(source.slice(start,at));check(typeof s==="string"&&s.isWellFormed(),"receipt.string");return s}catch{throw new InvalidWitness("receipt.string")}
   }
   if(c==="\\")at++;
  }
  throw new InvalidWitness("receipt.string");
 }
 function visit(depth:number){
  check(depth<=64,"receipt.depth");white();const c=source[at];
  if(c==='"'){string();return}
  if(c==="{"||c==="["){
   at++;const end=c==="{"?"}":"]";white();const keys=new Set<string>();
   if(source[at]===end){at++;return}
   while(true){
    if(c==="{"){
     const key=string();check(!keys.has(key),"receipt.duplicateKey");keys.add(key);
     white();check(source[at++]===":","receipt.colon");
    }
    visit(depth+1);white();const next=source[at++];
    if(next===end)return;
    check(next===",","receipt.separator");
   }
  }
  // Finite literal/number token; JSON.parse below verifies exact syntax.
  const start=at;
  while(at<source.length&&!/[\t\r\n ,}\]]/.test(source[at]!))at++;
  check(at>start,"receipt.literal");
 }
 visit(0);white();check(at===source.length,"receipt.trailing");
 try{return JSON.parse(source)}catch{throw new InvalidWitness("receipt.syntax")}
}
function equal(want:unknown,got:unknown,path:string):void{
 if(Object.is(want,got))return;
 if(Array.isArray(want)){
  check(Array.isArray(got),path);
  for(let i=0;i<Math.min(want.length,got.length);i++)equal(want[i],got[i],path+"["+i+"]");
  check(want.length===got.length,path+".length");return;
 }
 if(want!==null&&typeof want==="object"){
  const w=want as Record<string,unknown>;
  exactKeys(got,Object.keys(w),path);
  for(const k of Object.keys(w))equal(w[k],got[k],path+"."+k);
  return;
 }
 throw new InvalidWitness(path);
}
function pinnedBytes(url:URL,pin:{bytes:number;sha256:string}){
 const b=readFileSync(url);check(b.length===pin.bytes&&hash(b)===pin.sha256,"fixture.identity");return b;
}
function scope(ctx:any,rev:string,path:string,stamp="1"){
 equal({stamp,documentId:DOC,schema:SCHEMA,validationProfile:PROFILE,segmentationProfile:SEGMENTATION,revision:rev},ctx,path);
}
function qAnchor(e:any,rev:string){
 return {documentId:DOC,revision:rev,blockId:e.blockId,byteOffset:e.byteOffset,affinity:e.affinity};
}
function qSelection(s:any){
 const r=s.revision;
 if(s.kind==="absent")return {kind:s.kind,revision:r};
 if(s.kind==="unresolved"){
  check(s.affected.length===2&&s.affected.every((e:any)=>e.reason===s.affected[0].reason)&&s.surviving===null,"selection.knownUnresolved");
  return {kind:s.kind,revision:r,reason:s.affected[0].reason==="DeletedAncestor"?"deleted-ancestor":s.affected[0].reason,endpoints:s.affected.map((e:any)=>e.role)};
 }
 if(s.kind==="caret")return {kind:s.kind,anchor:qAnchor(s.anchor,r)};
 check(s.kind==="range","selection.kind");
 return {kind:s.kind,anchor:qAnchor(s.anchor,r),focus:qAnchor(s.focus,r),direction:s.direction,
  normalized:{start:qAnchor(s.normalized.start,r),end:qAnchor(s.normalized.end,r)}};
}
function qState(rows:any[],roots:string[],rev:string,sel:any,h:any){
 const blocks=Object.fromEntries(rows.map(({parent:_parent,...row})=>[row.id,row]));
 return {document:{documentId:DOC,lineageId:LIN,revision:rev,rootChildIds:roots,blocks},
  selection:qSelection(sel),
  history:{undoGroupIds:h.undo.map((x:any)=>"g-r"+x.firstRevision),redoGroupIds:h.redo.map((x:any)=>"g-r"+x.firstRevision),openTypingRun:null,barrier:null}};
}
function selectionFields(raw:any,rev:string,p:string){
 const s=selection(raw.selectionHex,rev,p+".selection");
 if(s.kind==="range"){
  const n=normalized(raw.normalizedHex,p+".normalized");equal(s.normalized,n,p+".normalized");
  // Actual observer emitted actual normalized_start/end. Retain those.
  return {...s,normalized:n};
 }
 check(raw.normalizedHex===null,p+".normalized");return s;
}
function targetState(raw:any,want:any,p:string,stamp="1"){
 exactKeys(raw,["snapshotHex","portableHex","selectionHex","normalizedHex","selectionRevision","revision","sameLineage","history","retired","projectionBytes","adoptionHex","historyQueue","outboundQueue"],p);
 equal(want.revision,raw.revision,p+".revision");equal(want.revision,raw.selectionRevision,p+".selectionRevision");
 check(raw.sameLineage===true,p+".sameLineage");
 const decoded=snapshot(raw.snapshotHex,p+".snapshot");
 scope(decoded.context,want.revision,p+".snapshot.context",stamp);
 equal(want.projectionBytes,decoded.projectionBytes,p+".snapshot.projectionBytes");
 equal(want.projectionBytes,raw.projectionBytes,p+".projectionBytes");
 const model=oracle.models[want.model];
 equal(model.rootChildIds,decoded.rootChildIds,p+".document.rootChildIds");
 equal(model.rows,decoded.rows,p+".document.rows");
 const portable=pinnedBytes(new URL(model.canonical.path,import.meta.url),model.canonical);
 const actualPortable=hexBytes(raw.portableHex,p+".portableHex");
 check(bytesEqual(portable,actualPortable),p+".portableHex");
 const selected=selectionFields(raw,want.revision,p+".selection");
 equal(want.selection,selected,p+".selection");
 const actualHistory=raw.history;
 const group=({id:_id,...x}:any)=>x;
 equal({...want.history,undo:want.history.undo.map(group),redo:want.history.redo.map(group),activeRun:null},actualHistory,p+".history");
 equal(want.retired,raw.retired,p+".retired");
 equal(want.queue,raw.historyQueue,p+".historyQueue");
 equal(want.outbound,raw.outboundQueue,p+".outboundQueue");
 const adopted=adoption(raw.adoptionHex,p+".adoption");
 scope(adopted.context,want.revision,p+".adoption.context",stamp);
 // Alias only after independently checking actual lineage/stamp and context.
 return {qa:qState(decoded.rows,decoded.rootChildIds,decoded.context.revision,selected,actualHistory),selected,decoded,actualPortable};
}
function expectedQState(want:any){
 const m=oracle.models[want.model];
 return qState(m.rows,m.rootChildIds,want.revision,want.selection,want.history);
}
function inputSel(s:any){
 const ep=(e:any)=>({blockId:e.blockId,unit:"utf8-byte",position:e.byteOffset,affinity:e.affinity});
 return s.kind==="caret"?{kind:"caret",anchor:ep(s.anchor)}:s.kind==="range"?{kind:"range",anchor:ep(s.anchor),focus:ep(s.focus)}:{kind:"absent"};
}
function observedAction(raw:any,want:any,id:string,p:string){
 const op=want.action;
 if(op.kind==="undo"||op.kind==="redo"){
  exactKeys(raw,["kind","baseRevision"],p);
  equal(op.kind,raw.kind,p+".kind");equal(op.baseRevision,raw.baseRevision,p+".baseRevision");
  return {kind:raw.kind,documentId:DOC,lineageId:LIN,baseRevision:raw.baseRevision};
 }
 exactKeys(raw,["kind","commandHex"],p);check(raw.kind==="dispatch",p+".kind");
 const pin=oracle.ownerInputs.find((x:any)=>x.path===id+".bin");check(pin,p+".inputPin");
 const submitted=hexBytes(raw.commandHex,p+".commandHex");
 check(bytesEqual(submitted,pinnedBytes(new URL(pin.path,fixturePath),pin)),p+".commandHex");
 const parsed=request(raw.commandHex,p+".command");
 scope(parsed.context,op.baseRevision,p+".context");
 equal(op.edits??[],parsed.edits,p+".edits");
 equal(inputSel(want.requestedSelection),parsed.selected,p+".requestedSelection");
 if(op.kind==="set-selection"){
  // Mapping the actual submitted range request into QA007's operation shape
  // only. The real resulting projection is compared separately in state and
  // SCP1. The sealed fixture is same-block ASCII with explicit endpoints.
  const s=parsed.selected;
  check(s.kind==="range"&&s.anchor&&s.focus,p+".selectionRange");
  const a=s.anchor,f=s.focus;check(a.blockId===f.blockId&&a.unit==="utf8-byte"&&f.unit==="utf8-byte",p+".selectionUnit");
  const end=(e:typeof a)=>({documentId:DOC,revision:parsed.context.revision,blockId:e.blockId,byteOffset:e.position,affinity:e.affinity});
  const anchor=end(a),focus=end(f);const direction=a.position>f.position?"backward":a.position<f.position?"forward":"collapsed";
  return {kind:"set-selection",documentId:DOC,lineageId:LIN,baseRevision:parsed.context.revision,selection:{kind:"range",anchor,focus,direction,normalized:{start:direction==="backward"?focus:anchor,end:direction==="backward"?anchor:focus}}};
 }
 return {kind:"transaction",documentId:DOC,lineageId:LIN,baseRevision:parsed.context.revision,intent:parsed.intent,edits:parsed.edits};
}
function expectedResult(want:any,before:any,after:any) {
 const expected=want.result;
 const events=expected.transitionKind==="ordinary"?[{kind:"document-changed",documentId:DOC,lineageId:LIN,baseRevision:before.revision,revision:after.revision,
   affectedBlockIds:expected.affectedBlockIds,rootListChanged:expected.rootListChanged,changeKinds:expected.changeKinds}]:[];
 return {kind:expected.kind,refusal:expected.refusal??null,acceptedEvents:events};
}
function observedResult(raw:any,want:any,before:any,after:any,p:string,afterState:any){
 exactKeys(raw,["kind","responseHex","selectionHex","normalizedHex","diagnostic","replay","revision","barrier","operationCounts"],p);
 const expected=want.result,kind=expected.transitionKind==="specialized-replay"?"replay":expected.kind==="selection-only"?"no-change":expected.kind;
 equal(kind,raw.kind,p+".kind");
 equal(expected.operationCounts??[],raw.operationCounts,p+".operationCounts");
 equal(after.revision,raw.revision,p+".revision");equal(null,raw.barrier,p+".barrier");
 if(kind==="rejected"){
  for(const key of ["responseHex","selectionHex","normalizedHex","replay"])equal(null,raw[key],p+"."+key);
  const d=diagnostic(raw.diagnostic,p+".refusal");
  equal(expected.refusal,d,p+".refusal");
  return {kind,refusal:d,acceptedEvents:[]};
 }
 equal(null,raw.diagnostic,p+".diagnostic");
 if(kind==="empty-history"){
  for(const key of ["responseHex","selectionHex","normalizedHex","replay"])equal(null,raw[key],p+"."+key);
  return {kind,refusal:null,acceptedEvents:[]};
 }
 const captured=selectionFields(raw,after.revision,p+".selection");
 equal(afterState.selected,captured,p+".selection");
 const actual=response(raw.responseHex,p+".response");
 scope(actual.context,before.revision,p+".response.context");
 equal(after.revision,actual.successor,p+".response.successor");
 if(kind==="replay"){
  check(actual.kind==="snapshot-required",p+".response.kind");
  equal("compact-mapping-unavailable",actual.cause,p+".response.cause");
  const replay={direction:expected.direction.toLowerCase(),transactionCount:expected.transactionCount,recordCount:expected.recordCount,
    affectedBlockIds:expected.affectedBlockIds,rootListChanged:expected.rootListChanged};
  equal(replay,raw.replay,p+".replay");
  // Actual SCR1 has no ordinary selection/records. Distinct actual restored
  // selection and exact adopted snapshot independently checked above.
  return null;
 }
 equal(null,raw.replay,p+".replay");check(actual.kind===kind,p+".response.kind");
 if(actual.kind==="snapshot-required")throw new InvalidWitness(p+".ordinary");
 equal(captured,actual.selection,p+".response.selection");
 if(kind==="no-change"){
  equal(false,actual.rootListChanged,p+".response.rootListChanged");equal([],actual.affectedBlockIds,p+".response.affectedBlockIds");equal([],actual.records,p+".response.records");
  return {kind:expected.kind==="selection-only"?"selection-only":"no-change",refusal:null,acceptedEvents:[]};
 }
 equal(expected.affectedBlockIds,actual.affectedBlockIds,p+".response.affectedBlockIds");
 equal(expected.rootListChanged,actual.rootListChanged,p+".response.rootListChanged");
 equal(expected.orderedCompactRecords,actual.records.map(x=>x.literal),p+".response.records");
 equal(expected.changeKinds,actual.records.map(x=>x.kind),p+".response.changeKinds");
 return {kind:"changed",refusal:null,acceptedEvents:[{kind:"document-changed",documentId:actual.context.documentId,lineageId:LIN,
  baseRevision:actual.context.revision,revision:actual.successor,affectedBlockIds:actual.affectedBlockIds,rootListChanged:actual.rootListChanged,changeKinds:actual.records.map(x=>x.kind)}]};
}
function exchange(raw:any,prior:unknown,p:string){
 const e=oracle.exchange;
 exactKeys(raw,["originalBefore","sourceHex","knownPreview","freshDistinctLineage","freshSelectionResponseHex","fresh","liveAfterImport","liveAfterCloseFresh","badTargetDiagnostic","badSourceHex","badPreview","badAcceptDiagnostic","originalAfter"],p);
 equal(prior,raw.originalBefore,p+".originalBefore");equal(prior,raw.originalAfter,p+".originalAfter");
 const portable=pinnedBytes(new URL(oracle.models.F.canonical.path,import.meta.url),oracle.models.F.canonical);
 check(bytesEqual(portable,hexBytes(raw.sourceHex,p+".sourceHex")),p+".sourceHex");
 equal(e.knownPreview,raw.knownPreview,p+".knownPreview");equal(true,raw.freshDistinctLineage,p+".freshDistinctLineage");
 const fresh=targetState(raw.fresh,e.fresh,p+".fresh","2");
 const n=response(raw.freshSelectionResponseHex,p+".freshSelectionResponse");
 scope(n.context,"0",p+".freshSelectionResponse.context","2");
 check(n.kind==="no-change",p+".freshSelectionResponse.kind");
 equal("0",n.successor,p+".freshSelectionResponse.successor");
 equal(fresh.selected,n.selection,p+".freshSelectionResponse.selection");
 equal(e.liveAfterImport,raw.liveAfterImport,p+".liveAfterImport");equal(e.liveAfterCloseFresh,raw.liveAfterCloseFresh,p+".liveAfterCloseFresh");
 equal(e.badTargetDiagnostic,raw.badTargetDiagnostic,p+".badTargetDiagnostic");
 check(bytesEqual(pinnedBytes(new URL(e.badSource.path,import.meta.url),e.badSource),hexBytes(raw.badSourceHex,p+".badSourceHex")),p+".badSourceHex");
 equal(e.badPreview,raw.badPreview,p+".badPreview");equal(e.badAcceptDiagnostic,raw.badAcceptDiagnostic,p+".badAcceptDiagnostic");
}
export type Audit={status:"Pass";steps:number;ordinary:number;specializedReplay:number;qa007Records:number;exchange:"Pass";segments:readonly {traceId:string;records:number}[];sha256:string}
 |{status:"Fail";stepId:string|null;stepIndex:number|null;field:string;matched:number};
export function audit(raw:Uint8Array,onSharedSegment?:(expected:unknown,observed:unknown)=>void):Audit {
 let matched=0;let stepId:string|null=null;let stepIndex:number|null=null;
 try{
  const parsed=parseReceipt(raw);
  exactKeys(parsed,["scope","fixtureId","fixtureRevision","steps","exchange"],"receipt");
  equal(SCOPE,parsed.scope,"scope");equal(ID,parsed.fixtureId,"fixtureId");equal(1,parsed.fixtureRevision,"fixtureRevision");
  check(Array.isArray(parsed.steps),"steps");
  const actualSteps=parsed.steps;
  // Inputs independently frozen before real execution, including seed,
  // initial marker and fresh import marker, must all remain exact.
  pinnedBytes(new URL(oracle.ownerInputManifest.path,fixturePath),oracle.ownerInputManifest);
  for(const pin of oracle.ownerInputs)pinnedBytes(new URL(pin.path,fixturePath),pin);
  const expectedRecords=new Map<string,unknown>(),actualRecords=new Map<string,unknown>();
  let previous:unknown=null;
  let ordinary=0,specializedReplay=0;
  for(const [i,want] of oracle.steps.entries()){
   stepId=want.id;stepIndex=i;
   check(i<actualSteps.length,"id.missing-step");
   const row=actualSteps[i];exactKeys(row,["id","action","before","result","after"],"row");
   equal(want.id,row.id,"id");
   const before=oracle.checkpoints[want.before],after=oracle.checkpoints[want.after];
   if(previous!==null)equal(previous,row.before,"before.continuity");
   const op=observedAction(row.action,want,want.id,"operation");
   equal(want.action,op,"operation");
   const a=targetState(row.before,before,"before");
   const b=targetState(row.after,after,"after");
   const result=observedResult(row.result,want,before,after,"result",b);
   if(want.result.transitionKind==="ordinary")ordinary++;
   if(want.result.transitionKind==="specialized-replay")specializedReplay++;
   if(result!==null){
    const expectedRec={id:want.id,operation:want.action,before:expectedQState(before),result:expectedResult(want,before,after),after:expectedQState(after)};
    const actualRec={id:row.id,operation:op,before:a.qa,result,after:b.qa};
    expectedRecords.set(want.id,expectedRec);actualRecords.set(want.id,actualRec);
   }
   previous=row.after;matched++;
  }
  stepId=null;stepIndex=null;
  check(actualSteps.length===oracle.steps.length,"steps.length");
  exchange(parsed.exchange,previous,"exchange");
  const segments=[];
  for(const segment of oracle.qa007Segments){
   const ident={traceVersion:1,traceId:segment.traceId,fixtureRevision:1,validationProfile:PROFILE,segmentationProfile:SEGMENTATION};
   const expected={...ident,steps:segment.stepIds.map((id:string)=>expectedRecords.get(id))};
   const observed={...ident,steps:segment.stepIds.map((id:string)=>actualRecords.get(id))};
   const comparison=compareTrace(expected,observed);
   if(comparison.status==="Fail"){
    stepId=comparison.mismatch.stepId;stepIndex=oracle.steps.findIndex((x:any)=>x.id===stepId);
    throw new InvalidWitness("qa007."+comparison.mismatch.field);
   }
   segments.push({traceId:segment.traceId,records:comparison.records.length});
   onSharedSegment?.(expected,observed);
  }
  const qa007Records=segments.reduce((n,x)=>n+x.records,0);
  equal(21,matched,"steps.length");equal(5,ordinary,"ordinary.count");equal(7,specializedReplay,"replay.count");equal(14,qa007Records,"qa007.count");
  return {status:"Pass",steps:matched,ordinary,specializedReplay,qa007Records,exchange:"Pass",segments,sha256:hash(raw)};
 }catch(error){
  return {status:"Fail",stepId,stepIndex,field:error instanceof InvalidWitness?error.field:"receipt.unavailable",matched};
 }
}
function browserBinding(receiptPath:string,browserPath:string,browser:Uint8Array){
 const raw=readFileSync(receiptPath);
 const r=parseReceipt(raw) as any;
 check(r?.schema==="solace.wasm010-parity-browser-run-receipt.v1"&&r.actualStatus==="Pass"&&
  r.comparisonStatus==="Pass scoped common observable fields"&&r.identityUnchanged===true&&r.browserExecuted===true&&
  r.sandboxActualArgsVerified===true&&r.browserVersion==="156.0.8078.159"&&r.playwrightVersion==="1.62.0"&&
  r.fixtureId===ID&&r.fixtureRevision===1,"browser.receipt");
 const sha=(v:unknown)=>typeof v==="string"&&/^[0-9a-f]{64}$/.test(v);
 const git=(v:unknown)=>typeof v==="string"&&/^[0-9a-f]{40}$/.test(v);
 check(git(r.sourceRevision)&&git(r.sourceTree)&&sha(r.cargoLockSha256)&&sha(r.bunLockSha256)&&sha(r.rustToolchainConfigSha256)&&sha(r.browserSha256),"browser.sourceIdentity");
 const sealed=r.artifactIdentities?.sealed,ordinary=r.artifactIdentities?.ordinary;
 check(sealed?.scope===SCOPE&&ordinary?.scope==="wasm007-explicit-exchange-v1"&&
  sealed.sealedExportDeclarations===true&&ordinary.sealedExportDeclarations===false&&sealed.buildPairId!==ordinary.buildPairId,
  "browser.distinctArtifactScopes");
 for(const a of [sealed,ordinary]){
  check(a.sourceRevision===r.sourceRevision&&a.sourceTree===r.sourceTree&&sha(a.manifestSha256)&&sha(a.buildPairId)&&sha(a.approvedRecordSha256)&&Array.isArray(a.artifacts)&&a.artifacts.length>0,"browser.artifactIdentity");
 }
 check(Array.isArray(sealed.cargoFlags)&&sealed.cargoFlags.includes("parity-verification")&&
  Array.isArray(ordinary.cargoFlags)&&!ordinary.cargoFlags.includes("parity-verification"),"browser.featureFlags");
 for(const mode of ["sealed","ordinary"]){
  const t=r.targets?.[mode];check(t?.actualStatus==="Pass scoped observed execution"&&t.observationPath===mode+"-actual-observation.json"&&
   t.allRequestsLocal===true&&t.pageErrorCount===0&&t.consoleCount===0&&sha(t.observationSha256),"browser.localExecution");
  const path=resolve(dirname(receiptPath),t.observationPath),bytes=readFileSync(path);
  check(bytes.length===t.observationBytes&&hash(bytes)===t.observationSha256,"browser.observationIdentity");
  if(mode==="sealed")check(resolve(browserPath)===path&&bytesEqual(browser,bytes),"browser.rawWitness");
 }
 equal(["initial-selection","insert-nested","select-backward","move-subtree","replace-and-format","failed-staged-duplicate","rejected-cycle","reject-stale","legal-noop"],r.matchedCommonSteps,"browser.commonSteps");
 return {receiptSha256:hash(raw),sourceRevision:r.sourceRevision,sourceTree:r.sourceTree,sealedPairId:sealed.buildPairId,ordinaryPairId:ordinary.buildPairId,commonSteps:r.matchedCommonSteps.length};
}
if(import.meta.main){
 const [nativePath,browserPath,browserReceiptPath,...rest]=Bun.argv.slice(2);
 check(nativePath&&rest.length===0,"usage");
 const admissions=[await admitTarget("rust-native-debug"),await admitTarget("rust-native-release")];
 const native=readFileSync(nativePath);const n=audit(native);
 if(!browserPath||!browserReceiptPath){
  console.log(JSON.stringify({scope:"native-only-companion-audit-not-paired",fixtureSha256:hash(oracleRaw),native:n,fixtureAdmissions:admissions,browser:"Not run",
    comparisonStatus:"Not run",reason:"exact-browser-observation-and-run-receipt-required"}));
  if(n.status!=="Pass"||browserPath)process.exitCode=1;
 }else{
  try{
   admissions.push(await admitTarget("sandboxed-chromium-wasm010-sealed-verification"));
   const browser=readFileSync(browserPath);const b=audit(browser);
   const binding=browserBinding(browserReceiptPath,browserPath,browser);
   const exactBoth=n.status==="Pass"&&b.status==="Pass"&&bytesEqual(native,browser);
   console.log(JSON.stringify({scope:"sealed-fixed-fixture-semantic-comparison-only",fixtureSha256:hash(oracleRaw),native:n,fixtureAdmissions:admissions,browser:b,browserBinding:binding,exactBoth,
    comparisonStatus:exactBoth?"Pass":"Fail",limitation:"Native execution source/receipt and browser producer/artifact/runtime independently reviewed separately. Not general or product history parity."}));
   if(!exactBoth)process.exitCode=1;
  }catch(error){
   console.log(JSON.stringify({scope:"sealed-fixed-fixture-semantic-comparison-only",fixtureSha256:hash(oracleRaw),native:n,fixtureAdmissions:admissions,browser:"Not run",
    comparisonStatus:"Not run",field:error instanceof InvalidWitness?error.field:"browser.receiptUnavailable"}));
   process.exitCode=1;
  }
 }
}
