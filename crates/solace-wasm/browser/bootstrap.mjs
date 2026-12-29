// Intentional, narrow WASM-003 wrapper template. Build replaces the two
// literal identity tokens; generated glue is private and always paired.
const BUILD_PAIR="__SOLACE_BUILD_PAIR__";
const SOURCE_REVISION="__SOLACE_SOURCE_REVISION__";
const MAX_METADATA=16384, MAX_TOTAL=134217728, MAX_CHUNK=1048576, MAX_COMMAND=67108864;
// Unexpanded source template defaults to the original bootstrap. The
// clean producer replaces this exact profile token.
const PROFILE="__SOLACE_HANDLE_PROFILE__";
const PATCH_PROFILE=PROFILE==="patches";
const DISPATCH_PROFILE=PROFILE==="dispatch"||PATCH_PROFILE;
const HANDLE_PROFILE=PROFILE==="handles"||DISPATCH_PROFILE;
const FAMILIES=PATCH_PROFILE
  ?["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-compact-v1","read-compact-result-v1","check-patch-continuity-v1","carry-held-context-v1","close-handle-v1","teardown-handles-v1"]
  :DISPATCH_PROFILE
  ?["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-control-v1","close-handle-v1","teardown-handles-v1"]
  :HANDLE_PROFILE
  ?["open-known-portable-handles-v1","read-known-handle-state-v1","close-handle-v1","teardown-handles-v1"]
  :["open-known-portable-v1","read-known-state-v1","cleanup-bootstrap-v1"];
const STATIC={
  schema:PATCH_PROFILE?"solace.wasm-patches-artifact.v1":DISPATCH_PROFILE?"solace.wasm-dispatch-artifact.v1":HANDLE_PROFILE?"solace.wasm-handles-artifact.v1":"solace.wasm-bootstrap-artifact.v1",metadataVersion:1,
  scope:PATCH_PROFILE?"wasm006-compact-patches-v1":DISPATCH_PROFILE?"wasm005-revisioned-dispatch-v1":HANDLE_PROFILE?"wasm004-handles-v1":"wasm003-bootstrap-v1",
  bridgeDesign:"wasm-bridge-v1",abiRevision:PATCH_PROFILE?4:DISPATCH_PROFILE?3:HANDLE_PROFILE?2:1,
  wireKind:PATCH_PROFILE?"wasm006-bounded-compact-patch-v1":DISPATCH_PROFILE?"wasm005-bounded-dispatch-v1":HANDLE_PROFILE?"wasm004-known-handle-read-close-v1":"wasm003-known-portable-read-v1",wireRevision:1,
  actualFamilies:FAMILIES,unavailableFullFamilies:HANDLE_PROFILE?["dispatch","explicit-snapshot"]:["dispatch","explicit-snapshot","close"],
  validationProfile:"core-validation-v1",segmentationProfile:"uax29-17.0.0-default-egc",
  portableReader:{format:"solace.document",formatVersion:1,encoding:"utf8-json",editableScope:"known compatible schema with no opaque feature declarations"},
  initializationModes:["explicit-verified-local-resource-bytes"],
  limits:{metadataBytes:16384,artifactEntries:32,identityUtf8Bytes:256,initializationAggregateBinaryBytes:MAX_TOTAL,
    singleChunkPortableOpenBytes:MAX_CHUNK,singleReadBodyBytes:MAX_CHUNK,controlBytes:4096,typedDiagnosticBytes:1024,...(HANDLE_PROFILE?{bridgeLiveHandles:16}:{bootstrapLiveSessions:1}),...(DISPATCH_PROFILE?{bridgeCommandBytes:MAX_COMMAND,bridgeBulkProjectionBytes:MAX_TOTAL}:{}),...(PATCH_PROFILE?{bridgeDeltaBytes:16777216}:{})}
};
const PATHS={
  "wasm-module":"generated/solace_wasm_bg.wasm","generated-glue":"generated/solace_wasm.js",
  "generated-js-types":"generated/solace_wasm.d.ts","generated-wasm-types":"generated/solace_wasm_bg.wasm.d.ts",
  "js-wrapper":"solace-bootstrap.mjs","js-wrapper-types":"solace-bootstrap.d.mts"
};
const INPUT_KEYS=["sourceRevision","sourceTree","cargoLockSha256","bunLockSha256","rustToolchainConfigSha256","rustcExact","cargoExact","bunExact",
 "wasmBindgenCrate","wasmBindgenCLI","targetTriple","profile","rustcBinarySha256","cargoBinarySha256","bunBinarySha256","wasmBindgenBinarySha256","hostCcVersion","hostCcBinarySha256","targetStdTreeSha256","cargoFlags","generatorMode","generatorFlags","bootstrapScope","abiRevision","wireKind","wireRevision","actualFamilies"];
const HEX64=/^[0-9a-f]{64}$/u, HEX40=/^[0-9a-f]{40}$/u;
const encoder=new TextEncoder(),decoder=new TextDecoder("utf-8",{fatal:true});
const ok=value=>({kind:"ok",value});
const refused=code=>({kind:"refused",diagnostic:{code}});
class Refusal extends Error{constructor(code){super(code);this.code=code;}}
function require(condition,code){if(!condition)throw new Refusal(code);}
function plain(value){return value!==null&&typeof value==="object"&&!Array.isArray(value)&&(Object.getPrototypeOf(value)===Object.prototype||Object.getPrototypeOf(value)===null);}
function exactKeys(value,keys){
  if(!plain(value))return false;
  const actual=Object.keys(value);
  return actual.length===keys.length&&keys.every(k=>Object.hasOwn(value,k));
}
function wellFormed(s){
  for(let i=0;i<s.length;i++){
    const n=s.charCodeAt(i);
    if(n>=0xd800&&n<=0xdbff){
      const next=s.charCodeAt(++i);if(!(next>=0xdc00&&next<=0xdfff))return false;
    }else if(n>=0xdc00&&n<=0xdfff)return false;
  }
  return true;
}
function canonical(value,maximum=MAX_METADATA){
  const chunks=[];let bytes=0,nodes=0;
  function emit(s){bytes+=encoder.encode(s).byteLength;require(bytes<=maximum,"metadata-limit");chunks.push(s);}
  function walk(v,depth){
    require(depth<=8&&++nodes<=512,"metadata-shape");
    if(v===null||typeof v==="boolean"){emit(String(v));return;}
    if(typeof v==="number"){require(Number.isSafeInteger(v),"metadata-number");emit(String(v));return;}
    if(typeof v==="string"){
      require(v.length<=2048&&wellFormed(v),"metadata-token");
      emit(JSON.stringify(v));return;
    }
    if(Array.isArray(v)){
      require(v.length<=32&&Object.keys(v).length===v.length,"metadata-shape");emit("[");
      for(let i=0;i<v.length;i++){
        const d=Object.getOwnPropertyDescriptor(v,String(i));
        require(d&&Object.hasOwn(d,"value"),"metadata-shape");
        if(i)emit(",");walk(d.value,depth+1);
      }
      emit("]");return;
    }
    require(plain(v),"metadata-shape");const keys=Object.keys(v).sort();
    require(keys.length<=32,"metadata-shape");emit("{");
    keys.forEach((k,i)=>{if(i)emit(",");require(k.length<=256&&wellFormed(k),"metadata-token");
      const d=Object.getOwnPropertyDescriptor(v,k);require(d&&Object.hasOwn(d,"value"),"metadata-shape");
      emit(JSON.stringify(k));emit(":");walk(d.value,depth+1);});emit("}");
  }
  walk(value,0);emit("\n");return chunks.join("");
}
const exact=(a,b)=>canonical(a)===canonical(b);
async function sha256(bytes){return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),x=>x.toString(16).padStart(2,"0")).join("");}
function metadataShape(m){
  require(exactKeys(m,[...Object.keys(STATIC),"buildPairId","buildInputs","artifacts"]),"manifest-shape");
  for(const [key,value] of Object.entries(STATIC))require(exact(m[key],value),"manifest-scope-or-version");
  const input=m.buildInputs;
  require(exactKeys(input,INPUT_KEYS),"build-input-shape");
  require(typeof input.sourceRevision==="string"&&HEX40.test(input.sourceRevision)&&typeof input.sourceTree==="string"&&HEX40.test(input.sourceTree),"source-revision");
  for(const key of ["cargoLockSha256","bunLockSha256","rustToolchainConfigSha256","rustcBinarySha256","cargoBinarySha256","bunBinarySha256","wasmBindgenBinarySha256","hostCcBinarySha256","targetStdTreeSha256"])require(typeof input[key]==="string"&&HEX64.test(input[key]),"lock-identity");
  require(typeof input.rustcExact==="string"&&input.rustcExact.startsWith("rustc 1.101.0 (4fe83d837 ")&&typeof input.cargoExact==="string"&&input.cargoExact.startsWith("cargo 1.101.0 (6b5fa4792 ")&&input.bunExact==="1.5.0+9749a871a"&&
    input.wasmBindgenCrate==="0.2.131"&&input.wasmBindgenCLI==="0.2.131"&&input.targetTriple==="wasm32-unknown-unknown"&&input.profile==="release","toolchain-or-target-mismatch");
  require(exact(input.cargoFlags,["--locked","--offline","--release","--target","wasm32-unknown-unknown","-p","solace-wasm","--jobs","2"])&&input.generatorMode==="web"&&exact(input.generatorFlags,["--target","web","--out-name","solace_wasm"]),"build-flags");
  require(input.bootstrapScope===STATIC.scope&&input.abiRevision===STATIC.abiRevision&&input.wireKind===STATIC.wireKind&&input.wireRevision===STATIC.wireRevision&&exact(input.actualFamilies,FAMILIES),"unsupported-bootstrap-family");
  require(typeof m.buildPairId==="string"&&HEX64.test(m.buildPairId),"build-pair-mismatch");
  require(Array.isArray(m.artifacts)&&m.artifacts.length===Object.keys(PATHS).length,"artifact-inventory");
  const rows=new Map();let total=0;
  for(const row of m.artifacts){
    require(exactKeys(row,["kind","path","sizeBytes","sha256"]),"artifact-shape");
    require(typeof row.kind==="string"&&Object.hasOwn(PATHS,row.kind)&&row.path===PATHS[row.kind]&&!rows.has(row.kind),"artifact-path-or-kind");
    require(Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=MAX_TOTAL&&typeof row.sha256==="string"&&HEX64.test(row.sha256),"artifact-extent-or-digest");
    total+=row.sizeBytes;require(total<=MAX_TOTAL,"artifact-aggregate-limit");rows.set(row.kind,row);
  }
  return rows;
}
function baseUrl(value){
  require(typeof value==="string"&&value.length<=2048,"resource-location");
  let url;
  try{url=new URL(value);}catch{throw new Refusal("resource-location");}
  // Initial same-origin explicit local host resource path, no redirects,
  // arbitrary origins, query/auth or implicit default module URL.
  require(typeof location!=="undefined"&&url.origin===location.origin&&["http:","https:"].includes(url.protocol)&&
    url.pathname.endsWith("/")&&!url.username&&!url.password&&!url.search&&!url.hash,"resource-location");
  return url;
}
async function checkedRead(url,size,digest){
  const response=await fetch(url,{redirect:"error",cache:"no-store"}).catch(()=>{throw new Refusal("artifact-missing");});
  require(response.ok&&response.body,"artifact-missing");
  const reader=response.body.getReader(),chunks=[];let n=0;
  try{
    while(true){const x=await reader.read();if(x.done)break;n+=x.value.byteLength;
      if(n>size){await reader.cancel();throw new Refusal("artifact-mismatch");}
      chunks.push(x.value);}
  }finally{reader.releaseLock();}
  require(n===size,"artifact-mismatch");
  const bytes=new Uint8Array(n);let at=0;for(const x of chunks){bytes.set(x,at);at+=x.byteLength;}
  require(await sha256(bytes)===digest,"artifact-mismatch");return bytes;
}
const LOCAL_CODES=new Set(["transfer-limit","portable-rejected","inspection-only","internal-bootstrap","invalid-identity","missing-block","invalid-index","wrong-kind","bootstrap-not-configured"]);
function mappedError(e){
  if(typeof e==="string"&&e.length<=1024&&e.startsWith("portable-rejected|")){
    const fields=e.split("|");
    const finite=s=>/^[a-z0-9-]{1,128}$/u.test(s);
    if((fields.length===4||fields.length===6)&&fields.slice(1,4).every(finite)){
      const diagnostic={code:"portable-rejected",class:fields[1],reason:fields[2],profile:fields[3]};
      if(fields.length===6){
        const maximum=Number(fields[5]);
        if(!finite(fields[4])||!/^\d{1,12}$/u.test(fields[5])||!Number.isSafeInteger(maximum)||maximum<=0)return refused("internal-bootstrap");
        diagnostic.limit={id:fields[4],maximum};
      }
      if(encoder.encode(JSON.stringify(diagnostic)).byteLength<=1024)return {kind:"refused",diagnostic};
    }
    return refused("internal-bootstrap");
  }
  return refused(typeof e==="string"&&LOCAL_CODES.has(e)?e:"internal-bootstrap");
}
function validId(id){return typeof id==="string"&&id.length>0&&id.length<=256&&wellFormed(id)&&encoder.encode(id).byteLength<=256;}
function validIndex(n){return Number.isSafeInteger(n)&&n>=0&&n<=0xffffffff;}
// Capture actual TypedArray/ArrayBuffer intrinsics, not overridable own
// properties or subclass getters. No shared or detached input is copied.
const Bytes=Uint8Array;
const typedPrototype=Object.getPrototypeOf(Bytes.prototype);
const typedTag=Object.getOwnPropertyDescriptor(typedPrototype,Symbol.toStringTag).get;
const typedLength=Object.getOwnPropertyDescriptor(typedPrototype,"byteLength").get;
const typedOffset=Object.getOwnPropertyDescriptor(typedPrototype,"byteOffset").get;
const typedBuffer=Object.getOwnPropertyDescriptor(typedPrototype,"buffer").get;
const arrayBufferLength=Object.getOwnPropertyDescriptor(ArrayBuffer.prototype,"byteLength").get;
const typedSet=Bytes.prototype.set;
function captureOwned(input,maximum=MAX_CHUNK){
  try{
    if(typedTag.call(input)!=="Uint8Array")return refused("invalid-transfer");
    const n=typedLength.call(input),offset=typedOffset.call(input),buffer=typedBuffer.call(input);
    // The actual non-shared ArrayBuffer getter rejects shared buffers and
    // proxies even when a caller shadows input.buffer.
    const capacity=arrayBufferLength.call(buffer);
    if(!Number.isSafeInteger(n)||!Number.isSafeInteger(offset)||n<0||offset<0||offset+n>capacity)return refused("invalid-transfer");
    if(n>maximum)return refused("transfer-limit");
    const view=new Bytes(buffer,offset,n),owned=new Bytes(n);
    typedSet.call(owned,view);
    return typedLength.call(owned)===n?ok(owned):refused("internal-bootstrap");
  }catch{return refused("invalid-transfer");}
}
function makeBinding(glue){
  let active=null, poisoned=false;
  return Object.freeze({
    liveDocumentCount:()=>active===null?0:1,
    openKnownPortable(input){
      if(poisoned)return refused("internal-bootstrap");
      if(active!==null)return refused("bootstrap-live-limit");
      const captured=captureOwned(input);
      if(captured.kind==="refused")return captured;
      let raw;
      try{raw=glue.solace_bootstrap_open(captured.value);}catch(e){return mappedError(e);}
      const state={raw};active=state;
      function guarded(read){
        if(active!==state||state.raw===null)return refused("disposed-bootstrap");
        try{return ok(read(state.raw));}catch(e){return mappedError(e);}
      }
      function idRead(id,read){if(!validId(id))return refused("invalid-identity");return guarded(raw=>read(raw,id));}
      function indexRead(index,read){if(!validIndex(index))return refused("invalid-index");return guarded(raw=>read(raw,index));}
      function idIndexRead(id,index,read){
        if(!validId(id))return refused("invalid-identity");
        if(!validIndex(index))return refused("invalid-index");
        return guarded(raw=>read(raw,id,index));
      }
      const document=Object.freeze({
        readMetadata:()=>guarded(raw=>({documentId:raw.document_id(),initialRevision:raw.is_initial_revision(),rootCount:raw.root_count()})),
        readRootId:index=>indexRead(index,(raw,i)=>raw.root_id(i)),
        readBlockType:id=>idRead(id,(raw,x)=>raw.block_type(x)),
        readChildCount:id=>idRead(id,(raw,x)=>raw.child_count(x)),
        readChildId:(id,index)=>idIndexRead(id,index,(raw,x,i)=>raw.child_id(x,i)),
        readText:id=>idRead(id,(raw,x)=>raw.text(x)),
        readHeadingLevel:id=>idRead(id,(raw,x)=>raw.heading_level(x)),
        readMarkRunCount:id=>idRead(id,(raw,x)=>raw.mark_run_count(x)),
        readMarkRun:(id,index)=>idIndexRead(id,index,(raw,x,i)=>{
          const run=raw.mark_run(x,i);
          try{
            const marks=[];if(run.bold)marks.push("bold");if(run.emphasis)marks.push("emphasis");
            return {startByte:run.start_byte,endByte:run.end_byte,marks};
          }finally{run.free();}
        }),
        cleanupBootstrap(){
          if(active!==state||state.raw===null)return refused("disposed-bootstrap");
          const current=state.raw;state.raw=null;active=null;
          try{current.free();return {kind:"closed"};}
          catch{poisoned=true;return refused("internal-bootstrap");}
        }
      });
      return {kind:"opened",document};
    }
  });
}
// A token is an object identity in this binding's private live map, not a
// serializable record, pointer, document identifier or mutable user field.
const invalidHandle=()=>({kind:"refused",diagnostic:{code:"invalid-handle",class:"invalid-target",reason:"invalid-handle",profile:"wasm-bridge-v1"}});
const liveLimit=()=>({kind:"refused",diagnostic:{code:"live-handle-limit",class:"quota-rejected",reason:"limit-exceeded",profile:"wasm-bridge-v1",limit:{id:"bridge-live-handles",maximum:16}}});
const registryFault=()=>refused("handle-registry-fault");
const mapGet=Map.prototype.get,mapHas=Map.prototype.has,mapSet=Map.prototype.set,mapDelete=Map.prototype.delete,mapValues=Map.prototype.values,mapClear=Map.prototype.clear;
const freezeHandleObject=Object.freeze;
function handleError(error){
  if(error==="invalid-handle")return invalidHandle();
  if(error==="live-handle-limit")return liveLimit();
  if(error==="handle-generation-exhausted")return refused(error);
  if(error==="handle-registry-fault")return registryFault();
  return mappedError(error);
}
function dispatchRefused(phase,cls,reason,profile,index,limit){
  const diagnostic={code:"dispatch-rejected",phase,class:cls,reason,profile};
  if(index!==undefined)diagnostic.operationIndex=index;
  if(limit!==undefined)diagnostic.limit=limit;
  require(encoder.encode(JSON.stringify(diagnostic)).byteLength<=1024,"dispatch-diagnostic");
  return {kind:"refused",diagnostic};
}
function nativeDispatchFailure(error){
  if(typeof error!=="string"||error.length>1024)return null;
  const parts=error.split("|"),finite=s=>/^[a-z0-9-]{1,128}$/u.test(s);
  const index=s=>s===""?undefined:/^\d{1,4}$/u.test(s)&&Number(s)<1024?Number(s):null;
  if(parts.length===2&&parts[0]==="dispatch-not-committed"){
    const at=index(parts[1]);if(at===null)return null;
    return {kind:"not-committed",diagnostic:{code:"internal-dispatch",...(at===undefined?{}:{operationIndex:at})}};
  }
  if(parts.length!==8||parts[0]!=="dispatch-rejected"||!["wire","core","projection"].includes(parts[1])||!parts.slice(2,5).every(finite))return null;
  const at=index(parts[5]);if(at===null)return null;
  let limit;
  if(parts[6]!==""||parts[7]!==""){
    if(!finite(parts[6])||!/^\d{1,16}$/u.test(parts[7]))return null;
    const maximum=Number(parts[7]);if(!Number.isSafeInteger(maximum)||maximum<=0)return null;
    limit={id:parts[6],maximum};
  }
  try{return dispatchRefused(parts[1],parts[2],parts[3],parts[4],at,limit);}catch{return null;}
}
// Semantic identity bytes are not a UTF-8 document BOM. Preserve an
// explicitly supplied leading U+FEFF scalar exactly.
const controlDecoder=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
function decodeControl(bytes){
  require(bytes instanceof Bytes&&bytes.byteLength<=4096,"dispatch-control");
  const v=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);let p=0;
  function take(n){require(n>=0&&p+n<=v.byteLength,"dispatch-control");const start=p;p+=n;return start;}
  const u8=()=>v.getUint8(take(1)),u16=()=>v.getUint16(take(2),true),u32=()=>v.getUint32(take(4),true),u64=()=>v.getBigUint64(take(8),true);
  function token(){const n=u16();require(n>0&&n<=256,"dispatch-control");return controlDecoder.decode(bytes.subarray(take(n),p));}
  require(u8()===83&&u8()===68&&u8()===65&&u8()===49&&u8()===1,"dispatch-control");
  const tag=u8();require(tag<=2&&u16()===v.byteLength,"dispatch-control");
  const stamp=u64(),documentId=token(),schemaId=token(),schemaVersion=u32(),validationProfile=token(),segmentationProfile=token(),base=u64(),next=u64();
  require(p===v.byteLength&&stamp>0n&&schemaId==="solace.review-core"&&schemaVersion===1&&validationProfile===STATIC.validationProfile&&segmentationProfile===STATIC.segmentationProfile,"dispatch-control");
  require(tag===1?next===base+1n:next===base,"dispatch-control");
  return {tag,context:{stamp:stamp.toString(),documentId,schemaId,schemaVersion,validationProfile,segmentationProfile,baseRevision:base.toString(),revision:next.toString()}};
}
// ABI4 finite structural decoder. Semantic model validation and selection
// resolution remain native. Decoding arbitrary bytes creates no authority.
const MAX_DELTA=16777216;
const patchFault="invalid-compact-response";
function patchRequire(value){require(value,patchFault);}
class PatchReader{
  constructor(bytes,start=0,end=typedLength.call(bytes)){
    patchRequire(typedTag.call(bytes)==="Uint8Array");
    const n=typedLength.call(bytes),offset=typedOffset.call(bytes),buffer=typedBuffer.call(bytes);
    patchRequire(offset+n<=arrayBufferLength.call(buffer)&&Number.isSafeInteger(start)&&Number.isSafeInteger(end)&&start>=0&&end>=start&&end<=n);
    this.bytes=bytes;this.buffer=buffer;this.offset=offset;this.view=new DataView(buffer,offset,n);this.at=start;this.end=end;
  }
  take(n){patchRequire(Number.isSafeInteger(n)&&n>=0&&n<=this.end-this.at);const at=this.at;this.at+=n;return at;}
  u8(){return this.view.getUint8(this.take(1));}
  u16(){return this.view.getUint16(this.take(2),true);}
  u32(){return this.view.getUint32(this.take(4),true);}
  u64(){return this.view.getBigUint64(this.take(8),true);}
  i64(){return this.view.getBigInt64(this.take(8),true);}
  bool(){const n=this.u8();patchRequire(n<=1);return n===1;}
  magic(expected){for(let i=0;i<expected.length;i++)patchRequire(this.u8()===expected.charCodeAt(i));}
  utf8(n){return controlDecoder.decode(new Bytes(this.buffer,this.offset+this.take(n),n));}
  identity(){const n=this.u16();patchRequire(n>0&&n<=256);return this.utf8(n);}
  text(maximum=MAX_DELTA){const n=this.u32();patchRequire(n<=maximum);return {text:this.utf8(n),extent:n};}
  entries(count,minimum,maximum=Number.MAX_SAFE_INTEGER){patchRequire(count<=maximum&&count<=Math.floor((this.end-this.at)/minimum));}
  frame(n){const start=this.take(n);return new PatchReader(this.bytes,start,start+n);}
  done(){patchRequire(this.at===this.end);}
}
function patchContext(r,changed){
  const stamp=r.u64(),documentId=r.identity(),schemaId=r.identity(),schemaVersion=r.u32(),validationProfile=r.identity(),segmentationProfile=r.identity(),base=r.u64(),next=r.u64();
  patchRequire(stamp>0n&&schemaId==="solace.review-core"&&schemaVersion===1&&validationProfile===STATIC.validationProfile&&segmentationProfile===STATIC.segmentationProfile);
  patchRequire(changed?next===base+1n:next===base);
  return {stamp:stamp.toString(),documentId,schemaId,schemaVersion,validationProfile,segmentationProfile,baseRevision:base.toString(),revision:next.toString()};
}
function patchParent(r){const tag=r.u8();patchRequire(tag<=1);return tag===0?null:r.identity();}
function patchMarks(bits){const marks=[];if(bits&1)marks.push("bold");if(bits&2)marks.push("emphasis");return marks;}
function patchRuns(r,start,end,cover,collect){
  const count=r.u32();r.entries(count,9,end-start);
  const out=collect?[]:null;let last=start,lastBits=-1;
  for(let i=0;i<count;i++){
    const a=r.u32(),b=r.u32(),bits=r.u8();
    patchRequire(a>=last&&a<b&&b<=end&&bits<=3&&(cover||bits!==0)&&(!cover||a===last)&&!(a===last&&bits===lastBits));
    if(out)out.push({startByte:a,endByte:b,marks:patchMarks(bits)});
    last=b;lastBits=bits;
  }
  patchRequire(!cover||last===end);
  return out;
}
function patchAdjustment(r,collect){
  const start=r.u32(),end=r.u32();patchRequire(start<end);
  return {startByte:start,endByte:end,runs:patchRuns(r,start,end,true,collect)};
}
function patchAdjustments(r,collect){
  const count=r.u32();r.entries(count,12);
  const out=collect?[]:null;let previous=0;
  for(let i=0;i<count;i++){
    const a=patchAdjustment(r,collect);patchRequire(a.startByte>=previous);previous=a.endByte;if(out)out.push(a);
  }
  return out;
}
function patchBlock(r,collect){
  const tag=r.u8(),headingLevel=r.u8();patchRequire(tag<=2&&(tag===2?headingLevel>=1&&headingLevel<=6:headingLevel===0));
  const {text,extent}=r.text(1048576);patchRequire(tag!==0||extent===0);
  const markRuns=patchRuns(r,0,extent,false,collect);
  return collect?{type:["group","paragraph","heading"][tag],headingLevel,text,markRuns}:null;
}
function patchValue(r,depth,collect){
  const tag=r.u8();
  if(tag===0)return null;
  if(tag===1||tag===2)return tag===2;
  if(tag===3){const n=r.i64();patchRequire(n>=-9007199254740991n&&n<=9007199254740991n);return Number(n);}
  if(tag===4)return r.text().text;
  if(tag===5||tag===6){
    patchRequire(depth<32);
    const count=r.u32();r.entries(count,tag===5?1:4);
    const items=collect?[]:null,keys=tag===6?new Set():null;
    for(let i=0;i<count;i++){
      if(tag===5){const value=patchValue(r,depth+1,collect);if(items)items.push(value);}
      else{const key=r.identity();patchRequire(!keys.has(key));keys.add(key);const value=patchValue(r,depth+1,collect);if(items)items.push([key,value]);}
    }
    return tag===5?items:(collect?{record:items}:null);
  }
  throw new Refusal(patchFault);
}
function patchRecord(r,collect){
  const tag=r.u8(),body=r.frame(r.u32());
  let result;
  if(tag===1){
    const id=body.identity(),parent=patchParent(body),index=body.u32(),block=patchBlock(body,collect);
    if(collect)result={kind:"Insert",id,parent,index,block};
  }else if(tag===2){
    const id=body.identity(),oldParent=patchParent(body),oldIndex=body.u32(),newParent=patchParent(body),newIndex=body.u32();
    if(collect)result={kind:"Move",id,oldParent,oldIndex,newParent,newIndex};
  }else if(tag===3){
    const rootId=body.identity(),parent=patchParent(body),index=body.u32(),count=body.u32();body.entries(count,3,101024);
    patchRequire(count>0);
    const removedPreorder=collect?[]:null,seen=new Set();
    for(let i=0;i<count;i++){const id=body.identity();patchRequire((i!==0||id===rootId)&&!seen.has(id));seen.add(id);if(removedPreorder)removedPreorder.push(id);}
    if(collect)result={kind:"Delete",rootId,parent,index,removedPreorder};
  }else if(tag===4){
    const id=body.identity(),startByte=body.u32(),endByte=body.u32(),insertedText=body.text(1048576).text,markAdjustments=patchAdjustments(body,collect);
    patchRequire(startByte<=endByte);
    if(collect)result={kind:"TextSplice",id,startByte,endByte,insertedText,markAdjustments};
  }else if(tag===5){
    const id=body.identity(),adjustment=patchAdjustment(body,collect);
    if(collect)result={kind:"MarkRuns",id,adjustment};
  }else if(tag===6){
    const id=body.identity(),count=body.u32();body.entries(count,4);
    const entries=collect?[]:null,keys=new Set();patchRequire(count>0);
    for(let i=0;i<count;i++){const key=body.identity();patchRequire(!keys.has(key));keys.add(key);const value=patchValue(body,1,collect);if(entries)entries.push([key,value]);}
    if(collect)result={kind:"Properties",id,entries};
  }else if(tag===7){
    const firstId=body.identity(),secondId=body.identity(),parent=patchParent(body),secondIndex=body.u32(),splitByte=body.u32(),trimEndByte=body.u32(),firstAdjustments=patchAdjustments(body,collect),second=patchBlock(body,collect);
    patchRequire(firstId!==secondId&&splitByte<=trimEndByte);
    if(collect)result={kind:"Split",firstId,secondId,parent,secondIndex,splitByte,trimEndByte,firstAdjustments,second};
  }else if(tag===8){
    const left=body.identity(),right=body.identity(),survivor=body.identity(),parent=patchParent(body),survivorIndex=body.u32(),oldLeftByteExtent=body.u32(),removed=body.identity(),removedIndex=body.u32(),startByte=body.u32(),endByte=body.u32(),insertedText=body.text(1048576).text,markAdjustments=patchAdjustments(body,collect);
    patchRequire(left!==right&&((survivor===left&&removed===right&&removedIndex===survivorIndex+1&&startByte===oldLeftByteExtent&&endByte===oldLeftByteExtent)||(survivor===right&&removed===left&&removedIndex===survivorIndex&&startByte===0&&endByte===0)));
    if(collect)result={kind:"Join",left,right,survivor,parent,survivorIndex,oldLeftByteExtent,removed,removedIndex,startByte,endByte,insertedText,markAdjustments};
  }else throw new Refusal(patchFault);
  body.done();return result;
}
function patchEndpoint(r){
  const blockId=r.identity(),utf8Byte=r.u32(),utf16CodeUnit=r.u32(),graphemeOrdinal=r.u32(),affinity=r.u8(),adjusted=r.bool(),lastMechanicalByte=r.u32();
  patchRequire(affinity<=1);
  return {blockId,utf8Byte,utf16CodeUnit,graphemeOrdinal,affinity:affinity===0?"before":"after",adjusted,lastMechanicalByte};
}
const patchRoles=["caret","anchor","focus"];
const patchReasons=["deleted-block","deleted-ancestor","specialized-mapping-unavailable","history-restore-unavailable"];
function patchSelection(r){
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
    for(let i=0;i<count;i++){const role=r.u8(),reason=r.u8();patchRequire(role<=2&&reason<=3&&!seen.has(role));seen.add(role);affected.push({role:patchRoles[role],reason:patchReasons[reason]});}
    let surviving=null;
    if(r.bool()){const role=r.u8();patchRequire(role===1||role===2);patchRequire(count===1&&!seen.has(0)&&!seen.has(role));surviving={role:patchRoles[role],endpoint:patchEndpoint(r)};}
    if(count===2)patchRequire(affected[0].role==="anchor"&&affected[1].role==="focus"&&surviving===null);
    else if(seen.has(0))patchRequire(surviving===null);
    else patchRequire(surviving!==null);
    return {kind:"unresolved",affected,surviving};
  }
  throw new Refusal(patchFault);
}
const recoveryCauses=["delta-limit","compact-mapping-unavailable","compact-output-unavailable","compact-projection-inconsistent"];
function decodePatchBytes(bytes,collect=true){
  const actual=typedLength.call(bytes);patchRequire(actual>=8&&actual<=MAX_DELTA);
  const r=new PatchReader(bytes);
  if(r.view.getUint32(0,true)===0x31524353){ // SCR1
    patchRequire(actual<=4096);r.magic("SCR1");patchRequire(r.u8()===1&&r.u8()===1&&r.u16()===actual);
    const context=patchContext(r,true),cause=r.u8();patchRequire(cause>=1&&cause<=4);r.done();
    return {kind:"snapshot-required",context,reason:recoveryCauses[cause-1]};
  }
  r.magic("SCP1");patchRequire(r.u16()===1&&r.u16()===0&&r.u32()===actual);
  const tag=r.u8();patchRequire(tag<=1);
  const context=patchContext(r,tag===1),rootListChanged=r.bool(),affectedCount=r.u32();
  r.entries(affectedCount,3,101024);
  const affectedIds=collect?[]:null,ids=new Set();
  for(let i=0;i<affectedCount;i++){const id=r.identity();patchRequire(!ids.has(id));ids.add(id);if(affectedIds)affectedIds.push(id);}
  const selection=patchSelection(r),recordCount=r.u32();r.entries(recordCount,5,1024);
  patchRequire(tag===1?recordCount>0&&affectedCount>0:recordCount===0&&affectedCount===0&&!rootListChanged&&selection.kind!=="unresolved");
  const records=collect?[]:null;
  for(let i=0;i<recordCount;i++){const item=patchRecord(r,collect);if(records)records.push(item);}
  r.done();
  if(!collect)return {kind:tag===1?"changed":"no-change",context};
  return {kind:tag===1?"changed":"no-change",context,rootListChanged,affectedIds,selection,records};
}
/** Structural display-only decoder. Never mints actual result or context
 * identities, changes the engine or establishes projection continuity. */
export function decodeCompactPatch(input){
  if(!PATCH_PROFILE)return refused("unsupported-bootstrap-family");
  const captured=captureOwned(input,MAX_DELTA);
  if(captured.kind!=="ok")return refused(patchFault);
  try{return ok(decodePatchBytes(captured.value));}catch{return refused(patchFault);}
}

function makeHandleBinding(registry){
  const keys=new Map(),lineageKeys=new Map(),lineageTokens=new Map();
  const issuedResults=new WeakMap(),issuedContexts=new WeakMap(),recoveryFences=new WeakSet();
  const weakGet=WeakMap.prototype.get,weakSet=WeakMap.prototype.set;
  const weakHas=WeakSet.prototype.has,weakAdd=WeakSet.prototype.add;
  function mintContext(fields,lineage,heldEligible){
    const privateContext={...fields,lineage},publicContext={...privateContext};
    freezeHandleObject(publicContext);
    weakSet.call(issuedContexts,publicContext,{...privateContext,heldEligible});
    return publicContext;
  }
  function issuePatch(raw,token,lineage){
    const meta=decodePatchBytes(raw,false);
    require(mapGet.call(lineageTokens,token)===lineage,patchFault);
    if(meta.kind==="snapshot-required")weakAdd.call(recoveryFences,lineage);
    // The result is an actual observation, not an adopted projection.
    // Only an initial known context or an explicit carry after
    // caller-applied contiguous records is eligible as held.
    const context=mintContext(meta.context,lineage,false),byteLength=typedLength.call(raw);
    const result=meta.kind==="changed"?{kind:"accepted",projection:"compact",context,byteLength}
      :meta.kind==="no-change"?{kind:"no-change",context,byteLength}
      :{kind:"accepted",projection:"snapshot-required",reason:meta.reason,context,byteLength};
    freezeHandleObject(result);
    weakSet.call(issuedResults,result,{raw,meta,context});
    return result;
  }
  let state="live";
  function failure(error){
    const dispatchFailure=DISPATCH_PROFILE?nativeDispatchFailure(error):null;
    if(dispatchFailure!==null)return dispatchFailure;
    const result=handleError(error);
    // Raw traps and internal faults are not proof of successful release or
    // a usable instance. Stop any later operation rather than retargeting.
    if(result.diagnostic.code==="internal-bootstrap"||result.diagnostic.code==="handle-registry-fault"){
      state="poisoned";return registryFault();
    }
    return result;
  }
  function lookup(token){
    if(state==="poisoned")return registryFault();
    if(state!=="live")return invalidHandle();
    const key=mapGet.call(keys,token);
    if(key===undefined)return invalidHandle();
    try{registry.check_handle(key);return ok(key);}
    catch(e){return failure(e);}
  }
  function lookupLineage(token){
    if(state==="poisoned")return registryFault();
    if(state!=="live")return invalidHandle();
    const key=mapGet.call(lineageKeys,token);
    if(key===undefined)return invalidHandle();
    try{registry.check_handle(key);return ok(key);}
    catch(e){return failure(e);}
  }
  function uncertain(){state="poisoned";return {kind:"outcome-uncertain",diagnostic:{code:"dispatch-outcome-uncertain"}};}
  // Check the exact live handle before even validating a body/id/index
  // or invoking a generated data getter. No coercion of foreign tokens.
  function read(token,fn){
    const checked=lookup(token);
    if(checked.kind!=="ok")return checked;
    try{return fn(checked.value);}catch(e){return failure(e);}
  }
  function idRead(token,id,fn){
    return read(token,key=>validId(id)?ok(fn(key,id)):refused("invalid-identity"));
  }
  function indexRead(token,index,fn){
    return read(token,key=>validIndex(index)?ok(fn(key,index)):refused("invalid-index"));
  }
  function idIndexRead(token,id,index,fn){
    return read(token,key=>{
      if(!validId(id))return refused("invalid-identity");
      if(!validIndex(index))return refused("invalid-index");
      return ok(fn(key,id,index));
    });
  }
  const binding={
    liveDocumentCount(){
      if(state==="poisoned")return registryFault();
      if(state==="closed")return ok(0);
      try{return ok(registry.live_count());}catch(e){return failure(e);}
    },
    openKnownPortable(input){
      if(state==="poisoned")return registryFault();
      if(state!=="live")return invalidHandle();
      // Actual owning registry capacity check before owned input capture
      // or decoder admission; the open itself rechecks before publication.
      try{registry.check_open();}catch(e){return failure(e);}
      const captured=captureOwned(input);
      if(captured.kind==="refused")return captured;
      let key;
      try{key=registry.open(captured.value);}catch(e){return failure(e);}
      try{
        // A new literal allocates a fresh identity for every real open. No
        // external factory return value or previously issued key is reused.
        const token={__proto__:null};
        freezeHandleObject(token);
        if(mapHas.call(keys,token))throw new Refusal("handle-registry-fault");
        mapSet.call(keys,token,key);
        if(DISPATCH_PROFILE){
          const lineage={__proto__:null};freezeHandleObject(lineage);
          if(mapHas.call(lineageKeys,lineage))throw new Refusal("handle-registry-fault");
          mapSet.call(lineageKeys,lineage,key);mapSet.call(lineageTokens,token,lineage);
        }
        return {kind:"opened",handle:token};
      }catch{
        // No token was published. Release the real slot and generated key;
        // an uncertain free poisons the instance instead of claiming success.
        try{registry.close(key);key.free();}catch{}
        state="poisoned";return registryFault();
      }
    },
    readMetadata:token=>read(token,key=>ok({documentId:registry.document_id(key),initialRevision:registry.is_initial_revision(key),rootCount:registry.root_count(key)})),
    readRootId:(token,index)=>indexRead(token,index,(key,i)=>registry.root_id(key,i)),
    readBlockType:(token,id)=>idRead(token,id,(key,x)=>registry.block_type(key,x)),
    readChildCount:(token,id)=>idRead(token,id,(key,x)=>registry.child_count(key,x)),
    readChildId:(token,id,index)=>idIndexRead(token,id,index,(key,x,i)=>registry.child_id(key,x,i)),
    readText:(token,id)=>idRead(token,id,(key,x)=>registry.text(key,x)),
    readHeadingLevel:(token,id)=>idRead(token,id,(key,x)=>registry.heading_level(key,x)),
    readMarkRunCount:(token,id)=>idRead(token,id,(key,x)=>registry.mark_run_count(key,x)),
    readMarkRun:(token,id,index)=>idIndexRead(token,id,index,(key,x,i)=>{
      const run=registry.mark_run(key,x,i);
      try{
        const marks=[];if(run.bold)marks.push("bold");if(run.emphasis)marks.push("emphasis");
        return {startByte:run.start_byte,endByte:run.end_byte,marks};
      }finally{run.free();}
    }),
    close(token){
      const checked=lookup(token);
      if(checked.kind!=="ok")return checked;
      const key=checked.value;
      // Public identity is no longer live before the Rust registry invalidates
      // its generation and drops its owned session. Never release twice.
      mapDelete.call(keys,token);
      if(DISPATCH_PROFILE){const lineage=mapGet.call(lineageTokens,token);mapDelete.call(lineageTokens,token);mapDelete.call(lineageKeys,lineage);}
      try{registry.close(key);key.free();return {kind:"closed"};}
      catch{state="poisoned";return registryFault();}
    },
    teardown(){
      if(state==="poisoned")return registryFault();
      if(state!=="live")return invalidHandle();
      state="disposing";
      // Bounded by 16 live slots. Invalidate all host tokens before any
      // native session is released; successful teardown frees generated
      // keys and registry exactly once and keeps no borrowed state.
      try{const retained=Array.from(mapValues.call(keys));mapClear.call(keys);mapClear.call(lineageTokens);mapClear.call(lineageKeys);
        registry.teardown();for(const key of retained)key.free();registry.free();state="closed";return {kind:"closed"};}
      catch{state="poisoned";return registryFault();}
    }
  };
  if(DISPATCH_PROFILE){
    binding.readContext=token=>read(token,key=>{
      const result=decodeControl(registry.dispatch_context(key));
      require(result.tag===2,"dispatch-control");
      const lineage=mapGet.call(lineageTokens,token);require(lineage!==undefined,"dispatch-control");
      return ok(PATCH_PROFILE?mintContext(result.context,lineage,result.context.revision==="0"):{...result.context,lineage});
    });
    binding.dispatch=(token,lineage,input)=>{
      const checked=lookup(token);if(checked.kind!=="ok")return checked;
      const asserted=lookupLineage(lineage);if(asserted.kind!=="ok")return asserted;
      const captured=captureOwned(input,MAX_COMMAND);
      if(captured.kind==="refused"){
        if(captured.diagnostic.code==="transfer-limit")return dispatchRefused("wire","quota-rejected","limit-exceeded","wasm-bridge-v1",undefined,{id:"bridge-command-bytes",maximum:MAX_COMMAND});
        if(captured.diagnostic.code==="internal-bootstrap")return {kind:"not-committed",diagnostic:{code:"internal-dispatch"}};
        return dispatchRefused("wire","malformed-data","invalid-field-shape","wasm-bridge-v1");
      }
      let raw;
      try{raw=PATCH_PROFILE?registry.dispatch_compact(checked.value,asserted.value,captured.value):registry.dispatch(checked.value,asserted.value,captured.value);}
      catch(error){
        const known=nativeDispatchFailure(error);
        if(known!==null)return known;
        // Only a definite native refusal can establish no mutation.
        if(error==="invalid-handle")return invalidHandle();
        return uncertain();
      }
      try{
        if(PATCH_PROFILE)return issuePatch(raw,token,lineage);
        const result=decodeControl(raw);
        require((result.tag===0||result.tag===1)&&mapGet.call(lineageTokens,token)===lineage,"dispatch-control");
        const context={...result.context,lineage};
        return result.tag===1?{kind:"accepted",projection:"snapshot-required",context}:{kind:"no-change",context};
      }catch{return uncertain();}
    };
  }
  if(PATCH_PROFILE){
    // Historical owned results remain readable after a later dispatch or
    // close. Only the actual privately issued result can retrieve bytes
    // or participate in a continuity check. Public copies may be edited.
    binding.readPatchBytes=result=>{
      const issued=weakGet.call(issuedResults,result);
      if(issued===undefined)return refused("invalid-patch-receipt");
      const captured=captureOwned(issued.raw,MAX_DELTA);
      return captured.kind==="ok"?captured:refused("compact-output-unavailable");
    };
    binding.readPatch=result=>{
      const issued=weakGet.call(issuedResults,result);
      if(issued===undefined)return refused("invalid-patch-receipt");
      try{return ok({...decodePatchBytes(issued.raw),context:issued.context});}
      catch{return refused("compact-output-unavailable");}
    };
    function continuityCheck(held,result){
      const source=weakGet.call(issuedContexts,held),issued=weakGet.call(issuedResults,result);
      if(source===undefined||issued===undefined)return refused("invalid-patch-receipt");
      const actual=weakGet.call(issuedContexts,issued.context);
      if(actual===undefined)return refused("invalid-patch-receipt");
      if(source.lineage!==actual.lineage||source.stamp!==actual.stamp||source.documentId!==actual.documentId||source.schemaId!==actual.schemaId||source.schemaVersion!==actual.schemaVersion||source.validationProfile!==actual.validationProfile||source.segmentationProfile!==actual.segmentationProfile)
        return {kind:"gap",reason:"wrong-scope"};
      // A bare later current observation or accepted recovery notice
      // cannot itself establish a newly held projection. No automatic
      // capture/adoption authority exists in this scope.
      if(!source.heldEligible)return {kind:"snapshot-required"};
      if(source.revision!==actual.baseRevision)return {kind:"gap",reason:"wrong-base"};
      if(issued.meta.kind==="snapshot-required"||weakHas.call(recoveryFences,actual.lineage))return {kind:"snapshot-required"};
      return {kind:issued.meta.kind==="no-change"?"no-change":"contiguous-to-stage"};
    }
    binding.checkPatchContinuity=continuityCheck;
    // Call only after the caller has completely staged and atomically
    // installed the authentic records. This carries stated held metadata
    // without changing native authority or claiming a host-state proof.
    binding.carryPatchContext=(held,result)=>{
      const checked=continuityCheck(held,result);
      if(checked.kind==="no-change")return ok(held);
      if(checked.kind!=="contiguous-to-stage")return checked;
      const issued=weakGet.call(issuedResults,result);
      const actual=weakGet.call(issuedContexts,issued.context);
      return ok(mintContext(issued.meta.context,actual.lineage,true));
    };
  }
  freezeHandleObject(binding);
  return binding;
}
/** Intentional bootstrap boundary, not the full bridge ABI. The host must
 * already have verified this intentional wrapper byte and independently
 * authorized the expected build record. No live document at initialization. */
export async function initializeBootstrap(options){
  if(HANDLE_PROFILE)return refused("unsupported-bootstrap-family");
  return initialize(options);
}
export async function initializeHandles(options){
  if(!HANDLE_PROFILE||DISPATCH_PROFILE)return refused("unsupported-bootstrap-family");
  return initialize(options);
}
export async function initializeDispatch(options){
  if(!DISPATCH_PROFILE||PATCH_PROFILE)return refused("unsupported-bootstrap-family");
  return initialize(options);
}
export async function initializePatches(options){
  if(!PATCH_PROFILE)return refused("unsupported-bootstrap-family");
  return initialize(options);
}
async function initialize({artifactBaseUrl,approvedRecord,requestedFamilies}={}){
  let blob;
  try{
    require(Array.isArray(requestedFamilies)&&requestedFamilies.length===FAMILIES.length&&FAMILIES.every((x,i)=>requestedFamilies[i]===x),"unsupported-bootstrap-family");
    require(exactKeys(approvedRecord,["schema","manifestSha256","manifestSizeBytes","manifest"]),"expected-record-shape");
    // Own the complete bounded expected record synchronously before the
    // first await. Later changes to any caller row/array cannot replace
    // resource paths, extents or digests during async loading.
    const stable=JSON.parse(canonical(approvedRecord,MAX_METADATA*2));
    require(exactKeys(stable,["schema","manifestSha256","manifestSizeBytes","manifest"])&&stable.schema===(PATCH_PROFILE?"solace.wasm-patches-approved-build.v1":DISPATCH_PROFILE?"solace.wasm-dispatch-approved-build.v1":HANDLE_PROFILE?"solace.wasm-handles-approved-build.v1":"solace.wasm-bootstrap-approved-build.v1"),"expected-record-shape");
    const m=stable.manifest,rows=metadataShape(m);
    const expected=encoder.encode(canonical(m));
    require(Number.isSafeInteger(stable.manifestSizeBytes)&&stable.manifestSizeBytes===expected.byteLength&&typeof stable.manifestSha256==="string"&&HEX64.test(stable.manifestSha256)&&await sha256(expected)===stable.manifestSha256,"expected-record-mismatch");
    require(m.buildPairId===BUILD_PAIR&&m.buildInputs.sourceRevision===SOURCE_REVISION&&await sha256(encoder.encode(canonical(m.buildInputs)))===BUILD_PAIR,"build-pair-mismatch");
    const base=baseUrl(artifactBaseUrl);
    let actual;
    try{actual=await checkedRead(new URL("artifact-manifest.json",base),expected.byteLength,stable.manifestSha256);}
    catch(e){throw new Refusal(e instanceof Refusal&&e.code==="artifact-missing"?"artifact-missing":"manifest-integrity-mismatch");}
    let parsed;
    try{parsed=JSON.parse(decoder.decode(actual));}catch{throw new Refusal("malformed-metadata");}
    require(canonical(parsed)===decoder.decode(actual)&&exact(parsed,m),"manifest-integrity-mismatch");
    const wasm=rows.get("wasm-module"),glueRow=rows.get("generated-glue");
    const [wasmBytes,glueBytes]=await Promise.all([
      checkedRead(new URL(wasm.path,base),wasm.sizeBytes,wasm.sha256),
      checkedRead(new URL(glueRow.path,base),glueRow.sizeBytes,glueRow.sha256)
    ]);
    blob=URL.createObjectURL(new Blob([glueBytes],{type:"text/javascript"}));
    const glue=await import(blob);
    await glue.default({module_or_path:wasmBytes});
    const identity=`${STATIC.scope}|${STATIC.abiRevision}|${STATIC.wireKind}|${STATIC.wireRevision}|${BUILD_PAIR}|${SOURCE_REVISION}|${FAMILIES.join(",")}`;
    if(PATCH_PROFILE){
      require(typeof glue.solace_patches_build_metadata==="function"&&typeof glue.solace_patches_registry==="function","module-metadata-mismatch");
      require(glue.solace_patches_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_patches_registry())};
    }
    if(DISPATCH_PROFILE){
      require(typeof glue.solace_dispatch_build_metadata==="function"&&typeof glue.solace_dispatch_registry==="function","module-metadata-mismatch");
      require(glue.solace_dispatch_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_dispatch_registry())};
    }
    if(HANDLE_PROFILE){
      require(typeof glue.solace_handles_build_metadata==="function"&&typeof glue.solace_handles_registry==="function","module-metadata-mismatch");
      require(glue.solace_handles_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_handles_registry())};
    }
    require(typeof glue.solace_bootstrap_build_metadata==="function"&&typeof glue.solace_bootstrap_open==="function","module-metadata-mismatch");
    require(glue.solace_bootstrap_build_metadata()===identity,"module-metadata-mismatch");
    return {kind:"ready",binding:makeBinding(glue)};
  }catch(e){return refused(e instanceof Refusal?e.code:"initialization-failed");}
  finally{if(blob)URL.revokeObjectURL(blob);}
}
