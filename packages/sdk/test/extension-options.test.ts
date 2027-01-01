import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { SDK_SESSION_CONTRACT, attachChanges,
  type BindingFactory, type BindingContext, type BindingCommandReply, type BindingOperation,
  type BindingDelivery, type ScopedSessionBinding, type CommandBatch, type ProjectionSnapshot,
  type CompactDeliveryV1, type ExtensionBindingCapabilities, type ExtensionPlanEntry, type ExtensionPlan,
  type SessionLifecycleState, type SessionOpenRequest } from "../src/index.js";
import { SDK_EXTENSION_OPTIONS_VERSION, ExtensionOptionsError, resolveExtensionOptions, openConfiguredSession,
  type ExtensionOptionDescriptor, type ExtensionOptionOverride, type ExtensionOptionsSnapshot,
  type ExtensionOptionsRefusal, type ExtensionOptionsUpdate, type ConfiguredExtensionPlan } from "../src/extension-options.js";

type Ledger={opens:number;captures:number;subscribes:number;invokes:number;detaches:number;releases:number;proposalCalls:number;presentationCalls:number};
type Row=Record<string,unknown>;
type RawDescriptor={extensionId:string;revision:number;options:Row[];[key:string]:unknown};
type Plan=ConfiguredExtensionPlan<null,ProjectionSnapshot,CompactDeliveryV1>;
type Fixtures={entries:ExtensionPlanEntry[];capabilities:ExtensionBindingCapabilities;descriptors:ExtensionOptionDescriptor[];
  Aoverrides:ExtensionOptionOverride[];Boverrides:ExtensionOptionOverride[];A0:ExtensionOptionsSnapshot;A1:ExtensionOptionsSnapshot;B0:ExtensionOptionsSnapshot;
  context:BindingContext;view:ProjectionSnapshot;ledgerZero:Ledger;ledgerReady:Ledger;ledgerDone:Ledger;registrationOrder:ExtensionPlan["order"]};
type Negative=readonly [string,Row,ExtensionOptionsRefusal];
type PatchCase=readonly [string,string,ExtensionOptionOverride[]|string,ExtensionOptionsUpdate];
type ConfigState="active"|"disposed";
type LocalA={AState:ConfigState;ASnapshot:ExtensionOptionsSnapshot|null;BState:ConfigState;B0SameIdentity:boolean;
  sessionAState:SessionLifecycleState;sessionBState:SessionLifecycleState;ledgerA:Ledger;ledgerB:Ledger};
type SessionA={sessionAState:SessionLifecycleState;ledgerA:Ledger;BState:ConfigState;sessionBState:SessionLifecycleState;ledgerB:Ledger};
type BothClosed={BState:ConfigState;BSnapshot:ExtensionOptionsSnapshot|null;sessionBState:SessionLifecycleState;ledgerA:Ledger;ledgerB:Ledger};
type CleanupRows=readonly [
  {id:"config-A-dispose-twice";expected:LocalA},
  {id:"disposed-A-reconfigure";expected:ExtensionOptionsRefusal},
  {id:"actual-session-A-dispose-twice";expected:SessionA},
  {id:"config-B-then-session-dispose-twice";expected:BothClosed}
];
type ForgedControl={throws:"invalid-plan";noRequestGetterRead:boolean;ledger:Ledger};
type ControlCase=
  | {id:"forged-plain-plan";expected:ForgedControl}
  | {id:"structural-clone-plan";expected:ForgedControl}
  | {id:"reentrant-patch-trap";expectedInner:ExtensionOptionsRefusal}
  | {id:"session-disposes-during-patch";expected:ExtensionOptionsRefusal}
  | {id:"session-disposed-config-read";expected:{state:"disposed";snapshot:null;localDoesNotReleaseAgain:boolean}}
  | {id:"exact32-options";expected:string}
  | {id:"aggregate257";expected:ExtensionOptionsRefusal}
  | {id:"patch257";expected:ExtensionOptionsRefusal};
type Oracle={schema:string;status:string;fixtures:Fixtures;resolvePositive:readonly {id:string;initial:ExtensionOptionsSnapshot}[];
  resolveCommon:{kind:"resolved";contract:typeof SDK_EXTENSION_OPTIONS_VERSION;immutable:boolean;ledger:Ledger;inputUnchanged:boolean};
  negativeCases:{rows:Negative[];common:{ledger:Ledger;getterCalls:number;noPlan:boolean;noPriorConfigMutation:boolean}};
  actualLifecycle:{bothFactoriesPlansRegistriesSessionsDistinct:boolean;bothLexicalActualContext:BindingContext;bothView:ProjectionSnapshot;
  request:{kind:"open";documentId:string;input:null};initialOpenState:SessionLifecycleState;afterAttachState:SessionLifecycleState;bothLedger:Ledger;
  patchRows:{rows:PatchCase[];common:{B0ReferenceUnchanged:boolean;afterFirstSuccessA:ExtensionOptionsSnapshot;priorA0ValuesFrozen:boolean;
  failedAndNoChangeKeepsCurrentAIdentity:boolean;bothActualContextAndViewIdentitySame:boolean;bothActualLedger:Ledger;docRevision:string;getterCalls:number}};
  cleanup:CleanupRows};controlCases:ControlCase[]};
const raw=readFileSync(new URL("../../../tests/fixtures/sdk/extension-options-v1/expectations.json",import.meta.url));
const bank=JSON.parse(raw.toString("utf8")) as Oracle;
const f=bank.fixtures;
const bankSha=createHash("sha256").update(raw).digest("hex");
const clone=structuredClone;
const required=<T>(value:T|null|undefined):T=>{if(value==null)throw Error("missing fixture role");return value;};
const deepFrozen=(v:unknown):boolean=>!v||typeof v!=="object"||(Object.isFrozen(v)&&Object.values(v).every(deepFrozen));
const observed=(name:string,value:unknown)=>console.log("SDK014_ACTUAL "+JSON.stringify({name,value}));
const control=<K extends ControlCase["id"]>(id:K):Extract<ControlCase,{id:K}>=>
  required(bank.controlCases.find(c=>c.id===id)) as Extract<ControlCase,{id:K}>;
const owner=(ext:string,key:string,value:unknown):ExtensionOptionOverride=>({extensionId:ext,key,value} as ExtensionOptionOverride);
const base="example.option-base";

function host(){
  let opens=0,captures=0,subscribes=0,invokes=0,detaches=0,releases=0,proposalCalls=0,presentationCalls=0;
  const ports:ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>[]=[];
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:f.capabilities.scope.bindingProfile,
    open(request){
      opens++;expect(request).toEqual(bank.actualLifecycle.request);
      const port:ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
        identity:clone(f.context),
        capture(){captures++;return {context:clone(f.context),value:clone(f.view)};},
        subscribe(_listener:(event:BindingDelivery<CompactDeliveryV1>)=>void){subscribes++;return()=>{detaches++;};},
        invoke(_operation:BindingOperation<CommandBatch>):BindingCommandReply{invokes++;throw Error("configuration cannot invoke authority");},
        release(){releases++;}
      };
      ports.push(port);return port;
    }
  };
  return {factory,ports,noteProposal(){proposalCalls++;},notePresentation(){presentationCalls++;},ledger():Ledger{return {opens,captures,subscribes,invokes,detaches,releases,proposalCalls,presentationCalls};}};
}
type Host=ReturnType<typeof host>;
function resolve(h:Host,overrides:readonly ExtensionOptionOverride[]=f.Aoverrides,
  entries:readonly ExtensionPlanEntry[]=f.entries,descriptors:readonly ExtensionOptionDescriptor[]=f.descriptors){
  return resolveExtensionOptions(h.factory,f.capabilities,entries,descriptors,overrides);
}
function accepted(h:Host,overrides=f.Aoverrides):Plan{
  const result=resolve(h,overrides);if(result.kind!=="resolved")throw Error("expected accepted plan");
  return result.plan;
}
function asDescriptor(rows:RawDescriptor[]):ExtensionOptionDescriptor[]{return rows as unknown as ExtensionOptionDescriptor[];}
function booleanDefs(count:number){return Array.from({length:count},(_,i)=>({key:"opt-a"+i,kind:"boolean",effect:"presentation",runtime:"local",defaultValue:i%2===0}));}
function findDescriptor(rows:RawDescriptor[],id:unknown){return required(rows.find(d=>d.extensionId===id));}
function findDefinition(rows:RawDescriptor[],id:unknown,key:unknown){return required(findDescriptor(rows,id).options.find(o=>o.key===key));}

test("independent genuine resolver plan: detached defaults, exact ownership and deterministic immutable order",()=>{
  expect(bank.status).toBe("Not run");expect(bankSha).toBe("bf9a658e50fbec848f53254070ec53309ea3a5817a7e3d1796de284f03dacd79");
  expect(SDK_EXTENSION_OPTIONS_VERSION).toBe(bank.resolveCommon.contract);
  const planRows=[];
  const hosts=[host(),host(),host()];
  let first:Plan|undefined;
  for(const [i,h] of hosts.entries()){
    const entries=clone(f.entries),descriptors=clone(f.descriptors),overrides=clone(i===1?f.Boverrides:f.Aoverrides);
    if(i===2){entries.reverse();descriptors.reverse();overrides.reverse();}
    const before=clone({entries,descriptors,overrides});
    const result=resolve(h,overrides,entries,descriptors);
    expect(result.kind).toBe(bank.resolveCommon.kind);
    if(result.kind!=="resolved")throw Error("expected accepted plan");
    const plan=result.plan;const expected=required(bank.resolvePositive[i]);
    expect(plan.contract).toBe(bank.resolveCommon.contract);expect(plan.initial).toEqual(expected.initial);
    expect(plan.registration.order).toEqual(f.registrationOrder);
    expect(deepFrozen(plan)).toBe(bank.resolveCommon.immutable);
    expect({entries,descriptors,overrides}).toEqual(before);expect(h.ledger()).toEqual(bank.resolveCommon.ledger);
    if(first){expect(plan).not.toBe(first);expect(plan.registration).not.toBe(first.registration);}
    first=plan;
    // Mutating caller data after plan creation must not change its immutable copy.
    const d=descriptors[0] as unknown as RawDescriptor;const old=d.revision;d.revision=999;
    expect(plan.initial).toEqual(expected.initial);d.revision=old;
    planRows.push({id:expected.id,contract:plan.contract,registration:plan.registration,initial:plan.initial,immutable:deepFrozen(plan),ledger:h.ledger()});
  }
  observed("independent-positive-plans",planRows);
});

test("independent 22 planning refusals preserve prior genuine plan and never open or invoke",()=>{
  const h=host(),prior=accepted(h),held=prior.initial;
  let getterCalls=0;
  const output=[];
  for(const [id,mutation,want] of bank.negativeCases.rows){
    const entries=clone(f.entries) as unknown as Row[];
    const descriptors=clone(f.descriptors) as unknown as RawDescriptor[];
    let overrides=clone(f.Aoverrides);
    switch(id){
      case "duplicate-descriptor":descriptors.push(clone(findDescriptor(descriptors,mutation.appendDescriptorCopy)));break;
      case "duplicate-key":{const [e,k]=mutation.appendDefinitionCopy as [string,string];findDescriptor(descriptors,e).options.push(clone(findDefinition(descriptors,e,k)));break;}
      case "unknown-descriptor":descriptors.push(clone(mutation.appendDescriptor) as RawDescriptor);break;
      case "revision-mismatch":findDescriptor(descriptors,mutation.descriptor).revision=mutation.revision as number;break;
      case "extra-field":findDescriptor(descriptors,mutation.descriptor).unknown=mutation.unknown;break;
      case "getter-refusal":{const [e,k]=mutation.definition as [string,string];Object.defineProperty(findDefinition(descriptors,e,k),"defaultValue",{enumerable:true,configurable:true,get(){getterCalls++;throw Error("must not read");}});break;}
      case "33-option-cap":findDescriptor(descriptors,mutation.descriptor).options=booleanDefs(33);break;
      case "257-initial-overrides":overrides=Array.from({length:257},(_,i)=>owner(base,"cap-a"+i,true));break;
      case "required-peer-missing":{const entry=required(entries.find(x=>(x.manifest as Row).id==="example.option-consumer"));(entry.peers as Row[])[0]!.id=mutation.consumerPeerId;break;}
      default:
        if("overrides" in mutation){overrides=clone(mutation.overrides) as ExtensionOptionOverride[];break;}
        if("definition" in mutation){
          const [e,k]=mutation.definition as [string,string],def=findDefinition(descriptors,e,k);
          for(const [field,value] of Object.entries(mutation))if(field!=="definition")def[field]=clone(value);
          break;
        }
        throw Error("unmapped finite bank control: "+id);
    }
    const result=resolve(h,overrides,entries as unknown as ExtensionPlanEntry[],asDescriptor(descriptors));
    expect(result).toEqual(want);expect("plan" in result).toBe(false);expect(deepFrozen(result)).toBe(true);
    expect(prior.initial).toBe(held);expect(prior.initial).toEqual(f.A0);
    expect(h.ledger()).toEqual(bank.negativeCases.common.ledger);expect(getterCalls).toBe(bank.negativeCases.common.getterCalls);
    output.push({id,result,priorPlanSame:prior.initial===held,ledger:h.ledger(),getterCalls});
  }
  observed("independent-planning-refusals",output);
});

test("two actual same-lexical registered sessions remain independent through 15 reconfigurations and separate cleanup",async()=>{
  const A=host(),B=host(),aPlan=accepted(A),bPlan=accepted(B,f.Boverrides);
  const a=await openConfiguredSession(aPlan,bank.actualLifecycle.request),b=await openConfiguredSession(bPlan,bank.actualLifecycle.request);
  const {session:as,configuration:ac}=a,{session:bs,configuration:bc}=b;
  try{
    const distinct=A.factory!==B.factory&&aPlan!==bPlan&&aPlan.registration!==bPlan.registration&&as!==bs&&ac!==bc&&A.ports[0]!==B.ports[0];
    // Registration metadata and plan/session ownership are directly observable;
    // actual registry tokens remain private, verified through existing genuine open.
    expect(distinct).toBe(bank.actualLifecycle.bothFactoriesPlansRegistriesSessionsDistinct);
    expect(as.state).toBe(bank.actualLifecycle.initialOpenState);expect(bs.state).toBe(bank.actualLifecycle.initialOpenState);
    expect(as.openContext).toEqual(bank.actualLifecycle.bothLexicalActualContext);expect(bs.openContext).toEqual(as.openContext);
    const av=await attachChanges(as),bv=await attachChanges(bs);
    expect(as.state).toBe(bank.actualLifecycle.afterAttachState);expect(bs.state).toBe(bank.actualLifecycle.afterAttachState);
    const actx=av.context,bctx=bv.context,aview=av.view,bview=bv.view;
    expect(aview).toEqual(bank.actualLifecycle.bothView);expect(bview).toEqual(aview);
    const A0=required(ac.snapshot),B0=required(bc.snapshot);
    expect(A0).toEqual(f.A0);expect(B0).toEqual(f.B0);expect(A0).not.toBe(B0);
    expect(A0).not.toBe(aPlan.initial);expect(B0).not.toBe(bPlan.initial);
    let A1:ExtensionOptionsSnapshot|undefined,getters=0;
    const rows=[];
    for(const [id,identity,rawPatch,want] of bank.actualLifecycle.patchRows.rows){
      const old=required(ac.snapshot);
      const expected=identity.startsWith("A0")?A0:identity.startsWith("B0")?B0:identity.startsWith("structured")?clone(required(A1)):required(A1);
      let patch:ExtensionOptionOverride[];
      if(typeof rawPatch==="string"){
        const forged={extensionId:base,key:"density"} as Row;
        Object.defineProperty(forged,"value",{enumerable:true,get(){getters++;throw Error("must not read patch");}});
        patch=[forged as unknown as ExtensionOptionOverride];
      }else patch=clone(rawPatch);
      const result=ac.reconfigure(expected,patch);
      expect(result).toEqual(want);expect(deepFrozen(result)).toBe(true);
      if(result.kind==="updated"){A1=result.snapshot;expect(ac.snapshot).toBe(A1);expect(A1).not.toBe(old);}
      else expect(ac.snapshot).toBe(old);
      expect(bc.snapshot).toBe(B0);expect(A0).toEqual(f.A0);expect(deepFrozen(A0)).toBe(true);
      expect(av.context).toBe(actx);expect(bv.context).toBe(bctx);expect(av.view).toBe(aview);expect(bv.view).toBe(bview);
      expect(A.ledger()).toEqual(f.ledgerReady);expect(B.ledger()).toEqual(f.ledgerReady);
      expect(as.state).toBe("ready");expect(bs.state).toBe("ready");expect(getters).toBe(0);
      rows.push({id,result,currentA:ac.snapshot,sameB:bc.snapshot===B0,heldActualContextAndView:av.context===actx&&bv.context===bctx&&av.view===aview&&bv.view===bview,ledgerA:A.ledger(),ledgerB:B.ledger(),getters});
    }
    expect(ac.snapshot).toEqual(bank.actualLifecycle.patchRows.common.afterFirstSuccessA);
    ac.dispose();ac.dispose();
    const cleanup=bank.actualLifecycle.cleanup;
    const localA={AState:ac.state,ASnapshot:ac.snapshot,BState:bc.state,B0SameIdentity:bc.snapshot===B0,sessionAState:as.state,sessionBState:bs.state,ledgerA:A.ledger(),ledgerB:B.ledger()};
    expect(localA).toEqual(required(cleanup[0]).expected);
    const disposedUpdate=ac.reconfigure(required(A1),[]);expect(disposedUpdate).toEqual(required(cleanup[1]).expected);
    const da=as.dispose();expect(as.dispose()).toBe(da);await da;
    const disposedA={sessionAState:as.state,ledgerA:A.ledger(),BState:bc.state,sessionBState:bs.state,ledgerB:B.ledger()};
    expect(disposedA).toEqual(required(cleanup[2]).expected);
    bc.dispose();bc.dispose();const db=bs.dispose();expect(bs.dispose()).toBe(db);await db;
    const disposedBoth={BState:bc.state,BSnapshot:bc.snapshot,sessionBState:bs.state,ledgerA:A.ledger(),ledgerB:B.ledger()};
    expect(disposedBoth).toEqual(required(cleanup[3]).expected);
    observed("independent-two-sessions",{factoriesPlansRegistrationMetadataSessionsDistinct:distinct,contexts:[actx,bctx],initial:[A0,B0],view:aview,rows,localA,disposedUpdate,disposedA,disposedBoth});
  }finally{ac.dispose();bc.dispose();await as.dispose();await bs.dispose();}
});

test("forged and cloned plans fail before request getters",
  async()=>{
    const h=host(),real=accepted(h);let planGetter=0,requestGetter=0;
    const forged=Object.freeze({get contract(){planGetter++;throw Error("must not touch forged plan");}});
    const rawRequest:SessionOpenRequest<null>={kind:"open",input:null,get documentId():string{requestGetter++;throw Error("must not touch request");}};
    const observations=[];
    for(const [id,plan] of [["forged-plain-plan",forged],["structural-clone-plan",clone(real)]] as const){
      let caught:unknown;try{await openConfiguredSession(plan as unknown as Plan,rawRequest);}catch(e){caught=e;}
      expect(caught).toBeInstanceOf(ExtensionOptionsError);
      const value={throws:(caught as ExtensionOptionsError).code,noRequestGetterRead:requestGetter===0,ledger:h.ledger()};
      expect(value).toEqual(control(id).expected);expect(planGetter).toBe(0);observations.push({id,value});
    }
    observed("forged-plan-controls",observations);
});

test("synchronous reentry is busy; actual session disposal during staging cannot install",async()=>{
  const h=host(),opened=await openConfiguredSession(accepted(h),bank.actualLifecycle.request);
  const {session,configuration:c}=opened;
  let inner:ExtensionOptionsUpdate|undefined,disposal:Promise<void>|undefined;
  try{
    await attachChanges(session);
    const before=required(c.snapshot);let entered=false;
    const trap=new Proxy(owner(base,"density",4),{
      getOwnPropertyDescriptor(target,key){
        if(key==="value"&&!entered){entered=true;inner=c.reconfigure(before,[owner(base,"density",1)]);}
        return Reflect.getOwnPropertyDescriptor(target,key);
      }});
    const outer=c.reconfigure(before,[trap]);expect(inner).toEqual(control("reentrant-patch-trap").expectedInner);
    expect(outer.kind).toBe("updated");expect(entered).toBe(true);
    const after=required(c.snapshot);expect(after).not.toBe(before);
    expect(after.options.find(x=>x.extensionId===base)?.values.find(v=>v.key==="density")?.value).toBe(4);
    expect(h.ledger()).toEqual(f.ledgerReady);
    const ending=new Proxy(owner(base,"density",2),{getOwnPropertyDescriptor(target,key){
      if(key==="value"&&!disposal)disposal=session.dispose();return Reflect.getOwnPropertyDescriptor(target,key);
    }});
    const refused=c.reconfigure(after,[ending]);expect(refused).toEqual(control("session-disposes-during-patch").expected);
    await required(disposal);expect(c.state).toBe("disposed");expect(c.snapshot).toBeNull();
    expect(after.options.find(x=>x.extensionId===base)?.values.find(v=>v.key==="density")?.value).toBe(4);
    expect(h.ledger()).toEqual(f.ledgerDone);c.dispose();expect(h.ledger()).toEqual(f.ledgerDone);
    observed("reentry-and-live-disposal",{inner,outer,refused,state:c.state,snapshot:c.snapshot,priorAfter:after,ledger:h.ledger()});
  }finally{c.dispose();await session.dispose();}
});

test("exact finite option and patch limits remain local and fail closed",async()=>{
  const entry=required(f.entries.find(x=>x.manifest.id===base)),h=host();
  const rows:RawDescriptor[]=[{extensionId:base,revision:2,options:booleanDefs(32)}];
  const pass=resolve(h,[],[entry],asDescriptor(rows));if(pass.kind!=="resolved")throw Error("exact32 refused");
  expect(pass.plan.initial.options[0]?.values.length).toBe(32);expect(deepFrozen(pass.plan)).toBe(true);
  const entries:ExtensionPlanEntry[]=[],descriptors:RawDescriptor[]=[];
  for(let i=0;i<9;i++){
    const id="example.cap-a"+i;entries.push({manifest:{...entry.manifest,id,revision:1},priority:0,peers:[]});
    descriptors.push({extensionId:id,revision:1,options:booleanDefs(i<8?32:1)});
  }
  const aggregate=resolve(h,[],entries,asDescriptor(descriptors));expect(aggregate).toEqual(control("aggregate257").expected);expect(h.ledger()).toEqual(f.ledgerZero);
  const opened=await openConfiguredSession(accepted(h),bank.actualLifecycle.request);
  const {session,configuration:c}=opened;
  try{
    await attachChanges(session);const held=required(c.snapshot);
    const patch=c.reconfigure(held,Array.from({length:257},(_,i)=>owner(base,"cap-a"+i,true)));
    expect(patch).toEqual(control("patch257").expected);expect(c.snapshot).toBe(held);expect(h.ledger()).toEqual(f.ledgerReady);
    await session.dispose();expect(c.state).toBe("disposed");expect(c.snapshot).toBeNull();c.dispose();expect(h.ledger()).toEqual(f.ledgerDone);
    observed("finite-limits",{exact32:pass.plan.initial.options[0]?.values.length,aggregate,patch,state:c.state,ledger:h.ledger()});
  }finally{c.dispose();await session.dispose();}
});

test("single-read finite array extent uses own data descriptor without ordinary length access",()=>{
  const h=host(),input=clone(f.descriptors);let ordinaryLengthReads=0;
  const changing=new Proxy(input,{get(target,key,receiver){
    if(key==="length"){ordinaryLengthReads++;return target.length+(ordinaryLengthReads>1?1:0);}
    return Reflect.get(target,key,receiver);
  }});
  const result=resolve(h,f.Aoverrides,f.entries,changing);
  // The finite own data extent is stable; the ordinary caller trap must
  // never decide allocation, loop shape or an otherwise legal admission.
  observed("array-extent-single-read",{kind:result.kind,ordinaryLengthReads,ledger:h.ledger()});
  expect(result.kind).toBe("resolved");expect(ordinaryLengthReads).toBe(0);
  if(result.kind==="resolved")expect(result.plan.initial).toEqual(f.A0);
  expect(h.ledger()).toEqual(f.ledgerZero);
});

test("single-read kind classification uses one exact own definition snapshot",()=>{
  const h=host(),descriptors=clone(f.descriptors) as unknown as RawDescriptor[];
  const parent=findDescriptor(descriptors,base),index=parent.options.findIndex(x=>x.key==="density");
  const original=required(parent.options[index]);let kindReads=0;
  parent.options[index]=new Proxy(original,{getOwnPropertyDescriptor(target,key){
    const desc=Reflect.getOwnPropertyDescriptor(target,key);
    if(key==="kind"&&desc&&"value" in desc){kindReads++;if(kindReads>1)return {...desc,value:"boolean"};}
    return desc;
  }});
  const result=resolve(h,f.Aoverrides,f.entries,asDescriptor(descriptors));
  observed("kind-descriptor-single-read",{kind:result.kind,kindReads,ledger:h.ledger()});
  expect(result.kind).toBe("resolved");expect(kindReads).toBe(1);
  if(result.kind==="resolved")expect(result.plan.initial).toEqual(f.A0);
  expect(h.ledger()).toEqual(f.ledgerZero);
});

test("genuine registered proposal and renderer callbacks are never invoked by local option planning or update",async()=>{
  const h=host(),extensionId="example.option-actual-callback",presentationOwner={};
  const source=required(f.entries.find(x=>x.manifest.id===base));
  const entry:ExtensionPlanEntry={manifest:{...source.manifest,id:extensionId,revision:1,
    blocks:[{id:extensionId+".paragraph",blockType:"paragraph"}],
    commands:[{id:extensionId+".append",operations:["replace-text"],propose(){h.noteProposal();throw Error("must not propose");}}],
    renderers:[{id:extensionId+".present",blockType:"paragraph",target:"example.local",present(){h.notePresentation();throw Error("must not present");}}]},priority:0,peers:[]};
  const capabilities={...f.capabilities,presentation:[{target:"example.local",owner:presentationOwner}]};
  const result=resolveExtensionOptions(h.factory,capabilities,[entry],[{extensionId,revision:1,
    options:[{kind:"boolean",key:"show-label",effect:"presentation",runtime:"local",defaultValue:true}]}],[]);
  if(result.kind!=="resolved")throw Error("expected genuine callback-bearing registration");
  expect(h.ledger()).toEqual(f.ledgerZero);
  const opened=await openConfiguredSession(result.plan,bank.actualLifecycle.request),{session,configuration}=opened;
  try{
    const stream=await attachChanges(session),context=stream.context,view=stream.view,held=required(configuration.snapshot);
    const update=configuration.reconfigure(held,[owner(extensionId,"show-label",false)]);
    expect(update.kind).toBe("updated");
    expect(configuration.snapshot).toEqual({options:[{extensionId,revision:1,values:[{key:"show-label",value:false,effect:"presentation",runtime:"local"}]}]});
    expect(stream.context).toBe(context);expect(stream.view).toBe(view);expect(session.state).toBe("ready");
    expect(h.ledger()).toEqual(f.ledgerReady);configuration.dispose();expect(h.ledger()).toEqual(f.ledgerReady);
    await session.dispose();expect(h.ledger()).toEqual(f.ledgerDone);
    observed("actual-callback-counters",{update,context,view,ledger:h.ledger()});
  }finally{configuration.dispose();await session.dispose();}
});
