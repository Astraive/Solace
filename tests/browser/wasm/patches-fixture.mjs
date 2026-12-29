// Original actual browser compact response witness: no renderer or fake
// native edits. Whole-model reads below are independent test-only oracles.
const families=["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-compact-v1","read-compact-result-v1","check-patch-continuity-v1","carry-held-context-v1","close-handle-v1","teardown-handles-v1"];
const enc=new TextEncoder(),dec=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
const check=(v,label)=>{if(!v)throw Error("fixture-"+label);};
function normalized(v){return Array.isArray(v)?v.map(normalized):v!==null&&typeof v==="object"?Object.fromEntries(Object.keys(v).sort().map(k=>[k,normalized(v[k])])):v;}
const equal=(a,b,label)=>check(JSON.stringify(normalized(a))===JSON.stringify(normalized(b)),label);
const bytes=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0));
const hex=b=>Array.from(b,x=>x.toString(16).padStart(2,"0")).join("");
const sha=async b=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",b)));
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
const opened=(r,label)=>{check(r.kind==="opened",label);return r.handle;};
const closed=(r,label)=>check(r.kind==="closed",label);
const refused=(r,code,label)=>{check(r.kind==="refused"&&r.diagnostic.code===code,label);return r.diagnostic;};
function diagnostic(r,phase,cls,reason,index){
  const d=refused(r,"dispatch-rejected","typed-rejection");
  check(d.phase===phase&&d.class===cls&&d.reason===reason&&d.profile==="core-validation-v1"&&d.operationIndex===index,"typed-fields");
  check(enc.encode(JSON.stringify(d)).byteLength<=1024,"diagnostic-bounded");
  return d;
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
  check(await sha(all)===row.sha256,"wrapper-integrity");
  const blob=URL.createObjectURL(new Blob([all],{type:"text/javascript"}));
  try{return await import(blob);}finally{URL.revokeObjectURL(blob);}
}
function contextOnly(context){const {lineage,...copy}=context;check(lineage!==null&&typeof lineage==="object","actual-lineage");return copy;}
function bound(frame,stamp,at=12){const raw=new Uint8Array(frame);new DataView(raw.buffer).setBigUint64(at,BigInt(stamp),true);return raw;}
function patchKind(r,expected){
  if(expected==="changed")check(r.kind==="accepted"&&r.projection==="compact","actual-changed");
  else check(r.kind==="no-change","actual-nochange");
}
async function reply(binding,result,expected,expectedKind){
  patchKind(result,expectedKind);
  const raw=ok(binding.readPatchBytes(result),"owned-patch");
  check(result.byteLength===raw.byteLength,"actual-byte-extent");
  equal(hex(raw),hex(expected),"independent-literal-response");
  const data=ok(binding.readPatch(result),"actual-patch-data");
  equal(contextOnly(data.context),contextOnly(result.context),"actual-context");
  check(data.kind===expectedKind,"actual-data-kind");
  return {raw,data,witness:{bytes:raw.byteLength,sha256:await sha(raw),hex:hex(raw),context:contextOnly(result.context),selection:data.selection,affectedIds:data.affectedIds,rootListChanged:data.rootListChanged,records:data.records}};
}
function inspect(binding,h,expected){
  const metadata=ok(binding.readMetadata(h),"metadata");equal(metadata.documentId,expected.documentId,"actual-docid");
  const roots=[];const rows=[];
  for(let i=0;i<metadata.rootCount;i++)roots.push(ok(binding.readRootId(h,i),"root"));
  function visit(id){
    const type=ok(binding.readBlockType(h,id),"block-type");
    const children=[];const count=ok(binding.readChildCount(h,id),"child-count");
    for(let i=0;i<count;i++)children.push(ok(binding.readChildId(h,id,i),"child"));
    const row={blockId:id,childIds:children,properties:{},type};
    if(type==="heading")row.properties.level=ok(binding.readHeadingLevel(h,id),"heading");
    if(type!=="group"){
      row.text=ok(binding.readText(h,id),"text");row.markRuns=[];
      const count=ok(binding.readMarkRunCount(h,id),"mark-count");
      for(let i=0;i<count;i++)row.markRuns.push(ok(binding.readMarkRun(h,id,i),"mark-run"));
    }
    rows.push(row);for(const child of children)visit(child);
  }
  for(const id of roots)visit(id);
  equal(roots,expected.rootChildIds,"actual-root");equal(rows,expected.blocks,"actual-rows");
  return {...expected,rootChildIds:roots,blocks:rows};
}
function masks(row){const b=new Uint8Array(enc.encode(row.text).byteLength);for(const run of row.markRuns)b.fill(bits(run.marks),run.startByte,run.endByte);return b;}
function bits(marks){return (marks.includes("bold")?1:0)|(marks.includes("emphasis")?2:0);}
function runs(mask){
  const out=[];let i=0;
  while(i<mask.length){const start=i,value=mask[i++];while(i<mask.length&&mask[i]===value)i++;
    if(value!==0)out.push({startByte:start,endByte:i,marks:[...(value&1?["bold"]:[]),...(value&2?["emphasis"]:[])]});
  }return out;
}
function applyAdjustments(mask,adjustments){
  for(const a of adjustments){let at=a.startByte;check(at<a.endByte&&a.endByte<=mask.length,"staged-adjustment");
    for(const run of a.runs){check(run.startByte===at&&run.endByte<=a.endByte,"staged-run");mask.fill(bits(run.marks),run.startByte,run.endByte);at=run.endByte;}
    check(at===a.endByte,"staged-cover");
  }
}
function splice(row,start,end,inserted,adjustments){
  const old=enc.encode(row.text),addition=enc.encode(inserted),before=masks(row);
  check(start<=end&&end<=old.length,"staged-splice");
  const next=new Uint8Array(old.length-(end-start)+addition.length),mask=new Uint8Array(next.length);
  next.set(old.subarray(0,start));next.set(addition,start);next.set(old.subarray(end),start+addition.length);
  mask.set(before.subarray(0,start));mask.set(before.subarray(end),start+addition.length);
  applyAdjustments(mask,adjustments);
  row.text=dec.decode(next);row.markRuns=runs(mask);
}
// Test-only consumer stages the actual ordered compact fields. It does not
// rerun the native command or infer editor mark inheritance/selection.
function applyPatch(source,data){
  const doc=structuredClone(source),byId=new Map(doc.blocks.map(r=>[r.blockId,r]));
  const childList=parent=>parent===null?doc.rootChildIds:byId.get(parent).childIds;
  function add(id,parent,index,block){
    check(!byId.has(id),"staged-fresh");const list=childList(parent);check(index<=list.length,"staged-insert-index");
    const row={blockId:id,childIds:[],properties:block.type==="heading"?{level:block.headingLevel}:{},type:block.type};
    if(block.type!=="group"){row.text=block.text;row.markRuns=structuredClone(block.markRuns);}
    byId.set(id,row);list.splice(index,0,id);
  }
  function remove(id,parent,index,expected){
    const list=childList(parent);equal(list[index],id,"staged-delete-location");
    const removed=[];function walk(x){removed.push(x);for(const child of byId.get(x).childIds)walk(child);}walk(id);
    equal(removed,expected,"staged-delete-order");list.splice(index,1);for(const key of removed)byId.delete(key);
  }
  for(const record of data.records){
    switch(record.kind){
      case "Insert":add(record.id,record.parent,record.index,record.block);break;
      case "Move":{const from=childList(record.oldParent);equal(from[record.oldIndex],record.id,"staged-source");from.splice(record.oldIndex,1);const to=childList(record.newParent);check(record.newIndex<=to.length,"staged-dest");to.splice(record.newIndex,0,record.id);break;}
      case "Delete":remove(record.rootId,record.parent,record.index,record.removedPreorder);break;
      case "TextSplice":splice(byId.get(record.id),record.startByte,record.endByte,record.insertedText,record.markAdjustments);break;
      case "MarkRuns":{const row=byId.get(record.id),mask=masks(row);applyAdjustments(mask,[record.adjustment]);row.markRuns=runs(mask);break;}
      case "Properties":for(const [key,value] of record.entries)byId.get(record.id).properties[key]=value;break;
      case "Split":splice(byId.get(record.firstId),record.splitByte,record.trimEndByte,"",record.firstAdjustments);add(record.secondId,record.parent,record.secondIndex,record.second);break;
      case "Join":splice(byId.get(record.survivor),record.startByte,record.endByte,record.insertedText,record.markAdjustments);remove(record.removed,record.parent,record.removedIndex,[record.removed]);equal(childList(record.parent)[record.survivorIndex],record.survivor,"staged-survivor");break;
      default:throw Error("fixture-unknown-record");
    }
  }
  const rows=[];function visit(id){const row=byId.get(id);rows.push(row);for(const child of row.childIds)visit(child);}for(const id of doc.rootChildIds)visit(id);
  check(rows.length===byId.size,"staged-completeness");doc.blocks=rows;return doc;
}
async function modelHash(model){return sha(enc.encode(JSON.stringify(normalized(model))));}
function denseCommand(extra){
  const out=new Uint8Array(16777193+extra),v=new DataView(out.buffer);let at=0;
  const u8=x=>{v.setUint8(at,x);at++;},u16=x=>{v.setUint16(at,x,true);at+=2;},u32=x=>{v.setUint32(at,x,true);at+=4;},u64=x=>{v.setBigUint64(at,BigInt(x),true);at+=8;};
  const raw=b=>{out.set(b,at);at+=b.length;},id=s=>{const b=enc.encode(s);u16(b.length);raw(b);};
  raw(enc.encode("SDP1"));u16(1);u16(0);u32(out.length);u64(1);id("doc-patch-cap");id("solace.review-core");u32(1);id("core-validation-v1");id("uax29-17.0.0-default-egc");u64(0);u8(0);u8(0);u16(2);
  function insert(index,name,textLength,runCount){
    u8(1);const lengthAt=at;u32(0);const start=at;u8(0);u32(index);id(name);u8(1);u8(0);u32(textLength);
    out.fill(97,at,at+textLength);at+=textLength;u32(runCount);
    for(let i=0;i<runCount;i++){u32(i);u32(i+1);u8(1+i%2);}
    v.setUint32(lengthAt,at-start,true);
  }
  insert(0,"pA",1048576,1048576);insert(1,"pB",1048552+extra,582524);
  equal(at,out.length,"dense-command-extent");return out;
}
function denseFollowup(insert){
  const pieces=[];const raw=b=>pieces.push(...b),u8=n=>pieces.push(n),u16=n=>{const b=new Uint8Array(2);new DataView(b.buffer).setUint16(0,n,true);raw(b);},u32=n=>{const b=new Uint8Array(4);new DataView(b.buffer).setUint32(0,n,true);raw(b);},u64=n=>{const b=new Uint8Array(8);new DataView(b.buffer).setBigUint64(0,BigInt(n),true);raw(b);},id=s=>{const b=enc.encode(s);u16(b.length);raw(b);};
  raw(enc.encode("SDP1"));u16(1);u16(0);u32(0);u64(1);id("doc-patch-cap");id("solace.review-core");u32(1);id("core-validation-v1");id("uax29-17.0.0-default-egc");u64(1);u8(0);u8(0);u16(insert?1:0);
  if(insert){u8(1);u32(20);u8(0);u32(2);id("pC");u8(1);u8(0);u32(1);u8(120);u32(0);}
  const out=new Uint8Array(pieces);new DataView(out.buffer).setUint32(8,out.length,true);return out;
}
window.runPatchesCase=async({mode,approved,inputs,dense})=>{
  const base=new URL("/case/"+mode+"/dist/",location.origin).href;
  const mod=await trustedWrapper(approved,base);
  const options=()=>({approvedRecord:approved,artifactBaseUrl:base,requestedFamilies:families.slice()});
  async function init(){const r=await mod.initializePatches(options());check(r.kind==="ready","initialize-patches");return r.binding;}
  const source=name=>bytes(inputs[name]);
  const doc=name=>JSON.parse(dec.decode(source(name)));
  if(mode==="locality-gap-ownership"){
    const observations=[];
    for(const [name,target,n] of [["small","p000500",1000],["large","p002500",5000]]){
      const b=await init(),before=doc(name+"-before.json"),h=opened(b.openKnownPortable(source(name+"-before.json")),"open-locality");
      const held=ok(b.readContext(h),"initial-held");equal([held.stamp,held.revision],["1","0"],"initial-context");
      const first=b.dispatch(h,held.lineage,source(name+"-first.bin"));
      const firstReply=await reply(b,first,source(name+"-first.scp1"),"changed");
      equal(firstReply.raw.byteLength,199,"local-delta-size");
      equal(b.checkPatchContinuity(held,first),{kind:"contiguous-to-stage"},"first-contiguous");
      const stagedFirst=applyPatch(before,firstReply.data);const expectedFirst=doc(name+"-after.json");equal(stagedFirst,expectedFirst,"first-independent-stage");
      const actualFirst=inspect(b,h,expectedFirst);const firstModelSha=await modelHash(actualFirst);
      equal(firstModelSha,await sha(source(name+"-after.json")),"first-full-actual-digest");
      const carriedFirst=ok(b.carryPatchContext(held,first),"explicit-carried-first");
      const now=ok(b.readContext(h),"actual-current");
      const same=b.dispatch(h,now.lineage,source(name+"-same.bin"));
      const sameReply=await reply(b,same,source(name+"-same.scp1"),"no-change");equal(sameReply.raw.byteLength,159,"local-nochange-size");
      equal(b.checkPatchContinuity(held,same),{kind:"gap",reason:"wrong-base"},"missed-nochange-gap");
      equal(b.checkPatchContinuity(carriedFirst,same),{kind:"no-change"},"actual-nochange-held");
      check(ok(b.carryPatchContext(carriedFirst,same),"carry-nochange")===carriedFirst,"nochange-same-context");
      equal(b.checkPatchContinuity(first.context,same),{kind:"snapshot-required"},"observation-not-held");
      equal(b.checkPatchContinuity(now,same),{kind:"snapshot-required"},"bare-current-not-held");
      const second=b.dispatch(h,now.lineage,source(name+"-second.bin"));
      const secondReply=await reply(b,second,source(name+"-second.scp1"),"changed");
      equal(secondReply.raw.byteLength,199,"local-second-size");
      equal(b.checkPatchContinuity(held,second),{kind:"gap",reason:"wrong-base"},"missed-first-gap");
      equal(b.carryPatchContext(held,second),{kind:"gap",reason:"wrong-base"},"gap-cannot-carry");
      equal(b.checkPatchContinuity(carriedFirst,second),{kind:"contiguous-to-stage"},"staged-next");
      const stagedSecond=applyPatch(stagedFirst,secondReply.data);const expectedSecond=doc(name+"-second.json");equal(stagedSecond,expectedSecond,"second-independent-stage");
      const actualSecond=inspect(b,h,expectedSecond),secondModelSha=await modelHash(actualSecond);
      equal(secondModelSha,await sha(source(name+"-second.json")),"second-full-actual-digest");
      const carriedSecond=ok(b.carryPatchContext(carriedFirst,second),"explicit-carried-second");
      equal([held.revision,carriedSecond.revision],["0","2"],"held-unchanged");
      equal(before.blocks.find(r=>r.blockId===target).text,`Entry ${target.slice(1)} seed 20261228`,"held-model-unchanged");
      const copied={...first};
      refused(b.readPatchBytes(copied),"invalid-patch-receipt","copied-result");
      refused(b.checkPatchContinuity({...held},first),"invalid-patch-receipt","copied-context");
      const display=ok(mod.decodeCompactPatch(firstReply.raw),"display-only");
      refused(b.checkPatchContinuity(display.context,first),"invalid-patch-receipt","display-context");
      const mutable=ok(b.readPatchBytes(first),"owned-copy");mutable[0]^=1;
      refused(mod.decodeCompactPatch(mutable),"invalid-compact-response","malformed-copy");
      refused(mod.decodeCompactPatch(firstReply.raw.subarray(0,18)),"invalid-compact-response","truncated-display");
      equal(hex(ok(b.readPatchBytes(first),"private-stable")),hex(firstReply.raw),"copy-not-alias");
      const foreign=await init();refused(foreign.readPatchBytes(first),"invalid-patch-receipt","foreign-receipt");
      refused(foreign.checkPatchContinuity(held,first),"invalid-patch-receipt","foreign-context");
      closed(foreign.teardown(),"foreign-teardown");
      const wrong=diagnostic(b.dispatch(h,held.lineage,source(name+"-first.bin")),"core","stale-revision","base-revision-mismatch",undefined);
      equal(ok(b.readContext(h),"still-revision").revision,"2","stale-no-apply");
      closed(b.close(h),"close-locality");
      equal(ok(b.liveDocumentCount(),"count-after-close"),0,"closed-zero");
      equal(hex(ok(b.readPatchBytes(first),"historical-bytes")),hex(firstReply.raw),"owned-after-close");
      closed(b.teardown(),"teardown-locality");
      const commands=await Promise.all(["first","same","second"].map(async part=>{const command=source(name+"-"+part+".bin");return {bytes:command.byteLength,sha256:await sha(command)};}));
      observations.push({name,n,beforeBytes:source(name+"-before.json").byteLength,beforeSha256:await sha(source(name+"-before.json")),commands,first:firstReply.witness,noChange:sameReply.witness,second:secondReply.witness,firstModelSha,secondModelSha,heldRevision:held.revision,actualRevision:carriedSecond.revision,gap:"wrong-base",stale:wrong,copyStable:true,closedLiveCount:0});
    }
    return observations;
  }
  if(mode==="mixed-and-refusal"){
    const b=await init(),before=doc("a.json"),other=doc("b.json"),a=opened(b.openKnownPortable(source("a.json")),"open-a"),h2=opened(b.openKnownPortable(source("b.json")),"open-b");
    const held=ok(b.readContext(a),"actual-held");const r=b.dispatch(a,held.lineage,source("mixed-command.bin"));
    const q=await reply(b,r,source("mixed.scp1"),"changed");equal(q.raw.byteLength,447,"mixed-extent");
    const expected=doc("after.json"),staged=applyPatch(before,q.data);equal(staged,expected,"eight-ordered-staged");
    const actual=inspect(b,a,expected);inspect(b,h2,other);
    const carried=ok(b.carryPatchContext(held,r),"carry-mixed");
    equal(carried.revision,"1","one-actual-revision");
    const late=diagnostic(b.dispatch(a,held.lineage,source("late-invalid-command.bin")),"core","invalid-range","not-scalar-boundary",1);
    const stale=diagnostic(b.dispatch(a,held.lineage,source("mixed-command.bin")),"core","stale-revision","base-revision-mismatch",undefined);
    const count=diagnostic(b.dispatch(a,held.lineage,source("over-count-command.bin")),"wire","quota-rejected","limit-exceeded",undefined);
    equal(count.limit,{id:"batch-operations",maximum:1024},"count-limit");
    equal(ok(b.readContext(a),"post-refusal").revision,"1","no-applied-revision");
    const postA=inspect(b,a,expected),postB=inspect(b,h2,other);equal(ok(b.liveDocumentCount(),"two-live"),2,"no-leak");
    closed(b.teardown(),"mixed-teardown");equal(ok(b.liveDocumentCount(),"mixed-closed"),0,"closed-count");
    const commands=await Promise.all(["mixed-command.bin","late-invalid-command.bin","over-count-command.bin"].map(async name=>{const command=source(name);return {name,bytes:command.byteLength,sha256:await sha(command)};}));
    return {actual:q.witness,commands,actualModelSha256:await modelHash(actual),postRefusalModelSha256:await modelHash(postA),independentSurvivorSha256:await modelHash(postB),late,stale,count,liveAfter:0};
  }
  if(mode==="selection-and-leading-scalar"){
    const b=await init(),before=doc("a.json"),cases=["nochange-backward","delete-ancestor","delete-both","delete-direct","combine-before","combine-after","split-specialized"],observations=[];
    for(const name of cases){
      const h=opened(b.openKnownPortable(source("a.json")),"open-selection");
      const held=ok(b.readContext(h),"selection-held"),command=bound(source("sel-"+name+".bin"),held.stamp);
      const r=b.dispatch(h,held.lineage,command);
      const expected=bound(source("sel-"+name+".scp1"),held.stamp,13);
      const q=await reply(b,r,expected,name==="nochange-backward"?"no-change":"changed");
      const staged=applyPatch(before,q.data),actual=inspect(b,h,staged);
      const carried=ok(b.carryPatchContext(held,r),"selection-carry");
      if(name==="nochange-backward")check(carried===held,"range-nochange-retains-held");
      closed(b.close(h),"selection-close");
      observations.push({name,...q.witness,modelSha256:await modelHash(actual),commandSha256:await sha(command)});
    }
    const bad=opened(b.openKnownPortable(source("a.json")),"open-conflict"),held=ok(b.readContext(bad),"conflict-held");
    const conflictCommand=bound(source("sel-combine-adjust.bin"),held.stamp);
    const conflict=diagnostic(b.dispatch(bad,held.lineage,conflictCommand),"core","invalid-range","conflicting-affinity",undefined);
    const conflictRevision=ok(b.readContext(bad),"conflict-no-commit").revision;
    equal(conflictRevision,"0","conflict-revision");const conflictModel=inspect(b,bad,before);closed(b.close(bad),"conflict-close");
    const bomBefore=doc("bom-text-before.json"),bom=opened(b.openKnownPortable(source("bom-text-before.json")),"open-bom-text"),bc=ok(b.readContext(bom),"bom-held");
    const command=bound(source("bom-text-command.bin"),bc.stamp),r=b.dispatch(bom,bc.lineage,command);
    const q=await reply(b,r,bound(source("bom-text.scp1"),bc.stamp,13),"changed");
    const after=doc("bom-text-after.json");equal(applyPatch(bomBefore,q.data),after,"bom-staged");
    const bomModel=inspect(b,bom,after);equal(q.data.selection.endpoint.blockId,"\ufeffP1","bom-id");equal(q.data.records[0].insertedText,"\ufeff","bom-text");
    closed(b.teardown(),"selection-teardown");equal(ok(b.liveDocumentCount(),"selection-closed"),0,"selection-cleanup");
    return {observations,conflict:{diagnostic:conflict,commandBytes:conflictCommand.length,commandSha256:await sha(conflictCommand),revision:conflictRevision,modelSha256:await modelHash(conflictModel)},bom:{...q.witness,commandBytes:command.length,commandSha256:await sha(command),modelSha256:await modelHash(bomModel)},liveAfter:0};
  }
  if(mode==="actual-dense-limit-and-recovery"){
    const results=[];
    for(const extra of [0,1]){
      const b=await init(),h=opened(b.openKnownPortable(source("dense-empty.json")),"open-dense"),held=ok(b.readContext(h),"dense-held");
      const command=denseCommand(extra),wanted=extra?dense.commandPlusOne:dense.commandAtCap;
      equal(command.byteLength,wanted.bytes,"dense-command-bytes");equal(await sha(command),wanted.sha256,"dense-command-digest");
      const result=b.dispatch(h,held.lineage,command),raw=ok(b.readPatchBytes(result),"dense-owned");
      const reference=extra?dense.expectedRecovery:dense.expectedDelta;
      equal(raw.byteLength,reference.bytes,"dense-output-extent");equal(await sha(raw),reference.sha256,"dense-output-digest");
      equal([result.kind,result.context.baseRevision,result.context.revision],["accepted","0","1"],"dense-actual-commit");
      equal(ok(b.readRootId(h,0),"dense-root-a"),"pA","dense-root-a-value");
      equal(ok(b.readRootId(h,1),"dense-root-b"),"pB","dense-root-b-value");
      equal(ok(b.readText(h,"pA"),"dense-text-a").length,1048576,"dense-text-a-value");equal(ok(b.readText(h,"pB"),"dense-text-b").length,1048552+extra,"dense-text-b-value");
      equal(ok(b.readMarkRunCount(h,"pA"),"dense-marks-a"),1048576,"dense-marks-a-value");equal(ok(b.readMarkRunCount(h,"pB"),"dense-marks-b"),582524,"dense-marks-b-value");
      let recovery=null;
      if(extra){
        equal(result.projection,"snapshot-required","dense-recovery");equal(result.reason,"delta-limit","dense-cause");
        const parsed=ok(b.readPatch(result),"dense-recovery-parsed");equal(parsed.kind,"snapshot-required","dense-recovery-not-delta");
        equal(b.checkPatchContinuity(held,result),{kind:"snapshot-required"},"dense-no-advance");
        equal(b.carryPatchContext(held,result),{kind:"snapshot-required"},"dense-no-carry");
        const current=ok(b.readContext(h),"dense-actual-current");
        const same=b.dispatch(h,current.lineage,denseFollowup(false));equal(same.kind,"no-change","dense-later-nochange");
        equal(b.checkPatchContinuity(result.context,same),{kind:"snapshot-required"},"recovery-no-reset");
        equal(b.carryPatchContext(result.context,same),{kind:"snapshot-required"},"recovery-nochange-no-carry");
        const next=b.dispatch(h,current.lineage,denseFollowup(true));equal(next.kind,"accepted","dense-later-changed");equal(next.projection,"compact","dense-later-compact");
        equal(next.context.revision,"2","dense-next-actual-revision");
        equal(b.checkPatchContinuity(same.context,next),{kind:"snapshot-required"},"later-nochange-not-held");
        equal(b.checkPatchContinuity(held,next),{kind:"gap",reason:"wrong-base"},"old-still-gap");
        equal(b.carryPatchContext(result.context,next),{kind:"snapshot-required"},"sticky-no-reset");
        equal(ok(b.readText(h,"pC"),"dense-later-model"),"x","dense-later-model-value");
        const fresh=opened(b.openKnownPortable(source("small-before.json")),"fresh-independent-lineage"),freshHeld=ok(b.readContext(fresh),"fresh-held");
        const freshResult=b.dispatch(fresh,freshHeld.lineage,bound(source("small-first.bin"),freshHeld.stamp));
        equal(freshResult.projection,"compact","fresh-lineage-compact");
        equal(b.checkPatchContinuity(freshHeld,freshResult),{kind:"contiguous-to-stage"},"recovery-fence-lineage-scoped");
        closed(b.close(fresh),"fresh-close");
        recovery={reason:result.reason,controlHex:hex(raw),oldHeldRevision:held.revision,laterActualRevision:next.context.revision,stickyRecovery:true,freshLineageContiguous:true};
      }else{
        equal(result.projection,"compact","dense-exact-compact");equal(b.checkPatchContinuity(held,result),{kind:"contiguous-to-stage"},"dense-exact-contiguous");
        // A large decoded JS record graph/device memory is not qualified.
        // Actual native output and checked structural validation/owned bytes
        // already exercised; no test-only conversion to giant host objects.
      }
      closed(b.close(h),"dense-close");equal(ok(b.liveDocumentCount(),"dense-zero"),0,"dense-live-zero");closed(b.teardown(),"dense-teardown");
      results.push({extra,commandBytes:command.byteLength,commandSha256:await sha(command),responseBytes:raw.byteLength,responseSha256:await sha(raw),acceptedRevision:result.context.revision,recovery,liveAfterClose:0});
    }
    return results;
  }
  if(mode==="profile-mismatch"){
    const bootstrap=refused(await mod.initializeBootstrap(options()),"unsupported-bootstrap-family","profile-abi1");
    const handles=refused(await mod.initializeHandles(options()),"unsupported-bootstrap-family","profile-abi2");
    const dispatch=refused(await mod.initializeDispatch(options()),"unsupported-bootstrap-family","profile-abi3");
    const full=refused(await mod.initializePatches({...options(),requestedFamilies:[...families,"explicit-snapshot","dispatch"]}),"unsupported-bootstrap-family","profile-full");
    const b=await init();equal(ok(b.liveDocumentCount(),"initial-zero"),0,"initial-live");closed(b.teardown(),"profile-teardown");
    return {bootstrap,handles,dispatch,full,live:0};
  }
  throw Error("fixture-unknown-case");
};
