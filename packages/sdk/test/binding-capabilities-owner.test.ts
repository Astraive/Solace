import {expect,test,describe} from "bun:test";
import bank from "../../../tests/fixtures/sdk/binding-capabilities-v1/independent-current-owner-v1.json";
import {negotiateBindingCapabilities,matchNegotiatedFactory,type DeclaredBindingPlan} from "../src/binding-capabilities.ts";
import * as owner from "../src/session.ts";
import {SDK_SESSION_CONTRACT,SDK_LOCAL_HISTORY_VERSION,openSession,attachChanges,readLocalHistory,
  type BindingContext,type BindingFactory,type BindingCommandReply,type BindingOperation,type BindingDelivery,
  type CommandBatch,type CompactDeliveryV1,type ProjectionSnapshot,type ScopedSessionBinding,type LocalHistoryRequest,
  type BindingLocalHistoryReply,type EditingSession,type SessionOpenRequest} from "../src/index.ts";
type Mode="basic"|"history";
type Factory=BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Port=ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Session=EditingSession<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Ledger={open:number;capture:number;invoke:number;subscribe:number;detach:number;release:number;historyControl:number};
type Row=Record<string,unknown>;
const lifecycle=owner as unknown as {
  openNegotiatedSession:(factory:Factory,request:SessionOpenRequest<null>,plan:DeclaredBindingPlan,cancelled?:()=>boolean)=>Promise<Session>;
  readBindingCapabilities:(session:unknown)=>unknown;
};
const open=(factory:Factory,request:SessionOpenRequest<null>,plan:unknown,cancelled?:()=>boolean)=>
  lifecycle.openNegotiatedSession(factory,request,plan as DeclaredBindingPlan,cancelled);
const query=(s:unknown)=>lifecycle.readBindingCapabilities(s);
const zero=():Ledger=>({open:0,capture:0,invoke:0,subscribe:0,detach:0,release:0,historyControl:0});
const own=(v:object,key:string)=>Object.prototype.hasOwnProperty.call(v,key);
const freezeData=(x:unknown):boolean=>!x||typeof x!=="object"||(Object.isFrozen(x)&&Object.values(x).every(freezeData));
const row=(x:unknown)=>x as Row;
function subset(actual:unknown,expected:unknown):void {
  if(expected===null||typeof expected!=="object"||Array.isArray(expected)){expect(actual).toEqual(expected);return;}
  expect(actual).not.toBeNull();expect(typeof actual).toBe("object");
  for(const k of Object.keys(expected)){expect(own(actual as object,k)).toBe(true);subset(row(actual)[k],row(expected)[k]);}
}
function set(target:object,key:string,value:unknown):void {
  Object.defineProperty(target,key,{value,configurable:true,enumerable:true,writable:true});
}
function accessor(target:object,key:string,trap:()=>never):void {
  Object.defineProperty(target,key,{get:trap,configurable:true,enumerable:true});
}
const f=bank.fixtures;
function makePort(mode:Mode,actualHistory=mode==="history"){
  const context:BindingContext=structuredClone(f.contexts[mode]);
  const snapshot:ProjectionSnapshot={rootChildIds:[f.baselineValue.blockId],blocks:[{
    id:f.baselineValue.blockId,type:"paragraph",headingLevel:0,text:f.baselineValue.text,markRuns:[],properties:[],childIds:[],
  }]};
  const ledger=zero(),receivers:boolean[]=[];
  const controls={subscribe:()=>{},releaseThrows:false};
  let subscribed=false,released=false,portGetterCalls=0,replacementCalls=0;
  const cap={version:SDK_LOCAL_HISTORY_VERSION,control(this:unknown,r:LocalHistoryRequest):BindingLocalHistoryReply{
    receivers.push(this===cap);ledger.historyControl++;expect(r).toEqual({context,action:"read"});
    return {kind:"history-state",context,baseRevision:context.revision,summary:structuredClone(f.emptySummary)};
  }};
  const port:Port={
    identity:context,
    capture(){receivers.push(this===port);ledger.capture++;expect(released).toBe(false);return {context,value:structuredClone(snapshot)};},
    invoke(_request:BindingOperation<CommandBatch>):BindingCommandReply{
      receivers.push(this===port);ledger.invoke++;throw Error("no edit authorized in owner fixture");},
    subscribe(_deliver:(event:BindingDelivery<CompactDeliveryV1>)=>void){
      receivers.push(this===port);ledger.subscribe++;expect(subscribed).toBe(false);subscribed=true;controls.subscribe();
      return ()=>{expect(subscribed).toBe(true);subscribed=false;ledger.detach++;};
    },
    release(){receivers.push(this===port);expect(released).toBe(false);released=true;ledger.release++;if(controls.releaseThrows)throw Error("recorded release failure");},
  };
  if(actualHistory)set(port,"localHistory",cap);
  return {port,cap,context,snapshot,ledger,receivers,controls,
    getter:()=>{portGetterCalls++;throw Error("returned accessor must not run");},
    getterCalls:()=>portGetterCalls,
    replacement:()=>{replacementCalls++;throw Error("replacement must not enter");},replacementCalls:()=>replacementCalls};
}
function make(mode:Mode,actualHistory=mode==="history"){
  const first=makePort(mode,actualHistory);
  let chosen=first,wait:Promise<Port>|null=null,factoryGetterCalls=0;
  const factory:Factory={contract:SDK_SESSION_CONTRACT,profile:mode==="basic"?f.basicOffer.profile:f.historyOffer.profile,
    open(request){expect(this).toBe(factory);expect(request).toEqual({kind:"open",documentId:chosen.context.documentId,input:null});
      chosen.ledger.open++;return wait??chosen.port;}};
  return {...first,factory,choose:(next:typeof first)=>{chosen=next;},defer:(p:Promise<Port>)=>{wait=p;},
    factoryGetter:()=>{factoryGetterCalls++;throw Error("factory accessor must not run");},
    factoryGetterCalls:()=>factoryGetterCalls};
}
function negotiate(real:ReturnType<typeof make>,mode:Mode){
  const result=negotiateBindingCapabilities(real.factory,structuredClone(mode==="basic"?f.basicOffer:f.historyOffer),
    structuredClone(mode==="basic"?f.basicRequirements:f.historyRequirements));
  expect(result.kind).toBe("negotiated");
  if(result.kind!=="negotiated")throw Error("fixture plan refused");
  return result.plan;
}
const request=(context:BindingContext):SessionOpenRequest<null>=>({kind:"open",documentId:context.documentId,input:null});
function readRequest(context:BindingContext){
  let reads=0;const input={get kind(){reads++;return "open" as const;},get documentId(){reads++;return context.documentId;},get input(){reads++;return null;}};
  return {input,reads:()=>reads};
}
const diagnostic=(e:unknown):object=>{
  expect(e).toBeInstanceOf(Error);const data=e as Error & {code?:unknown;phase?:unknown;diagnostic?:unknown};
  return {name:data.name,code:data.code,...(data.phase===undefined?{}:{phase:data.phase,diagnostic:data.diagnostic})};
};
async function refused(p:Promise<Session>){
  let facade:Session|undefined;let error:unknown;
  try{facade=await p;}catch(e){error=e;}
  if(facade){await facade.dispose();throw Error("unexpected facade publication");}
  expect(error).toBeDefined();return {expectedError:diagnostic(error),facadeReturned:facade!==undefined};
}
const observed:{positive:unknown[];legacy:unknown[];queries:unknown[];pre:unknown[];post:unknown[];ambiguous:unknown[];stable:unknown[]}={
  positive:[],legacy:[],queries:[],pre:[],post:[],ambiguous:[],stable:[],
};
test("integrated capability entry uses real owning lifecycle",()=>{
  expect(typeof lifecycle.openNegotiatedSession).toBe("function");
  expect(typeof lifecycle.readBindingCapabilities).toBe("function");
});
describe("current negotiated owner and observed query",()=>{
  for(const expected of bank.positive)test(expected.id,async()=>{
    const mode=expected.offer==="historyOffer"?"history":"basic",real=make(mode),plan=negotiate(real,mode);
    const afterPlan={ledger:{...real.ledger},planOwnerMatches:matchNegotiatedFactory(plan,real.factory).kind==="matched"};
    expect(afterPlan).toEqual(expected.expectedAfterPlan);
    const session=await open(real.factory,request(real.context),plan),openQuery=query(session);
    expect(freezeData(openQuery)).toBe(true);expect(row(openQuery).declaration).not.toBe(plan);
    const afterOpen={state:session.state,readCapabilities:openQuery,ledger:{...real.ledger},noHistoryProbe:real.ledger.historyControl===0};
    subset(afterOpen,expected.expectedOpen);
    const stream=await attachChanges(session),view=stream.view,context=stream.context;
    const afterAttach={state:session.state,view,context,readCapabilities:query(session),ledger:{...real.ledger}};
    subset(afterAttach,expected.expectedAfterAttach);
    const result=await readLocalHistory(session,real.context);
    const afterRead={history:result,readCapabilities:query(session),sameViewContext:stream.view===view&&stream.context===context,ledger:{...real.ledger}};
    subset(afterRead,expected.expectedAfterRead);
    await session.dispose();await session.dispose();
    const afterDispose={state:session.state,query:query(session),ledger:{...real.ledger}};
    subset(afterDispose,expected.expectedAfterDoubleDispose);expect(real.receivers.every(Boolean)).toBe(true);
    observed.positive.push({id:expected.id,afterPlan,afterOpen,afterAttach,afterRead,afterDispose,actualOriginalReceiver:real.receivers.every(Boolean)});
  });
});
test(bank.legacy.id,async()=>{
  const real=make("basic"),s=await openSession(real.factory,request(real.context));
  const expected=bank.legacy,afterOpen={query:query(s),ledger:{...real.ledger}};
  subset(afterOpen,expected.expectedOpen);await attachChanges(s);
  const afterReady={query:query(s),ledger:{...real.ledger},actualOptionalResult:await readLocalHistory(s,real.context)};
  subset(afterReady,expected.expectedReady);await s.dispose();await s.dispose();
  const afterDispose={query:query(s),ledger:{...real.ledger}};subset(afterDispose,expected.expectedDisposed);
  observed.legacy.push({id:expected.id,afterOpen,afterReady,afterDispose});
});
describe("query cannot create capability or call host",()=>{
  test(bank.queryControls[0]!.id,()=>{
    let getterCalls=0;const fake={get state(){getterCalls++;throw Error("foreign getter");}};
    const expected=bank.queryControls[0]!,real=make("basic"),actual={id:expected.id,expected:query(fake),ledger:{...real.ledger},getterCalls};
    subset(actual,expected);observed.queries.push(actual);
  });
  test(bank.queryControls[1]!.id,async()=>{
    const old=make("basic"),plan=negotiate(old,"basic"),s=await open(old.factory,request(old.context),plan);
    const copy=structuredClone(row(query(s)).declaration);const fresh=make("basic"),expected=bank.queryControls[1]!;
    const rejected=await refused(open(fresh.factory,request(fresh.context),copy));
    const actual={id:expected.id,expectedOpenError:rejected.expectedError,ledger:{...fresh.ledger}};subset(actual,expected);
    expect(freezeData(query(s))).toBe(true);await s.dispose();observed.queries.push(actual);
  });
  test(bank.queryControls[2]!.id,async()=>{
    const real=make("history"),s=await open(real.factory,request(real.context),negotiate(real,"history"));
    const before={...real.ledger},q=query(s),again=query(s);
    expect(again).toEqual(q);expect(real.ledger).toEqual(before);expect(real.ledger.historyControl).toBe(0);
    observed.queries.push({id:bank.queryControls[2]!.id,identical:true,before,after:{...real.ledger},query:q});await s.dispose();
  });
});
describe("declared mismatch is refused without allocation or request access",()=>{
  for(const expected of bank.preAllocationRefusals)test(expected.id,async()=>{
    const real=make("basic"),genuine=negotiate(real,"basic"),input=readRequest(real.context);
    let plan:unknown=genuine,factory=real.factory,planGetterCalls=0,cancellationCalls=0;
    let cancel=()=>false;
    switch(expected.id){
      case "plain-forged-plan":plan={};break;
      case "cloned-genuine-plan":plan=structuredClone(plan);break;
      case "getter-plan":plan={get declaredOnly(){planGetterCalls++;throw Error("plan trap");}};break;
      case "foreign-original-factory":factory={...factory};break;
      case "factory-profile-replaced":set(factory,"profile","different.profile");break;
      case "factory-contract-replaced":set(factory,"contract","sdk-session-v2");break;
      case "factory-open-replaced":set(factory,"open",real.replacement);break;
      case "factory-open-accessor":accessor(factory,"open",real.factoryGetter);break;
      case "cancel-probe-mutation":cancel=()=>{cancellationCalls++;set(factory,"open",real.replacement);return false;};break;
      case "cancelled-before-allocation":cancel=()=>true;break;
      default:throw Error("unknown independent preallocation contrast");
    }
    const outcome=await refused(open(factory,input.input,plan,cancel));
    const {condition:_,...wanted}=expected;
    const actual={id:expected.id,...outcome,ledger:{...real.ledger},requestGetterCalls:input.reads(),planGetterCalls,
      factoryGetterCalls:real.factoryGetterCalls(),cancellationCalls};
    subset(actual,wanted);expect(real.replacementCalls()).toBe(0);observed.pre.push(actual);
  });
});
describe("returned authority mismatch before facade or mutation",()=>{
  for(const expected of bank.postAllocationRefusals)test(expected.id,async()=>{
    const mode:Mode=["declared-history-actual-absent","malformed-actual-history-version","malformed-actual-history-control","actual-history-accessor",
      "returned-optional-drift-before-publication"].includes(expected.id)?"history":"basic";
    const real=make(mode,expected.id==="declared-history-actual-absent"?false:expected.id==="declared-nohistory-actual-present"?true:mode==="history");
    const plan=negotiate(real,mode);let settle:((p:Port)=>void)|null=null;let cancel=()=>false,calls=0;
    switch(expected.id){
      case "deferred-factory-drift":real.defer(new Promise<Port>(resolve=>{settle=resolve;}));break;
      case "noncallable-capture":set(real.port,"capture",null);break;
      case "noncallable-invoke":set(real.port,"invoke",null);break;
      case "noncallable-subscribe":set(real.port,"subscribe",null);break;
      case "accessor-capture":accessor(real.port,"capture",real.getter);break;
      case "missing-release":set(real.port,"release",null);break;
      case "accessor-release":accessor(real.port,"release",real.getter);break;
      case "declared-history-actual-absent":case "declared-nohistory-actual-present":break;
      case "malformed-actual-history-version":set(real.cap,"version","sdk-local-history-v2");break;
      case "malformed-actual-history-control":set(real.cap,"control",null);break;
      case "actual-history-accessor":accessor(real.port,"localHistory",real.getter);break;
      case "identity-unknown":set(real.port,"identity",{documentId:real.context.documentId,lineageId:"",revision:"r0"});break;
      case "wrong-document-valid-owner":set(real.port,"identity",{...real.context,documentId:"other-document"});break;
      case "cancelled-after-allocation":cancel=()=>++calls>1;break;
      case "factory-drift-during-subscribe":real.controls.subscribe=()=>set(real.factory,"open",real.replacement);break;
      case "returned-method-drift-during-subscribe":real.controls.subscribe=()=>set(real.port,"capture",real.replacement);break;
      case "returned-optional-drift-before-publication":real.controls.subscribe=()=>set(real.cap,"control",real.replacement);break;
      case "cancelled-during-subscribe":cancel=()=>++calls>2;break;
      case "actual-release-throws":set(real.port,"invoke",null);real.controls.releaseThrows=true;break;
      default:throw Error("unknown independent returned contrast");
    }
    const attempt=open(real.factory,request(real.context),plan,cancel);
    if(settle){expect(real.ledger.open).toBe(1);set(real.factory,"open",real.replacement);(settle as (p:Port)=>void)(real.port);}
    const outcome=await refused(attempt);await Promise.resolve();
    const {condition:_,...wanted}=expected;
    const actual={id:expected.id,...outcome,ledger:{...real.ledger},portGetterCalls:real.getterCalls(),
      ...(expected.id==="missing-release"?{cleanupQualification:"Hold no guessed release"}:
        expected.id==="accessor-release"?{cleanupQualification:"Hold"}:
        expected.id==="identity-unknown"?{cleanupQualification:"Hold no guessed close; original factory owns diagnostic/recovery"}:
        expected.id==="actual-release-throws"?{cleanupQualification:"Hold ownership outcome",noRetry:real.ledger.release===1}:{})};
    subset(actual,wanted);expect(real.replacementCalls()).toBe(0);expect(real.receivers.every(Boolean)).toBe(true);observed.post.push(actual);
  });
});
describe("one existing owner; duplicate/ambiguous port never guessed closed",()=>{
  test(bank.ambiguousOwnerControls[0]!.id,async()=>{
    const expected=bank.ambiguousOwnerControls[0]!,real=make("basic"),plan=negotiate(real,"basic");
    const s=await open(real.factory,request(real.context),plan),stream=await attachChanges(s),view=stream.view,context=stream.context;
    const rejected=await refused(open(real.factory,request(real.context),plan));
    const before={...real.ledger},same=stream.view===view&&stream.context===context,ready=s.state==="ready";
    await s.dispose();await s.dispose();const actual={id:expected.id,expectedSecondError:rejected.expectedError,combinedBeforeOriginalDispose:before,
      originalStillReady:ready,originalViewAndContextSame:same,noSecondReleaseOrSubscribe:before.release===0&&before.subscribe===1,afterOriginalDoubleDispose:{...real.ledger}};
    const {condition:_,...wanted}=expected;subset(actual,wanted);observed.ambiguous.push(actual);
  });
  test(bank.ambiguousOwnerControls[1]!.id,async()=>{
    const expected=bank.ambiguousOwnerControls[1]!,real=make("basic"),second=makePort("basic"),plan=negotiate(real,"basic");
    const s=await open(real.factory,request(real.context),plan);await attachChanges(s);real.choose(second);
    const rejected=await refused(open(real.factory,request(real.context),plan));
    const originalBeforeDispose={...real.ledger},secondPort={...second.ledger};
    await s.dispose();await s.dispose();const actual={id:expected.id,expectedSecondError:rejected.expectedError,originalBeforeDispose,secondPort,
      originalAfterDoubleDispose:{...real.ledger},noGuessedSecondRelease:second.ledger.release===0,secondFactoryRecovery:"Hold caller-owned"};
    const {condition:_,...wanted}=expected;subset(actual,wanted);observed.ambiguous.push(actual);
  });
});
describe("captured actual receiver refs remain scoped; legacy remains dynamic",()=>{
  test(bank.postPublicationStableMethods[0]!.id,async()=>{
    const expected=bank.postPublicationStableMethods[0]!,real=make("history"),s=await open(real.factory,request(real.context),negotiate(real,"history"));
    const queryAfterOpen=query(s);
    set(real.port,"capture",real.replacement);set(real.port,"release",real.replacement);set(real.cap,"control",real.replacement);
    const stream=await attachChanges(s),v=stream.view,c=stream.context,historyReply=await readLocalHistory(s,real.context);
    const afterAttachAndRead={...real.ledger},unchangedViewContext=stream.view===v&&stream.context===c;
    await s.dispose();await s.dispose();
    const actual={queryAfterOpen,afterAttachAndRead,historyReply,afterDoubleDispose:{...real.ledger},replacementCalls:real.replacementCalls(),
      actualOriginalReceiver:real.receivers.length===4&&real.receivers.every(Boolean),unchangedViewContext,ordinaryInvokes:real.ledger.invoke};
    subset(actual,expected.expected);observed.stable.push({id:expected.id,...actual});
  });
  test(bank.postPublicationStableMethods[1]!.id,async()=>{
    const expected=bank.postPublicationStableMethods[1]!,real=make("basic"),s=await openSession(real.factory,request(real.context));let replacementCaptureCalls=0;
    set(real.port,"capture",function(this:unknown){expect(this).toBe(real.port);replacementCaptureCalls++;return {context:real.context,value:structuredClone(real.snapshot)};});
    await attachChanges(s);const q=query(s),actualReady=s.state==="ready";await s.dispose();
    const actual={query:q,replacementCaptureCalls,originalCaptureCalls:real.ledger.capture,actualReady,afterDisposeReleaseOne:real.ledger.release===1};
    subset(actual,expected.expected);observed.stable.push({id:expected.id,...actual});
  });
});
test("complete independent integrated owner observations",()=>{
  expect(Object.values(observed).map(v=>v.length)).toEqual([2,1,3,10,20,2,2]);
  console.log("SDK030_CAPABILITY_OWNER_ACTUAL",JSON.stringify(observed));
});
