// Real browser fixture only. No mock provider, no optional-symbol discovery.
import {initializeWasmCapabilities} from "./capabilities.mjs";
const bytes=raw=>Uint8Array.from(atob(raw),c=>c.charCodeAt(0));
const sha=async raw=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",raw)),x=>x.toString(16).padStart(2,"0")).join("");
const sameBytes=(a,b)=>a.byteLength===b.byteLength&&a.every((x,i)=>x===b[i]);
const context=c=>c===null?null:{
  stamp:c.stamp,baseRevision:c.baseRevision,revision:c.revision,documentId:c.documentId,
  schemaId:c.schemaId,schemaVersion:c.schemaVersion,validationProfile:c.validationProfile,segmentationProfile:c.segmentationProfile
};
const readContext=r=>r.kind==="ok"?{kind:r.kind,value:context(r.value)}:r;
const frozen=x=>x===null||typeof x!=="object"||Object.isFrozen(x)&&Object.values(x).every(frozen);
function check(ok,label){if(!ok)throw new Error("fixture-"+label);}

window.runWasmCapabilityCase=async config=>{
  const actual=await initializeWasmCapabilities({
    artifactBaseUrl:config.artifactBaseUrl,approvedRecord:config.approved,requirements:config.requirements
  });
  const gotBinding=Object.hasOwn(actual,"binding");
  const observation={kind:actual.kind,bindingPresent:gotBinding,documentOpenCalls:0,cleanup:[]};
  if(actual.kind==="refused"){
    observation.phase=actual.phase;observation.diagnostic=actual.diagnostic;
    // The facade has no binding. Never fabricate a native live-handle query.
    return observation;
  }
  const binding=actual.binding;
  observation.capabilityDeclaration=actual.capabilities;
  observation.deepFrozenDeclaration=frozen(actual.capabilities);
  if(!config.positive){
    observation.unexpectedReady=true;
    observation.cleanup.push({operation:"teardown",result:binding.teardown()});
    return observation;
  }
  const observed={};
  observation.actual=observed;
  let handle;
  try{
    const input=bytes(config.inputBase64);
    observed.initialLive=binding.liveDocumentCount();
    check(observed.initialLive.kind==="ok"&&observed.initialLive.value===0,"initial-live");
    observation.documentOpenCalls++;
    const opened=binding.openKnownPortable(input);observed.openKind=opened.kind;
    if(opened.kind==="opened")handle=opened.handle;
    check(handle!==undefined,"open");
    observed.openLive=binding.liveDocumentCount();
    observed.metadata=binding.readMetadata(handle);
    const held=binding.readContext(handle);observed.context=readContext(held);
    check(held.kind==="ok","context");
    observed.root=binding.readRootId(handle,0);
    check(observed.root.kind==="ok","root");
    const root=observed.root.value;
    observed.type=binding.readBlockType(handle,root);
    observed.childCount=binding.readChildCount(handle,root);
    observed.text=binding.readText(handle,root);
    observed.markCount=binding.readMarkRunCount(handle,root);
    const target={format:"solace.document",formatVersion:1,encoding:"utf8-json"};
    const exp={target};observed.portableExport=exp;
    const start=binding.beginExport(handle,target);
    exp.begin=start.kind==="started"?{kind:start.kind,total:start.total,context:context(start.context)}:start;
    check(start.kind==="started","export-start");
    const chunk=binding.readChunk(start.transfer,0);
    exp.chunk=chunk.kind==="chunk"?{kind:chunk.kind,index:chunk.index,total:chunk.total,end:chunk.end,
      byteLength:chunk.bytes.byteLength,sha256:await sha(chunk.bytes)}:chunk;
    check(chunk.kind==="chunk","export-chunk");
    const complete=binding.completeTransfer(start.transfer);
    exp.complete=complete.kind==="complete"?{kind:complete.kind,total:complete.total,context:context(complete.context),
      completion:complete.completion===null?null:"unexpected-token"}:complete;
    exp.sameBytesAsInput=sameBytes(chunk.bytes,input);
    check(complete.kind==="complete","export-complete");
    const hist={available:actual.capabilities.optionalLocalHistory.state==="available",actualHistoryCalls:0};
    observation.history=hist;
    // Explicit fixture selects the already declared ABI6 history profile;
    // the ABI5 branch never looks at or calls the absent method.
    if(config.explicitHistory){
      check(actual.capabilities.abiRevision===6&&hist.available,"history-profile");
      hist.actualHistoryCalls++;
      const read=binding.readHistoryState(handle,held.value);
      hist.result=read.kind==="history-state"?{kind:read.kind,context:context(read.context),summary:read.summary,
        byteLength:read.byteLength}:read;
    }else check(actual.capabilities.abiRevision===5&&!hist.available,"ordinary-profile");
  }catch(error){
    observation.failure=error instanceof Error&&/^fixture-[a-z-]+$/u.test(error.message)?error.message:"fixture-actual-exception";
  }finally{
    if(handle!==undefined){
      observed.close=binding.close(handle);observation.cleanup.push({operation:"close",result:observed.close});
      // Native live zero is separately observed BEFORE registry teardown.
      observed.closedLive=binding.liveDocumentCount();
    }
    observed.teardown=binding.teardown();observation.cleanup.push({operation:"teardown",result:observed.teardown});
    // After teardown this is the closed facade's count, not another native query.
    observed.finalLive=binding.liveDocumentCount();
  }
  return observation;
};
