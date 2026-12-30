// Test-only original known ABI5 host adapter. The bounded writer/projection
// reader below is reused from accepted SDK-004's exact reviewed fixture;
// production headless SDK never imports this fixture or concrete binding.
import {
  SDK_SESSION_CONTRACT, registerExtensions, openRegisteredSession, invokeRegisteredCommand, resolveRegisteredRenderer,
  type BindingContext, type CommandBatch, type CommandOperation, type BindingCommandReply,
  type BindingDelivery, type BindingOperation, type ScopedSessionBinding,
  type ExtensionManifest, type ExtensionBindingCapabilities, type ExtensionProposal, type ExtensionCommand, type ExtensionRenderer,
} from "../../../packages/sdk/src/index.ts";
// Test-only explicit baseline capture, not a second public authority path.
import { captureSessionBaseline, subscribeSessionBinding } from "../../../packages/sdk/src/session.ts";
import type {
  ExchangeBinding, ExchangeInitializationOptions, ExchangeInitialization,
  DispatchContext, DocumentHandle, PortableTarget, SnapshotCompletion, TransferStarted, DecodedCompact,
} from "../../../crates/solace-wasm/browser/exchange.d.mts";

const TARGET: PortableTarget = { format: "solace.document", formatVersion: 1, encoding: "utf8-json" };
const MAX_FIXTURE = 1048576;
const dec = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const enc = new TextEncoder();
type Pin = { bytes: number; sha256: string };
type Inputs = { seed: Pin; command: Pin; expected: Pin; compact: Pin; descriptors: Pin };
type Approval = { manifest: { scope: string; abiRevision: number; actualFamilies: string[];
  artifacts: { kind: string; path: string; sizeBytes: number; sha256: string }[] } };
type SourceModel = {
  documentId: string; schema: { id: string; version: number };
  validationProfile: string; segmentationProfile: string;
  rootChildIds: string[]; blocks: unknown[];
};

function check(condition: unknown, label: string): asserts condition {
  if (!condition) throw Error(label);
}
function normalized(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(normalized);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).sort(([a], [b]) =>
    a < b ? -1 : a > b ? 1 : 0).map(([k, x]) => [k, normalized(x)]));
  return value;
}
function same(a: unknown, b: unknown, label: string): void {
  check(JSON.stringify(normalized(a)) === JSON.stringify(normalized(b)), label);
}
function ok<T>(result: { kind: string; value?: T }, label: string): T {
  check(result.kind === "ok" && "value" in result, label);
  return result.value as T;
}
const hex = (raw: Uint8Array) => [...raw].map(x => x.toString(16).padStart(2, "0")).join("");
const sha = async (raw: Uint8Array<ArrayBuffer>) => hex(new Uint8Array(await crypto.subtle.digest("SHA-256", raw)));
const sameBytes = (a: Uint8Array, b: Uint8Array) => a.length === b.length && a.every((v, i) => v === b[i]);

async function fetched(path: string, pin: Pin): Promise<Uint8Array<ArrayBuffer>> {
  check(pin.bytes > 0 && pin.bytes <= MAX_FIXTURE, "fixture-input-bound");
  const response = await fetch(path, { cache: "no-store", credentials: "omit", redirect: "error" });
  check(response.ok && response.body, "fixture-input-fetch");
  const bytes = new Uint8Array(pin.bytes);
  const reader = response.body.getReader();
  let total = 0;
  try {
    for (;;) {
      const part = await reader.read();
      if (part.done) break;
      check(total + part.value.length <= bytes.length, "fixture-input-size");
      bytes.set(part.value, total); total += part.value.length;
    }
  } finally { reader.releaseLock(); }
  check(total === bytes.length && await sha(bytes) === pin.sha256, "fixture-input-digest");
  return bytes;
}
async function initialize(approved: Approval): Promise<ExchangeBinding> {
  const manifest = approved.manifest;
  check(manifest.scope === "wasm007-explicit-exchange-v1" && manifest.abiRevision === 5, "actual-ordinary-profile");
  const row = manifest.artifacts.find(r => r.kind === "js-wrapper");
  check(row && row.path === "solace-bootstrap.mjs", "wrapper-role");
  const code = await fetched("/dist/" + row.path, { bytes: row.sizeBytes, sha256: row.sha256 });
  const blob = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
  try {
    const module = await import(blob) as { initializeExchange(options: ExchangeInitializationOptions): Promise<ExchangeInitialization> };
    check(typeof module.initializeExchange === "function" && !("runSealedParityFixture" in module), "ordinary-families");
    const ready = await module.initializeExchange({ artifactBaseUrl: new URL("/dist/", location.origin).href,
      approvedRecord: approved, requestedFamilies: manifest.actualFamilies.slice() });
    check(ready.kind === "ready", "actual-initialize");
    return ready.binding;
  } finally { URL.revokeObjectURL(blob); }
}
function plainContext(c: DispatchContext) {
  return { stamp: c.stamp, documentId: c.documentId, schemaId: c.schemaId, schemaVersion: c.schemaVersion,
    validationProfile: c.validationProfile, segmentationProfile: c.segmentationProfile,
    baseRevision: c.baseRevision, revision: c.revision };
}
function sameContext(a: DispatchContext, b: DispatchContext, label: string) {
  check(a.lineage === b.lineage, label + "-lineage"); same(plainContext(a), plainContext(b), label);
}

// A test-only bounded writer covers precisely the two authored trace frames.
// It consumes the actual SDK command values, not precomputed command bytes.
class Writer {
  private parts: number[] = [];
  u8(n: number) { check(Number.isInteger(n) && n >= 0 && n <= 255, "wire-u8"); this.parts.push(n); }
  num(n: number, bytes: number) {
    check(Number.isSafeInteger(n) && n >= 0 && BigInt(n) < (1n << BigInt(bytes * 8)), "wire-unsigned");
    this.big(BigInt(n), bytes);
  }
  big(n: bigint, bytes: number) {
    for (let i = 0; i < bytes; i++) { this.u8(Number(n & 255n)); n >>= 8n; }
  }
  i64(n: number) { check(Number.isSafeInteger(n), "wire-i64"); this.big(BigInt.asUintN(64, BigInt(n)), 8); }
  raw(raw: Uint8Array) { for (const byte of raw) this.u8(byte); }
  string(s: string, lengthBytes: number) {
    const bytes = enc.encode(s);
    if (lengthBytes === 2) check(bytes.length > 0 && bytes.length <= 256, "wire-identity-bound");
    this.num(bytes.length, lengthBytes); this.raw(bytes);
  }
  result() { return new Uint8Array(this.parts); }
}
function u64String(w: Writer, value: string) {
  check(/^(?:0|[1-9][0-9]*)$/.test(value) && BigInt(value) < 1n << 64n, "actual-stamp-revision");
  w.big(BigInt(value), 8);
}
function encodeTrace(command: CommandBatch, actual: DispatchContext): Uint8Array<ArrayBuffer> {
  const body = new Writer();
  u64String(body, actual.stamp);
  body.string(command.context.documentId, 2);
  body.string(actual.schemaId, 2); body.num(actual.schemaVersion, 4);
  body.string(actual.validationProfile, 2); body.string(actual.segmentationProfile, 2);
  u64String(body, command.context.revision);
  check(command.history.kind === "command", "trace-history-scope"); body.u8(0);
  check(command.selection.kind === "caret", "trace-selection-scope"); body.u8(1);
  const ep = command.selection.endpoint;
  body.string(ep.blockId, 2);
  body.u8({ "utf8-byte": 0, "utf16-code-unit": 1, "grapheme-ordinal": 2 }[ep.offset.unit]);
  body.i64(ep.offset.position); body.u8(ep.affinity === "after" ? 1 : 0);
  body.num(command.operations.length, 2);
  for (const op of command.operations) {
    const w = new Writer();
    let opcode: number;
    if (op.kind === "insert") {
      opcode = 1;
      w.u8(op.parent.kind === "root" ? 0 : 1);
      if (op.parent.kind === "block") w.string(op.parent.id, 2);
      w.num(op.index, 4); w.string(op.id, 2);
      w.u8(op.block.type === "group" ? 0 : op.block.type === "paragraph" ? 1 : 2);
      w.u8(op.block.type === "heading" ? op.block.level : 0);
      w.string(op.block.type === "group" ? "" : op.block.text, 4);
      const runs = op.block.type === "group" ? [] : op.block.markRuns;
      check(runs.length === 0, "trace-empty-insert-marks");
      w.num(runs.length, 4);
    } else {
      check(op.kind === "replace-text", "trace-operation-scope");
      opcode = 4;
      w.string(op.id, 2); w.i64(op.startByte); w.i64(op.endByte); w.string(op.text, 4);
    }
    const bytes = w.result(); body.u8(opcode); body.num(bytes.length, 4); body.raw(bytes);
  }
  const data = body.result(), frame = new Writer();
  frame.raw(enc.encode("SDP1")); frame.num(1, 2); frame.num(0, 2); frame.num(data.length + 12, 4); frame.raw(data);
  return frame.result();
}

// Literal independent SPS1 fixture reader adapted from the accepted
// ordinary exchange-fixture test. This is a test-only full known-model
// comparison, not a production SDK projection decoder or renderer.
function inspectProjection(raw: Uint8Array<ArrayBuffer>) {
  const v = new DataView(raw.buffer, raw.byteOffset, raw.byteLength); let p = 0;
  const take = (n: number) => { check(n >= 0 && p + n <= raw.length, "sps-extent"); const at = p; p += n; return at; };
  const u8 = () => v.getUint8(take(1)), u16 = () => v.getUint16(take(2), true),
    u32 = () => v.getUint32(take(4), true), u64 = () => v.getBigUint64(take(8), true).toString();
  const str = (n: number) => dec.decode(raw.subarray(take(n), p));
  const id = () => { const n = u16(); check(n > 0 && n <= 256, "sps-id"); return str(n); };
  same([str(4), u16(), u16(), u32()], ["SPS1", 1, 0, raw.length], "sps-frame");
  const stamp = u64(), documentId = id(), schemaId = id(), schemaVersion = u32(),
    validationProfile = id(), segmentationProfile = id(), revision = u64();
  const rootCount = u32(); check(rootCount <= 100000, "sps-roots");
  const rootChildIds = Array.from({ length: rootCount }, id);
  const blockCount = u32(); check(blockCount <= 100000, "sps-block-count");
  const blocks: unknown[] = [];
  for (let i = 0; i < blockCount; i++) {
    const blockId = id(), typeTag = u8(), level = u8(), count = u32();
    check(typeTag <= 2 && count <= 100000, "sps-type-and-child-count");
    const childIds = Array.from({ length: count }, id);
    const row = { blockId, childIds, properties: typeTag === 2 ? { level } : {},
      type: ["group", "paragraph", "heading"][typeTag] };
    const textLength = u32(); check(textLength <= 1048576, "sps-text");
    const text = str(textLength), runCount = u32(); check(runCount <= textLength, "sps-runs");
    const markRuns = [];
    for (let j = 0; j < runCount; j++) {
      const startByte = u32(), endByte = u32(), bits = u8(); check(bits > 0 && bits <= 3, "sps-mark");
      markRuns.push({ startByte, endByte, marks: [...(bits & 1 ? ["bold"] : []), ...(bits & 2 ? ["emphasis"] : [])] });
    }
    if (typeTag === 0) { check(textLength === 0 && runCount === 0 && level === 0, "sps-group"); blocks.push(row); }
    else blocks.push({ ...row, text, markRuns });
  }
  check(p === raw.length, "sps-complete");
  return { stamp, documentId, schemaId, schemaVersion, validationProfile, segmentationProfile, revision, rootChildIds, blocks };
}
function validateProjection(raw: Uint8Array<ArrayBuffer>, expectedBytes: Uint8Array, actual: DispatchContext) {
  const p = inspectProjection(raw), expected = JSON.parse(dec.decode(expectedBytes)) as SourceModel;
  same([p.stamp, p.revision, p.documentId, p.schemaId, p.schemaVersion, p.validationProfile, p.segmentationProfile],
    [actual.stamp, actual.revision, expected.documentId, expected.schema.id, expected.schema.version, expected.validationProfile, expected.segmentationProfile], "snapshot-full-context");
  same(p.rootChildIds, expected.rootChildIds, "snapshot-root-order");
  same(p.blocks, expected.blocks, "snapshot-exact-model");
  return p;
}
function receive(binding: ExchangeBinding, start: TransferStarted, actual: DispatchContext) {
  check(start.kind === "started" && start.context && start.total > 0 && start.total <= MAX_FIXTURE, "actual-transfer");
  sameContext(start.context, actual, "actual-transfer-scope");
  const owned = new Uint8Array(start.total);
  let offset = 0, index = 0;
  while (offset < start.total) {
    const chunk = binding.readChunk(start.transfer, index);
    check(chunk.kind === "chunk" && chunk.index === index && chunk.total === start.total, "actual-chunk");
    const length = Math.min(1048576, start.total - offset);
    check(chunk.bytes.length === length && chunk.end === (offset + length === start.total), "actual-chunk-extent");
    owned.set(chunk.bytes, offset); offset += length; index++;
  }
  const finish = binding.completeTransfer(start.transfer);
  check(finish.kind === "complete" && finish.total === start.total, "actual-transfer-complete");
  sameContext(finish.context, actual, "actual-transfer-complete-context");
  return { owned, completion: finish.completion, chunks: index };
}

const caret = { kind:"caret", endpoint:{blockId:"P1",offset:{unit:"utf8-byte",position:5},affinity:"after"} } as const;
const history = {kind:"command"} as const;
type View = Readonly<{raw:Uint8Array<ArrayBuffer>; witness:ReturnType<typeof inspectProjection>;
  completion:SnapshotCompletion; chunks:number; sha256:string}>;
type Event = { marker:string };

export async function runSdkExtensions({approvedRecord,inputs}:{approvedRecord:Approval;inputs:Inputs}) {
  const seed=await fetched("/input/seed",inputs.seed),expected=await fetched("/input/expected",inputs.expected);
  const command=await fetched("/input/command",inputs.command),compact=await fetched("/input/compact",inputs.compact);
  const descriptorBytes=await fetched("/input/descriptors",inputs.descriptors);
  type Declaration=Omit<ExtensionManifest,"origin"|"commands"|"renderers">&{
    commands:readonly Omit<ExtensionCommand,"propose">[];renderers:readonly Omit<ExtensionRenderer,"present">[];
  };
  const authored=JSON.parse(dec.decode(descriptorBytes)) as {schema:string;orderedManifests:Declaration[];
    knownCommand:{intent:string;operations:readonly CommandOperation[]}};
  check(authored.schema==="solace.sdk009-original-descriptor-source.v1"&&authored.orderedManifests.length===2,"admitted-descriptor-source");
  const firstData=authored.orderedManifests[0],secondData=authored.orderedManifests[1];
  check(firstData?.id==="fixture.structure"&&secondData?.id==="fixture.text"&&firstData.commands.length===1&&
    firstData.renderers.length===1&&secondData.commands.length===0&&secondData.renderers.length===0&&
    authored.knownCommand.intent==="nest","admitted-descriptor-order");
  const source=(JSON.parse(dec.decode(seed)) as SourceModel).documentId;
  const binding=await initialize(approvedRecord);
  let handle:DocumentHandle|null=null,current:DispatchContext|null=null;
  let originalLineage:DispatchContext["lineage"]|null=null,sdkLineage="";
  let factoryOpens=0,proposals=0,presentations=0,invokes=0,releases=0,detached=0,hostNotifications=0;
  let listener:((event:BindingDelivery<Event>)=>void)|undefined;
  let patchRaw:Uint8Array<ArrayBuffer>|null=null,acceptedTransition:ReturnType<typeof plainContext>|null=null;
  let tornDown=false;
  const wireObservations:{bytes:number;sha256:string}[]=[],baselines:{revision:string;bytes:number;sha256:string;chunks:number}[]=[];
  const context=(c:DispatchContext):BindingContext=>{
    check(c.lineage===originalLineage,"actual-issued-lineage");
    return Object.freeze({documentId:c.documentId,lineageId:sdkLineage,revision:c.revision});
  };
  const readCurrent=()=>{check(handle,"actual-handle-required");return ok<DispatchContext>(binding.readContext(handle),"actual-current");};
  const scopeNow=()=>{check(current&&handle,"actual-owner-required");return {current,handle};};
  const canonical=(c:DispatchContext,want:Uint8Array)=>{
    check(handle,"actual-export-handle");
    const exported=receive(binding,binding.beginExport(handle,TARGET),c);
    check(exported.completion===null&&sameBytes(exported.owned,want),"actual-canonical-export");
    return exported.owned;
  };
  const count=()=>ok<number>(binding.liveDocumentCount(),"native-live-count");
  try{
    same(count(),0,"fresh-real-instance");
    const factory={
      contract:SDK_SESSION_CONTRACT,profile:"sdk009-recorded-ordinary-abi5",
      open(request:{documentId:string;kind:string;input:Uint8Array}):ScopedSessionBinding<CommandBatch,BindingCommandReply,View,Event>{
        factoryOpens++;
        check(request.kind==="open"&&request.documentId===source&&sameBytes(request.input,seed),"actual-open-request");
        const opened=binding.openKnownPortable(request.input);
        check(opened.kind==="opened","actual-native-open");
        handle=opened.handle;current=readCurrent();originalLineage=current.lineage;
        sdkLineage="actual-issued-stamp:"+current.stamp;
        check(current.stamp==="1"&&current.revision==="0","native-initial-context");
        same([current.schemaId,current.schemaVersion,current.validationProfile,current.segmentationProfile],
          ["solace.review-core",1,"core-validation-v1","uax29-17.0.0-default-egc"],"actual-bound-schema-scope");
        return {
          identity:context(current),
          async capture(){
            const scoped=scopeNow(),actual=readCurrent();
            sameContext(actual,scoped.current,"actual-scope-before-capture");
            const snap=receive(binding,binding.beginSnapshot(scoped.handle),actual);
            check(snap.completion,"native-snapshot-completion");
            const witness=validateProjection(snap.owned,actual.revision==="0"?seed:expected,actual);
            return Object.freeze({context:context(actual),value:Object.freeze({raw:snap.owned,witness,completion:snap.completion,
              chunks:snap.chunks,sha256:await sha(snap.owned)})});
          },
          async invoke(request:BindingOperation<CommandBatch>):Promise<BindingCommandReply>{
            const scoped=scopeNow();
            same(request.context,context(scoped.current),"sdk-exact-held-scope");
            same(request.command.context,request.context,"sdk-command-context");
            const wire=encodeTrace(request.command,scoped.current);
            check(sameBytes(wire,command),"extension-proposal-exact-independent-wire");
            wireObservations.push({bytes:wire.length,sha256:await sha(wire)});invokes++;
            const raw=binding.dispatch(scoped.handle,scoped.current.lineage,wire);
            check(raw.kind==="accepted"&&raw.projection==="compact","actual-accepted-compact");
            const before=scoped.current;current=readCurrent();
            check(raw.context.lineage===before.lineage&&raw.context.baseRevision===request.context.revision,"actual-transition-scope");
            const patch=ok<DecodedCompact<DispatchContext>>(binding.readPatch(raw),"actual-issued-compact");
            check(patch.kind==="changed"&&patch.context===raw.context,"actual-compact-kind");
            patchRaw=new Uint8Array(ok<Uint8Array>(binding.readPatchBytes(raw),"actual-owned-compact"));
            check(sameBytes(patchRaw,compact),"actual-compact-exact-independent");
            acceptedTransition=plainContext(raw.context);
            same(plainContext(current),{...acceptedTransition,baseRevision:acceptedTransition.revision},"actual-current-versus-transition");
            const reply:BindingCommandReply={kind:"changed",context:context(raw.context),baseRevision:raw.context.baseRevision,
              changes:{records:patch.records,affectedIds:patch.affectedIds,rootListChanged:patch.rootListChanged,selection:patch.selection}};
            // Test-only port notification, not a native browser subscription.
            hostNotifications++;listener?.({context:reply.context,value:{marker:"actual-binding-result"}});
            return reply;
          },
          subscribe(deliver){listener=deliver;return()=>{detached++;listener=undefined;};},
          release(){const scoped=scopeNow();releases++;same(binding.close(scoped.handle),{kind:"closed"},"actual-sdk-close");},
        };
      },
    };
    const owner=Object.freeze({});
    const compatibility={
      bindingProfile:factory.profile,schema:{id:"solace.review-core",version:1,validationProfile:"core-validation-v1",
        segmentationProfile:"uax29-17.0.0-default-egc"},
      portable:TARGET,requiredFeatures:[],optionalFeatures:[],
    } as const;
    const caps:ExtensionBindingCapabilities={scope:compatibility,blocks:["group","paragraph","heading"],operations:["insert"],
      codecDirections:["read","write"],presentation:[{target:"fixture.web",owner}]};
    const origin={kind:"custom",maintainer:"original scoped synthetic fixture",sourceSha256:inputs.descriptors.sha256} as const;
    // The independently admitted descriptor bytes are the authority for
    // the original synthetic manifest metadata. Only explicitly selected
    // test callbacks are attached; no executable content is loaded from it.
    const first:ExtensionManifest={...firstData,origin,
      commands:firstData.commands.map(decl=>({...decl,propose(held,intent):ExtensionProposal{
        proposals++;check(intent===authored.knownCommand.intent,"explicit-host-intent");
        same(held,context(scopeNow().current),"proposal-actual-held-context");
        return {history,selection:caret,operations:authored.knownCommand.operations};
      }})),
      renderers:firstData.renderers.map(decl=>({...decl,present(value:unknown){presentations++;return value;}}))};
    const second:ExtensionManifest={...secondData,origin,commands:[],renderers:[]};
    const negativeRows=[
      ["duplicate", [first,first],"duplicate-extension-id"],
      ["incompatible-major",[first,{...second,api:{major:2,minimumMinor:0,maximumMinor:0}}],"incompatible-api-version"],
      ["incompatible-minor",[first,{...second,api:{major:1,minimumMinor:1,maximumMinor:2}}],"incompatible-api-version"],
      ["unsupported-custom",[first,{...second,blocks:[{id:"fixture.text.custom",blockType:"fixture.custom"}]}],"unsupported-capability"],
      ["duplicate-descriptor",[first,{...second,blocks:[
        {id:"fixture.text.paragraph",blockType:"paragraph"},{id:"fixture.text.paragraph",blockType:"heading"}]}],"duplicate-descriptor-id"],
    ] as const;
    const registrations=[];
    for(const [name,manifests,reason] of negativeRows){
      const refused=registerExtensions(factory,caps,manifests);
      same(refused,{kind:"refused",reason},"pre-session-typed-registration-refusal");
      const ledger={factoryOpens,proposals,presentations,invokes,nativeLive:count()};
      same(ledger,{factoryOpens:0,proposals:0,presentations:0,invokes:0,nativeLive:0},"actual-pre-session-no-allocation-or-proposal");
      registrations.push({case:name,refused,ledger});
    }
    const registered=registerExtensions(factory,caps,[first,second]);
    check(registered.kind==="registered","actual-extension-registration");
    const registry=registered.registry;
    same(registry.extensions.map(x=>x.id),["fixture.structure","fixture.text"],"exact-registered-order");
    same([factoryOpens,proposals,presentations,invokes,count()],[0,0,0,0,0],"registration-no-engine-allocation");
    const foreign=resolveRegisteredRenderer(registry,Object.freeze({}),"fixture.structure.present");
    same(foreign,{kind:"extension-refused",reason:"presentation-owner-mismatch"},"actual-foreign-host-refusal");
    const resolution=resolveRegisteredRenderer(registry,owner,"fixture.structure.present");
    check(resolution.kind==="resolved","actual-host-capability-resolution");
    same(presentations,0,"no-presentation-execution");
    const session=await openRegisteredSession(registry,{kind:"open",documentId:source,input:seed});
    same([factoryOpens,count()],[1,1],"actual-open-once");
    const rejectedUnready=await invokeRegisteredCommand(registry,session,"fixture.structure.insert",session.openContext,"nest");
    same(rejectedUnready,{kind:"extension-refused",reason:"not-ready"},"no-baseline-no-proposal");
    const install=(capture:{context:BindingContext;value:View})=>{
      const scoped=scopeNow();
      same(capture.context,context(scoped.current),"snapshot-held-context");
      const adopted=ok<DispatchContext>(binding.adoptSnapshot(scoped.handle,capture.value.completion),"actual-adopt-staged-baseline");
      sameContext(adopted,scoped.current,"actual-adopted-scope");current=adopted;
      baselines.push({revision:capture.context.revision,bytes:capture.value.raw.length,sha256:capture.value.sha256,chunks:capture.value.chunks});
      return true;
    };
    const initial=await captureSessionBaseline(session,install),initialNative=readCurrent();
    canonical(initialNative,seed);
    const sdkNotifications:Event[]=[];subscribeSessionBinding(session,e=>sdkNotifications.push(e.value));
    const result=await invokeRegisteredCommand(registry,session,"fixture.structure.insert",initial,"nest");
    check(result.kind==="changed","actual-registered-command-changed");
    same([result.context.revision,invokes,proposals,sdkNotifications.length],["1",1,1,0],"one-actual-command-no-optimistic-event");
    same([session.state,session.lastAdmittedContext?.revision],["open-needs-snapshot","0"],"scoped-not-sdk-projection");
    const after=readCurrent(),edited=canonical(after,expected);
    const fresh=await captureSessionBaseline(session,install);
    same(fresh.revision,"1","complete-current-baseline");
    const stale=await invokeRegisteredCommand(registry,session,"fixture.structure.insert",initial,"nest");
    same(stale,{kind:"extension-refused",reason:"wrong-revision"},"stale-registered-call");
    same([invokes,proposals,presentations],[1,1,0],"stale-no-callback-engine");
    sameContext(readCurrent(),after,"actual-stale-context-unchanged");
    const staleBytes=canonical(readCurrent(),expected);
    const dispose=session.dispose();same(session.dispose()===dispose,true,"double-dispose-identity");await dispose;
    same([releases,detached,count()],[1,1,0],"actual-close-once");
    check(binding.teardown().kind==="closed","actual-teardown");tornDown=true;
    check(patchRaw,"actual-owned-response-required");
    return {initial:plainContext(initialNative),acceptedTransition,after:plainContext(after),registrations,
      registeredOrder:registry.extensions.map(ext=>ext.id),registryContract:registry.contract,selectedApi:registry.selectedApi,registeredDescriptors:registry.extensions,
      foreignPresentation:foreign,resolvedRenderer:resolution.descriptor,rejectedUnready,resultKind:result.kind,compact:result.changes,
      patchHex:hex(patchRaw),editedHex:hex(edited),staleHex:hex(staleBytes),stale,
      baselines,wireObservations,factoryOpens,proposals,presentations,invokes,releases,detached,hostNotifications,
      sdkNotificationCount:sdkNotifications.length,liveAfterClose:0,scope:"known-only actual ABI5, source-scoped SDK extension fixture; no SDK projection/history or actual renderer execution"};
  }finally{if(!tornDown)binding.teardown();}
}
