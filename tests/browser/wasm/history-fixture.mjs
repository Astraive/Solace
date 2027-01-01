// Actual explicit ordinary ABI6 owner only. Exact independently authored
// raw expected history and portable/SPS1 pins precede every observation.
const check=(x,label)=>{if(!x)throw Error("fixture-"+label);};
const stable=x=>JSON.stringify(x,(_,v)=>v&&typeof v==="object"&&!Array.isArray(v)?Object.fromEntries(Object.keys(v).sort().map(k=>[k,v[k]])):v);
const eq=(x,y,label)=>check(stable(x)===stable(y),label);
const hex=b=>Array.from(b,x=>x.toString(16).padStart(2,"0")).join("");
const sha=async b=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",b)));
const bytes=x=>Uint8Array.from(atob(x),c=>c.charCodeAt(0));
const ok=(r,label)=>{check(r.kind==="ok",label);return r.value;};
const refused=(r,code,label)=>{check(r.kind==="refused"&&r.diagnostic.code===code,label);return r.diagnostic;};
const opened=(r,label)=>{check(r.kind==="opened",label);return r.handle;};
const closed=(r,label)=>check(r.kind==="closed",label);
const witness=async b=>({bytes:b.byteLength,sha256:await sha(b),hex:hex(b)});
const contextOnly=({lineage,...rest})=>rest;
async function load(approved,base){
  const row=approved.manifest.artifacts.find(x=>x.kind==="js-wrapper");
  const response=await fetch(new URL(row.path,base),{cache:"no-store",redirect:"error"});
  check(response.ok&&response.body&&row.sizeBytes>0&&row.sizeBytes<=134217728,"wrapper-fetch");
  const reader=response.body.getReader(),parts=[];let n=0;
  try{while(true){const x=await reader.read();if(x.done)break;n+=x.value.byteLength;check(n<=row.sizeBytes,"wrapper-extent");parts.push(x.value);}}
  finally{reader.releaseLock();}
  eq(n,row.sizeBytes,"wrapper-length");
  const raw=new Uint8Array(n);let p=0;for(const part of parts){raw.set(part,p);p+=part.byteLength;}
  eq(await sha(raw),row.sha256,"wrapper-integrity");
  const url=URL.createObjectURL(new Blob([raw],{type:"text/javascript"}));
  try{return await import(url);}finally{URL.revokeObjectURL(url);}
}
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const decode=new TextDecoder("utf-8",{fatal:true});
function model(raw){
  const v=new DataView(raw.buffer,raw.byteOffset,raw.byteLength);let p=0;
  function take(n){check(n>=0&&p+n<=raw.byteLength,"sps-extent");const at=p;p+=n;return at;}
  const u8=()=>v.getUint8(take(1)),u16=()=>v.getUint16(take(2),true),u32=()=>v.getUint32(take(4),true),u64=()=>v.getBigUint64(take(8),true).toString();
  const text=n=>decode.decode(raw.subarray(take(n),p));
  const id=()=>{const n=u16();check(n>0&&n<=256,"sps-id");return text(n);};
  eq(text(4),"SPS1","sps-magic");eq([u16(),u16(),u32()],[1,0,raw.byteLength],"sps-frame");
  const context={stamp:u64(),documentId:id(),schemaId:id(),schemaVersion:u32(),validationProfile:id(),segmentationProfile:id(),revision:u64()};
  const list=(n,f)=>{check(n<=100000,"sps-count");return Array.from({length:n},f);};
  const rootChildIds=list(u32(),id);
  const blocks=list(u32(),()=>{
    const blockId=id(),kind=u8(),level=u8();check(kind<=2,"sps-kind");
    const childIds=list(u32(),id),type=["group","paragraph","heading"][kind];
    const row={blockId,childIds,properties:kind===2?{level}:{},type};
    const value=text(u32()),runs=list(u32(),()=>{const startByte=u32(),endByte=u32(),bits=u8();check(bits>0&&bits<=3,"sps-marks");return {startByte,endByte,marks:[...(bits&1?["bold"]:[]),...(bits&2?["emphasis"]:[])]};});
    if(kind===0)eq([value,runs,level],["",[],0],"sps-group");
    else{row.text=value;row.markRuns=runs;}return row;
  });
  eq(p,raw.byteLength,"sps-complete");return {context,rootChildIds,blocks};
}
function sameModel(view,portable,revision){
  eq(view.context,{stamp:"1",documentId:portable.documentId,schemaId:portable.schema.id,schemaVersion:portable.schema.version,validationProfile:portable.validationProfile,segmentationProfile:portable.segmentationProfile,revision:String(revision)},"sps-context");
  eq(view.rootChildIds,portable.rootChildIds,"sps-roots");eq(view.blocks,portable.blocks,"sps-model");
}
async function receive(b,start,pin,label){
  check(start.kind==="started"&&start.total===pin.bytes,label+"-start");
  const part=b.readChunk(start.transfer,0);
  check(part.kind==="chunk"&&part.total===pin.bytes&&part.end&&part.bytes.byteLength===pin.bytes,label+"-chunk");
  eq(await sha(part.bytes),pin.sha256,label+"-body");
  const end=b.completeTransfer(start.transfer);check(end.kind==="complete"&&end.total===pin.bytes,label+"-complete");
  eq(contextOnly(end.context),contextOnly(start.context),label+"-context");
  refused(b.readChunk(start.transfer,0),"invalid-transfer",label+"-consumed");
  return {raw:part.bytes,end,witness:await witness(part.bytes)};
}
function stageTwoInserts(view,records){
  // The test stages only the two actual original compact inserts, not a
  // general model/command engine. Verify complete independent expected B.
  eq(records.map(x=>[x.kind,x.id,x.parent,x.index]),[["Insert","G3","G1",1],["Insert","P3","G3",0]],"ordinary-ordered-inserts");
  const rows=new Map(view.blocks.map(x=>[x.blockId,structuredClone(x)]));
  for(const item of records){
    check(!rows.has(item.id)&&rows.has(item.parent),"ordinary-stage-membership");
    const parent=rows.get(item.parent);
    check(item.index<=parent.childIds.length,"ordinary-stage-index");
    parent.childIds.splice(item.index,0,item.id);
    const row={blockId:item.id,childIds:[],properties:{},type:item.block.type};
    if(row.type!=="group"){row.text=item.block.text;row.markRuns=item.block.markRuns;}
    rows.set(item.id,row);
  }
  const ordered=[],visit=id=>{const row=rows.get(id);ordered.push(row);for(const c of row.childIds)visit(c);};
  for(const id of view.rootChildIds)visit(id);
  eq(ordered.length,rows.size,"ordinary-stage-rows");
  return {rootChildIds:view.rootChildIds,blocks:ordered};
}
window.runHistory=async({approved,bank,inputs,pins})=>{
  const base=new URL("/dist/",location.origin).href,mod=await load(approved,base);
  const options={artifactBaseUrl:base,approvedRecord:approved,requestedFamilies:approved.manifest.actualFamilies.slice()};
  refused(await mod.initializeExchange(options),"unsupported-bootstrap-family","old-initializer");
  refused(await mod.initializeHistory({...options,requestedFamilies:options.requestedFamilies.slice(0,19)}),"unsupported-bootstrap-family","old-families");
  const init=await mod.initializeHistory(options);check(init.kind==="ready","history-init");
  const b=init.binding,A=bytes(inputs.A),B=bytes(inputs.B),edit=bytes(inputs.edit),patch=bytes(inputs.patch);
  const modelA=JSON.parse(decode.decode(A)),modelB=JSON.parse(decode.decode(B));
  const history=[],snapshots=[],exports=[],negative={};
  let h=null,other=null,otherHandle=null,teardownAttempted=false;
  try{
    h=opened(b.openKnownPortable(A),"open");
    eq(ok(b.liveDocumentCount(),"live1"),1,"live1");
    const initial=ok(b.readContext(h),"initial-context");
    eq([initial.stamp,initial.baseRevision,initial.revision],["1","0","0"],"initial-context");
    const initialStart=b.beginSnapshot(h);
    refused(b.readHistoryState(h,initial),"dispatch-busy","transfer-busy");
    refused(b.replayHistory(h,initial,"undo"),"dispatch-busy","transfer-busy-mutation");
    const a0=await receive(b,initialStart,pins.A0,"a0");
    sameModel(model(a0.raw),modelA,0);snapshots.push(a0.witness);
    let held=ok(b.adoptSnapshot(h,a0.end.completion),"adopt-a0");
    const observation=async(i,context,action)=>{
      const expected=bank.rows[i],result=action==="read"?b.readHistoryState(h,context):action==="boundary"?b.endTypingRun(h,context):b.replayHistory(h,context,action);
      const raw=ok(b.readHistoryBytes(result),expected.id+"-receipt");
      const rawWitness=await witness(raw);eq(rawWitness,expected.response,expected.id+"-raw");
      check(Object.isFrozen(result)&&Object.isFrozen(result.context)&&Object.isFrozen(result.summary),expected.id+"-owned");
      eq([result.context.baseRevision,result.context.revision,result.summary.undoGroups,result.summary.redoGroups,result.summary.logicalBytes],
        [String(expected.baseRevision),String(expected.currentRevision),expected.undoGroups,expected.redoGroups,expected.logicalBytes],expected.id+"-fields");
      raw.fill(0);eq(await witness(ok(b.readHistoryBytes(result),expected.id+"-copy")),expected.response,expected.id+"-copy");
      history.push({id:expected.id,result:{...result,context:contextOnly(result.context)},raw:rawWitness});
      return result;
    };
    const initialRead=await observation(0,held,"read");
    refused(b.readHistoryBytes({...initialRead}),"invalid-history-receipt","forged-receipt");
    refused(b.readHistoryState(h,{...held}),"invalid-history-context","forged-context");
    refused(b.replayHistory(h,held,"not-a-direction"),"invalid-history-direction","invalid-direction");
    const independent=await mod.initializeHistory(options);check(independent.kind==="ready","independent-init");
    other=independent.binding;otherHandle=opened(other.openKnownPortable(A),"independent-open");
    const foreign=ok(other.readContext(otherHandle),"independent-context");
    eq(contextOnly(foreign),contextOnly(held),"same-lexical-foreign");
    refused(b.readHistoryState(h,foreign),"invalid-history-context","foreign-context");
    refused(b.replayHistory(h,foreign,"undo"),"invalid-history-context","foreign-replay");
    refused(other.readHistoryBytes(initialRead),"invalid-history-receipt","foreign-receipt");
    refused(b.readHistoryState(otherHandle,held),"invalid-handle","foreign-handle");
    closed(other.close(otherHandle),"foreign-close");otherHandle=null;closed(other.teardown(),"foreign-teardown");other=null;
    await observation(1,held,"undo");await observation(2,held,"redo");
    const ordinary=b.dispatch(h,held.lineage,edit);
    check(ordinary.kind==="accepted"&&ordinary.projection==="compact","ordinary-accepted");
    const actualPatch=ok(b.readPatchBytes(ordinary),"ordinary-bytes");
    eq(hex(actualPatch),hex(patch),"ordinary-exact-scp1");
    const decoded=ok(b.readPatch(ordinary),"ordinary-decoded");
    eq(b.checkPatchContinuity(held,ordinary),{kind:"contiguous-to-stage"},"ordinary-contiguous");
    const staged=stageTwoInserts(model(a0.raw),decoded.records);
    eq(staged,{rootChildIds:modelB.rootChildIds,blocks:modelB.blocks},"ordinary-stage-complete");
    const originalHeld=held;held=ok(b.carryPatchContext(held,ordinary),"ordinary-carry");
    eq([held.baseRevision,held.revision],["0","1"],"ordinary-carry-context");
    await observation(3,held,"read");
    // Explicit capture solely as an intentional stale-completion control;
    // ordinary compact was already fully staged and carried above.
    const oldB=await receive(b,b.beginSnapshot(h),pins.B1,"old-b1");
    sameModel(model(oldB.raw),modelB,1);snapshots.push(oldB.witness);
    const undone=await observation(4,held,"undo");
    check(undone.kind==="restored"&&undone.projection==="snapshot-required"&&undone.direction==="undo","undo-disposition");
    eq(undone.replay,{transactionCount:1,recordCount:2,rootTouched:false},"undo-replay");
    eq(undone.selection,{kind:"mapped-caret",endpoint:{blockId:"P1",utf8Byte:5,utf16CodeUnit:5,graphemeOrdinal:5,affinity:"after",adjusted:false,lastMechanicalByte:5}},"undo-selection");
    eq(b.checkPatchContinuity(originalHeld,ordinary),{kind:"snapshot-required"},"old-compact-fence");
    const stale=b.readHistoryState(h,held);check(stale.kind==="refused"&&stale.diagnostic.reason==="base-revision-mismatch","native-stale-context");
    negative.stale=stale;
    refused(b.replayHistory(h,held,"undo"),"history-snapshot-required","retry-after-replay");
    refused(b.adoptSnapshot(h,oldB.end.completion),"stale-capture","stale-completion");
    const current2=ok(b.readContext(h),"current-r2");
    refused(b.replayHistory(h,current2,"redo"),"history-snapshot-required","unheld-current");
    await observation(5,current2,"read");
    const a2=await receive(b,b.beginSnapshot(h),pins.A2,"a2");
    sameModel(model(a2.raw),modelA,2);snapshots.push(a2.witness);
    held=ok(b.adoptSnapshot(h,a2.end.completion),"adopt-a2");
    refused(b.adoptSnapshot(h,a2.end.completion),"invalid-transfer","adopt-a2-one-use");
    const exA=await receive(b,b.beginExport(h,target),pins.A,"export-a2");
    eq(hex(exA.raw),hex(A),"export-a2-exact");exports.push(exA.witness);
    await observation(6,held,"undo");
    const redone=await observation(7,held,"redo");
    check(redone.kind==="restored"&&redone.projection==="snapshot-required"&&redone.direction==="redo","redo-disposition");
    eq(redone.selection,undone.selection,"redo-selection");eq(redone.replay,undone.replay,"redo-replay");
    const b3=await receive(b,b.beginSnapshot(h),pins.B3,"b3");
    sameModel(model(b3.raw),modelB,3);snapshots.push(b3.witness);
    held=ok(b.adoptSnapshot(h,b3.end.completion),"adopt-b3");
    await observation(8,held,"read");await observation(9,held,"boundary");await observation(10,held,"redo");
    const exB=await receive(b,b.beginExport(h,target),pins.B,"export-b3");
    eq(hex(exB.raw),hex(B),"export-b3-exact");exports.push(exB.witness);
    const old=h;closed(b.close(h),"close");h=null;
    refused(b.readHistoryState(old,held),"invalid-handle","closed-history");
    eq(await witness(ok(b.readHistoryBytes(undone),"retained-history")),bank.rows[4].response,"retained-raw");
    eq(ok(b.liveDocumentCount(),"live0"),0,"live0");teardownAttempted=true;closed(b.teardown(),"teardown");
    return {history,snapshots,exports,negative,ordinary:{raw:await witness(actualPatch),stagedBeforeCarry:true,implicitCapture:false,context:contextOnly(ordinary.context)},liveAfterClose:0,closed:true,foreignClosed:true};
  }finally{
    if(other){if(otherHandle)other.close(otherHandle);other.teardown();}
    if(h)b.close(h);
    if(!teardownAttempted){teardownAttempted=true;b.teardown();}
  }
};
