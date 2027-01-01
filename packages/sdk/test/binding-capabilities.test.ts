import {expect,test,describe} from "bun:test";
import original from "../../../tests/fixtures/sdk/binding-capabilities-v1/independent-expectation-v1.json";
import {negotiateBindingCapabilities,matchNegotiatedFactory} from "../src/binding-capabilities.ts";
import {SDK_SESSION_CONTRACT,SDK_LOCAL_HISTORY_VERSION,openSession,attachChanges,readLocalHistory,SessionLifecycleError,
  type BindingContext,type BindingFactory,type BindingCommandReply,type BindingOperation,type BindingDelivery,
  type CommandBatch,type CompactDeliveryV1,type ProjectionSnapshot,type ScopedSessionBinding,type LocalHistoryRequest,
  type LocalHistoryCapability,type BindingLocalHistoryReply} from "../src/index.ts";

type Ledger={open:number;capture:number;invoke:number;subscribe:number;detach:number;release:number;historyControl:number};
type Row=Record<string,unknown>;
type Mutation={target:string;path:string;operation:string;value?:unknown};
type ActualFactory=BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type FactoryMode="basic"|"history";
type ActualMode="plain"|"history"|"bad-capture"|"bad-history";
const zero=():Ledger=>({open:0,capture:0,invoke:0,subscribe:0,detach:0,release:0,historyControl:0});
const own=(o:object,k:string|symbol)=>Object.prototype.hasOwnProperty.call(o,k);
function fullyFrozen(value:unknown):boolean {
  return !value||typeof value!=="object"||(Object.isFrozen(value)&&Object.values(value).every(fullyFrozen));
}
function subset(actual:unknown,wanted:unknown){
  if(Array.isArray(wanted)||wanted===null||typeof wanted!=="object"){expect(actual).toEqual(wanted);return;}
  expect(actual).not.toBeNull();expect(typeof actual).toBe("object");
  for(const k of Object.keys(wanted)){expect(own(actual as object,k)).toBe(true);subset((actual as Row)[k],(wanted as Row)[k]);}
}
const fixtures=original.fixtures;
function make(mode:FactoryMode,actualMode:ActualMode=mode==="history"?"history":"plain"){
  const context:BindingContext=structuredClone(fixtures.contexts[mode]);
  const ledger=zero();let getterCalls=0;
  const snapshot:ProjectionSnapshot={rootChildIds:[fixtures.baselineValue.blockId],blocks:[{id:fixtures.baselineValue.blockId,
    type:"paragraph",headingLevel:0,text:fixtures.baselineValue.text,markRuns:[],properties:[],childIds:[]}]};
  const factory:ActualFactory={
    contract:SDK_SESSION_CONTRACT,profile: mode==="basic"?fixtures.basicOffer.profile:fixtures.historyOffer.profile,
    open(request){
      ledger.open++;expect(request).toEqual({kind:"open",documentId:context.documentId,input:null});
      let subscribed=false,released=false;
      const port:ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
        identity:context,
        capture(){ledger.capture++;expect(released).toBe(false);return {context,value:structuredClone(snapshot)};},
        invoke(_request:BindingOperation<CommandBatch>):BindingCommandReply{ledger.invoke++;throw Error("recording invoke was not authorized");},
        subscribe(_listener:(event:BindingDelivery<CompactDeliveryV1>)=>void){
          ledger.subscribe++;expect(subscribed).toBe(false);subscribed=true;
          return ()=>{expect(subscribed).toBe(true);subscribed=false;ledger.detach++;};
        },
        release(){expect(released).toBe(false);released=true;ledger.release++;}
      };
      if(actualMode==="history"||actualMode==="bad-history"){
        const control=(r:LocalHistoryRequest):BindingLocalHistoryReply=>{
          ledger.historyControl++;expect(r).toEqual({context,action:"read"});
          // This original synthetic recording contains no committed edits.
          return {kind:"history-state",context,baseRevision:context.revision,summary:{undoGroups:0,redoGroups:0,logicalBytes:0,
            barrier:null,evictedThrough:null,typingActive:false,undoTop:null,redoTop:null}};
        };
        const capability:LocalHistoryCapability={version:SDK_LOCAL_HISTORY_VERSION,control};
        Object.defineProperty(port,"localHistory",{value:actualMode==="history"?capability:{...capability,version:"sdk-local-history-v2"},enumerable:true});
      }
      if(actualMode==="bad-capture")Object.defineProperty(port,"capture",{value:"not callable",enumerable:true});
      return port;
    }
  };
  return {factory,ledger,context,snapshot,access:()=>getterCalls,trap:()=>{getterCalls++;throw Error("unexpected getter invocation");}};
}
function pair(mode:FactoryMode,requireHistory=mode==="history"){
  return {offer:structuredClone(mode==="history"?fixtures.historyOffer:fixtures.basicOffer) as unknown,
    needs:structuredClone(requireHistory?fixtures.historyRequirements:fixtures.basicRequirements) as unknown};
}
function mutate(target:unknown,m:Mutation,trap:()=>never):unknown {
  if(m.path===""){expect(m.operation).toBe("replace");return structuredClone(m.value);}
  const parts=m.path.split("."),key=parts.pop()!;
  let parent=target as Row;for(const name of parts)parent=parent[name] as Row;
  switch(m.operation){
    case "replace":case "add":parent[key]=structuredClone(m.value);break;
    case "delete":delete parent[key];break;
    case "own-accessor":Object.defineProperty(parent,key,{get:trap,enumerable:true,configurable:true});break;
    case "inherited-data":delete parent[key];Object.setPrototypeOf(parent,{[key]:structuredClone(m.value)});break;
    default:throw Error("unknown independent mutation");
  }
  return target;
}
const actualMarkers:{positive:unknown[];negative:unknown[];owner:unknown[];existingSdk:unknown[]}={positive:[],negative:[],owner:[],existingSdk:[]};

describe("independent declared-only plan fixtures",()=>{
  for(const row of original.positivePlans){
    test(row.id,()=>{
      const mode=row.offer==="historyOffer"?"history":"basic",real=make(mode);
      let offer:unknown=structuredClone(fixtures[row.offer as "basicOffer"|"historyOffer"]);
      const needs=structuredClone(fixtures[row.needs as "basicRequirements"|"historyRequirements"]);
      if("mutation" in row&&row.mutation)offer=mutate(offer,row.mutation,real.trap);
      const result=negotiateBindingCapabilities(real.factory,offer,needs);
      expect(result.kind).toBe("negotiated");
      if(result.kind!=="negotiated")throw Error("plan refused");
      expect(fullyFrozen(result.plan)).toBe(true);
      const actual={id:row.id,kind:result.kind,contract:result.plan.contract,handshake:result.plan.handshake,profile:result.plan.profile,
        transportLimits:result.plan.transportLimits,optional:result.plan.optional,declaredOnly:result.plan.declaredOnly,
        genuineSameFactoryMatch:matchNegotiatedFactory(result.plan,real.factory).kind==="matched",ledger:{...real.ledger}};
      subset(actual,row.expected);
      expect(result.plan.schema as unknown).toEqual((offer as Row).schema);
      expect(result.plan.portable as unknown).toEqual((offer as Row).portable);
      expect(result.plan.methods as unknown).toEqual((offer as Row).methods);
      expect(real.access()).toBe(0);actualMarkers.positive.push(actual);
    });
  }
  for(const row of original.preopenNegatives){
    test(row.id,()=>{
      const mode=row.base as FactoryMode,real=make(mode),m=row.mutation;
      let {offer,needs}=pair(mode);
      if(m.target==="offer"||m.target==="historyOffer")offer=mutate(offer,m,real.trap);
      else if(m.target==="needs"||m.target==="historyNeeds")needs=mutate(needs,m,real.trap);
      else {expect(m.target).toBe("factory");mutate(real.factory,m,real.trap);}
      const result=negotiateBindingCapabilities(real.factory,offer,needs);
      const actual={id:row.id,...result,ledger:{...real.ledger},getterCalls:real.access(),noPlan:!own(result,"plan")};
      subset(actual,row.expected);subset(actual,original.preopenNegativeCommonExpected);
      actualMarkers.negative.push(actual);
    });
  }
});
describe("genuine immutable plan and original owner",()=>{
  for(const row of original.planOwnershipContrasts){
    test(row.id,()=>{
      const real=make("basic"),{offer,needs}=pair("basic");
      const result=negotiateBindingCapabilities(real.factory,offer,needs);
      if(result.kind!=="negotiated")throw Error("expected genuine plan");
      const plan=result.plan,before=JSON.stringify(plan);
      let actual:object;
      switch(row.id){
        case "same-original-object":actual=matchNegotiatedFactory(plan,real.factory);break;
        case "same-lexical-foreign-factory-even-same-open-reference":
          actual=matchNegotiatedFactory(plan,{...real.factory});break;
        case "structurally-cloned-token":actual=matchNegotiatedFactory(structuredClone(plan),real.factory);break;
        case "plain-forged-token":actual=matchNegotiatedFactory({},real.factory);break;
        case "mutate-original-descriptor-after-plan":
          mutate(offer,{target:"offer",path:"schema.limits.tree-depth",operation:"replace",value:1},real.trap);
          mutate(offer,{target:"offer",path:"optional.localHistory",operation:"replace",value:{state:"available",version:SDK_LOCAL_HISTORY_VERSION}},real.trap);
          actual={copiedPlanUnchanged:JSON.stringify(plan)===before&&fullyFrozen(plan),genuineSameFactoryMatch:matchNegotiatedFactory(plan,real.factory).kind==="matched"};break;
        case "mutate-factory-profile":
          mutate(real.factory,{target:"factory",path:"profile",operation:"replace",value:fixtures.historyOffer.profile},real.trap);
          actual=matchNegotiatedFactory(plan,real.factory);break;
        case "mutate-factory-contract":
          mutate(real.factory,{target:"factory",path:"contract",operation:"replace",value:"sdk-session-v2"},real.trap);
          actual=matchNegotiatedFactory(plan,real.factory);break;
        case "replace-original-open-with-different-callable":
          Object.defineProperty(real.factory,"open",{value:real.trap,enumerable:true,configurable:true});
          actual=matchNegotiatedFactory(plan,real.factory);break;
        case "replace-original-open-with-accessor":
          Object.defineProperty(real.factory,"open",{get:real.trap,enumerable:true,configurable:true});
          actual=matchNegotiatedFactory(plan,real.factory);break;
        default:throw Error("unknown owner contrast");
      }
      const observed={id:row.id,...actual,ledger:{...real.ledger},getterCalls:real.access()};
      subset(observed,row.expected);expect(real.access()).toBe(0);actualMarkers.owner.push(observed);
    });
  }
});
describe("separate real existing SDK recording lifecycle (not coupled runtime query)",()=>{
  for(const row of original.separateExistingSdkActualExpected){
    test(row.id,async()=>{
      const mode=row.plan==="history-required"?"history":"basic";
      const actualMode:ActualMode=row.id==="history-capture-read-real-versioned-port"?"history":
        row.id==="mandatory-returned-port-method-malformed"?"bad-capture":
        row.id==="actual-malformed-optional-history-capability"?"bad-history":"plain";
      const real=make(mode,actualMode),{offer,needs}=pair(mode);
      const negotiation=negotiateBindingCapabilities(real.factory,offer,needs);
      if(negotiation.kind!=="negotiated")throw Error("expected declared plan");
      expect(matchNegotiatedFactory(negotiation.plan,real.factory)).toEqual({kind:"matched"});expect(real.ledger).toEqual(fixtures.ledgerZero);
      // The caller deliberately uses the unchanged original factory via the
      // accepted current SDK. The preceding structural plan is not authority.
      let session:Awaited<ReturnType<typeof openSession<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>>>|undefined;
      try{session=await openSession(real.factory,{kind:"open",documentId:real.context.documentId,input:null});}
      catch(e){
        expect(e).toBeInstanceOf(SessionLifecycleError);
        const actual={id:row.id,kind:"rejected",reason:(e as SessionLifecycleError).code,facadeReturned:session!==undefined,ledger:{...real.ledger}};
        const {note:_,...expected}=row.expected as typeof row.expected&{note?:string};
        subset(actual,expected);actualMarkers.existingSdk.push(actual);return;
      }
      if(!session)throw Error("session not returned");
      const openState=session.state;
      const stream=await attachChanges(session),baseline=stream.view,held=stream.context;
      const baselineState=session.state,observedText=baseline?.blocks[0]?.text??null;
      const result=await readLocalHistory(session,real.context);
      const sameAdmittedBaselineAfterRead=stream.view===baseline&&stream.context===held;
      const stateAfterRead=session.state,ledgerBeforeDispose={...real.ledger};
      await session.dispose();await session.dispose();
      const actual={id:row.id,openState,baselineState,context:held,observedText,result,sameAdmittedBaselineAfterRead,stateAfterRead,ledgerBeforeDispose,
        ledgerAfterDoubleDispose:{...real.ledger},finalState:session.state,
        ...("runtimeIntegrationStatus" in row.expected?{runtimeIntegrationStatus:"Hold"}:{})};
      const {note:_,...expected}=row.expected as typeof row.expected&{note?:string};
      subset(actual,expected);actualMarkers.existingSdk.push(actual);
    });
  }
});
test("original bank complete actual recording marker",()=>{
  expect(actualMarkers.positive).toHaveLength(original.positivePlans.length);
  expect(actualMarkers.negative).toHaveLength(original.preopenNegatives.length);
  expect(actualMarkers.owner).toHaveLength(original.planOwnershipContrasts.length);
  expect(actualMarkers.existingSdk).toHaveLength(original.separateExistingSdkActualExpected.length);
  // Semantic data only, no actual host handles or path information.
  console.log("SDK030_CAPABILITIES_DECLARED_RECORDING_ACTUAL",JSON.stringify(actualMarkers));
});
