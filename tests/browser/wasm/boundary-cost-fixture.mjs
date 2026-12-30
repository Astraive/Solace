import {clockCalibration,intervalEvidence,ordinaryInterval} from "/intervals.mjs";

// One fixed original rich fixture per fresh browser process/context. All
// engine/session work goes through the genuine admitted ABI5 owner.
const CHUNK=1048576;
const TARGET={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const IDENTITY={format:"solace.document",formatVersion:1,encoding:"utf8-json",schemaId:"solace.review-core",schemaVersion:1,
  validationProfile:"core-validation-v1",segmentationProfile:"uax29-17.0.0-default-egc",requiredFeatures:0,optionalFeatures:0};
class Hold extends Error{constructor(code){super(code);this.code=code;}}
const check=(condition,code)=>{if(!condition)throw new Hold(code);};
const hex=raw=>Array.from(raw,x=>x.toString(16).padStart(2,"0")).join("");
const sha=async raw=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",raw)));
const witness=async raw=>({bytes:raw.byteLength,sha256:await sha(raw)});
const canonical=v=>JSON.stringify(v,(_,x)=>x&&typeof x==="object"&&!Array.isArray(x)?Object.fromEntries(Object.keys(x).sort().map(k=>[k,x[k]])):x);
const equal=(a,b,code)=>check(canonical(a)===canonical(b),code);
const ok=(r,code)=>{check(r.kind==="ok",code);return r.value;};
function current(c,pin,rev,lineage){
  check(c&&typeof c.lineage==="object"&&c.lineage!==null&&(lineage===undefined||lineage===c.lineage)&&
    c.stamp===String(pin.stamp)&&c.revision===String(rev)&&c.baseRevision===String(rev)&&
    c.documentId===pin.documentId&&c.schemaId===IDENTITY.schemaId&&c.schemaVersion===IDENTITY.schemaVersion&&
    c.validationProfile===IDENTITY.validationProfile&&c.segmentationProfile===IDENTITY.segmentationProfile,"context-mismatch");
  return c;
}
const plainContext=c=>Object.fromEntries(Object.entries(c).filter(([k])=>k!=="lineage"));

async function exact(raw,pin,code){
  check(raw instanceof Uint8Array&&raw.byteLength===pin.bytes,code+"-extent");
  equal(await witness(raw),{bytes:pin.bytes,sha256:pin.sha256},code+"-digest");
}
async function readExact(url,pin){
  const response=await fetch(url,{cache:"no-store",redirect:"error"});
  check(response.ok&&response.body,"resource-missing");
  const reader=response.body.getReader(),parts=[];let n=0;
  try{while(true){const x=await reader.read();if(x.done)break;n+=x.value.byteLength;
    if(n>pin.bytes){await reader.cancel();throw new Hold("resource-extent");}parts.push(x.value);}}
  finally{reader.releaseLock();}
  check(n===pin.bytes,"resource-extent");const raw=new Uint8Array(n);let at=0;
  for(const part of parts){raw.set(part,at);at+=part.byteLength;}
  await exact(raw,pin,"resource");return raw;
}
async function loadWrapper(approved,base){
  const row=approved.manifest.artifacts.find(x=>x.kind==="js-wrapper");
  check(row&&row.path==="solace-bootstrap.mjs"&&row.sizeBytes>0&&row.sizeBytes<=1048576,"wrapper-record");
  const raw=await readExact(new URL(row.path,base),{bytes:row.sizeBytes,sha256:row.sha256});
  const url=URL.createObjectURL(new Blob([raw],{type:"text/javascript"}));
  try{return await import(url);}finally{URL.revokeObjectURL(url);}
}
function checkedDrain(drain){
  check(typeof drain==="function","missing-probe");
  try{return drain();}catch{throw new Hold("probe-unavailable");}
}
function cleanDrain(drain){
  try{return checkedDrain(drain);}catch{return null;}
}
function hostOnly(start,end){
  const actual=ordinaryInterval(start,end);
  if(actual.kind==="inconclusive")return actual;
  return {...actual,kind:"host-only-unprobed",expectedTags:[]};
}
class Meter{
  constructor(profile){this.measured=profile==="measurement";this.rows=[];this.drain=null;}
  observe(phase,operation,start,end,expected,drain,hostOnlyUnprobed=false){
    let evidence;
    if(hostOnlyUnprobed)evidence=hostOnly(start,end);
    else if(this.measured){
      let raw;
      try{raw=checkedDrain(drain);}catch{raw=null;}
      evidence=intervalEvidence(start,end,raw,expected);
    }else evidence={...ordinaryInterval(start,end),expectedTags:expected};
    this.rows.push({phase,operation,...evidence});
    check(evidence.kind!=="inconclusive",evidence.reason||"probe-invalid");
  }
  call(phase,operation,expected,fn){
    if(this.measured){
      const empty=cleanDrain(this.drain);
      if(!(empty instanceof Float64Array&&empty.length===3&&empty[0]===1&&empty[1]===0&&empty[2]===0)){
        this.rows.push({phase,operation:"pre-drain-"+operation,kind:"inconclusive",reason:"probe-not-empty",
          raw:empty instanceof Float64Array&&empty.length<=387?Array.from(empty,n=>Number.isFinite(n)?n:null):null});
        throw new Hold("probe-not-empty");
      }
    }
    const start=performance.now();let value,error=null;
    try{value=fn();}catch(e){error=e;}
    const end=performance.now();
    this.observe(phase,operation,start,end,expected,this.drain);
    if(error!==null)throw new Hold("actual-call-threw");
    return value;
  }
  async initialize(phase,approved,base){
    // The wrapper resource verification and module import are an explicit
    // outer host interval; no native registry exists yet.
    const first=performance.now();let mod;
    try{mod=await loadWrapper(approved,base);}catch{throw new Hold("wrapper-load");}
    const loaded=performance.now();this.observe(phase,"wrapper-load",first,loaded,[],null,true);
    const options={artifactBaseUrl:base,approvedRecord:approved,requestedFamilies:approved.manifest.actualFamilies.slice()};
    check(this.measured?typeof mod.initializeBoundaryCostFixture==="function":(typeof mod.initializeExchange==="function"&&!("initializeBoundaryCostFixture"in mod)),"wrong-wrapper-family");
    const start=performance.now();let ready;
    try{ready=await (this.measured?mod.initializeBoundaryCostFixture(options):mod.initializeExchange(options));}
    catch{throw new Hold("initialization-threw");}
    const end=performance.now();
    check(ready.kind==="ready"&&ready.binding,"initialization-refused");
    check(this.measured?typeof ready.drainMeasurements==="function":!("drainMeasurements"in ready),"wrong-probe-profile");
    this.drain=this.measured?ready.drainMeasurements:null;
    try{this.observe(phase,"init",start,end,[1],this.drain);}
    catch(error){try{ready.binding.teardown();}catch{} throw error;}
    return ready.binding;
  }
}
async function open(m,b,phase,source,pin){
  const start=m.call(phase,"begin-import",[11,6],()=>b.beginImport(TARGET,source.byteLength));
  check(start.kind==="started"&&start.total===source.byteLength&&start.context===null,"import-start");
  const upload=[];let offset=0;
  for(let i=0;offset<source.byteLength;i++){
    // Input slicing and digest checks are explicit fixture verification,
    // outside the timed actual public transfer call.
    const chunk=source.slice(offset,offset+CHUNK),expected=pin.initialPortable.chunks[i];
    check(expected&&expected.offset===offset,"upload-chunk-order");
    await exact(chunk,expected,"upload-chunk");
    const r=ok(m.call(phase,"push-import-chunk",[12],()=>b.pushImportChunk(start.transfer,i,chunk)),"import-push");
    offset+=chunk.byteLength;
    equal(r,{received:offset,total:source.byteLength,end:offset===source.byteLength},"upload-cursor");
    upload.push({offset:expected.offset,...await witness(chunk)});
  }
  equal(upload,pin.initialPortable.chunks,"upload-chunks");
  const preview=m.call(phase,"preview-import",[13],()=>b.previewImport(start.transfer));
  check(preview.kind==="previewed"&&preview.pending===start.transfer,"preview-not-pending");
  const {identity,...summary}=preview.summary;
  equal(summary,pin.preview,"preview-summary");equal(identity,IDENTITY,"preview-identity");
  const liveBeforeAccept=ok(m.call("correctness","live-count-before-accept",[18],()=>b.liveDocumentCount()),"preview-live-count");
  check(liveBeforeAccept===0,"preview-admission-unchanged");
  const accepted=m.call(phase,"accept-import",[14],()=>b.acceptImport(preview.pending));
  check(accepted.kind==="opened","accept-import");
  const liveAfterAccept=ok(m.call("correctness","live-count-after-accept",[18],()=>b.liveDocumentCount()),"accept-live-count");
  check(liveAfterAccept===1,"accept-live-count");
  const initial=current(ok(m.call("correctness","read-context",[2,3],()=>b.readContext(accepted.handle)),"context-read"),pin,0);
  return {handle:accepted.handle,context:initial,upload,preview:preview.summary,liveBeforeAccept,liveAfterAccept};
}
async function transfer(m,b,h,context,phase,kind,pin,pinDoc,rev){
  const start=kind==="snapshot"
    ?m.call(phase,"begin-snapshot",[2,5,6,7],()=>b.beginSnapshot(h))
    :m.call(phase,"begin-export",[2,15,6,7],()=>b.beginExport(h,TARGET));
  check(start.kind==="started"&&start.total===pin.bytes,"transfer-start");
  const lineage=context.lineage;current(start.context,pinDoc,rev,lineage);
  const complete=new Uint8Array(start.total),chunks=[];let offset=0;
  for(let i=0;offset<start.total;i++){
    const part=m.call(phase,"read-chunk",[8],()=>b.readChunk(start.transfer,i)),expected=pin.chunks[i];
    check(part.kind==="chunk"&&part.index===i&&part.total===start.total&&expected&&expected.offset===offset&&
      part.bytes instanceof Uint8Array&&part.bytes.byteLength===Math.min(CHUNK,start.total-offset),"transfer-chunk");
    await exact(part.bytes,expected,"output-chunk");
    complete.set(part.bytes,offset);
    chunks.push({offset,...await witness(part.bytes)});offset+=part.bytes.byteLength;
    check(part.end===(offset===start.total),"transfer-end");
  }
  const finished=m.call(phase,"complete-transfer",[9],()=>b.completeTransfer(start.transfer));
  check(finished.kind==="complete"&&finished.total===start.total,"transfer-complete");
  current(finished.context,pinDoc,rev,lineage);
  equal(chunks,pin.chunks,"transfer-chunks");await exact(complete,pin,"transfer-body");
  // Actual complete owned snapshot is independently matched before
  // explicitly acknowledging it, never implied by partial chunks.
  let adoption=null;
  if(kind==="snapshot"){
    check(finished.completion!==null,"capture-completion");
    const adopted=ok(m.call(phase,"adopt-snapshot",[2,10],()=>b.adoptSnapshot(h,finished.completion)),"capture-adopt");
    current(adopted,pinDoc,rev,lineage);adoption=plainContext(adopted);
  }else check(finished.completion===null,"export-no-adoption");
  return {...await witness(complete),chunks,context:plainContext(finished.context),adoption};
}
async function edit(m,b,h,context,command,pin){
  const accepted=m.call("selected","dispatch",[2,2,4],()=>b.dispatch(h,context.lineage,command));
  check(accepted.kind==="accepted"&&accepted.projection==="compact"&&accepted.context.lineage===context.lineage&&
    accepted.context.stamp==="1"&&accepted.context.baseRevision==="0"&&accepted.context.revision==="1","edit-outcome");
  const raw=ok(m.call("selected","read-patch-bytes",[],()=>b.readPatchBytes(accepted)),"patch-bytes");
  await exact(raw,pin.response,"patch-response");equal(hex(raw),pin.response.hex,"patch-literal");
  const parsed=ok(m.call("selected","read-patch",[],()=>b.readPatch(accepted)),"patch-decode");
  check(parsed.kind==="changed"&&parsed.context===accepted.context&&parsed.selection.kind==="mapped-caret"&&
    parsed.rootListChanged===false&&parsed.records.length===1,"patch-shape");
  equal(parsed.affectedIds,[pin.edit.blockId],"patch-affected");
  equal(parsed.selection.endpoint,{blockId:pin.edit.blockId,...pin.edit.selection},"patch-selection");
  equal(parsed.records[0],{kind:"TextSplice",id:pin.edit.blockId,startByte:pin.edit.sourceByteOffset,
    endByte:pin.edit.sourceByteOffset,insertedText:pin.edit.insertText,markAdjustments:[]},"patch-record");
  const now=current(ok(m.call("correctness","read-context",[2,3],()=>b.readContext(h)),"edit-context"),pin,1,context.lineage);
  return {context:now,raw:{...await witness(raw),hex:hex(raw)},selection:parsed.selection,records:parsed.records,
    affectedIds:parsed.affectedIds,rootListChanged:parsed.rootListChanged};
}
function close(m,b,h,phase){
  check(m.call(phase,"close",[2,16],()=>b.close(h)).kind==="closed","close-handle");
  check(ok(m.call(phase,"live-count",[18],()=>b.liveDocumentCount()),"live-count")===0,"live-after-close");
  check(m.call(phase,"teardown",[17],()=>b.teardown()).kind==="closed","teardown");
  check(ok(m.call(phase,"live-count-closed",[],()=>b.liveDocumentCount()),"live-count-closed")===0,"live-after-teardown");
}
function totals(rows,measured){
  const selected=rows.filter(x=>x.phase==="selected");
  check(selected.length>0&&selected.every(x=>Number.isFinite(x.outerMs)&&x.outerMs>=0),"selected-timing-shape");
  const sum=(items,key)=>items.reduce((v,x)=>v+x[key],0);
  const native=selected.filter(x=>x.kind==="measured"),host=selected.filter(x=>x.kind.startsWith("host-only"));
  const outer=sum(selected,"outerMs"),inner=measured?sum(native,"innerMs"):null;
  check(Number.isFinite(outer)&&outer>0&&(!measured||(native.length>0&&Number.isFinite(inner)&&inner>0)),"selected-resolution-unobserved");
  // Per-call residuals rather than assigning every elapsed interval to JS
  // CPU; init includes actual verification/fetch/compilation, as labeled.
  return {aggregation:"sum-of-selected-public-call-intervals",selectedCalls:selected.length,outerMs:outer,innerOwnerMs:inner,
    residualOwnerCallsMs:measured?sum(native,"residualMs"):null,hostOnlyMs:measured?sum(host,"outerMs"):null,
    resolutionLimitedCalls:selected.filter(x=>x.resolutionLimited).length};
}
// Read actual resource timing only AFTER the selected intervals. These
// observed lengths/statuses are a separate browser network observation,
// not an inference of cache hits, nor quantities added to API timings.
function resourceEvidence(approved){
  const allowed=new Set(["/fixture.mjs","/intervals.mjs","/inputs/portable","/inputs/command","/dist/artifact-manifest.json",
    ...approved.manifest.artifacts.map(x=>"/dist/"+x.path)]);
  const list=performance.getEntriesByType("resource");
  check(list.length<=128,"resource-observation-limit");
  const numeric=value=>typeof value==="number"&&Number.isFinite(value)&&value>=0?value:null;
  const records=list.map(entry=>{
    let label="other";
    try{const url=new URL(entry.name);if(url.protocol==="blob:"&&url.origin===location.origin)label="local-blob-module";
      else if(url.origin===location.origin&&allowed.has(url.pathname))label=url.pathname;}catch{}
    const initiator=typeof entry.initiatorType==="string"&&/^[a-zA-Z0-9-]{1,32}$/.test(entry.initiatorType)?entry.initiatorType:null;
    const delivery=typeof entry.deliveryType==="string"&&/^[a-zA-Z0-9-]{0,32}$/.test(entry.deliveryType)?entry.deliveryType:null;
    return {path:label,initiatorType:initiator,transferSize:numeric(entry.transferSize),
      encodedBodySize:numeric(entry.encodedBodySize),decodedBodySize:numeric(entry.decodedBodySize),
      responseStatus:numeric(entry.responseStatus),deliveryType:delivery,durationMs:numeric(entry.duration)};
  });
  const counts={};
  for(const row of records)counts[row.path]=(counts[row.path]||0)+1;
  return {entries:records,counts,interpretation:"actual resource observations; no cache-hit inference"};
}
window.runBoundaryCostAttempt=async({approved,pin,profile,scenario,attemptId})=>{
  const rows=new Meter(profile),observations={};let b=null,h=null;let calibrated=null;
  try{
    check(["measurement","ordinary"].includes(profile)&&["cold-open","warm-open","edit","snapshot"].includes(scenario)&&
      [1000,10000,50000].includes(pin.size)&&typeof attemptId==="string","attempt-shape");
    const base=new URL("/dist/",location.origin).href;
    // Fixture source fetched and independently checked before any selected
    // artifact/engine boundary interval; never part of a product timing.
    const source=await readExact(new URL("/inputs/portable",location.origin),pin.initialPortable);
    const command=await readExact(new URL("/inputs/command",location.origin),pin.command);
    equal(hex(command),pin.command.hex,"command-literal");
    observations.inputs={portable:await witness(source),command:await witness(command)};
    observations.crossOriginIsolated=globalThis.crossOriginIsolated===true;
    check(observations.crossOriginIsolated,"clock-context-unavailable");
    const samples=Array.from({length:513},()=>performance.now());calibrated=clockCalibration(samples);
    check(calibrated.kind==="ok",calibrated.reason||"clock-unavailable");
    if(scenario==="warm-open"){
      b=await rows.initialize("warm-up",approved,base);
      const warm=await open(rows,b,"warm-up",source,pin);h=warm.handle;
      observations.warmup={upload:warm.upload,preview:warm.preview,context:plainContext(warm.context),liveBeforeAccept:warm.liveBeforeAccept,liveAfterAccept:warm.liveAfterAccept};
      close(rows,b,h,"warm-up");b=null;h=null;
      // Fresh verified module/registry in the same process warmed by the
      // disposable actual opening. No cache-hit or reused-session claim.
    }
    const opening=scenario==="cold-open"||scenario==="warm-open",phase=opening?"selected":"setup";
    b=await rows.initialize(phase,approved,base);
    const opened=await open(rows,b,phase,source,pin);h=opened.handle;
    let context=opened.context,rev=0;
    observations.open={upload:opened.upload,preview:opened.preview,context:plainContext(context),liveBeforeAccept:opened.liveBeforeAccept,liveAfterAccept:opened.liveAfterAccept};
    if(scenario==="edit"){
      const edited=await edit(rows,b,h,context,command,pin);context=edited.context;rev=1;
      observations.patch={raw:edited.raw,selection:edited.selection,records:edited.records,affectedIds:edited.affectedIds,rootListChanged:edited.rootListChanged};
    }
    const snap=await transfer(rows,b,h,context,scenario==="snapshot"?"selected":"correctness","snapshot",
      rev===0?pin.initialSnapshot:pin.editedSnapshot,pin,rev);
    observations.snapshot=snap;
    observations.export=await transfer(rows,b,h,context,"correctness","export",
      rev===0?pin.initialPortable:pin.editedPortable,pin,rev);
    const end=current(ok(rows.call("correctness","read-context",[2,3],()=>b.readContext(h)),"end-context"),pin,rev,context.lineage);
    observations.finalContext=plainContext(end);
    close(rows,b,h,"cleanup");b=null;h=null;
    observations.liveAfterTeardown=0;
    const selected=totals(rows.rows,rows.measured);
    selected.binaryOutputBodies=scenario==="edit"?[observations.patch.raw.bytes]:scenario==="snapshot"?observations.snapshot.chunks.map(x=>x.bytes):[];
    selected.binaryInputBodies=opening?observations.open.upload.map(x=>x.bytes):scenario==="edit"?[observations.inputs.command.bytes]:[];
    observations.resources=resourceEvidence(approved);
    return {status:"Pass",profile,scenario,size:pin.size,attemptId,clock:calibrated,intervals:rows.rows,selected,
      observations,cache:{freshBrowserProcess:true,freshSelectedModule:true,explicitNoStore:true,
        warmupDisposableOpening:scenario==="warm-open",cacheHitClaim:false}};
  }catch(error){
    // A real unmatched/probe/fixture event makes comparison inconclusive.
    // Preserve actual partial data; do not retry or substitute a clock.
    let cleanup=null;
    if(b){try{if(h)b.close(h);cleanup=b.teardown().kind==="closed";}catch{cleanup=false;}}
    return {status:"Inconclusive",reason:error instanceof Hold?error.code:"attempt-exception",profile,scenario,size:pin.size,attemptId,
      clock:calibrated,intervals:rows.rows,observations,cleanup};
  }
};
