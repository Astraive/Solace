import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { createHash } from "node:crypto";
import * as sdk from "solace-sdk";

const bankRaw=readFileSync(new URL("./resolver-independent.json",import.meta.url));
const bank=JSON.parse(bankRaw.toString("utf8"));
const priorSurfaceRaw=readFileSync(new URL("./resolver-current-root-surface.json",import.meta.url));
const currentSurface=JSON.parse(priorSurfaceRaw.toString("utf8"));
const capabilitySurface=JSON.parse(readFileSync(new URL("./resolver-capability-root-surface.json",import.meta.url),"utf8"));
const capabilityRaw=readFileSync(new URL("./capability-independent.json",import.meta.url));
const capabilityBank=JSON.parse(capabilityRaw.toString("utf8"));
const pin=bytes=>({bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")});
assert.equal(currentSurface.schema,"solace.sdk013-current-additive-options-root-surface.v1");
assert.deepEqual(currentSurface.originalIndependentBank,{bytes:bankRaw.length,sha256:createHash("sha256").update(bankRaw).digest("hex")});
assert.deepEqual(currentSurface.historicalEntry,bank.expectedObservation.entry);
assert.deepEqual(currentSurface.currentEntry,{...bank.expectedObservation.entry,
  exactPublicRuntimeValues:30,exactPublicTypes:132,packageRoles:13});
assert.equal(capabilitySurface.schema,"solace.sdk013-current-additive-capabilities-root-surface.v1");
assert.deepEqual(capabilitySurface.originalIndependentBank,pin(bankRaw));
assert.deepEqual(capabilitySurface.priorOptionsSurface,pin(priorSurfaceRaw));
assert.deepEqual(capabilitySurface.currentCapabilityBank,pin(capabilityRaw));
assert.deepEqual(capabilitySurface.priorEntry,currentSurface.currentEntry);
assert.deepEqual(capabilitySurface.currentEntry,{...currentSurface.currentEntry,
  exactPublicRuntimeValues:35,exactPublicTypes:146,packageRoles:14});
assert.deepEqual(capabilitySurface.addedValues,capabilityBank.packageExpected.addedValueNames);
assert.deepEqual(capabilitySurface.addedTypes,capabilityBank.packageExpected.addedTypeNames);
assert.equal(capabilitySurface.addedDeclaration,"dist/binding-capabilities.d.ts");
const common=bank.manifestCommon;
const scope=common.compatibility;
const declaration={scope,blocks:["paragraph"],operations:["replace-text"],codecDirections:[],presentation:[]};
const deepFrozen=value=>!value||typeof value!=="object"||(Object.isFrozen(value)&&Object.values(value).every(deepFrozen));
const prior=bank.priorRecording;
const clone=structuredClone;
function entries(specs,overrides={}){
  return specs.map(s=>({manifest:{...clone(common),id:s.id,revision:s.revision,...clone(overrides[s.id]??{})},
    priority:s.priority,peers:clone(s.peers)}));
}
function host(){
  let opens=0,proposals=0,presentations=0,captures=0,subscribes=0,detaches=0,releases=0;
  let revision=prior.context.revision,lastReply=null;
  const calls=[];
  const factory={contract:sdk.SDK_SESSION_CONTRACT,profile:scope.bindingProfile,open(request){
    opens++;assert.equal(opens,1);assert.equal(request.documentId,prior.context.documentId);
    assert.equal(request.input,null);
    return {identity:clone(prior.context),
      capture(){captures++;assert.equal(revision,prior.context.revision);
        return {context:clone(prior.context),value:clone(prior.initialProjection)};},
      subscribe(_listener){subscribes++;return()=>{detaches++;};},
      invoke(request){assert.deepEqual(request,{context:prior.context,command:prior.proposedCommand});
        calls.push(clone(request));lastReply=clone(prior.recordedBindingReply);
        revision=lastReply.context.revision;return lastReply;},
      release(){releases++;}
    };
  }};
  return {factory,noteProposal(){proposals++;},lastReply:()=>clone(lastReply),ledger(){
    return {opens,proposals,presentations,ports:opens?[{revision,captures,subscribes,detaches,releases,invocations:calls.length,commands:clone(calls)}]:[]};
  }};
}
const planHost=host();
const ordered=bank.positive.entries, variants=[ordered,[...ordered].reverse()];
let actualPlan,registryOrder;
let frozenPlanAndNestedRows=true,inputUnchanged=true;
const inputOrders=[];
for (const specs of variants){
  const input=entries(specs),saved=clone(input);
  inputOrders.push(input.map(e=>e.manifest.id));
  const result=sdk.resolveExtensionPlan(planHost.factory,declaration,input);
  assert.equal(result.kind,"resolved");
  const order=result.registry.extensions.map(row=>({id:row.id,revision:row.revision}));
  if(actualPlan!==undefined){assert.deepEqual(result.plan,actualPlan);assert.deepEqual(order,registryOrder);}
  actualPlan=result.plan;registryOrder=order;
  frozenPlanAndNestedRows&&=deepFrozen(result.plan)&&deepFrozen(result.registry.extensions);
  inputUnchanged&&=isDeepStrictEqual(input,saved);
}
const positive={inputOrders,plan:actualPlan,registryOrder,frozenPlanAndNestedRows,inputUnchanged,planningLedger:planHost.ledger()};
const h=host(),priorManifest=clone(prior.manifest);
const [definition]=priorManifest.commands;
priorManifest.commands=[{...definition,propose(context,intent){
  h.noteProposal();assert.deepEqual(context,prior.context);assert.equal(intent,prior.intent);
  const {context:_context,...proposal}=prior.proposedCommand;return clone(proposal);
}}];
const registered=sdk.registerExtensions(h.factory,declaration,[priorManifest]);
assert.equal(registered.kind,"registered");
let session,stream,releaseClaimed=false;
let priorObservation;
try {
  session=await sdk.openRegisteredSession(registered.registry,{kind:"open",documentId:prior.context.documentId,input:null});
  stream=await sdk.attachChanges(session);
  assert.equal(stream.state,"ready");
  const heldContext=stream.context,heldView=stream.view,heldRegistry=registered.registry.extensions;
  const initialRegistry=heldRegistry.map(row=>({id:row.id,revision:row.revision}));
  const ledgerBefore=h.ledger(),refusals=[];
  for(const item of bank.negatives){
    const input=entries(item.entries,item.manifestOverrides);
    const result=sdk.resolveExtensionPlan(h.factory,declaration,input);
    const reverse=sdk.resolveExtensionPlan(h.factory,declaration,[...input].reverse());
    assert.equal(result.kind,"refused");assert.equal(reverse.kind,"refused");
    assert(deepFrozen(result));
    const row={id:item.id,kind:result.kind,diagnostic:result.diagnostic,
      reversedSame:isDeepStrictEqual(result,reverse),
      noRegistryOrPlan:!("registry" in result)&&!("plan" in result)&&!("registry" in reverse)&&!("plan" in reverse),
      priorContextSame:stream.context===heldContext,priorViewSame:stream.view===heldView,
      priorRegistrySame:registered.registry.extensions===heldRegistry,priorLedgerSame:isDeepStrictEqual(h.ledger(),ledgerBefore)};
    for(const key of ["reversedSame","noRegistryOrPlan","priorContextSame","priorViewSame","priorRegistrySame","priorLedgerSame"])
      assert.equal(row[key],true);
    assert.equal(stream.state,"ready");refusals.push(row);
  }
  const outcome=await sdk.invokeRegisteredCommand(registered.registry,session,definition.id,heldContext,prior.intent,{authorize:()=>true});
  assert.equal(outcome.kind,"changed");assert.equal(stream.state,"ready");
  const ledger=h.ledger();
  const separateAuthorizedCommand={request:ledger.ports[0].commands[0],outcomeKind:outcome.kind,
    actualRecordingReply:h.lastReply(),afterContext:stream.context,afterView:stream.view,ledger};
  releaseClaimed=true;await session.dispose();assert.equal(stream.state,"disposed");
  priorObservation={context:heldContext,view:heldView,registry:initialRegistry,ledgerBefore,
    refusals,separateAuthorizedCommand,afterDisposeLedger:h.ledger()};
}finally{
  if(session&&!releaseClaimed){releaseClaimed=true;await session.dispose();}
}
let resolveRefused=false,importRefused=false;
const privateName="solace-sdk/extension-resolution";
try{import.meta.resolve(privateName);}catch{resolveRefused=true;}
try{await import(privateName);}catch{importRefused=true;}
const runtimeEntry=import.meta.resolve("solace-sdk");
assert(runtimeEntry.endsWith("/node_modules/solace-sdk/dist/index.js"));
const typeSource=readFileSync(new URL("index.d.ts",runtimeEntry),"utf8");
const types=[...typeSource.matchAll(/\btype\s+([A-Za-z_$][A-Za-z0-9_$]*)\b/g)].map(match=>match[1]);
assert.equal(new Set(types).size,types.length);
const pkg=JSON.parse(readFileSync(new URL("../package.json",runtimeEntry),"utf8"));
const entry={namedResolverValue:typeof sdk.resolveExtensionPlan==="function"?sdk.resolveExtensionPlan.name:null,
  privateSubpathRefused:resolveRefused&&importRefused,
  exactPublicRuntimeValues:Object.keys(sdk).length,exactPublicTypes:types.length,packageRoles:pkg.files.length+1};
assert.equal(typeof globalThis.document,"undefined");
assert.equal(typeof globalThis.window,"undefined");
for(const name of currentSurface.addedValues)assert(Object.keys(sdk).includes(name));
for(const name of currentSurface.addedTypes)assert(types.includes(name));
assert(pkg.files.includes(currentSurface.addedDeclaration));
for(const name of capabilitySurface.addedValues)assert(Object.keys(sdk).includes(name));
for(const name of capabilitySurface.addedTypes)assert(types.includes(name));
assert(pkg.files.includes(capabilitySurface.addedDeclaration));
const body={positive,prior:priorObservation,entry};
assert.deepEqual(body,{...bank.expectedObservation,entry:capabilitySurface.currentEntry});
console.log(JSON.stringify({...body,runtime:process.versions.bun?"bun":"node"}));
