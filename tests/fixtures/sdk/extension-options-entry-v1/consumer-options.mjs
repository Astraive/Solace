import assert from "node:assert/strict";
import { lstatSync, readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join, relative } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { createHash } from "node:crypto";
import * as sdk from "solace-sdk";

const bankRaw=readFileSync(new URL("./options-independent.json",import.meta.url));
const bank=JSON.parse(bankRaw.toString("utf8"));
const capabilitySurface=JSON.parse(readFileSync(new URL("./options-capability-root-surface.json",import.meta.url),"utf8"));
const capabilityRaw=readFileSync(new URL("./capability-independent.json",import.meta.url));
const capabilityBank=JSON.parse(capabilityRaw.toString("utf8"));
const pin=bytes=>({bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")});
assert.equal(capabilitySurface.schema,"solace.sdk014-current-additive-capabilities-root-surface.v1");
assert.deepEqual(capabilitySurface.originalIndependentBank,pin(bankRaw));
assert.deepEqual(capabilitySurface.currentCapabilityBank,pin(capabilityRaw));
assert.deepEqual(capabilitySurface.priorPackageExpected,bank.packageExpected);
assert.deepEqual(capabilitySurface.addedValues,capabilityBank.packageExpected.addedValueNames);
assert.deepEqual(capabilitySurface.addedTypes,capabilityBank.packageExpected.addedTypeNames);
assert.equal(capabilitySurface.addedDeclaration,"dist/binding-capabilities.d.ts");
const f=bank.fixtures, clone=structuredClone;
const deepFrozen=value=>!value||typeof value!=="object"||(Object.isFrozen(value)&&Object.values(value).every(deepFrozen));
function host(){
  let opens=0,captures=0,subscribes=0,invokes=0,detaches=0,releases=0,proposalCalls=0,presentationCalls=0;
  const ports=[];
  const factory={contract:sdk.SDK_SESSION_CONTRACT,profile:f.scope.bindingProfile,open(request){
    opens++;assert.deepEqual(request,f.request);
    const port={identity:clone(f.context),capture(){captures++;return {context:clone(f.context),value:clone(f.view)};},
      subscribe(_listener){subscribes++;return()=>{detaches++;};},
      invoke(){invokes++;throw Error("configuration must not invoke authority");},release(){releases++;}};
    ports.push(port);return port;
  }};
  return {factory,ports,ledger(){return {opens,captures,subscribes,invokes,detaches,releases,proposalCalls,presentationCalls};}};
}
const resolve=(host,overrides)=>sdk.resolveExtensionOptions(host.factory,clone(f.capabilities),clone(f.entries),clone(f.descriptors),clone(overrides));
function accepted(host,overrides){
  const result=resolve(host,overrides);assert.equal(result.kind,"resolved");return result.plan;
}
const ha=host(),hb=host();
const pa=accepted(ha,f.overridesA),pb=accepted(hb,f.overridesB);
const plans={sameRegistrationOrder:isDeepStrictEqual(pa.registration.order,pb.registration.order),
  actualRegistrationOrder:pa.registration.order,contract:pa.contract,initialA:pa.initial,initialB:pb.initial,
  genuinePlansDistinct:pa!==pb&&pa.registration!==pb.registration,allFrozen:deepFrozen(pa)&&deepFrozen(pb),
  ledgers:[ha.ledger(),hb.ledger()]};
assert.equal(pb.contract,pa.contract);

const invalidHost=host(), valid=accepted(invalidHost,f.overridesA);
const invalidPlan={};
for(const [label,plan] of [["plain",{contract:pa.contract}],["clone",clone(valid)]]){
  let requestGetterCalls=0,throws=null;
  const request={get kind(){requestGetterCalls++;throw Error("invalid plan must not read request");}};
  try{await sdk.openConfiguredSession(plan,request);}catch(error){
    assert(error instanceof sdk.ExtensionOptionsError);throws=error.code;
  }
  invalidPlan[label]={throws,requestGetterCalls,ledger:invalidHost.ledger()};
}
const refusedHost=host();
const initialSchemaRefused={expected:resolve(refusedHost,bank.additionalFixtureControls.initialSchemaOverride),ledger:refusedHost.ledger()};
let as,bs,ac,bc,claimA=false,claimB=false,configA=false,configB=false;
let actualSessions,updates=[],cleanup;
try{
  const a=await sdk.openConfiguredSession(pa,clone(f.request));as=a.session;ac=a.configuration;
  const b=await sdk.openConfiguredSession(pb,clone(f.request));bs=b.session;bc=b.configuration;
  const sa=await sdk.attachChanges(as),sb=await sdk.attachChanges(bs);
  const A0=ac.snapshot,B0=bc.snapshot,ca=sa.context,cb=sb.context,va=sa.view,vb=sb.view;
  assert(A0&&B0&&ca&&cb&&va&&vb);
  actualSessions={factoriesPlansRegistrationMetadataSessionsDistinct:ha.factory!==hb.factory&&pa!==pb&&
    pa.registration!==pb.registration&&as!==bs&&ha.ports.length===1&&hb.ports.length===1&&ha.ports[0]!==hb.ports[0],
    note:"No private registry pointer exposed, actual registration metadata and actual sessions original owner separate.",
    contexts:[ca,cb],viewA:va,viewB:vb,initialA:A0,initialB:B0,ledgerA:ha.ledger(),ledgerB:hb.ledger(),
    streamA:sa.state,streamB:sb.state};
  assert(A0!==B0&&A0!==pa.initial&&B0!==pb.initial&&deepFrozen(A0)&&deepFrozen(B0));
  let A1;
  for(const input of bank.expectedObservation.updates){
    const {id,expectSnapshot,patch}=input,old=ac.snapshot;
    const expectedSnapshots={"A0":A0,"A1":A1,"B0":B0,"structuredClone A1":clone(A1)};
    const selected=expectedSnapshots[expectSnapshot];assert(selected);
    const actual=ac.reconfigure(selected,clone(patch));
    if(id==="local-update"){assert.equal(actual.kind,"updated");A1=actual.snapshot;assert(A1===ac.snapshot&&deepFrozen(A1));}
    updates.push({id,expectSnapshot,patch,expected:actual,currentA:ac.snapshot,B0SameIdentity:bc.snapshot===B0,
      actualContextAandBSame:sa.context===ca&&sb.context===cb,actualViewAandBSame:sa.view===va&&sb.view===vb,
      ledgerA:ha.ledger(),ledgerB:hb.ledger(),failedAndNoChangeIdentitySame:ac.snapshot===old});
    assert.equal(sa.state,"ready");assert.equal(sb.state,"ready");
  }
  configA=true;ac.dispose();ac.dispose();
  const AConfigOnly={state:ac.state,snapshot:ac.snapshot,sessionState:as.state,ledgerA:ha.ledger(),ledgerB:hb.ledger(),B0SameIdentity:bc.snapshot===B0};
  const disposedAUpdate=ac.reconfigure(A1,[]);
  claimA=true;await as.dispose();await as.dispose();
  const ARealDispose={sessionState:as.state,ledgerA:ha.ledger(),sessionBState:bs.state,ledgerB:hb.ledger()};
  configB=true;bc.dispose();bc.dispose();
  claimB=true;await bs.dispose();await bs.dispose();
  const BConfigThenSession={BState:bc.state,snapshot:bc.snapshot,sessionBState:bs.state,ledgerA:ha.ledger(),ledgerB:hb.ledger()};
  cleanup={AConfigOnly,disposedAUpdate,ARealDispose,BConfigThenSession};
  assert.equal(sa.state,"disposed");assert.equal(sb.state,"disposed");
}finally{
  if(ac&&!configA){configA=true;ac.dispose();}
  if(bc&&!configB){configB=true;bc.dispose();}
  if(as&&!claimA){claimA=true;await as.dispose();}
  if(bs&&!claimB){claimB=true;await bs.dispose();}
}
const observation={plans,actualSessions,updates,invalidPlan,initialSchemaRefused,cleanup};
assert.deepEqual(observation,bank.expectedObservation);

// Independently inspect the actually installed root and physical output files.
const runtimeEntry=import.meta.resolve("solace-sdk");
assert(runtimeEntry.endsWith("/node_modules/solace-sdk/dist/index.js"));
const typeSource=readFileSync(new URL("index.d.ts",runtimeEntry),"utf8");
const types=[...typeSource.matchAll(/\btype\s+([A-Za-z_$][A-Za-z0-9_$]*)\b/g)].map(match=>match[1]);
const values=Object.keys(sdk),pkg=JSON.parse(readFileSync(new URL("../package.json",runtimeEntry),"utf8"));
assert.equal(new Set(types).size,types.length);
const root=fileURLToPath(new URL("../",runtimeEntry)),files=[];
function inspect(dir){
  for(const name of readdirSync(dir)){
    const path=join(dir,name),st=lstatSync(path);
    assert(!st.isSymbolicLink());if(st.isDirectory())inspect(path);
    else{assert(st.isFile());files.push(relative(root,path));}
  }
}
inspect(root);
assert(files.includes(".bun-tag"));
const roles=files.filter(name=>name!==".bun-tag").sort(),manifestRoles=[...pkg.files,"package.json"].sort();
assert.deepEqual(roles,manifestRoles);
const privateSubpath="solace-sdk/extension-options";
let resolveRefused=false,importRefused=false;
try{import.meta.resolve(privateSubpath);}catch{resolveRefused=true;}
try{await import(privateSubpath);}catch{importRefused=true;}
const expected=bank.packageExpected;
const entry={regularRoleCount:manifestRoles.length,installedRegularRoleCount:roles.length,roles,
  valueCount:values.length,typeCount:types.length,addedValueNames:expected.addedValueNames.filter(name=>values.includes(name)),
  addedTypeNames:expected.addedTypeNames.filter(name=>types.includes(name)),privateSubpath,
  privateSubpathUnavailable:resolveRefused&&importRefused,
  forbiddenRootPrivateNamesAbsent:expected.forbiddenRootPrivateNames.filter(name=>!values.includes(name)&&!types.includes(name))};
assert.deepEqual(capabilitySurface.priorEntry,{regularRoleCount:expected.regularRoleCount,installedRegularRoleCount:expected.installedRegularRoleCount,
  roles:expected.roles,valueCount:expected.valueCount,typeCount:expected.typeCount,addedValueNames:expected.addedValueNames,
  addedTypeNames:expected.addedTypeNames,privateSubpath:expected.privateSubpath,
  privateSubpathUnavailable:expected.expectedPrivateSubpathUnavailable,forbiddenRootPrivateNamesAbsent:expected.forbiddenRootPrivateNames});
assert.deepEqual(capabilitySurface.currentEntry,{...capabilitySurface.priorEntry,
  regularRoleCount:14,installedRegularRoleCount:14,
  roles:[...expected.roles,capabilitySurface.addedDeclaration].sort(),valueCount:35,typeCount:146});
assert.deepEqual(entry,capabilitySurface.currentEntry);
for(const name of capabilitySurface.addedValues)assert(values.includes(name));
for(const name of capabilitySurface.addedTypes)assert(types.includes(name));
assert(pkg.files.includes(capabilitySurface.addedDeclaration));
assert.equal(typeof globalThis.document,"undefined");assert.equal(typeof globalThis.window,"undefined");
console.log(JSON.stringify({...observation,entry,runtime:process.versions.bun?"bun":"node"}));
