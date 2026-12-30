// Test-only fixture loader. No live product session, raw memory, arbitrary
// input/command or history API. The explicit producer expands these identities.
const PAIR="__SOLACE_BUILD_PAIR__";
const SOURCE="__SOLACE_SOURCE_REVISION__";
const STATIC={"schema":"solace.wasm-parity-fixture-artifact.v1","metadataVersion":1,"scope":"wasm010-sealed-parity-fixture-v1","bridgeDesign":"solace-sealed-parity-verification-v1","abiRevision":1,"wireKind":"wasm010-synthetic-parity-observation-v1","wireRevision":1,"actualFamilies":["run-sealed-synthetic-parity-v1"],"unavailableFullFamilies":["dispatch","explicit-snapshot","close","undo","redo","portable-import-export"],"validationProfile":"core-validation-v1","segmentationProfile":"uax29-17.0.0-default-egc","portableReader":{"format":"solace.document","formatVersion":1,"encoding":"utf8-json","editableScope":"sealed original synthetic fixture only; no caller-supplied document"},"initializationModes":["explicit-verified-local-resource-bytes"],"limits":{"metadataBytes":16384,"artifactEntries":32,"identityUtf8Bytes":256,"initializationAggregateBinaryBytes":134217728,"sealedObservationBytes":1048576,"sealedFixtureRunsPerInstance":1}};
const PATHS={"wasm-module":"generated/solace_wasm_bg.wasm","generated-glue":"generated/solace_wasm.js","generated-js-types":"generated/solace_wasm.d.ts","generated-wasm-types":"generated/solace_wasm_bg.wasm.d.ts","js-wrapper":"solace-bootstrap.mjs","js-wrapper-types":"solace-bootstrap.d.mts"};
const BUILD_KEYS=["sourceRevision","cargoLockSha256","bunLockSha256","rustToolchainConfigSha256","rustcExact","cargoExact","bunExact","wasmBindgenCrate","wasmBindgenCLI","targetTriple","profile","cargoFlags","generatorMode","generatorFlags","bootstrapScope","abiRevision","wireKind","wireRevision","actualFamilies","rustcBinarySha256","cargoBinarySha256","bunBinarySha256","wasmBindgenBinarySha256","sourceTree","hostCcVersion","hostCcBinarySha256","targetStdTreeSha256"];
const CARGO_FLAGS=["--locked","--offline","--release","--target","wasm32-unknown-unknown","-p","solace-wasm","--jobs","2","--features","parity-verification"];
const MAX_META=16384,MAX_TOTAL=134217728,MAX_OBSERVATION=1048576;
const encoder=new TextEncoder(),decoder=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
const HEX64=/^[0-9a-f]{64}$/u,HEX40=/^[0-9a-f]{40}$/u;
const refused=code=>({kind:"refused",code});
class Refusal extends Error{constructor(code){super(code);this.code=code;}}
function require(value,code){if(!value)throw new Refusal(code);}
function plain(v){
  return v!==null&&typeof v==="object"&&!Array.isArray(v)&&(Object.getPrototypeOf(v)===Object.prototype||Object.getPrototypeOf(v)===null);
}
function fields(v,keys){return plain(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));}
function dataField(v,k){
  const descriptor=Object.getOwnPropertyDescriptor(v,k);
  require(descriptor&&Object.hasOwn(descriptor,"value"),"sealed-approved-record");
  return descriptor.value;
}
function wellFormed(s){
  for(let i=0;i<s.length;i++){
    const n=s.charCodeAt(i);
    if(n>=0xd800&&n<=0xdbff){const next=s.charCodeAt(++i);if(!(next>=0xdc00&&next<=0xdfff))return false;}
    else if(n>=0xdc00&&n<=0xdfff)return false;
  }
  return true;
}
// Own the bounded approved metadata before awaiting any resource. Never
// keep caller-controlled rows/getters across a yield.
function canonical(value,maximum=MAX_META){
  const chunks=[];let n=0,nodes=0;
  const emit=s=>{n+=encoder.encode(s).byteLength;require(n<=maximum,"sealed-approved-record");chunks.push(s);};
  function walk(v,depth){
    require(depth<=8&&++nodes<=512,"sealed-approved-record");
    if(v===null||typeof v==="boolean"){emit(String(v));return;}
    if(typeof v==="number"){require(Number.isSafeInteger(v),"sealed-approved-record");emit(String(v));return;}
    if(typeof v==="string"){require(v.length<=2048&&wellFormed(v),"sealed-approved-record");emit(JSON.stringify(v));return;}
    if(Array.isArray(v)){
      require(v.length<=32&&Object.keys(v).length===v.length,"sealed-approved-record");
      emit("[");for(let i=0;i<v.length;i++){if(i)emit(",");walk(dataField(v,String(i)),depth+1);}emit("]");return;
    }
    require(plain(v),"sealed-approved-record");const keys=Object.keys(v).sort();
    require(keys.length<=32,"sealed-approved-record");emit("{");
    keys.forEach((k,i)=>{require(k.length<=256&&wellFormed(k),"sealed-approved-record");if(i)emit(",");emit(JSON.stringify(k));emit(":");walk(dataField(v,k),depth+1);});emit("}");
  }
  walk(value,0);emit("\n");return chunks.join("");
}
const same=(a,b)=>canonical(a)===canonical(b);
const hex=async bytes=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),x=>x.toString(16).padStart(2,"0")).join("");
function manifestShape(m){
  require(fields(m,[...Object.keys(STATIC),"buildPairId","buildInputs","artifacts"]),"sealed-manifest");
  for(const [key,value] of Object.entries(STATIC))require(same(m[key],value),"sealed-manifest");
  const i=m.buildInputs;
  require(fields(i,BUILD_KEYS)&&HEX40.test(i.sourceRevision)&&HEX40.test(i.sourceTree),"sealed-manifest");
  for(const k of ["cargoLockSha256","bunLockSha256","rustToolchainConfigSha256","rustcBinarySha256","cargoBinarySha256","bunBinarySha256","wasmBindgenBinarySha256","hostCcBinarySha256","targetStdTreeSha256"])
    require(typeof i[k]==="string"&&HEX64.test(i[k]),"sealed-manifest");
  // The independently authorized Python producer verifies exact tool
  // binaries as well. The executed module additionally attests this pair.
  require(i.bootstrapScope===STATIC.scope&&i.abiRevision===STATIC.abiRevision&&i.wireKind===STATIC.wireKind&&
    i.wireRevision===STATIC.wireRevision&&same(i.actualFamilies,STATIC.actualFamilies)&&
    same(i.cargoFlags,CARGO_FLAGS)&&i.generatorMode==="web"&&same(i.generatorFlags,["--target","web","--out-name","solace_wasm"])&&
    i.targetTriple==="wasm32-unknown-unknown"&&i.profile==="release","sealed-manifest");
  require(typeof m.buildPairId==="string"&&HEX64.test(m.buildPairId),"sealed-pair");
  require(Array.isArray(m.artifacts)&&m.artifacts.length===Object.keys(PATHS).length,"sealed-manifest");
  const rows=new Map();let extent=0;
  for(const row of m.artifacts){
    require(fields(row,["kind","path","sizeBytes","sha256"])&&typeof row.kind==="string"&&
      Object.hasOwn(PATHS,row.kind)&&PATHS[row.kind]===row.path&&!rows.has(row.kind)&&
      Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=MAX_TOTAL&&typeof row.sha256==="string"&&HEX64.test(row.sha256),"sealed-manifest");
    extent+=row.sizeBytes;require(extent<=MAX_TOTAL,"sealed-manifest");rows.set(row.kind,row);
  }
  return rows;
}
function baseUrl(value){
  require(typeof value==="string"&&value.length<=2048,"sealed-resource-location");
  let url;try{url=new URL(value);}catch{throw new Refusal("sealed-resource-location");}
  require(typeof location!=="undefined"&&url.origin===location.origin&&["http:","https:"].includes(url.protocol)&&
    url.pathname.endsWith("/")&&!url.username&&!url.password&&!url.search&&!url.hash,"sealed-resource-location");
  return url;
}
async function readExact(url,size,digest){
  const response=await fetch(url,{redirect:"error",cache:"no-store"}).catch(()=>{throw new Refusal("sealed-artifact-missing");});
  require(response.ok&&response.body,"sealed-artifact-missing");
  const reader=response.body.getReader(),parts=[];let n=0;
  try{while(true){const item=await reader.read();if(item.done)break;n+=item.value.byteLength;
    if(n>size){await reader.cancel();throw new Refusal("sealed-artifact-mismatch");}parts.push(item.value);}}
  finally{reader.releaseLock();}
  require(n===size,"sealed-artifact-mismatch");const raw=new Uint8Array(n);let at=0;
  for(const part of parts){raw.set(part,at);at+=part.byteLength;}
  require(await hex(raw)===digest,"sealed-artifact-mismatch");return raw;
}
function observation(raw){
  // Actual generated Vec<u8> leaves WASM as an owned Uint8Array.
  // Enforce the finite fixture-only bound before UTF-8/JSON materialization.
  require(raw instanceof Uint8Array&&raw.byteLength>0&&raw.byteLength<=MAX_OBSERVATION,"sealed-observation");
  const owned=raw.slice();require(owned.byteLength===raw.byteLength,"sealed-observation");
  let text,parsed;
  try{text=decoder.decode(owned);parsed=JSON.parse(text);}catch{throw new Refusal("sealed-observation");}
  require(fields(parsed,["scope","fixtureId","fixtureRevision","steps","exchange"])&&plain(parsed.exchange)&&parsed.scope===STATIC.scope&&
    parsed.fixtureId==="wasm010-core026-portable-history"&&parsed.fixtureRevision===1&&Array.isArray(parsed.steps)&&
    parsed.steps.length===21&&parsed.steps.every(s=>fields(s,["id","action","before","result","after"])&&typeof s.id==="string"&&s.id.length>0&&s.id.length<=128),"sealed-observation");
  return {owned,text};
}
/** Invoke the one sealed synthetic fixture. No caller-supplied replay
 * operation or document; no handle or raw generated API is returned. */
export async function runSealedParityFixture(options){
  let blob=null;
  try{
    require(fields(options,["artifactBaseUrl","approvedRecord"]),"sealed-options");
    const artifactBase=Object.getOwnPropertyDescriptor(options,"artifactBaseUrl"),approved=Object.getOwnPropertyDescriptor(options,"approvedRecord");
    require(artifactBase&&Object.hasOwn(artifactBase,"value")&&approved&&Object.hasOwn(approved,"value"),"sealed-options");
    require(fields(approved.value,["schema","manifestSha256","manifestSizeBytes","manifest"]),"sealed-approved-record");
    const stable=JSON.parse(canonical(approved.value,MAX_META*2));
    require(stable.schema==="solace.wasm-parity-fixture-approved-build.v1","sealed-approved-record");
    const m=stable.manifest,rows=manifestShape(m),expected=encoder.encode(canonical(m));
    require(stable.manifestSizeBytes===expected.byteLength&&typeof stable.manifestSha256==="string"&&HEX64.test(stable.manifestSha256)&&
      await hex(expected)===stable.manifestSha256,"sealed-approved-record");
    require(m.buildPairId===PAIR&&m.buildInputs.sourceRevision===SOURCE&&await hex(encoder.encode(canonical(m.buildInputs)))===PAIR,"sealed-pair");
    const base=baseUrl(artifactBase.value);
    const actual=await readExact(new URL("artifact-manifest.json",base),expected.byteLength,stable.manifestSha256);
    require(decoder.decode(actual)===decoder.decode(expected),"sealed-artifact-mismatch");
    const wasm=rows.get("wasm-module"),glueRow=rows.get("generated-glue");
    const [wasmBytes,glueBytes]=await Promise.all([readExact(new URL(wasm.path,base),wasm.sizeBytes,wasm.sha256),
      readExact(new URL(glueRow.path,base),glueRow.sizeBytes,glueRow.sha256)]);
    blob=URL.createObjectURL(new Blob([glueBytes],{type:"text/javascript"}));
    const glue=await import(blob);await glue.default({module_or_path:wasmBytes});
    const identity=`${STATIC.scope}|1|${STATIC.wireKind}|1|${PAIR}|${SOURCE}|run-sealed-synthetic-parity-v1`;
    require(typeof glue.solace_parity_fixture_build_metadata==="function"&&typeof glue.run_sealed_parity_fixture_v1==="function"&&
      glue.solace_parity_fixture_build_metadata()===identity,"sealed-module-metadata");
    let raw;
    try{raw=glue.run_sealed_parity_fixture_v1();}catch{throw new Refusal("sealed-run-failed");}
    const result=observation(raw);
    return {kind:"observed",bytes:result.owned.byteLength,sha256:await hex(result.owned),text:result.text};
  }catch(e){return refused(e instanceof Refusal?e.code:"sealed-loader-failed");}
  finally{if(blob!==null)URL.revokeObjectURL(blob);}
}
