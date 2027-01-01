import {expect,test,describe} from "bun:test";
import bank from "../../../tests/fixtures/sdk/binding-capabilities-v1/independent-identity-drift-supplement-v1.json";
import sticky from "../../../tests/fixtures/sdk/binding-capabilities-v1/independent-sticky-restore-supplement-v1.json";
import {negotiateBindingCapabilities} from "../src/binding-capabilities.ts";
import {openNegotiatedSession,readBindingCapabilities} from "../src/session.ts";
import {SDK_SESSION_CONTRACT,SDK_LOCAL_HISTORY_VERSION,attachChanges,readLocalHistory,submitBatch,
  type BindingFactory,type BindingContext,type BindingCommandReply,type BindingOperation,type BindingDelivery,
  type CommandBatch,type CompactDeliveryV1,type ProjectionSnapshot,type ScopedSessionBinding,type LocalHistoryRequest,
  type BindingLocalHistoryReply,type EditingSession,type ChangeStream} from "../src/index.ts";
type Mode="basic"|"history";
type Factory=BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Port=ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Session=EditingSession<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Ledger={open:number;capture:number;invoke:number;subscribe:number;detach:number;release:number;historyControl:number};
const f=bank.fixtures;
const zero=():Ledger=>({open:0,capture:0,invoke:0,subscribe:0,detach:0,release:0,historyControl:0});
const req=(c:BindingContext)=>({kind:"open" as const,documentId:c.documentId,input:null});
const row=(v:unknown)=>v as Record<string,unknown>;
function subset(actual:unknown,expected:unknown):void{
  if(expected===null||typeof expected!=="object"||Array.isArray(expected)){expect(actual).toEqual(expected);return;}
  expect(actual).not.toBeNull();expect(typeof actual).toBe("object");
  for(const key of Object.keys(expected)){expect(Object.hasOwn(actual as object,key)).toBe(true);subset(row(actual)[key],row(expected)[key]);}
}
const report=(id:string,actual:unknown)=>console.log("SDK030_IDENTITY_DRIFT_ACTUAL",JSON.stringify({id,actual}));
function put(o:object,k:string,value:unknown){Object.defineProperty(o,k,{value,enumerable:true,writable:true,configurable:true});}
function setIdentity(port:Port,c:BindingContext){put(port,"identity",structuredClone(c));}
const err=(e:unknown)=>e instanceof Error?{name:e.name,code:row(e).code,
  ...(row(e).phase===undefined?{}:{phase:row(e).phase,diagnostic:row(e).diagnostic})}:null;
async function attempt<T>(work:Promise<T>):Promise<{value:T|null;error:ReturnType<typeof err>} >{
  try{return {value:await work,error:null};}catch(e){return {value:null,error:err(e)};}
}
function makePort(context:BindingContext,mode:Mode="basic"){
  const initial=structuredClone(context),view=structuredClone(f.view) as ProjectionSnapshot,ledger=zero(),receivers:boolean[]=[],releaseIdentities:unknown[]=[];
  const callbacks={onSubscribe:()=>{}};
  let replacementCalls=0,released=false,subscribed=false;
  const originalHistory={version:SDK_LOCAL_HISTORY_VERSION,control(this:unknown,r:LocalHistoryRequest):BindingLocalHistoryReply{
    receivers.push(this===originalHistory);ledger.historyControl++;expect(r).toEqual({context:initial,action:"read"});
    return {kind:"history-state",context:initial,baseRevision:initial.revision,summary:{undoGroups:0,redoGroups:0,logicalBytes:0,
      barrier:null,evictedThrough:null,typingActive:false,undoTop:null,redoTop:null}};
  }};
  const calls:BindingOperation<CommandBatch>[]=[];
  const port:Port={identity:structuredClone(initial),
    capture(){receivers.push(this===port);ledger.capture++;return {context:initial,value:structuredClone(view)};},
    invoke(r){receivers.push(this===port);ledger.invoke++;calls.push(r);
      const expected=bank.positiveNoChangeCapturedInvoke.request.command as CommandBatch;
      expect(r).toEqual({context:initial,command:{...expected,context:initial}});
      return {kind:"no-change",context:initial,baseRevision:initial.revision,changes:{rootListChanged:false,affectedIds:[],records:[],selection:{kind:"unrequested"}}};},
    subscribe(_receive:(notice:BindingDelivery<CompactDeliveryV1>)=>void){
      receivers.push(this===port);expect(subscribed).toBe(false);subscribed=true;ledger.subscribe++;callbacks.onSubscribe();
      return ()=>{expect(subscribed).toBe(true);subscribed=false;ledger.detach++;};
    },
    release(){receivers.push(this===port);expect(released).toBe(false);released=true;ledger.release++;
      // Recording only: retain the actual lexical identity seen by a release
      // callback. This does not close or mutate another simulated authority.
      releaseIdentities.push(structuredClone(port.identity));},
  };
  if(mode==="history")put(port,"localHistory",originalHistory);
  return {initial,view,port,ledger,receivers,calls,callbacks,releaseIdentities,
    replacement:()=>{replacementCalls++;throw Error("replacement invoke entered");},replacementCalls:()=>replacementCalls};
}
function makeFactory(first:ReturnType<typeof makePort>,mode:Mode="basic"){
  let selected=first;
  const factory:Factory={contract:SDK_SESSION_CONTRACT,profile:mode==="basic"?f.basicOffer.profile:f.historyOffer.profile,
    open(request){expect(this).toBe(factory);expect(request).toEqual(req(selected.initial));selected.ledger.open++;return selected.port;}};
  const offered=mode==="basic"?f.basicOffer:f.historyOffer,needs=mode==="basic"?f.basicRequirements:f.historyRequirements;
  const admission=negotiateBindingCapabilities(factory,structuredClone(offered),structuredClone(needs));
  if(admission.kind!=="negotiated")throw Error("fixture preflight refused");
  return {factory,plan:admission.plan,choose:(p:typeof first)=>{selected=p;},
    open:(p:typeof first,cancelled?:()=>boolean)=>{selected=p;return openNegotiatedSession(factory,req(p.initial),admission.plan,cancelled);}};
}
async function disposeTwice(s:Session,prior?:Promise<void>){
  const first=prior??s.dispose(),a=await attempt(first),second=s.dispose(),b=await attempt(second);
  return {error:a.error,sameCleanupOutcomeOnRepeatedDispose:first===second&&JSON.stringify(a.error)===JSON.stringify(b.error)};
}
async function reservation(factory:ReturnType<typeof makeFactory>,mode:Mode="basic"){
  const later=makePort(f.ctxA,mode),result=await attempt(factory.open(later));
  // If an actual erroneous facade is observed, retain the observation. Do
  // not pretend to recover, release, or close an uncertain candidate.
  return {error:result.error,facadeReturned:result.value!==null,ledger:{...later.ledger}};
}
const sameReservation=(r:Awaited<ReturnType<typeof reservation>>)=>r.error?.code==="binding-in-use"&&!r.facadeReturned
  &&r.ledger.open===1&&r.ledger.subscribe===0&&r.ledger.release===0;
function delta(before:Ledger,after:Ledger){return {capture:after.capture-before.capture,invoke:after.invoke-before.invoke,
  historyControl:after.historyControl-before.historyControl,release:after.release-before.release};}
async function ambiguousCase(expected:typeof bank.prepublication[number],verifyReservation=false){
  const B=makePort(f.ctxB),A=makePort(f.ctxA),factory=makeFactory(B),sB=await factory.open(B),b=await attachChanges(sB),bv=b.view,bc=b.context;
  const mutation=expected.mutation;let checks=0;
  if(mutation.at==="subscribe-callback")A.callbacks.onSubscribe=()=>setIdentity(A.port,mutation.identity);
  const result=await attempt(factory.open(A,()=>{checks++;if(mutation.at==="before-subscribe-cancellation"&&checks===2){
    setIdentity(A.port,mutation.identity);return mutation.cancellationReturns===true;}return false;}));
  const Bbefore={...B.ledger},BviewSame=b.view===bv,BcontextSame=b.context===bc,Bstate=sB.state;
  const reserved=verifyReservation?await reservation(factory):null;
  await sB.dispose();await sB.dispose();
  const unknownAownership=result.error?.code==="returned-ownership-uncertain"&&A.ledger.release===0&&result.value===null
    ?"Hold no guessed release, initial A lineage reservation retained":"Observed different result; no fabricated candidate cleanup";
  return {error:result.error,facadeReturned:result.value!==null,A:{...A.ledger},Bbefore,BviewSame,BcontextSame,Bstate,BafterDoubleDispose:{...B.ledger},
    unknownAownership,actualCandidateCaptureAndInvokeCalls:A.ledger.capture+A.ledger.invoke,noSecondPublication:result.value===null,
    candidateReleaseIdentityObserved:A.releaseIdentities,originalReleaseIdentityObserved:B.releaseIdentities,reserved};
}
describe("actual observed identity drift before negotiated owner publication",()=>{
  for(const item of bank.prepublication)test(item.id,async()=>{
    const actual=await ambiguousCase(item);report(item.id,actual);subset(actual,item.expected);
  });
  test(bank.prepublicationReservation.id,async()=>{
    const initial=bank.prepublication[0]!,result=await ambiguousCase(initial,true),reservation=result.reserved;
    const actual={initialError:result.error,initialFacadeReturned:result.facadeReturned,expectedError:reservation?.error,
      newPortLedger:reservation?.ledger,originalBStillReady:result.Bstate==="ready",noGuessedRelease:result.A.release===0&&reservation?.ledger.release===0};
    report(bank.prepublicationReservation.id,actual);
    expect(result.facadeReturned).toBe(false);expect(result.error?.code).toBe("returned-ownership-uncertain");
    subset(actual,{expectedError:bank.prepublicationReservation.expectedError,newPortLedger:bank.prepublicationReservation.newPortLedger,
      originalBStillReady:bank.prepublicationReservation.originalBStillReady,noGuessedRelease:bank.prepublicationReservation.noGuessedRelease});
    expect(reservation&&sameReservation(reservation)).toBe(true);
  });
  test(bank.positiveSameOwnerRevision.id,async()=>{
    const expected=bank.positiveSameOwnerRevision,A=makePort(f.ctxA),factory=makeFactory(A);
    A.callbacks.onSubscribe=()=>setIdentity(A.port,expected.mutation.identity);
    const s=await factory.open(A),queryAtOpen=readBindingCapabilities(s),ledgerAtOpen={...A.ledger},actualOpenContext=s.openContext;
    const stream=await attachChanges(s),afterExplicitCapture={sessionState:s.state,streamState:stream.state,view:stream.view,
      context:stream.context,query:readBindingCapabilities(s),ledger:{...A.ledger}};
    await s.dispose();await s.dispose();
    const actual={facadeReturned:true,queryAtOpen,ledgerAtOpen,actualOpenContext,afterExplicitCapture,
      afterDoubleDispose:{query:readBindingCapabilities(s),ledger:{...A.ledger}}};
    report(expected.id,actual);const {note:_,...wanted}=expected.expected;subset(actual,wanted);
  });
});
describe("observable identity drift at actual negotiated authority and cleanup boundaries",()=>{
  for(const item of bank.postpublication)test(item.id,async()=>{
    const mode=item.mode as Mode,A=makePort(f.ctxA,mode),factory=makeFactory(A,mode),s=await factory.open(A);
    let stream:ChangeStream|null=item.entry==="initial-attach"?null:await attachChanges(s);
    const view=stream?.view??null,context=stream?.context??null;
    setIdentity(A.port,item.identity);
    const beforeEntry={sessionState:s.state,query:readBindingCapabilities(s),ledger:{...A.ledger}};
    let result:unknown,firstDispose:Promise<void>|undefined;
    if(item.entry==="initial-attach"){
      const attached=await attempt(attachChanges(s));stream=attached.value;result=attached.error;
    }else if(item.entry==="checked-command"){
      const request=structuredClone(bank.positiveNoChangeCapturedInvoke.request.command) as CommandBatch;
      result=await submitBatch(s,request,{authorize:()=>true});
    }else if(item.entry==="history-read"){
      result=await readLocalHistory(s,A.initial,{authorize:()=>true});
    }else if(item.entry==="dispose"){firstDispose=s.dispose();result=(await attempt(firstDispose)).error;}
    else throw Error("unknown independent entry");
    const afterEntry={sessionState:s.state,query:readBindingCapabilities(s),ledger:{...A.ledger},
      ...(item.entry==="initial-attach"?{streamReturned:stream!==null,lastAdmittedContext:s.lastAdmittedContext}:
        item.entry==="dispose"?{streamState:stream?.state}:{streamState:stream?.state,heldContext:stream?.context,
          heldView:stream?.view,heldContextSame:stream?.context===context,heldViewSame:stream?.view===view})};
    const actualCallDelta=delta(beforeEntry.ledger,afterEntry.ledger),settled=await disposeTwice(s,firstDispose);
    const newPort=await reservation(factory,mode);
    const afterDispose={state:s.state,...settled,query:readBindingCapabilities(s),ledger:{...A.ledger},releaseClaim:A.ledger.release!==0,
      initialReservationRetained:sameReservation(newPort)};
    const actual={beforeEntry,result,afterEntry,actualCallDelta,afterDispose,releaseIdentityObserved:A.releaseIdentities,reservationActual:newPort};
    report(item.id,actual);subset(actual,item.expected);
  });
});
test("explicit lexical restore after observed negotiated scope drift does not regain ownership",async()=>{
  const A=makePort(sticky.fixture.initial),factory=makeFactory(A),s=await factory.open(A),stream=await attachChanges(s),heldView=stream.view,heldContext=stream.context;
  const ready={sessionState:s.state,query:readBindingCapabilities(s),ledger:{...A.ledger}};
  setIdentity(A.port,sticky.fixture.foreign);const beforeInvoke=A.ledger.invoke;
  const result=await submitBatch(s,structuredClone(sticky.fixture.command) as CommandBatch,{authorize:()=>true});
  const drift={result,sessionState:s.state,query:readBindingCapabilities(s),ledger:{...A.ledger},streamState:stream.state,heldContext:stream.context,
    heldView:stream.view,heldContextSame:stream.context===heldContext,heldViewSame:stream.view===heldView,actualInvokeDelta:A.ledger.invoke-beforeInvoke};
  setIdentity(A.port,sticky.fixture.initial);
  const restored={state:s.state,streamState:stream.state,heldViewAndContextSame:stream.view===heldView&&stream.context===heldContext,
    query:readBindingCapabilities(s),ledger:{...A.ledger}};
  const oldCapture=A.ledger.capture,oldInvoke=A.ledger.invoke,rec=await attempt(stream.recover());
  const recovered={result:rec.error,sessionState:s.state,streamState:stream.state,actualCaptureDelta:A.ledger.capture-oldCapture,
    actualInvokeDelta:A.ledger.invoke-oldInvoke,ledger:{...A.ledger}};
  const cleanup=await disposeTwice(s),newPort=await reservation(factory);
  const disposed={state:s.state,...cleanup,query:readBindingCapabilities(s),ledger:{...A.ledger},releaseClaim:A.ledger.release!==0,initialReservationRetained:sameReservation(newPort)};
  const stages=[ready,drift,restored,recovered,disposed];
  report("sticky-restore",{stages,reservationActual:newPort,releaseIdentityObserved:A.releaseIdentities});
  for(const [i,stage] of sticky.stages.entries())subset(stages[i],stage.expected);
});
test(bank.positiveNoChangeCapturedInvoke.id,async()=>{
  const spec=bank.positiveNoChangeCapturedInvoke,A=makePort(f.ctxA),factory=makeFactory(A),s=await factory.open(A),stream=await attachChanges(s);
  const v=stream.view,c=stream.context;
  put(A.port,"invoke",A.replacement);
  const outcome=await submitBatch(s,structuredClone(spec.request.command) as CommandBatch,{authorize:()=>spec.authorize});
  const actual={outcome,context:stream.context,view:stream.view,contextIdentityUnchanged:stream.context===c,viewIdentityUnchanged:stream.view===v,
    streamState:stream.state,query:readBindingCapabilities(s),actualOriginalReceiver:A.receivers.every(Boolean),replacementCalls:A.replacementCalls(),
    ordinaryAcceptedNoChange:outcome.kind==="no-change",ledger:{...A.ledger},
    noModelMutation:stream.context===c&&stream.view===v&&s.lastAdmittedContext===c};
  await s.dispose();await s.dispose();const completed={...actual,afterDoubleDispose:{query:readBindingCapabilities(s),ledger:{...A.ledger}},calls:A.calls};
  report(spec.id,completed);subset(completed,spec.expected);
});

import reentry from "../../../tests/fixtures/sdk/binding-capabilities-v1/independent-dispose-reentry-supplement-v1.json";
test(reentry.fixture.id,async()=>{
  const ledger=zero(),receivers:boolean[]=[];
  let session:Session|null=null,nested:Promise<void>|undefined,armed=false,firstTrapReentryCount=0,actualIdentityDescriptorReadsAfterArm=0;
  let port:Port;
  const raw:Port={identity:structuredClone(f.ctxA),
    capture(){receivers.push(this===port);ledger.capture++;return {context:f.ctxA,value:structuredClone(f.view) as ProjectionSnapshot};},
    invoke(){ledger.invoke++;throw Error("not authorized");},
    subscribe(){receivers.push(this===port);ledger.subscribe++;return ()=>{ledger.detach++;};},
    release(){receivers.push(this===port);ledger.release++;},
  };
  port=new Proxy(raw,{getOwnPropertyDescriptor(target,key){
    if(armed&&key==="identity"){
      actualIdentityDescriptorReadsAfterArm++;
      if(firstTrapReentryCount===0){firstTrapReentryCount++;nested=session!.dispose();}
    }
    return Reflect.getOwnPropertyDescriptor(target,key);
  }});
  const factory:Factory={contract:SDK_SESSION_CONTRACT,profile:f.basicOffer.profile,open(request){
    expect(this).toBe(factory);expect(request).toEqual(req(f.ctxA));ledger.open++;return port;}};
  const plan=negotiateBindingCapabilities(factory,structuredClone(f.basicOffer),structuredClone(f.basicRequirements));
  if(plan.kind!=="negotiated")throw Error("fixture preflight refused");
  session=await openNegotiatedSession(factory,req(f.ctxA),plan.plan);await attachChanges(session);
  const actualReadyBefore={state:session.state,ledger:{...ledger}};
  subset(actualReadyBefore,reentry.fixture.actualReadyBefore);
  armed=true;const outer=session.dispose();const recordedNested=nested;const later=session.dispose();
  const settled=await Promise.allSettled(recordedNested?[outer,recordedNested,later]:[outer,later]);
  const actual={firstTrapReentryCount,sameActualCleanupPromise:outer===recordedNested,allLaterDisposeCallsSamePromise:outer===later,
    actualIdentityDescriptorReadsAfterArm,actualOriginalReceiver:receivers.every(Boolean),
    afterDoubleAwait:{state:session.state,query:readBindingCapabilities(session),ledger:{...ledger},cleanupResolved:settled.every(x=>x.status==="fulfilled")},
    noAdditionalAuthorityOrGetterCalls:ledger.open===1&&ledger.capture===1&&ledger.invoke===0&&ledger.historyControl===0,
    noRecursiveCleanup:ledger.detach===1&&ledger.release===1};
  report(reentry.fixture.id,actual);subset(actual,reentry.fixture.expected);
});

import entryReentry from "../../../tests/fixtures/sdk/binding-capabilities-v1/independent-entry-disposal-reentry-supplement-v1.json";
describe("trusted observable owner check cannot enter after disposal reentry",()=>{
  for(const item of entryReentry.rows)test(item.id,async()=>{
    const context=structuredClone(entryReentry.fixture.context),ledger=zero(),receivers:boolean[]=[];
    let session:Session|null=null,cleanup:Promise<void>|undefined,armed=false,trapDisposeCalls=0;
    let port:Port;
    const history={version:SDK_LOCAL_HISTORY_VERSION,control(this:unknown,r:LocalHistoryRequest):BindingLocalHistoryReply{
      receivers.push(this===history);ledger.historyControl++;expect(r).toEqual({context,action:"read"});
      return {kind:"history-state",context,baseRevision:context.revision,summary:{undoGroups:0,redoGroups:0,logicalBytes:0,barrier:null,
        evictedThrough:null,typingActive:false,undoTop:null,redoTop:null}};}};
    const raw:Port={identity:structuredClone(context),
      capture(){receivers.push(this===port);ledger.capture++;return {context,value:structuredClone(f.view) as ProjectionSnapshot};},
      invoke(r){receivers.push(this===port);ledger.invoke++;expect(r as unknown).toEqual({context,command:entryReentry.fixture.batch});
        return {kind:"no-change",context,baseRevision:context.revision,changes:{rootListChanged:false,affectedIds:[],records:[],selection:{kind:"unrequested"}}};},
      subscribe(){receivers.push(this===port);ledger.subscribe++;return ()=>{ledger.detach++;};},
      release(){receivers.push(this===port);ledger.release++;},
    };
    if(item.mode==="history")put(raw,"localHistory",history);
    port=new Proxy(raw,{getOwnPropertyDescriptor(target,key){
      if(armed&&key==="identity"&&trapDisposeCalls===0){trapDisposeCalls++;cleanup=session!.dispose();}
      return Reflect.getOwnPropertyDescriptor(target,key);
    }});
    const offered=item.mode==="history"?f.historyOffer:f.basicOffer,needs=item.mode==="history"?f.historyRequirements:f.basicRequirements;
    const factory:Factory={contract:SDK_SESSION_CONTRACT,profile:offered.profile,open(request){
      expect(this).toBe(factory);expect(request).toEqual(req(context));ledger.open++;return port;}};
    const plan=negotiateBindingCapabilities(factory,structuredClone(offered),structuredClone(needs));
    if(plan.kind!=="negotiated")throw Error("fixture preflight refused");
    session=await openNegotiatedSession(factory,req(context),plan.plan);
    const initialAttach=item.id==="scope-read-disposes-before-initial-attach-capture";
    if(!initialAttach)await attachChanges(session);
    const before={...ledger};subset(before,item.beforeLedger);
    armed=true;
    let result:object;
    if(initialAttach){
      const a=await attempt(attachChanges(session));result={attachResult:a.error,streamReturned:a.value!==null};
    }else if(item.mode==="history")result={historyResult:await readLocalHistory(session,context,{authorize:()=>true})};
    else result={commandResult:await submitBatch(session,structuredClone(entryReentry.fixture.batch) as CommandBatch,{authorize:()=>true})};
    const recordedCleanup=cleanup,later=session.dispose();
    const cleanupResult=await attempt(recordedCleanup??later);
    const actual={...result,actualCaptureDelta:ledger.capture-before.capture,actualInvokeDelta:ledger.invoke-before.invoke,
      actualHistoryControlDelta:ledger.historyControl-before.historyControl,trapDisposeCalls,
      actualOriginalReceiver:receivers.every(Boolean),afterCleanup:{state:session.state,query:readBindingCapabilities(session),
        ledger:{...ledger},cleanupResolved:cleanupResult.error===null},laterDisposeSamePromise:recordedCleanup===later};
    report(item.id,actual);subset(actual,item.expected);
  });
});
