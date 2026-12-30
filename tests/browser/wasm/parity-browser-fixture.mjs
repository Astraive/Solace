// Trusted local verification procedure. Captures actual emitted sealed
// and ordinary ABI5 observations separately; never reconstructs history.
const COMMON=["initial-selection","insert-nested","select-backward","move-subtree","replace-and-format",
  "failed-staged-duplicate","rejected-cycle","reject-stale","legal-noop"];
const CHUNK=1048576,FIXTURE_BODY=16384;
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const fail=label=>{throw Error("fixture-"+label);};
const check=(value,label)=>{if(!value)fail(label);};
const hex=raw=>Array.from(raw,x=>x.toString(16).padStart(2,"0")).join("");
const sha=async raw=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",raw)));
const bytes=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0));
const equal=(a,b,label)=>check(JSON.stringify(a)===JSON.stringify(b),label);
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
async function trustedWrapper(approved,base){
  const row=approved.manifest.artifacts.find(r=>r.kind==="js-wrapper");
  check(row&&row.path==="solace-bootstrap.mjs"&&Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=1048576,"wrapper-plan");
  const response=await fetch(new URL(row.path,base),{cache:"no-store",redirect:"error"});
  check(response.ok&&response.body,"wrapper-fetch");
  const reader=response.body.getReader(),chunks=[];let n=0;
  try{while(true){const item=await reader.read();if(item.done)break;n+=item.value.byteLength;
    if(n>row.sizeBytes){await reader.cancel();fail("wrapper-extent");}chunks.push(item.value);}}
  finally{reader.releaseLock();}
  check(n===row.sizeBytes,"wrapper-extent");const result=new Uint8Array(n);let at=0;
  for(const chunk of chunks){result.set(chunk,at);at+=chunk.byteLength;}
  equal(await sha(result),row.sha256,"wrapper-digest");
  const url=URL.createObjectURL(new Blob([result],{type:"text/javascript"}));
  try{return await import(url);}finally{URL.revokeObjectURL(url);}
}
window.runSealedParityBrowser=async approved=>{
  const base=new URL("/sealed-dist/",location.origin).href;
  const mod=await trustedWrapper(approved,base);
  check(typeof mod.runSealedParityFixture==="function"&&!("initializeExchange"in mod),"sealed-wrapper-family");
  const result=await mod.runSealedParityFixture({artifactBaseUrl:base,approvedRecord:approved});
  check(result.kind==="observed","sealed-run");
  return result;
};

// Extract the ACTUAL selection section of the accepted ordinary SCP1
// frame. No endpoint calculation, selection normalization, or re-encoding.
function selectionSection(raw){
  check(raw instanceof Uint8Array&&raw.byteLength>=12&&raw.byteLength<=FIXTURE_BODY,"selection-frame");
  const v=new DataView(raw.buffer,raw.byteOffset,raw.byteLength);let p=0;
  const take=n=>{check(Number.isSafeInteger(n)&&n>=0&&p+n<=raw.byteLength,"selection-extent");const at=p;p+=n;return at;};
  const u8=()=>v.getUint8(take(1)),u16=()=>v.getUint16(take(2),true),u32=()=>v.getUint32(take(4),true);
  const id=()=>{const n=u16();check(n>0&&n<=256,"selection-id");take(n);};
  equal(String.fromCharCode(...raw.subarray(take(4),p)),"SCP1","selection-magic");
  equal([u16(),u16(),u32()],[1,0,raw.byteLength],"selection-header");
  check(u8()<=1,"selection-tag");take(8);id();id();take(4);id();id();take(16);
  check(u8()<=1,"selection-root");
  const affected=u32();check(affected<=128,"selection-affected");for(let i=0;i<affected;i++)id();
  const start=p,tag=u8();
  const endpoint=()=>{id();take(12);check(u8()<=1&&u8()<=1,"selection-flags");take(4);};
  if(tag===1)endpoint();
  else if(tag===2){endpoint();endpoint();check(u8()<=2,"selection-direction");}
  else if(tag===3){
    const count=u8();check(count>=1&&count<=2,"selection-unresolved");
    for(let i=0;i<count;i++){check(u8()<=2&&u8()<=3,"selection-role");}
    const survivor=u8();check(survivor<=1,"selection-survivor");
    if(survivor){check(u8()<=2,"selection-survivor-role");endpoint();}
  }else check(tag===0,"selection-kind");
  check(p+4<=raw.byteLength,"selection-record-count");return hex(raw.subarray(start,p));
}
function sameContext(b,h,lineage){
  const c=ok(b.readContext(h),"ordinary-context");
  check(c.lineage===lineage&&c.stamp==="1"&&c.baseRevision===c.revision&&c.documentId==="doc-native-mixed"&&
    c.schemaId==="solace.review-core"&&c.schemaVersion===1&&c.validationProfile==="core-validation-v1"&&
    c.segmentationProfile==="uax29-17.0.0-default-egc","ordinary-lineage");return c;
}
function capture(b,h,context,kind){
  const start=kind==="snapshot"?b.beginSnapshot(h):b.beginExport(h,target);
  check(start.kind==="started"&&Number.isSafeInteger(start.total)&&start.total>0&&start.total<=FIXTURE_BODY&&
    start.context.lineage===context.lineage&&start.context.revision===context.revision&&start.context.stamp===context.stamp,"ordinary-capture");
  const joined=new Uint8Array(start.total);let offset=0,index=0;
  while(offset<start.total){
    const item=b.readChunk(start.transfer,index),n=Math.min(CHUNK,start.total-offset);
    check(item.kind==="chunk"&&item.index===index&&item.total===start.total&&item.bytes instanceof Uint8Array&&
      item.bytes.byteLength===n&&item.end===(offset+n===start.total),"ordinary-chunk");
    joined.set(item.bytes,offset);offset+=n;index++;
  }
  const complete=b.completeTransfer(start.transfer);
  check(complete.kind==="complete"&&complete.total===start.total&&complete.context.lineage===context.lineage&&
    complete.context.revision===context.revision&&(kind==="snapshot"?complete.completion!==null:complete.completion===null),"ordinary-complete");
  return joined;
}
function state(b,h,lineage,selectionHex,selectionRevision){
  const c=sameContext(b,h,lineage);
  const projection=capture(b,h,c,"snapshot"),portable=capture(b,h,c,"export");
  equal(sameContext(b,h,lineage).revision,c.revision,"ordinary-capture-nonmutation");
  return {snapshotHex:hex(projection),portableHex:hex(portable),selectionHex,selectionRevision,revision:c.revision,sameLineage:true,projectionBytes:projection.byteLength};
}
window.runOrdinaryParityBrowser=async({approved,inputs})=>{
  const base=new URL("/ordinary-dist/",location.origin).href;
  const mod=await trustedWrapper(approved,base);
  check(typeof mod.initializeExchange==="function"&&!("runSealedParityFixture"in mod),"ordinary-wrapper-family");
  const ready=await mod.initializeExchange({artifactBaseUrl:base,approvedRecord:approved,requestedFamilies:approved.manifest.actualFamilies.slice()});
  check(ready.kind==="ready","ordinary-init");const b=ready.binding;
  const opened=b.openKnownPortable(bytes(inputs["portable-A.json"]));
  check(opened.kind==="opened","ordinary-open");const h=opened.handle;
  const initial=ok(b.readContext(h),"ordinary-initial");
  check(initial.revision==="0","ordinary-initial-rev");
  let selectionHex="00",selectionRevision="0"; // caller initially supplied no selection.
  const steps=[];
  for(const id of COMMON){
    const before=state(b,h,initial.lineage,selectionHex,selectionRevision);
    const command=bytes(inputs[id+".bin"]);
    const result=b.dispatch(h,initial.lineage,command);
    let observed;
    if(result.kind==="refused"){
      observed={kind:"rejected",responseHex:null,selectionHex:null,diagnostic:result.diagnostic,revision:sameContext(b,h,initial.lineage).revision};
    }else{
      check(result.kind==="no-change"||(result.kind==="accepted"&&result.projection==="compact"),"ordinary-outcome");
      check(result.context.lineage===initial.lineage,"ordinary-output-lineage");
      const raw=ok(b.readPatchBytes(result),"ordinary-raw");
      // Read through the actual ordinary public binding too; do not
      // substitute a generated fixture or independent oracle for output.
      const decoded=ok(b.readPatch(result),"ordinary-decoded");
      check(decoded.context===result.context&&decoded.kind===(result.kind==="no-change"?"no-change":"changed"),"ordinary-decoded-context");
      const mapped=selectionSection(raw);
      if(mapped!=="00"){selectionHex=mapped;selectionRevision=result.context.revision;}
      observed={kind:decoded.kind,responseHex:hex(raw),selectionHex:mapped,diagnostic:null,
        revision:sameContext(b,h,initial.lineage).revision};
    }
    const after=state(b,h,initial.lineage,selectionHex,selectionRevision);
    if(observed.kind==="rejected")equal(after,before,"ordinary-refusal-nonmutation");
    steps.push({id,action:{kind:"dispatch",commandHex:hex(command)},before,result:observed,after});
  }
  check(b.close(h).kind==="closed"&&ok(b.liveDocumentCount(),"ordinary-zero")===0&&b.teardown().kind==="closed","ordinary-cleanup");
  return {scope:"wasm007-explicit-exchange-v1",fixtureId:"wasm010-core026-portable-history",fixtureRevision:1,steps,actualLiveAfterTeardown:0};
};
