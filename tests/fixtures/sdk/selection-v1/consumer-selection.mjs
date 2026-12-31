// Original synthetic installed-package selector recording, not a real engine.
import { strict as assert } from "node:assert";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import * as sdk from "solace-sdk";

assert.equal(sdk.SDK_SELECTION_READ_VERSION, "sdk-selection-read-v1");
assert.equal(typeof sdk.observeSelection, "function");
assert.equal(typeof globalThis.document, "undefined");
assert.equal(typeof globalThis.window, "undefined");
assert.equal(fileURLToPath(import.meta.resolve("solace-sdk")),
  join(process.cwd(), "node_modules/solace-sdk/dist/index.js"));

const ctx = Object.freeze({documentId:"packed-selector-doc",lineageId:"packed-selector-lineage",revision:"seed"});
const next = Object.freeze({...ctx,revision:"after-delete"});
const afterDispose = Object.freeze({...ctx,revision:"after-selector-dispose"});
const q = Object.freeze({id:"Q",type:"paragraph",headingLevel:0,text:"éa",markRuns:[],properties:[],childIds:[]});
const p = Object.freeze({id:"P",type:"paragraph",headingLevel:0,text:"Aé🙂Z",
  markRuns:[{startByte:1,endByte:7,marks:["bold"]}],properties:[],childIds:[]});
const seed = Object.freeze({rootChildIds:["Q","P"],blocks:[q,p]});
let opens=0,captures=0,invokes=0,detaches=0,releases=0,notify;
const factory = {
  contract:sdk.SDK_SESSION_CONTRACT,profile:"packed-sdk006-selection-recording-v1",
  open(request) {
    opens++;assert.equal(request.documentId,ctx.documentId);
    return {identity:ctx,capture(){captures++;return {context:ctx,value:seed};},
      invoke(){invokes++;throw Error("no edit command in selector recording");},
      subscribe(listener){notify=listener;return ()=>{detaches++;notify=undefined;};},
      release(){releases++;}};
  }
};
const intent = Object.freeze({kind:"range",
  anchor:{blockId:"P",offset:{unit:"utf8-byte",position:7},affinity:"before"},
  focus:{blockId:"Q",offset:{unit:"grapheme-ordinal",position:1},affinity:"after"}});
const mapped = Object.freeze({kind:"mapped-range",direction:"backward",
  anchor:{blockId:"P",utf8Byte:7,utf16CodeUnit:4,graphemeOrdinal:3,affinity:"before",adjusted:false,lastMechanicalByte:7},
  focus:{blockId:"Q",utf8Byte:2,utf16CodeUnit:1,graphemeOrdinal:1,affinity:"after",adjusted:false,lastMechanicalByte:2}});
const availability = Object.freeze({undo:true,redo:false});
let reads=0;
const reader = {
  version:sdk.SDK_SELECTION_READ_VERSION,
  read(request) {
    reads++;assert.deepEqual(request,{context:ctx,selection:intent});
    assert(Object.isFrozen(request));assert(Object.isFrozen(request.selection));
    return {kind:"read",context:ctx,selection:mapped,activeMarks:[],availability};
  }
};

const session = await sdk.openSession(factory,{kind:"open",documentId:ctx.documentId,input:null});
const stream = await sdk.attachChanges(session);
const notices=[];
const stopStream=stream.subscribe(n=>notices.push(n.kind));
const selector=sdk.observeSelection(stream,reader);
const selection=[],marks=[],available=[];
const stopSelection=selector.subscribe("selection",s=>selection.push(s));
const stopMarks=selector.subscribe("marks",s=>marks.push(s));
const stopAvailability=selector.subscribe("availability",s=>available.push(s));
assert.deepEqual(selector.state("selection"),{kind:"unavailable",context:ctx,reason:"initial-read"});
assert.equal(reads,0);
const initial=await selector.read({context:ctx,selection:intent});
assert.deepEqual(initial,{kind:"read",context:ctx,selection:mapped,activeMarks:[],availability});
assert.deepEqual(selector.state("selection"),{kind:"known",context:ctx,value:mapped});
assert.deepEqual(selector.state("marks"),{kind:"known",context:ctx,value:[]});
assert.deepEqual(selector.state("availability"),{kind:"known",context:ctx,value:availability});
assert.equal(stream.context.revision,"seed");
assert.equal(captures,1);assert.equal(invokes,0);
assert.deepEqual(notices,["snapshot"]);

notify({context:next,value:{version:sdk.SDK_COMPACT_DELIVERY_VERSION,baseRevision:"seed",changes:{
  rootListChanged:true,affectedIds:["P"],records:[{kind:"Delete",rootId:"P",parent:null,index:1,removedPreorder:["P"]}],
  selection:{kind:"unrequested"}}}});
const lost={kind:"lost",context:next,reason:"block-removed",affected:[{role:"anchor",blockId:"P"}]};
assert.deepEqual(selector.state("selection"),lost);
assert.deepEqual(selector.state("marks"),{kind:"unavailable",context:next,reason:"block-removed"});
assert.deepEqual(selector.state("availability"),{kind:"unavailable",context:next,reason:"revision-advanced"});
assert.deepEqual(stream.view.rootChildIds,["Q"]);
assert.deepEqual(stream.view.blocks.map(b=>b.id),["Q"]);
assert.equal("value" in lost,false);
assert.deepEqual(await selector.read({context:ctx,selection:intent}),{kind:"host-refused",reason:"wrong-revision"});
assert.equal(reads,1);
assert.deepEqual(selection.map(v=>v.kind),["unavailable","known","lost"]);
assert.deepEqual(marks.map(v=>v.kind),["unavailable","known","unavailable"]);
assert.deepEqual(available.map(v=>v.kind),["unavailable","known","unavailable"]);

selector.dispose();selector.dispose();
stopSelection();stopMarks();stopAvailability();
assert.deepEqual(selector.state("selection"),{kind:"unavailable",context:null,reason:"disposed"});
assert.deepEqual(await selector.read({context:next,selection:intent}),{kind:"host-refused",reason:"disposed"});
// Disposing the selector is not disposing its session or the change stream.
notify({context:afterDispose,value:{version:sdk.SDK_COMPACT_DELIVERY_VERSION,baseRevision:"after-delete",changes:{
  rootListChanged:false,affectedIds:["Q"],records:[{kind:"TextSplice",id:"Q",startByte:3,endByte:3,insertedText:"!",markAdjustments:[]}],
  selection:{kind:"unrequested"}}}});
assert.equal(stream.context.revision,"after-selector-dispose");
assert.equal(stream.view.blocks[0].text,"éa!");
assert.deepEqual(notices,["snapshot","delta","delta"]);
assert.equal(selection.length,3);assert.equal(marks.length,3);assert.equal(available.length,3);
assert.equal(reads,1);assert.equal(captures,1);assert.equal(invokes,0);
stopStream();await session.dispose();await session.dispose();
assert.equal(stream.state,"disposed");assert.equal(detaches,1);assert.equal(releases,1);assert.equal(opens,1);

let privateSubpathRefused=false;
try {await import("solace-sdk/selection");} catch {privateSubpathRefused=true;}
assert.equal(privateSubpathRefused,true);
console.log(JSON.stringify({
  scope:"installed local recording selector only",
  contract:sdk.SDK_SELECTION_READ_VERSION,
  runtime:process.versions.bun?"bun":"node",domFree:true,
  resolved:"node_modules/solace-sdk/dist/index.js",
  mapped:{direction:mapped.direction,anchor:mapped.anchor,focus:mapped.focus},
  lost:lost.affected,
  initialAvailability:availability,
  selectionKinds:selection.map(v=>v.kind),markKinds:marks.map(v=>v.kind),availabilityKinds:available.map(v=>v.kind),
  streamEvents:notices,afterSelectorDispose:afterDispose.revision,
  reads,captures,opens,invokes,detaches,releases,privateSubpathRefused
}));
