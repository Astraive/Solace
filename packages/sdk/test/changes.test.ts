import { expect, test } from "bun:test";
import {
  SDK_SESSION_CONTRACT, openSession, submitBatch, attachChanges,
  type BindingContext, type BindingDelivery, type BindingSnapshot,
  type CommandBatch, type BindingCommandReply, type CompactChangeSet,
  type CompactDeliveryV1, type ProjectionSnapshot, type ChangeNotification,
  type ScopedSessionBinding, type BindingFactory,
} from "../src/index.ts";

const ctx = (revision: string): BindingContext => ({documentId:"doc",lineageId:"lineage",revision});
const empty = { rootListChanged:false, affectedIds:[], records:[], selection:{kind:"unrequested"} } as const;
const p = {id:"P1",type:"paragraph",headingLevel:0,text:"aéz",markRuns:[{startByte:1,endByte:3,marks:["bold"]}],properties:[],childIds:[]} as const;
const q = {id:"Q",type:"paragraph",headingLevel:0,text:"untouched",markRuns:[],properties:[],childIds:[]} as const;
const g = {id:"G",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:["P1"]} as const;
const seed: ProjectionSnapshot = {rootChildIds:["G","Q"],blocks:[g,p,q]};
const changed: CompactChangeSet = {rootListChanged:false,affectedIds:["P1"],records:[{
  kind:"TextSplice",id:"P1",startByte:1,endByte:3,insertedText:"🌱",markAdjustments:[{startByte:1,endByte:5,runs:[{startByte:1,endByte:5,marks:["bold"]}]}],
}],selection:{kind:"unrequested"}};
const after: ProjectionSnapshot = {rootChildIds:["G","Q"],blocks:[g,{...p,text:"a🌱z",markRuns:[{startByte:1,endByte:5,marks:["bold"]}]},q]};
const delivery = (base: string, next: string, changes: CompactChangeSet): BindingDelivery<CompactDeliveryV1> =>
  ({context:ctx(next),value:{version:"sdk-compact-v1",baseRevision:base,changes}});
const batch = (revision:string): CommandBatch => ({context:ctx(revision),operations:[{kind:"replace-text",id:"P1",startByte:1,endByte:3,text:"🌱"}],
  selection:{kind:"unrequested"},history:{kind:"command"}});
class Binding implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity = ctx("a");
  current = ctx("a");
  view = seed;
  captures=0; calls=0; detached=0; released=0;
  listener?: (e:BindingDelivery<CompactDeliveryV1>)=>void;
  captureOverride?: () => Promise<BindingSnapshot<ProjectionSnapshot>>;
  commandReply?: BindingCommandReply;
  notifyDuringCommand?: BindingDelivery<CompactDeliveryV1>;
  async capture() { this.captures++; return this.captureOverride ? await this.captureOverride() : {context:this.current,value:this.view}; }
  invoke() { this.calls++; if(this.notifyDuringCommand) this.listener?.(this.notifyDuringCommand);
    if(this.commandReply) return this.commandReply;
    return {kind:"no-change",context:this.current,baseRevision:this.current.revision,changes:empty} as const; }
  subscribe(listener:(event:BindingDelivery<CompactDeliveryV1>)=>void) {this.listener=listener;return ()=>{this.detached++;this.listener=undefined;};}
  release(){this.released++;}
  emit(event:BindingDelivery<CompactDeliveryV1>){this.listener?.(event);}
}
async function setup() {
  const port=new Binding();
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"literal-projection-v1",open:()=>port};
  const session=await openSession(factory,{kind:"open",documentId:"doc",input:null});
  const stream=await attachChanges(session);
  const notifications:ChangeNotification[]=[];
  const unsubscribe=stream.subscribe(event=>notifications.push(event));
  return {port,session,stream,notifications,unsubscribe};
}
test("authoritative command result and matching delivery install exactly one compact successor",async()=>{
  const {port,session,stream,notifications}=await setup();
  const before=stream.view!;
  const untouched=before.blocks.find(b=>b.id==="Q");
  port.current=ctx("b");port.view=after;
  port.commandReply={kind:"changed",context:ctx("b"),baseRevision:"a",changes:changed};
  port.notifyDuringCommand=delivery("a","b",changed);
  expect((await submitBatch(session,batch("a"))).kind).toBe("changed");
  expect(stream.context).toEqual(ctx("b"));
  expect(stream.view).toEqual(after);
  expect(stream.view!.blocks.find(b=>b.id==="Q")).toBe(untouched);
  expect(before).toEqual(seed);
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","delta"]);
  expect(port.captures).toBe(1); expect(port.calls).toBe(1);
  port.emit(delivery("a","b",changed));
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","delta"]);
  expect(session.state).toBe("ready");
  await session.dispose();
});
test("gap signals once, suppresses later events and explicit fresh recovery installs current whole state",async()=>{
  const {port,session,stream,notifications}=await setup();
  port.current=ctx("c");port.view=after;
  port.emit(delivery("b","c",changed));
  port.emit(delivery("c","d",changed));
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  expect(stream.context).toEqual(ctx("a")); expect(stream.view).toEqual(seed);
  expect((await submitBatch(session,batch("a"))).kind).toBe("host-refused");
  expect(port.calls).toBe(0);
  await stream.recover();
  expect(stream.context).toEqual(ctx("c")); expect(stream.view).toEqual(after);
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required","snapshot"]);
  expect(port.captures).toBe(2);
  await session.dispose();
});
test("unsubscribe during notification suppresses later listener; reentrant dispatch cannot enter authority",async()=>{
  const {port,session,stream}=await setup();
  let second=0; let remove=()=>{}; let queued:Promise<unknown>|undefined;
  stream.subscribe(e=>{if(e.kind==="delta"){remove();queued=submitBatch(session,batch("b"));}});
  remove=stream.subscribe(e=>{if(e.kind==="delta")second++;});
  port.emit(delivery("a","b",changed));
  expect(second).toBe(0);
  expect(await queued).toEqual({kind:"host-refused",reason:"busy"});
  expect(port.calls).toBe(0);
  await session.dispose(); await session.dispose();
  expect(port.detached).toBe(1);expect(port.released).toBe(1);
});
test("capture crossing notification refuses partial new snapshot and requires explicit reattachment",async()=>{
  const {port,session,stream,notifications}=await setup();
  port.captureOverride=async()=>{port.emit(delivery("a","b",changed));return {context:ctx("b"),value:after};};
  await expect(stream.recover()).rejects.toThrow("baseline-refused");
  expect(stream.context).toEqual(ctx("a")); expect(stream.view).toEqual(seed);
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  port.captureOverride=undefined;port.current=ctx("b");port.view=after;
  await stream.recover();expect(stream.view).toEqual(after);
  await session.dispose();
});
test("late malformed record, wrong affected summary and conflicting duplicate fence without partial install",async()=>{
  const {port,session,stream,notifications}=await setup();
  const before=stream.view;
  const bad:CompactChangeSet={...changed,affectedIds:["P1","missing"],records:[...changed.records,
    {kind:"Move",id:"missing",oldParent:null,oldIndex:0,newParent:"G",newIndex:0}]};
  port.emit(delivery("a","b",bad));
  expect(stream.view).toBe(before);expect(stream.context).toEqual(ctx("a"));
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  await stream.recover();
  port.emit(delivery("a","b",{...changed,affectedIds:["Q"]}));
  expect(stream.context).toEqual(ctx("a"));
  await stream.recover();
  port.emit(delivery("a","b",changed));
  expect(stream.context).toEqual(ctx("b"));
  const installed=stream.view;
  port.emit(delivery("a","b",{...changed,records:[{kind:"TextSplice",id:"P1",startByte:1,endByte:3,insertedText:"X",markAdjustments:[]}]}));
  expect(stream.view).toBe(installed);
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required","snapshot","resnapshot-required","snapshot","delta","resnapshot-required"]);
  await session.dispose();
});

test("projection invalidation never rewrites a known accepted authority result, nor retries",async()=>{
  const {port,session,stream,notifications}=await setup();
  port.commandReply={kind:"changed",context:ctx("b"),baseRevision:"a",changes:{...changed,affectedIds:["Q"]}};
  expect((await submitBatch(session,batch("a"))).kind).toBe("changed");
  expect(session.state).toBe("fenced-needs-snapshot");expect(stream.context).toEqual(ctx("a"));
  expect(port.calls).toBe(1);expect(port.captures).toBe(1);
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  await session.dispose();
});

test("initial synchronous subscriber delivery fences reentrant notification without callback recursion",async()=>{
  const {port,session,stream,notifications}=await setup();
  let depth=0, max=0;
  const events:string[]=[];
  stream.subscribe(e=>{
    depth++;max=Math.max(max,depth);events.push(e.kind);
    if(e.kind==="snapshot")port.emit(delivery("a","b",changed));
    depth--;
  });
  expect(max).toBe(1);
  expect(events).toEqual(["snapshot","resnapshot-required"]);
  expect(stream.context).toEqual(ctx("a"));expect(stream.state).toBe("needs-snapshot");
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  await session.dispose();
});

test("one disposed subscriber during delivery cannot publish to remaining former subscribers",async()=>{
  const {port,session,stream}=await setup();
  let late=0, closed:Promise<void>|undefined;
  stream.subscribe(e=>{if(e.kind==="delta")closed=session.dispose();});
  stream.subscribe(e=>{if(e.kind==="delta")late++;});
  const prior=stream.view!;
  port.emit(delivery("a","b",changed));await closed;
  expect(late).toBe(0);expect(stream.state).toBe("disposed");
  expect(stream.view).toBeNull();expect(stream.context).toBeNull();expect(prior).toEqual(seed);
  expect(()=>stream.subscribe(()=>{})).toThrow("disposed");
  expect(port.released).toBe(1);expect(port.detached).toBe(1);
});

test("throwing observer is detached; another receives contiguous events with no implicit capture",async()=>{
  const {port,session,stream,notifications}=await setup();
  let failed=0;
  stream.subscribe(e=>{if(e.kind==="delta"){failed++;throw Error("observer");}});
  port.emit(delivery("a","b",changed));
  port.emit(delivery("b","c",{...changed,records:[{kind:"TextSplice",id:"P1",startByte:1,endByte:5,insertedText:"é",markAdjustments:[]}]}));
  expect(failed).toBe(1);expect(stream.context).toEqual(ctx("c"));
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","delta","delta"]);
  expect(port.captures).toBe(1);await session.dispose();
});
test("nested insertion and after-detach move maintain canonical flat preorder and untouched rows",async()=>{
  const {port,session,stream,notifications}=await setup();
  const prior=stream.view!;
  const inserted={...empty,affectedIds:["G2","G","P2"],records:[
    {kind:"Insert",id:"G2",parent:"G",index:1,block:{type:"group",headingLevel:0,text:"",markRuns:[]}},
    {kind:"Insert",id:"P2",parent:"G2",index:0,block:{type:"paragraph",headingLevel:0,text:"new",markRuns:[]}},
  ]} as const;
  port.emit(delivery("a","b",inserted));
  expect(stream.view!.blocks.map(b=>b.id)).toEqual(["G","P1","G2","P2","Q"]);
  port.emit(delivery("b","c",{...empty,rootListChanged:true,affectedIds:["G2","G"],records:[
    {kind:"Move",id:"G2",oldParent:"G",oldIndex:1,newParent:null,newIndex:2},
  ]}));
  expect(stream.view!.rootChildIds).toEqual(["G","Q","G2"]);
  expect(stream.view!.blocks.map(b=>b.id)).toEqual(["G","P1","Q","G2","P2"]);
  expect(stream.view!.blocks.find(b=>b.id==="Q")).toBe(prior.blocks[2]);
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","delta","delta"]);
  expect(port.captures).toBe(1);await session.dispose();
});

test("malformed snapshot shape and noncanonical forest order cannot become ready",async()=>{
  const {port,session,stream,notifications}=await setup();
  const prior=stream.view;
  port.view={...seed,blocks:[p,g,q]};
  await expect(stream.recover()).rejects.toThrow("baseline-refused");
  expect(stream.view).toBe(prior);
  expect(stream.state).toBe("needs-snapshot");
  port.view={...seed,blocks:[...seed.blocks,{...p,id:"orphan"}]};
  await expect(stream.recover()).rejects.toThrow("baseline-refused");
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  await session.dispose();
});

test("attachment takes fresh current snapshot, never admits a foreign-lineage delivery",async()=>{
  const {port,session,stream,notifications}=await setup();
  port.emit({...delivery("a","b",changed),context:{...ctx("b"),lineageId:"another"}});
  expect(stream.state).toBe("needs-snapshot");expect(stream.view).toEqual(seed);
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  await session.dispose();
});
test("aggregate in-flight projection delivery budget refuses before unbounded queue retention",async()=>{
  const {port,session,stream,notifications}=await setup();
  const large={...changed,records:[{kind:"TextSplice",id:"P1",startByte:1,endByte:3,
    insertedText:"a".repeat(9*1024*1024),markAdjustments:[]}]} as const;
  const states:string[]=[];
  port.invoke=()=>{
    port.calls++;
    port.emit(delivery("a","b",large)); states.push(session.state);
    port.emit(delivery("a","b",large)); states.push(session.state);
    return {kind:"no-change",context:ctx("a"),baseRevision:"a",changes:empty} as const;
  };
  expect((await submitBatch(session,batch("a"))).kind).toBe("no-change");
  expect(states).toEqual(["ready","fenced-needs-snapshot"]);
  expect(stream.context).toEqual(ctx("a"));
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  await session.dispose();
});
test("failed subscriber receives its own one recovery notice and detaches without fencing healthy peers",async()=>{
  const {port,session,stream,notifications}=await setup();
  const local:ChangeNotification[]=[];
  stream.subscribe(e=>{local.push(e);if(e.kind==="delta")throw Error("failed observer");});
  port.emit(delivery("a","b",changed));
  expect(local.map(e=>e.kind)).toEqual(["snapshot","delta","resnapshot-required"]);
  expect(local.at(-1)).toEqual({kind:"resnapshot-required",heldContext:ctx("a"),reason:"subscriber-failure"});
  expect(stream.state).toBe("ready");expect(notifications.map(e=>e.kind)).toEqual(["snapshot","delta"]);
  port.emit(delivery("b","c",{...changed,records:[{kind:"TextSplice",id:"P1",startByte:1,endByte:5,insertedText:"é",markAdjustments:[]}]}));
  expect(local).toHaveLength(3);expect(stream.context).toEqual(ctx("c"));
  const reattached:ChangeNotification[]=[];
  stream.subscribe(e=>reattached.push(e));
  expect(reattached).toEqual([{kind:"snapshot",context:ctx("c"),view:stream.view!}]);
  expect(port.captures).toBe(1);await session.dispose();
});
test("async subscriber cannot retain an unbounded in-flight delivery queue",async()=>{
  const {port,session,stream}=await setup();
  const local:ChangeNotification[]=[];
  stream.subscribe(e=>{local.push(e);if(e.kind==="delta")return new Promise<void>(()=>{});});
  port.emit(delivery("a","b",changed));
  expect(local.map(e=>e.kind)).toEqual(["snapshot","delta","resnapshot-required"]);
  expect(local.at(-1)).toEqual({kind:"resnapshot-required",heldContext:ctx("a"),reason:"subscriber-failure"});
  expect(stream.state).toBe("ready");await session.dispose();
});
test("gap callback never runs inside the binding authority call or capture",async()=>{
  const {port,session,stream}=await setup();
  let inside=false;const observed:boolean[]=[];
  stream.subscribe(e=>{if(e.kind==="resnapshot-required")observed.push(inside);});
  port.invoke=()=>{
    inside=true;
    port.emit({context:ctx("b"),value:{version:"bad",baseRevision:"a",changes:changed}} as unknown as BindingDelivery<CompactDeliveryV1>);
    inside=false;
    return {kind:"no-change",context:ctx("a"),baseRevision:"a",changes:empty};
  };
  expect((await submitBatch(session,batch("a"))).kind).toBe("no-change");
  expect(observed).toEqual([false]);
  await stream.recover();
  port.captureOverride=async()=>{
    inside=true;port.emit(delivery("a","b",changed));inside=false;
    return {context:ctx("b"),value:after};
  };
  await expect(stream.recover()).rejects.toThrow("baseline-refused");
  expect(observed).toEqual([false,false]);await session.dispose();
});
test("oversize direct accepted handoff retains genuine outcome but never advances held projection",async()=>{
  const {port,session,stream,notifications}=await setup();
  const oversized={...changed,records:[{kind:"TextSplice",id:"P1",startByte:1,endByte:3,
    insertedText:"a".repeat(16*1024*1024),markAdjustments:[]}]} as const;
  port.commandReply={kind:"changed",context:ctx("b"),baseRevision:"a",changes:oversized};
  const reply=await submitBatch(session,batch("a"));
  expect(reply.kind).toBe("changed");
  expect(stream.context).toEqual(ctx("a"));expect(stream.state).toBe("needs-snapshot");
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  expect(port.calls).toBe(1);expect(port.captures).toBe(1);
  await session.dispose();
});
test("revision identities remain exact opaque strings, and scalar-interior or unsupported records require recovery",async()=>{
  const {port,session,stream,notifications}=await setup();
  port.current=ctx("9007199254740993");await stream.recover();
  port.emit(delivery("9007199254740993","9007199254740992",{...changed,records:[
    {kind:"TextSplice",id:"P1",startByte:2,endByte:3,insertedText:"x",markAdjustments:[]},
  ]}));
  expect(stream.context).toEqual(ctx("9007199254740993"));expect(stream.view).toEqual(seed);
  await stream.recover();
  port.emit(delivery("9007199254740993","9007199254740992",changed));
  expect(stream.context).toEqual(ctx("9007199254740992"));
  port.emit(delivery("9007199254740992","next",{...changed,affectedIds:["P1","N","G"],records:[{
    kind:"Split",firstId:"P1",secondId:"N",parent:"G",secondIndex:1,splitByte:1,trimEndByte:6,firstAdjustments:[],
    second:{type:"paragraph",headingLevel:0,text:"🌱z",markRuns:[]},
  }]}));
  expect(stream.context).toEqual(ctx("9007199254740992"));expect(stream.state).toBe("needs-snapshot");
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","snapshot","resnapshot-required","snapshot","delta","resnapshot-required"]);
  await session.dispose();
});
test("global gap reports each subscriber's last delivered cursor, not another subscriber's newer cursor",async()=>{
  const {port,session,stream}=await setup();
  const first:ChangeNotification[]=[], second:ChangeNotification[]=[];
  stream.subscribe(e=>{first.push(e);if(e.kind==="delta")port.emit(delivery("missing","tail",changed));});
  stream.subscribe(e=>second.push(e));
  port.emit(delivery("a","b",changed));
  expect(first.map(e=>e.kind)).toEqual(["snapshot","delta","resnapshot-required"]);
  expect(second.map(e=>e.kind)).toEqual(["snapshot","resnapshot-required"]);
  expect(first.at(-1)).toEqual({kind:"resnapshot-required",heldContext:ctx("b"),reason:"session-gap"});
  expect(second.at(-1)).toEqual({kind:"resnapshot-required",heldContext:ctx("a"),reason:"session-gap"});
  expect(stream.context).toEqual(ctx("b"));expect(stream.state).toBe("needs-snapshot");
  const newListener:ChangeNotification[]=[];
  stream.subscribe(e=>newListener.push(e));
  expect(newListener).toEqual([{kind:"resnapshot-required",heldContext:null,reason:"session-gap"}]);
  await session.dispose();
});
test("delete preorder, heading property and explicit empty mark adjustment are mechanical, not inferred",async()=>{
  const {port,session,stream}=await setup();
  port.emit(delivery("a","b",{...empty,affectedIds:["P1"],records:[
    {kind:"MarkRuns",id:"P1",adjustment:{startByte:1,endByte:3,runs:[{startByte:1,endByte:3,marks:[]}]}},
  ]}));
  expect(stream.view!.blocks.find(b=>b.id==="P1")!.markRuns).toEqual([]);
  port.emit(delivery("b","c",{...empty,rootListChanged:true,affectedIds:["H"],records:[
    {kind:"Insert",id:"H",parent:null,index:2,block:{type:"heading",headingLevel:2,text:"title",markRuns:[]}},
  ]}));
  port.emit(delivery("c","d",{...empty,affectedIds:["H"],records:[
    {kind:"Properties",id:"H",entries:[["level",3]]},
  ]}));
  expect(stream.view!.blocks.find(b=>b.id==="H")).toMatchObject({headingLevel:3,properties:[["level",3]]});
  port.emit(delivery("d","e",{...empty,rootListChanged:true,affectedIds:["G","P1"],records:[
    {kind:"Delete",rootId:"G",parent:null,index:0,removedPreorder:["G","P1"]},
  ]}));
  expect(stream.view!.rootChildIds).toEqual(["Q","H"]);
  expect(stream.view!.blocks.map(b=>b.id)).toEqual(["Q","H"]);
  expect(port.captures).toBe(1);await session.dispose();
});
test("known heading projection refuses impossible levels without installing partial record",async()=>{
  const {port,session,stream}=await setup();
  port.emit(delivery("a","b",{...empty,rootListChanged:true,affectedIds:["H"],records:[
    {kind:"Insert",id:"H",parent:null,index:2,block:{type:"heading",headingLevel:0,text:"invalid",markRuns:[]}},
  ]}));
  expect(stream.state).toBe("needs-snapshot");expect(stream.view).toEqual(seed);
  port.view={...seed,rootChildIds:["G","Q","H"],blocks:[...seed.blocks,
    {id:"H",type:"heading",headingLevel:7,text:"invalid",markRuns:[],properties:[["level",7]],childIds:[]}]};
  await expect(stream.recover()).rejects.toThrow("baseline-refused");
  expect(stream.context).toEqual(ctx("a"));await session.dispose();
});
test("notification after authority reply but before outer operation settles cannot disappear",async()=>{
  const {port,session,stream,notifications}=await setup();
  const tail={...empty,affectedIds:["P1"],records:[{kind:"TextSplice",id:"P1",startByte:5,endByte:5,insertedText:"!",markAdjustments:[]}]} as const;
  port.invoke=()=>{
    port.calls++;
    // First microtask precedes the awaiting authority continuation; the
    // second follows staged reply publication but precedes outer cleanup.
    queueMicrotask(()=>queueMicrotask(()=>port.emit(delivery("b","c",tail))));
    return {kind:"changed",context:ctx("b"),baseRevision:"a",changes:changed};
  };
  expect((await submitBatch(session,batch("a"))).kind).toBe("changed");
  expect(stream.context).toEqual(ctx("c"));
  expect(stream.view!.blocks.find(b=>b.id==="P1")?.text).toBe("a🌱!z");
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","delta","delta"]);
  expect(port.calls).toBe(1);expect(port.captures).toBe(1);
  await session.dispose();
});
test("post-reply exact duplicate is ignored; post-reply wrong base explicitly fences",async()=>{
  const {port,session,stream,notifications}=await setup();
  port.invoke=()=>{
    port.calls++;
    queueMicrotask(()=>queueMicrotask(()=>{
      port.emit(delivery("a","b",changed));
      port.emit(delivery("missing","tail",changed));
    }));
    return {kind:"changed",context:ctx("b"),baseRevision:"a",changes:changed};
  };
  expect((await submitBatch(session,batch("a"))).kind).toBe("changed");
  expect(stream.context).toEqual(ctx("b"));expect(stream.state).toBe("needs-snapshot");
  expect(notifications.map(e=>e.kind)).toEqual(["snapshot","delta","resnapshot-required"]);
  expect(port.captures).toBe(1);await session.dispose();
});
