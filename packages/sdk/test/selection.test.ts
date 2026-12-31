import { expect, test } from "bun:test";
import { openSession, SDK_SESSION_CONTRACT, attachChanges, SDK_COMPACT_DELIVERY_VERSION,
  type BindingContext, type BindingDelivery, type BindingFactory, type BindingSnapshot, type CommandBatch,
  type BindingCommandReply, type CompactDeliveryV1, type CompactSelection, type ProjectionSnapshot,
  type ScopedSessionBinding, type CommandSelection } from "../src/index.ts";
import { SDK_SELECTION_READ_VERSION, observeSelection,
  type SelectionStateReader, type SelectionStateReply, type SelectionStateRequest,
  type SelectionChannelValues } from "../src/selection.ts";

const ctx = (revision:string): BindingContext => ({documentId:"literal-selection-doc",lineageId:"literal-selection-lineage",revision});
const initial:ProjectionSnapshot = {rootChildIds:["P","Q"],blocks:[
  {id:"P",type:"paragraph",headingLevel:0,text:"Aé🙂Z",markRuns:[{startByte:1,endByte:7,marks:["bold"]}],properties:[],childIds:[]},
  {id:"Q",type:"paragraph",headingLevel:0,text:"plain",markRuns:[],properties:[],childIds:[]},
]};
const selectionCaret:CommandSelection={kind:"caret",endpoint:{blockId:"P",offset:{unit:"utf16-code-unit",position:2},affinity:"after"}};
const mappedCaret:CompactSelection={kind:"mapped-caret",endpoint:{blockId:"P",utf8Byte:3,utf16CodeUnit:2,graphemeOrdinal:2,affinity:"after",adjusted:false,lastMechanicalByte:3}};
const selectionBackward:CommandSelection={kind:"range",
  anchor:{blockId:"P",offset:{unit:"utf8-byte",position:7},affinity:"before"},
  focus:{blockId:"P",offset:{unit:"grapheme-ordinal",position:1},affinity:"after"}};
const mappedBackward:CompactSelection={kind:"mapped-range",direction:"backward",
  anchor:{blockId:"P",utf8Byte:7,utf16CodeUnit:4,graphemeOrdinal:3,affinity:"before",adjusted:false,lastMechanicalByte:7},
  focus:{blockId:"P",utf8Byte:1,utf16CodeUnit:1,graphemeOrdinal:1,affinity:"after",adjusted:false,lastMechanicalByte:1}};
const removed:BindingDelivery<CompactDeliveryV1>={context:ctx("next"),value:{version:SDK_COMPACT_DELIVERY_VERSION,baseRevision:"initial",
  changes:{rootListChanged:true,affectedIds:["P"],records:[{kind:"Delete",rootId:"P",parent:null,index:0,removedPreorder:["P"]}],selection:{kind:"unrequested"}}}};
const expectedQ:CompactSelection={kind:"mapped-caret",endpoint:{blockId:"Q",utf8Byte:5,utf16CodeUnit:5,graphemeOrdinal:5,affinity:"after",adjusted:false,lastMechanicalByte:5}};
const selectionQ:CommandSelection={kind:"caret",endpoint:{blockId:"Q",offset:{unit:"utf8-byte",position:5},affinity:"after"}};
const request=(revision:string,selection:CommandSelection):SelectionStateRequest=>({context:ctx(revision),selection});
const valid=(revision:string,selection:CompactSelection,activeMarks:readonly string[],undo=true,redo=false):SelectionStateReply=>
  ({kind:"read",context:ctx(revision),selection,activeMarks,availability:{undo,redo}});
class RecordingPort implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity=ctx("initial");
  captures=0;invokes=0;released=0;detached=0;
  listener?: (d:BindingDelivery<CompactDeliveryV1>)=>void;
  capture():BindingSnapshot<ProjectionSnapshot>{this.captures++;return {context:ctx("initial"),value:initial};}
  invoke():BindingCommandReply{this.invokes++;throw Error("not an editing test");}
  subscribe(listener:(d:BindingDelivery<CompactDeliveryV1>)=>void){this.listener=listener;return()=>{this.detached++;this.listener=undefined;};}
  release(){this.released++;}
  remove(){this.listener?.(removed);}
}
class Reader implements SelectionStateReader {
  readonly version=SDK_SELECTION_READ_VERSION;
  readonly requests:SelectionStateRequest[]=[];
  response:SelectionStateReply|Promise<SelectionStateReply>=valid("initial",mappedCaret,["bold"]);
  read(input:SelectionStateRequest){this.requests.push(input);return this.response;}
}
async function setup(){
  const port=new RecordingPort();
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"sdk006-literal-selection-recording",open:()=>port};
  const session=await openSession(factory,{kind:"open",documentId:port.identity.documentId,input:null});
  const stream=await attachChanges(session);
  const reader=new Reader();
  const observer=observeSelection(stream,reader);
  const selection:SelectionChannelValues["selection"][]=[];
  const marks:SelectionChannelValues["marks"][]=[];
  const availability:SelectionChannelValues["availability"][]=[];
  observer.subscribe("selection",e=>selection.push(e));
  observer.subscribe("marks",e=>marks.push(e));
  observer.subscribe("availability",e=>availability.push(e));
  return {port,session,stream,reader,observer,selection,marks,availability};
}
test("portable caret, backward range and changed marks notify only relevant comparable subscribed channels",async()=>{
  const {port,session,stream,reader,observer,selection,marks,availability}=await setup();
  expect(reader.requests).toHaveLength(0);expect(observer.state("selection").kind).toBe("unavailable");
  expect((await observer.read(request("initial",selectionCaret))).kind).toBe("read");
  expect(observer.state("selection")).toEqual({kind:"known",context:ctx("initial"),value:mappedCaret});
  expect(observer.state("marks")).toEqual({kind:"known",context:ctx("initial"),value:["bold"]});
  expect(observer.state("availability")).toEqual({kind:"known",context:ctx("initial"),value:{undo:true,redo:false}});
  reader.response=valid("initial",mappedBackward,["bold"]);
  await observer.read(request("initial",selectionBackward));
  expect(selection).toHaveLength(3);expect(marks).toHaveLength(2);expect(availability).toHaveLength(2);
  expect(observer.state("selection")).toEqual({kind:"known",context:ctx("initial"),value:mappedBackward});
  reader.response=valid("initial",mappedBackward,["bold","emphasis"]);
  await observer.read(request("initial",selectionBackward));
  expect(selection).toHaveLength(3);expect(marks).toHaveLength(3);expect(availability).toHaveLength(2);
  await observer.read(request("initial",selectionBackward));
  expect(selection).toHaveLength(3);expect(marks).toHaveLength(3);expect(availability).toHaveLength(2);
  expect(reader.requests.map(r=>r.context.revision)).toEqual(["initial","initial","initial","initial"]);
  expect(stream.context).toEqual(ctx("initial"));expect(stream.view).toEqual(initial);
  expect(port.captures).toBe(1);expect(port.invokes).toBe(0);
  observer.dispose();await session.dispose();
});
test("deleting range anchored block loses both roles explicitly without a dangling active selection",async()=>{
  const {port,session,stream,reader,observer,selection,marks,availability}=await setup();
  reader.response=valid("initial",mappedBackward,["bold"]);
  await observer.read(request("initial",selectionBackward));
  port.remove();
  expect(stream.context).toEqual(ctx("next"));expect(stream.view!.blocks.map(b=>b.id)).toEqual(["Q"]);
  expect(observer.state("selection")).toEqual({kind:"lost",context:ctx("next"),reason:"block-removed",
    affected:[{role:"anchor",blockId:"P"},{role:"focus",blockId:"P"}]});
  expect(observer.state("marks")).toEqual({kind:"unavailable",context:ctx("next"),reason:"block-removed"});
  expect(observer.state("availability")).toEqual({kind:"unavailable",context:ctx("next"),reason:"revision-advanced"});
  expect(selection).toHaveLength(3);expect(marks).toHaveLength(3);expect(availability).toHaveLength(3);
  expect(reader.requests).toHaveLength(1); // no implicit reads
  reader.response={kind:"refused",context:ctx("next"),diagnostic:{code:"missing-block",reason:"anchor-removed"}};
  expect(await observer.read(request("next",selectionBackward))).toEqual(reader.response);
  expect(observer.state("selection").kind).toBe("lost");
  reader.response=valid("next",expectedQ,[],false,true);
  expect((await observer.read(request("next",selectionQ))).kind).toBe("read");
  expect(observer.state("selection")).toEqual({kind:"known",context:ctx("next"),value:expectedQ});
  expect(observer.state("availability")).toEqual({kind:"known",context:ctx("next"),value:{undo:false,redo:true}});
  expect(port.captures).toBe(1);expect(port.invokes).toBe(0);observer.dispose();await session.dispose();
});
test("late read after actual revision change and after disposal cannot install stale values",async()=>{
  const {port,session,stream,reader,observer}=await setup();
  let resolve!:(value:SelectionStateReply)=>void;
  reader.response=new Promise<SelectionStateReply>(r=>{resolve=r;});
  const pending=observer.read(request("initial",selectionCaret));
  port.remove();resolve(valid("initial",mappedCaret,["bold"]));
  expect(await pending).toEqual({kind:"host-refused",reason:"stale-read"});
  expect(observer.state("selection")).toEqual({kind:"unavailable",context:ctx("next"),reason:"revision-advanced"});
  let resolveLate!:(value:SelectionStateReply)=>void;
  reader.response=new Promise<SelectionStateReply>(r=>{resolveLate=r;});
  const late=observer.read(request("next",selectionQ));observer.dispose();resolveLate(valid("next",expectedQ,[],false,true));
  expect(await late).toEqual({kind:"host-refused",reason:"disposed"});
  expect(stream.context).toEqual(ctx("next"));expect(port.invokes).toBe(0);await session.dispose();
});
test("wrong scope/base and malformed authority handoff never mutate valid observer cache",async()=>{
  const {port,session,reader,observer}=await setup();
  await observer.read(request("initial",selectionCaret));
  const before=observer.state("selection");
  expect(await observer.read(request("old",selectionCaret))).toEqual({kind:"host-refused",reason:"wrong-revision"});
  expect(await observer.read({context:{...ctx("initial"),lineageId:"foreign"},selection:selectionCaret})).toEqual({kind:"host-refused",reason:"scope-mismatch"});
  expect(reader.requests).toHaveLength(1);
  reader.response=valid("initial",{kind:"mapped-caret",endpoint:{blockId:"absent",utf8Byte:3,utf16CodeUnit:2,
    graphemeOrdinal:2,affinity:"after",adjusted:false,lastMechanicalByte:3}},["bold"]);
  expect(await observer.read(request("initial",selectionCaret))).toEqual({kind:"host-refused",reason:"invalid-binding-result"});
  expect(observer.state("selection")).toBe(before);expect(port.invokes).toBe(0);
  observer.dispose();await session.dispose();
});
test("availability-only read updates availability without erasing an existing same-revision selection or marks",async()=>{
  const {port,session,reader,observer,selection,marks,availability}=await setup();
  await observer.read(request("initial",selectionCaret));
  const beforeSelection=observer.state("selection"), beforeMarks=observer.state("marks");
  reader.response=valid("initial",{kind:"unrequested"},[],false,true);
  expect((await observer.read(request("initial",{kind:"unrequested"}))).kind).toBe("read");
  expect(observer.state("selection")).toBe(beforeSelection);expect(observer.state("marks")).toBe(beforeMarks);
  expect(selection).toHaveLength(2);expect(marks).toHaveLength(2);expect(availability).toHaveLength(3);
  expect(observer.state("availability")).toEqual({kind:"known",context:ctx("initial"),value:{undo:false,redo:true}});
  expect(port.invokes).toBe(0);observer.dispose();await session.dispose();
});
test("same-revision authority read cannot silently swap requested affinity",async()=>{
  const {session,reader,observer}=await setup();
  await observer.read(request("initial",selectionCaret));const before=observer.state("selection");
  if(mappedCaret.kind!=="mapped-caret")throw Error("literal caret");
  reader.response=valid("initial",{kind:"mapped-caret",endpoint:{...mappedCaret.endpoint,affinity:"before"}},["bold"]);
  expect(await observer.read(request("initial",selectionCaret))).toEqual({kind:"host-refused",reason:"invalid-binding-result"});
  expect(observer.state("selection")).toBe(before);
  observer.dispose();await session.dispose();
});
test("capture reset at same opaque revision invalidates in-flight reader result; explicit new read recovers",async()=>{
  const {port,session,stream,reader,observer}=await setup();
  let resolve!:(value:SelectionStateReply)=>void;
  reader.response=new Promise<SelectionStateReply>(r=>{resolve=r;});
  const pending=observer.read(request("initial",selectionCaret));
  expect(await observer.read(request("initial",selectionBackward))).toEqual({kind:"host-refused",reason:"busy"});
  await stream.recover();resolve(valid("initial",mappedCaret,["bold"]));
  expect(await pending).toEqual({kind:"host-refused",reason:"stale-read"});
  expect(observer.state("selection")).toEqual({kind:"unavailable",context:ctx("initial"),reason:"initial-read"});
  reader.response=valid("initial",mappedCaret,["bold"]);
  expect((await observer.read(request("initial",selectionCaret))).kind).toBe("read");
  expect(port.captures).toBe(2);expect(port.invokes).toBe(0);observer.dispose();await session.dispose();
});
test("receipt normalization owns immutable data; unsubscribed and throwing listeners cannot alter other channels",async()=>{
  const {session,reader,observer,marks,availability}=await setup();
  let removed=0,failed=0;
  const unsubscribe=observer.subscribe("marks",v=>{if(v.kind==="known")removed++;});
  unsubscribe();unsubscribe();
  observer.subscribe("marks",v=>{if(v.kind==="known"){failed++;throw Error("consumer");}});
  const mutable={kind:"read" as const,context:ctx("initial"),selection:structuredClone(mappedCaret),
    activeMarks:["bold"],availability:{undo:true,redo:false}};
  reader.response=mutable;
  await observer.read(request("initial",selectionCaret));
  mutable.activeMarks[0]="emphasis";mutable.availability.undo=false;
  expect(observer.state("marks")).toEqual({kind:"known",context:ctx("initial"),value:["bold"]});
  expect(observer.state("availability")).toEqual({kind:"known",context:ctx("initial"),value:{undo:true,redo:false}});
  expect(Object.isFrozen(observer.state("marks"))).toBe(true);
  reader.response=valid("initial",mappedCaret,["emphasis"],false,false);
  await observer.read(request("initial",selectionCaret));
  expect(failed).toBe(1);expect(removed).toBe(0);expect(marks).toHaveLength(3);expect(availability).toHaveLength(3);
  observer.dispose();await session.dispose();
});
test("valid authority unresolved selection preserves roles, an availability read is independently usable, no dangling survivor",async()=>{
  const {session,reader,observer}=await setup();
  if(mappedBackward.kind!=="mapped-range")throw Error("literal range");
  const unresolved={kind:"unresolved",affected:[{role:"anchor",reason:"invalid-boundary"}],
    surviving:{role:"focus",endpoint:mappedBackward.focus}} as const;
  reader.response=valid("initial",unresolved,[],true,true);
  expect((await observer.read(request("initial",selectionBackward))).kind).toBe("read");
  expect(observer.state("selection")).toEqual({kind:"known",context:ctx("initial"),value:unresolved});
  expect(observer.state("marks")).toEqual({kind:"unavailable",context:ctx("initial"),reason:"selection-unresolved"});
  expect(observer.state("availability")).toEqual({kind:"known",context:ctx("initial"),value:{undo:true,redo:true}});
  reader.response=valid("initial",{...unresolved,surviving:{role:"anchor",endpoint:mappedBackward.anchor}},[],false,false);
  expect(await observer.read(request("initial",selectionBackward))).toEqual({kind:"host-refused",reason:"invalid-binding-result"});
  expect(observer.state("selection")).toEqual({kind:"known",context:ctx("initial"),value:unresolved});
  observer.dispose();await session.dispose();
});
test("removed anchor alone never reuses old surviving focus as a new current-revision selection",async()=>{
  const {port,session,reader,observer}=await setup();
  if(mappedCaret.kind!=="mapped-caret"||expectedQ.kind!=="mapped-caret"||selectionCaret.kind!=="caret"||selectionQ.kind!=="caret")throw Error("literal endpoints");
  const intent={kind:"range",anchor:selectionCaret.endpoint,focus:selectionQ.endpoint} as const;
  const forward={kind:"mapped-range",direction:"forward",anchor:mappedCaret.endpoint,focus:expectedQ.endpoint} as const;
  reader.response=valid("initial",forward,[],true,false);
  await observer.read(request("initial",intent));port.remove();
  expect(observer.state("selection")).toEqual({kind:"lost",context:ctx("next"),reason:"block-removed",affected:[{role:"anchor",blockId:"P"}]});
  expect(observer.state("availability")).toEqual({kind:"unavailable",context:ctx("next"),reason:"revision-advanced"});
  const fresh={kind:"unresolved",affected:[{role:"anchor",reason:"missing-block"}],surviving:{role:"focus",endpoint:expectedQ.endpoint}} as const;
  reader.response=valid("next",fresh,[],false,true);
  expect((await observer.read(request("next",intent))).kind).toBe("read");
  expect(observer.state("selection")).toEqual({kind:"known",context:ctx("next"),value:fresh});
  expect(observer.state("availability")).toEqual({kind:"known",context:ctx("next"),value:{undo:false,redo:true}});
  expect(port.captures).toBe(1);expect(port.invokes).toBe(0);observer.dispose();await session.dispose();
});
test("gap fences all selector channels until explicit document recovery and new authority read",async()=>{
  const {port,session,stream,reader,observer}=await setup();
  await observer.read(request("initial",selectionCaret));
  port.listener?.({...removed,value:{...removed.value,baseRevision:"missing"}});
  for(const name of ["selection","marks","availability"] as const)
    expect(observer.state(name)).toEqual({kind:"unavailable",context:ctx("initial"),reason:"stream-gap"});
  expect(await observer.read(request("initial",selectionCaret))).toEqual({kind:"host-refused",reason:"not-ready"});
  expect(reader.requests).toHaveLength(1);
  await stream.recover();
  expect(observer.state("selection")).toEqual({kind:"unavailable",context:ctx("initial"),reason:"initial-read"});
  expect((await observer.read(request("initial",selectionCaret))).kind).toBe("read");
  expect(port.captures).toBe(2);expect(port.invokes).toBe(0);
  await session.dispose();
  expect(observer.state("selection")).toEqual({kind:"unavailable",context:null,reason:"disposed"});
  expect(await observer.read(request("initial",selectionCaret))).toEqual({kind:"host-refused",reason:"disposed"});
  observer.dispose();
});
test("an earlier document subscriber cannot observe a stale known selector value before selector notification",async()=>{
  const port=new RecordingPort();
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"sdk006-reentry-recording",open:()=>port};
  const session=await openSession(factory,{kind:"open",documentId:port.identity.documentId,input:null});
  const stream=await attachChanges(session);
  const reader=new Reader();
  let observer:ReturnType<typeof observeSelection>;
  let actual:SelectionChannelValues["selection"]|undefined, pending:ReturnType<typeof observer.read>|undefined;
  stream.subscribe(e=>{if(e.kind==="delta"){
    actual=observer.state("selection");
    pending=observer.read(request("next",selectionQ));
  }});
  observer=observeSelection(stream,reader);
  await observer.read(request("initial",selectionCaret));
  port.remove();
  expect(actual).toEqual({kind:"unavailable",context:ctx("next"),reason:"revision-advanced"});
  expect(await pending).toEqual({kind:"host-refused",reason:"not-ready"});
  expect(reader.requests).toHaveLength(1);
  expect(observer.state("selection")).toEqual({kind:"lost",context:ctx("next"),reason:"block-removed",affected:[{role:"caret",blockId:"P"}]});
  observer.dispose();await session.dispose();
});
test("same opaque revision fresh snapshot fences earlier-subscriber reads until that capture is observed",async()=>{
  const port=new RecordingPort();
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:"sdk006-same-revision-recording",open:()=>port};
  const session=await openSession(factory,{kind:"open",documentId:port.identity.documentId,input:null});
  const stream=await attachChanges(session);
  const reader=new Reader();
  let observer:ReturnType<typeof observeSelection>|undefined;
  let actual:SelectionChannelValues["selection"]|undefined, pending:ReturnType<ReturnType<typeof observeSelection>["read"]>|undefined;
  const unsubscribe=stream.subscribe(e=>{if(observer&&e.kind==="snapshot"){
    actual=observer.state("selection");
    pending=observer.read(request("initial",selectionCaret));
  }});
  observer=observeSelection(stream,reader);
  await observer.read(request("initial",selectionCaret));
  const oldView=stream.view;
  await stream.recover();
  expect(stream.context).toEqual(ctx("initial"));expect(stream.view).not.toBe(oldView);
  expect(actual).toEqual({kind:"unavailable",context:ctx("initial"),reason:"initial-read"});
  expect(await pending).toEqual({kind:"host-refused",reason:"not-ready"});
  expect(reader.requests).toHaveLength(1);
  expect(observer.state("selection")).toEqual({kind:"unavailable",context:ctx("initial"),reason:"initial-read"});
  expect((await observer.read(request("initial",selectionCaret))).kind).toBe("read");
  expect(reader.requests).toHaveLength(2);expect(port.captures).toBe(2);expect(port.invokes).toBe(0);
  observer.dispose();unsubscribe();await session.dispose();
});
