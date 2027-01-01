// Independent finite recording, not an engine, ABI or browser qualification.
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import * as sdk from "solace-sdk";

assert.equal(sdk.SDK_LOCAL_HISTORY_VERSION,"sdk-local-history-v1");
assert.equal(typeof globalThis.document,"undefined");
assert.equal(typeof globalThis.window,"undefined");
assert.equal(fileURLToPath(import.meta.resolve("solace-sdk")),
  join(process.cwd(),"node_modules/solace-sdk/dist/index.js"));
for(const name of ["runCheckedHistoryOperation","readHistorySelection","readHistoryDiagnostic"])
  assert.equal(Object.hasOwn(sdk,name),false);
const raw=readFileSync(new URL("./history-independent.json",import.meta.url));
assert.equal(raw.length,24812);
assert.equal(createHash("sha256").update(raw).digest("hex"),"2dd9b4778669d721a697f880c0f04263f24463b65de8455714136ca88a7cb095");
const {fixture}=JSON.parse(raw.toString("utf8"));
const [seed,edited,undone,redone]=fixture.revisions;
const ctx=revision=>({documentId:fixture.documentId,lineageId:fixture.lineageId,revision});
const caret=offset=>({kind:"mapped-caret",endpoint:{blockId:"P",utf8Byte:offset,utf16CodeUnit:offset,
  graphemeOrdinal:offset,affinity:"after",adjusted:false,lastMechanicalByte:offset}});

let oldControls=0,oldCaptures=0,oldDetach=0,oldRelease=0;
const oldCtx={...ctx(seed),lineageId:"packed-history-legacy"};
const old=await sdk.openSession({contract:sdk.SDK_SESSION_CONTRACT,profile:"packed-legacy-recording-v1",
  open(){return {
    identity:oldCtx,
    capture(){oldCaptures++;return {context:oldCtx,value:structuredClone(fixture.views[seed])};},
    invoke(){oldControls++;throw Error("legacy owner received an unsupported operation");},
    subscribe(){return ()=>{oldDetach++;};},release(){oldRelease++;},
  };}},
  {kind:"open",documentId:fixture.documentId,input:null});
const oldStream=await sdk.attachChanges(old);
const oldResults=[await sdk.readLocalHistory(old,oldCtx),await sdk.replayLocalHistory(old,oldCtx,"undo"),
  await sdk.endLocalTypingRun(old,oldCtx)];
assert.deepEqual(oldResults,fixture.legacy.expected);
const oldSupported=oldResults.some(row=>row.kind!=="host-refused"||row.reason!=="history-unavailable");
assert.equal(oldStream.state,"ready");
const oldDone=old.dispose();assert.equal(old.dispose(),oldDone);await oldDone;
assert.equal(oldStream.state,"disposed");
assert.deepEqual([oldCaptures,oldControls,oldDetach,oldRelease],[1,0,1,1]);

let revision=seed,captures=0,ordinaryInvokes=0,detach=0,release=0,opens=0,listener;
const controls=[],events=[],trace=[];
const summary=()=>revision===seed?fixture.summaries.empty:revision===undone?fixture.summaries.redo:fixture.summaries.undo;
const capability={
  version:sdk.SDK_LOCAL_HISTORY_VERSION,
  control(request){
    assert.equal(this,capability);
    assert(Object.isFrozen(request));assert(Object.isFrozen(request.context));
    assert.deepEqual(request.context,ctx(revision));
    controls.push(structuredClone(request));
    const baseRevision=revision;
    if(request.action==="read")return {kind:"history-state",context:ctx(revision),baseRevision,summary:structuredClone(summary())};
    if(request.action==="end-typing-run")return {kind:"typing-run-ended",context:ctx(revision),baseRevision,summary:structuredClone(summary())};
    const direction=request.action;
    assert(direction==="undo"||direction==="redo");
    if((direction==="undo"&&revision===edited)||(direction==="redo"&&revision===undone)){
      revision=direction==="undo"?undone:redone;
      return {kind:"restored",direction,context:ctx(revision),baseRevision,projection:"snapshot-required",
        summary:structuredClone(summary()),selection:caret(direction==="undo"?5:6),
        replay:{transactionCount:1,recordCount:1,rootTouched:false}};
    }
    assert(direction==="undo"?summary().undoGroups===0:summary().redoGroups===0);
    return {kind:"empty-history",direction,context:ctx(revision),baseRevision,summary:structuredClone(summary())};
  },
};
const factory={contract:sdk.SDK_SESSION_CONTRACT,profile:"packed-local-history-recording-v1",open(request){
  opens++;assert.equal(request.documentId,fixture.documentId);assert.equal(opens,1);
  return {identity:ctx(seed),localHistory:capability,
    capture(){captures++;return {context:ctx(revision),value:structuredClone(fixture.views[revision])};},
    invoke(request){
      ordinaryInvokes++;assert.equal(ordinaryInvokes,1);assert.deepEqual(request.context,ctx(seed));
      assert.deepEqual(request.command,fixture.ordinaryBatch);revision=edited;
      return structuredClone(fixture.ordinaryChangedReply);
    },
    subscribe(fn){assert.equal(listener,undefined);listener=fn;return ()=>{detach++;listener=undefined;};},
    release(){release++;},
  };
}};
const session=await sdk.openSession(factory,{kind:"open",documentId:fixture.documentId,input:null});
const stream=await sdk.attachChanges(session);
stream.subscribe(event=>{
  if(event.kind==="snapshot")events.push({kind:event.kind,revision:event.context.revision});
  else if(event.kind==="delta")events.push({kind:event.kind,revision:event.context.revision,baseRevision:event.baseRevision});
  else events.push({kind:event.kind,heldRevision:event.heldContext?.revision??null,reason:event.reason});
});
const ledger=()=>({captures,ordinaryInvokes,historyControls:controls.length,
  snapshotNotifications:events.filter(x=>x.kind==="snapshot").length,
  deltaNotifications:events.filter(x=>x.kind==="delta").length,
  gapNotifications:events.filter(x=>x.kind==="resnapshot-required").length,detach,release});
const observe=(id,outcome)=>{
  const row={id,kind:outcome.kind,authorityRevision:revision,heldRevision:stream.context?.revision??null,
    streamState:stream.state,text:stream.view?.blocks[0]?.text??null};
  for(const key of ["direction","summary","selection","replay","projection","reason"])
    if(Object.hasOwn(outcome,key))row[key]=outcome[key];
  if(outcome.kind==="changed")row.selection=outcome.changes.selection;
  if(outcome.kind!=="host-refused"&&Object.hasOwn(outcome,"context")){
    assert.deepEqual(outcome.context,ctx(revision));
    assert(typeof outcome.baseRevision==="string");
  }
  row.counts=ledger();trace.push(row);
};
assert.deepEqual(stream.view,fixture.views[seed]);observe("open-capture",{kind:"snapshot"});
observe("read-empty",await sdk.readLocalHistory(session,ctx(seed)));
observe("empty-undo",await sdk.replayLocalHistory(session,ctx(seed),"undo"));
observe("empty-redo",await sdk.replayLocalHistory(session,ctx(seed),"redo"));
observe("edit",await sdk.submitBatch(session,fixture.ordinaryBatch));
assert.deepEqual(stream.view,fixture.views[edited]);assert.equal(captures,1);
observe("read-edited",await sdk.readLocalHistory(session,ctx(edited)));
const oldB=stream.view,heldB=stream.context;
const undoResult=await sdk.replayLocalHistory(session,ctx(edited),"undo");
assert.equal(undoResult.baseRevision,edited);
assert.equal(stream.view,oldB);assert.equal(stream.context,heldB);
observe("undo",undoResult);
const beforeHeld=controls.length;
const heldRefusal=await sdk.readLocalHistory(session,fixture.heldGate.context);
assert.deepEqual(heldRefusal,fixture.heldGate.expected);assert.equal(controls.length,beforeHeld);
observe("held-gate",heldRefusal);
await stream.recover();assert.deepEqual(stream.view,fixture.views[undone]);observe("recover-undo",{kind:"snapshot"});
observe("read-restored-original",await sdk.readLocalHistory(session,ctx(undone)));
const oldA=stream.view,heldA=stream.context;
const redoResult=await sdk.replayLocalHistory(session,ctx(undone),"redo");
assert.equal(redoResult.baseRevision,undone);
assert.equal(stream.view,oldA);assert.equal(stream.context,heldA);observe("redo",redoResult);
await stream.recover();assert.deepEqual(stream.view,fixture.views[redone]);observe("recover-redo",{kind:"snapshot"});
observe("read-restored-edited",await sdk.readLocalHistory(session,ctx(redone)));
observe("boundary",await sdk.endLocalTypingRun(session,ctx(redone)));
observe("empty-redo-final",await sdk.replayLocalHistory(session,ctx(redone),"redo"));
const done=session.dispose();assert.equal(session.dispose(),done);await done;
assert.deepEqual([opens,captures,ordinaryInvokes,controls.length,detach,release],[1,3,1,10,1,1]);
observe("dispose",{kind:"disposed"});
let privateSubpathRefused=false;
try{await import("solace-sdk/history");}catch{privateSubpathRefused=true;}
assert(privateSubpathRefused);
const observation={schema:"solace.sdk-private-local-history-installed-observation-v1",oldSupported,oldControls,
  trace,events,controls,ledger:ledger(),privateSubpathRefused};
console.log(JSON.stringify({...observation,runtime:process.versions.bun?"bun":"node"}));
