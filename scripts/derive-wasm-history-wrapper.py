"""Explicit ABI6 wrapper derivation from the immutable ABI5 owner template.
Only the new negotiated profile, private history parser/methods, feature
flag and initializer are added. All original owner operations remain exact.
"""
import hashlib
import json
import re

WRAPPER_SHA = "06e003d239cf9de4b606bb21d8d2ce0fc97b69b7068745904ccb3df406d9a9fb"
TYPES_SHA = "2a07a98bda9030e2de943fdaef216a66ad01b5f998ecb67e90e6ec38c9003bf2"
SCOPE = "wasm015-history-replay-v1"
WIRE = "wasm015-bounded-history-control-v1"

# Distinct history wire parser. Neither raw history controls nor native keys
# are exported: only actual issued replies have raw readback authority.
PARSER = r'''
const MAX_HISTORY_CONTROL=4096;
function historySelection(r){
  const tag=r.u8();
  if(tag===0)return {kind:"unrequested"};
  if(tag===1)return {kind:"mapped-caret",endpoint:patchEndpoint(r)};
  if(tag===2){
    const anchor=patchEndpoint(r),focus=patchEndpoint(r),direction=r.u8();patchRequire(direction<=2);
    return {kind:"mapped-range",anchor,focus,direction:["forward","backward","collapsed"][direction]};
  }
  if(tag===3){
    const count=r.u8();patchRequire(count===1||count===2);
    const affected=[],seen=new Set();
    for(let i=0;i<count;i++){
      const role=r.u8(),reason=r.u8();patchRequire(role<=2&&reason<=3&&!seen.has(role));
      seen.add(role);affected.push({role:patchRoles[role],reason:patchReasons[reason]});
    }
    let surviving=null;
    if(r.bool()){
      const role=r.u8();patchRequire(role===1||role===2);patchRequire(count===1&&!seen.has(0)&&!seen.has(role));
      surviving={role:patchRoles[role],endpoint:patchEndpoint(r)};
    }
    if(count===2)patchRequire(affected[0].role==="anchor"&&affected[1].role==="focus"&&surviving===null);
    else if(seen.has(0))patchRequire(surviving===null);
    // Real history restoration may lose a single endpoint and provide no
    // surviving endpoint. Do not relax the ordinary SCP1 selection parser.
    return {kind:"unresolved",affected,surviving};
  }
  throw new Refusal("invalid-history-response");
}
function historyRequest(current,action){
  const fields=[current.documentId,current.schemaId,current.validationProfile,current.segmentationProfile].map(s=>encoder.encode(s));
  patchRequire(fields.every(x=>x.byteLength>0&&x.byteLength<=256));
  const extent=12+8+4+8+1+fields.reduce((n,x)=>n+2+x.byteLength,0);
  patchRequire(extent<=MAX_HISTORY_CONTROL);
  const bytes=new Bytes(extent),v=new DataView(bytes.buffer);let p=0;
  const u8=n=>{v.setUint8(p,n);p+=1;},u16=n=>{v.setUint16(p,n,true);p+=2;},u32=n=>{v.setUint32(p,n,true);p+=4;},u64=n=>{v.setBigUint64(p,BigInt(n),true);p+=8;};
  function token(x){u16(x.byteLength);bytes.set(x,p);p+=x.byteLength;}
  for(const n of [83,72,81,49])u8(n);
  u16(1);u16(0);u32(extent);u64(current.stamp);
  token(fields[0]);token(fields[1]);u32(current.schemaVersion);token(fields[2]);token(fields[3]);u64(current.revision);u8(action);
  patchRequire(p===extent);return bytes;
}
function historyResponse(bytes){
  const n=typedLength.call(bytes);patchRequire(n>=8&&n<=MAX_HISTORY_CONTROL);
  const r=new PatchReader(bytes);r.magic("SHR1");patchRequire(r.u8()===1);
  const tag=r.u8();patchRequire(tag<=7&&r.u16()===n);
  const restored=tag===1||tag===2||tag===6||tag===7;
  const context=patchContext(r,restored);
  if(tag===6||tag===7){r.done();return {tag,context,summary:null,selection:null,replay:null};}
  const undoGroups=r.u16(),redoGroups=r.u16(),logicalBytes=r.u32();
  patchRequire(undoGroups+redoGroups<=100&&logicalBytes<=8388608&&((undoGroups+redoGroups===0)===(logicalBytes===0)));
  const barrierTag=r.u8();patchRequire(barrierTag<=2);
  const revision=()=>{const value=r.u64();patchRequire(value<=BigInt(context.revision));return value.toString();};
  const barrier=barrierTag===0?null:{reason:barrierTag===1?"over-budget":"external-change",revision:revision()};
  const evictedThrough=r.bool()?revision():null,typingActive=r.bool();
  function top(count){
    const present=r.bool();patchRequire(present===(count>0));
    if(!present)return null;
    const firstRevision=revision(),lastRevision=revision(),transactions=r.u32(),logicalBytes=r.u32();
    patchRequire(BigInt(firstRevision)<=BigInt(lastRevision)&&transactions>0&&logicalBytes>0&&logicalBytes<=8388608);
    return {firstRevision,lastRevision,transactions,logicalBytes};
  }
  const undoTop=top(undoGroups),redoTop=top(redoGroups);
  patchRequire((undoTop?.logicalBytes??0)+(redoTop?.logicalBytes??0)<=logicalBytes);
  patchRequire(!typingActive||undoTop!==null);
  if(tag===3)patchRequire(undoGroups===0);
  if(tag===4)patchRequire(redoGroups===0);
  if(tag===5)patchRequire(!typingActive);
  const summary={undoGroups,redoGroups,logicalBytes,barrier,evictedThrough,typingActive,undoTop,redoTop};
  let replay=null,selection=null;
  if(restored){
    patchRequire(!typingActive&&(tag===1?redoGroups>0:undoGroups>0));
    const transactionCount=r.u32(),recordCount=r.u32(),rootTouched=r.bool();
    patchRequire(transactionCount>0&&recordCount>0);
    replay={transactionCount,recordCount,rootTouched};selection=historySelection(r);
  }
  r.done();return {tag,context,summary,replay,selection};
}
function freezeHistory(value){
  if(value!==null&&typeof value==="object"){
    for(const child of Object.values(value))freezeHistory(child);
    freezeHandleObject(value);
  }
  return value;
}
'''
OWNER = r'''
  // This addition exists only in the derived ABI6 owner closure. The
  // genuine old owner tokens, adoption gate and recovery fence are reused.
  const issuedHistory=new WeakMap();
  function historyControl(token,held,action){
    const checked=lookup(token);if(checked.kind!=="ok")return checked;
    if(action==="undo")action=1;else if(action==="redo")action=2;
    if(action!==0&&action!==1&&action!==2&&action!==3)return refused("invalid-history-direction");
    const source=weakGet.call(issuedContexts,held),lineage=mapGet.call(lineageTokens,token);
    if(source===undefined||lineage===undefined||source.lineage!==lineage)return refused("invalid-history-context");
    const asserted=lookupLineage(lineage);if(asserted.kind!=="ok")return asserted;
    if(activeExchange&&activeExchange.handle===token)return refused("dispatch-busy");
    // Current metadata is readable, but neither replay nor an explicit
    // grouping mutation may cross an unadopted/gapped projection.
    if(action!==0&&(!source.heldEligible||weakHas.call(recoveryFences,lineage)))return refused("history-snapshot-required");
    let request;
    try{request=historyRequest(source,action);}catch{return refused("invalid-history-context");}
    let raw;
    try{raw=registry.history_control(checked.value,asserted.value,request);}
    catch(error){
      const result=normalizeNativeFailure(error,"dispatch");
      if(result.kind==="outcome-uncertain")return uncertain();
      return result;
    }
    try{
      const captured=captureOwned(raw,MAX_HISTORY_CONTROL);
      require(captured.kind==="ok","invalid-history-response");
      const fields=historyResponse(captured.value),c=fields.context;
      require((action===0&&fields.tag===0)||(action===1&&[1,3,6].includes(fields.tag))||
        (action===2&&[2,4,7].includes(fields.tag))||(action===3&&fields.tag===5),"invalid-history-response");
      require(c.baseRevision===source.revision&&c.stamp===source.stamp&&c.documentId===source.documentId&&
        c.schemaId===source.schemaId&&c.schemaVersion===source.schemaVersion&&c.validationProfile===source.validationProfile&&
        c.segmentationProfile===source.segmentationProfile&&mapGet.call(lineageTokens,token)===lineage,"invalid-history-response");
      const restored=[1,2,6,7].includes(fields.tag);
      if(restored)weakAdd.call(recoveryFences,lineage);
      const context=mintContext(c,lineage,false),byteLength=typedLength.call(captured.value);
      const direction=fields.tag===1||fields.tag===3||fields.tag===6?"undo":"redo";
      const result=restored?{kind:"restored",direction,projection:"snapshot-required",context,summary:fields.summary,
          replay:fields.replay,selection:fields.selection,byteLength}
        :fields.tag===3||fields.tag===4?{kind:"empty-history",direction,context,summary:fields.summary,byteLength}
        :{kind:fields.tag===0?"history-state":"typing-run-ended",context,summary:fields.summary,byteLength};
      freezeHistory(result);weakSet.call(issuedHistory,result,{raw:captured.value});
      return result;
    }catch{return uncertain();}
  }
  binding.readHistoryState=(token,context)=>historyControl(token,context,0);
  binding.replayHistory=(token,context,direction)=>historyControl(token,context,direction==="undo"||direction==="redo"?direction:null);
  binding.endTypingRun=(token,context)=>historyControl(token,context,3);
  // Historical owned bytes remain readable by the issuing binding after
  // later events/close, but do not mint any new live authority.
  binding.readHistoryBytes=result=>{
    const item=weakGet.call(issuedHistory,result);
    if(item===undefined)return refused("invalid-history-receipt");
    const copied=captureOwned(item.raw,MAX_HISTORY_CONTROL);
    return copied.kind==="ok"?copied:refused("history-output-unavailable");
  };
'''
TYPES = '''
declare const historyReceiptBrand:unique symbol;
export type HistoryDirection="undo"|"redo";
export interface HistoryGroup {readonly firstRevision:string;readonly lastRevision:string;readonly transactions:number;readonly logicalBytes:number}
export interface HistorySummary {
  readonly undoGroups:number;readonly redoGroups:number;readonly logicalBytes:number;
  readonly barrier:{readonly reason:"over-budget"|"external-change";readonly revision:string}|null;
  readonly evictedThrough:string|null;readonly typingActive:boolean;readonly undoTop:HistoryGroup|null;readonly redoTop:HistoryGroup|null;
}
export type HistoryReplay={readonly transactionCount:number;readonly recordCount:number;readonly rootTouched:boolean};
export type IssuedHistoryResult=(
  | {readonly kind:"history-state"|"typing-run-ended";readonly context:DispatchContext;readonly summary:HistorySummary;readonly byteLength:number}
  | {readonly kind:"empty-history";readonly direction:HistoryDirection;readonly context:DispatchContext;readonly summary:HistorySummary;readonly byteLength:number}
  | ({readonly kind:"restored";readonly direction:HistoryDirection;readonly context:DispatchContext;readonly projection:"snapshot-required";readonly byteLength:number}
      &({readonly summary:HistorySummary;readonly selection:PatchSelection;readonly replay:HistoryReplay}
       |{readonly summary:null;readonly selection:null;readonly replay:null}))
)&{readonly [historyReceiptBrand]:never};
export type HistoryResult=IssuedHistoryResult|DispatchRefused|NotCommitted|OutcomeUncertain;
export interface HistoryBinding extends ExchangeBinding {
  /** Actual current owner state; result context alone is not an adopted view. */
  readHistoryState(handle:DocumentHandle,current:DispatchContext):HistoryResult;
  /** One genuine projected replay; explicit complete capture/adopt required on restore. */
  replayHistory(handle:DocumentHandle,held:DispatchContext,direction:HistoryDirection):HistoryResult;
  endTypingRun(handle:DocumentHandle,held:DispatchContext):HistoryResult;
  /** Fresh owned raw SHR1 copy from an actual result issued by this binding. */
  readHistoryBytes(result:IssuedHistoryResult):Read<Uint8Array>;
}
export type HistoryInitialization={readonly kind:"ready";readonly binding:HistoryBinding}|DispatchRefused;
export function initializeHistory(options:ExchangeInitializationOptions):Promise<HistoryInitialization>;
'''

def once(source,before,after):
    if source.count(before)!=1:
        raise RuntimeError("history-wrapper-substitution")
    return source.replace(before,after,1)

def derive(wrapper:bytes,declarations:bytes,plan:dict,pair:str,source_revision:str)->tuple[bytes,bytes]:
    if hashlib.sha256(wrapper).hexdigest()!=WRAPPER_SHA or hashlib.sha256(declarations).hexdigest()!=TYPES_SHA:
        raise RuntimeError("history-wrapper-source-identity")
    static=plan["staticManifest"]
    if (static["scope"],static["abiRevision"],static["wireKind"],static["wireRevision"],static["schema"])!=(SCOPE,6,WIRE,1,"solace.wasm-history-artifact.v1"):
        raise RuntimeError("history-wrapper-scope")
    if len(static["actualFamilies"])!=22 or static["actualFamilies"][-3:]!=["read-history-state-v1","replay-local-history-v1","end-typing-run-v1"] or plan["cargoFlags"][-2:]!=["--features","ordinary-history-replay"] or static["limits"]["historyControlBytes"]!=4096:
        raise RuntimeError("history-wrapper-scope")
    if re.fullmatch(r"[0-9a-f]{64}",pair) is None or re.fullmatch(r"[0-9a-f]{40}",source_revision) is None:
        raise RuntimeError("history-wrapper-pair")
    original=wrapper.decode("utf-8");text=original
    start="const FAMILIES=EXCHANGE_PROFILE";end="const PATHS={"
    if text.count(start)!=1 or text.count(end)!=1 or text.index(start)>=text.index(end):
        raise RuntimeError("history-wrapper-substitution")
    compact=lambda obj:json.dumps(obj,ensure_ascii=False,separators=(",",":"))
    text=text[:text.index(start)]+"const FAMILIES="+compact(static["actualFamilies"])+";\nconst STATIC="+compact(static)+";\n"+text[text.index(end):]
    text=once(text,'exact(input.cargoFlags,["--locked","--offline","--release","--target","wasm32-unknown-unknown","-p","solace-wasm","--jobs","2"])',
        'exact(input.cargoFlags,'+compact(plan["cargoFlags"])+')')
    text=once(text,'EXCHANGE_PROFILE?"solace.wasm-exchange-approved-build.v1"','EXCHANGE_PROFILE?"solace.wasm-history-approved-build.v1"')
    text=once(text,'["bridge-identity-bytes",256],["bridge-command-bytes",67108864],','["bridge-identity-bytes",256],["bridge-command-bytes",67108864],["bridge-history-control-bytes",4096],')
    text=once(text,'"batch-operations","batch-payload-bytes","bridge-command-bytes","bridge-bulk-bytes",','"batch-operations","batch-payload-bytes","bridge-command-bytes","bridge-bulk-bytes","bridge-history-control-bytes",')
    text=once(text,'function makeHandleBinding(registry){',PARSER+'\nfunction makeHandleBinding(registry){')
    text=once(text,'  freezeHandleObject(binding);\n  return binding;',OWNER+'\n  freezeHandleObject(binding);\n  return binding;')
    # Prove every old owner method is byte-identical except the sole
    # added closure fragment immediately before the original freeze.
    begin=original.index("function makeHandleBinding(registry){")
    finish=original.index("/** Intentional bootstrap boundary",begin)
    old_owner=original[begin:finish]
    new_owner=once(old_owner,'  freezeHandleObject(binding);\n  return binding;',OWNER+'\n  freezeHandleObject(binding);\n  return binding;')
    if new_owner not in text:
        raise RuntimeError("history-owner-implementation-changed")
    text=once(text,'''export async function initializeExchange(options){
  if(!EXCHANGE_PROFILE)return refused("unsupported-bootstrap-family");
  return initialize(options);
}''','''export async function initializeExchange(){
  return refused("unsupported-bootstrap-family");
}
export async function initializeHistory(options){
  return initialize(options);
}''')
    text=once(text,'''    if(EXCHANGE_PROFILE){
      require(typeof glue.solace_exchange_build_metadata==="function"&&typeof glue.solace_exchange_registry==="function","module-metadata-mismatch");
      require(glue.solace_exchange_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_exchange_registry())};
    }''','''    if(EXCHANGE_PROFILE){
      require(typeof glue.solace_history_build_metadata==="function"&&typeof glue.solace_history_registry==="function","module-metadata-mismatch");
      require(glue.solace_history_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_history_registry())};
    }''')
    for token,replacement in [("__SOLACE_HANDLE_PROFILE__","exchange"),("__SOLACE_BUILD_PAIR__",pair),("__SOLACE_SOURCE_REVISION__",source_revision)]:
        text=once(text,token,replacement)
    typed=once(declarations.decode("utf-8"),"export function initializeExchange(options:ExchangeInitializationOptions):Promise<ExchangeInitialization>;",TYPES)
    return text.encode("utf-8"),typed.encode("utf-8")
