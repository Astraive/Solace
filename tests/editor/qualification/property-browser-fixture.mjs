// QA-025 original finite ordinary ABI5 actual observations only.
// This page receives approved artifact/input pins, never native expected output.
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const allStages=["insert-group-and-paragraph","move-group","append-mark","reject-late-invalid-scalar","reject-late-duplicate-id","reject-stale-original-context"];
const allowedSeeds=[1,2654435769,608135816,3735928559,2,4,16909060,1831565813];
const check=(condition,label)=>{if(!condition)throw new Error("qa025-"+label);};
const stable=x=>JSON.stringify(x,(_,v)=>v&&typeof v==="object"&&!Array.isArray(v)?Object.fromEntries(Object.keys(v).sort().map(k=>[k,v[k]])):v);
const eq=(a,b,label)=>check(stable(a)===stable(b),label);
const hex=bytes=>Array.from(bytes,b=>b.toString(16).padStart(2,"0")).join("");
const sha=async bytes=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)));
const witness=async bytes=>({bytes:bytes.byteLength,sha256:await sha(bytes),hex:hex(bytes)});
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
const count=b=>ok(b.liveDocumentCount(),"live-count");
const contextFields=c=>({stamp:c.stamp,documentId:c.documentId,schemaId:c.schemaId,schemaVersion:c.schemaVersion,validationProfile:c.validationProfile,segmentationProfile:c.segmentationProfile,baseRevision:c.baseRevision,revision:c.revision});
const sameContext=(a,b,label)=>{check(a.lineage===b.lineage,label+"-lineage");eq(contextFields(a),contextFields(b),label);};
const dec=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});

async function fetchPinned(path,expected,max){
  check(typeof path==="string"&&path.startsWith("/")&&!path.includes("..")&&Number.isSafeInteger(expected.bytes)&&expected.bytes>0&&expected.bytes<=max,"bounded-local-input");
  const response=await fetch(new URL(path,location.origin),{cache:"no-store",credentials:"omit",redirect:"error"});
  check(response.ok&&response.body,"source-unavailable");
  const reader=response.body.getReader(), parts=[];let length=0;
  try{while(true){const r=await reader.read();if(r.done)break;length+=r.value.byteLength;
      if(length>expected.bytes){await reader.cancel();throw Error("qa025-source-extent");}parts.push(r.value);}}
  finally{reader.releaseLock();}
  check(length===expected.bytes,"source-extent");
  const out=new Uint8Array(length);let at=0;for(const p of parts){out.set(p,at);at+=p.byteLength;}
  check(await sha(out)===expected.sha256,"source-digest");return out;
}
async function load(approved){
  const m=approved.manifest;
  check(m.abiRevision===5&&m.scope==="wasm007-explicit-exchange-v1"&&m.actualFamilies.length===19,"ordinary-abi5-only");
  const row=m.artifacts.filter(x=>x.kind==="js-wrapper");check(row.length===1&&row[0].path==="solace-bootstrap.mjs","wrapper-role");
  const data=await fetchPinned("/dist/"+row[0].path,{bytes:row[0].sizeBytes,sha256:row[0].sha256},1024*1024);
  const url=URL.createObjectURL(new Blob([data],{type:"text/javascript"}));
  try{
    const mod=await import(url);
    check(typeof mod.initializeExchange==="function"&&!("runSealedParityFixture" in mod),"ordinary-export");
    const init=await mod.initializeExchange({artifactBaseUrl:new URL("/dist/",location.origin).href,approvedRecord:approved,requestedFamilies:m.actualFamilies.slice()});
    check(init.kind==="ready","ordinary-init");
    const b=init.binding;
    check(!("replayHistory" in b)&&!("readHistoryState" in b),"no-browser-history-api");
    return b;
  }finally{URL.revokeObjectURL(url);}
}

function captureContext(b,h){return ok(b.readContext(h),"actual-context");}
function preview(b,bytes){
  const before=count(b);
  const transfer=b.beginImport(target,bytes.byteLength);
  check(transfer.kind==="started"&&transfer.total===bytes.byteLength&&transfer.context===null,"import-start");
  const pushed=ok(b.pushImportChunk(transfer.transfer,0,bytes),"import-chunk");
  eq(pushed,{received:bytes.byteLength,total:bytes.byteLength,end:true},"actual-import-extent");
  const p=b.previewImport(transfer.transfer);
  check(p.kind==="previewed","actual-preview");
  check(count(b)===before,"preview-no-admission");
  return {before,p,summary:p.summary,pending:p.pending!==null};
}
function acceptKnown(b,bytes){
  const r=preview(b,bytes);
  check(r.summary.outcome==="validated-compatible"&&r.summary.coverage==="complete"&&r.summary.hostAdmission==="known-pending"&&r.pending,"known-preview");
  const open=b.acceptImport(r.p.pending);
  check(open.kind==="opened"&&count(b)===r.before+1,"actual-accept");
  return {handle:open.handle,preview:r.summary,pendingBeforeAccept:r.pending,liveBefore:r.before,liveAfter:count(b)};
}
function rejectedPortable(b,bytes){
  const r=preview(b,bytes);
  check(!r.pending&&r.summary.hostAdmission==="not-admitted"&&count(b)===r.before,"negative-no-admission");
  return {preview:r.summary,pending:r.pending,liveBefore:r.before,liveAfter:count(b)};
}
async function exportKnown(b,h,ctx){
  const started=b.beginExport(h,target);
  check(started.kind==="started"&&Number.isSafeInteger(started.total)&&started.total>0&&started.total<=8192&&started.context,"bounded-actual-export");
  sameContext(started.context,ctx,"export-begin-context");
  const part=b.readChunk(started.transfer,0);
  check(part.kind==="chunk"&&part.index===0&&part.total===started.total&&part.bytes instanceof Uint8Array&&part.bytes.byteLength===started.total&&part.end===true,"actual-export-chunk");
  const complete=b.completeTransfer(started.transfer);
  check(complete.kind==="complete"&&complete.total===started.total&&complete.completion===null,"actual-export-complete");
  sameContext(complete.context,ctx,"export-complete-context");sameContext(captureContext(b,h),ctx,"export-no-change");
  return part.bytes;
}
function readTree(b,h){
  const meta=ok(b.readMetadata(h),"read-metadata");
  check(meta.rootCount<=12,"bounded-root");
  const roots=[];for(let i=0;i<meta.rootCount;i++)roots.push(ok(b.readRootId(h,i),"root-id"));
  const todo=[...roots].reverse(),rows=[],seen=new Set();
  while(todo.length){
    const id=todo.pop();check(typeof id==="string"&&rows.length<12&&!seen.has(id),"bounded-tree");seen.add(id);
    const type=ok(b.readBlockType(h,id),"block-type"), childCount=ok(b.readChildCount(h,id),"child-count");
    check(childCount<=12,"bounded-child-count");
    const children=[];for(let i=0;i<childCount;i++)children.push(ok(b.readChildId(h,id,i),"child-id"));
    const row={blockId:id,type,childIds:children,properties:{}};
    if(type==="heading")row.properties.level=ok(b.readHeadingLevel(h,id),"heading-level");
    if(type!=="group"){
      row.text=ok(b.readText(h,id),"read-text");row.markRuns=[];
      const n=ok(b.readMarkRunCount(h,id),"mark-count");check(n<=12,"bounded-mark-count");
      for(let i=0;i<n;i++)row.markRuns.push(ok(b.readMarkRun(h,id,i),"mark-run"));
    }
    rows.push(row);todo.push(...[...children].reverse());
  }
  return {documentId:meta.documentId,rootChildIds:roots,blocks:rows};
}
async function observe(b,h,origin){
  const ctx=captureContext(b,h),raw=await exportKnown(b,h,ctx),tree=readTree(b,h);
  const doc=JSON.parse(dec.decode(raw));
  eq(tree,{documentId:doc.documentId,rootChildIds:doc.rootChildIds,blocks:doc.blocks},"actual-export-read-tree-agree");
  const after=captureContext(b,h);sameContext(after,ctx,"capture-no-mutation");
  return {context:contextFields(ctx),sameLineage:ctx.lineage===origin.lineage,tree,canonical:await witness(raw)};
}
async function patchWitness(b,r,held){
  const raw=ok(b.readPatchBytes(r),"actual-patch-bytes"),p=ok(b.readPatch(r),"actual-patch-decode");
  check(r.projection==="compact"&&raw.byteLength===r.byteLength&&raw.byteLength<=8192&&p.kind==="changed","actual-compact");
  sameContext(p.context,r.context,"patch-context");
  check(r.context.lineage===held.lineage,"accepted-same-lineage");
  return {kind:r.kind,projection:r.projection,context:contextFields(r.context),
    actualPatch:await witness(raw),decoded:{kind:p.kind,context:contextFields(p.context),rootListChanged:p.rootListChanged,affectedIds:p.affectedIds,selection:p.selection,records:p.records}};
}
async function runOne(approved,plan,partial){
  check(allowedSeeds.includes(plan.seed),"registered-seed");
  check(plan.reduced===false||plan.reduced===true&&plan.seed===1,"registered-reduced");
  const stages=plan.reduced?["append-mark"]:allStages;
  eq(plan.frames.map(x=>x.stage),stages,"ordered-frame-roles");
  const inputs={},pins={};
  for(const mode of ["original","alternate","unsupported-version","unknown-shape"]){
    const pin=plan.inputs[mode];inputs[mode]=await fetchPinned(pin.path,pin,8192);pins[mode]=await witness(inputs[mode]);
  }
  const b=await load(approved);const owned=[];let torn=false;
  const row={seed:plan.seed,reduced:plan.reduced,inputs:pins,rows:[],live:[count(b)]};partial.cases.push(row);
  check(count(b)===0,"fresh-registry");
  try{
    const original=acceptKnown(b,inputs.original);const h=original.handle;owned.push(h);
    const origin=captureContext(b,h);
    eq([origin.stamp,origin.baseRevision,origin.revision,origin.documentId],["1","0","0",`qa025-native-${plan.seed}`],"original-context");
    row.initialAdmission={preview:original.preview,pendingBeforeAccept:original.pendingBeforeAccept,liveBefore:original.liveBefore,liveAfter:original.liveAfter};
    const initial=await observe(b,h,origin);row.rows.push({stage:"initial",after:initial});row.live.push(count(b));
    const alternate=acceptKnown(b,inputs.alternate);owned.push(alternate.handle);
    const alt=await observe(b,alternate.handle,origin);
    row.alternate={preview:alternate.preview,pendingBeforeAccept:alternate.pendingBeforeAccept,liveBefore:alternate.liveBefore,liveAfter:alternate.liveAfter,actual:alt};
    check(!alt.sameLineage&&alt.context.revision==="0","alternate-fresh");
    eq(alt.canonical,initial.canonical,"alternate-canonical");
    check(b.close(alternate.handle).kind==="closed","close-alternate");owned.pop();row.live.push(count(b));
    row.unsupportedVersion=rejectedPortable(b,inputs["unsupported-version"]);
    row.unknownShape=rejectedPortable(b,inputs["unknown-shape"]);
    check(count(b)===1,"negative-import-preserved-live");
    eq(await observe(b,h,origin),initial,"negative-import-preserved-original");
    for(const [i,frame] of plan.frames.entries()){
      const before=await observe(b,h,origin),held=captureContext(b,h);
      const actualFrame=await fetchPinned(frame.path,frame,2048);
      const frameBefore=await witness(actualFrame);
      const expectedBefore=plan.reduced?0:Math.min(i,3);
      eq([held.stamp,held.revision,held.baseRevision],["1",String(expectedBefore),String(expectedBefore)],"exact-frame-source-context");
      const result=b.dispatch(h,held.lineage,actualFrame);
      const actualResult=result.kind==="accepted"?await patchWitness(b,result,held):
        result.kind==="refused"?{kind:result.kind,diagnostic:result.diagnostic}:
        {kind:result.kind};
      const after=await observe(b,h,origin);
      eq(await witness(actualFrame),frameBefore,"frame-source-preserved");
      row.rows.push({stage:frame.stage,frame:frameBefore,before,result:actualResult,after});
      row.live.push(count(b));
    }
    const latest=await observe(b,h,origin),held=captureContext(b,h);
    const exported=await exportKnown(b,h,held);
    const fresh=acceptKnown(b,exported);owned.push(fresh.handle);
    const reimported=await observe(b,fresh.handle,origin);
    const kept=await observe(b,h,origin);
    row.rows.push({stage:"fresh-import-canonical",before:latest,result:{kind:"fresh-import",preview:fresh.preview,pendingBeforeAccept:fresh.pendingBeforeAccept,liveBefore:fresh.liveBefore,liveAfter:fresh.liveAfter,originalPreserved:stable(kept)===stable(latest)},after:reimported});
    row.sourcePreserved={};
    for(const [mode,data] of Object.entries(inputs))row.sourcePreserved[mode]=stable(await witness(data))===stable(pins[mode]);
    row.live.push(count(b));
    check(b.close(fresh.handle).kind==="closed","close-fresh");owned.pop();row.live.push(count(b));
    check(b.close(h).kind==="closed","close-original");owned.pop();row.live.push(count(b));
    const ended=b.teardown();torn=true;check(ended.kind==="closed","teardown");row.live.push(count(b));
    row.teardown={kind:ended.kind,live:count(b)};
  }finally{
    if(!torn){
      row.cleanup=[];
      for(const h of owned.reverse())try{row.cleanup.push(b.close(h).kind);}catch{row.cleanup.push("threw");}
      try{row.cleanup.push(b.teardown().kind);}catch{row.cleanup.push("threw");}
    }
  }
}
window.runPropertyBrowser=async({approved,cases})=>{
  const partial={schema:"qa025-ordinary-abi5-browser-observation-v1",scope:"Actual local source-only ordinary ABI5; no history API",cases:[]};
  window.propertyTracePartial=partial;
  check(cases.length===9,"registered-cases");
  eq(cases.map(c=>c.seed),[...allowedSeeds,1],"registered-seed-order");
  eq(cases.map(c=>c.reduced),[false,false,false,false,false,false,false,false,true],"registered-reduced-order");
  for(const plan of cases)await runOne(approved,plan,partial);
  return partial;
};
