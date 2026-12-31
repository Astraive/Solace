// Original local recording used only to qualify the installed private SDK.
// This recognizes two literal appends; it is not a Rust engine or host I/O.
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { relative } from "node:path";
import { SDK_SESSION_CONTRACT, openSession, attachChanges, submitBatch, attachHostEffects } from "solace-sdk";
assert(!Object.hasOwn(globalThis, "document") && !Object.hasOwn(globalThis, "window"));
const root = relative(process.cwd(), fileURLToPath(import.meta.resolve("solace-sdk")));
assert.equal(root, "node_modules/solace-sdk/dist/index.js");
const documentId = "doc-host-publish";
const states = {zero:"seed", first:"seed1", second:"seed12"};
const edits = {zero:{next:"first",at:4,text:"1"},first:{next:"second",at:5,text:"2"}};
const ctx = (lineageId,revision) => ({documentId,lineageId,revision});
const view = revision => ({rootChildIds:["P"],blocks:[{id:"P",type:"paragraph",headingLevel:0,text:states[revision],markRuns:[],properties:[],childIds:[]}]});
const command = (lineage,base) => {
  const e=edits[base];
  return {context:ctx(lineage,base),operations:[{kind:"replace-text",id:"P",startByte:e.at,endByte:e.at,text:e.text}],
    selection:{kind:"unrequested"},history:{kind:"command"}};
};
const drainTurns = async()=>{for(let i=0;i<16;i++)await Promise.resolve();};
async function opened(lineage) {
  let revision="zero", opens=0, captures=0, calls=0, released=0, detached=0;
  const order=[], visible=[];
  const factory={contract:SDK_SESSION_CONTRACT,profile:"sdk008-pack-literal-v1",open(){
    opens++;
    return {identity:ctx(lineage,revision),capture(){captures++;return{context:ctx(lineage,revision),value:view(revision)};},
      invoke(request){
        const base=revision,e=edits[base]; assert(e); assert.deepEqual(request.context,ctx(lineage,base));
        assert.deepEqual(request.command,command(lineage,base)); calls++;
        order.push("invoke:"+e.next);revision=e.next;order.push("authority:"+revision);
        return{kind:"changed",context:ctx(lineage,revision),baseRevision:base,changes:{rootListChanged:false,affectedIds:["P"],
          records:[{kind:"TextSplice",id:"P",startByte:e.at,endByte:e.at,insertedText:e.text,markAdjustments:[]}],selection:{kind:"unrequested"}}};
      },subscribe(){return()=>{detached++;};},release(){released++;}};
  }};
  const session=await openSession(factory,{kind:"open",documentId,input:null}),stream=await attachChanges(session);
  stream.subscribe(e=>{assert.notEqual(e.kind,"resnapshot-required");visible.push(e.kind+":"+e.context.revision);order.push("visible:"+e.kind+":"+e.context.revision);});
  const edit=async()=>{
    const base=revision;assert.equal((await submitBatch(session,command(lineage,base))).kind,"changed");
    assert.deepEqual(stream.context,ctx(lineage,revision));assert.deepEqual(stream.view,view(revision));order.push("confirmed:"+revision);
  };
  return{session,stream,order,visible,edit,counts:()=>({opens,captures,calls,released,detached})};
}
function host(a,held) {
  const scheduled=[], starts={persistence:[],index:[],telemetry:[]}, settlements=[];
  let first;
  const start=(lane,e)=>{
    const token=e.token;assert.equal(token.cancelled,false);assert.deepEqual(token.context,a.stream.context);
    assert(a.order.includes("confirmed:"+token.context.revision));starts[lane].push(token.context.revision);
    a.order.push(lane+":"+token.context.revision);
  };
  const effects=attachHostEffects(a.stream,{schedule(task){scheduled.push(task);},
    persistence(e){start("persistence",e);assert.equal(e.projection,a.stream.view);if(held&&!first){first=e.token;return held;}},
    index(e){start("index",e);assert.equal(e.projection,a.stream.view);},
    telemetry(e){start("telemetry",e);assert.deepEqual(Object.keys(e),["token"]);assert(!("projection" in e));},
    onSettled(e){settlements.push(e.lane+":"+e.context.revision+":"+e.status);}});
  const drain=async()=>{await drainTurns();scheduled.splice(0).forEach(task=>task());await drainTurns();};
  return{effects,starts,settlements,drain,first:()=>first};
}
let releaseSave;
const save=new Promise(resolve=>{releaseSave=resolve;});
const old=await opened("pack-old");const oldHost=host(old,save);
await oldHost.drain();await old.edit();await oldHost.drain();assert.equal(oldHost.first().cancelled,false);
await old.edit();await oldHost.drain();
assert.deepEqual(oldHost.starts.persistence,["first"]);assert.equal(oldHost.first().cancelled,true);
assert.deepEqual(oldHost.first().latestAcceptedContext,ctx("pack-old","second"));
const oldFinal=old.stream.view,oldContext=old.stream.context;await old.session.dispose(); // intentionally no effect detach before close
assert.equal(oldHost.first().cancelled,true);assert.equal(oldHost.first().latestAcceptedContext,null);
const fresh=await opened("pack-new");const freshHost=host(fresh,null);
const freshBefore=fresh.stream.view,freshContext=fresh.stream.context;releaseSave();await drainTurns();await oldHost.drain();
const oldCompletionChangedFresh=fresh.stream.view!==freshBefore || fresh.stream.context!==freshContext;
assert.equal(oldCompletionChangedFresh,false);assert.deepEqual(fresh.stream.context,ctx("pack-new","zero"));
const sameLexicalDistinctLineage=oldContext.documentId===freshContext.documentId && oldContext.lineageId!==freshContext.lineageId;
assert(sameLexicalDistinctLineage);
await fresh.edit();await freshHost.drain();assert.deepEqual(fresh.stream.view,view("first"));
const freshFinal=fresh.stream.view;
assert(!oldHost.settlements.some(s=>s.startsWith("persistence:")));
assert.deepEqual(oldFinal,view("second"));assert.equal(oldHost.effects.latestAcceptedContext,null);
oldHost.effects.dispose();freshHost.effects.dispose();await fresh.session.dispose();
let privateSubpathRefused=false;
try{await import("solace-sdk/effects");}catch{privateSubpathRefused=true;}
assert(privateSubpathRefused);
console.log(JSON.stringify({scope:"installed local controlled recording effects only",runtime:process.versions.bun?"bun":"node",
  resolved:root,domFree:true,privateSubpathRefused,
  old:{visible:old.visible,order:old.order,starts:oldHost.starts,settlements:oldHost.settlements,counts:old.counts(),
    finalText:oldFinal.blocks[0].text,tokenCancelled:oldHost.first().cancelled,latestAfterClose:oldHost.first().latestAcceptedContext},
  fresh:{visible:fresh.visible,order:fresh.order,starts:freshHost.starts,settlements:freshHost.settlements,counts:fresh.counts(),
    finalText:freshFinal.blocks[0].text,oldCompletionChangedFresh,sameLexicalDistinctLineage}}));
