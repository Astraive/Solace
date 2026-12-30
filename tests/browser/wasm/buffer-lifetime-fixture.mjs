// Actual emitted ABI5 only. Memory probe is scoped trusted fixture code,
// never a product export, arbitrary byte read/write, or alternate engine.
const PAGE=65536,CHUNK=1048576;
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const check=(v,label)=>{if(!v)throw Error("fixture-"+label);};
const eq=(a,b,label)=>check(JSON.stringify(a)===JSON.stringify(b),label);
const sha=async b=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b)),x=>x.toString(16).padStart(2,"0")).join("");
const bytes=b64=>Uint8Array.from(atob(b64),c=>c.charCodeAt(0));
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
const opened=(r,label)=>{check(r.kind==="opened",label);return r.handle;};
const started=(r,label)=>{check(r.kind==="started",label);return r;};
const closed=(r,label)=>check(r.kind==="closed",label);
const refused=(r,code,label)=>{check(r.kind==="refused"&&r.diagnostic.code===code,label);return r.diagnostic;};
const witness=async raw=>({bytes:raw.byteLength,sha256:await sha(raw)});
async function exact(raw,pin,label){
  check(raw instanceof Uint8Array,label+"-typed");
  eq(await witness(raw),{bytes:pin.bytes,sha256:pin.sha256},label+"-bytes");
}
async function trustedWrapper(approved,base){
  const row=approved.manifest.artifacts.find(x=>x.kind==="js-wrapper");
  check(row&&row.sizeBytes>0&&row.sizeBytes<=134217728,"wrapper-plan");
  const response=await fetch(new URL(row.path,base),{redirect:"error",cache:"no-store"});
  check(response.ok&&response.body,"wrapper-fetch");
  const reader=response.body.getReader(),parts=[];let n=0;
  try{while(true){const x=await reader.read();if(x.done)break;n+=x.value.byteLength;
    if(n>row.sizeBytes){await reader.cancel();throw Error("fixture-wrapper-extent");}parts.push(x.value);}}
  finally{reader.releaseLock();}
  const raw=new Uint8Array(n);let at=0;for(const part of parts){raw.set(part,at);at+=part.byteLength;}
  await exact(raw,{bytes:row.sizeBytes,sha256:row.sha256},"wrapper");
  const url=URL.createObjectURL(new Blob([raw],{type:"text/javascript"}));
  try{return await import(url);}finally{URL.revokeObjectURL(url);}
}
function sameDescriptor(a,b){
  return a&&b&&a.value===b.value&&a.writable===b.writable&&a.configurable===b.configurable&&a.enumerable===b.enumerable;
}
// Forward the one real instantiate call transparently in this isolated
// trusted browser context. Observe only verified module bytes and the
// actual export's memory identity; restore the global immediately.
async function initializeObserved(mod,options){
  const row=options.approvedRecord.manifest.artifacts.find(a=>a.kind==="wasm-module");
  const original=Object.getOwnPropertyDescriptor(WebAssembly,"instantiate");
  check(row&&original&&typeof original.value==="function"&&original.configurable,"probe-unavailable");
  const found=[];
  function forwarding(...args){
    let copy=null;
    try{
      const candidate=args[0];
      if(candidate instanceof ArrayBuffer)copy=new Uint8Array(candidate).slice();
      else if(ArrayBuffer.isView(candidate)&&candidate.buffer instanceof ArrayBuffer)
        copy=new Uint8Array(candidate.buffer,candidate.byteOffset,candidate.byteLength).slice();
    }catch{}
    const native=Reflect.apply(original.value,this,args);
    // Return the unchanged native resolved result, with no product input,
    // import or export modification; failures remain the original failure.
    native.then(value=>{
      try{
        const instance=value instanceof WebAssembly.Instance?value:value.instance;
        found.push({moduleBytes:copy,instance,memory:instance?.exports.memory});
      }catch{found.push({});}
    },()=>{});
    return native;
  }
  let ready;
  Object.defineProperty(WebAssembly,"instantiate",{...original,value:forwarding});
  try{ready=await mod.initializeExchange(options);}
  finally{Object.defineProperty(WebAssembly,"instantiate",original);}
  check(sameDescriptor(Object.getOwnPropertyDescriptor(WebAssembly,"instantiate"),original),"probe-restoration");
  check(ready.kind==="ready","initialize");
  check(found.length===1&&found[0].instance instanceof WebAssembly.Instance&&found[0].memory instanceof WebAssembly.Memory
    &&found[0].moduleBytes instanceof Uint8Array,"probe-unavailable");
  await exact(found[0].moduleBytes,{bytes:row.sizeBytes,sha256:row.sha256},"probe-module");
  const memory=found[0].memory;
  check(memory.buffer instanceof ArrayBuffer&&memory.buffer.byteLength>0&&memory.buffer.byteLength%PAGE===0,"probe-nonshared");
  // Only this local fixture retains the memory object. No raw pointer,
  // memory byte/address or writable native buffer escapes to the binding.
  check(!("memory"in ready.binding)&&!("wasm"in ready.binding)&&!("exports"in ready.binding),"no-public-memory");
  return {binding:ready.binding,memory,probe:{matchedInstances:1,restored:true,moduleBytes:row.sizeBytes,moduleSha256:row.sha256}};
}
function context(binding,handle,stamp,revision){
  const c=ok(binding.readContext(handle),"context");
  eq([c.stamp,c.baseRevision,c.revision,c.schemaId,c.schemaVersion,c.validationProfile,c.segmentationProfile],
    [String(stamp),String(revision),String(revision),"solace.review-core",1,"core-validation-v1","uax29-17.0.0-default-egc"],"context-fields");
  check(c.lineage!==null&&typeof c.lineage==="object","lineage-token");return c;
}
function plainContext(c){const {lineage,...rest}=c;return rest;}
function stableContext(a,b,label){eq(plainContext(a),plainContext(b),label);check(a.lineage===b.lineage,label+"-lineage");}
function successor(current,result,label){stableContext(current,{...result,baseRevision:result.revision},label);}
function externalOwned(raw,memory,label){
  check(raw instanceof Uint8Array&&raw.buffer instanceof ArrayBuffer&&raw.buffer!==memory.buffer&&raw.byteLength>0,label+"-owned");
}
function join(chunks,total){
  const data=new Uint8Array(total);let offset=0;
  for(const raw of chunks){data.set(raw,offset);offset+=raw.byteLength;}
  eq(offset,total,"join-extent");return data;
}
async function collect(binding,start,pin,memory,label,stamp,rev,kind){
  eq(start.total,pin.bytes,label+"-total");
  eq([start.context.stamp,start.context.baseRevision,start.context.revision],[String(stamp),String(rev),String(rev)],label+"-context");
  const oldRefs=[],pieces=[];let offset=0,index=0;
  while(offset<start.total){
    const part=binding.readChunk(start.transfer,index);
    check(part.kind==="chunk"&&part.index===index&&part.total===start.total,label+"-part");
    const extent=Math.min(CHUNK,start.total-offset);
    eq(part.bytes.byteLength,extent,label+"-extent"); externalOwned(part.bytes,memory,label);
    check(!oldRefs.some(raw=>raw.buffer===part.bytes.buffer),label+"-independent-buffers");
    oldRefs.push(part.bytes); offset+=extent; eq(part.end,offset===start.total,label+"-end");
    pieces.push({index,...await witness(part.bytes)});index++;
  }
  const end=binding.completeTransfer(start.transfer);
  check(end.kind==="complete"&&end.total===start.total,label+"-complete");
  stableContext(end.context,start.context,label+"-complete-context");
  check(kind==="snapshot"?end.completion!==null:end.completion===null,label+"-completions");
  const joined=join(oldRefs,start.total);await exact(joined,pin,label);
  if(pin.chunks)eq(pieces.map(({index,...v})=>v),pin.chunks,label+"-chunk-digests");
  return {oldRefs,pieces,pin,completion:end.completion,context:plainContext(end.context)};
}
async function retained(c,memory,label){
  for(const raw of c.oldRefs)externalOwned(raw,memory,label);
  const now=await Promise.all(c.oldRefs.map(async(raw,index)=>({index,...await witness(raw)})));
  eq(now,c.pieces,label+"-retained-chunks");
  await exact(join(c.oldRefs,c.pin.bytes),c.pin,label+"-retained");
  return {bytes:c.pin.bytes,sha256:c.pin.sha256,chunks:now,context:c.context};
}
async function patch(binding,result,expected,memory,label,stamp,rev){
  check(result.kind==="accepted"&&result.projection==="compact",label+"-changed");
  const raw=ok(binding.readPatchBytes(result),label+"-raw");externalOwned(raw,memory,label);
  const decoded=ok(binding.readPatch(result),label+"-decoded");
  eq([result.context.stamp,result.context.revision,result.byteLength,decoded.kind,decoded.records.length],
    [String(stamp),String(rev),expected.byteLength,"changed",1],label+"-outcome");
  stableContext(decoded.context,result.context,label+"-context");
  await exact(raw,await witness(expected),label);
  return raw;
}
async function historicalPatch(binding,result,held,pin,memory,label){
  externalOwned(held,memory,label);await exact(held,pin,label+"-held");
  const reread=ok(binding.readPatchBytes(result),label+"-reread");
  externalOwned(reread,memory,label);check(reread.buffer!==held.buffer,label+"-fresh-copy");
  await exact(reread,pin,label+"-reread");
  return {...await witness(held),context:plainContext(result.context)};
}
const validLength=n=>Number.isSafeInteger(n)&&n>0&&n%PAGE===0;
window.runBufferLifetime=async({approved,inputs,reference})=>{
  const base=new URL("/dist/",location.origin).href,mod=await trustedWrapper(approved,base);
  const {binding:b,memory,probe}=await initializeObserved(mod,{artifactBaseUrl:base,approvedRecord:approved,requestedFamilies:approved.manifest.actualFamilies.slice()});
  const source=n=>bytes(inputs[n]),small=source("small-before.json"),multi=source("multi.json");
  const rows=reference.deskExpected;
  function ref(stamp,revision){const x=[...rows.slice(0,5),reference.reopenedD].find(x=>x.stamp===stamp&&x.revision===revision);
    check(x,"reference-context");return x;}
  const projection=(s,r)=>{const x=ref(s,r);return {bytes:x.sps1Bytes,sha256:x.sps1Sha256};};
  const portable=(s,r)=>{const x=ref(s,r);return {bytes:x.portableBytes,sha256:x.portableSha256};};
  async function snap(h,s,r,label){return collect(b,started(b.beginSnapshot(h),label+"-begin"),projection(s,r),memory,label,s,r,"snapshot");}
  async function exp(h,s,r,label){return collect(b,started(b.beginExport(h,target),label+"-begin"),portable(s,r),memory,label,s,r,"export");}
  const count=n=>eq(ok(b.liveDocumentCount(),"live-count"),n,"live-count-value");

  const a=opened(b.openKnownPortable(small),"open-a"),other=opened(b.openKnownPortable(small),"open-b");
  count(2);const ac0=context(b,a,1,0),bc0=context(b,other,2,0);
  check(a!==other&&ac0.lineage!==bc0.lineage&&ac0.documentId===bc0.documentId,"independent-same-id");
  const first=b.dispatch(a,ac0.lineage,source("small-first.bin"));
  const oldPatch=await patch(b,first,source("small-first.scp1"),memory,"first-patch",1,1);
  let released=ok(b.readPatchBytes(first),"second-owned-copy");externalOwned(released,memory,"second-copy");
  check(released.buffer!==oldPatch.buffer,"patch-copy-separate");
  released[0]^=1; // caller-owned copy only
  const movedPatch=structuredClone(released,{transfer:[released.buffer]});
  eq(released.byteLength,0,"patch-caller-detached");eq(movedPatch.byteLength,199,"patch-moved-extent");
  check(await sha(movedPatch)!==reference.acceptedExactCompact.first.sha256,"edited-copy-only");
  released=null; // no forced GC or allocator/reclamation claim
  const a1=await snap(a,1,1,"a1-snapshot"),e1=await exp(a,1,1,"a1-export");
  const baselinePatch=await historicalPatch(b,first,oldPatch,reference.acceptedExactCompact.first,memory,"before-growth");
  const baselineSnap=await retained(a1,memory,"before-growth-snapshot"),baselineExport=await retained(e1,memory,"before-growth-export");
  successor(context(b,a,1,1),first.context,"actual-r1");
  stableContext(context(b,other,2,0),bc0,"other-before-growth");
  const oldBuffer=memory.buffer,privateView=new Uint8Array(oldBuffer,0,1);
  const before=oldBuffer.byteLength;check(validLength(before)&&privateView.byteLength===1,"probe-before");
  // This one-byte native private view is a LENGTH-only stale witness.
  // Never read its content, write it, or pass it to the public bridge.
  const begin=started(b.beginImport(target,multi.byteLength),"large-start");
  eq(begin.total,reference.largeC.portable.bytes,"large-start-total");
  const upload=[];let earlyDetach=null;
  for(let index=0,offset=0;offset<multi.byteLength;index++){
    let piece=multi.slice(offset,offset+CHUNK);
    const expected=reference.largeC.portable.chunks[index]; await exact(piece,expected,"large-input");
    const n=piece.byteLength,accepted=ok(b.pushImportChunk(begin.transfer,index,piece),"large-push");
    offset+=n;eq([accepted.received,accepted.total,accepted.end],[offset,multi.byteLength,offset===multi.byteLength],"large-upload-state");
    upload.push(await witness(piece));
    if(index===0){
      const moved=structuredClone(piece,{transfer:[piece.buffer]});
      eq(piece.byteLength,0,"early-upload-view-detached");await exact(moved,expected,"early-upload-moved");
      earlyDetach={detachedBytes:piece.byteLength,moved:await witness(moved)};
      piece=null; // actual native upload keeps its own bytes between calls
    }
  }
  const preview=b.previewImport(begin.transfer);check(preview.kind==="previewed"&&preview.pending!==null&&preview.summary.hostAdmission==="known-pending"&&preview.summary.coverage==="complete","large-preview");
  count(2);const c=opened(b.acceptImport(preview.pending),"large-accept");count(3);
  const cc=context(b,c,3,0);eq(cc.documentId,"qa-exchange1","large-doc");
  eq(ok(b.readMetadata(c),"large-model").rootCount,20000,"large-root-count");
  const cSnap=await collect(b,started(b.beginSnapshot(c),"large-snapshot"),reference.largeC.stamp3revision0,memory,"large-snapshot",3,0,"snapshot");
  const cExp=await collect(b,started(b.beginExport(c,target),"large-export"),reference.largeC.portable,memory,"large-export",3,0,"export");
  const naturalAfter=memory.buffer.byteLength;check(validLength(naturalAfter)&&naturalAfter>=before,"probe-natural-length");
  let mechanism="natural-verified-bulk-operation",growPreviousPages=null;
  if(naturalAfter===before){
    // Explicitly authorized single-page deliberate fixture-only fallback on
    // this SAME actual matched module; no production function or byte write.
    mechanism="deliberate-matched-module-one-page";
    try{growPreviousPages=memory.grow(1);}catch{throw Error("fixture-probe-growth-unavailable");}
    eq(growPreviousPages,before/PAGE,"probe-grow-previous");
    eq(memory.buffer.byteLength,before+PAGE,"probe-grow-exact-page");
  }
  const after=memory.buffer.byteLength;
  check(validLength(after)&&after>before&&memory.buffer!==oldBuffer,"probe-growth-observed");
  const staleLength=privateView.byteLength;eq(staleLength,0,"private-view-detached");
  eq(oldBuffer.byteLength,0,"old-buffer-detached");
  let invalidReuse=false;
  try{invalidReuse=privateView.subarray(0,1).byteLength===0;}catch(e){invalidReuse=e instanceof TypeError;}
  check(invalidReuse,"private-view-invalid-reuse");
  eq(new Uint8Array(memory.buffer,0,1).byteLength,1,"fresh-view-length-only");

  const afterGrowthPatch=await historicalPatch(b,first,oldPatch,reference.acceptedExactCompact.first,memory,"after-growth");
  const afterGrowthSnap=await retained(a1,memory,"after-growth-snapshot"),afterGrowthExport=await retained(e1,memory,"after-growth-export");
  const preservedC=await retained(cSnap,memory,"large-snapshot-retained"), preservedExportC=await retained(cExp,memory,"large-export-retained");
  const partial=started(b.beginSnapshot(c),"partial-start"),partialChunk=b.readChunk(partial.transfer,0);
  check(partialChunk.kind==="chunk"&&!partialChunk.end,"partial-chunk");externalOwned(partialChunk.bytes,memory,"partial");
  await exact(partialChunk.bytes,reference.largeC.stamp3revision0.chunks[0],"partial-reference");
  const heldPartial=partialChunk.bytes;closed(b.close(c),"close-large");
  refused(b.readChunk(partial.transfer,1),"invalid-transfer","partial-canceled");count(2);
  await exact(heldPartial,reference.largeC.stamp3revision0.chunks[0],"partial-owned-after-close");

  // Successive actual edit uses generated storage after actual growth.
  const currentA=context(b,a,1,1);const next=b.dispatch(a,currentA.lineage,source("small-second.bin"));
  const patch2=await patch(b,next,source("small-second.scp1"),memory,"second-patch",1,2);
  const a2=await snap(a,1,2,"a2-snapshot"),e2=await exp(a,1,2,"a2-export");
  successor(context(b,a,1,2),next.context,"actual-r2");
  eq(b.checkPatchContinuity(bc0,first),{kind:"gap",reason:"wrong-scope"},"foreign-result-scope");
  stableContext(context(b,other,2,0),bc0,"b-independent-before-detach");
  const b0=await snap(other,2,0,"b0-unchanged");
  const b0Export=await exp(other,2,0,"b0-portable");
  const command=source("other-first.bin"),commandPin=rows[5];
  await exact(command,{bytes:commandPin.stamp2ReboundBytes,sha256:commandPin.stamp2ReboundSha256},"b-command");
  const movedCommand=structuredClone(command,{transfer:[command.buffer]});
  eq(command.byteLength,0,"detached-valid-input");await exact(movedCommand,{bytes:commandPin.stamp2ReboundBytes,sha256:commandPin.stamp2ReboundSha256},"moved-valid-input");
  const negative=refused(b.dispatch(other,bc0.lineage,command),"dispatch-rejected","detached-input-typed");
  eq(negative,{code:"dispatch-rejected",phase:"wire",class:"malformed-data",reason:"invalid-field-shape",profile:"wasm-bridge-v1"},"detached-diagnostic");
  stableContext(context(b,other,2,0),bc0,"detached-no-revision");
  const afterReject=await exp(other,2,0,"detached-no-document-change");
  const b1Result=b.dispatch(other,bc0.lineage,movedCommand);
  const b1Patch=await patch(b,b1Result,source("other-first.scp1"),memory,"moved-command-edits-b",2,1);
  const b1=await snap(other,2,1,"b1-snapshot"),b1Export=await exp(other,2,1,"b1-export");
  successor(context(b,a,1,2),next.context,"b-does-not-edit-a");

  // Actual close then fresh same-lexical document, distinct stamp/lineage.
  closed(b.close(a),"close-a");count(1);
  refused(b.readContext(a),"invalid-handle","stale-a");
  refused(b.dispatch(a,ac0.lineage,source("small-first.bin")),"invalid-handle","stale-a-dispatch");
  const d=opened(b.openKnownPortable(small),"reopen");count(2);
  const dc=context(b,d,4,0);check(dc.documentId===ac0.documentId&&dc.lineage!==ac0.lineage&&d!==a,"fresh-reopen");
  refused(b.dispatch(d,ac0.lineage,source("small-first.bin")),"invalid-handle","retired-lineage-cannot-target-reopen");
  const d0=await snap(d,4,0,"fresh-reopen-snapshot"),dExport=await exp(d,4,0,"fresh-reopen-export");
  successor(context(b,other,2,1),b1Result.context,"reopen-does-not-edit-b");
  const afterClosePatch=await historicalPatch(b,first,oldPatch,reference.acceptedExactCompact.first,memory,"after-close");
  const afterCloseSnap=await retained(a1,memory,"after-close-snapshot"),afterCloseExport=await retained(e1,memory,"after-close-export");
  closed(b.close(d),"close-reopen");closed(b.close(other),"close-b");count(0);closed(b.teardown(),"teardown");
  count(0);
  const endPatch=await historicalPatch(b,first,oldPatch,reference.acceptedExactCompact.first,memory,"after-teardown");
  const endSnap=await retained(a1,memory,"after-teardown-snapshot"),endExport=await retained(e1,memory,"after-teardown-export");
  const endSecond=await historicalPatch(b,next,patch2,reference.acceptedExactCompact.second,memory,"second-after-teardown");
  const bResult=await historicalPatch(b,b1Result,b1Patch,{bytes:rows[6].stamp2ReboundBytes,sha256:rows[6].stamp2ReboundSha256},memory,"b-after-teardown");
  await exact(heldPartial,reference.largeC.stamp3revision0.chunks[0],"partial-owned-after-teardown");
  eq([afterGrowthPatch,afterClosePatch,endPatch],[baselinePatch,baselinePatch,baselinePatch],"historical-patch-all-boundaries");
  eq([afterGrowthSnap,afterCloseSnap,endSnap],[baselineSnap,baselineSnap,baselineSnap],"historical-snapshot-all-boundaries");
  eq([afterGrowthExport,afterCloseExport,endExport],[baselineExport,baselineExport,baselineExport],"historical-export-all-boundaries");
  return {
    probe,growth:{beforeBytes:before,naturalAfterBytes:naturalAfter,afterBytes:after,mechanism,growPreviousPages,
      oldViewBeforeBytes:1,oldViewAfterBytes:staleLength,oldBufferAfterBytes:oldBuffer.byteLength,bufferChanged:true,invalidReuseObserved:invalidReuse,freshViewBytes:1},
    owned:{baseline:{patch:baselinePatch,snapshot:baselineSnap,export:baselineExport},
      afterGrowth:{patch:afterGrowthPatch,snapshot:afterGrowthSnap,export:afterGrowthExport},
      afterClose:{patch:afterClosePatch,snapshot:afterCloseSnap,export:afterCloseExport},
      afterTeardown:{patch:endPatch,snapshot:endSnap,export:endExport},
      second:{patch:endSecond,snapshot:await retained(a2,memory,"a2-final"),export:await retained(e2,memory,"a2-export-final")},
      callerCopyDetached:true},
    large:{upload,earlyDetach,snapshot:preservedC,export:preservedExportC,partialAfterTeardown:await witness(heldPartial)},
    other:{wrongScope:true,detachedInputBytes:command.byteLength,diagnostic:negative,movedValid:await witness(movedCommand),
      before:await retained(b0,memory,"b0-final"),beforeExport:await retained(b0Export,memory,"b0-export-final"),
      afterRejection:await retained(afterReject,memory,"b-refusal-final"),accepted: bResult,
      after:await retained(b1,memory,"b1-final"),afterExport:await retained(b1Export,memory,"b1-export-final")},
    reopen:{stamp:dc.stamp,revision:dc.revision,staleRetiredRefused:true,snapshot:await retained(d0,memory,"reopen-final"),export:await retained(dExport,memory,"reopen-export-final")},
    actualLiveAfterTeardown:0
  };
};
