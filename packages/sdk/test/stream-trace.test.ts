import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import {
  SDK_SESSION_CONTRACT, SDK_COMPACT_DELIVERY_VERSION, attachChanges, openSession, submitBatch,
  type BindingContext, type BindingDelivery, type BindingFactory, type BindingOperation,
  type BindingSnapshot, type BindingCommandReply, type ChangeNotification, type CompactDeliveryV1,
  type CommandBatch, type CommandOperation, type ProjectionSnapshot, type ScopedSessionBinding,
} from "../src/index.ts";

type Revision = "A" | "B" | "C" | "D" | "E" | "F";
type Delivery = BindingDelivery<CompactDeliveryV1>;
type Key = "AB" | "BC" | "CD";
const raw = readFileSync(new URL("../../../tests/fixtures/sdk/changes-v1/recording-stream-v1.json", import.meta.url));
const bank = JSON.parse(raw.toString("utf8")) as {
  states: Record<Revision,BindingSnapshot<ProjectionSnapshot>>;
  deliveries: Record<Key | "DE-intentionally-not-delivered" | "EF-gap", Delivery>;
  expectedUnaffectedRowIds: Record<Key,readonly string[]>;
  expectedChangedRowIds: Record<Key,readonly string[]>;
};
const expectedCommands: Record<"AB"|"CD",readonly CommandOperation[]> = {
  AB: [
    {kind:"insert",parent:{kind:"block",id:"G1"},index:1,id:"G3",block:{type:"group"}},
    {kind:"insert",parent:{kind:"block",id:"G3"},index:0,id:"P3",block:{type:"paragraph",text:"solar ink",markRuns:[]}},
  ],
  CD: [
    {kind:"replace-text",id:"P3",startByte:6,endByte:9,text:"café"},
    {kind:"mark-edit",id:"P3",startByte:6,endByte:11,mark:"bold",action:"apply"},
  ],
};

// This independently authored recording only recognizes the declared
// two command batches and returns literal authority replies/snapshots.
// It never computes a model edit or substitutes for the Rust engine.
class LiteralBinding implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity = bank.states.A.context;
  revision: Revision = "A";
  captureCount=0;
  calls: BindingOperation<CommandBatch>[]=[];
  released=0; detached=0;
  listener?: (event:Delivery)=>void;
  capture() { this.captureCount++;return structuredClone(bank.states[this.revision]); }
  invoke(request:BindingOperation<CommandBatch>):BindingCommandReply {
    this.calls.push(request);
    const key=this.revision==="A"?"AB":this.revision==="C"?"CD":null;
    if(!key)throw Error("unrecognized literal binding step");
    expect(request.context).toEqual(bank.states[this.revision].context);
    expect(request.command.context).toEqual(request.context);
    expect(request.command.operations).toEqual(expectedCommands[key]);
    const d=bank.deliveries[key];
    this.revision=key==="AB"?"B":"D";
    if(key==="AB")this.listener?.(structuredClone(d)); // same actual document delta via two paths
    const selection=key==="AB" ? {kind:"mapped-caret",endpoint:{blockId:"P1",utf8Byte:5,utf16CodeUnit:5,
      graphemeOrdinal:5,affinity:"after",adjusted:false,lastMechanicalByte:5}} as const : d.value.changes.selection;
    return {kind:"changed",context:d.context,baseRevision:d.value.baseRevision,changes:{...d.value.changes,selection}};
  }
  subscribe(listener:(event:Delivery)=>void){this.listener=listener;return()=>{this.detached++;this.listener=undefined;};}
  release(){this.released++;}
  deliver(key:Key,successor:Revision){this.revision=successor;this.listener?.(structuredClone(bank.deliveries[key]));}
  missed(){this.revision="E";} // deliberately no callback
  gap(){this.revision="F";this.listener?.(structuredClone(bank.deliveries["EF-gap"]));}
}

test("independent A–F literal stream: nested insert, move, marked UTF8 edit, missed revision, exact fresh recovery",async()=>{
  expect(createHash("sha256").update(raw).digest("hex")).toBe("91d421478b57361cdff57756515dbb815d9fb7b1e268f7246ee47d5c8e6a1183");
  expect(SDK_COMPACT_DELIVERY_VERSION).toBe("sdk-compact-v1");
  const port=new LiteralBinding();
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"sdk005-literal-recording-v1",open:()=>port};
  const session=await openSession(factory,{kind:"open",documentId:port.identity.documentId,input:null});
  const stream=await attachChanges(session);
  const events:ChangeNotification[]=[];
  const unsubscribe=stream.subscribe(e=>events.push(e));
  expect(stream.view).toEqual(bank.states.A.value);
  const row=(view:ProjectionSnapshot,id:string)=>view.blocks.find(b=>b.id===id);
  const observedSteps:unknown[]=[];
  const batch=(key:"AB"|"CD",revision:Revision):CommandBatch=>({
    context:bank.states[revision].context,operations:expectedCommands[key],selection:key==="AB"?
      {kind:"caret",endpoint:{blockId:"P1",offset:{unit:"utf8-byte",position:5},affinity:"after"}}:{kind:"unrequested"},
    history:{kind:"command"},
  });
  const check=(key:Key,revision:Revision,before:ProjectionSnapshot)=>{
    expect(stream.context).toEqual(bank.states[revision].context);
    expect(stream.view).toEqual(bank.states[revision].value);
    const after=stream.view!;
    const d=bank.deliveries[key], event=events.at(-1)!;
    expect(event).toEqual({kind:"delta",context:d.context,baseRevision:d.value.baseRevision,records:d.value.changes.records,
      affectedIds:d.value.changes.affectedIds,rootListChanged:d.value.changes.rootListChanged});
    expect("selection" in event).toBe(false);
    for(const id of bank.expectedUnaffectedRowIds[key])expect(row(after,id)).toBe(row(before,id));
    for(const id of bank.expectedChangedRowIds[key])expect(row(after,id)).not.toBe(row(before,id));
    expect(port.captureCount).toBe(1);
    observedSteps.push({base:d.value.baseRevision,successor:revision,affected:d.value.changes.affectedIds,
      rootListChanged:d.value.changes.rootListChanged,records:d.value.changes.records.map(r=>r.kind),
      unchangedReferences:bank.expectedUnaffectedRowIds[key],captures:port.captureCount});
  };
  const a=stream.view!;
  expect((await submitBatch(session,batch("AB","A"))).kind).toBe("changed");
  check("AB","B",a);
  port.listener?.(structuredClone(bank.deliveries.AB)); // exact late replay
  expect(events).toHaveLength(2);
  const b=stream.view!;
  port.deliver("BC","C");check("BC","C",b);
  const c=stream.view!;
  expect((await submitBatch(session,batch("CD","C"))).kind).toBe("changed");check("CD","D",c);
  const d=stream.view!;
  port.missed();port.gap();port.gap();port.listener?.(structuredClone(bank.deliveries.CD));
  expect(stream.state).toBe("needs-snapshot");expect(stream.context).toEqual(bank.states.D.context);
  expect(stream.view).toBe(d);expect(events.at(-1)).toEqual({kind:"resnapshot-required",reason:"session-gap",heldContext:bank.states.D.context});
  expect(events).toHaveLength(5);
  expect((await submitBatch(session,batch("CD","D")))).toEqual({kind:"host-refused",reason:"not-ready"});
  expect(port.calls).toHaveLength(2);expect(port.captureCount).toBe(1);
  await stream.recover();
  expect(stream.context).toEqual(bank.states.F.context);expect(stream.view).toEqual(bank.states.F.value);
  expect(port.captureCount).toBe(2);
  expect(events.map(e=>e.kind)).toEqual(["snapshot","delta","delta","delta","resnapshot-required","snapshot"]);
  expect(a).toEqual(bank.states.A.value);expect(b).toEqual(bank.states.B.value);expect(c).toEqual(bank.states.C.value);expect(d).toEqual(bank.states.D.value);
  expect(Object.isFrozen(stream.view!.blocks)).toBe(true);
  unsubscribe();unsubscribe();const count=events.length;
  // A fresh localized successor from the admitted F baseline, independently
  // specified here rather than produced by the implementation's replay.
  const f=stream.view!;
  const next:BindingContext={...bank.states.F.context,revision:"fresh-next"};
  port.listener?.({context:next,value:{version:SDK_COMPACT_DELIVERY_VERSION,baseRevision:"F",changes:{
    rootListChanged:false,affectedIds:["P3"],records:[{kind:"TextSplice",id:"P3",startByte:11,endByte:11,insertedText:"!",markAdjustments:[]}],selection:{kind:"unrequested"},
  }}});
  expect(stream.context).toEqual(next);expect(row(stream.view!,"P3")?.text).toBe("solar café!");
  expect(row(stream.view!,"P3")?.markRuns).toEqual([{startByte:6,endByte:11,marks:["bold"]}]);
  expect(row(stream.view!,"P2")).toBe(row(f,"P2"));expect(events).toHaveLength(count);expect(port.captureCount).toBe(2);
  await session.dispose();await session.dispose();
  expect(port.detached).toBe(1);expect(port.released).toBe(1);
  console.log("SDK005_STREAM_OBSERVATION "+JSON.stringify({scope:"literal recording only",steps:observedSteps,
    gap:{held:"D",missing:"E",incoming:"F",notices:events.filter(e=>e.kind==="resnapshot-required").length},
    recovered:"F",next:"fresh-next",captures:port.captureCount,authorityCalls:port.calls.length,
    released:port.released,detached:port.detached}));
});
