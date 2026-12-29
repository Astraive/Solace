// Independent original synthetic actual-browser handle lifecycle cases.
// Every operation goes through the intentional paired wrapper, never raw glue.
const families=["open-known-portable-handles-v1","read-known-handle-state-v1","close-handle-v1","teardown-handles-v1"];
const check=(yes,label)=>{if(!yes)throw Error("fixture-"+label);};
const equal=(actual,expected,label)=>check(JSON.stringify(actual)===JSON.stringify(expected),label);
const bytes=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0));
const ok=(result,label)=>{check(result.kind==="ok",label);return result.value;};
const opened=(result,label)=>{check(result.kind==="opened"&&typeof result.handle==="object"&&result.handle!==null,label);return result.handle;};
const closed=(result,label)=>{check(result.kind==="closed",label);return result.kind;};
function invalid(result,label){
  equal(result,{kind:"refused",diagnostic:{code:"invalid-handle",class:"invalid-target",reason:"invalid-handle",profile:"wasm-bridge-v1"}},label);return result.diagnostic;
}
function cap(result,label){
  equal(result,{kind:"refused",diagnostic:{code:"live-handle-limit",class:"quota-rejected",reason:"limit-exceeded",profile:"wasm-bridge-v1",limit:{id:"bridge-live-handles",maximum:16}}},label);return result.diagnostic;
}
function refused(result,code,label){check(result.kind==="refused"&&result.diagnostic.code===code,label);return result.diagnostic;}
async function trustedWrapper(approved,base){
  const row=approved.manifest.artifacts.find(r=>r.kind==="js-wrapper");
  const response=await fetch(new URL(row.path,base),{redirect:"error",cache:"no-store"});
  check(response.ok,"wrapper-fetch");
  check(Number.isSafeInteger(row.sizeBytes)&&row.sizeBytes>0&&row.sizeBytes<=134217728&&response.body,"wrapper-extent");
  const reader=response.body.getReader(),chunks=[];let extent=0;
  try{while(true){const next=await reader.read();if(next.done)break;extent+=next.value.byteLength;
    if(extent>row.sizeBytes){await reader.cancel();throw Error("fixture-wrapper-extent");}chunks.push(next.value);}}
  finally{reader.releaseLock();}
  check(extent===row.sizeBytes,"wrapper-extent");const wrapper=new Uint8Array(extent);let at=0;for(const chunk of chunks){wrapper.set(chunk,at);at+=chunk.byteLength;}
  const hash=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",wrapper)),v=>v.toString(16).padStart(2,"0")).join("");
  check(wrapper.byteLength===row.sizeBytes&&hash===row.sha256,"wrapper-integrity");
  const blob=URL.createObjectURL(new Blob([wrapper],{type:"text/javascript"}));
  try{return await import(blob);}finally{URL.revokeObjectURL(blob);}
}
window.runHandlesCase=async({mode,approved,inputs,inspectionBase64})=>{
  const base=new URL("/case/"+mode+"/dist/",location.origin).href;
  const mod=await trustedWrapper(approved,base);
  check(typeof mod.initializeHandles==="function","handle-family-not-implemented");
  const options=()=>({approvedRecord:approved,artifactBaseUrl:base,requestedFamilies:families.slice()});
  async function init(){const result=await mod.initializeHandles(options());check(result.kind==="ready","initialize-handles");return result.binding;}
  const source=name=>bytes(inputs[name]);
  const A="A-ink.json",B="B-sun.json",C="C-new.json",BAD="failed-open-dangling.json";
  const counts=[];const count=(b,n)=>{const actual=ok(b.liveDocumentCount(),"live-count");equal(actual,n,"live-count-value");counts.push(actual);return actual;};
  const meta=(b,h)=>{const value=ok(b.readMetadata(h),"metadata");equal(value,{documentId:"doc-w",initialRevision:true,rootCount:1},"metadata-value");return value;};
  const read=(b,h,expected)=>{
    equal(ok(b.readRootId(h,0),"root-id"),"P1","root-id-value");
    equal(ok(b.readBlockType(h,"P1"),"block-type"),"paragraph","block-type-value");
    equal(ok(b.readChildCount(h,"P1"),"child-count"),0,"child-count-value");
    equal(ok(b.readMarkRunCount(h,"P1"),"mark-count"),0,"mark-count-value");
    const value=ok(b.readText(h,"P1"),"text");equal(value,expected,"text-value");meta(b,h);return value;
  };
  if(mode==="same-identity-disposal-reuse"){
    const b=await init(),a=opened(b.openKnownPortable(source(A)),"open-a"),s=opened(b.openKnownPortable(source(B)),"open-b");
    check(a!==s,"distinct-public-token");count(b,2);
    const history=read(b,a,"ink"),oldMeta=meta(b,a),beforeB=read(b,s,"sun");
    closed(b.close(a),"close-a");count(b,1);read(b,s,"sun");
    const repeated=invalid(b.close(a),"repeat-close"),stale=invalid(b.readText(a,"P1"),"stale-read");
    const c=opened(b.openKnownPortable(source(C)),"open-c");count(b,2);check(c!==a&&c!==s,"new-token");
    invalid(b.readText(a,null),"stale-before-malformed-id");invalid(b.readRootId(a,-1),"stale-before-malformed-index");
    const afterC=read(b,c,"new"),afterB=read(b,s,"sun");equal(history,"ink","owned-historical-text");equal(oldMeta,{documentId:"doc-w",initialRevision:true,rootCount:1},"owned-historical-meta");
    closed(b.close(c),"close-c");count(b,1);closed(b.close(s),"close-b");count(b,0);closed(b.teardown(),"dispose-binding");count(b,0);
    return {a:history,b:beforeB,c:afterC,afterB,counts,historical:history,stale,repeated,oldMeta};
  }
  if(mode==="foreign-forged"){
    const a=await init(),b=await init(),ha=opened(a.openKnownPortable(source(A)),"open-a"),hb=opened(b.openKnownPortable(source(B)),"open-b");
    count(a,1);count(b,1);const before=[read(a,ha,"ink"),read(b,hb,"sun")];
    const foreign=invalid(b.readText(ha,"P1"),"foreign-read"),foreignClose=invalid(b.close(ha),"foreign-close");invalid(a.readText(hb,"P1"),"foreign-other");
    for(const forged of [{},JSON.parse(JSON.stringify(ha)),null,1,"doc-w",new Proxy(hb,{})]){
      invalid(b.readText(forged,"P1"),"forged-read");invalid(b.close(forged),"forged-close");
    }
    // An independently valid selector is not a live token. Forged objects
    // are never coerced or enumerated by the wrapper.
    let traps=0;
    const bad=new Proxy({},{get(){traps++;throw Error("fixture-token-inspected");},ownKeys(){traps++;throw Error("fixture-token-inspected");}});
    invalid(b.readText(bad,null),"forged-before-selector");equal(traps,0,"token-no-traps");
    count(a,1);count(b,1);const after=[read(a,ha,"ink"),read(b,hb,"sun")];
    closed(a.teardown(),"teardown-a");closed(b.teardown(),"teardown-b");count(a,0);count(b,0);
    return {independentBindings:2,foreign,foreignClose,tokenTrapCount:traps,before,after,counts};
  }
  if(mode==="capacity-failed-open"){
    const b=await init(),keys=[];
    const survivor=opened(b.openKnownPortable(source(A)),"seed-a");
    const failed=b.openKnownPortable(source(BAD));refused(failed,"portable-rejected","failed-open");
    equal(failed.diagnostic,{code:"portable-rejected",class:"invalid-target",reason:"missing-block",profile:"core-validation-v1"},"failed-open-diagnostic");
    count(b,1);read(b,survivor,"ink");closed(b.close(survivor),"close-seed");count(b,0);
    for(let i=0;i<16;i++){const n=String(i).padStart(2,"0");keys.push(opened(b.openKnownPortable(source("capacity-"+n+".json")),"open-slot"));}
    count(b,16);equal(new Set(keys).size,16,"distinct-sixteen-tokens");const slotReads=[];for(let i=0;i<16;i++)slotReads.push(read(b,keys[i],"slot-"+String(i).padStart(2,"0")));
    const full=cap(b.openKnownPortable(source(C)),"full-valid");cap(b.openKnownPortable(new Uint8Array(1048577)),"full-before-transfer");
    cap(b.openKnownPortable(source(BAD)),"full-before-decode");count(b,16);
    closed(b.close(keys[7]),"close-slot-seven");count(b,15);
    const c=opened(b.openKnownPortable(source(C)),"replace-slot");count(b,16);check(keys.every(key=>key!==c),"replacement-token-distinct");invalid(b.close(keys[7]),"retired-slot");
    const replacement=read(b,c,"new"),surviving=[];for(let i=0;i<16;i++)if(i!==7)surviving.push(read(b,keys[i],"slot-"+String(i).padStart(2,"0")));
    closed(b.teardown(),"binding-teardown");count(b,0);invalid(b.readText(c,"P1"),"after-teardown");
    return {counts,full,failedOpen:failed.diagnostic,replacement,slotReads,surviving,distinctIssued:new Set([...keys,c]).size};
  }
  if(mode==="teardown-no-revival"){
    const b=await init(),a=opened(b.openKnownPortable(source(A)),"open-a"),s=opened(b.openKnownPortable(source(B)),"open-b");
    const owned=read(b,a,"ink");count(b,2);closed(b.teardown(),"close-all");count(b,0);
    invalid(b.readText(a,"P1"),"disposed-a");invalid(b.close(s),"disposed-b");invalid(b.teardown(),"repeat-teardown");invalid(b.openKnownPortable(source(C)),"disposed-open");
    const c=await init(),h=opened(c.openKnownPortable(source(C)),"fresh-open");count(c,1);const fresh=read(c,h,"new");
    const old=invalid(c.close(a),"old-foreign");invalid(c.readText(s,"P1"),"old-other");equal(owned,"ink","owned-after-teardown");
    closed(c.teardown(),"fresh-teardown");count(c,0);
    return {counts,fresh,old,historical:owned};
  }
  if(mode==="profile-mismatch"){
    const oldProfile=refused(await mod.initializeBootstrap(options()),"unsupported-bootstrap-family","old-profile-rejected");
    const fullAbi=refused(await mod.initializeHandles({...options(),requestedFamilies:[...families,"dispatch"]}),"unsupported-bootstrap-family","full-abi-rejected");
    const b=await init();count(b,0);closed(b.teardown(),"teardown");
    return {oldProfile,fullAbi,counts};
  }
  if(mode==="opaque-and-transfer"){
    const b=await init(),a=opened(b.openKnownPortable(source(A)),"open-a");
    const opaque=refused(b.openKnownPortable(bytes(inspectionBase64)),"inspection-only","opaque-not-enabled");
    const oversized=refused(b.openKnownPortable(new Uint8Array(1048577)),"transfer-limit","chunk-limit");
    const proxy=refused(b.openKnownPortable(new Proxy(source(B),{})),"invalid-transfer","proxy-refused");
    count(b,1);read(b,a,"ink");
    const input=source(B),h=opened(b.openKnownPortable(input),"open-b");input.fill(0);const owned=read(b,h,"sun");count(b,2);
    closed(b.teardown(),"teardown");count(b,0);return {opaque,oversized,proxy,owned,counts};
  }
  throw Error("fixture-unknown-case");
};
