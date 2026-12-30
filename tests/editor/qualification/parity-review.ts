/**
 * QA-008 independent two-case review of actual observations from the owning
 * WASM-010 fixture. No runner, editor, history stack, reducer or fake target.
 * Full upstream and fresh fixed-fixture comparison remain separately tracked.
 */
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {compareTrace,type TraceDefinition,type TraceRecord} from "../../../packages/test-kit/src/trace-assertions";
import {audit,parseReceipt} from "../wasm010-parity/compare";
import {admitTarget} from "../wasm010-parity/registry";
import {check,diagnostic,hexBytes,InvalidWitness,normalized,response,selection} from "../wasm010-parity/wire";

const IDS=["replace-and-format","failed-staged-duplicate"] as const;
const bytes=(b:Uint8Array)=>({bytes:b.length,sha256:createHash("sha256").update(b).digest("hex")});
const digest=(v:unknown)=>bytes(new TextEncoder().encode(JSON.stringify(v)));
const read=(p:string)=>readFileSync(p);
function same(a:unknown,b:unknown):boolean{
 if(Object.is(a,b))return true;
 if(Array.isArray(a))return Array.isArray(b)&&a.length===b.length&&a.every((v,i)=>same(v,b[i]));
 if(a===null||b===null||typeof a!=="object"||typeof b!=="object"||Array.isArray(b))return false;
 const x=a as Record<string,unknown>,y=b as Record<string,unknown>;
 const keys=Object.keys(x);return keys.length===Object.keys(y).length&&keys.every(k=>Object.hasOwn(y,k)&&same(x[k],y[k]));
}
const eq=(a:unknown,b:unknown,p:string)=>check(same(a,b),p);
const pick=(d:TraceDefinition,id:string):TraceDefinition=>{
 const steps=d.steps.filter(s=>s.id===id);check(steps.length===1,"selected-step");
 return {...d,traceId:"qa008-selected-"+id,steps};
};
function selected(raw:Uint8Array){
 const captured:{expected:TraceDefinition;observed:TraceDefinition}[]=[];
 const r=audit(raw,(expected,observed)=>captured.push({expected:expected as TraceDefinition,observed:observed as TraceDefinition}));
 check(r.status==="Pass"&&r.steps===21&&r.qa007Records===14&&r.specializedReplay===7&&r.exchange==="Pass","actual-sealed-companion");
 const initial=captured.find(x=>x.expected.traceId==="wasm010-core026-initial");check(initial,"initial-subtrace");
 const comparisons=IDS.map(id=>{
  const expected=pick(initial.expected,id),observed=pick(initial.observed,id),result=compareTrace(expected,observed);
  check(result.status==="Pass"&&result.records.length===1,"selected-shared-comparator");
  const actual=result.records[0]!;return {id,expected,observed,actual};
 });
 const parsed=parseReceipt(raw) as any;
 const details=IDS.map(id=>{
  const row=parsed.steps.find((s:any)=>s.id===id);check(row,"actual-raw-selected");
  const fullSelection=(state:any)=>{
   const actual=selection(state.selectionHex,state.selectionRevision,"actual-selected-endpoints");
   if(actual.kind==="range")return {...actual,normalized:normalized(state.normalizedHex,"actual-normalized-endpoints")};
   return actual;
  };
  const compact=row.result.responseHex===null?null:response(row.result.responseHex,"actual-selected-response");
  return {id,baseRevision:row.before.revision,successor:row.after.revision,action:bytes(hexBytes(row.action.commandHex,"actual-command")),
   beforeSPS1:bytes(hexBytes(row.before.snapshotHex,"actual-snapshot")),
   afterSPS1:bytes(hexBytes(row.after.snapshotHex,"actual-snapshot")),
   beforeCanonical:bytes(hexBytes(row.before.portableHex,"actual-export")),
   afterCanonical:bytes(hexBytes(row.after.portableHex,"actual-export")),
   compactResponse:row.result.responseHex===null?null:bytes(hexBytes(row.result.responseHex,"actual-response")),
   actualSelectionBefore:fullSelection(row.before),actualSelectionAfter:fullSelection(row.after),
   actualCompactRecords:compact&&compact.kind!=="snapshot-required"?compact.records:null,
   operationCounts:row.result.operationCounts,actualHistoryBefore:row.before.history,actualHistoryAfter:row.after.history,
   actualHistoryQueueBefore:row.before.historyQueue,actualHistoryQueueAfter:row.after.historyQueue,
   actualOutboundQueueBefore:row.before.outboundQueue,actualOutboundQueueAfter:row.after.outboundQueue,
   actualRetiredBefore:row.before.retired,actualRetiredAfter:row.after.retired,
   rawStateUnchanged:JSON.stringify(row.before)===JSON.stringify(row.after),diagnostic:row.result.diagnostic};
 });
 return {parsed,comparisons,details,audit:r};
}
type Selected=ReturnType<typeof selected>;
function jointReceipt(raw:Uint8Array,receiptRaw:Uint8Array,paired:Uint8Array){
 const p=parseReceipt(paired) as any;
 const receipt=parseReceipt(receiptRaw) as any;
 check(receipt?.actualStatus==="Pass"&&receipt.browserExecuted===true&&receipt.sandboxActualArgsVerified===true&&receipt.identityUnchanged===true,"browser-runtime-actual");
 const target=receipt.targets?.sealed;
 check(target?.actualStatus==="Pass scoped observed execution"&&target.allRequestsLocal===true&&target.pageErrorCount===0&&target.consoleCount===0,"browser-sealed-actual");
 eq(bytes(raw),{bytes:target.observationBytes,sha256:target.observationSha256},"browser-raw-identity");
 eq(bytes(receiptRaw).sha256,p.browserBinding?.receiptSha256,"browser-run-receipt-identity");
 eq(receipt.sourceRevision,p.browserBinding.sourceRevision,"browser-source");
 eq(receipt.sourceTree,p.browserBinding.sourceTree,"browser-tree");
 eq(receipt.artifactIdentities?.sealed?.buildPairId,p.browserBinding.sealedPairId,"sealed-artifact-pair");
 eq(receipt.artifactIdentities?.ordinary?.buildPairId,p.browserBinding.ordinaryPairId,"ordinary-artifact-pair");
 check(typeof p.browserBinding.sealedPairId==="string"&&typeof p.browserBinding.ordinaryPairId==="string"&&p.browserBinding.sealedPairId!==p.browserBinding.ordinaryPairId,"distinct-artifact-pairs");
 return {receipt,p};
}
function checkPairedSemantic(p:any,browser:Uint8Array,native:Uint8Array){
 check(p?.comparisonStatus==="Pass"&&p.exactBoth===true&&p.native?.status==="Pass"&&p.browser?.status==="Pass","actual-paired-semantic-discrepancy");
 eq(bytes(browser).sha256,p.browser.sha256,"browser-compared-raw");
 eq(bytes(native).sha256,p.native.sha256,"native-compared-raw");
}
function ordinaryReview(raw:Uint8Array,receipt:any,sealed:Selected){
 const ordinary=parseReceipt(raw) as any;
 check(ordinary.scope==="wasm007-explicit-exchange-v1"&&ordinary.fixtureId==="wasm010-core026-portable-history"&&
  ordinary.fixtureRevision===1&&ordinary.actualLiveAfterTeardown===0,"actual-default-browser-scope");
 const pin=receipt.targets?.ordinary;
 check(pin?.actualStatus==="Pass scoped observed execution"&&pin.allRequestsLocal===true&&pin.pageErrorCount===0&&pin.consoleCount===0,"default-browser-run");
 eq(bytes(raw),{bytes:pin.observationBytes,sha256:pin.observationSha256},"ordinary-raw-identity");
 return IDS.map(id=>{
  const a=ordinary.steps.find((x:any)=>x.id===id),b=sealed.parsed.steps.find((x:any)=>x.id===id);
  check(a&&b,"actual-default-selected-step");
  eq(a.action,b.action,"default-action");
  for(const side of ["before","after"]){
   for(const k of ["snapshotHex","portableHex","selectionHex","selectionRevision","revision","sameLineage","projectionBytes"])eq(a[side][k],b[side][k],"default-"+side+"."+k);
  }
  for(const k of ["kind","responseHex","selectionHex","revision"])eq(a.result[k],b.result[k],"default-result."+k);
  if(b.result.kind==="rejected"){
   const d=diagnostic(b.result.diagnostic,"sealed-diagnostic");
   eq({class:d.class,code:"dispatch-rejected",operationIndex:d.operationIndex,phase:"core",profile:d.profile,reason:d.reason},a.result.diagnostic,"default-diagnostic");
  }else eq(null,a.result.diagnostic,"default-diagnostic");
  return {id,status:"Pass",scope:"actual ABI5 common fields only; history not exposed",actual:bytes(new TextEncoder().encode(JSON.stringify(a)))};
 });
}
function calibrate(s:Selected){
 const positive=s.comparisons[0]!,refused=s.comparisons[1]!;
 function drift(label:string,source:typeof positive,change:(r:TraceRecord)=>void,field:string){
  // Mutate only a disposable copy of the normalized actual captured row.
  const observed=structuredClone(source.observed) as any;
  change(observed.steps[0]);
  const result=compareTrace(source.expected,observed);
  check(result.status==="Fail"&&result.mismatch.stepId===source.id&&result.mismatch.stepIndex===0&&result.mismatch.field===field&&result.mismatch.code==="value-mismatch","calibration."+label);
  return {label,status:"Pass",scope:"disposable actual observation copy; not an execution or relabeled target",actualMismatch:result.mismatch};
 }
 return [
  drift("changed-mark-membership",positive,(r:any)=>{r.after.document.blocks.P3.markRuns[1].marks=["bold"]},"after.document.blocks.P3.markRuns[1].marks.length"),
  drift("changed-selection-anchor",positive,(r:any)=>{r.after.selection.anchor.byteOffset=9;r.after.selection.normalized.end.byteOffset=9},"after.selection.anchor.byteOffset"),
  drift("changed-error-class",refused,(r:any)=>{r.result.refusal.class="invalid-range";r.result.refusal.reason="not-scalar-boundary"},"result.refusal.class"),
 ];
}
export async function review(paths:readonly string[]){
 if(paths.length!==7)return {scope:"QA-008 selected actual sealed review",status:"Not run",reason:"exact-native-browser-raw-and-paired-receipts-required"};
 let inputs:{debug:Uint8Array;release:Uint8Array;browser:Uint8Array;ordinary:Uint8Array;receipt:Uint8Array;pairDebug:Uint8Array;pairRelease:Uint8Array};
 let identity:ReturnType<typeof jointReceipt>,releaseIdentity:ReturnType<typeof jointReceipt>;
 try{
  inputs={debug:read(paths[0]!),release:read(paths[1]!),browser:read(paths[2]!),ordinary:read(paths[3]!),receipt:read(paths[4]!),pairDebug:read(paths[5]!),pairRelease:read(paths[6]!)};
  identity=jointReceipt(inputs.browser,inputs.receipt,inputs.pairDebug);
  releaseIdentity=jointReceipt(inputs.browser,inputs.receipt,inputs.pairRelease);
 }catch(e){
  return {scope:"QA-008 selected actual sealed review",status:"Not run",reason:"missing-or-mismatched-browser-artifact-run-identity",field:e instanceof InvalidWitness?e.field:"required-receipt-unavailable"};
 }
 try{
  const {debug,release,browser,ordinary,receipt,pairDebug,pairRelease}=inputs;
  const admissions=await Promise.all([admitTarget("rust-native-debug"),admitTarget("rust-native-release"),admitTarget("sandboxed-chromium-wasm010-sealed-verification")]);
  checkPairedSemantic(identity.p,browser,debug);checkPairedSemantic(releaseIdentity.p,browser,release);
  const d=selected(debug),r=selected(release),b=selected(browser);
  const shared=d.comparisons.map((x,i)=>{
   const nativeRelease=r.comparisons[i]!,wasm=b.comparisons[i]!;
   eq(x.actual,nativeRelease.actual,"selected-native-profiles");eq(x.actual,wasm.actual,"selected-native-browser");
   eq(d.details[i],r.details[i],"selected-native-profile-raw");eq(d.details[i],b.details[i],"selected-native-browser-raw");
   return {id:x.id,status:"Pass",actualSelectedSharedRecord:x.actual,sharedRecordDigest:digest(x.actual),
    actualDetails:d.details[i],targets:["rust-native-debug","rust-native-release","sandboxed-chromium-wasm010-sealed-verification"]};
  });
  check(shared[0]!.actualSelectedSharedRecord.result.kind==="changed"&&shared[1]!.actualSelectedSharedRecord.result.kind==="rejected"&&
   shared[1]!.actualDetails!.rawStateUnchanged===true,"selected-outcomes");
  return {scope:"QA-008 selected independent actual replay review; owning fixed suite ran all21, ordinary default prefix9; no general product parity",status:"Pass",
   fixture:"wasm010-core026-portable-history@1",fixtureAdmissions:admissions,
   actualTargetRaw:{nativeDebug:bytes(debug),nativeRelease:bytes(release),sealedBrowser:bytes(browser),ordinaryBrowser:bytes(ordinary)},
   actualBrowserRunReceipt:bytes(receipt),pairedReports:{debug:bytes(pairDebug),release:bytes(pairRelease)},
   selectedCases:shared,actualOrdinaryCommonSelected:ordinaryReview(ordinary,identity.receipt,b),disposableActualCopyCalibrations:calibrate(b)};
 }catch(e){
  return {scope:"QA-008 selected actual sealed review",status:"Fail",field:e instanceof InvalidWitness?e.field:"review-input-unavailable"};
 }
}
if(import.meta.main){
 const result=await review(Bun.argv.slice(2));
 console.log(JSON.stringify(result));
 if(result.status!=="Pass")process.exitCode=result.status==="Not run"?4:1;
}
