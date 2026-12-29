// Independent literal browser consumer fixture against the actual narrow
// intentional bootstrap wrapper. No mock document, binding or replay.
const literal = {
  "roots": [
    "H1",
    "G1"
  ],
  "groups": {
    "G1": [
      "P1",
      "G2"
    ],
    "G2": [
      "P2"
    ]
  },
  "rows": [
    {
      "id": "H1",
      "type": "heading",
      "children": [],
      "text": "Notes \"Q\" \\ line\nΔ",
      "level": 2,
      "runs": []
    },
    {
      "id": "G1",
      "type": "group",
      "children": [
        "P1",
        "G2"
      ]
    },
    {
      "id": "P1",
      "type": "paragraph",
      "children": [],
      "text": "Aé👩‍💻אבZ",
      "runs": [
        [
          4,
          15,
          [
            "bold"
          ]
        ],
        [
          15,
          19,
          [
            "bold",
            "emphasis"
          ]
        ]
      ]
    },
    {
      "id": "G2",
      "type": "group",
      "children": [
        "P2"
      ]
    },
    {
      "id": "P2",
      "type": "paragraph",
      "children": [],
      "text": "solar",
      "runs": [
        [
          0,
          5,
          [
            "emphasis"
          ]
        ]
      ]
    }
  ]
};
const families=["open-known-portable-v1","read-known-state-v1","cleanup-bootstrap-v1"];
function check(ok,label){if(!ok)throw Error("fixture-"+label);}
function equal(actual,expected,label){check(JSON.stringify(actual)===JSON.stringify(expected),label);}
function bytes(base64){return Uint8Array.from(atob(base64),s=>s.charCodeAt(0));}
function finiteDiagnostic(result,reason){
  check(result&&result.kind==="refused","expected-refusal");
  check(!Object.hasOwn(result,"binding")&&!Object.hasOwn(result,"document"),"no-partial-object");
  check(result.diagnostic&&result.diagnostic.code===reason,"classified-"+reason);
  const encoded=new TextEncoder().encode(JSON.stringify(result.diagnostic));
  check(encoded.byteLength>0&&encoded.byteLength<=1024,"bounded-diagnostic");
  return {kind:result.kind,code:result.diagnostic.code,diagnosticBytes:encoded.byteLength};
}
function ok(result,label){check(result&&result.kind==="ok",label+"-ok");return result.value;}
async function verifiedBytes(url,row){
  const response=await fetch(url,{redirect:"error",cache:"no-store"});
  if(!response.ok)throw Error("artifact-missing");
  check(row.sizeBytes>0&&row.sizeBytes<=134217728,"approved-wrapper-extent");
  const reader=response.body.getReader(),chunks=[];let size=0;
  try{
    while(true){const part=await reader.read();if(part.done)break;size+=part.value.byteLength;
      if(size>row.sizeBytes){await reader.cancel();throw Error("artifact-mismatch");}
      chunks.push(part.value);}
  }finally{reader.releaseLock();}
  if(size!==row.sizeBytes)throw Error("artifact-mismatch");
  const data=new Uint8Array(size);let at=0;
  for(const chunk of chunks){data.set(chunk,at);at+=chunk.byteLength;}
  const digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",data)),x=>x.toString(16).padStart(2,"0")).join("");
  if(digest!==row.sha256)throw Error("artifact-mismatch");
  return data;
}
async function readKnown(document){
  const meta=ok(await document.readMetadata(),"metadata");
  equal(meta,{documentId:"doc-encoder-recovery",initialRevision:true,rootCount:2},"metadata-literal");
  const roots=[];
  for(let i=0;i<meta.rootCount;i++)roots.push(ok(await document.readRootId(i),"root"));
  equal(roots,literal.roots,"roots-literal");
  const rows=[];
  async function visit(id){
    check(rows.length<5,"fixture-row-bound");
    const type=ok(await document.readBlockType(id),"block-type");
    const count=ok(await document.readChildCount(id),"child-count");
    check(Number.isSafeInteger(count)&&count>=0&&count<=2,"fixture-child-count");
    const children=[];
    for(let i=0;i<count;i++)children.push(ok(await document.readChildId(id,i),"child"));
    const row={id,type,children};
    if(type!=="group"){
      row.text=ok(await document.readText(id),"text");
      if(type==="heading")row.level=ok(await document.readHeadingLevel(id),"heading-level");
      const n=ok(await document.readMarkRunCount(id),"mark-count");
      check(Number.isSafeInteger(n)&&n>=0&&n<=3,"fixture-mark-bound");
      row.runs=[];
      for(let i=0;i<n;i++){
        const run=ok(await document.readMarkRun(id,i),"mark-run");
        row.runs.push([run.startByte,run.endByte,run.marks]);
      }
    }
    rows.push(row);
    for(const child of children)await visit(child);
  }
  for(const id of roots)await visit(id);
  equal(rows,literal.rows,"exact-independent-rows");
  return {meta,roots,rows};
}
window.runBootstrapCase=async function(input){
  const {mode,approved,knownBase64,inspectionBase64}=input;
  const manifest=approved.manifest;
  const wrapperRow=manifest.artifacts.find(a=>a.kind==="js-wrapper");
  check(wrapperRow&&wrapperRow.path==="solace-bootstrap.mjs","approved-intentional-wrapper");
  const artifactBaseUrl=new URL("/case/"+mode+"/dist/",location.href);
  let wrapperImported=false;
  let verified;
  try{verified=await verifiedBytes(new URL(wrapperRow.path,artifactBaseUrl),wrapperRow);}
  catch(e){
    check(mode==="wrong-wrapper"&&e.message==="artifact-mismatch","wrapper-integrity-refusal");
    return {case:mode,stage:"fixture-trust-before-wrapper",wrapperImported:false,code:e.message};
  }
  check(mode!=="wrong-wrapper","wrong-wrapper-refused");
  const url=URL.createObjectURL(new Blob([verified],{type:"text/javascript"}));
  try{
    const wrapper=await import(url);wrapperImported=true;
    const requestedFamilies=mode==="full-host-required"?["open","dispatch","explicit-snapshot","close"]:families;
    const expectedRecord=mode==="mutable-expected-record"?structuredClone(approved):approved;
    const pending=wrapper.initializeBootstrap({artifactBaseUrl:artifactBaseUrl.href,approvedRecord:expectedRecord,requestedFamilies});
    if(mode==="mutable-expected-record"){
      // After the first async yield, alter the original row object while
      // restoring the visible manifest array. A stable owned snapshot cannot
      // retain a stale mutable caller row as the resource admission target.
      const index=expectedRecord.manifest.artifacts.findIndex(a=>a.kind==="wasm-module");
      const old=expectedRecord.manifest.artifacts[index],pristine=structuredClone(old);
      old.path="generated/not-declared.wasm";old.sha256="0".repeat(64);
      expectedRecord.manifest.artifacts[index]=pristine;
    }
    const initialized=await pending;
    const negative={"missing-module":"artifact-missing","wrong-module":"artifact-mismatch","wrong-glue":"artifact-mismatch","invalid-manifest":"manifest-integrity-mismatch","full-host-required":"unsupported-bootstrap-family"};
    if(Object.hasOwn(negative,mode)){
      const refusal=finiteDiagnostic(initialized,negative[mode]);
      return {case:mode,wrapperImported,...refusal};
    }
    check(initialized&&initialized.kind==="ready"&&initialized.binding,"actual-ready");
    const binding=initialized.binding;
    equal(await binding.liveDocumentCount(),0,"no-startup-document");
    const controls=[];
    if(mode==="shared-spoof"){
      check(crossOriginIsolated&&typeof SharedArrayBuffer==="function","actual-shared-buffer-available");
      const source=bytes(knownBase64),shared=new Uint8Array(new SharedArrayBuffer(source.byteLength));
      shared.set(source);
      // Ordinary .buffer can be shadowed even though the intrinsic view
      // still uses shared memory. A decoder must never open this input.
      Object.defineProperty(shared,"buffer",{value:new ArrayBuffer(0)});
      const failed=finiteDiagnostic(await binding.openKnownPortable(shared),"invalid-transfer");
      equal(await binding.liveDocumentCount(),0,"no-shared-partial-open");
      controls.push({name:"actual-shared-buffer-spoof",...failed,liveDocuments:0});
    }
    if(mode==="open-negative-recovery"){
      for(const [name,data,reason] of [
        ["malformed",new Uint8Array([0x7b]),"portable-rejected"],
        ["opaque-inspection-only",bytes(inspectionBase64),"inspection-only"],
        ["oversized",Object.defineProperty(new Uint8Array(1048577),"byteLength",{value:1}),"transfer-limit"],
        ["proxy",new Proxy(bytes(knownBase64),{}),"invalid-transfer"],
      ]){
        const result=await binding.openKnownPortable(data);
        const failed=finiteDiagnostic(result,reason);
        if(name==="malformed"){
          equal(result.diagnostic,{code:"portable-rejected",class:"malformed-data",reason:"invalid-field-shape",profile:"portable-format-v1"},"actual-codec-diagnostic");
        }
        equal(await binding.liveDocumentCount(),0,"no-partial-open-"+name);
        controls.push({name,...failed,liveDocuments:0});
      }
    }
    const actualInput=bytes(knownBase64);
    if(mode==="intrinsic-getter-read"){
      Object.defineProperty(actualInput,"byteLength",{get(){throw Error("caller-getter-was-read");}});
      Object.defineProperty(actualInput,"buffer",{get(){throw Error("caller-getter-was-read");}});
    }
    const opened=await binding.openKnownPortable(actualInput);
    check(opened&&opened.kind==="opened"&&opened.document,"actual-known-opened");
    equal(await binding.liveDocumentCount(),1,"one-live-document");
    const doc=opened.document;
    if(mode==="positive"){
      const second=finiteDiagnostic(await binding.openKnownPortable(bytes(knownBase64)),"bootstrap-live-limit");
      equal(await binding.liveDocumentCount(),1,"single-live-boundary");
      controls.push({name:"second-open-refused",...second,liveDocuments:1});
    }
    const observed=await readKnown(doc);
    const cleaned=await doc.cleanupBootstrap();
    check(cleaned&&cleaned.kind==="closed","actual-owned-cleanup");
    equal(await binding.liveDocumentCount(),0,"no-retained-document");
    const disposed=finiteDiagnostic(await doc.readMetadata(),"disposed-bootstrap");
    if(mode==="positive"){
      const next=await binding.openKnownPortable(bytes(knownBase64));
      check(next&&next.kind==="opened"&&next.document,"sequential-reopen");
      equal(await binding.liveDocumentCount(),1,"sequential-one-live");
      finiteDiagnostic(await doc.readMetadata(),"disposed-bootstrap");
      equal(ok(await next.document.readMetadata(),"reopened-metadata"),observed.meta,"reopened-known-state");
      check((await next.document.cleanupBootstrap()).kind==="closed","reopened-cleanup");
      equal(await binding.liveDocumentCount(),0,"reopened-no-retained-document");
      controls.push({name:"cleanup-reopen-no-old-object-revival",observed:true,liveDocuments:0});
    }
    return {case:mode,wrapperImported,kind:"known-open-read-cleanup",observed,controls,actualDisposed:disposed,liveDocuments:0};
  }finally{URL.revokeObjectURL(url);}
};
