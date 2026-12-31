import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { openSession, attachChanges, SDK_SESSION_CONTRACT,
  type BindingContext, type ChangeStream, type ProjectionSnapshot,
  type CommandBatch, type BindingCommandReply, type CompactDeliveryV1, type BindingFactory } from "../src/index.ts";
import { createDocumentIO, SDK_DOCUMENT_IO_VERSION, type DocumentIOAuthority,
  type PortableTarget } from "../src/index.ts";

type Counter = {opens:number;captures:number;exports:number;invokes:number;detaches:number;releases:number;previews:number;cancels:number;accepts:number};
type Fixture = {text:string;utf8Hex:string;portableLiteral:string;portablePin:{bytes:number;sha256:string}};
type Bank = {commonContext:BindingContext;commonFactoryProfile:string;target:PortableTarget;
  expectedRefusal:{kind:"host-refused";reason:"scope-mismatch"};basis:{fixtures:Record<"A"|"B",Fixture>};
  setup:Record<"A"|"B",{projection:ProjectionSnapshot}> & {beforeCounters:{A:Counter;B:Counter;forged:{stateGetter:number;contextGetter:number;viewGetter:number;recoverGetter:number;subscribeGetter:number;recoverCalls:number;subscribeCalls:number};proxyTrapCount:number}};
  rows:readonly {id:string;eachFinal?:Counter}[]};
const bank=JSON.parse(readFileSync(new URL("../../../tests/fixtures/sdk/document-io-v1/owner-scope-expectations-v1.json",import.meta.url),"utf8")) as Bank;
const encoder=new TextEncoder();
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
function makeOwner(key:"A"|"B") {
  const fixture=bank.basis.fixtures[key], bytes=encoder.encode(fixture.portableLiteral);
  expect({bytes:bytes.length,sha256:sha(bytes)}).toEqual(fixture.portablePin);
  expect(Buffer.from(encoder.encode(fixture.text)).toString("hex")).toBe(fixture.utf8Hex);
  const counters:Counter={...bank.setup.beforeCounters[key],opens:0,captures:0};
  const projection=bank.setup[key].projection;
  const factory:BindingFactory<object,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>={
    contract:SDK_SESSION_CONTRACT,profile:bank.commonFactoryProfile,
    open(req) {
      expect(req.documentId).toBe(bank.commonContext.documentId);
      counters.opens++;
      return {identity:{...bank.commonContext},
        capture(){counters.captures++;return {context:{...bank.commonContext},value:projection};},
        invoke(){counters.invokes++;throw Error("no operation in owner-scope fixture");},
        subscribe(){return ()=>{counters.detaches++;};},
        release(){counters.releases++;}};
    }
  };
  const authority:DocumentIOAuthority={version:SDK_DOCUMENT_IO_VERSION,factory,
    exportPortable(req){counters.exports++;expect(req.context).toEqual(bank.commonContext);
      expect(req.target).toEqual(bank.target);return {kind:"exported",context:{...bank.commonContext},target:bank.target,bytes};},
    previewImport(){counters.previews++;throw Error("not in scope");},
    cancelImport(){counters.cancels++;throw Error("not in scope");}};
  return {fixture,projection,bytes,factory,authority,counters,io:createDocumentIO(authority)};
}
function status(result: unknown) {
  if (typeof result==="object" && result!==null && "kind" in result) {
    if (result.kind==="host-refused" && "reason" in result) return {kind:result.kind,reason:result.reason};
    return {kind:result.kind};
  }
  return {kind:"unexpected-result"};
}
async function observed(call:()=>Promise<unknown>) {
  try { return status(await call()); } catch { return {kind:"unexpected-throw"}; }
}
test("exact genuine factory membership precedes foreign or forged stream property access",async()=>{
  const a=makeOwner("A"),b=makeOwner("B");
  const sa=await openSession(a.factory,{kind:"open",documentId:bank.commonContext.documentId,input:{}});
  const sb=await openSession(b.factory,{kind:"open",documentId:bank.commonContext.documentId,input:{}});
  const as=await attachChanges(sa),bs=await attachChanges(sb);
  const ae:string[]=[],be:string[]=[];as.subscribe(n=>ae.push(n.kind));bs.subscribe(n=>be.push(n.kind));
  const ac=as.context!,bc=bs.context!,av=as.view!,bv=bs.view!;
  const snapshot=()=>({A:{...a.counters},B:{...b.counters}});
  const before=snapshot();
  expect(a.factory).not.toBe(b.factory);expect(as).not.toBe(bs);expect(av).not.toBe(bv);
  expect(ac).toEqual(bc);expect(a.factory.profile).toBe(b.factory.profile);
  expect(av.blocks[0]?.text).toBe(a.fixture.text);expect(bv.blocks[0]?.text).toBe(b.fixture.text);
  expect(sha(a.bytes)).not.toBe(sha(b.bytes));
  expect(before).toEqual({A:bank.setup.beforeCounters.A,B:bank.setup.beforeCounters.B});
  const traps={stateGetter:0,contextGetter:0,viewGetter:0,recoverGetter:0,subscribeGetter:0,recoverCalls:0,subscribeCalls:0};
  const fake={
    get state(){traps.stateGetter++;throw Error("unknown stream state read");},
    get context(){traps.contextGetter++;throw Error("unknown stream context read");},
    get view(){traps.viewGetter++;throw Error("unknown stream projection read");},
    get recover(){traps.recoverGetter++;return async()=>{traps.recoverCalls++;};},
    get subscribe(){traps.subscribeGetter++;return ()=>{traps.subscribeCalls++;return ()=>{};};},
  } as unknown as ChangeStream;
  let proxyTraps=0;
  const trap=():never=>{proxyTraps++;throw Error("unknown stream proxy trap");};
  const alias=new Proxy(as,{get:trap,has:trap,ownKeys:trap,getPrototypeOf:trap,getOwnPropertyDescriptor:trap});
  try {
    // Both actual independent factory objects deliberately name the exact same
    // lexical context; only the genuine membership identity distinguishes them.
    const r=[];
    r.push(await observed(()=>a.io.captureSnapshot(bs,ac)));
    r.push(await observed(()=>a.io.exportPortable(bs,{context:ac,target:bank.target})));
    r.push(await observed(()=>b.io.captureSnapshot(as,bc)));
    r.push(await observed(()=>b.io.exportPortable(as,{context:bc,target:bank.target})));
    r.push(await observed(()=>a.io.captureSnapshot(fake,ac)));
    r.push(await observed(()=>a.io.exportPortable(fake,{context:ac,target:bank.target})));
    r.push(await observed(()=>a.io.captureSnapshot(alias,ac)));
    r.push(await observed(()=>a.io.exportPortable(alias,{context:ac,target:bank.target})));
    console.log("SDK007_OWNER_SCOPE_REFUSALS",JSON.stringify({results:r,counters:snapshot(),traps,proxyTraps}));
    expect(r).toEqual(Array.from({length:8},()=>bank.expectedRefusal));
    expect(traps).toEqual(bank.setup.beforeCounters.forged);expect(proxyTraps).toBe(0);
    expect(snapshot()).toEqual(before);expect(as.context).toBe(ac);expect(bs.context).toBe(bc);
    expect(as.view).toBe(av);expect(bs.view).toBe(bv);expect(ae).toEqual(["snapshot"]);expect(be).toEqual(["snapshot"]);
    // Ordinary scope refusal must not fence either owner. Explicit positive
    // capture/reexport from each actual stream continues through its own port.
    const ca=await a.io.captureSnapshot(as,ac);expect(ca.kind).toBe("captured");
    if(ca.kind!=="captured")throw Error("own A capture");
    expect(as.context).toBe(ca.context);expect(as.view).toBe(ca.view);expect(ca.view.blocks[0]?.text).toBe(a.fixture.text);
    expect(bs.context).toBe(bc);expect(bs.view).toBe(bv);
    const xa=await a.io.exportPortable(as,{context:ca.context,target:bank.target});expect(xa.kind).toBe("exported");
    if(xa.kind!=="exported")throw Error("own A export");
    expect(sha(xa.bytes)).toBe(a.fixture.portablePin.sha256);
    xa.bytes[0]=0;expect(sha(a.bytes)).toBe(a.fixture.portablePin.sha256);
    expect(as.context).toBe(ca.context);expect(as.view).toBe(ca.view);
    const cb=await b.io.captureSnapshot(bs,bc);expect(cb.kind).toBe("captured");
    if(cb.kind!=="captured")throw Error("own B capture");
    expect(bs.context).toBe(cb.context);expect(bs.view).toBe(cb.view);expect(cb.view.blocks[0]?.text).toBe(b.fixture.text);
    expect(as.context).toBe(ca.context);expect(as.view).toBe(ca.view);
    const xb=await b.io.exportPortable(bs,{context:cb.context,target:bank.target});expect(xb.kind).toBe("exported");
    if(xb.kind!=="exported")throw Error("own B export");
    expect(sha(xb.bytes)).toBe(b.fixture.portablePin.sha256);
    expect(sha(a.bytes)).not.toBe(sha(b.bytes));
    expect(bs.context).toBe(cb.context);expect(bs.view).toBe(cb.view);
    expect(ae).toEqual(["snapshot","snapshot"]);expect(be).toEqual(["snapshot","snapshot"]);
    expect([a.counters.captures,b.counters.captures,a.counters.exports,b.counters.exports]).toEqual([2,2,1,1]);
    expect(a.counters.invokes+b.counters.invokes).toBe(0);
  }finally{
    await sa.dispose();await sb.dispose();
  }
  const expected=bank.rows.find(row=>row.id==="owner-cleanup")!.eachFinal!;
  expect(a.counters).toEqual(expected);expect(b.counters).toEqual(expected);
  console.log("SDK007_OWNER_SCOPE_FINAL",JSON.stringify({counters:snapshot(),events:{A:ae,B:be},
    inputPins:{A:sha(a.bytes),B:sha(b.bytes)},traps,proxyTraps}));
});
