import assert from "node:assert/strict";
import { lstatSync, readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join, relative } from "node:path";
import { isDeepStrictEqual } from "node:util";
import * as sdk from "solace-sdk";

const bank=JSON.parse(readFileSync(new URL("./capability-independent.json",import.meta.url),"utf8"));
const f=bank.fixtures, clone=structuredClone;
const zero=()=>({open:0,capture:0,invoke:0,subscribe:0,detach:0,release:0,historyControl:0});
const frozen=value=>!value||typeof value!=="object"||(Object.isFrozen(value)&&Object.values(value).every(frozen));
const offerFor=mode=>mode==="history"?f.historyOffer:f.basicOffer;
const needsFor=mode=>mode==="history"?f.historyRequirements:f.basicRequirements;
const query=session=>sdk.readBindingCapabilities(session);
function host(mode,{actualHistory=mode==="history",missingInvoke=false}={}){
  const ledger=zero(),receivers=[],context=clone(f.contexts[mode]),request=f.requests[mode];
  let subscribed=false,released=false,replacementCalls=0,allowNoChange=false;
  const history={version:sdk.SDK_LOCAL_HISTORY_VERSION,control(operation){
    receivers.push(this===history);ledger.historyControl++;
    assert.deepEqual(operation,{context,action:"read"});assert(!released);
    return {kind:"history-state",context:clone(context),baseRevision:context.revision,summary:clone(f.emptyHistorySummary)};
  }};
  const port={identity:clone(context),capture(){
    receivers.push(this===port);ledger.capture++;assert(!released);
    return {context:clone(context),value:clone(f.view)};
  },invoke(operation){
    receivers.push(this===port);ledger.invoke++;
    assert(allowNoChange&&mode==="basic"&&!released,"only the explicit authorized basic no-change may enter");
    assert.deepEqual(operation,{context,command:f.checkedNoChange.basic});
    return clone(f.checkedNoChange.recordingReplyBasic);
  },subscribe(_listener){
    receivers.push(this===port);ledger.subscribe++;assert(!subscribed&&!released);subscribed=true;
    return ()=>{assert(subscribed);subscribed=false;ledger.detach++;};
  },release(){
    receivers.push(this===port);assert(!released);released=true;ledger.release++;
  }};
  if(actualHistory)port.localHistory=history;
  if(missingInvoke)port.invoke=null;
  const factory={contract:sdk.SDK_SESSION_CONTRACT,profile:offerFor(mode).profile,open(input){
    receivers.push(this===factory);ledger.open++;assert.deepEqual(input,request);assert.equal(ledger.open,1);
    return port;
  }};
  return {factory,port,context,request,ledger:()=>({...ledger}),receivers,
    authorizeNoChange:()=>{allowNoChange=true;},
    replaceInvoke:()=>{port.invoke=()=>{replacementCalls++;throw Error("replacement invoke must not enter");};},
    replacementCalls:()=>replacementCalls};
}
const negotiate=(h,mode,offer=clone(offerFor(mode)),needs=clone(needsFor(mode)))=>
  sdk.negotiateBindingCapabilities(h.factory,offer,needs);
function accepted(h,mode){
  const result=negotiate(h,mode);assert.equal(result.kind,"negotiated");assert(frozen(result.plan));return result.plan;
}
function checkedQuery(s,plan){
  const value=query(s);assert(frozen(value));if(plan){assert.equal(value.kind,"negotiated");assert.notEqual(value.declaration,plan);}
  return value;
}
const beforeAfter=(a,b)=>Object.fromEntries(["capture","invoke","historyControl","release"].map(k=>[k,b[k]-a[k]]));
function errorData(e){
  assert(e instanceof Error);
  return {name:e.name,code:e.code,...(e.phase===undefined?{}:{phase:e.phase,diagnostic:e.diagnostic})};
}
async function rejectedOpen(h,plan,input){
  let session,error;
  try{session=await sdk.openNegotiatedSession(h.factory,input,plan);}catch(e){
    assert(e instanceof sdk.BindingCapabilityError);error=errorData(e);
  }
  if(session){await session.dispose();throw Error("unexpected negotiated facade");}
  assert(error);return {error,ledger:h.ledger(),facadeReturned:session!==undefined};
}
function guardedRequest(){
  let reads=0;
  return {input:{get kind(){reads++;throw Error("unadmitted request must not be inspected");}},reads:()=>reads};
}
let clonedQueryResult;
const owners=[];
for(const mode of ["basic","history"]){
  const h=host(mode),plan=accepted(h,mode);
  const afterPlan={ledger:h.ledger(),planOwnerMatches:sdk.matchNegotiatedFactory(plan,h.factory).kind==="matched"};
  const s=await sdk.openNegotiatedSession(h.factory,clone(h.request),plan);
  const afterOpen={state:s.state,query:checkedQuery(s,plan),ledger:h.ledger()};
  const stream=await sdk.attachChanges(s),view=stream.view,context=stream.context;
  const afterAttach={state:s.state,view,context,query:checkedQuery(s,plan),ledger:h.ledger()};
  owners.push({mode,h,plan,s,stream,view,context,afterPlan,afterOpen,afterAttach});
}
assert.notEqual(owners[0].h.factory,owners[1].h.factory);
assert.notEqual(owners[0].h.port,owners[1].h.port);
assert.notEqual(owners[0].plan,owners[1].plan);
assert.notEqual(owners[0].s,owners[1].s);
assert.notEqual(owners[0].view,owners[1].view);
assert.notEqual(owners[0].context,owners[1].context);
const positive=[];
try{
  for(const {mode,h,plan,s,stream,view,context,afterPlan,afterOpen,afterAttach} of owners){
    const result=await sdk.readLocalHistory(s,context,{authorize:()=>true});
    const same=()=>stream.view===view&&stream.context===context&&s.lastAdmittedContext===context;
    const afterHistory={result,sameViewContext:same(),query:checkedQuery(s,plan),ledger:h.ledger()};
    let afterInvoke;
    if(mode==="basic"){
      const prior=h.ledger(),detached=clone(checkedQuery(s,plan).declaration);
      const result=sdk.matchNegotiatedFactory(detached,h.factory);
      clonedQueryResult={id:"query-declaration-copy-not-plan",result,ledgerChange:!isDeepStrictEqual(h.ledger(),prior)};
      h.replaceInvoke();h.authorizeNoChange();
      const outcome=await sdk.submitBatch(s,clone(f.checkedNoChange.basic),{authorize:()=>f.checkedNoChange.authorize});
      afterInvoke={outcome,sameViewContext:same(),query:checkedQuery(s,plan),ledger:h.ledger(),
        actualOriginalReceiver:h.receivers.every(Boolean),replacementCalls:h.replacementCalls()};
    }
    const first=s.dispose(),second=s.dispose();assert.equal(first,second);
    await first;await second;assert.equal(stream.state,"disposed");assert(h.receivers.every(Boolean));
    const afterDoubleDispose={state:s.state,query:query(s),ledger:h.ledger()};
    positive.push({id:"installed-"+mode,afterPlan,afterOpen,afterAttach,afterHistory,...(afterInvoke?{afterInvoke}:{}),afterDoubleDispose});
  }
}finally{
  for(const {s} of owners)if(s.state!=="disposed")await s.dispose();
}

const negative=[];
for(const spec of bank.negativeFixtureControls.slice(0,2)){
  const h=host("basic"),offer=clone(f.basicOffer);
  if(spec.deleteMethod)delete offer.methods[spec.deleteMethod];
  else offer.methods[spec.method]=spec.value;
  const result=negotiate(h,"basic",offer);
  negative.push({id:spec.id,result,ledger:h.ledger(),facadeReturned:result.kind==="negotiated"});
}
for(const spec of bank.negativeFixtureControls.slice(2,5)){
  const a=host("basic"),genuine=accepted(a,"basic"),request=guardedRequest();
  const h=spec.id==="foreign-original-factory"?host("basic"):a;
  const selected=spec.id==="plain-forged-plan"?{...genuine}:spec.id==="cloned-genuine-plan"?clone(genuine):genuine;
  const refusal=await rejectedOpen(h,selected,request.input);
  negative.push({id:spec.id,...refusal,...(h===a?{}:{originalLedger:a.ledger()}),requestGetterCalls:request.reads()});
}
for(const spec of bank.negativeFixtureControls.slice(5,7)){
  const mode=spec.id==="declared-history-returned-absent"?"history":"basic";
  const h=host(mode,{actualHistory:false,missingInvoke:mode==="basic"});
  negative.push({id:spec.id,...await rejectedOpen(h,accepted(h,mode),clone(h.request))});
  assert(h.receivers.every(Boolean));
}
{
  const spec=bank.negativeFixtureControls[7],h=host("drift"),plan=accepted(h,"drift");
  const s=await sdk.openNegotiatedSession(h.factory,clone(h.request),plan);
  const stream=await sdk.attachChanges(s),view=stream.view,context=stream.context;
  const before={state:s.state,view,context,ledger:h.ledger(),query:checkedQuery(s,plan)};
  const same=()=>stream.view===view&&stream.context===context;
  h.port.identity=clone(spec.identity);
  const result=await sdk.submitBatch(s,clone(f.checkedNoChange.drift),{authorize:()=>f.checkedNoChange.authorize});
  const afterObservedDrift={sessionState:s.state,streamState:stream.state,heldView:stream.view,heldContext:stream.context,
    heldSameViewContext:same(),query:checkedQuery(s,plan),actualCallDelta:beforeAfter(before.ledger,h.ledger()),ledger:h.ledger()};
  assert(spec.restoreOriginalIdentityBeforeDispose);
  h.port.identity=clone(h.context);
  const afterLexicalRestore={sessionState:s.state,streamState:stream.state,heldSameViewContext:same(),query:checkedQuery(s,plan),ledger:h.ledger()};
  const first=s.dispose(),second=s.dispose(),settled=await Promise.allSettled([first,second]);
  assert(settled.every(row=>row.status==="rejected"&&row.reason instanceof sdk.SessionLifecycleError));
  const [a,b]=settled.map(row=>errorData(row.reason));
  const afterDoubleDispose={state:s.state,query:query(s),error:a,sameCleanupOutcome:first===second&&isDeepStrictEqual(a,b),ledger:h.ledger(),releaseClaim:h.ledger().release>0};
  negative.push({id:spec.id,before,result,afterObservedDrift,afterLexicalRestore,afterDoubleDispose});
}
{
  const h=host("basic");let getterCalls=0;
  const result=query({get state(){getterCalls++;throw Error("foreign getter");}});
  negative.push({id:"query-foreign-getter-object",result,getterCalls,ledger:h.ledger()});
}
negative.push(clonedQueryResult);

const legacyHost=host("legacy"),legacySession=await sdk.openSession(legacyHost.factory,clone(legacyHost.request));
const afterOpen={state:legacySession.state,query:query(legacySession),ledger:legacyHost.ledger()};
const legacyStream=await sdk.attachChanges(legacySession),legacyView=legacyStream.view,legacyContext=legacyStream.context;
const afterAttach={state:legacySession.state,query:query(legacySession),view:legacyView,context:legacyContext,ledger:legacyHost.ledger()};
const history=await sdk.readLocalHistory(legacySession,legacyContext,{authorize:()=>true});
const afterHistory={result:history,sameViewContext:legacyStream.view===legacyView&&legacyStream.context===legacyContext,ledger:legacyHost.ledger()};
await legacySession.dispose();await legacySession.dispose();assert(legacyHost.receivers.every(Boolean));
const legacy={id:"installed-legacy-unchanged",afterOpen,afterAttach,afterHistory,afterDoubleDispose:{
  state:legacySession.state,query:query(legacySession),ledger:legacyHost.ledger()}};

// Actual local public resolver, declared types, private subpath and exact regular installed file inventory.
const runtimeEntry=import.meta.resolve("solace-sdk");assert(runtimeEntry.endsWith("/node_modules/solace-sdk/dist/index.js"));
const types=[...readFileSync(new URL("index.d.ts",runtimeEntry),"utf8").matchAll(/\btype\s+([A-Za-z_$][A-Za-z_0-9]*)\b/g)].map(m=>m[1]).sort();
const values=Object.keys(sdk).sort(),pkg=JSON.parse(readFileSync(new URL("../package.json",runtimeEntry),"utf8"));
assert.deepEqual(values,bank.entryForecast.anticipatedFull.values);
assert.deepEqual(types,bank.entryForecast.anticipatedFull.types);
assert.deepEqual(Object.keys(pkg.exports),["."]);
const root=fileURLToPath(new URL("../",runtimeEntry)),files=[];
function inspect(dir){
  for(const name of readdirSync(dir)){
    const p=join(dir,name),st=lstatSync(p);assert(!st.isSymbolicLink());
    if(st.isDirectory())inspect(p);else{assert(st.isFile());files.push(relative(root,p));}
  }
}
inspect(root);const roles=files.filter(name=>name!==".bun-tag").sort(),manifestRoles=[...pkg.files,"package.json"].sort();
assert.deepEqual(roles,manifestRoles);
const privateSubpath=bank.packageExpected.privateSubpath;
let resolveRefused=false,importRefused=false;
try{import.meta.resolve(privateSubpath);}catch{resolveRefused=true;}
try{await import(privateSubpath);}catch{importRefused=true;}
const entry={regularRoleCount:manifestRoles.length,installedRegularRoleCount:roles.length,roles,
  valueCount:values.length,typeCount:types.length,addedValueNames:bank.packageExpected.addedValueNames.filter(name=>values.includes(name)),
  addedTypeNames:bank.packageExpected.addedTypeNames.filter(name=>types.includes(name)),privateSubpath,
  privateSubpathUnavailable:resolveRefused&&importRefused,
  forbiddenRootPrivateNamesAbsent:bank.packageExpected.forbiddenRootPrivateNamesAbsent.filter(name=>!values.includes(name)&&!types.includes(name)),
  installerTagCount:files.filter(name=>name===".bun-tag").length};
assert.equal(typeof globalThis.document,"undefined");assert.equal(typeof globalThis.window,"undefined");
const actual={positive,negative,legacy,entry};
assert.deepEqual(actual,bank.expectedObservation);
console.log(JSON.stringify({...actual,runtime:process.versions.bun?"bun":"node"}));
