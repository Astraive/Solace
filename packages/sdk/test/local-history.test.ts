import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { openSession, attachChanges, submitBatch, SDK_SESSION_CONTRACT,
  type BindingContext, type BindingDelivery, type BindingFactory, type BindingOperation, type BindingCommandReply,
  type CommandBatch, type CompactDeliveryV1, type ProjectionSnapshot, type ScopedSessionBinding, type ChangeNotification } from "../src/index.ts";
import { SDK_LOCAL_HISTORY_VERSION, readLocalHistory, replayLocalHistory, endLocalTypingRun,
  type LocalHistoryCapability, type LocalHistoryRequest, type BindingLocalHistoryReply, type LocalHistorySummary } from "../src/history.ts";

type Revision = "seed"|"changed"|"restored-original"|"restored-edited";
type Delivery = BindingDelivery<CompactDeliveryV1>;
type Ledger=Readonly<{captures:number;ordinaryInvokes:number;historyControls:number;snapshotNotifications:number;deltaNotifications:number;gapNotifications:number;detach:number;release:number}>;
const raw=readFileSync(new URL("../../../tests/fixtures/sdk/changes-v1/recording-stream-v1.json",import.meta.url));
const historyRaw=readFileSync(new URL("../../../tests/fixtures/sdk/local-history-v1/independent-expectation-v1.json",import.meta.url));
const historyBank=JSON.parse(historyRaw.toString("utf8")) as {fixtures:{projectionA:ProjectionSnapshot;projectionB:ProjectionSnapshot;
  historySummaryEmpty:LocalHistorySummary;historySummaryUndo:LocalHistorySummary;historySummaryRedo:LocalHistorySummary};
  primaryTrace:readonly {id:string;authorityRevision:Revision;heldRevision:Revision|null;expectedLedger:Ledger}[]};
const source=JSON.parse(raw.toString("utf8")) as {states:{A:{context:BindingContext,value:ProjectionSnapshot};B:{context:BindingContext,value:ProjectionSnapshot}};deliveries:{AB:Delivery}};
const ctx=(revision:Revision):BindingContext=>({documentId:source.states.A.context.documentId,lineageId:"sdk-history-recording-a",revision});
const views={ "seed":source.states.A.value,"changed":source.states.B.value,"restored-original":source.states.A.value,"restored-edited":source.states.B.value };
const summary=(revision:Revision):LocalHistorySummary=>revision==="seed"?historyBank.fixtures.historySummaryEmpty:revision==="restored-original"?historyBank.fixtures.historySummaryRedo:historyBank.fixtures.historySummaryUndo;
const mapped={kind:"mapped-caret",endpoint:{blockId:"P1",utf8Byte:5,utf16CodeUnit:5,graphemeOrdinal:5,affinity:"after",adjusted:false,lastMechanicalByte:5}} as const;
const changes={...source.deliveries.AB.value.changes,selection:mapped};
const batch:CommandBatch={context:ctx("seed"),operations:[
  {kind:"insert",parent:{kind:"block",id:"G1"},index:1,id:"G3",block:{type:"group"}},
  {kind:"insert",parent:{kind:"block",id:"G3"},index:0,id:"P3",block:{type:"paragraph",text:"solar ink",markRuns:[]}},
],selection:{kind:"caret",endpoint:{blockId:"P1",offset:{unit:"utf8-byte",position:5},affinity:"after"}},history:{kind:"command"}};
const notice:Delivery={context:ctx("changed"),value:{version:"sdk-compact-v1",baseRevision:"seed",changes}};
class Recording implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity=ctx("seed");
  declare readonly localHistory?:LocalHistoryCapability;
  revision:Revision="seed";
  captures=0;commands=0;released=0;detached=0;
  calls:LocalHistoryRequest[]=[];
  subscriber?: (event:Delivery)=>void;
  override?: (request:LocalHistoryRequest)=>BindingLocalHistoryReply|Promise<BindingLocalHistoryReply>;
  commandOverride?: () => BindingCommandReply|Promise<BindingCommandReply>;
  constructor(enabled=true){
    if(enabled)Object.defineProperty(this,"localHistory",{value:{version:SDK_LOCAL_HISTORY_VERSION,control:(r:LocalHistoryRequest)=>this.history(r)},enumerable:true,configurable:true,writable:true});
  }
  capture(){this.captures++;return {context:ctx(this.revision),value:structuredClone(views[this.revision])};}
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply|Promise<BindingCommandReply>{
    this.commands++;if(this.commandOverride)return this.commandOverride();expect(request.command).toEqual(batch);expect(request.context).toEqual(ctx("seed"));
    this.revision="changed";return {kind:"changed",context:ctx("changed"),baseRevision:"seed",changes};
  }
  subscribe(f:(event:Delivery)=>void){this.subscriber=f;return ()=>{this.detached++;this.subscriber=undefined;};}
  release(){this.released++;}
  history(request:LocalHistoryRequest):BindingLocalHistoryReply|Promise<BindingLocalHistoryReply>{
    this.calls.push(request);expect(request.context).toEqual(ctx(this.revision));
    if(this.override)return this.override(request);
    const previous=this.revision;
    if(request.action==="read")return {kind:"history-state",context:ctx(previous),baseRevision:previous,summary:summary(previous)};
    if(request.action==="end-typing-run")return {kind:"typing-run-ended",context:ctx(previous),baseRevision:previous,summary:summary(previous)};
    if((request.action==="undo"&&previous==="changed")||(request.action==="redo"&&previous==="restored-original")){
      this.revision=request.action==="undo"?"restored-original":"restored-edited";
      return {kind:"restored",direction:request.action,projection:"snapshot-required",context:ctx(this.revision),
        baseRevision:previous,summary:summary(this.revision),replay:{transactionCount:1,recordCount:2,rootTouched:false},selection:mapped};
    }
    return {kind:"empty-history",direction:request.action,context:ctx(previous),baseRevision:previous,summary:summary(previous)};
  }
}
function factory(port:Recording):BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>{
  return {contract:SDK_SESSION_CONTRACT,profile:"recording-local-history-v1",open:()=>port};
}
async function setup(port=new Recording()){
  const session=await openSession(factory(port),{kind:"open",documentId:ctx("seed").documentId,input:null});
  const stream=await attachChanges(session);const notifications:ChangeNotification[]=[];stream.subscribe(x=>notifications.push(x));
  return {port,session,stream,notifications};
}
test("recording owner explicit state/empty/edit/undo/recover/redo/recover with no inferred compact",async()=>{
  expect(createHash("sha256").update(raw).digest("hex")).toBe("91d421478b57361cdff57756515dbb815d9fb7b1e268f7246ee47d5c8e6a1183");
  expect(createHash("sha256").update(historyRaw).digest("hex")).toBe("482cbce7632e8a2da4e5c0e0a874dbe6ac085a484e1f38f11d33ef74c1be13e9");
  expect(historyBank.fixtures.projectionA).toEqual(views.seed);expect(historyBank.fixtures.projectionB).toEqual(views.changed);
  const {port,session,stream,notifications}=await setup();
  const trace:unknown[]=[];
  const stage=(i:number)=>{
    const expected=historyBank.primaryTrace[i]!;
    const ledger={captures:port.captures,ordinaryInvokes:port.commands,historyControls:port.calls.length,
      snapshotNotifications:notifications.filter(n=>n.kind==="snapshot").length,deltaNotifications:notifications.filter(n=>n.kind==="delta").length,
      gapNotifications:notifications.filter(n=>n.kind==="resnapshot-required").length,detach:port.detached,release:port.released};
    expect(port.revision).toBe(expected.authorityRevision);
    expect(stream.context?.revision??null).toBe(expected.heldRevision);
    expect(ledger).toEqual(expected.expectedLedger);
    trace.push({id:expected.id,authorityRevision:port.revision,heldRevision:stream.context?.revision??null,ledger});
  };
  stage(0);
  expect((await readLocalHistory(session,ctx("seed"))).kind).toBe("history-state");stage(1);
  expect((await replayLocalHistory(session,ctx("seed"),"undo")).kind).toBe("empty-history");stage(2);
  expect((await replayLocalHistory(session,ctx("seed"),"redo")).kind).toBe("empty-history");stage(3);
  expect((await submitBatch(session,batch)).kind).toBe("changed");stage(4);
  expect(stream.view).toEqual(views.changed);expect(port.captures).toBe(1);
  const b=stream.view,held=stream.context;
  const state=await readLocalHistory(session,ctx("changed"));expect(state.kind).toBe("history-state");
  if(state.kind==="history-state"){expect(state.summary).toEqual(summary("changed"));expect(state.projection).toBe("current");}stage(5);
  const undone=await replayLocalHistory(session,ctx("changed"),"undo");
  expect(undone.kind).toBe("restored");
  if(undone.kind==="restored"){expect(undone.selection).toEqual(mapped);expect(undone.summary).toEqual(summary("restored-original"));expect(undone.replay).toEqual({transactionCount:1,recordCount:2,rootTouched:false});}
  expect(stream.view).toBe(b);expect(stream.context).toBe(held);expect(stream.state).toBe("needs-snapshot");stage(6);
  const before=port.calls.length;
  expect(await readLocalHistory(session,ctx("restored-original"))).toEqual({kind:"host-refused",reason:"not-ready"});
  expect(await replayLocalHistory(session,ctx("changed"),"undo")).toEqual({kind:"host-refused",reason:"not-ready"});
  expect(port.calls.length).toBe(before);stage(7);
  await stream.recover();expect(stream.view).toEqual(views["restored-original"]);expect(stream.context).toEqual(ctx("restored-original"));stage(8);
  expect((await readLocalHistory(session,ctx("restored-original"))).kind).toBe("history-state");stage(9);
  expect((await replayLocalHistory(session,ctx("restored-original"),"undo")).kind).toBe("empty-history");stage(10);
  const original=stream.view,originalHeld=stream.context;
  const redone=await replayLocalHistory(session,ctx("restored-original"),"redo");expect(redone.kind).toBe("restored");
  expect(stream.view).toBe(original);expect(stream.context).toBe(originalHeld);expect(stream.state).toBe("needs-snapshot");stage(11);
  await stream.recover();expect(stream.view).toEqual(views["restored-edited"]);expect(stream.context).toEqual(ctx("restored-edited"));stage(12);
  expect((await readLocalHistory(session,ctx("restored-edited"))).kind).toBe("history-state");stage(13);
  expect((await endLocalTypingRun(session,ctx("restored-edited"))).kind).toBe("typing-run-ended");stage(14);
  expect((await replayLocalHistory(session,ctx("restored-edited"),"redo")).kind).toBe("empty-history");stage(15);
  expect(notifications.map(x=>x.kind)).toEqual(["snapshot","delta","resnapshot-required","snapshot","resnapshot-required","snapshot"]);
  expect([port.captures,port.commands,port.calls.length]).toEqual([3,1,11]);
  await session.dispose();await session.dispose();expect([port.detached,port.released]).toEqual([1,1]);stage(16);
  console.log("SDK_LOCAL_HISTORY_RECORDING_ACTUAL",JSON.stringify(trace));
});
test("legacy unsupported, forged owner and wrong scope/cancel/auth do not enter capability",async()=>{
  const old=await setup(new Recording(false));expect(await readLocalHistory(old.session,ctx("seed"))).toEqual({kind:"host-refused",reason:"history-unavailable"});
  expect(old.port.calls.length).toBe(0);await old.session.dispose();
  const {port,session,stream}=await setup();
  let touches=0;
  const trap=()=>{touches++;throw Error("forged session access");};
  const fake=new Proxy(session,{get:trap,has:trap,ownKeys:trap,getPrototypeOf:trap,getOwnPropertyDescriptor:trap});
  expect(await readLocalHistory(fake,ctx("seed"))).toEqual({kind:"host-refused",reason:"foreign-session"});
  expect(touches).toBe(0);
  const same=stream.view;
  expect(await readLocalHistory(session,{...ctx("seed"),lineageId:"foreign"})).toEqual({kind:"host-refused",reason:"scope-mismatch"});
  expect(await replayLocalHistory(session,ctx("changed"),"undo")).toEqual({kind:"host-refused",reason:"wrong-revision"});
  expect(await endLocalTypingRun(session,ctx("seed"),{authorize:()=>false})).toEqual({kind:"host-refused",reason:"unauthorized"});
  expect(await replayLocalHistory(session,ctx("seed"),"undo",{cancelled:()=>true})).toEqual({kind:"host-refused",reason:"cancelled"});
  expect(port.calls.length).toBe(0);expect(stream.view).toBe(same);await session.dispose();
});

test("throwing structural caller envelopes refuse before authority without an invented fence",async()=>{
  const {port,session,stream,notifications}=await setup(),prior=stream.view,held=stream.context;
  let traps=0;
  const trap=()=>{traps++;throw Error("untrusted structural envelope");};
  for(const handler of [{getPrototypeOf:trap},{ownKeys:trap},{getOwnPropertyDescriptor:trap}]){
    const badContext=new Proxy(ctx("seed"),handler);
    const badOptions=new Proxy({authorize:()=>true},handler);
    expect(await readLocalHistory(session,badContext)).toEqual({kind:"host-refused",reason:"invalid-envelope"});
    expect(await replayLocalHistory(session,ctx("seed"),"undo",badOptions)).toEqual({kind:"host-refused",reason:"invalid-envelope"});
    expect(stream.view).toBe(prior);expect(stream.context).toBe(held);expect(stream.state).toBe("ready");
    expect(notifications.map(x=>x.kind)).toEqual(["snapshot"]);
    expect([port.calls.length,port.commands,port.captures]).toEqual([0,0,1]);
  }
  expect(traps).toBe(6);
  expect((await readLocalHistory(session,ctx("seed"))).kind).toBe("history-state");
  expect(port.calls.length).toBe(1);await session.dispose();
});
const requestOpen = {kind:"open",documentId:ctx("seed").documentId,input:null} as const;
test("absent and explicitly undefined capability do not probe or block ordinary commands",async()=>{
  for(const explicit of [false,true]){
    const port=new Recording(false);
    if(explicit)Object.defineProperty(port,"localHistory",{value:undefined,enumerable:true});
    const {session,stream}=await setup(port),old=stream.view;
    expect(await readLocalHistory(session,ctx("seed"))).toEqual({kind:"host-refused",reason:"history-unavailable"});
    expect(await replayLocalHistory(session,ctx("seed"),"undo")).toEqual({kind:"host-refused",reason:"history-unavailable"});
    expect(await endLocalTypingRun(session,ctx("seed"))).toEqual({kind:"host-refused",reason:"history-unavailable"});
    expect(port.calls.length).toBe(0);expect(stream.view).toBe(old);
    expect((await submitBatch(session,batch)).kind).toBe("changed");expect(stream.view).toEqual(views.changed);
    await session.dispose();expect(port.released).toBe(1);
  }
});
test("invalid claimed capability fails open, no getter/authority calls and one owned release",async()=>{
  let access=0;const trap=()=>{access++;throw Error("getters prohibited");};
  for(const mode of ["own-accessor","inherited-accessor","inherited-data","version-accessor","control-accessor","wrong-version","extra","nonfunction"]){
    const port=new Recording(false);
    const value={version:SDK_LOCAL_HISTORY_VERSION,control:()=>{access++;throw Error("not invoked");}};
    if(mode==="own-accessor")Object.defineProperty(port,"localHistory",{get:trap});
    else if(mode==="inherited-accessor"||mode==="inherited-data"){
      const prototype=Object.create(Object.getPrototypeOf(port));
      Object.defineProperty(prototype,"localHistory",mode==="inherited-accessor"?{get:trap}:{value});
      Object.setPrototypeOf(port,prototype);
    }else{
      const candidate:object=mode==="version-accessor"?Object.defineProperty({...value},"version",{get:trap}):
        mode==="control-accessor"?Object.defineProperty({...value},"control",{get:trap}):
        mode==="wrong-version"?{...value,version:"sdk-local-history-v2"}:
        mode==="extra"?{...value,extra:1}:{...value,control:0};
      Object.defineProperty(port,"localHistory",{value:candidate});
    }
    await expect(openSession(factory(port),requestOpen)).rejects.toThrow("invalid-binding");
    expect([port.released,port.detached,port.calls.length,access]).toEqual([1,0,0,0]);
  }
});
test("exact receiver and method captured once, lexical equal independent session does not select foreign owner",async()=>{
  const p=new Recording(false),q=new Recording();
  let original=0,replacement=0,receiverExact=false;
  const capability={version:SDK_LOCAL_HISTORY_VERSION,control(this:object,request:LocalHistoryRequest):BindingLocalHistoryReply{
    receiverExact=this===capability;original++;
    return {kind:"history-state",context:request.context,baseRevision:request.context.revision,summary:summary("seed")};
  }};
  Object.defineProperty(p,"localHistory",{value:capability,writable:true});
  const a=await setup(p),b=await setup(q);
  capability.control=()=>{replacement++;throw Error("replacement");};
  Object.defineProperty(p,"localHistory",{value:{version:SDK_LOCAL_HISTORY_VERSION,control:capability.control}});
  expect(a.stream.context).toEqual(b.stream.context);
  const result=await readLocalHistory(a.session,b.stream.context!);
  expect(result.kind).toBe("history-state");
  if(result.kind==="history-state"){expect(result.summary).toEqual(summary("seed"));expect(result.projection).toBe("current");}
  expect([original,replacement,receiverExact,q.calls.length]).toEqual([1,0,true,0]);
  expect((await readLocalHistory(b.session,a.stream.context!)).kind).toBe("history-state");
  expect([original,q.calls.length]).toEqual([1,1]);
  await a.session.dispose();await b.session.dispose();
});
function deferred<T>(){let resolve!:(value:T)=>void;const promise=new Promise<T>(r=>{resolve=r;});return {promise,resolve};}
test("readiness, invalid action, busy ordinary owner and disposal are pre-entry finite",async()=>{
  const port=new Recording();
  const session=await openSession(factory(port),requestOpen);
  expect(await readLocalHistory(session,ctx("seed"))).toEqual({kind:"host-refused",reason:"not-ready"});
  const stream=await attachChanges(session);
  expect(await replayLocalHistory(session,ctx("seed"),"inverse" as "undo")).toEqual({kind:"host-refused",reason:"invalid-envelope"});
  expect(await readLocalHistory(session,null as unknown as BindingContext)).toEqual({kind:"host-refused",reason:"invalid-envelope"});
  const wait=deferred<BindingCommandReply>(),entered=deferred<void>();
  port.commandOverride=()=>{entered.resolve();return wait.promise;};
  const pending=submitBatch(session,batch);await entered.promise;
  expect(await readLocalHistory(session,ctx("seed"))).toEqual({kind:"host-refused",reason:"busy"});
  wait.resolve({kind:"no-change",context:ctx("seed"),baseRevision:"seed",changes:{rootListChanged:false,affectedIds:[],records:[],selection:{kind:"unrequested"}}});
  expect((await pending).kind).toBe("no-change");expect(port.calls.length).toBe(0);expect(stream.state).toBe("ready");
  await session.dispose();
  expect(await readLocalHistory(session,ctx("seed"))).toEqual({kind:"host-refused",reason:"disposed"});expect(port.calls.length).toBe(0);
});
test("definite no-commit preserves current view, true stale authority refusal fences without false context",async()=>{
  const a=await setup();const old=a.stream.view;
  a.port.override=()=>({kind:"not-committed",diagnostic:{code:"fixture-definite-refusal",phase:"core"}});
  expect(await replayLocalHistory(a.session,ctx("seed"),"undo")).toEqual({kind:"not-committed",diagnostic:{code:"fixture-definite-refusal",phase:"core"},projection:"current"});
  expect(a.stream.view).toBe(old);expect(a.notifications.map(x=>x.kind)).toEqual(["snapshot"]);
  expect(a.port.calls.length).toBe(1);await a.session.dispose();
  const b=await setup(),prior=b.stream.view;
  const diagnostic={code:"dispatch-rejected",phase:"core",class:"stale-revision",reason:"base-revision-mismatch",profile:"core-validation-v1"} as const;
  b.port.override=()=>({kind:"rejected",context:null,baseRevision:"seed",diagnostic});
  expect(await replayLocalHistory(b.session,ctx("seed"),"undo")).toEqual({kind:"rejected",context:null,baseRevision:"seed",diagnostic,projection:"snapshot-required"});
  expect(b.stream.view).toBe(prior);expect(b.notifications.map(x=>x.kind)).toEqual(["snapshot","resnapshot-required"]);
  expect([b.port.calls.length,b.port.commands,b.port.captures]).toEqual([1,0,1]);await b.session.dispose();
});
test("malformed or interrupted authority handoffs never fabricate acceptance or retry",async()=>{
  const restored={kind:"restored",direction:"undo",projection:"snapshot-required",context:ctx("restored-original"),baseRevision:"seed",
    summary:summary("restored-original"),replay:{transactionCount:1,recordCount:2,rootTouched:false},selection:mapped} as const;
  const rows:unknown[]=[
    {...restored,context:ctx("seed")},
    {kind:"empty-history",direction:"undo",context:ctx("changed"),baseRevision:"seed",summary:summary("seed")},
    {...restored,direction:"redo"},
    {...restored,context:{...ctx("restored-original"),lineageId:"another"}},
    {...restored,summary:{...summary("restored-original"),redoGroups:101}},
    {...restored,summary:{...summary("restored-original"),redoTop:null}},
    {...restored,selection:{kind:"unresolved",affected:[{role:"caret",reason:"invented"}],surviving:null}},
    {...restored,replay:null},
    {...restored,summary:null,selection:null},
    null,
  ];
  for(const row of rows){
    const {port,session,stream,notifications}=await setup(),prior=stream.view;
    port.override=()=>row as BindingLocalHistoryReply;
    const result=await replayLocalHistory(session,ctx("seed"),"undo");
    expect(result.kind).toBe("outcome-uncertain");if(result.kind==="outcome-uncertain")expect(result.projection).toBe("snapshot-required");
    expect(port.calls.length).toBe(1);expect(stream.view).toBe(prior);expect(stream.state).toBe("needs-snapshot");
    expect(notifications.map(x=>x.kind)).toEqual(["snapshot","resnapshot-required"]);
    expect([port.commands,port.captures]).toEqual([0,1]);await session.dispose();
  }
  const {port,session,stream,notifications}=await setup();const prior=stream.view;
  port.override=()=>{port.revision="restored-original";throw Error("actual unknown reply");};
  expect((await replayLocalHistory(session,ctx("seed"),"undo")).kind).toBe("outcome-uncertain");
  expect(port.calls.length).toBe(1);expect(stream.view).toBe(prior);expect(notifications.map(x=>x.kind)).toEqual(["snapshot","resnapshot-required"]);
  await session.dispose();
});
test("accepted metadata-null recovery preserves real successor without fabricated metadata",async()=>{
  const {port,session,stream,notifications}=await setup(),prior=stream.view;
  const restored={kind:"restored",direction:"undo",projection:"snapshot-required",context:ctx("restored-original"),
    baseRevision:"seed",summary:null,replay:null,selection:null} as const;
  port.override=()=>{port.revision="restored-original";return restored;};
  expect(await replayLocalHistory(session,ctx("seed"),"undo")).toEqual(restored);
  expect(stream.view).toBe(prior);expect(stream.state).toBe("needs-snapshot");
  expect(notifications.map(x=>x.kind)).toEqual(["snapshot","resnapshot-required"]);
  expect([port.calls.length,port.captures,port.commands]).toEqual([1,1,0]);await session.dispose();
});
test("pending read crossed actual notice is not current; pending real boundary preserved but fenced",async()=>{
  for(const action of ["read","end-typing-run"] as const){
    const {port,session,stream,notifications}=await setup(),prior=stream.view;
    const wait=deferred<BindingLocalHistoryReply>(),entered=deferred<void>();
    port.override=()=>{entered.resolve();return wait.promise;};
    const pending=action==="read"?readLocalHistory(session,ctx("seed")):endLocalTypingRun(session,ctx("seed"));await entered.promise;
    port.revision="changed";port.subscriber?.(notice);
    wait.resolve({kind:action==="read"?"history-state":"typing-run-ended",context:ctx("seed"),baseRevision:"seed",summary:summary("seed")});
    const result=await pending;
    if(action==="read")expect(result).toEqual({kind:"host-refused",reason:"not-current"});
    else expect(result).toEqual({kind:"typing-run-ended",context:ctx("seed"),baseRevision:"seed",summary:summary("seed"),projection:"snapshot-required"});
    expect(stream.view).toBe(prior);expect(stream.state).toBe("needs-snapshot");
    expect(notifications.map(x=>x.kind)).toEqual(["snapshot","resnapshot-required"]);expect(port.calls.length).toBe(1);
    await session.dispose();
  }
});
test("post-reply actual ordinary notice is handled; prior read not current",async()=>{
  const {port,session,stream,notifications}=await setup();
  port.override=()=>{
    queueMicrotask(()=>queueMicrotask(()=>{port.revision="changed";port.subscriber?.(notice);}));
    return {kind:"history-state",context:ctx("seed"),baseRevision:"seed",summary:summary("seed")};
  };
  expect(await readLocalHistory(session,ctx("seed"))).toEqual({kind:"host-refused",reason:"not-current"});
  expect(stream.context).toEqual(ctx("changed"));expect(stream.view).toEqual(views.changed);
  expect(notifications.map(x=>x.kind)).toEqual(["snapshot","delta"]);expect([port.calls.length,port.captures]).toEqual([1,1]);
  await session.dispose();
});
test("dispose after true authority entry returns no stale read and never rewrites real restored disposition",async()=>{
  for(const action of ["read","undo"] as const){
    const {port,session,stream,notifications}=await setup();
    const wait=deferred<BindingLocalHistoryReply>(),entered=deferred<void>();
    port.override=()=>{entered.resolve();return wait.promise;};
    const pending=action==="read"?readLocalHistory(session,ctx("seed")):replayLocalHistory(session,ctx("seed"),"undo");
    await entered.promise;const disposing=session.dispose();
    const result=action==="read"?{kind:"history-state",context:ctx("seed"),baseRevision:"seed",summary:summary("seed")} as const:
      {kind:"restored",direction:"undo",projection:"snapshot-required",context:ctx("restored-original"),baseRevision:"seed",summary:null,replay:null,selection:null} as const;
    wait.resolve(result);
    if(action==="read")expect(await pending).toEqual({kind:"host-refused",reason:"not-current"});
    else {if(result.kind!=="restored")throw Error("recorded replay");expect(await pending).toEqual(result);}
    await disposing;expect(stream.state).toBe("disposed");expect(notifications.map(x=>x.kind)).toEqual(["snapshot"]);
    expect([port.calls.length,port.released,port.detached]).toEqual([1,1,1]);
  }
});
