// Actual ordinary diagnostic cases against the independently verified ABI4
// product pair. Original synthetic model and command inputs only. No
// internal error injection or private product state access.
const families=["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-compact-v1","read-compact-result-v1","check-patch-continuity-v1","carry-held-context-v1","close-handle-v1","teardown-handles-v1"];
const enc=new TextEncoder(),dec=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
const check=(v,label)=>{if(!v)throw Error("fixture-"+label);};
function normalized(v){return Array.isArray(v)?v.map(normalized):v!==null&&typeof v==="object"?Object.fromEntries(Object.keys(v).sort().map(k=>[k,normalized(v[k])])):v;}
const equal=(a,b,label)=>check(JSON.stringify(normalized(a))===JSON.stringify(normalized(b)),label);
const bytes=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0));
const sha=async b=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b)),x=>x.toString(16).padStart(2,"0")).join("");
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
const opened=(r,label)=>{check(r.kind==="opened",label);return r.handle;};
const closed=(r,label)=>check(r.kind==="closed",label);
const core="core-validation-v1",bridge="wasm-bridge-v1";
const dispatch=(phase,cls,reason,profile,fields={})=>({code:"dispatch-rejected",phase,class:cls,reason,profile,...fields});
const disposed={code:"invalid-handle",class:"invalid-target",reason:"invalid-handle",profile:bridge};
function refusal(actual,expected,label){
  equal(actual,{kind:"refused",diagnostic:expected},label);
  const extent=enc.encode(JSON.stringify(actual.diagnostic)).byteLength;
  check(extent>0&&extent<=1024,"diagnostic-extent");
  return {kind:actual.kind,diagnostic:actual.diagnostic,diagnosticBytes:extent};
}
async function trustedWrapper(approved,base){
  const row=approved.manifest.artifacts.find(r=>r.kind==="js-wrapper");
  check(row&&Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=134217728,"wrapper-expected-extent");
  const response=await fetch(new URL(row.path,base),{redirect:"error",cache:"no-store"});
  check(response.ok&&response.body,"wrapper-fetch");
  const reader=response.body.getReader(),chunks=[];let extent=0;
  try{while(true){const x=await reader.read();if(x.done)break;extent+=x.value.byteLength;if(extent>row.sizeBytes){await reader.cancel();throw Error("fixture-wrapper-extent");}chunks.push(x.value);}}
  finally{reader.releaseLock();}
  check(extent===row.sizeBytes,"wrapper-extent");
  const all=new Uint8Array(extent);let at=0;for(const chunk of chunks){all.set(chunk,at);at+=chunk.byteLength;}
  check(await sha(all)===row.sha256,"wrapper-integrity");
  const blob=URL.createObjectURL(new Blob([all],{type:"text/javascript"}));
  try{return await import(blob);}finally{URL.revokeObjectURL(blob);}
}
function contextFields(c){const {lineage,...fields}=c;check(lineage!==null&&typeof lineage==="object","actual-lineage");return fields;}
function observe(binding,handle,expected,revision){
  const meta=ok(binding.readMetadata(handle),"read-meta"),context=contextFields(ok(binding.readContext(handle),"read-context"));
  equal(meta,{documentId:expected.documentId,initialRevision:revision==="0",rootCount:expected.rootChildIds.length},"actual-meta");
  equal(context.revision,revision,"actual-revision");equal(context.documentId,expected.documentId,"actual-doc-id");
  const rootChildIds=[],blocks=[];
  for(let i=0;i<meta.rootCount;i++)rootChildIds.push(ok(binding.readRootId(handle,i),"root-id"));
  function visit(blockId){
    const type=ok(binding.readBlockType(handle,blockId),"block-type"),childIds=[];
    const count=ok(binding.readChildCount(handle,blockId),"child-count");
    for(let i=0;i<count;i++)childIds.push(ok(binding.readChildId(handle,blockId,i),"child-id"));
    const row={blockId,childIds,properties:{},type};
    if(type==="heading")row.properties.level=ok(binding.readHeadingLevel(handle,blockId),"heading-level");
    if(type!=="group"){
      row.text=ok(binding.readText(handle,blockId),"block-text");row.markRuns=[];
      const runs=ok(binding.readMarkRunCount(handle,blockId),"mark-count");
      for(let i=0;i<runs;i++)row.markRuns.push(ok(binding.readMarkRun(handle,blockId,i),"mark-run"));
    }
    blocks.push(row);for(const child of childIds)visit(child);
  }
  for(const id of rootChildIds)visit(id);
  equal(rootChildIds,expected.rootChildIds,"exact-root-order");equal(blocks,expected.blocks,"exact-blocks");
  return {meta,context,rootChildIds,blocks};
}
window.runBridgeErrorsCase=async({mode,approved,inputs})=>{
  const base=new URL("/case/"+mode+"/dist/",location.origin).href,mod=await trustedWrapper(approved,base);
  const options=()=>({approvedRecord:approved,artifactBaseUrl:base,requestedFamilies:families.slice()});
  const init=async()=>{const r=await mod.initializePatches(options());check(r.kind==="ready","initialize-patches");return r.binding;};
  const source=name=>bytes(inputs[name]),doc=name=>JSON.parse(dec.decode(source(name)));
  if(mode==="model-stale-wire-disposed"){
    const b=await init(),aDoc=doc("a.json"),otherDoc=doc("b.json"),after=doc("after.json");
    const a=opened(b.openKnownPortable(source("a.json")),"open-a"),other=opened(b.openKnownPortable(source("b.json")),"open-b");
    const held=ok(b.readContext(a),"held-a"),beforeA=observe(b,a,aDoc,"0"),beforeB=observe(b,other,otherDoc,"0");
    const changed=b.dispatch(a,held.lineage,source("mixed-command.bin"));
    check(changed.kind==="accepted"&&changed.projection==="compact"&&changed.byteLength===447,"actual-accepted-compact");
    const raw=ok(b.readPatchBytes(changed),"owned-change");equal(raw.byteLength,changed.byteLength,"actual-compact-extent");
    const accepted={kind:changed.kind,projection:changed.projection,bytes:raw.byteLength,sha256:await sha(raw),context:contextFields(changed.context)};
    const settledA=observe(b,a,after,"1"),settledB=observe(b,other,otherDoc,"0");
    const diagnosticCases=[
      ["model",source("late-invalid-command.bin"),dispatch("core","invalid-range","not-scalar-boundary",core,{operationIndex:1})],
      ["stale",source("mixed-command.bin"),dispatch("core","stale-revision","base-revision-mismatch",core)],
      ["quota",source("over-count-command.bin"),dispatch("wire","quota-rejected","limit-exceeded",core,{limit:{id:"batch-operations",maximum:1024}})],
      ["ordinary-malformed",new Uint8Array(0),dispatch("wire","malformed-data","invalid-field-shape",bridge)],
    ];
    const rejections=[];
    for(const [name,command,expected] of diagnosticCases){
      const actual=refusal(b.dispatch(a,held.lineage,command),expected,name);
      const currentA=observe(b,a,after,"1"),currentB=observe(b,other,otherDoc,"0"),live=ok(b.liveDocumentCount(),"refusal-live");
      equal(currentA,settledA,"refusal-a-unchanged");equal(currentB,settledB,"refusal-b-unchanged");equal(live,2,"refusal-live-unchanged");
      rejections.push({name,commandBytes:command.byteLength,commandSha256:await sha(command),actual,currentA,currentB,live});
    }
    const same=b.dispatch(a,held.lineage,source("no-change-command.bin"));check(same.kind==="no-change","actual-nochange");
    const noChange={kind:same.kind,context:contextFields(same.context)};
    equal(observe(b,a,after,"1"),settledA,"nochange-preserve");equal(observe(b,other,otherDoc,"0"),settledB,"nochange-survivor");
    closed(b.close(a),"actual-close");
    const disposedRead=refusal(b.readText(a,"P1"),disposed,"disposed-read");
    const disposedDispatch=refusal(b.dispatch(a,held.lineage,source("mixed-command.bin")),disposed,"disposed-submit");
    const survivor=observe(b,other,otherDoc,"0"),afterClose=ok(b.liveDocumentCount(),"after-close");
    equal(survivor,beforeB,"closed-survivor");equal(afterClose,1,"after-close-one");
    closed(b.teardown(),"actual-teardown");const afterTeardown=ok(b.liveDocumentCount(),"after-teardown");equal(afterTeardown,0,"after-teardown-zero");
    return {beforeA,beforeB,accepted,settledA,settledB,rejections,noChange,disposedRead,disposedDispatch,survivor,afterClose,afterTeardown};
  }
  if(mode==="known-portable-refusal"){
    const b=await init(),otherDoc=doc("b.json"),other=opened(b.openKnownPortable(source("b.json")),"open-survivor");
    const before=observe(b,other,otherDoc,"0"),rejected=source("unsupported-format-v2.json");
    const actual=refusal(b.openKnownPortable(rejected),{code:"portable-rejected",class:"schema-mismatch",reason:"unsupported-format-version",profile:"portable-format-v1"},"codec-version");
    const after=observe(b,other,otherDoc,"0"),live=ok(b.liveDocumentCount(),"codec-live");equal(after,before,"codec-unchanged");equal(live,1,"codec-no-publish");
    const a=opened(b.openKnownPortable(source("a.json")),"open-valid-after-refusal"),valid=observe(b,a,doc("a.json"),"0");
    const recoveredLive=ok(b.liveDocumentCount(),"valid-live");equal(recoveredLive,2,"valid-live-two");
    closed(b.teardown(),"codec-teardown");const afterTeardown=ok(b.liveDocumentCount(),"codec-teardown-count");equal(afterTeardown,0,"codec-teardown-zero");
    return {before,rejectedBytes:rejected.byteLength,rejectedSha256:await sha(rejected),actual,after,live,valid,recoveredLive,afterTeardown};
  }
  if(mode==="profile-abi-mismatch"){
    const incompatible=refusal(await mod.initializeDispatch(options()),{code:"unsupported-bootstrap-family"},"different-abi");
    const unsupported=refusal(await mod.initializePatches({...options(),requestedFamilies:[...families,"explicit-snapshot"]}),{code:"unsupported-bootstrap-family"},"unavailable-family");
    const b=await init(),live=ok(b.liveDocumentCount(),"profile-live");equal(live,0,"no-implicit-open");closed(b.teardown(),"profile-teardown");
    const afterTeardown=ok(b.liveDocumentCount(),"profile-closed");equal(afterTeardown,0,"profile-closed-zero");
    return {incompatible,unsupported,live,afterTeardown};
  }
  throw Error("fixture-unknown-case");
};
