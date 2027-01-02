/** Opt-in, finite host-side capability admission for the existing explicit
 * ABI5 and ABI6 artifacts. The host supplies an independently approved
 * record; hashes are artifact identities, not signatures or a sandbox.
 * The verified existing public initializer remains the sole registry owner. */
const COMMON=[
  "open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1",
  "dispatch-compact-v1","read-compact-result-v1","check-patch-continuity-v1","carry-held-context-v1",
  "close-handle-v1","teardown-handles-v1","begin-snapshot-v1","begin-portable-export-v1",
  "read-exchange-chunk-v1","complete-exchange-transfer-v1","adopt-completed-snapshot-v1",
  "begin-portable-import-v1","write-import-chunk-v1","preview-import-v1","accept-known-import-v1",
  "cancel-exchange-transfer-v1"
];
const HISTORY=["read-history-state-v1","replay-local-history-v1","end-typing-run-v1"];
const CONTRACT="wasm-capabilities-v1",BRIDGE="wasm-bridge-v1",MAX_METADATA=16384,MAX_TOTAL=134217728;
const HANDSHAKE={major:1,minor:0};
const SCHEMA={id:"solace.review-core",version:1,validationProfile:"core-validation-v1",
  segmentationProfile:"uax29-17.0.0-default-egc"};
const PORTABLE={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const LIMITS={metadataBytes:MAX_METADATA,artifactEntries:32,identityUtf8Bytes:256,
  initializationAggregateBinaryBytes:MAX_TOTAL,singleChunkPortableOpenBytes:1048576,
  singleReadBodyBytes:1048576,controlBytes:4096,typedDiagnosticBytes:1024,bridgeLiveHandles:16,
  bridgeCommandBytes:67108864,bridgeBulkProjectionBytes:MAX_TOTAL,bridgeDeltaBytes:16777216,
  bridgeBulkTransferBytes:MAX_TOTAL,bridgeChunkBytes:1048576,activeBulkTransfers:1};
const PATHS={
  "wasm-module":"generated/solace_wasm_bg.wasm","generated-glue":"generated/solace_wasm.js",
  "generated-js-types":"generated/solace_wasm.d.ts","generated-wasm-types":"generated/solace_wasm_bg.wasm.d.ts",
  "js-wrapper":"solace-bootstrap.mjs","js-wrapper-types":"solace-bootstrap.d.mts"
};
const INPUT_KEYS=["sourceRevision","sourceTree","cargoLockSha256","bunLockSha256",
  "rustToolchainConfigSha256","rustcExact","cargoExact","bunExact","wasmBindgenCrate","wasmBindgenCLI",
  "targetTriple","profile","rustcBinarySha256","cargoBinarySha256","bunBinarySha256",
  "wasmBindgenBinarySha256","hostCcVersion","hostCcBinarySha256","targetStdTreeSha256","cargoFlags",
  "generatorMode","generatorFlags","bootstrapScope","abiRevision","wireKind","wireRevision","actualFamilies"];
const LOCK_AND_TOOL_HASHES=["cargoLockSha256","bunLockSha256","rustToolchainConfigSha256","rustcBinarySha256",
  "cargoBinarySha256","bunBinarySha256","wasmBindgenBinarySha256","hostCcBinarySha256","targetStdTreeSha256"];
const FLAGS=["--locked","--offline","--release","--target","wasm32-unknown-unknown","-p","solace-wasm","--jobs","2"];
const enc=new TextEncoder();
class Refusal extends Error{constructor(code){super(code);this.code=code;}}
const require=(ok,code)=>{if(!ok)throw new Refusal(code);};
const plain=v=>v!==null&&typeof v==="object"&&!Array.isArray(v)&&
  (Object.getPrototypeOf(v)===Object.prototype||Object.getPrototypeOf(v)===null);
const exact=(v,keys)=>plain(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
const data=(v,key,code)=>{
  const d=Object.getOwnPropertyDescriptor(v,key);
  require(d&&Object.hasOwn(d,"value"),code);return d.value;
};
function wellFormed(v){
  for(let i=0;i<v.length;i++){
    const n=v.charCodeAt(i);
    if(n>=0xd800&&n<=0xdbff){const next=v.charCodeAt(++i);if(!(next>=0xdc00&&next<=0xdfff))return false;}
    else if(n>=0xdc00&&n<=0xdfff)return false;
  }
  return true;
}
function ownFields(value,keys,code){
  require(plain(value),code);
  const all=Reflect.ownKeys(value);
  require(all.length===keys.length&&all.every(k=>typeof k==="string"&&keys.includes(k)),code);
  return Object.fromEntries(keys.map(k=>[k,data(value,k,code)]));
}
// Snapshot only finite own data; no accessors, sparse arrays, symbol keys or
// inherited options. Trusted host objects, not hostile Proxy isolation.
function snapshot(value,maximum,code){
  let nodes=0,bytes=0;
  function count(s){bytes+=enc.encode(s).byteLength;require(bytes<=maximum,code);}
  function walk(v,depth){
    require(depth<=8&&++nodes<=512,code);
    if(v===null||typeof v==="boolean"){count(String(v));return v;}
    if(typeof v==="number"){require(Number.isSafeInteger(v),code);count(String(v));return v;}
    if(typeof v==="string"){
      require(v.length<=2048&&wellFormed(v),code);count(JSON.stringify(v));return v;
    }
    if(Array.isArray(v)){
      const length=data(v,"length",code),keys=Reflect.ownKeys(v);
      require(Number.isSafeInteger(length)&&length>=0&&length<=32&&keys.length===length+1,code);
      count("[");const result=[];
      for(let i=0;i<length;i++){
        if(i)count(",");result.push(walk(data(v,String(i),code),depth+1));
      }
      count("]");return result;
    }
    require(plain(v),code);
    const keys=Reflect.ownKeys(v);
    require(keys.length<=32&&keys.every(k=>typeof k==="string"&&k.length<=256&&wellFormed(k)),code);
    const result=Object.create(null);count("{");
    for(const [i,k] of keys.sort().entries()){
      if(i)count(",");count(JSON.stringify(k));count(":");result[k]=walk(data(v,k,code),depth+1);
    }
    count("}");return result;
  }
  const stable=walk(value,0);count("\n");return stable;
}
function canonical(value){
  function write(v){
    if(Array.isArray(v))return "["+v.map(write).join(",")+"]";
    if(v!==null&&typeof v==="object")return "{"+Object.keys(v).sort().map(k=>JSON.stringify(k)+":"+write(v[k])).join(",")+"}";
    return JSON.stringify(v);
  }
  return enc.encode(write(value)+"\n");
}
function same(a,b){
  if(a===undefined||b===undefined)return false;
  const x=canonical(a),y=canonical(b);
  return x.length===y.length&&x.every((v,i)=>v===y[i]);
}
const sha=async bytes=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),x=>x.toString(16).padStart(2,"0")).join("");
const hex=(v,n)=>typeof v==="string"&&v.length===n&&/^[0-9a-f]+$/u.test(v);
const freeze=v=>{
  if(v!==null&&typeof v==="object"){for(const child of Object.values(v))freeze(child);Object.freeze(v);}
  return v;
};
function requestShape(r){
  const bad="invalid-capability-request",version="unsupported-capability-contract";
  require(exact(r,["contract","handshake","bridgeDesign","schema","portable","requiredFamilies","optional"]),bad);
  require(exact(r.handshake,["major","minor"]),bad);
  require(r.contract===CONTRACT&&r.bridgeDesign===BRIDGE&&same(r.handshake,HANDSHAKE),version);
  require(exact(r.schema,Object.keys(SCHEMA))&&exact(r.portable,Object.keys(PORTABLE)),bad);
  require(same(r.schema,SCHEMA)&&same(r.portable,PORTABLE),"schema-mismatch");
  require(same(r.requiredFamilies,COMMON),"unsupported-required-family");
  require(exact(r.optional,["localHistory"])&&["optional","required"].includes(r.optional.localHistory),bad);
}
function profile(m){
  require(plain(m)&&m.metadataVersion===1,"manifest-scope-or-version");
  const history=m.scope==="wasm015-history-replay-v1";
  require(history||m.scope==="wasm007-explicit-exchange-v1","manifest-scope-or-version");
  const p=history?{
    schema:"solace.wasm-history-artifact.v1",scope:"wasm015-history-replay-v1",abiRevision:6,
    wireKind:"wasm015-bounded-history-control-v1",actualFamilies:[...COMMON,...HISTORY],
    limits:{...LIMITS,historyControlBytes:4096}
  }:{
    schema:"solace.wasm-exchange-artifact.v1",scope:"wasm007-explicit-exchange-v1",abiRevision:5,
    wireKind:"wasm007-bounded-snapshot-exchange-v1",actualFamilies:[...COMMON],limits:{...LIMITS}
  };
  const fields={...p,metadataVersion:1,bridgeDesign:BRIDGE,wireRevision:1,unavailableFullFamilies:["dispatch"],
    validationProfile:SCHEMA.validationProfile,segmentationProfile:SCHEMA.segmentationProfile,
    portableReader:{...PORTABLE,editableScope:"known compatible schema with no opaque feature declarations"},
    initializationModes:["explicit-verified-local-resource-bytes"]};
  require(exact(m,[...Object.keys(fields),"buildInputs","buildPairId","artifacts"]),"manifest-shape");
  require(Object.entries(fields).every(([key,value])=>same(m[key],value)),"manifest-scope-or-version");
  return {history,fields,approvedSchema:history?"solace.wasm-history-approved-build.v1":"solace.wasm-exchange-approved-build.v1"};
}
function artifactShape(m,p){
  const i=m.buildInputs;
  require(exact(i,INPUT_KEYS),"build-input-shape");
  require(hex(i.sourceRevision,40)&&hex(i.sourceTree,40)&&LOCK_AND_TOOL_HASHES.every(k=>hex(i[k],64)),"build-input-shape");
  require(typeof i.rustcExact==="string"&&i.rustcExact.startsWith("rustc 1.101.0 (4fe83d837 ")&&
    typeof i.cargoExact==="string"&&i.cargoExact.startsWith("cargo 1.101.0 (6b5fa4792 ")&&
    i.bunExact==="1.5.0+9749a871a"&&i.wasmBindgenCrate==="0.2.131"&&i.wasmBindgenCLI==="0.2.131"&&
    i.profile==="release"&&i.targetTriple==="wasm32-unknown-unknown"&&
    typeof i.hostCcVersion==="string"&&i.hostCcVersion.length>0,"toolchain-or-target-mismatch");
  require(same(i.cargoFlags,p.history?[...FLAGS,"--features","ordinary-history-replay"]:FLAGS)&&
    i.generatorMode==="web"&&same(i.generatorFlags,["--target","web","--out-name","solace_wasm"]),"build-flags");
  const f=p.fields;
  require(i.bootstrapScope===f.scope&&i.abiRevision===f.abiRevision&&i.wireKind===f.wireKind&&
    i.wireRevision===1&&same(i.actualFamilies,f.actualFamilies),"manifest-scope-or-version");
  require(hex(m.buildPairId,64),"build-pair-mismatch");
  require(Array.isArray(m.artifacts)&&m.artifacts.length===Object.keys(PATHS).length,"artifact-inventory");
  const rows=new Map();let total=0;
  for(const row of m.artifacts){
    require(exact(row,["kind","path","sha256","sizeBytes"])&&typeof row.kind==="string"&&
      Object.hasOwn(PATHS,row.kind)&&row.path===PATHS[row.kind]&&!rows.has(row.kind),"artifact-inventory");
    require(hex(row.sha256,64)&&Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=MAX_TOTAL,
      "artifact-extent-or-digest");
    total+=row.sizeBytes;require(total<=MAX_TOTAL,"artifact-extent-or-digest");rows.set(row.kind,row);
  }
  return rows;
}
function resourceBase(value){
  require(typeof value==="string"&&value.length<=2048&&wellFormed(value),"resource-location");
  let url;try{url=new URL(value);}catch{throw new Refusal("resource-location");}
  require(typeof location!=="undefined"&&url.origin===location.origin&&["http:","https:"].includes(url.protocol)&&
    url.pathname.endsWith("/")&&!url.username&&!url.password&&!url.search&&!url.hash,"resource-location");
  return url;
}
async function checkedRead(url,row){
  const response=await fetch(url,{redirect:"error",cache:"no-store"}).catch(()=>{throw new Refusal("artifact-missing");});
  require(response.ok&&response.body,"artifact-missing");
  const reader=response.body.getReader(),chunks=[];let n=0;
  try{
    while(true){
      const x=await reader.read();if(x.done)break;
      n+=x.value.byteLength;
      if(n>row.sizeBytes){
        await reader.cancel().catch(()=>{});throw new Refusal("artifact-mismatch");
      }
      chunks.push(x.value);
    }
  }finally{reader.releaseLock();}
  require(n===row.sizeBytes,"artifact-mismatch");
  const bytes=new Uint8Array(n);let start=0;
  for(const chunk of chunks){bytes.set(chunk,start);start+=chunk.byteLength;}
  require(await sha(bytes)===row.sha256,"artifact-mismatch");
  return bytes;
}
function declaration(m,p,rows,expected){
  const f=p.fields;
  const artifact={buildPairId:m.buildPairId,sourceRevision:m.buildInputs.sourceRevision,
    sourceTree:m.buildInputs.sourceTree,manifestSha256:expected.manifestSha256,
    manifestSizeBytes:expected.manifestSizeBytes,
    roles:[...rows.values()].map(row=>({...row}))};
  return freeze({
    contract:CONTRACT,handshake:{...HANDSHAKE},bridgeDesign:BRIDGE,schema:{...SCHEMA},portable:{...PORTABLE},
    scope:f.scope,abiRevision:f.abiRevision,wireKind:f.wireKind,wireRevision:f.wireRevision,
    requiredFamilies:[...COMMON],actualFamilies:[...f.actualFamilies],limits:{...f.limits},
    optionalLocalHistory:p.history?{state:"available",families:[...HISTORY],historyControlBytes:4096}
      :{state:"unavailable",reason:"not-emitted"},
    unavailableFullFamilies:["dispatch"],artifact
  });
}
// No document open in this initialization. All detached capability data is
// completed before the verified initializer can allocate its registry.
export async function initializeWasmCapabilities(options){
  let phase="preflight",blob;
  try{
    const given=ownFields(options,["artifactBaseUrl","approvedRecord","requirements"],"invalid-capability-request");
    const requirements=snapshot(given.requirements,MAX_METADATA,"invalid-capability-request");
    const expected=snapshot(given.approvedRecord,MAX_METADATA*2,"expected-record-shape");
    const baseValue=given.artifactBaseUrl;
    requestShape(requirements);
    require(exact(expected,["schema","manifestSha256","manifestSizeBytes","manifest"]),"expected-record-shape");
    const m=expected.manifest,p=profile(m);
    require(expected.schema===p.approvedSchema,"expected-record-shape");
    const rows=artifactShape(m,p);
    require(p.history||requirements.optional.localHistory!=="required","unsupported-optional-capability");
    const manifestBytes=canonical(m);
    require(manifestBytes.byteLength<=MAX_METADATA&&manifestBytes.byteLength===expected.manifestSizeBytes&&
      hex(expected.manifestSha256,64)&&await sha(manifestBytes)===expected.manifestSha256,"expected-record-mismatch");
    require(await sha(canonical(m.buildInputs))===m.buildPairId,"build-pair-mismatch");
    const base=resourceBase(baseValue);
    const capabilities=declaration(m,p,rows,expected);
    phase="wrapper-load";
    const row=rows.get("js-wrapper");
    const wrapperBytes=await checkedRead(new URL(row.path,base),row);
    blob=URL.createObjectURL(new Blob([wrapperBytes],{type:"text/javascript"}));
    const wrapper=await import(blob);
    phase="verified-initialization";
    // Only the explicit known public initializer is selected. Never look for
    // private generated exports or inspect binding methods for capability.
    const argumentsForWrapper={artifactBaseUrl:base.href,approvedRecord:expected,requestedFamilies:[...p.fields.actualFamilies]};
    const actual=p.history?await wrapper.initializeHistory(argumentsForWrapper):await wrapper.initializeExchange(argumentsForWrapper);
    if(actual.kind==="refused")return {kind:"refused",phase,diagnostic:actual.diagnostic};
    // A verified ready response already owns its actual registry; no guessing,
    // replacement binding or further validation of detached metadata here.
    return {kind:"ready",capabilities,binding:actual.binding};
  }catch(e){
    return {kind:"refused",phase,diagnostic:{code:e instanceof Refusal?e.code:"internal-bootstrap"}};
  }finally{
    if(blob!==undefined)URL.revokeObjectURL(blob);
  }
}
