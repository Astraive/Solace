// Original synthetic actual browser dispatch control checks. No implicit
// snapshot family: the read-only small-model comparison is a test oracle.
const families=["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-control-v1","close-handle-v1","teardown-handles-v1"];
const check=(v,label)=>{if(!v)throw Error("fixture-"+label);};
function normalized(v){return Array.isArray(v)?v.map(normalized):v!==null&&typeof v==="object"?Object.fromEntries(Object.keys(v).sort().map(k=>[k,normalized(v[k])])):v;}
const equal=(a,b,label)=>check(JSON.stringify(normalized(a))===JSON.stringify(normalized(b)),label);
const bytes=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0));
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
const open=(r,label)=>{check(r.kind==="opened",label);return r.handle;};
const closed=(r,label)=>check(r.kind==="closed",label);
const refused=(r,code,label)=>{check(r.kind==="refused"&&r.diagnostic.code===code,label);return r.diagnostic;};
const invalid=(r,label)=>{const d=refused(r,"invalid-handle",label);equal(d,{code:"invalid-handle",class:"invalid-target",reason:"invalid-handle",profile:"wasm-bridge-v1"},label);return d;};
function diagnosed(r,phase,cls,reason,profile,index,limit,label){
  const actual=refused(r,"dispatch-rejected",label);
  equal(actual,{code:"dispatch-rejected",phase,class:cls,reason,profile,...(index===undefined?{}:{operationIndex:index}),...(limit===undefined?{}:{limit})},label+"-diag");
  check(new TextEncoder().encode(JSON.stringify(actual)).byteLength<=1024,label+"-bytes");
  return actual;
}
async function trustedWrapper(approved,base){
  const row=approved.manifest.artifacts.find(r=>r.kind==="js-wrapper");
  const response=await fetch(new URL(row.path,base),{redirect:"error",cache:"no-store"});
  check(response.ok&&response.body&&Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=134217728,"wrapper-fetch");
  const reader=response.body.getReader(),chunks=[];let extent=0;
  try{while(true){const x=await reader.read();if(x.done)break;extent+=x.value.byteLength;if(extent>row.sizeBytes){await reader.cancel();throw Error("fixture-wrapper-extent");}chunks.push(x.value);}}
  finally{reader.releaseLock();}
  check(extent===row.sizeBytes,"wrapper-extent");
  const all=new Uint8Array(extent);let at=0;for(const chunk of chunks){all.set(chunk,at);at+=chunk.byteLength;}
  const hash=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",all)),x=>x.toString(16).padStart(2,"0")).join("");
  check(hash===row.sha256,"wrapper-integrity");
  const blob=URL.createObjectURL(new Blob([all],{type:"text/javascript"}));
  try{return await import(blob);}finally{URL.revokeObjectURL(blob);}
}
async function frameWitness(frame){
  const sha256=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",frame)),x=>x.toString(16).padStart(2,"0")).join("");
  return {bytes:frame.byteLength,sha256};
}
function bound(frame,context){
  const data=new Uint8Array(frame);
  new DataView(data.buffer).setBigUint64(12,BigInt(context.stamp),true);
  return data;
}
function safeContext(value){
  const {lineage,...fields}=value;check(typeof lineage==="object"&&lineage!==null,"opaque-lineage");return fields;
}
function context(b,h,stamp,revision,documentId="qa-wasm-dispatch-v1"){
  const v=ok(b.readContext(h),"read-context");
  equal(safeContext(v),{stamp,documentId,schemaId:"solace.review-core",schemaVersion:1,validationProfile:"core-validation-v1",segmentationProfile:"uax29-17.0.0-default-egc",baseRevision:revision,revision},"context-fields");
  return v;
}
function changed(r,held,base,next){
  check(r.kind==="accepted"&&r.projection==="snapshot-required","accepted-control");
  check(r.context.lineage===held.lineage,"same-lineage");
  equal(safeContext(r.context),{...safeContext(held),baseRevision:base,revision:next},"accepted-context");
  return {kind:r.kind,projection:r.projection,context:safeContext(r.context)};
}
function inspect(b,h,expected){
  const meta=ok(b.readMetadata(h),"metadata");equal(meta.documentId,expected.documentId,"doc-id");
  const roots=[];for(let i=0;i<meta.rootCount;i++)roots.push(ok(b.readRootId(h,i),"root"));
  const rows=[];function visit(id){
    const type=ok(b.readBlockType(h,id),"type"),children=[];
    const count=ok(b.readChildCount(h,id),"count");for(let i=0;i<count;i++)children.push(ok(b.readChildId(h,id,i),"child"));
    const row={blockId:id,type,childIds:children,properties:{}};
    if(type==="heading")row.properties={level:ok(b.readHeadingLevel(h,id),"heading")};
    if(type!=="group"){
      row.text=ok(b.readText(h,id),"text");row.markRuns=[];
      const count=ok(b.readMarkRunCount(h,id),"marks");for(let i=0;i<count;i++)row.markRuns.push(ok(b.readMarkRun(h,id,i),"run"));
    }
    rows.push(row);for(const child of children)visit(child);
  }
  for(const root of roots)visit(root);
  equal(roots,expected.rootChildIds,"root-order");equal(rows,expected.blocks,"model");
  return {roots,rows};
}
window.runDispatchCase=async({mode,approved,inputs,inspectionBase64})=>{
  const base=new URL("/case/"+mode+"/dist/",location.origin).href;
  const mod=await trustedWrapper(approved,base);
  const options=()=>({approvedRecord:approved,artifactBaseUrl:base,requestedFamilies:families.slice()});
  async function init(){const r=await mod.initializeDispatch(options());check(r.kind==="ready","initialize-dispatch");return r.binding;}
  const source=name=>bytes(inputs[name]);
  const document=name=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(source(name)));
  const A=document("a.json"),B=document("b.json"),AFTER=document("after.json");
  const counts=[];const count=(b,n)=>{const v=ok(b.liveDocumentCount(),"live-count");equal(v,n,"count-value");counts.push(v);};
  if(mode==="mixed-revision-and-rollback"){
    const b=await init(),a=open(b.openKnownPortable(source("a.json")),"open-a"),other=open(b.openKnownPortable(source("b.json")),"open-b");
    count(b,2);const ca=context(b,a,"1","0"),cb=context(b,other,"2","0");check(ca.lineage!==cb.lineage,"distinct-lineage");
    const before=inspect(b,a,A),beforeB=inspect(b,other,B);
    const mix=bound(source("mixed-command.bin"),ca);equal(mix.byteLength,324,"mixed-length");
    const accepted=changed(b.dispatch(a,ca.lineage,mix),ca,"0","1");
    const after=inspect(b,a,AFTER);inspect(b,other,B);
    const ci=context(b,a,"1","1");check(ci.lineage===ca.lineage,"current-lineage");
    const lateFrame=bound(source("late-invalid-command.bin"),ci),countFrame=bound(source("over-count-command.bin"),ci),noFrame=bound(source("no-change-command.bin"),ci);
    const late=diagnosed(b.dispatch(a,ca.lineage,lateFrame),"core","invalid-range","not-scalar-boundary","core-validation-v1",1,undefined,"late-rollback");
    const stale=diagnosed(b.dispatch(a,ca.lineage,mix),"core","stale-revision","base-revision-mismatch","core-validation-v1",undefined,undefined,"stale");
    const oversized=diagnosed(b.dispatch(a,ca.lineage,countFrame),"wire","quota-rejected","limit-exceeded","core-validation-v1",undefined,{id:"batch-operations",maximum:1024},"batch-cap");
    const no=b.dispatch(a,ca.lineage,noFrame);check(no.kind==="no-change"&&no.context.lineage===ca.lineage,"no-change");equal(safeContext(no.context),safeContext(ci),"same-revision");
    inspect(b,a,AFTER);const afterB=inspect(b,other,B);
    refused(b.readText(a,"P2"),"missing-block","removed-p2");refused(b.readText(a,"P4"),"missing-block","removed-p4");
    count(b,2);closed(b.teardown(),"teardown");count(b,0);
    return {before,beforeB,after,afterB,accepted,late,stale,oversized,noChange:safeContext(no.context),commands:await Promise.all([mix,lateFrame,countFrame,noFrame].map(frameWitness)),counts};
  }
  if(mode==="lineage-lifecycle"){
    const b=await init(),a=open(b.openKnownPortable(source("a.json")),"open-a"),other=open(b.openKnownPortable(source("b.json")),"open-b");
    const ca=context(b,a,"1","0"),cb=context(b,other,"2","0");count(b,2);
    const foreignFrame=bound(source("mixed-command.bin"),cb);
    const wrong=diagnosed(b.dispatch(a,cb.lineage,foreignFrame),"core","invalid-target","wrong-document","core-validation-v1",undefined,undefined,"wrong-lineage");
    const foreign=await init(),fh=open(foreign.openKnownPortable(source("b.json")),"foreign-open"),fc=context(foreign,fh,"1","0");
    const foreignLineage=invalid(b.dispatch(a,fc.lineage,new Uint8Array([0])),"foreign-lineage-first");
    const foreignHandle=invalid(b.dispatch(fh,ca.lineage,new Uint8Array([0])),"foreign-handle-first");
    inspect(b,a,A);inspect(b,other,B);
    closed(b.close(a),"close-a");count(b,1);
    const closedKey=invalid(b.dispatch(a,ca.lineage,new Uint8Array([0])),"closed-key");
    const c=open(b.openKnownPortable(source("a.json")),"open-c"),cc=context(b,c,"3","0");count(b,2);
    check(c!==a&&cc.lineage!==ca.lineage,"fresh-owner-token");
    const closedLineage=invalid(b.dispatch(c,ca.lineage,new Uint8Array([0])),"closed-lineage");
    const oldStamp=diagnosed(b.dispatch(c,cc.lineage,source("mixed-command.bin")),"wire","invalid-target","wrong-document","wasm-bridge-v1",undefined,undefined,"old-stamp");
    inspect(b,c,A);
    const rebound=bound(source("mixed-command.bin"),cc);
    const newAccepted=changed(b.dispatch(c,cc.lineage,rebound),cc,"0","1");
    const reopened=inspect(b,c,AFTER),survivor=inspect(b,other,B),foreignSurvivor=inspect(foreign,fh,B);
    closed(b.teardown(),"teardown-local");closed(foreign.teardown(),"teardown-foreign");count(b,0);count(foreign,0);
    return {wrong,foreignLineage,foreignHandle,closedKey,closedLineage,oldStamp,newAccepted,reopened,survivor,foreignSurvivor,commands:await Promise.all([foreignFrame,source("mixed-command.bin"),rebound].map(frameWitness)),counts};
  }
  if(mode==="bounded-and-opaque"){
    const b=await init(),a=open(b.openKnownPortable(source("a.json")),"open-a"),ca=context(b,a,"1","0");count(b,1);
    const opaque=refused(b.openKnownPortable(bytes(inspectionBase64)),"inspection-only","opaque-no-admission");
    const invalidPortable=refused(b.openKnownPortable(new Uint8Array([123])),"portable-rejected","invalid-portable");
    const oversizedRaw=new Uint8Array(67108865);
    const raw=diagnosed(b.dispatch(a,ca.lineage,oversizedRaw),"wire","quota-rejected","limit-exceeded","wasm-bridge-v1",undefined,{id:"bridge-command-bytes",maximum:67108864},"raw-cap");
    const over=bound(source("over-count-command.bin"),ca);new DataView(over.buffer).setBigUint64(over.byteLength-12,0n,true);
    const oversized=diagnosed(b.dispatch(a,ca.lineage,over),"wire","quota-rejected","limit-exceeded","core-validation-v1",undefined,{id:"batch-operations",maximum:1024},"operation-cap");
    const malformed=source("mixed-command.bin").slice(0,23);
    const bad=diagnosed(b.dispatch(a,ca.lineage,malformed),"wire","malformed-data","invalid-field-shape","wasm-bridge-v1",undefined,undefined,"extent");
    context(b,a,"1","0");inspect(b,a,A);count(b,1);
    const accepted=changed(b.dispatch(a,ca.lineage,bound(source("mixed-command.bin"),ca)),ca,"0","1");inspect(b,a,AFTER);
    closed(b.teardown(),"teardown");count(b,0);return {opaque,invalidPortable,raw,oversized,bad,accepted,oversizedRawBytes:oversizedRaw.byteLength,commands:await Promise.all([over,malformed].map(frameWitness)),counts};
  }
  if(mode==="exact-leading-identity"){
    const b=await init(),sourceDoc=document("bom-leading-doc.json"),h=open(b.openKnownPortable(source("bom-leading-doc.json")),"open-leading-id");
    const wanted="\uFEFFqa-wasm-dispatch-v1";equal(sourceDoc.documentId,wanted,"source-leading-id");
    const held=context(b,h,"1","0",wanted);inspect(b,h,sourceDoc);count(b,1);
    const command=bound(source("bom-command.bin"),held);equal(command.byteLength,327,"leading-frame-length");
    const accepted=changed(b.dispatch(h,held.lineage,command),held,"0","1");
    const after=inspect(b,h,{...AFTER,documentId:wanted});const current=context(b,h,"1","1",wanted);
    closed(b.teardown(),"teardown-leading-id");count(b,0);return {accepted,current:safeContext(current),after,command:await frameWitness(command),counts};
  }
  if(mode==="profile-mismatch"){
    const bootstrap=refused(await mod.initializeBootstrap(options()),"unsupported-bootstrap-family","bootstrap-refused");
    const handles=refused(await mod.initializeHandles(options()),"unsupported-bootstrap-family","handles-refused");
    const full=refused(await mod.initializeDispatch({...options(),requestedFamilies:[...families,"dispatch","explicit-snapshot"]}),"unsupported-bootstrap-family","full-refused");
    const b=await init();count(b,0);closed(b.teardown(),"zero-teardown");return {bootstrap,handles,full,counts};
  }
  throw Error("fixture-unknown-case");
};
