// Actual emitted ABI5 only. Independent fixture bytes and expected hashes
// are admitted before execution; no native mocks or renderer dependency.
const enc=new TextEncoder(),dec=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
const MAX_CHUNK=1048576;
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const check=(condition,label)=>{if(!condition)throw Error("fixture-"+label);};
const eq=(a,b,label)=>check(JSON.stringify(a)===JSON.stringify(b),label);
const hex=b=>Array.from(b,x=>x.toString(16).padStart(2,"0")).join("");
const sha=async b=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",b)));
const bytes=x=>Uint8Array.from(atob(x),c=>c.charCodeAt(0));
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
const opened=(r,label)=>{check(r.kind==="opened",label);return r.handle;};
const started=(r,label)=>{check(r.kind==="started",label);return r;};
const refused=(r,code,label)=>{check(r.kind==="refused"&&r.diagnostic.code===code,label);return r.diagnostic;};
const closed=(r,label)=>check(r.kind==="closed",label);
const contextOnly=c=>{const {lineage,...rest}=c;check(lineage!==null&&typeof lineage==="object","lineage");return rest;};
const normalized=v=>Array.isArray(v)?v.map(normalized):v!==null&&typeof v==="object"?Object.fromEntries(Object.keys(v).sort().map(k=>[k,normalized(v[k])])):v;
async function trustedWrapper(approved,base){
  const row=approved.manifest.artifacts.find(r=>r.kind==="js-wrapper");
  const response=await fetch(new URL(row.path,base),{cache:"no-store",redirect:"error"});
  check(response.ok&&response.body&&row.sizeBytes>0&&row.sizeBytes<=134217728,"wrapper-fetch");
  const reader=response.body.getReader(),chunks=[];let n=0;
  try{while(true){const x=await reader.read();if(x.done)break;n+=x.value.byteLength;check(n<=row.sizeBytes,"wrapper-extent");chunks.push(x.value);}}
  finally{reader.releaseLock();}
  check(n===row.sizeBytes,"wrapper-length");
  const all=new Uint8Array(n);let at=0;for(const chunk of chunks){all.set(chunk,at);at+=chunk.byteLength;}
  eq(await sha(all),row.sha256,"wrapper-integrity");
  const url=URL.createObjectURL(new Blob([all],{type:"text/javascript"}));
  try{return await import(url);}finally{URL.revokeObjectURL(url);}
}
async function exactBytes(raw,pin,label){
  eq(raw.byteLength,pin.bytes,label+"-bytes");eq(await sha(raw),pin.sha256,label+"-sha");
}
function inspectProjection(raw){
  // Independent literal SPS1 parser for the actual small/rich capture.
  const v=new DataView(raw.buffer,raw.byteOffset,raw.byteLength);let p=0;
  const take=n=>{check(n>=0&&p+n<=raw.byteLength,"sps-extent");const at=p;p+=n;return at;};
  const u8=()=>v.getUint8(take(1)),u16=()=>v.getUint16(take(2),true),u32=()=>v.getUint32(take(4),true),u64=()=>v.getBigUint64(take(8),true).toString();
  const str=n=>dec.decode(raw.subarray(take(n),p));
  const id=()=>{const n=u16();check(n>0&&n<=256,"sps-id");return str(n);};
  eq(str(4),"SPS1","sps-magic");eq([u16(),u16(),u32()],[1,0,raw.byteLength],"sps-frame");
  const stamp=u64(),documentId=id(),schemaId=id(),schemaVersion=u32(),validationProfile=id(),segmentationProfile=id(),revision=u64();
  const rootCount=u32();check(rootCount<=100000,"root-bound");
  const rootChildIds=[];for(let i=0;i<rootCount;i++)rootChildIds.push(id());
  const blockCount=u32();check(blockCount<=100000,"block-bound");
  const blocks=[];
  for(let i=0;i<blockCount;i++){
    const blockId=id(),typeTag=u8(),level=u8(),count=u32();
    check(typeTag<=2&&count<=100000,"sps-type-child");
    const childIds=[];for(let j=0;j<count;j++)childIds.push(id());
    const row={blockId,childIds,properties:typeTag===2?{level}:{},type:["group","paragraph","heading"][typeTag]};
    const textLength=u32();check(textLength<=1048576,"sps-text");const text=str(textLength),runCount=u32();
    check(runCount<=textLength,"sps-runs");
    const markRuns=[];for(let j=0;j<runCount;j++){
      const startByte=u32(),endByte=u32(),bits=u8();check(bits>0&&bits<=3,"sps-mark");
      markRuns.push({startByte,endByte,marks:[...(bits&1?["bold"]:[]),...(bits&2?["emphasis"]:[])]});
    }
    if(typeTag===0)check(textLength===0&&runCount===0&&level===0,"sps-group");
    else{row.text=text;row.markRuns=markRuns;}
    blocks.push(row);
  }
  eq(p,raw.byteLength,"sps-complete");
  return {stamp,documentId,schemaId,schemaVersion,validationProfile,segmentationProfile,revision,rootChildIds,blocks};
}
function expectModel(projected,source,stamp,revision){
  const expected=JSON.parse(dec.decode(source));
  eq([projected.stamp,projected.revision,projected.documentId,projected.schemaId,projected.schemaVersion,projected.validationProfile,projected.segmentationProfile],
    [stamp,revision,expected.documentId,expected.schema.id,expected.schema.version,expected.validationProfile,expected.segmentationProfile],"projection-context");
  eq(normalized(projected.rootChildIds),normalized(expected.rootChildIds),"projection-roots");
  eq(normalized(projected.blocks),normalized(expected.blocks),"projection-exact-model");
}
async function receive(binding,start,pin,label){
  eq(start.total,pin.bytes,label+"-total");
  const data=new Uint8Array(start.total),chunks=[];let offset=0,index=0;
  while(offset<start.total){
    const chunk=binding.readChunk(start.transfer,index);
    check(chunk.kind==="chunk"&&chunk.index===index&&chunk.total===start.total,label+"-chunk");
    const expected=Math.min(MAX_CHUNK,start.total-offset);
    eq(chunk.bytes.byteLength,expected,label+"-chunk-size");
    data.set(chunk.bytes,offset);offset+=expected;
    eq(chunk.end,offset===start.total,label+"-end");
    chunks.push({index,bytes:expected,sha256:await sha(chunk.bytes)});index++;
  }
  await exactBytes(data,pin,label);
  const end=binding.completeTransfer(start.transfer);check(end.kind==="complete"&&end.total===start.total,label+"-complete");
  eq(contextOnly(end.context),contextOnly(start.context),label+"-context");
  refused(binding.readChunk(start.transfer,0),"invalid-transfer",label+"-completed-token");
  const witness={bytes:data.byteLength,sha256:await sha(data),context:contextOnly(end.context),chunks,...(data.byteLength<=1024?{hex:hex(data)}:{})};
  return {data,end,witness};
}
async function upload(binding,source,copyMutation=false){
  const start=started(binding.beginImport(target,source.byteLength),"upload-begin");
  let at=0,i=0;
  while(at<source.byteLength){
    const chunk=new Uint8Array(source.subarray(at,at+MAX_CHUNK));
    const reply=ok(binding.pushImportChunk(start.transfer,i,chunk),"upload-chunk");
    at+=chunk.byteLength;i++;
    eq(reply,{received:at,total:source.byteLength,end:at===source.byteLength},"upload-progress");
    if(copyMutation)chunk.fill(0);
  }
  return start;
}
function denseCommand(){
  const out=new Uint8Array(16777194),v=new DataView(out.buffer);let at=0;
  const u8=x=>{v.setUint8(at,x);at++;},u16=x=>{v.setUint16(at,x,true);at+=2;},u32=x=>{v.setUint32(at,x,true);at+=4;},u64=x=>{v.setBigUint64(at,BigInt(x),true);at+=8;};
  const raw=b=>{out.set(b,at);at+=b.length;},id=s=>{const b=enc.encode(s);u16(b.length);raw(b);};
  raw(enc.encode("SDP1"));u16(1);u16(0);u32(out.length);u64(1);id("doc-patch-cap");id("solace.review-core");u32(1);id("core-validation-v1");id("uax29-17.0.0-default-egc");u64(0);u8(0);u8(0);u16(2);
  for(const [index,name,n,runs] of [[0,"pA",1048576,1048576],[1,"pB",1048553,582524]]){
    u8(1);const len=at;u32(0);const start=at;u8(0);u32(index);id(name);u8(1);u8(0);u32(n);
    out.fill(97,at,at+n);at+=n;u32(runs);
    for(let i=0;i<runs;i++){u32(i);u32(i+1);u8(1+i%2);}
    v.setUint32(len,at-start,true);
  }
  eq(at,out.length,"dense-command-extent");return out;
}
function denseFollowup(){
  const pieces=[];const raw=b=>pieces.push(...b),u8=n=>pieces.push(n),u16=n=>{const b=new Uint8Array(2);new DataView(b.buffer).setUint16(0,n,true);raw(b);},u32=n=>{const b=new Uint8Array(4);new DataView(b.buffer).setUint32(0,n,true);raw(b);},u64=n=>{const b=new Uint8Array(8);new DataView(b.buffer).setBigUint64(0,BigInt(n),true);raw(b);},id=s=>{const b=enc.encode(s);u16(b.length);raw(b);};
  raw(enc.encode("SDP1"));u16(1);u16(0);u32(0);u64(1);id("doc-patch-cap");id("solace.review-core");u32(1);id("core-validation-v1");id("uax29-17.0.0-default-egc");u64(1);u8(0);u8(0);u16(1);
  u8(1);u32(20);u8(0);u32(2);id("pC");u8(1);u8(0);u32(1);u8(120);u32(0);
  const out=new Uint8Array(pieces);new DataView(out.buffer).setUint32(8,out.length,true);return out;
}
window.runExchangeCase=async({mode,approved,inputs,exchangePins,dense})=>{
  const base=new URL("/case/"+mode+"/dist/",location.origin).href;
  const mod=await trustedWrapper(approved,base);
  const options=()=>({artifactBaseUrl:base,approvedRecord:approved,requestedFamilies:approved.manifest.actualFamilies.slice()});
  async function init(){const r=await mod.initializeExchange(options());check(r.kind==="ready","initialize-exchange");return r.binding;}
  const source=k=>bytes(inputs[k]),pin=k=>exchangePins[k];
  if(mode==="canonical-exchange"){
    const b=await init(),canonical=source("nested-canonical.json"),noncanonical=source("nested-input.json");
    const h=opened(b.openKnownPortable(canonical),"original");
    const start=started(b.beginSnapshot(h),"initial-capture");
    const captured=await receive(b,start,pin("nested-r0.sps1"),"nested-sps");
    expectModel(inspectProjection(captured.data),canonical,"1","0");
    const adopted=ok(b.adoptSnapshot(h,captured.end.completion),"initial-adopt");
    eq(adopted.revision,"0","adoption-no-edit");
    const exported=await receive(b,started(b.beginExport(h,target),"original-export"),pin("nested-canonical.json"),"original-portable");
    const canceled=await upload(b,noncanonical,true);
    const p=b.previewImport(canceled.transfer);
    check(p.kind==="previewed"&&p.pending===canceled.transfer&&p.summary.hostAdmission==="known-pending","actual-preview");
    eq(p.summary.sourceByteLength,noncanonical.byteLength,"preview-source-size");
    eq(p.summary.outcome,"validated-compatible","preview-outcome");eq(p.summary.coverage,"complete","preview-coverage");
    eq(p.summary.digestStatus,"not-computed","preview-digest");
    eq(ok(b.liveDocumentCount(),"pre-cancel"),1,"no-preview-admission");
    eq(b.cancelTransfer(p.pending).kind,"canceled","cancel-preview");
    refused(b.acceptImport(p.pending),"invalid-transfer","cancel-prevents-accept");
    const uploaded=await upload(b,noncanonical,true),pending=b.previewImport(uploaded.transfer);
    check(pending.kind==="previewed"&&pending.summary.hostAdmission==="known-pending","second-preview");
    const fresh=opened(b.acceptImport(pending.pending),"explicit-accept");
    eq(ok(b.liveDocumentCount(),"two-live"),2,"different-live");
    const freshSnap=await receive(b,started(b.beginSnapshot(fresh),"fresh-capture"),pin("nested-fresh-r0.sps1"),"fresh-sps");
    expectModel(inspectProjection(freshSnap.data),canonical,"2","0");
    refused(b.adoptSnapshot(h,freshSnap.end.completion),"invalid-transfer","wrong-completion-owner");
    eq(ok(b.adoptSnapshot(fresh,freshSnap.end.completion),"fresh-adopt").stamp,"2","fresh-lineage");
    const freshExport=await receive(b,started(b.beginExport(fresh,target),"fresh-export"),pin("nested-canonical.json"),"fresh-portable");
    eq(ok(b.readText(h,"P1"),"old-model"),"line\n\"\\end","original-unchanged");
    closed(b.close(h),"original-close");closed(b.close(fresh),"fresh-close");closed(b.teardown(),"teardown");
    await exactBytes(captured.data,pin("nested-r0.sps1"),"historical-owned");
    return {preview:p.summary,canceledNoAdmission:true,original:captured.witness,originalExport:exported.witness,fresh:freshSnap.witness,freshExport:freshExport.witness,originalUnchanged:true,liveAfterClose:0};
  }
  if(mode==="gap-recovery-and-stale"){
    const b=await init(),h=opened(b.openKnownPortable(source("small-before.json")),"small-open");
    const held=ok(b.readContext(h),"initial-held");
    const first=b.dispatch(h,held.lineage,source("small-first.bin"));check(first.kind==="accepted"&&first.projection==="compact","first-actual");
    const second=b.dispatch(h,held.lineage,source("small-second.bin"));check(second.kind==="accepted"&&second.projection==="compact","second-actual");
    eq(b.checkPatchContinuity(held,second),{kind:"gap",reason:"wrong-base"},"missed-gap");
    const start=started(b.beginSnapshot(h),"recovery-start");
    refused(b.readChunk(start.transfer,1),"transfer-sequence","wrong-sequence");
    refused(b.dispatch(h,held.lineage,source("small-third.bin")),"dispatch-busy","origin-busy");
    const captured=await receive(b,start,pin("small-r2.sps1"),"r2-capture");
    expectModel(inspectProjection(captured.data),source("small-second.json"),"1","2");
    const recovered=ok(b.adoptSnapshot(h,captured.end.completion),"explicit-r2-adoption");eq(recovered.revision,"2","adopt-r2");
    refused(b.adoptSnapshot(h,captured.end.completion),"invalid-transfer","single-use-completion");
    const third=b.dispatch(h,recovered.lineage,source("small-third.bin"));check(third.kind==="accepted"&&third.projection==="compact","third-actual");
    eq(b.checkPatchContinuity(recovered,third),{kind:"contiguous-to-stage"},"post-resnapshot-contiguous");
    const actualText=ok(b.readText(h,"p000500"),"actual-third-text");
    eq(actualText,"Entry 000500 seed 20261228!?#","actual-third-value");
    // Independently stage the genuine emitted local patch against the
    // complete captured source model before acknowledging its carry.
    const local=ok(b.readPatch(third),"third-actual-patch");
    check(local.kind==="changed"&&local.records.length===1,"third-one-record");
    const edit=local.records[0];
    eq([edit.kind,edit.id,edit.startByte,edit.endByte,edit.insertedText,edit.markAdjustments],
      ["TextSplice","p000500",28,28,"#",[]],"third-literal-fields");
    const staged=JSON.parse(dec.decode(source("small-second.json"))),row=staged.blocks.find(x=>x.blockId===edit.id);
    const before=enc.encode(row.text),add=enc.encode(edit.insertedText),after=new Uint8Array(before.length-(edit.endByte-edit.startByte)+add.length);
    after.set(before.subarray(0,edit.startByte));after.set(add,edit.startByte);
    after.set(before.subarray(edit.endByte),edit.startByte+add.length);row.text=dec.decode(after);
    await exactBytes(enc.encode(JSON.stringify(normalized(staged))),pin("small-r3.json"),"third-staged-model");
    const held3=ok(b.carryPatchContext(recovered,third),"carry-third");
    const stale=await receive(b,started(b.beginSnapshot(h),"r3-start"),pin("small-r3.sps1"),"r3-capture");
    const fourth=b.dispatch(h,held3.lineage,source("small-fourth.bin"));check(fourth.kind==="accepted"&&fourth.projection==="compact","fourth-actual");
    refused(b.adoptSnapshot(h,stale.end.completion),"stale-capture","actual-stale-complete");
    const r4=await receive(b,started(b.beginSnapshot(h),"r4-start"),pin("small-r4.sps1"),"r4-capture");
    eq(ok(b.adoptSnapshot(h,r4.end.completion),"r4-adopt").revision,"4","fresh-after-stale");
    eq(ok(b.readText(h,"p000500"),"r4-text"),"Entry 000500 seed 20261228!?#@","r4-actual");
    closed(b.close(h),"gap-close");closed(b.teardown(),"gap-teardown");
    await exactBytes(captured.data,pin("small-r2.sps1"),"historical-r2");
    return {missed:[first.context.revision,second.context.revision],heldBefore:held.revision,actualR2:captured.witness,afterAdopt:recovered.revision,third:third.context.revision,staleR3:stale.witness,freshR4:r4.witness,liveAfterClose:0};
  }
  if(mode==="unsupported-cancel-and-foreign"){
    const b=await init(),canonical=source("nested-canonical.json"),h=opened(b.openKnownPortable(canonical),"active");
    refused(b.beginExport(h,null),"missing-target","missing-export-target");
    refused(b.beginImport(null,canonical.byteLength),"missing-target","missing-import-target");
    const bulk=refused(b.beginImport(target,134217729),"exchange-bulk-limit","bulk-cap-plus-one");
    eq([bulk.class,bulk.reason,bulk.profile,bulk.limit],["quota-rejected","limit-exceeded","wasm-bridge-v1",{id:"bridge-bulk-bytes",maximum:134217728}],"bulk-limit-diagnostic");
    const malformed=refused(b.beginImport(target,-1),"exchange-invalid-extent","malformed-total");
    eq([malformed.class,malformed.reason,malformed.profile],["malformed-data","invalid-field-shape","wasm-bridge-v1"],"malformed-not-quota");
    const oversized=started(b.beginImport(target,1048577),"chunk-cap-start");
    const chunkLimit=refused(b.pushImportChunk(oversized.transfer,0,new Uint8Array(1048577)),"exchange-chunk-limit","observed-chunk-cap");
    eq([chunkLimit.class,chunkLimit.reason,chunkLimit.profile,chunkLimit.limit],["quota-rejected","limit-exceeded","wasm-bridge-v1",{id:"bridge-chunk-bytes",maximum:1048576}],"chunk-limit-diagnostic");
    refused(b.previewImport(oversized.transfer),"invalid-transfer","over-chunk-canceled");
    const short=started(b.beginImport(target,2),"short-start");
    const chunkExtent=refused(b.pushImportChunk(short.transfer,0,new Uint8Array(1)),"exchange-chunk-extent","wrong-exact-extent");
    eq([chunkExtent.class,chunkExtent.reason,chunkExtent.profile],["malformed-data","invalid-field-shape","wasm-bridge-v1"],"wrong-extent-not-quota");
    const wrong=refused(b.beginExport(h,{...target,formatVersion:2}),"portable-encode-rejected","bad-target");
    eq(wrong.reason,"unsupported-format-version","exact-target-reason");
    const bad=await upload(b,source("unsupported-version-input.json")),badPreview=b.previewImport(bad.transfer);
    check(badPreview.kind==="previewed"&&badPreview.pending===null&&badPreview.summary.outcome==="rejected-unsupported","bad-version-preview");
    eq(badPreview.summary.diagnostic.reason,"unsupported-format-version","actual-codec-version");
    refused(b.acceptImport(bad.transfer),"invalid-transfer","bad-version-no-adoption");
    const opaque=await upload(b,source("opaque-nested-noncanonical-input.json")),opaquePreview=b.previewImport(opaque.transfer);
    check(opaquePreview.kind==="previewed"&&opaquePreview.pending===null,"opaque-pending");
    eq([opaquePreview.summary.outcome,opaquePreview.summary.coverage,opaquePreview.summary.hostAdmission,opaquePreview.summary.findingCount],
      ["inspection-only-preserved","complete","preservation-required",3],"actual-opaque-inert");
    refused(b.acceptImport(opaque.transfer),"invalid-transfer","opaque-no-adoption");
    const truncated=started(b.beginImport(target,canonical.byteLength),"truncated-start");
    refused(b.previewImport(truncated.transfer),"transfer-incomplete","truncated-preview");
    const other=await init(),otherHandle=opened(other.openKnownPortable(canonical),"other-open");
    const otherCapture=started(other.beginSnapshot(otherHandle),"other-capture"),ownCapture=started(b.beginSnapshot(h),"own-capture");
    refused(b.readChunk(otherCapture.transfer,0),"invalid-transfer","foreign-token");
    refused(b.cancelTransfer(otherCapture.transfer),"invalid-transfer","foreign-cancel");
    const own=await receive(b,ownCapture,pin("nested-r0.sps1"),"own-capture");
    const separate=await receive(other,otherCapture,pin("nested-r0.sps1"),"other-capture");
    refused(b.adoptSnapshot(h,separate.end.completion),"invalid-transfer","foreign-completion");
    eq(ok(b.adoptSnapshot(h,own.end.completion),"own-adopt").revision,"0","own-unchanged");
    const exportBeforeClose=await receive(b,started(b.beginExport(h,target),"refusal-export"),pin("nested-canonical.json"),"unchanged-portable");
    eq(ok(b.liveDocumentCount(),"active-count"),1,"no-new-live");
    closed(b.close(h),"close-active");closed(other.close(otherHandle),"close-other");closed(b.teardown(),"teardown-active");closed(other.teardown(),"teardown-other");
    return {bulk,malformed,chunkLimit,chunkExtent,wrong,badVersion:badPreview.summary,opaque:opaquePreview.summary,originalUnchanged:exportBeforeClose.witness,foreignHeld:true,liveAfterClose:0};
  }
  if(mode==="multi-chunk-transfer"){
    const b=await init(),doc=source("multi.json"),begin=await upload(b,doc,true);
    const p=b.previewImport(begin.transfer);check(p.kind==="previewed"&&p.summary.hostAdmission==="known-pending","multi-preview");
    const h=opened(b.acceptImport(p.pending),"multi-accept");
    eq(ok(b.readMetadata(h),"multi-model").rootCount,20000,"multi-count");
    const projected=await receive(b,started(b.beginSnapshot(h),"multi-snapshot"),pin("multi-r0.sps1"),"multi-snapshot");
    expectModel(inspectProjection(projected.data),doc,"1","0");
    const held=ok(b.adoptSnapshot(h,projected.end.completion),"multi-adopt");eq(held.revision,"0","multi-initial");
    const exported=await receive(b,started(b.beginExport(h,target),"multi-export"),pin("multi.json"),"multi-portable");
    const unfinished=started(b.beginSnapshot(h),"unfinished-snapshot");
    const old=b.readChunk(unfinished.transfer,0);check(old.kind==="chunk"&&!old.end,"partial");
    closed(b.close(h),"multi-close");refused(b.readChunk(unfinished.transfer,1),"invalid-transfer","close-cancels-unread");
    closed(b.teardown(),"multi-teardown");
    eq(await sha(old.bytes),projected.witness.chunks[0].sha256,"owned-partial-historical");
    return {preview:p.summary,uploadBytes:doc.byteLength,uploadChunkBytes:[1048576,1048576,523156],snapshot:projected.witness,exported:exported.witness,partialClose:true,liveAfterClose:0};
  }
  if(mode==="sticky-recovery-capture"){
    const b=await init(),h=opened(b.openKnownPortable(source("dense-empty.json")),"dense-open"),held=ok(b.readContext(h),"dense-held");
    const command=denseCommand();await exactBytes(command,dense.commandPlusOne,"dense-input");
    const result=b.dispatch(h,held.lineage,command);check(result.kind==="accepted"&&result.projection==="snapshot-required"&&result.reason==="delta-limit","actual-scr1");
    const raw=ok(b.readPatchBytes(result),"scr1");await exactBytes(raw,dense.expectedRecovery,"scr1");
    eq(b.carryPatchContext(held,result),{kind:"snapshot-required"},"fence-held");
    const received=await receive(b,started(b.beginSnapshot(h),"dense-capture"),pin("dense-r1.sps1"),"dense-sps");
    // Exact complete independently framed raw digest validates massive
    // canonical mark rows without expanding a huge JS object graph.
    eq(ok(b.readMarkRunCount(h,"pA"),"dense-runs-a"),1048576,"dense-runs-a");
    eq(ok(b.readMarkRunCount(h,"pB"),"dense-runs-b"),582524,"dense-runs-b");
    const adopted=ok(b.adoptSnapshot(h,received.end.completion),"dense-adopt");eq(adopted.revision,"1","dense-adopt-revision");
    const followup=b.dispatch(h,adopted.lineage,denseFollowup());check(followup.kind==="accepted"&&followup.projection==="compact","dense-next");
    eq(b.checkPatchContinuity(adopted,followup),{kind:"contiguous-to-stage"},"actual-fence-cleared");
    eq(ok(b.readText(h,"pC"),"dense-next-value"),"x","dense-next-value");
    closed(b.close(h),"dense-close");closed(b.teardown(),"dense-teardown");
    return {acceptedRecovery:{bytes:raw.byteLength,sha256:await sha(raw),revision:result.context.revision},capture:received.witness,explicitAdoption:adopted.revision,actualNext:followup.context.revision,liveAfterClose:0};
  }
  if(mode==="profile-mismatch"){
    for(const method of ["initializeBootstrap","initializeHandles","initializeDispatch","initializePatches"]){
      refused(await mod[method](options()),"unsupported-bootstrap-family","previous-profile");
    }
    refused(await mod.initializeExchange({...options(),requestedFamilies:[...approved.manifest.actualFamilies,"dispatch"]}),"unsupported-bootstrap-family","full-scope");
    const b=await init();eq(ok(b.liveDocumentCount(),"initial-live"),0,"zero-initial");closed(b.teardown(),"profile-close");return {previousRefusals:4,fullRefused:true,liveAfterClose:0};
  }
  throw Error("fixture-unknown-case");
};
