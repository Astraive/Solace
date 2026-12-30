// Fixed original synthetic source-checkout embedding example, actual ordinary ABI5.
// No alternate reducer, public history, automatic snapshot adoption, or service.
const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
const CHUNK=1048576;
const warning="This walkthrough supports v1; keep the original file. Unsupported version; no new document opened.";
function check(condition,label){if(!condition)throw new Error(label);}
function same(a,b,label){check(JSON.stringify(a)===JSON.stringify(b),label);}
function ok(result,label){check(result.kind==="ok",label);return result.value;}
function bytesEqual(a,b){return a.byteLength===b.byteLength&&a.every((x,i)=>x===b[i]);}
const hex=bytes=>Array.from(bytes,b=>b.toString(16).padStart(2,"0")).join("");
const sha=async bytes=>hex(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)));

async function boundedFetch(url,extent,digest){
  check(Number.isSafeInteger(extent)&&extent>0&&extent<=CHUNK,"bounded-source-extent");
  const response=await fetch(url,{cache:"no-store",credentials:"omit",redirect:"error"});
  check(response.ok&&response.body,"source-unavailable");
  const reader=response.body.getReader(), parts=[];
  let total=0;
  try {
    while(true){
      const part=await reader.read();if(part.done)break;
      total+=part.value.byteLength;
      if(total>extent){await reader.cancel();throw new Error("source-extent");}
      parts.push(part.value);
    }
  }finally{reader.releaseLock();}
  check(total===extent,"source-extent");
  const owned=new Uint8Array(total);let offset=0;
  for(const part of parts){owned.set(part,offset);offset+=part.byteLength;}
  check(await sha(owned)===digest,"source-digest");
  return owned;
}

// The supplied approval is independently selected and byte-verified by the
// local host; do not trust an arbitrary served manifest as an approval.
async function loadExchange(approvedRecord,artifactBaseUrl){
  const manifest=approvedRecord.manifest;
  check(manifest.scope==="wasm007-explicit-exchange-v1"&&manifest.abiRevision===5,"ordinary-profile");
  const wrappers=manifest.artifacts.filter(row=>row.kind==="js-wrapper");
  check(wrappers.length===1&&wrappers[0].path==="solace-bootstrap.mjs","wrapper-role");
  const row=wrappers[0];
  const code=await boundedFetch(new URL(row.path,artifactBaseUrl),row.sizeBytes,row.sha256);
  const blob=URL.createObjectURL(new Blob([code],{type:"text/javascript"}));
  try {
    const module=await import(blob);
    check(typeof module.initializeExchange==="function"&&!("runSealedParityFixture" in module),"ordinary-families");
    const ready=await module.initializeExchange({artifactBaseUrl,approvedRecord,
      requestedFamilies:manifest.actualFamilies.slice()});
    check(ready.kind==="ready","initialize-exchange");
    return ready.binding;
  }finally{URL.revokeObjectURL(blob);}
}

function contextFields(c){
  return {stamp:c.stamp,documentId:c.documentId,schemaId:c.schemaId,schemaVersion:c.schemaVersion,
    validationProfile:c.validationProfile,segmentationProfile:c.segmentationProfile,
    baseRevision:c.baseRevision,revision:c.revision};
}
function sameContext(a,b,label){
  check(a.lineage===b.lineage,label+"-lineage");same(contextFields(a),contextFields(b),label);
}

function exportKnown(b,h,context,totalExpected){
  const begun=b.beginExport(h,target);
  check(begun.kind==="started"&&begun.total===totalExpected&&begun.context,"begin-export");
  sameContext(begun.context,context,"export-source");
  const joined=new Uint8Array(begun.total);let offset=0,index=0;
  while(offset<begun.total){
    const chunk=b.readChunk(begun.transfer,index),n=Math.min(CHUNK,begun.total-offset);
    check(chunk.kind==="chunk"&&chunk.index===index&&chunk.total===begun.total&&
      chunk.bytes instanceof Uint8Array&&chunk.bytes.byteLength===n&&chunk.end===(offset+n===begun.total),"export-chunk");
    joined.set(chunk.bytes,offset);offset+=n;index++;
  }
  const complete=b.completeTransfer(begun.transfer);
  check(complete.kind==="complete"&&complete.completion===null&&complete.total===begun.total,"export-complete");
  sameContext(complete.context,context,"completed-export-source");
  sameContext(ok(b.readContext(h),"export-current"),context,"export-not-mutation");
  return joined; // Actual owned portable bytes; never a SPS1 completion or adoption.
}

function previewKnown(b,retainedBytes){
  const upload=b.beginImport(target,retainedBytes.byteLength);
  check(upload.kind==="started"&&upload.total===retainedBytes.byteLength&&upload.context===null,"begin-import");
  let offset=0,index=0;
  while(offset<retainedBytes.byteLength){
    const n=Math.min(CHUNK,retainedBytes.byteLength-offset);
    const written=ok(b.pushImportChunk(upload.transfer,index,retainedBytes.subarray(offset,offset+n)),"import-chunk");
    offset+=n;index++;
    same(written,{received:offset,total:retainedBytes.byteLength,end:offset===retainedBytes.byteLength},"import-extent");
  }
  const preview=b.previewImport(upload.transfer);
  check(preview.kind==="previewed","import-preview");
  return preview;
}

export async function runPortableExchange({approvedRecord,fixturePins}){
  const definitions=Object.fromEntries(fixturePins.originals.map(row=>[row.label,row]));
  const names={seed:"example.solace.json",command:"insert-nested.bin",
               expected:"expected-edited.solace.json",unsupported:"unsupported-version.solace.json"};
  const values={};
  for(const [label,name] of Object.entries(names)){
    const row=definitions[label];
    values[label]=await boundedFetch(new URL("/example/"+name,location.origin),row.bytes,row.sha256);
  }
  const originalSource=values.seed.slice(),originalUnsupported=values.unsupported.slice();
  const b=await loadExchange(approvedRecord,new URL("/dist/",location.origin).href);
  let tornDown=false;
  try{
    const liveBefore=ok(b.liveDocumentCount(),"initial-live");check(liveBefore===0,"fresh-instance");
    const opened=b.openKnownPortable(values.seed);
    check(opened.kind==="opened","open-known");const original=opened.handle;
    const initial=ok(b.readContext(original),"initial-context");
    check(initial.stamp==="1"&&initial.revision==="0"&&initial.baseRevision==="0","initial-fresh-lineage");
    check(bytesEqual(exportKnown(b,original,initial,750),values.seed),"initial-canonical");
    // Actual typed command consumes the reviewed fixture-only SDP1 frame
    // for this fresh stamp1/base0, not arbitrary host data or a generic builder.
    const result=b.dispatch(original,initial.lineage,values.command);
    check(result.kind==="accepted"&&result.projection==="compact","actual-changed");
    const raw=ok(b.readPatchBytes(result),"actual-raw-patch");
    check(raw.byteLength===fixturePins.expected.compact.bytes&&await sha(raw)===fixturePins.expected.compact.sha256,"actual-scp1");
    const patch=ok(b.readPatch(result),"actual-decoded-patch");
    const editedContext=ok(b.readContext(original),"edited-current");
    check(patch.kind==="changed"&&patch.context===result.context&&
      result.context.lineage===initial.lineage&&result.context.baseRevision==="0"&&
      result.context.revision==="1"&&editedContext.revision==="1"&&
      editedContext.lineage===initial.lineage,"actual-patch-context");
    same(patch.affectedIds,fixturePins.expected.affectedIds,"actual-affected");
    check(patch.rootListChanged===false,"root-order");
    same(patch.records.map(r=>[r.kind,r.id,r.parent,r.index,r.block.type,r.block.text,r.block.markRuns]),
      [["Insert","G3","G1",1,"group","",[]],["Insert","P3","G3",0,"paragraph","solar ink",[]]],"actual-ordered-inserts");
    check(patch.selection.kind==="mapped-caret","actual-caret");same(patch.selection.endpoint,fixturePins.expected.selection,"mapped-caret");
    // No carryPatchContext/adoptSnapshot: there is no staged/installed renderer here.
    const edited=exportKnown(b,original,editedContext,920);
    check(bytesEqual(edited,values.expected),"canonical-export");
    const beforeAccept=ok(b.liveDocumentCount(),"before-preview");
    const assessment=previewKnown(b,edited);
    const known=assessment.summary;
    check(known.outcome==="validated-compatible"&&known.coverage==="complete"&&
      known.sourceByteLength===edited.byteLength&&known.digestStatus==="not-computed"&&
      known.findingCount===0&&known.diagnostic===null&&known.reportLimit===null&&
      known.identity?.format==="solace.document"&&known.identity.formatVersion===1&&
      known.identity.encoding==="utf8-json"&&known.identity.schemaId==="solace.review-core"&&
      known.identity.schemaVersion===1&&known.identity.validationProfile==="core-validation-v1"&&
      known.identity.segmentationProfile==="uax29-17.0.0-default-egc"&&known.identity.requiredFeatures===0&&known.identity.optionalFeatures===0&&
      known.hostAdmission==="known-pending"&&assessment.pending!==null,"known-preview");
    check(ok(b.liveDocumentCount(),"preview-no-admission")===beforeAccept&&beforeAccept===1,"preview-not-open");
    // Explicit host decision, accepting only the actual retained pending token.
    const accepted=b.acceptImport(assessment.pending);
    check(accepted.kind==="opened","explicit-accept");const fresh=accepted.handle;
    const freshContext=ok(b.readContext(fresh),"fresh-import-context");
    check(freshContext.stamp==="2"&&freshContext.revision==="0"&&freshContext.baseRevision==="0"&&
      freshContext.documentId===editedContext.documentId&&freshContext.lineage!==editedContext.lineage,"fresh-distinct-lineage");
    const reimported=exportKnown(b,fresh,freshContext,920);
    check(bytesEqual(reimported,edited),"fresh-reexport");
    const liveBeforeRefusal=ok(b.liveDocumentCount(),"before-refusal");check(liveBeforeRefusal===2,"independent-live");
    const unsupported=previewKnown(b,values.unsupported);const bad=unsupported.summary;
    same({...bad.diagnostic},{code:"portable-rejected",...fixturePins.expected.unsupported.diagnostic},"unsupported-diagnostic");
    check(bad.outcome==="rejected-unsupported"&&bad.coverage==="partial"&&
      bad.sourceByteLength===426&&bad.digestStatus==="not-computed"&&bad.findingCount===1&&
      bad.identity===null&&bad.reportLimit===null&&bad.hostAdmission==="not-admitted"&&
      unsupported.pending===null,"unsupported-preview");
    // No accept/open for the bad source. Re-read actual both prior owners.
    const liveAfterRefusal=ok(b.liveDocumentCount(),"after-refusal");
    check(liveAfterRefusal===liveBeforeRefusal,"refusal-no-admission");
    sameContext(ok(b.readContext(original),"original-retained"),editedContext,"original-unchanged");
    sameContext(ok(b.readContext(fresh),"fresh-retained"),freshContext,"fresh-unchanged");
    const originalRetained=bytesEqual(exportKnown(b,original,editedContext,920),edited);
    const freshRetained=bytesEqual(exportKnown(b,fresh,freshContext,920),reimported);
    const sourcePreserved=bytesEqual(values.seed,originalSource);
    const unsupportedPreserved=bytesEqual(values.unsupported,originalUnsupported);
    check(originalRetained&&freshRetained&&sourcePreserved&&unsupportedPreserved,"preservation");
    check(b.close(fresh).kind==="closed","close-fresh");
    const afterCloseFresh=ok(b.liveDocumentCount(),"remaining-owner");check(afterCloseFresh===1,"remaining-one");
    check(b.close(original).kind==="closed"&&b.teardown().kind==="closed","close-and-teardown");tornDown=true;
    const afterTeardown=ok(b.liveDocumentCount(),"teardown-count");check(afterTeardown===0,"teardown-zero");
    return {initial:contextFields(initial),edited:contextFields(editedContext),fresh:contextFields(freshContext),
      distinctFreshLineage:freshContext.lineage!==editedContext.lineage,actualOrderedInserts:patch.records,
      affectedIds:patch.affectedIds,rootListChanged:patch.rootListChanged,caret:patch.selection.endpoint,
      patchHex:hex(raw),editedHex:hex(edited),reimportedHex:hex(reimported),
      knownPreview:known,unsupported:bad,unsupportedPending:unsupported.pending,
      sourcePreserved,unsupportedPreserved,originalRetained,freshRetained,
      liveBefore,beforeAccept,liveBeforeRefusal,liveAfterRefusal,afterCloseFresh,afterTeardown,warning};
  }finally{
    // Idempotent cleanup also covers an interrupted example, no host state adoption.
    if(!tornDown)b.teardown();
  }
}
