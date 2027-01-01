import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { SDK_SESSION_CONTRACT, registerExtensions, openRegisteredSession, invokeRegisteredCommand, attachChanges,
  type ExtensionManifest, type ExtensionBindingCapabilities, type ExtensionCompatibility, type RegistrationRefusalReason,
  type BindingContext, type BindingFactory, type BindingOperation, type BindingDelivery, type BindingCommandReply,
  type CommandBatch, type CompactDeliveryV1, type ProjectionBlock, type ProjectionSnapshot, type ScopedSessionBinding } from "../src/index.js";
import { resolveExtensionPlan, type ExtensionPlanEntry, type ExtensionPeer, type ExtensionPlanRefusal, type ExtensionPlanDiagnostic, type ResolvedExtension } from "../src/extension-resolution.js";

type Spec={id:string;revision:number;priority:number;peers:readonly ExtensionPeer[]};
type SemanticExpected={reason:ExtensionPlanDiagnostic["code"];participants?:readonly string[];owner?:string;peer?:string;minRevision?:number;
  maxRevision?:number;selectedRevision?:number|null;cycles?:readonly (readonly string[])[];excluded?:readonly string[];registrationReason?:RegistrationRefusalReason};
type Negative={id:string;entries?:readonly Spec[];expected:SemanticExpected};
type Oracle={schema:string;status:string;literalManifestCommon:Omit<ExtensionManifest,"id"|"revision">;
  positive:{entries:readonly Spec[];permutations:readonly (readonly string[])[];expected:{order:readonly string[];orderRows:readonly ResolvedExtension[];genuineRegistryOrder:readonly string[]}};
  negative:readonly Negative[]};
const raw=readFileSync(new URL("../../../tests/fixtures/sdk/extension-resolution-v1/expectations.json",import.meta.url));
const bank=JSON.parse(raw.toString("utf8")) as Oracle;
const bankSha=createHash("sha256").update(raw).digest("hex");
const scope:ExtensionCompatibility=bank.literalManifestCommon.compatibility;
const declaration:ExtensionBindingCapabilities={scope,blocks:["paragraph"],operations:["replace-text"],codecDirections:[],presentation:[]};
const required=<T>(v:T|null|undefined):T=>{if(v==null)throw Error("missing independent fixture row");return v;};
const deepFrozen=(v:unknown):boolean=>!v||typeof v!=="object"||(Object.isFrozen(v)&&Object.values(v).every(deepFrozen));
const observed=(name:string,value:unknown)=>console.log("SDK013_ACTUAL "+JSON.stringify({name,value}));
const context=(documentId:string,lineageId:string,revision:string):BindingContext=>({documentId,lineageId,revision});
const paragraph=(text:string):ProjectionBlock=>({id:"P",type:"paragraph",headingLevel:0,text,markRuns:[],properties:[],childIds:[]});
const projection=(text:string):ProjectionSnapshot=>({rootChildIds:["P"],blocks:[paragraph(text)]});
const operation:CommandBatch["operations"][number]={kind:"replace-text",id:"P",startByte:3,endByte:3,text:"!"};
const proposal={operations:[operation],selection:{kind:"unrequested"} as const,history:{kind:"command"} as const};

class Port implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>{
  readonly identity:BindingContext;revision="r0";captures=0;subscribes=0;detaches=0;releases=0;calls:BindingOperation<CommandBatch>[]=[];
  constructor(docId:string,lineageId:string){this.identity=context(docId,lineageId,"r0");}
  current(revision=this.revision){return {...this.identity,revision};}
  capture(){this.captures++;return {context:this.current(),value:projection(this.revision==="r0"?"ink":"ink!")};}
  subscribe(_listener:(event:BindingDelivery<CompactDeliveryV1>)=>void){this.subscribes++;return()=>{this.detaches++;};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply{
    expect(request).toEqual({context:this.current("r0"),command:{context:this.current("r0"),...proposal}});
    this.calls.push(request);this.revision="r1";
    return {kind:"changed",context:this.current(),baseRevision:"r0",changes:{affectedIds:["P"],rootListChanged:false,
      records:[{kind:"TextSplice",id:"P",startByte:3,endByte:3,insertedText:"!",markAdjustments:[]}],selection:{kind:"unrequested"}}};
  }
  release(){this.releases++;}
  ledger(){return {revision:this.revision,captures:this.captures,subscribes:this.subscribes,detaches:this.detaches,releases:this.releases,
    invocations:this.calls.length,commands:structuredClone(this.calls)};}
}
function host(){
  const ports:Port[]=[];let proposals=0,presentations=0;
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={contract:SDK_SESSION_CONTRACT,
    profile:scope.bindingProfile,open(request){const p=new Port(request.documentId,"lineage-resolution-"+(ports.length+1));ports.push(p);return p;}};
  return {factory,ports,noteProposal(){proposals++;},notePresentation(){presentations++;},ledger(){return {opens:ports.length,proposals,presentations,ports:ports.map(p=>p.ledger())};}};
}
function manifest(spec:Pick<Spec,"id"|"revision">):ExtensionManifest{return {id:spec.id,revision:spec.revision,...bank.literalManifestCommon};}
function entry(spec:Spec):ExtensionPlanEntry{return {manifest:manifest(spec),priority:spec.priority,peers:spec.peers.map(p=>({...p}))};}
function entries(specs=bank.positive.entries):ExtensionPlanEntry[]{return specs.map(entry);}
const spec=(id:string,revision=1,priority=0,peers:readonly ExtensionPeer[]=[]):Spec=>({id,revision,priority,peers});
const peer=(id:string,kind:ExtensionPeer["kind"],minRevision:number,maxRevision:number):ExtensionPeer=>({id,kind,minRevision,maxRevision});
function replacePeers(id:string,peers:readonly ExtensionPeer[]):ExtensionPlanEntry[]{return entries(bank.positive.entries.map(s=>s.id===id?{...s,peers}:s));}
function replaceManifest(input:ExtensionPlanEntry,patch:Partial<ExtensionManifest>):ExtensionPlanEntry{return {...input,manifest:{...input.manifest,...patch}};}
type ResolutionResult=ReturnType<typeof resolveExtensionPlan<null,ProjectionSnapshot,CompactDeliveryV1>>;
function refusal(result:ResolutionResult):ExtensionPlanRefusal{
  if(result.kind!=="refused")throw Error("expected graph refusal, not accepted plan");
  expect("registry" in result).toBe(false);expect("plan" in result).toBe(false);expect(deepFrozen(result)).toBe(true);
  return result;
}
function negativeCase(row:Negative):ExtensionPlanEntry[]{
  switch(row.id){
    case "duplicate-extension":return [...entries(),entry(spec("example.alpha",2))];
    case "duplicate-peer":return replacePeers("example.beta",[peer("example.foundation","required",1,3),peer("example.hint","optional",1,1),peer("example.foundation","optional",2,2)]);
    case "missing-required":return replacePeers("example.alpha",[peer("example.missing","required",1,1)]);
    case "required-incompatible":return replacePeers("example.alpha",[peer("example.foundation","required",3,4)]);
    case "optional-present-incompatible":return replacePeers("example.beta",[peer("example.foundation","required",1,3),peer("example.hint","optional",2,3)]);
    case "multiple-scc":return entries(required(row.entries));
    case "invalid-range":return replacePeers("example.alpha",[peer("example.foundation","required",2,1)]);
    case "invalid-revision-or-priority":return [entry(spec("example.invalid",1.5))];
    case "over-cap":return Array.from({length:33},(_,i)=>entry(spec("example.ext-a"+i)));
    case "registry-namespace-conflict":return [entry(spec("example.alpha")),entry(spec("example.alpha.child"))];
    case "registry-native-validation-conflict":return ["example.alpha","example.beta"].map(id=>replaceManifest(entry(spec(id)),{blocks:[{id:id+".paragraph",blockType:"paragraph"}]}));
    default:throw Error("unknown independent scenario");
  }
}
function checkSemantic(result:ExtensionPlanRefusal,expected:SemanticExpected){
  const d=result.diagnostic;expect(d.code).toBe(expected.reason);
  if(expected.participants)expect(d.participants).toEqual(expected.participants);
  if(expected.owner!==undefined||expected.peer!==undefined){
    expect("owner" in d&&d.owner).toBe(required(expected.owner));expect("peer" in d&&d.peer).toBe(required(expected.peer));
    expect(d.participants).toEqual([...new Set([required(expected.owner),required(expected.peer)])].sort());
  }
  if(expected.minRevision!==undefined){
    expect("required" in d&&d.required).toEqual({minRevision:expected.minRevision,maxRevision:required(expected.maxRevision)});
    if(expected.selectedRevision===undefined)throw Error("missing independent selected revision");
    expect("selectedRevision" in d&&d.selectedRevision).toBe(expected.selectedRevision);
  }
  if(expected.cycles){expect("cycles" in d&&d.cycles).toEqual(expected.cycles);for(const id of expected.excluded??[])expect(d.participants).not.toContain(id);}
  if(expected.registrationReason)expect("registrationReason" in d&&d.registrationReason).toBe(expected.registrationReason);
}

test("independent exact graph bank preserves six shuffled plans and genuine registry order without opening",async()=>{
  expect(bankSha).toBe("6fc16e1be02f6800662b75b55be65e9259698b5c4f994d27566c5cdf52b7589b");expect(bank.status).toBe("Not run");
  const h=host(),fits=bank.positive.permutations;let selected:ResolutionResult|undefined;
  const results=[];
  for(const order of fits){
    const input=order.map(id=>entry(required(bank.positive.entries.find(s=>s.id===id))));
    const prior=structuredClone(input);const result=resolveExtensionPlan(h.factory,declaration,input);
    if(result.kind!=="resolved")throw Error("expected real registry");
    expect(result.plan.order).toEqual(bank.positive.expected.orderRows);expect(result.plan.order.map(x=>x.id)).toEqual([...bank.positive.expected.order]);
    expect(result.registry.extensions.map(x=>x.id)).toEqual([...bank.positive.expected.genuineRegistryOrder]);
    expect(result.registry.extensions.map(x=>x.revision)).toEqual(result.plan.order.map(x=>x.revision));
    expect(deepFrozen(result.plan)).toBe(true);expect(input).toEqual(prior);expect(h.ledger()).toEqual({opens:0,proposals:0,presentations:0,ports:[]});
    results.push({inputOrder:[...order],plan:result.plan,registryOrder:result.registry.extensions.map(x=>({id:x.id,revision:x.revision})),frozen:deepFrozen(result.plan),beforeOpen:h.ledger()});selected=result;
  }
  const ready=required(selected);if(ready.kind!=="resolved")throw Error("missing accepted registry");
  // Existing genuine registry/session consumes the selected order; no new
  // lifecycle entry path in the planner.
  const session=await openRegisteredSession(ready.registry,{kind:"open",documentId:"doc-resolution-selected",input:null});
  const stream=await attachChanges(session);expect(stream.state).toBe("ready");expect(stream.view).toEqual(projection("ink"));
  const beforeClose={sessionState:session.state,context:session.lastAdmittedContext,view:stream.view,ledger:h.ledger()};
  await session.dispose();expect(h.ledger().ports[0]?.releases).toBe(1);expect(h.ledger().ports[0]?.detaches).toBe(1);
  observed("independent-permutations",{results,beforeClose,afterClose:h.ledger()});
});

test("all independently pinned graph refusals leave an already-open exact genuine registry and stream untouched",async()=>{
  const h=host(),priorId="example.prior",priorManifest={...manifest(spec(priorId)),
    commands:[{id:priorId+".append",operations:["replace-text"] as const,propose(ctx:BindingContext,intent:unknown){
      h.noteProposal();expect(intent).toBe("append");expect(ctx.revision).toBe("r0");return proposal;}}]};
  const registered=registerExtensions(h.factory,declaration,[priorManifest]);if(registered.kind!=="registered")throw Error("prior registration failed");
  const session=await openRegisteredSession(registered.registry,{kind:"open",documentId:"doc-resolution-prior",input:null});
  const stream=await attachChanges(session);const heldView=stream.view,heldContext=stream.context,heldRegistry=registered.registry.extensions;
  const before=h.ledger();expect(before.opens).toBe(1);expect(before.ports[0]).toMatchObject({captures:1,subscribes:1,invocations:0,detaches:0,releases:0});
  const results=[];
  for(const row of bank.negative){
    const input=negativeCase(row);const denied=refusal(resolveExtensionPlan(h.factory,declaration,input));checkSemantic(denied,row.expected);
    // Repeat a distinct shuffle for deterministic diagnostics, not a session operation.
    const reverse=refusal(resolveExtensionPlan(h.factory,declaration,[...input].reverse()));expect(reverse).toEqual(denied);
    if(row.id==="duplicate-extension")expect("revisions" in denied.diagnostic&&denied.diagnostic.revisions).toEqual([1,2]);
    expect(h.ledger()).toEqual(before);expect(stream.context).toBe(heldContext);expect(stream.view).toBe(heldView);
    expect(registered.registry.extensions).toBe(heldRegistry);expect(session.state).toBe("ready");
    results.push({id:row.id,input:input.map(e=>({id:e.manifest.id,revision:e.manifest.revision,priority:e.priority,peers:e.peers})),diagnostic:denied.diagnostic,
      reversedSame:true,noRegistry:true,priorContext:stream.context,priorView:stream.view,priorViewSame:stream.view===heldView,priorRegistrySame:registered.registry.extensions===heldRegistry,priorLedger:h.ledger()});
  }
  // Only this separate, explicitly host-authorized checked original
  // registered command may mutate the prior recording authority.
  const outcome=await invokeRegisteredCommand(registered.registry,session,priorId+".append",required(heldContext),"append",{authorize:()=>true});
  expect(outcome.kind).toBe("changed");expect(stream.context?.revision).toBe("r1");expect(stream.view).toEqual(projection("ink!"));
  expect(h.ledger().proposals).toBe(1);expect(h.ledger().ports[0]?.invocations).toBe(1);
  const afterCommand={outcome,context:stream.context,view:stream.view,ledger:h.ledger()};
  await session.dispose();expect(h.ledger().ports[0]).toMatchObject({releases:1,detaches:1,invocations:1});
  observed("independent-negative-prior-owner",{before,heldContext,heldView,results,afterCommand,afterClose:h.ledger()});
});

test("additional finite refusal shapes, priority never bypasses actual registry and no accessors read",()=>{
  const h=host(),cases:{id:string;input:readonly ExtensionPlanEntry[];code:ExtensionPlanDiagnostic["code"];registrationReason?:RegistrationRefusalReason}[]=[
    {id:"zero-revision",input:[entry(spec("example.zero",0))],code:"invalid-plan"},
    {id:"zero-peer-revision",input:[entry(spec("example.zero",1,0,[peer("example.other","optional",0,1)]))],code:"invalid-plan"},
    {id:"nan-priority",input:[entry(spec("example.invalid",1,Number.NaN))],code:"invalid-plan"},
    {id:"fraction-priority",input:[entry(spec("example.invalid",1,0.5))],code:"invalid-plan"},
    {id:"out-of-range-priority",input:[entry(spec("example.invalid",1,1000001))],code:"invalid-plan"},
    {id:"invalid-name",input:[entry(spec("Example.invalid"))],code:"invalid-plan"},
    {id:"too-many-peers",input:[entry(spec("example.large",1,0,Array.from({length:33},(_,i)=>peer("example.peer-"+i,"optional",1,1))))],code:"graph-limit"},
    {id:"high-priority-unknown-block",input:[replaceManifest(entry(spec("example.gated",1,1000000)),{blocks:[{id:"example.gated.block",blockType:"unknown-custom"}]})],code:"registration-refused",registrationReason:"unsupported-capability"},
    {id:"high-priority-incompatible-api",input:[replaceManifest(entry(spec("example.gated",1,1000000)),{api:{major:2,minimumMinor:0,maximumMinor:0}})],code:"registration-refused",registrationReason:"incompatible-api-version"},
  ];
  let accessorReads=0;
  const trapped={manifest:manifest(spec("example.trap")),priority:0,get peers():readonly ExtensionPeer[]{accessorReads++;throw Error("must not read");}};
  cases.push({id:"accessor",input:[trapped],code:"invalid-plan"});
  const results=cases.map(row=>{const denied=refusal(resolveExtensionPlan(h.factory,declaration,row.input));expect(denied.diagnostic.code).toBe(row.code);
    if(row.registrationReason)expect("registrationReason" in denied.diagnostic&&denied.diagnostic.registrationReason).toBe(row.registrationReason);
    return {id:row.id,diagnostic:denied.diagnostic};});
  expect(accessorReads).toBe(0);expect(h.ledger()).toEqual({opens:0,proposals:0,presentations:0,ports:[]});
  observed("extra-shape-and-authority",{results,accessorReads,ledger:h.ledger()});
});

test("maximum finite graph accepts 32 extensions and 256 peer rows, while additional row refuses without partial plan",()=>{
  const h=host(),sources=Array.from({length:16},(_,i)=>spec("example.source-"+String(i).padStart(2,"0")));
  const dependents=Array.from({length:16},(_,i)=>spec("example.dependent-"+String(i).padStart(2,"0"),1,1,sources.map(s=>peer(s.id,"required",1,1))));
  const all=[...dependents,...sources].map(entry);const accepted=resolveExtensionPlan(h.factory,declaration,all);
  if(accepted.kind!=="resolved")throw Error("maximum admitted graph rejected");
  // All sources must be registered before any dependent's complete prerequisites.
  expect(accepted.plan.order.map(x=>x.id)).toEqual([...sources,...dependents].map(x=>x.id));
  const more=all.map((v,i)=>i===0?{...v,peers:[...v.peers,peer("example.absent","optional",1,1)]}:v);
  const denied=refusal(resolveExtensionPlan(h.factory,declaration,more));expect(denied.diagnostic.code).toBe("graph-limit");
  expect(h.ledger().opens).toBe(0);
  observed("finite-limit",{accepted:accepted.plan.order.map(x=>({id:x.id,peers:x.peers.length})),diagnostic:denied.diagnostic,ledger:h.ledger()});
});

test("planning accepted executable descriptors does not call proposal, presentation or factory",()=>{
  const h=host(),owner=Object.freeze({}),id="example.callbacks",m={...manifest(spec(id)),commands:[{
    id:id+".append",operations:["replace-text"] as const,propose(){h.noteProposal();return proposal;}}],
    renderers:[{id:id+".present",blockType:"paragraph",target:"example.local",present(){h.notePresentation();return {};}}]};
  const local={...declaration,presentation:[{target:"example.local",owner}]};
  const result=resolveExtensionPlan(h.factory,local,[{manifest:m,priority:0,peers:[]}]);if(result.kind!=="resolved")throw Error("expected genuine accepted registration");
  expect(h.ledger()).toEqual({opens:0,proposals:0,presentations:0,ports:[]});
  expect(result.plan.order).toEqual([{id,revision:1,priority:0,peers:[]}]);expect(result.registry.extensions[0]?.commands[0]?.id).toBe(id+".append");
  expect(result.registry.extensions[0]?.renderers[0]?.id).toBe(id+".present");
  observed("no-planning-callbacks",{plan:result.plan,registry:result.registry.extensions,ledger:h.ledger()});
});

test("empty plan, identical duplicate and actual registry identity drift cannot expose partial or mismatched registry",()=>{
  const h=host(),empty=resolveExtensionPlan(h.factory,declaration,[]);
  if(empty.kind!=="resolved")throw Error("empty host-selected graph refused");
  expect(empty.plan.order).toEqual([]);expect(empty.registry.extensions).toEqual([]);
  const duplicated=entry(spec("example.same"));const same=refusal(resolveExtensionPlan(h.factory,declaration,[duplicated,duplicated]));
  expect(same.diagnostic).toEqual({code:"duplicate-extension-id",participants:["example.same"],revisions:[1,1]});
  // Trusted adversarial host fixture: actual descriptor identity changes
  // between graph inspection and the genuine registry's own admission.
  // Do not claim security against arbitrary Proxy code; refuse only the
  // resulting mismatched actual registry before exposing any plan/session.
  let identityReads=0;const original=manifest(spec("example.original"));
  const drift=new Proxy(original,{getOwnPropertyDescriptor(target,key){
    const d=Reflect.getOwnPropertyDescriptor(target,key);
    if(key==="id"&&d&&"value"in d){identityReads++;if(identityReads>1)return {...d,value:"example.substituted"};}
    return d;
  }});
  const denied=refusal(resolveExtensionPlan(h.factory,declaration,[{manifest:drift,priority:0,peers:[]}]));
  expect(denied.diagnostic).toEqual({code:"registration-mismatch",participants:["example.original"]});
  expect(identityReads).toBe(2);expect(h.ledger()).toEqual({opens:0,proposals:0,presentations:0,ports:[]});
  observed("actual-registry-drift",{empty:empty.plan,identicalDuplicate:same.diagnostic,denied:denied.diagnostic,identityReads,ledger:h.ledger()});
});
