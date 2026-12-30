// Intentional, narrow WASM-003 wrapper template. Build replaces the two
// literal identity tokens; generated glue is private and always paired.
const BUILD_PAIR="__SOLACE_BUILD_PAIR__";
const SOURCE_REVISION="__SOLACE_SOURCE_REVISION__";
const MAX_METADATA=16384, MAX_TOTAL=134217728, MAX_CHUNK=1048576, MAX_COMMAND=67108864;
// Unexpanded source template defaults to the original bootstrap. The
// clean producer replaces this exact profile token.
const PROFILE="__SOLACE_HANDLE_PROFILE__";
const EXCHANGE_PROFILE=PROFILE==="exchange";
const PATCH_PROFILE=PROFILE==="patches"||EXCHANGE_PROFILE;
const DISPATCH_PROFILE=PROFILE==="dispatch"||PATCH_PROFILE;
const HANDLE_PROFILE=PROFILE==="handles"||DISPATCH_PROFILE;
const FAMILIES=EXCHANGE_PROFILE
  ?["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-compact-v1","read-compact-result-v1","check-patch-continuity-v1","carry-held-context-v1","close-handle-v1","teardown-handles-v1","begin-snapshot-v1","begin-portable-export-v1","read-exchange-chunk-v1","complete-exchange-transfer-v1","adopt-completed-snapshot-v1","begin-portable-import-v1","write-import-chunk-v1","preview-import-v1","accept-known-import-v1","cancel-exchange-transfer-v1"]
  :PATCH_PROFILE
  ?["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-compact-v1","read-compact-result-v1","check-patch-continuity-v1","carry-held-context-v1","close-handle-v1","teardown-handles-v1"]
  :DISPATCH_PROFILE
  ?["open-projected-known-portable-v1","read-known-handle-state-v1","read-dispatch-context-v1","dispatch-control-v1","close-handle-v1","teardown-handles-v1"]
  :HANDLE_PROFILE
  ?["open-known-portable-handles-v1","read-known-handle-state-v1","close-handle-v1","teardown-handles-v1"]
  :["open-known-portable-v1","read-known-state-v1","cleanup-bootstrap-v1"];
const STATIC={
  schema:EXCHANGE_PROFILE?"solace.wasm-exchange-artifact.v1":PATCH_PROFILE?"solace.wasm-patches-artifact.v1":DISPATCH_PROFILE?"solace.wasm-dispatch-artifact.v1":HANDLE_PROFILE?"solace.wasm-handles-artifact.v1":"solace.wasm-bootstrap-artifact.v1",metadataVersion:1,
  scope:EXCHANGE_PROFILE?"wasm007-explicit-exchange-v1":PATCH_PROFILE?"wasm006-compact-patches-v1":DISPATCH_PROFILE?"wasm005-revisioned-dispatch-v1":HANDLE_PROFILE?"wasm004-handles-v1":"wasm003-bootstrap-v1",
  bridgeDesign:"wasm-bridge-v1",abiRevision:EXCHANGE_PROFILE?5:PATCH_PROFILE?4:DISPATCH_PROFILE?3:HANDLE_PROFILE?2:1,
  wireKind:EXCHANGE_PROFILE?"wasm007-bounded-snapshot-exchange-v1":PATCH_PROFILE?"wasm006-bounded-compact-patch-v1":DISPATCH_PROFILE?"wasm005-bounded-dispatch-v1":HANDLE_PROFILE?"wasm004-known-handle-read-close-v1":"wasm003-known-portable-read-v1",wireRevision:1,
  actualFamilies:FAMILIES,unavailableFullFamilies:EXCHANGE_PROFILE?["dispatch"]:HANDLE_PROFILE?["dispatch","explicit-snapshot"]:["dispatch","explicit-snapshot","close"],
  validationProfile:"core-validation-v1",segmentationProfile:"uax29-17.0.0-default-egc",
  portableReader:{format:"solace.document",formatVersion:1,encoding:"utf8-json",editableScope:"known compatible schema with no opaque feature declarations"},
  initializationModes:["explicit-verified-local-resource-bytes"],
  limits:{metadataBytes:16384,artifactEntries:32,identityUtf8Bytes:256,initializationAggregateBinaryBytes:MAX_TOTAL,
    singleChunkPortableOpenBytes:MAX_CHUNK,singleReadBodyBytes:MAX_CHUNK,controlBytes:4096,typedDiagnosticBytes:1024,...(HANDLE_PROFILE?{bridgeLiveHandles:16}:{bootstrapLiveSessions:1}),...(DISPATCH_PROFILE?{bridgeCommandBytes:MAX_COMMAND,bridgeBulkProjectionBytes:MAX_TOTAL}:{}),...(PATCH_PROFILE?{bridgeDeltaBytes:16777216}:{}),...(EXCHANGE_PROFILE?{bridgeBulkTransferBytes:MAX_TOTAL,bridgeChunkBytes:MAX_CHUNK,activeBulkTransfers:1}:{})}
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
// Closed diagnostic vocabulary projects actual versioned native owner
// codes, applicable fields and named bounds. Existing result/profile shapes remain.
const MAX_DIAGNOSTIC_BYTES = 1024;
const CORE = "core-validation-v1";
const PORTABLE = "portable-format-v1";
const BRIDGE = "wasm-bridge-v1";
const reasonMap = groups => new Map(groups.flatMap(([category, reasons]) =>
  reasons.map(reason => [reason, category])));
const CORE_REASONS = reasonMap([
  ["stale-revision", ["base-revision-mismatch"]],
  ["malformed-data", ["invalid-scalar-encoding","invalid-field-shape","duplicate-property-key"]],
  ["schema-mismatch", ["unsupported-schema","unsupported-validation-profile","unknown-block-type","invalid-property","unknown-mark","incompatible-block-type","incompatible-block-properties"]],
  ["invalid-target", ["wrong-document","missing-block","deleted-block","duplicate-block-id","root-misuse","invalid-parent","cycle","non-text-target","same-block","invalid-survivor","different-parent","nonadjacent-blocks"]],
  ["invalid-range", ["invalid-index","invalid-offset-unit","offset-outside-text","offset-not-integer","offset-overflow","not-scalar-boundary","not-grapheme-boundary","invalid-interval","conflicting-affinity"]],
  ["quota-rejected", ["limit-exceeded"]],
]);
const CORE_LIMITS = new Map([
  ["tree-depth",128],["block-count",100000],["block-text-bytes",1048576],
  ["document-text-bytes",67108864],["block-property-bytes",65536],
  ["document-property-bytes",16777216],["property-depth",32],
  ["batch-operations",1024],["batch-payload-bytes",8388608],
]);
const PORTABLE_REASONS = reasonMap([
  ["malformed-data", ["invalid-field-shape","invalid-scalar-encoding","invalid-number-encoding","duplicate-property-key"]],
  ["schema-mismatch", ["unsupported-format","unsupported-format-version","unsupported-format-encoding","unsupported-schema","unsupported-validation-profile","unsupported-segmentation-profile","unsupported-required-feature","unsupported-format-field"]],
  ["quota-rejected", ["limit-exceeded"]],
]);
const PORTABLE_LIMITS = new Map([
  ["portable-envelope-bytes",134217728],["portable-identity-bytes",256],
  ["portable-features",256],["portable-mark-runs",262144],
  ["portable-json-depth",48],["portable-extension-bag-bytes",65536],
  ["portable-extension-total-bytes",8388608],
]);
// Actual codec whole-document core diagnostic call sites; no transaction
// stale/base/revision, selection, or operation-position diagnostics here.
const CODEC_CORE_REASONS = new Set([
  "unsupported-schema","unsupported-validation-profile","unknown-block-type",
  "invalid-property","duplicate-property-key","invalid-field-shape",
  "duplicate-block-id","missing-block","invalid-parent","cycle","invalid-interval",
  "offset-outside-text","not-scalar-boundary","not-grapheme-boundary","unknown-mark",
  "limit-exceeded",
]);
const CODEC_CORE_LIMITS = new Set([
  "tree-depth","block-count","block-text-bytes","document-text-bytes",
  "block-property-bytes","document-property-bytes","property-depth",
]);
const WIRE_CORE_REASONS = new Set([
  "invalid-interval","invalid-offset-unit","not-grapheme-boundary",
  "not-scalar-boundary","offset-outside-text","duplicate-property-key",
  "invalid-field-shape","invalid-property","unknown-block-type","limit-exceeded",
]);
const WIRE_CORE_LIMITS = new Set([
  "batch-operations","batch-payload-bytes","block-text-bytes","property-depth",
]);
const WIRE_BRIDGE_REASONS = reasonMap([
  ["invalid-target", ["wrong-document"]],
  ["malformed-data", ["invalid-field-shape","invalid-scalar-encoding"]],
  ["schema-mismatch", ["unsupported-bridge-command","unsupported-bridge-contract"]],
  ["quota-rejected", ["limit-exceeded"]],
]);
const WIRE_BRIDGE_LIMITS = new Map([
  ["bridge-identity-bytes",256],["bridge-command-bytes",67108864],
]);
const PROJECTION_REASONS = new Map([
  ["unsupported-bridge-projection","schema-mismatch"],["limit-exceeded","quota-rejected"],
]);
const PROJECTION_LIMITS = new Map([["bridge-bulk-bytes",134217728]]);
const ENVELOPE_LIMITS = new Set([
  "batch-operations","batch-payload-bytes","bridge-command-bytes","bridge-bulk-bytes",
]);
// Exact current owner envelope-only context/selection checks. The
// generic wire malformed-data shape may occur before or within an op.
const CORE_ENVELOPE_REASONS = new Set([
  "base-revision-mismatch","wrong-document","unsupported-schema",
  "unsupported-validation-profile","conflicting-affinity",
]);
const WIRE_ENVELOPE_REASONS = new Set([
  "wrong-document","unsupported-bridge-contract","invalid-offset-unit",
]);
const LOCAL_NATIVE = new Set([
  "transfer-limit","inspection-only","internal-bootstrap","invalid-identity",
  "missing-block","invalid-index","wrong-kind","bootstrap-not-configured",
  "handle-generation-exhausted","handle-registry-fault",
]);
const LOADER_CODES = new Set([
  "unsupported-bootstrap-family","expected-record-shape","expected-record-mismatch",
  "manifest-shape","manifest-scope-or-version","manifest-integrity-mismatch",
  "metadata-limit","metadata-shape","metadata-number","metadata-token","malformed-metadata",
  "build-input-shape","source-revision","lock-identity","toolchain-or-target-mismatch",
  "build-flags","build-pair-mismatch","artifact-inventory","artifact-shape",
  "artifact-path-or-kind","artifact-extent-or-digest","artifact-aggregate-limit",
  "resource-location","artifact-missing","artifact-mismatch","module-metadata-mismatch",
  "initialization-failed",
]);

const diagnosticResult = diagnostic => ({kind:"refused",diagnostic});
const local = code => refused(code);
const notCommitted = index => ({kind:"not-committed",diagnostic:{
  code:"internal-dispatch",...(index===undefined?{}:{operationIndex:index}),
}});
const uncertainDiagnostic = () => ({kind:"outcome-uncertain",diagnostic:{code:"dispatch-outcome-uncertain"}});

function rawBounded(value) {
  // Inspect primitive strings only, never the properties, message, stack,
  // string coercion or serialization of an arbitrary thrown object.
  return typeof value==="string" && value.length<=MAX_DIAGNOSTIC_BYTES &&
    encoder.encode(value).byteLength<=MAX_DIAGNOSTIC_BYTES;
}
function checked(result) {
  // Only serialize the finite newly constructed diagnostic value, not any
  // original exception or caller-controlled object.
  return encoder.encode(JSON.stringify(result.diagnostic)).byteLength<=MAX_DIAGNOSTIC_BYTES
    ? result : null;
}
function indexOf(raw) {
  if(raw==="")return undefined;
  if(!/^(?:0|[1-9][0-9]{0,3})$/u.test(raw))return null;
  const index=Number(raw);
  return index<1024 && String(index)===raw ? index : null;
}
function exactLimit(category, reason, id, maximum, limits, permitted) {
  if(reason!=="limit-exceeded") {
    return category!=="quota-rejected" && id==="" && maximum==="" ? undefined : null;
  }
  if(category!=="quota-rejected" || (permitted && !permitted.has(id)))return null;
  const expected=limits.get(id);
  return expected!==undefined && maximum===String(expected) ? {id,maximum:expected} : null;
}
function portableFailure(parts) {
  if(parts.length!==4 && parts.length!==6)return null;
  const [,category,reason,profile]=parts;
  let reasons,limits,permitted;
  if(profile===PORTABLE){reasons=PORTABLE_REASONS;limits=PORTABLE_LIMITS;}
  else if(profile===CORE && CODEC_CORE_REASONS.has(reason)){
    reasons=CORE_REASONS;limits=CORE_LIMITS;permitted=CODEC_CORE_LIMITS;
  }else return null;
  if(reasons.get(reason)!==category)return null;
  const hasLimit=reason==="limit-exceeded";
  if(parts.length!==(hasLimit?6:4))return null;
  const limit=exactLimit(category,reason,parts[4]??"",parts[5]??"",limits,permitted);
  if(limit===null)return null;
  return checked(diagnosticResult({code:"portable-rejected",class:category,reason,profile,
    ...(limit===undefined?{}:{limit}),
  }));
}
function dispatchFailure(parts) {
  if(parts[0]==="dispatch-not-committed" && parts.length===2) {
    const index=indexOf(parts[1]);
    return index===null ? null : checked(notCommitted(index));
  }
  if(parts[0]!=="dispatch-rejected" || parts.length!==8)return null;
  const [,phase,category,reason,profile,observedIndex,id,maximum]=parts;
  let reasons,limits,permitted;
  if(phase==="core" && profile===CORE) {reasons=CORE_REASONS;limits=CORE_LIMITS;}
  else if(phase==="wire" && profile===CORE && WIRE_CORE_REASONS.has(reason)){
    reasons=CORE_REASONS;limits=CORE_LIMITS;permitted=WIRE_CORE_LIMITS;
  }else if(phase==="wire" && profile===BRIDGE){
    reasons=WIRE_BRIDGE_REASONS;limits=WIRE_BRIDGE_LIMITS;
  }else if(phase==="projection" && profile===BRIDGE){
    reasons=PROJECTION_REASONS;limits=PROJECTION_LIMITS;
  }else return null;
  if(reasons.get(reason)!==category)return null;
  const index=indexOf(observedIndex);
  const limit=exactLimit(category,reason,id,maximum,limits,permitted);
  if(index===null || limit===null)return null;
  const envelopeOnly=phase==="projection" ||
    (phase==="core" && CORE_ENVELOPE_REASONS.has(reason)) ||
    (phase==="wire" && WIRE_ENVELOPE_REASONS.has(reason)) ||
    (limit && ENVELOPE_LIMITS.has(limit.id));
  if(index!==undefined && envelopeOnly)return null;
  if(phase==="wire" && reason==="unsupported-bridge-command" && index===undefined)return null;
  return checked(diagnosticResult({code:"dispatch-rejected",phase,class:category,reason,profile,
    ...(index===undefined?{}:{operationIndex:index}),...(limit===undefined?{}:{limit}),
  }));
}

// Private normalization only. Actual callers own the hold/poison
// transition on uncertain calls; no diagnostic injection is exported.
function normalizeNativeFailure(value, context) {
  const afterPossibleCommit=context==="dispatch";
  const readOrOpen=context==="open-or-read";
  const fallback=()=>afterPossibleCommit || !readOrOpen ? uncertainDiagnostic() : local("internal-bootstrap");
  if((!afterPossibleCommit && !readOrOpen) || !rawBounded(value))return fallback();
  if(EXCHANGE_PROFILE&&afterPossibleCommit&&value==="dispatch-busy")return local("dispatch-busy");
  if(value==="dispatch-outcome-uncertain")return afterPossibleCommit?uncertainDiagnostic():fallback();
  if(value==="invalid-handle")return invalidHandle();
  const parts=value.split("|");
  const nativeDispatch=dispatchFailure(parts);
  if(nativeDispatch!==null) {
    if(afterPossibleCommit || nativeDispatch.diagnostic.phase==="projection")return nativeDispatch;
    if(nativeDispatch.kind==="not-committed" && nativeDispatch.diagnostic.operationIndex===undefined)return nativeDispatch;
    return fallback();
  }
  // A codec/read/open-only code is not proof of a failed edit after a
  // dispatch might have committed. Keep the held projection uncertain.
  if(afterPossibleCommit)return uncertainDiagnostic();
  if(parts[0]==="portable-rejected")return portableFailure(parts)??fallback();
  if(value==="live-handle-limit")return liveLimit();
  if(LOCAL_NATIVE.has(value))return local(value);
  return fallback();
}

const EXCHANGE_LOCAL=new Set(["exchange-busy","invalid-transfer","transfer-sequence","transfer-incomplete","transfer-generation-exhausted","missing-target","stale-capture","exchange-output-unavailable"]);
const ENCODE_REASONS=reasonMap([
  ["schema-mismatch",["unsupported-format","unsupported-format-version","unsupported-format-encoding","unsupported-schema","unsupported-validation-profile","unsupported-required-feature","opaque-extension-preservation-required"]],
  ["quota-rejected",["limit-exceeded"]],["internal-fault",["output-unavailable"]],
]);
function exchangeQuota(code,id,maximum){
  return diagnosticResult({code,class:"quota-rejected",reason:"limit-exceeded",profile:BRIDGE,limit:{id,maximum}});
}
function exchangeMalformed(code){
  return diagnosticResult({code,class:"malformed-data",reason:"invalid-field-shape",profile:BRIDGE});
}
function normalizeExchangeFailure(value){
  if(!rawBounded(value))return local("internal-bootstrap");
  if(EXCHANGE_LOCAL.has(value))return local(value);
  const parts=value.split("|");
  if(parts[0]==="exchange-bulk-limit")
    return value==="exchange-bulk-limit|quota-rejected|limit-exceeded|wasm-bridge-v1|bridge-bulk-bytes|134217728"
      ?exchangeQuota(parts[0],"bridge-bulk-bytes",MAX_TOTAL):local("internal-bootstrap");
  if(parts[0]==="exchange-chunk-limit")
    return value==="exchange-chunk-limit|quota-rejected|limit-exceeded|wasm-bridge-v1|bridge-chunk-bytes|1048576"
      ?exchangeQuota(parts[0],"bridge-chunk-bytes",MAX_CHUNK):local("internal-bootstrap");
  if(parts[0]==="exchange-chunk-extent")
    return value==="exchange-chunk-extent|malformed-data|invalid-field-shape|wasm-bridge-v1"
      ?exchangeMalformed(parts[0]):local("internal-bootstrap");
  if(parts[0]==="portable-encode-rejected"){
    if(parts.length!==4&&parts.length!==6)return local("internal-bootstrap");
    const [,category,reason,profile]=parts;
    if(profile!==PORTABLE||ENCODE_REASONS.get(reason)!==category)return local("internal-bootstrap");
    const limit=exactLimit(category,reason,parts[4]??"",parts[5]??"",PORTABLE_LIMITS);
    if(limit===null||parts.length!==(limit?6:4))return local("internal-bootstrap");
    return checked(diagnosticResult({code:"portable-encode-rejected",class:category,reason,profile,...(limit?{limit}:{})}))??local("internal-bootstrap");
  }
  return normalizeNativeFailure(value,"open-or-read");
}
function targetArguments(value){
  if(value===undefined||value===null)return ok([false,"",0,""]);
  if(!exactKeys(value,["format","formatVersion","encoding"]))return refused("invalid-target");
  const f=Object.getOwnPropertyDescriptor(value,"format"),v=Object.getOwnPropertyDescriptor(value,"formatVersion"),e=Object.getOwnPropertyDescriptor(value,"encoding");
  if(!f||!v||!e||!Object.hasOwn(f,"value")||!Object.hasOwn(v,"value")||!Object.hasOwn(e,"value")||!validId(f.value)||!validId(e.value)||!validIndex(v.value))return refused("invalid-target");
  return ok([true,f.value,v.value,e.value]);
}
const previewOutcomes=new Set(["validated-compatible","inspection-only-preserved","rejected-unsupported","rejected-invalid","rejected-report-limit","unavailable"]);
function safePreview(observed,total){
  const outcome=observed.outcome(),coverage=observed.coverage(),sourceByteLength=observed.source_bytes(),
    digestStatus=observed.digest_status(),findingCount=observed.finding_count(),pendingKnown=observed.pending_known(),rawLimit=observed.report_limit(),
    rawDiagnostic=observed.diagnostic(),rawIdentity=observed.identity();
  require(previewOutcomes.has(outcome)&&["complete","partial"].includes(coverage)&&sourceByteLength===total&&digestStatus==="not-computed"&&validIndex(findingCount)&&findingCount<=10000&&typeof pendingKnown==="boolean","exchange-preview");
  require(["","records","bytes"].includes(rawLimit),"exchange-preview");
  let diagnostic=null,identity=null;
  if(rawDiagnostic==="preview-unavailable")diagnostic={code:"preview-unavailable"};
  else if(rawDiagnostic!==""){
    const result=normalizeNativeFailure(rawDiagnostic,"open-or-read");
    require(result.kind==="refused"&&result.diagnostic.code==="portable-rejected","exchange-preview");
    diagnostic=result.diagnostic;
  }
  if(rawIdentity!==""){
    const fields=rawIdentity.split("|");
    require(fields.length===9&&fields[0]==="solace.document"&&fields[1]==="1"&&fields[2]==="utf8-json"&&fields[3]==="solace.review-core"&&fields[4]==="1"&&fields[5]===STATIC.validationProfile&&fields[6]===STATIC.segmentationProfile&&/^\d+$/u.test(fields[7])&&/^\d+$/u.test(fields[8]),"exchange-preview");
    const requiredFeatures=Number(fields[7]),optionalFeatures=Number(fields[8]);
    require(validIndex(requiredFeatures)&&validIndex(optionalFeatures)&&requiredFeatures+optionalFeatures<=256&&fields[7]===String(requiredFeatures)&&fields[8]===String(optionalFeatures),"exchange-preview");
    identity={format:fields[0],formatVersion:1,encoding:fields[2],schemaId:fields[3],schemaVersion:1,validationProfile:fields[5],segmentationProfile:fields[6],requiredFeatures,optionalFeatures};
  }
  const eligible=outcome==="validated-compatible"&&coverage==="complete"&&diagnostic===null&&rawLimit===""&&identity!==null&&identity.requiredFeatures===0&&identity.optionalFeatures===0;
  require(pendingKnown===eligible,"exchange-preview");
  return {outcome,coverage,sourceByteLength,digestStatus,findingCount,diagnostic,identity,
    reportLimit:rawLimit===""?null:{kind:rawLimit,maximum:rawLimit==="records"?10000:8388608},
    hostAdmission:pendingKnown?"known-pending":outcome==="inspection-only-preserved"?"preservation-required":"not-admitted"};
}

function normalizeLoaderCode(code) {
  return rawBounded(code) && LOADER_CODES.has(code)
    ? local(code) : local("initialization-failed");
}

function normalizeCaptureFailure(code) {
  // The caller has already proved no native dispatch was invoked.
  // A local availability problem is not a malformed user command.
  if(code==="transfer-limit")return diagnosticResult({
    code:"dispatch-rejected",phase:"wire",class:"quota-rejected",reason:"limit-exceeded",profile:BRIDGE,
    limit:{id:"bridge-command-bytes",maximum:67108864},
  });
  if(code==="invalid-transfer")return diagnosticResult({
    code:"dispatch-rejected",phase:"wire",class:"malformed-data",reason:"invalid-field-shape",profile:BRIDGE,
  });
  return notCommitted(undefined);
}
// ABI1 owns one known-only session: dispatch/registry outcomes are not
// part of this profile even when the shared private decoder recognizes them.
const BOOTSTRAP_NATIVE_CODES=new Set(["transfer-limit","portable-rejected","inspection-only","internal-bootstrap","invalid-identity","missing-block","invalid-index","wrong-kind","bootstrap-not-configured"]);
function mappedError(error){
  const result=normalizeNativeFailure(error,"open-or-read");
  return result.kind==="refused"&&BOOTSTRAP_NATIVE_CODES.has(result.diagnostic.code)
    ?result:refused("internal-bootstrap");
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
  let n,view;
  try{
    if(typedTag.call(input)!=="Uint8Array")return refused("invalid-transfer");
    n=typedLength.call(input);const offset=typedOffset.call(input),buffer=typedBuffer.call(input);
    // The actual non-shared ArrayBuffer getter rejects shared buffers and
    // proxies even when a caller shadows input.buffer.
    const capacity=arrayBufferLength.call(buffer);
    if(!Number.isSafeInteger(n)||!Number.isSafeInteger(offset)||n<0||offset<0||offset+n>capacity)return refused("invalid-transfer");
    if(n>maximum)return refused("transfer-limit");
    view=new Bytes(buffer,offset,n);
  }catch{return refused("invalid-transfer");}
  // A validated view can still be unavailable to copy locally. No native
  // command has been invoked; this is not a malformed user command.
  try{
    const owned=new Bytes(n);typedSet.call(owned,view);
    return typedLength.call(owned)===n?ok(owned):refused("internal-bootstrap");
  }catch{return refused("internal-bootstrap");}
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
  const weakHas=WeakSet.prototype.has,weakAdd=WeakSet.prototype.add,weakDelete=WeakSet.prototype.delete;
  let activeExchange=null;
  const completedCaptures=new Map();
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
    const result=normalizeNativeFailure(error,"open-or-read");
    // Raw traps and internal faults are not proof of successful release or
    // a usable instance. Stop any later operation rather than retargeting.
    if(result.diagnostic.code==="internal-bootstrap"||result.diagnostic.code==="handle-registry-fault"||
      (!DISPATCH_PROFILE&&(result.kind!=="refused"||result.diagnostic.code==="dispatch-rejected"))){
      state="poisoned";return registryFault();
    }
    return result;
  }
  // Own only genuine native handles; imported sessions use the same
  // exact wrapper publication and lineage identity as direct known opens.
  function registerNativeHandle(key){
    try{
      const token={__proto__:null};freezeHandleObject(token);
      if(mapHas.call(keys,token))throw new Refusal("handle-registry-fault");
      mapSet.call(keys,token,key);
      if(DISPATCH_PROFILE){
        const lineage={__proto__:null};freezeHandleObject(lineage);
        if(mapHas.call(lineageKeys,lineage))throw new Refusal("handle-registry-fault");
        mapSet.call(lineageKeys,lineage,key);mapSet.call(lineageTokens,token,lineage);
      }
      return {kind:"opened",handle:token};
    }catch{
      try{registry.close(key);key.free();}catch{}
      state="poisoned";return registryFault();
    }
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
      return registerNativeHandle(key);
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
      const owned=[];
      if(EXCHANGE_PROFILE){
        if(activeExchange&&activeExchange.handle===token){owned.push(activeExchange.key);activeExchange=null;}
        const complete=mapGet.call(completedCaptures,token);
        if(complete){owned.push(complete.key);mapDelete.call(completedCaptures,token);}
      }
      try{registry.close(key);for(const item of owned)item.free();key.free();return {kind:"closed"};}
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
        const transfers=EXCHANGE_PROFILE?Array.from(mapValues.call(completedCaptures),item=>item.key):[];
        if(activeExchange){transfers.push(activeExchange.key);activeExchange=null;}
        mapClear.call(completedCaptures);
        registry.teardown();for(const item of transfers)item.free();for(const key of retained)key.free();registry.free();state="closed";return {kind:"closed"};}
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
      // On this explicit profile refuse originating capture mutation before copying a command. Native rechecks.
      if(EXCHANGE_PROFILE&&activeExchange&&activeExchange.handle===token)return refused("dispatch-busy");
      const captured=captureOwned(input,MAX_COMMAND);
      if(captured.kind==="refused")return normalizeCaptureFailure(captured.diagnostic.code);
      let raw;
      try{raw=PATCH_PROFILE?registry.dispatch_compact(checked.value,asserted.value,captured.value):registry.dispatch(checked.value,asserted.value,captured.value);}
      catch(error){
        const result=normalizeNativeFailure(error,"dispatch");
        // Only a definite native refusal establishes no mutation. A
        // possible committed handoff remains uncertain and poisons the binding.
        return result.kind==="outcome-uncertain"?uncertain():result;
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
  if(EXCHANGE_PROFILE){
    function exchangeFailure(error){
      const result=normalizeExchangeFailure(error);
      if(result.kind==="outcome-uncertain"||result.diagnostic.code==="internal-bootstrap"||result.diagnostic.code==="handle-registry-fault"){
        state="poisoned";return registryFault();
      }
      return result;
    }
    function transferToken(){
      const token={__proto__:null};freezeHandleObject(token);return token;
    }
    function active(token,kind){
      if(state==="poisoned")return registryFault();
      if(state!=="live"||activeExchange===null||activeExchange.token!==token)return refused("invalid-transfer");
      if(kind&&!kind.includes(activeExchange.kind))return refused("invalid-transfer");
      return ok(activeExchange);
    }
    function release(item,cancel=false){
      if(activeExchange===item)activeExchange=null;
      try{if(cancel){try{registry.cancel_transfer(item.key);}catch(e){
        if(e!=="invalid-transfer")throw e;
      }}item.key.free();return true;}catch{state="poisoned";return false;}
    }
    function matchedFailure(item,error,keepSequence=false){
      const result=exchangeFailure(error);
      if(keepSequence&&result.diagnostic.code==="transfer-sequence")return result;
      const mismatch=result.diagnostic.code==="invalid-transfer";
      if(!release(item,true))return registryFault();
      // Authentic public active token was already checked. A raw native
      // invalid-transfer here is an owner-state mismatch, not a second
      // caller token refusal. Fail closed rather than leave stale busy.
      if(mismatch){state="poisoned";return registryFault();}
      return result;
    }
    function startTransfer(native,kind,handle=null){
      if(state==="poisoned")return registryFault();
      if(state!=="live")return invalidHandle();
      let key;
      try{key=native();}catch(error){return exchangeFailure(error);}
      const item={key,kind,handle,token:transferToken(),total:0,next:0,offset:0,context:null};
      try{
        require(activeExchange===null,"exchange-invariant");
        item.total=registry.transfer_total(key);
        require(validIndex(item.total)&&item.total<=MAX_TOTAL,"exchange-invariant");
        if(handle!==null){
          const observation=decodeControl(registry.transfer_context(key));
          require(observation.tag===2&&item.total>0,"exchange-invariant");
          const lineage=mapGet.call(lineageTokens,handle);require(lineage!==undefined,"exchange-invariant");
          item.context=mintContext(observation.context,lineage,false);
        }
        activeExchange=item;
        return {kind:"started",transfer:item.token,total:item.total,context:item.context};
      }catch{
        release(item,true);state="poisoned";return registryFault();
      }
    }
    binding.beginSnapshot=handle=>{
      const checked=lookup(handle);if(checked.kind!=="ok")return checked;
      return startTransfer(()=>registry.begin_snapshot(checked.value),"snapshot",handle);
    };
    binding.beginExport=(handle,target)=>{
      const checked=lookup(handle);if(checked.kind!=="ok")return checked;
      let args;try{args=targetArguments(target);}catch{return refused("invalid-target");}
      if(args.kind!=="ok")return args;
      return startTransfer(()=>registry.begin_export(checked.value,...args.value),"export",handle);
    };
    binding.beginImport=(target,total)=>{
      let args;try{args=targetArguments(target);}catch{return refused("invalid-target");}
      if(args.kind!=="ok")return args;
      if(!Number.isSafeInteger(total)||total<0)return exchangeMalformed("exchange-invalid-extent");
      // A finite numeric declaration larger than u32 is still a proven
      // bulk quota excess; never coerce or allocate it.
      if(total>0xffffffff)return exchangeQuota("exchange-bulk-limit","bridge-bulk-bytes",MAX_TOTAL);
      return startTransfer(()=>registry.begin_import(...args.value,total),"upload");
    };
    binding.readChunk=(token,index)=>{
      const checked=active(token,["snapshot","export"]);if(checked.kind!=="ok")return checked;
      const item=checked.value;if(!validIndex(index))return refused("transfer-sequence");
      let bytes;
      try{bytes=registry.read_chunk(item.key,index);}catch(error){return matchedFailure(item,error,true);}
      try{
        const expected=Math.min(item.total-item.offset,MAX_CHUNK);
        require(index===item.next&&expected>0&&typedTag.call(bytes)==="Uint8Array"&&typedLength.call(bytes)===expected,"exchange-invariant");
        item.next++;item.offset+=expected;
        return {kind:"chunk",index,bytes,total:item.total,end:item.offset===item.total};
      }catch{release(item,true);state="poisoned";return registryFault();}
    };
    binding.completeTransfer=token=>{
      const checked=active(token,["snapshot","export"]);if(checked.kind!=="ok")return checked;
      const item=checked.value;
      try{registry.finish_output(item.key);}catch(error){
        return matchedFailure(item,error);
      }
      try{
        require(item.offset===item.total,"exchange-invariant");
        activeExchange=null;
        if(item.kind==="export"){
          item.key.free();return {kind:"complete",context:item.context,total:item.total,completion:null};
        }
        const previous=mapGet.call(completedCaptures,item.handle);
        if(previous){mapDelete.call(completedCaptures,item.handle);previous.key.free();}
        const completion=transferToken();
        mapSet.call(completedCaptures,item.handle,{token:completion,key:item.key,context:item.context});
        return {kind:"complete",context:item.context,total:item.total,completion};
      }catch{state="poisoned";return registryFault();}
    };
    // Called only after the host has validated/installed all complete SPS1
    // chunks. Native verifies the matching actual completed capture and
    // still-current live owner; no claim that the host really installed it.
    binding.adoptSnapshot=(handle,completion)=>{
      const checked=lookup(handle);if(checked.kind!=="ok")return checked;
      const item=mapGet.call(completedCaptures,handle);
      if(!item||item.token!==completion)return refused("invalid-transfer");
      let raw;
      try{raw=registry.adopt_snapshot(checked.value,item.key);}catch(error){
        const result=exchangeFailure(error);
        if(result.diagnostic.code==="stale-capture"||result.diagnostic.code==="invalid-transfer"){
          mapDelete.call(completedCaptures,handle);try{item.key.free();}catch{state="poisoned";return registryFault();}
        }
        return result;
      }
      try{
        const observation=decodeControl(raw),lineage=mapGet.call(lineageTokens,handle),old=weakGet.call(issuedContexts,item.context);
        require(observation.tag===2&&old!==undefined&&old.lineage===lineage&&Object.keys(observation.context).every(k=>old[k]===observation.context[k]),"exchange-invariant");
        mapDelete.call(completedCaptures,handle);item.key.free();
        const held=mintContext(observation.context,lineage,true);
        weakDelete.call(recoveryFences,lineage);
        return ok(held);
      }catch{state="poisoned";return registryFault();}
    };
    binding.pushImportChunk=(token,index,bytes)=>{
      const checked=active(token,["upload"]);if(checked.kind!=="ok")return checked;
      const item=checked.value;
      if(!validIndex(index)||index!==item.next)return refused("transfer-sequence");
      const copied=captureOwned(bytes,MAX_CHUNK);
      if(copied.kind!=="ok"){
        if(!release(item,true))return registryFault();
        if(copied.diagnostic.code==="transfer-limit")return exchangeQuota("exchange-chunk-limit","bridge-chunk-bytes",MAX_CHUNK);
        return copied.diagnostic.code==="internal-bootstrap"?refused("exchange-output-unavailable"):exchangeMalformed("exchange-chunk-extent");
      }
      try{registry.push_import_chunk(item.key,index,copied.value);}catch(error){return matchedFailure(item,error,true);}
      item.next++;item.offset+=typedLength.call(copied.value);
      return ok({received:item.offset,total:item.total,end:item.offset===item.total});
    };
    binding.previewImport=token=>{
      const checked=active(token,["upload"]);if(checked.kind!=="ok")return checked;
      const item=checked.value;let observed;
      try{observed=registry.preview_import(item.key);}catch(error){
        return matchedFailure(item,error);
      }
      try{
        require(item.offset===item.total,"exchange-invariant");
        const summary=safePreview(observed,item.total);
        observed.free();observed=null;
        if(summary.hostAdmission==="known-pending"){
          item.kind="pending";
          return {kind:"previewed",summary,pending:item.token};
        }
        if(!release(item))return registryFault();
        return {kind:"previewed",summary,pending:null};
      }catch{
        if(observed)try{observed.free();}catch{}
        release(item,true);state="poisoned";return registryFault();
      }
    };
    binding.acceptImport=token=>{
      const checked=active(token,["pending"]);if(checked.kind!=="ok")return checked;
      const item=checked.value;let key;
      try{key=registry.accept_import(item.key);}catch(error){return matchedFailure(item,error);}
      if(!release(item)){
        try{registry.close(key);key.free();}catch{}
        return registryFault();
      }
      return registerNativeHandle(key);
    };
    binding.cancelTransfer=token=>{
      const checked=active(token);if(checked.kind!=="ok")return checked;
      const item=checked.value;
      try{registry.cancel_transfer(item.key);}catch(error){return matchedFailure(item,error);}
      return release(item)?{kind:"canceled"}:registryFault();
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
  if(!PATCH_PROFILE||EXCHANGE_PROFILE)return refused("unsupported-bootstrap-family");
  return initialize(options);
}
export async function initializeExchange(options){
  if(!EXCHANGE_PROFILE)return refused("unsupported-bootstrap-family");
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
    require(exactKeys(stable,["schema","manifestSha256","manifestSizeBytes","manifest"])&&stable.schema===(EXCHANGE_PROFILE?"solace.wasm-exchange-approved-build.v1":PATCH_PROFILE?"solace.wasm-patches-approved-build.v1":DISPATCH_PROFILE?"solace.wasm-dispatch-approved-build.v1":HANDLE_PROFILE?"solace.wasm-handles-approved-build.v1":"solace.wasm-bootstrap-approved-build.v1"),"expected-record-shape");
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
    if(EXCHANGE_PROFILE){
      require(typeof glue.solace_exchange_build_metadata==="function"&&typeof glue.solace_exchange_registry==="function","module-metadata-mismatch");
      require(glue.solace_exchange_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_exchange_registry())};
    }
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
  }catch(e){return normalizeLoaderCode(e instanceof Refusal?e.code:undefined);}
  finally{if(blob)URL.revokeObjectURL(blob);}
}
