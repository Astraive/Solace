// Exact actual ordinary ABI5; SCF1 is test-only, never an alternate product API.
import { pack, unpack, admitExact, baselineCopy } from "./scf1.mjs";
const req=(v,why)=>{if(!v)throw Error(why);};
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const hex=b=>Array.from(b,x=>x.toString(16).padStart(2,"0")).join("");
const sha=async b=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",b)));
const pin=async b=>({bytes:b.byteLength,sha256:await sha(b)});
const from64=s=>Uint8Array.from(atob(s),x=>x.charCodeAt(0));
const norm=x=>Array.isArray(x)?x.map(norm):x!==null&&typeof x==="object"?Object.fromEntries(Object.keys(x).sort().map(k=>[k,norm(x[k])])):x;
const eq=(a,b,why)=>req(JSON.stringify(norm(a))===JSON.stringify(norm(b)),why);
const ok=(x,why)=>{req(x?.kind==="ok",why);return x.value;};
const contextOnly=({lineage,...x})=>x;
const checkPin=async (bytes,expected,why)=>eq(await pin(bytes),{bytes:expected.bytes,sha256:expected.sha256},why);
const exact=(a,b,why)=>{req(a.byteLength===b.byteLength&&a.every((x,i)=>x===b[i]),why);return a;};
let env;
async function loader(approved,base){
 const row=approved.manifest.artifacts.find(x=>x.kind==="js-wrapper");
 const r=await fetch(new URL(row.path,base),{redirect:"error",cache:"no-store"});
 req(r.ok&&r.body&&Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=134217728,"wrapper-fetch");
 const reader=r.body.getReader(),bytes=new Uint8Array(row.sizeBytes);let at=0;
 try{for(;;){const x=await reader.read();if(x.done)break;if(x.value.byteLength>bytes.length-at){await reader.cancel();throw Error("wrapper-extent");}bytes.set(x.value,at);at+=x.value.byteLength;}}
 finally{reader.releaseLock();}
 req(at===bytes.length&&await sha(bytes)===row.sha256,"wrapper-pin");const url=URL.createObjectURL(new Blob([bytes],{type:"text/javascript"}));
 try{return await import(url);}finally{URL.revokeObjectURL(url);}
}
async function fresh(caseRow){
 const initialized=await env.mod.initializeExchange({approvedRecord:env.approved,artifactBaseUrl:env.base,requestedFamilies:env.approved.manifest.actualFamilies.slice()});
 if(initialized.kind!=="ready"){
  const e=Error("ordinary-initialize"),d=initialized.diagnostic;
  // The genuine verified wrapper emits bounded finite diagnostics. No raw
  // exception text or arbitrary object is treated as a classification.
  const keys=["code","phase","class","reason","profile","operationIndex","limit"];
  const safe=d&&typeof d==="object"&&!Array.isArray(d)&&Object.keys(d).every(k=>keys.includes(k))&&new TextEncoder().encode(JSON.stringify(d)).byteLength<=1024;
  e.loaderRefusal={kind:initialized.kind==="refused"?"refused":"unexpected",diagnostic:safe?d:null,actualBindingCreated:false};throw e;
 }
 const b=initialized.binding;let h;
 try{const opened=b.openKnownPortable(env.inputs[caseRow.initial.file].slice());req(opened.kind==="opened","actual-known-open");h=opened.handle;
  const context=ok(b.readContext(h),"initial-context");eq([context.stamp,context.revision,context.documentId],[caseRow.stamp,caseRow.baseRevision,caseRow.documentId],"initial-context-value");
  req(ok(b.liveDocumentCount(),"initial-live")==1,"initial-live-one");return {b,h,context};
 }catch(error){error.actualFailureCleanup=cleanupFailure(b,h);throw error;}

}
async function exportExact(b,h,expected,ctx){
 const start=b.beginExport(h,target);req(start.kind==="started"&&start.total===expected.byteLength,"actual-export-start");eq(contextOnly(start.context),ctx,"actual-export-context");
 const raw=new Uint8Array(start.total);let at=0,i=0;
 while(at<raw.length){const part=b.readChunk(start.transfer,i);const n=Math.min(1048576,raw.length-at);req(part.kind==="chunk"&&part.index===i&&part.total===raw.length&&part.bytes.byteLength===n,"actual-export-chunk");raw.set(part.bytes,at);at+=n;i++;req(part.end===(at===raw.length),"actual-export-end");}
 const end=b.completeTransfer(start.transfer);req(end.kind==="complete"&&end.total===raw.length&&end.completion===null,"actual-export-complete");eq(contextOnly(end.context),ctx,"actual-export-complete-context");exact(raw,expected,"actual-full-canonical-model");return {...await pin(raw),chunks:i,context:ctx};
}
async function snapshotExact(b,h,expected,ctx){
 const start=b.beginSnapshot(h);req(start.kind==="started"&&start.total===expected.byteLength,"actual-snapshot-start");eq(contextOnly(start.context),ctx,"snapshot-context");
 const raw=new Uint8Array(start.total);let at=0,i=0;
 while(at<raw.length){const part=b.readChunk(start.transfer,i),n=Math.min(1048576,raw.length-at);req(part.kind==="chunk"&&part.index===i&&part.total===raw.length&&part.bytes.byteLength===n,"actual-snapshot-chunk");raw.set(part.bytes,at);at+=n;i++;req(part.end===(at===raw.length),"actual-snapshot-end");}
 const end=b.completeTransfer(start.transfer);req(end.kind==="complete"&&end.total===raw.length&&end.completion!==null,"actual-snapshot-complete");eq(contextOnly(end.context),ctx,"snapshot-complete-context");exact(raw,expected,"actual-full-sps1");
 // Capture only; this measurement host does not install a renderer or adopt.
 return {...await pin(raw),chunks:i,context:ctx};
}
function closed(b,h){const cleanup=cleanupFailure(b,h);if(cleanup.status!=="Pass"||cleanup.close!=="closed"||cleanup.liveAfterClose!==0){const e=Error("actual-owner-cleanup");e.actualFailureCleanup=cleanup;throw e;}return {close:"closed",teardown:"closed",liveAfter:0};}
function clock(){const v=performance.now();req(Number.isFinite(v)&&v>=0,"invalid-clock");return v;}
async function convert(raw,role,arm,expected){
 const begin=clock();let frame;
 if(arm==="baseline")frame=baselineCopy(raw,role);else frame=await pack(raw,role);
 const packed=clock();let restored;
 if(arm==="baseline")restored=baselineCopy(frame,role);else restored=await unpack(frame,role);
 const end=clock();req(begin<=packed&&packed<=end,"nonmonotonic-clock");admitExact(restored,expected);
 return {restored,evidence:{raw:{...await pin(raw),hex:hex(raw)},frame:{...await pin(frame),hex:hex(frame)},restored:{...await pin(restored),hex:hex(restored)},pack:{startMs:begin,endMs:packed,elapsedMs:packed-begin},unpack:{startMs:packed,endMs:end,elapsedMs:end-packed}}};
}
async function dispatchActual(b,h,held,command,caseRow,arm,measure=true){
 const expectDelta=env.inputs[caseRow.delta.file];let transfer;
 if(measure)transfer=await convert(command,1,arm,command);else transfer={restored:command};
 const result=b.dispatch(h,held.lineage,transfer.restored);
 req(caseRow.expectedKind==="changed"?(result.kind==="accepted"&&result.projection==="compact"):result.kind==="no-change","actual-dispatch-kind");
 const raw=ok(b.readPatchBytes(result),"actual-owned-delta");exact(raw,expectDelta,"actual-literal-delta");req(result.byteLength===raw.byteLength,"actual-delta-extent");
 const converted=measure?await convert(raw,2,arm,expectDelta):{restored:raw};
 const data=ok(b.readPatch(result),"actual-native-patch"),decoded=ok(env.mod.decodeCompactPatch(converted.restored),"display-only-reconstructed");
 const expected=ok(env.mod.decodeCompactPatch(expectDelta),"display-only-literal");const structural={...data,context:contextOnly(data.context)};
 eq(structural,decoded,"full-unpacked-native-display-equivalence");eq(decoded,expected,"full-literal-display-equivalence");
 const actual=ok(b.readContext(h),"actual-final-context");eq([actual.stamp,actual.revision,actual.documentId],[caseRow.stamp,caseRow.finalRevision,caseRow.documentId],"final-context-value");
 eq(contextOnly(result.context).revision,actual.revision,"actual-result-revision");
 const continuity=b.checkPatchContinuity(held,result);eq(continuity,{kind:caseRow.expectedKind==="changed"?"contiguous-to-stage":"no-change"},"actual-continuity");
 const model=await exportExact(b,h,env.inputs[caseRow.final.file],contextOnly(actual));
 const snapshot=await snapshotExact(b,h,env.inputs[caseRow.finalSnapshot.file],contextOnly(actual));
 return {command:transfer.evidence??null,delta:converted.evidence??null,kind:result.kind,projection:result.projection??null,patch:structural,context:contextOnly(actual),model,snapshot,continuity};
}
window.prepare=async({approved,manifest,inputs})=>{
 const base=new URL("/dist/",location.origin).href, all=Object.fromEntries(Object.entries(inputs).map(([k,v])=>[k,from64(v)]));
 for(const c of manifest.cases)for(const key of ["initial","command","delta","final","initialSnapshot","finalSnapshot"])await checkPin(all[c[key].file],c[key],"original-"+key);
 await checkPin(all[manifest.ordinaryInvalid.file],manifest.ordinaryInvalid,"original-invalid");
 const mod=await loader(approved,base);env={approved,manifest,inputs:all,mod,base};
 const samples=Array.from({length:513},()=>clock()), steps=samples.slice(1).map((x,i)=>x-samples[i]), positive=steps.filter(x=>x>0);
 return {samples,nondecreasing:steps.every(x=>x>=0),minimumPositiveStepMs:positive.length?Math.min(...positive):null,equalSteps:steps.filter(x=>x===0).length,crossOriginIsolated:window.crossOriginIsolated,deflateSupported:typeof CompressionStream==="function"&&typeof DecompressionStream==="function"};
};
function cleanupFailure(b,h){
 if(!b)return {status:"Not run",reason:"no-binding"};
 let close=null,teardown=null,liveAfterClose=null,liveAfter=null;
 try{if(h)close=b.close(h).kind;}catch{}
 if(h)try{const x=b.liveDocumentCount();if(x.kind==="ok")liveAfterClose=x.value;}catch{}
 try{teardown=b.teardown().kind;}catch{}
 try{const x=b.liveDocumentCount();if(x.kind==="ok")liveAfter=x.value;}catch{}
 return {status:teardown==="closed"&&liveAfter===0&&(!h||(close==="closed"&&liveAfterClose===0))?"Pass":"Inconclusive",close,liveAfterClose,teardown,liveAfter};
}
window.attempt=async(caseId,arm)=>{
 const caseRow=env.manifest.cases.find(x=>x.id===caseId);req(caseRow&&["baseline","candidate"].includes(arm),"attempt-identity");
 let b,h,initial,initialSnapshot,result;
 try{const created=await fresh(caseRow);b=created.b;h=created.h;const context=created.context;initial=await exportExact(b,h,env.inputs[caseRow.initial.file],contextOnly(context));initialSnapshot=await snapshotExact(b,h,env.inputs[caseRow.initialSnapshot.file],contextOnly(context));result=await dispatchActual(b,h,context,env.inputs[caseRow.command.file],caseRow,arm,true);const cleanup=closed(b,h);return {status:"Pass",caseId,arm,initial,initialSnapshot,...result,cleanup};}
 catch(e){const failure=typeof e.message==="string"&&/^[a-z][a-z0-9-]{0,100}$/.test(e.message)?e.message:"unexpected-local-failure";return {status:"Fail",caseId,arm,failure,loaderRefusal:e.loaderRefusal??null,cleanup:e.actualFailureCleanup??cleanupFailure(b,h),...(initial?{initial}:{}),...(initialSnapshot?{initialSnapshot}:{}),...(result?{result}:{})};}
};
window.negativeControls=async()=>{
 const c=env.manifest.cases.find(x=>x.id==="rich-1k"),raw=env.inputs[c.command.file],rows=[],ordinary=[];let b,h,context,before,ownerReleased=false;
 try{const original=await pack(raw,1), created=await fresh(c);b=created.b;h=created.h;context=created.context;
 before=await exportExact(b,h,env.inputs[c.initial.file],contextOnly(context));
 function modified(at,value){const bytes=original.slice();bytes[at]=value;return bytes;}
 const changed=raw.slice();req(changed.at(-1)===33,"fixed-inserted-bang");changed[changed.length-1]=63;
 const cases=[['magic',modified(0,0),'frame-magic'],['version',modified(4,2),'unsupported-version'],['role',modified(6,2),'wrong-role'],['reserved',modified(7,1),'frame-reserved'],['truncated',original.slice(0,-1),'frame-extent'],['unpacked-extent',modified(8,raw.length-1),'unpacked-extent'],['altered-valid-typed',await pack(changed,1),'semantic-drift']];
 for(const [id,bytes,why] of cases){let reason=null;try{admitExact(await unpack(bytes,1),raw);}catch(e){reason=e.message;}req(reason===why,"typed-candidate-control-"+id);const now=ok(b.readContext(h),"control-context");eq(contextOnly(now),contextOnly(context),"control-unchanged-context");const model=await exportExact(b,h,env.inputs[c.initial.file],contextOnly(now));rows.push({id,reason,frame:{...await pin(bytes),hex:hex(bytes)},actualContext:contextOnly(now),actualModel:model,actualLive:ok(b.liveDocumentCount(),"control-live"),dispatched:false});}
 const survivor=await dispatchActual(b,h,context,raw,c,"baseline",false);ownerReleased=true;const cleanup=closed(b,h);
 // Actual ordinary rejection of an admitted original command, after the
 // genuine mixed edit. Both arms see the same typed result and unchanged model.
 const mixed=env.manifest.cases.find(x=>x.id==="mixed");
 for(const arm of ["baseline","candidate"]){const other=await fresh(mixed);try{const good=await dispatchActual(other.b,other.h,other.context,env.inputs[mixed.command.file],mixed,"baseline",false);const held=ok(other.b.readContext(other.h),"ordinary-reject-context");const invalid=env.inputs[env.manifest.ordinaryInvalid.file],converted=await convert(invalid,1,arm,invalid);const rejected=other.b.dispatch(other.h,held.lineage,converted.restored);req(rejected.kind==="refused","actual-ordinary-refusal");const want=env.manifest.ordinaryInvalid.expectedDiagnostic;for(const [k,v] of Object.entries(want))eq(rejected.diagnostic[k],v,"actual-ordinary-reason");const now=ok(other.b.readContext(other.h),"ordinary-reject-still-live");eq(contextOnly(now),contextOnly(held),"ordinary-reject-context-unchanged");const model=await exportExact(other.b,other.h,env.inputs[mixed.final.file],contextOnly(now));ordinary.push({arm,initialValid:good.model,diagnostic:rejected.diagnostic,command:converted.evidence,model,cleanup:closed(other.b,other.h)});}catch(e){if(!e.actualFailureCleanup)e.actualFailureCleanup=cleanupFailure(other.b,other.h);throw e;}}
 eq(ordinary[0].diagnostic,ordinary[1].diagnostic,"ordinary-rejection-equivalence");return {status:"Pass",before,rows,survivor,cleanup,ordinary};
 }catch(e){const failure=typeof e.message==="string"&&/^[a-z][a-z0-9-]{0,100}$/.test(e.message)?e.message:"unexpected-local-failure";return {status:"Fail",failure,loaderRefusal:e.loaderRefusal??null,rows,ordinary,before:before??null,cleanup:e.actualFailureCleanup??(ownerReleased?{status:"Not run",reason:"prior-owner-already-closed"}:cleanupFailure(b,h))};}
};
