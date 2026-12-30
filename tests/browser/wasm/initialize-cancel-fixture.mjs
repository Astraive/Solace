// Test-only single-slot caller ownership policy. The real verified loader
// and real emitted Rust registry are untouched. Cancellation invalidates
// publication, not an in-flight HTTP request or an inferred native state.
import { initializeExchange } from "/dist/solace-bootstrap.mjs";
import { releaseOnce } from "/cleanup.mjs";

const check = (condition, label) => { if (!condition) throw Error("cancel-fixture:" + label); };
const same = (a,b,label) => check(JSON.stringify(a) === JSON.stringify(b),label);
const ok = (r,label) => { check(r.kind === "ok",label); return r.value; };
const closed = (r,label) => { same(r,{kind:"closed"},label); return r; };
const deferred = () => { let resolve; const promise = new Promise(r=>resolve=r); return {promise,resolve}; };
const bytes = text => Uint8Array.from(atob(text), c=>c.charCodeAt(0));
const digest = async data => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",data)),
  b=>b.toString(16).padStart(2,"0")).join("");
const contextValue = ctx => { const {lineage, ...value}=ctx; return value; };
const finite = (r, expected, label) => {
  check(r.kind==="refused",label); const d=r.diagnostic;
  same(Object.keys(d).sort(),Object.keys(expected).sort(),label+"-fields");
  for(const [k,v] of Object.entries(expected))check(d[k]===v,label+"-"+k);
  return r;
};

function readOpened(binding,handle,expected){
  const metadata=ok(binding.readMetadata(handle),"metadata");
  same(metadata,{documentId:expected.documentId,initialRevision:true,rootCount:1},"metadata-value");
  const root=ok(binding.readRootId(handle,0),"root"); check(root===expected.blockId,"root-value");
  const blockType=ok(binding.readBlockType(handle,root),"type");check(blockType===expected.blockType,"type-value");
  check(ok(binding.readChildCount(handle,root),"children")===0,"child-count");
  check(ok(binding.readMarkRunCount(handle,root),"marks")===0,"mark-count");
  const text=ok(binding.readText(handle,root),"text");check(text===expected.text,"text-value");
  const context=ok(binding.readContext(handle),"context");
  for(const [key,value] of Object.entries(expected.freshOpenedContext))check(context[key]===value,"context-"+key);
  check(Object.keys(contextValue(context)).length===Object.keys(expected.freshOpenedContext).length,"context-extent");
  return {metadata,root,blockType,text,context:contextValue(context),lineage:context.lineage};
}
const serialRead = value => {const {lineage,...fields}=value;return fields;};

function owner(approved,reference,inputs,events) {
  let active = null, ordinal = 0, cleanupUncertain = false;
  const event=(a,type,details={})=>events.push({sequence:events.length+1,attempt:a.ordinal,input:a.input,event:type,...details});
  const current=()=>active?.published ? {token:active.token,binding:active.binding,handle:active.handle}:null;
  const live=(a,n,stage)=>{
    const value=ok(a.binding.liveDocumentCount(),"live-"+stage);check(value===n,"live-value-"+stage);
    event(a,stage,{actualNativeLive:value});return value;
  };
  function release(a,cause){
    if(!a.binding)return false;
    try {
      return releaseOnce(a,()=>{
        const binding=a.binding,handle=a.handle;
        if(handle!==null){
          live(a,1,"before-close");
          event(a,"close-ack",{cause,result:closed(binding.close(handle),"close")});
          a.handle=null; live(a,0,"native-live-after-close");
          event(a,"retired-before-teardown",{result:finite(binding.readText(handle,"P1"),
            reference.expected.foreignOrRetiredHandleDiagnostic,"retired-before-teardown")});
        }else live(a,0,"native-live-without-open");
        event(a,"teardown-ack",{cause,result:closed(binding.teardown(),"teardown")});
        event(a,"closed-facade-count",{value:ok(binding.liveDocumentCount(),"closed-count")});
        check(ok(binding.liveDocumentCount(),"closed-count-value")===0,"teardown-count");
        a.binding=null;
        return true;
      });
    }catch(error){
      // A failed release has uncertain ownership; never retry the native
      // close or teardown, never claim success, and refuse another start.
      cleanupUncertain=true;
      throw error;
    }
  }
  function cancel(token){
    if(!active||active.token!==token)return {kind:"not-current"};
    const a=active;
    // Invalidate ownership before synchronous disposal, never retarget a
    // late result to a newer same-lexical document or reuse an attempt.
    active=null;a.published=false;
    event(a,"canceled");
    return {kind:"canceled",cleanup:release(a,"cancel")?"complete":"awaiting-late-result"};
  }
  function start(input,afterOpen){
    check(!cleanupUncertain,"cleanup-uncertain");
    check(active===null,"slot-busy");
    const a={token:Object.freeze(Object.create(null)),ordinal:++ordinal,input,binding:null,handle:null,published:false,releaseStarted:false};
    active=a;event(a,"initialize-start");
    const completion=(async()=>{
      try {
        const received=await initializeExchange({artifactBaseUrl:new URL("/attempt/"+a.ordinal+"/dist/",location.origin).href,
          approvedRecord:approved,requestedFamilies:[...approved.manifest.actualFamilies]});
        check(received.kind==="ready","actual-initialize-ready");
        a.binding=received.binding;event(a,"ready",{actualKind:received.kind});live(a,0,"native-live-after-ready");
        if(active!==a){
          release(a,"late-ready");
          event(a,"late-completion-ignored",{stage:"before-open"});
          return {kind:"canceled"};
        }
        const opened=a.binding.openKnownPortable(inputs[input]);
        check(opened.kind==="opened","actual-open");
        a.handle=opened.handle;
        const observed=readOpened(a.binding,a.handle,reference.fixtures[input].expected);
        event(a,"handle-emitted",{actualKind:opened.kind,read:serialRead(observed)});
        live(a,1,"native-live-after-open");
        if(afterOpen) await afterOpen({binding:a.binding,handle:a.handle,observed});
        if(active!==a){
          // A canceled emitted handle was disposed synchronously by cancel;
          // its delayed host continuation has no ownership or cleanup rights.
          check(a.binding===null&&a.handle===null,"canceled-resource-not-released");
          event(a,"late-completion-ignored",{stage:"after-open"});
          return {kind:"canceled"};
        }
        a.published=true;event(a,"published");
        return {kind:"published"};
      }catch(error){
        if(active===a)active=null;
        if(!a.releaseStarted) release(a,"failure");
        throw error;
      }
    })();
    return {token:a.token,completion};
  }
  return {start,cancel,current};
}

const assertCurrent=(view,current,expected)=>{
  check(view&&current&&view.token===current.token&&view.binding===current.binding&&view.handle===current.handle,"current-owner");
  const read=readOpened(view.binding,view.handle,expected);
  check(ok(view.binding.liveDocumentCount(),"current-live")===1,"current-live-value");
  return read;
};
const eventCount=(events,attempt,kind)=>events.filter(e=>e.attempt===attempt&&e.event===kind).length;
const oneEvent=(events,attempt,kind)=>{
  const rows=events.filter(e=>e.attempt===attempt&&e.event===kind);
  check(rows.length===1,"event-count-"+kind);return rows[0];
};

async function run({mode,approved,reference,encodedInputs}){
  const inputs={};
  for(const [key,raw] of Object.entries(encodedInputs)){
    const b=bytes(raw),row=reference.fixtures[key];
    check(b.byteLength===row.bytes&&await digest(b)===row.sha256,"input-pin");
    inputs[key]=b;
  }
  const events=[], controller=owner(approved,reference,inputs,events);
  const guard=reference.expected.foreignOrRetiredHandleDiagnostic;
  let result;
  if(mode==="cancel-before-handle"){
    const old=controller.start("A");
    const arrived=await fetch("/control/arrived",{cache:"no-store"});
    check(arrived.ok&&await arrived.text()==="arrived","actual-http-gate");
    check(controller.current()===null&&eventCount(events,1,"ready")===0,"not-ready-before-cancel");
    same(controller.cancel(old.token),{kind:"canceled",cleanup:"awaiting-late-result"},"cancel-before");
    check(controller.current()===null,"canceled-slot-empty");
    const fresh=controller.start("C");same(await fresh.completion,{kind:"published"},"fresh-publish");
    const view=controller.current(),before=assertCurrent(view,controller.current(),reference.fixtures.C.expected);
    same(controller.cancel(old.token),{kind:"not-current"},"late-owner-cancel-refused");
    const released=await fetch("/control/release",{cache:"no-store"});
    check(released.ok&&await released.text()==="released","release-http-gate");
    same(await old.completion,{kind:"canceled"},"late-ready-ignored");
    const after=assertCurrent(view,controller.current(),reference.fixtures.C.expected);
    same(serialRead(after),serialRead(before),"fresh-observation-unchanged");
    check(after.lineage===before.lineage,"fresh-lineage-unchanged");
    check(eventCount(events,1,"handle-emitted")===0&&eventCount(events,1,"published")===0&&eventCount(events,1,"close-ack")===0,"canceled-before-no-open");
    const oldReady=oneEvent(events,1,"ready"),freshPublished=oneEvent(events,2,"published");
    check(freshPublished.sequence<oldReady.sequence,"late-ready-after-fresh-publish");
    oneEvent(events,1,"teardown-ack");oneEvent(events,1,"native-live-without-open");
    same(controller.cancel(fresh.token),{kind:"canceled",cleanup:"complete"},"fresh-close");
    result={canceledOpenCount:0,currentTextAfterLateCompletion:after.text,freshBefore:serialRead(before),
      freshAfter:serialRead(after),sameCurrentHandleAndLineage:true,oldCompletion:"canceled",oldPublished:false};
  }else if(mode==="cancel-after-handle"){
    const openedGate=deferred(),continuation=deferred();
    const old=controller.start("B",actual=>{openedGate.resolve(actual);return continuation.promise;});
    // If initialization fails before entering the gate, surface the
    // genuine failure rather than hanging on an unfulfilled test promise.
    const prior=await Promise.race([openedGate.promise,old.completion.then(()=>{throw Error("cancel-fixture:missing-emitted-handle");})]);
    check(controller.current()===null,"emitted-not-published");
    check(ok(prior.binding.liveDocumentCount(),"old-live-before-cancel")===1,"old-live-value");
    same(controller.cancel(old.token),{kind:"canceled",cleanup:"complete"},"cancel-after");
    check(controller.current()===null,"canceled-slot-empty");
    const oldRetired=finite(prior.binding.readText(prior.handle,"P1"),guard,"retired-after-teardown");
    const fresh=controller.start("C");same(await fresh.completion,{kind:"published"},"fresh-publish");
    const view=controller.current(),before=assertCurrent(view,controller.current(),reference.fixtures.C.expected);
    check(prior.binding!==view.binding&&prior.handle!==view.handle&&prior.observed.lineage!==before.lineage,"distinct-actual-authority");
    const foreign=finite(view.binding.readText(prior.handle,"P1"),guard,"foreign-handle");
    same(controller.cancel(old.token),{kind:"not-current"},"late-owner-cancel-refused");
    continuation.resolve();same(await old.completion,{kind:"canceled"},"late-open-ignored");
    const after=assertCurrent(view,controller.current(),reference.fixtures.C.expected);
    same(serialRead(after),serialRead(before),"fresh-observation-unchanged");check(after.lineage===before.lineage,"fresh-lineage-unchanged");
    const retired=oneEvent(events,1,"native-live-after-close"), oldClose=oneEvent(events,1,"close-ack"),
      oldTeardown=oneEvent(events,1,"teardown-ack"),late=oneEvent(events,1,"late-completion-ignored");
    check(oldClose.sequence<retired.sequence&&retired.sequence<oldTeardown.sequence&&
      oldTeardown.sequence<oneEvent(events,2,"published").sequence&&oneEvent(events,2,"published").sequence<late.sequence,"after-handle-order");
    check(eventCount(events,1,"published")===0&&eventCount(events,1,"handle-emitted")===1,"old-handle-not-published");
    same(controller.cancel(fresh.token),{kind:"canceled",cleanup:"complete"},"fresh-close");
    result={canceledOpenCount:1,canceledNativeLiveAfterClose:retired.actualNativeLive,currentTextAfterLateCompletion:after.text,
      canceledEmittedRead:serialRead(prior.observed),freshBefore:serialRead(before),freshAfter:serialRead(after),
      retired:oldRetired,foreign,sameCurrentHandleAndLineage:true,distinctOwnerAuthority:true,oldCompletion:"canceled",oldPublished:false};
  }else if(mode==="fresh-repeat"){
    const previous=[], reads=[];
    for(const input of ["A","B","C"]){
      const attempt=controller.start(input);same(await attempt.completion,{kind:"published"},"repeat-publish");
      const view=controller.current(),observed=assertCurrent(view,controller.current(),reference.fixtures[input].expected);
      for(const prior of previous){
        check(prior.view.handle!==view.handle&&prior.lineage!==observed.lineage&&prior.view.binding!==view.binding,"repeat-distinct-authority");
        finite(view.binding.readText(prior.view.handle,"P1"),guard,"repeat-foreign");
        same(controller.cancel(prior.view.token),{kind:"not-current"},"repeat-stale-cancel");
      }
      reads.push(serialRead(observed));previous.push({view,lineage:observed.lineage});
      same(controller.cancel(attempt.token),{kind:"canceled",cleanup:"complete"},"repeat-close");
      finite(view.binding.readText(view.handle,"P1"),guard,"repeat-retired");
      same(controller.cancel(attempt.token),{kind:"not-current"},"repeat-double-close");
    }
    result={closedAttempts:3,reads,distinctHandlesAndLineages:true};
  }else throw Error("cancel-fixture:unknown-mode");
  check(controller.current()===null,"final-slot-empty");
  const ready=events.filter(e=>e.event==="ready").length,opened=events.filter(e=>e.event==="handle-emitted").length;
  check(events.filter(e=>e.event==="teardown-ack").length===ready,"every-real-binding-torn-down");
  check(events.filter(e=>e.event==="close-ack").length===opened,"every-real-handle-closed");
  return {...result,events,actualReadyBindings:ready,actualOpenedHandles:opened,
    actualCloseAcks:opened,actualTeardownAcks:ready,currentSlotEmpty:true};
}

window.runInitializeCancel = arg => {
  let timer;
  return Promise.race([run(arg),new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error("cancel-fixture:watchdog")),45000);})])
    .finally(()=>clearTimeout(timer));
};
