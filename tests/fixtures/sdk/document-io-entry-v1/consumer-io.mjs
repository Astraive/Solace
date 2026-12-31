import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { relative } from "node:path";
import {
  SDK_DOCUMENT_IO_VERSION, SDK_SESSION_CONTRACT, createDocumentIO, DocumentIOError,
  PortableImportRefusal, openSession, attachChanges,
} from "solace-sdk";

// Original finite recording adapter, not a codec or runtime engine. Portable
// bytes are literal synthetic data for this host's scoped fixture only.
const documentId="sdk007-packed-recording", target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const projection={rootChildIds:["P"],blocks:[{id:"P",type:"paragraph",headingLevel:0,text:"café",
  childIds:[],properties:[],markRuns:[{startByte:0,endByte:5,marks:["emphasis"]}]}]};
const text='{"blocks":[{"blockId":"P","childIds":[],"markRuns":[{"endByte":5,"marks":["emphasis"],"startByte":0}],"properties":{},"text":"café","type":"paragraph"}],"documentId":"sdk007-packed-recording","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["P"],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}';
const encoder=new TextEncoder(), known=()=>encoder.encode(text), unsupported=()=>encoder.encode(text.replace('"formatVersion":1','"formatVersion":2'));
const identity={...target,schemaId:"solace.review-core",schemaVersion:1,validationProfile:"core-validation-v1",
  segmentationProfile:"uax29-17.0.0-default-egc",requiredFeatures:0,optionalFeatures:0};
const versionDiagnostic={code:"portable-rejected",class:"schema-mismatch",reason:"unsupported-format-version",profile:"portable-format-v1"};
const counters={opens:0,captures:0,invokes:0,detaches:0,releases:0,exports:0,previews:0,cancels:0,accepts:0};
const initial=Object.freeze({}), staged=new Map(), holders=[];
const exact=(a,b)=>assert.deepEqual([...a],[...b]);
const currentAssessment=(bytes)=>({outcome:"validated-compatible",coverage:"complete",sourceByteLength:bytes.length,
  digestStatus:"not-computed",findingCount:0,diagnostic:null,identity,reportLimit:null,hostAdmission:"known-pending"});
const authority={
  version:SDK_DOCUMENT_IO_VERSION,
  factory:{contract:SDK_SESSION_CONTRACT,profile:"sdk007-packed-recording",open(request){
    assert.equal(request.documentId,documentId);
    assert.equal(request.kind,"open");
    let bytes;
    if(request.input===initial) bytes=known();
    else {
      assert(staged.has(request.input));bytes=staged.get(request.input);
      staged.delete(request.input); counters.accepts++;
    }
    exact(bytes,known());
    const context={documentId,lineageId:counters.opens?"pack-fresh":"pack-old",revision:"zero"};
    counters.opens++; holders.push({context,bytes});
    return {identity:context,capture(){counters.captures++;return {context,value:projection};},
      invoke(){counters.invokes++;throw Error("no operation in this fixture");},
      subscribe(){return()=>{counters.detaches++;};},release(){counters.releases++;}};
  }},
  exportPortable(request){
    counters.exports++;assert.deepEqual(request.target,target);
    const held=holders.find(x=>x.context.lineageId===request.context.lineageId);
    assert(held);assert.deepEqual(held.context,request.context);
    return {kind:"exported",context:held.context,target,bytes:held.bytes};
  },
  previewImport(request){
    counters.previews++;assert.equal(request.documentId,documentId);assert.deepEqual(request.target,target);
    const bad=unsupported();
    if(request.bytes.length===bad.length && request.bytes.every((n,i)=>n===bad[i])) return {kind:"previewed",candidate:null,
         assessment:{...currentAssessment(request.bytes),outcome:"rejected-unsupported",coverage:"partial",
           findingCount:1,diagnostic:versionDiagnostic,identity:null,hostAdmission:"not-admitted"}};
    exact(request.bytes,known());
    const candidate=Object.freeze({});staged.set(candidate,request.bytes);
    return {kind:"previewed",candidate,assessment:currentAssessment(request.bytes)};
  },
  cancelImport(candidate){counters.cancels++;assert(staged.delete(candidate));return {kind:"canceled"};},
};
assert.equal(SDK_DOCUMENT_IO_VERSION,"sdk-document-io-v1");
assert.throws(()=>createDocumentIO({...authority,version:"sdk-document-io-v2"}),DocumentIOError);
assert.equal(new PortableImportRefusal(versionDiagnostic).diagnostic,versionDiagnostic);
const io=createDocumentIO(authority);assert.equal(io,createDocumentIO(authority));
const first=await openSession(authority.factory,{kind:"open",documentId,input:initial});
const stream=await attachChanges(first), oldEvents=[];stream.subscribe(e=>oldEvents.push(e.kind));
const firstHeld=stream.context;
const capture=await io.captureSnapshot(stream,firstHeld);assert.equal(capture.kind,"captured");
assert.equal(capture.view,stream.view);assert.equal(capture.context,stream.context);
const previousView=stream.view, previousContext=stream.context;
const exported=await io.exportPortable(stream,{context:previousContext,target});
assert.equal(exported.kind,"exported");exact(exported.bytes,known());
exported.bytes[0]^=1;exact(holders[0].bytes,known());
const reject=await io.previewImport({documentId,target,bytes:unsupported()});
assert.equal(reject.kind,"not-admitted");assert.equal(reject.report.lossDisposition,"not-assessed");
assert.deepEqual(reject.report.assessment.diagnostic,versionDiagnostic);
const rejectionPreserved=stream.context===previousContext&&stream.view===previousView;
assert(rejectionPreserved);
const supplied=known(), previewPromise=io.previewImport({documentId,target,bytes:supplied});
supplied.fill(0);
const pending=await previewPromise;assert.equal(pending.kind,"pending");
assert.equal(pending.report.lossDisposition,"none");
assert.equal(staged.size,1);exact([...staged.values()][0],known());
assert.deepEqual(await io.exportPortable(stream,{context:stream.context,target}),{kind:"host-refused",reason:"busy"});
const canceled=await io.cancelImport(pending.pending);assert.equal(canceled.kind,"canceled");
assert.deepEqual(await io.acceptImport(pending.pending),{kind:"host-refused",reason:"foreign-pending"});
const next=await io.previewImport({documentId,target,bytes:known()});assert.equal(next.kind,"pending");
assert.equal(stream.view,previousView);assert.equal(stream.context,previousContext);
await first.dispose();
const admitted=await io.acceptImport(next.pending);assert.equal(admitted.kind,"opened");
const fresh=await attachChanges(admitted.session), freshEvents=[];fresh.subscribe(e=>freshEvents.push(e.kind));
const freshContext=fresh.context, freshView=fresh.view;
assert.equal(freshContext.documentId,previousContext.documentId);assert.notEqual(freshContext.lineageId,previousContext.lineageId);
assert.deepEqual(freshView,projection);
const reexport=await io.exportPortable(fresh,{context:freshContext,target});assert.equal(reexport.kind,"exported");exact(reexport.bytes,known());
assert.deepEqual(await io.acceptImport(next.pending),{kind:"host-refused",reason:"foreign-pending"});
await admitted.session.dispose();
const resolved=relative(process.cwd(),fileURLToPath(import.meta.resolve("solace-sdk"))).replaceAll("\\","/");
let privateSubpathRefused=false;
try{await import("solace-sdk/document-io");}catch{privateSubpathRefused=true;}
assert(privateSubpathRefused);
assert.equal(typeof globalThis.document,"undefined");assert.equal(typeof globalThis.window,"undefined");
assert.equal(staged.size,0);
console.log(JSON.stringify({scope:"installed local document exchange recording only",runtime:process.versions.bun?"bun":"node",
  resolved,domFree:true,privateSubpathRefused,explicitSnapshot:true,inputAndExportOwned:true,rejectionPreserved,
  refusal:reject.report.assessment.diagnostic,lossDisposition:reject.report.lossDisposition,
  canceled:canceled.kind,knownReport:admitted.report.lossDisposition,oldContext:previousContext,newContext:freshContext,
  oldEvents,freshEvents,retainedProjection:previousView.blocks[0].text,reopenedProjection:freshView.blocks[0].text,
  markRuns:freshView.blocks[0].markRuns,reexportEqual:true,counters,pendingAfter:staged.size}));
