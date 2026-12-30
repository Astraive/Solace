import { expect, test } from "bun:test";
import { SDK_SESSION_CONTRACT, openSession, captureSessionBaseline,
  type BindingContext, type BindingFactory, type BindingOperation, type ScopedSessionBinding } from "../src/session.ts";
import { type BindingCommandReply, type CommandBatch, type CommandOperation } from "../src/commands.ts";
import { SDK_EXTENSION_CONTRACT, registerExtensions, openRegisteredSession, invokeRegisteredCommand,
  resolveRegisteredRenderer, type ExtensionBindingCapabilities, type ExtensionManifest,
  type ExtensionProposal, type ExtensionRegistry, type RegistrationRefusalReason } from "../src/extensions.ts";

const scope = {
  bindingProfile: "recording-extension-v1",
  schema: { id: "solace.review-core", version: 1, validationProfile: "core-validation-v1",
    segmentationProfile: "uax29-17.0.0-default-egc" },
  portable: { format: "solace.document", formatVersion: 1, encoding: "utf8-json" },
  requiredFeatures: [], optionalFeatures: [],
} as const;
const ctx: BindingContext = Object.freeze({ documentId: "doc-ext-test", lineageId: "recording-L1", revision: "r0" });
const after: BindingContext = Object.freeze({ ...ctx, revision: "r1" });
const nested: readonly CommandOperation[] = [
  { kind: "insert", parent: { kind: "block", id: "G1" }, index: 1, id: "G3", block: { type: "group" } },
  { kind: "insert", parent: { kind: "block", id: "G3" }, index: 0, id: "P3",
    block: { type: "paragraph", text: "solar ink", markRuns: [] } },
];
const proposal: ExtensionProposal = { operations: nested, selection: { kind: "unrequested" }, history: { kind: "command" } };
const patch: BindingCommandReply = { kind: "changed", context: after, baseRevision: ctx.revision, changes: {
  rootListChanged: false, affectedIds: ["G3","G1","P3"],
  records: [
    { kind:"Insert",id:"G3",parent:"G1",index:1,block:{type:"group",headingLevel:0,text:"",markRuns:[]} },
    { kind:"Insert",id:"P3",parent:"G3",index:0,block:{type:"paragraph",headingLevel:0,text:"solar ink",markRuns:[]} },
  ], selection:{kind:"unrequested"},
} };
type View = { witness: string };
type Event = { marker: string };
type Reg = ExtensionRegistry<null, View, Event>;
function setup() {
  const calls: BindingOperation<CommandBatch>[] = [];
  let opens = 0, closes = 0, proposalCalls = 0, presentationCalls = 0;
  const owner = Object.freeze({});
  const port: ScopedSessionBinding<CommandBatch, BindingCommandReply, View, Event> = {
    identity: ctx,
    capture: () => ({context:ctx,value:{witness:"recording baseline"}}),
    invoke(request) { calls.push(request); return patch; },
    subscribe() { return () => {}; },
    release() { closes++; },
  };
  const factory: BindingFactory<null, CommandBatch, BindingCommandReply, View, Event> = {
    contract: SDK_SESSION_CONTRACT, profile: scope.bindingProfile,
    open() { opens++; return port; },
  };
  const caps: ExtensionBindingCapabilities = {
    scope, blocks:["group","paragraph","heading"], operations:["insert","replace-text"],
    codecDirections:["read","write"], presentation:[{target:"fixture.web",owner}],
  };
  const meta = { kind:"custom", maintainer:"synthetic fixture", sourceSha256:"a".repeat(64) } as const;
  const api = {major:1,minimumMinor:0,maximumMinor:0} as const;
  const first: ExtensionManifest = {
    id:"fixture.structure",revision:1,api,origin:meta,compatibility:scope,
    blocks:[{id:"fixture.structure.group",blockType:"group"}],
    commands:[{id:"fixture.structure.insert",operations:["insert"],propose(context,intent) {
      expect(context).toEqual(ctx); expect(Object.isFrozen(context)).toBe(true); expect(intent).toBe("nest");
      proposalCalls++; return proposal;
    }}],
    renderers:[{id:"fixture.structure.present",blockType:"group",target:"fixture.web",present(value) {
      presentationCalls++; return value;
    }}],
    codecs:[{id:"fixture.structure.read",direction:"read",format:"solace.document",formatVersion:1,encoding:"utf8-json"}],
  };
  const second: ExtensionManifest = {
    id:"fixture.text",revision:2,api,origin:meta,compatibility:scope,
    blocks:[{id:"fixture.text.paragraph",blockType:"paragraph"}],
    commands:[],renderers:[],
    codecs:[{id:"fixture.text.write",direction:"write",format:"solace.document",formatVersion:1,encoding:"utf8-json"}],
  };
  const counts=()=>({opens,closes,proposalCalls,presentationCalls,invokes:calls.length});
  return {factory,caps,first,second,owner,counts,calls};
}
function registered(s: ReturnType<typeof setup>): Reg {
  const result=registerExtensions(s.factory,s.caps,[s.first,s.second]);
  expect(result.kind).toBe("registered");
  if(result.kind!=="registered")throw Error("expected registered");
  return result.registry;
}
const request={kind:"open",documentId:ctx.documentId,input:null} as const;

test("two explicitly compatible original extensions preserve deterministic order, without opening or invoking a callback", () => {
  const s=setup(),registry=registered(s);
  expect(registry.contract).toBe(SDK_EXTENSION_CONTRACT);
  expect(registry.extensions.map(x=>x.id)).toEqual(["fixture.structure","fixture.text"]);
  expect(registry.extensions[0]!.commands[0]).toEqual({id:"fixture.structure.insert",operations:["insert"]});
  expect(registry.extensions[0]!.renderers[0]).toEqual({id:"fixture.structure.present",blockType:"group",target:"fixture.web"});
  expect(registry.extensions[1]!.codecs[0]!.direction).toBe("write");
  expect(Object.isFrozen(registry)).toBe(true);
  expect(Object.isFrozen(registry.extensions)).toBe(true);
  expect(Object.isFrozen(registry.extensions[0]!.commands[0]!.operations)).toBe(true);
  expect(s.counts()).toEqual({opens:0,closes:0,proposalCalls:0,presentationCalls:0,invokes:0});
});

test("collision, incompatible API, unsupported custom block and mismatched scope refuse atomically before factory open", () => {
  const s=setup();
  const cases: [readonly ExtensionManifest[],RegistrationRefusalReason][]=[
    [[s.first,s.first],"duplicate-extension-id"],
    [[s.first,{...s.second,blocks:[{id:"fixture.text.group",blockType:"group"}]}],"duplicate-block-mapping"],
    [[{...s.first,commands:[s.first.commands[0]!,s.first.commands[0]!]}],"duplicate-descriptor-id"],
    [[s.first,{...s.second,api:{major:2,minimumMinor:0,maximumMinor:0}}],"incompatible-api-version"],
    [[{...s.first,api:{major:1,minimumMinor:1,maximumMinor:2}}],"incompatible-api-version"],
    [[{...s.first,blocks:[{id:"fixture.structure.custom",blockType:"fixture.custom"}]}],"unsupported-capability"],
    [[{...s.first,compatibility:{...scope,schema:{...scope.schema,version:2}}}],"incompatible-scope"],
    [[{...s.first,blocks:[{id:"fixture.text.foreign",blockType:"group"}]}],"descriptor-owner-mismatch"],
    [[s.first,{...s.second,codecs:[{...s.second.codecs[0]!,direction:"read"}]}],"duplicate-codec-mapping"],
  ];
  for(const [manifest,reason] of cases){
    const refused=registerExtensions(s.factory,s.caps,manifest);
    expect(refused.kind).toBe("refused");
    if(refused.kind!=="refused")throw Error("expected refusal");
    expect(refused.reason).toBe(reason);
    expect("registry" in refused).toBe(false);
  }
  expect(s.counts()).toEqual({opens:0,closes:0,proposalCalls:0,presentationCalls:0,invokes:0});
  expect(registered(s).extensions.map(x=>x.id)).toEqual(["fixture.structure","fixture.text"]);
});

test("registered presentation resolution is exact host owner scoped, never automatically executed", () => {
  const s=setup(),registry=registered(s);
  expect(resolveRegisteredRenderer(registry,Object.freeze({}),"fixture.structure.present")).toEqual(
    {kind:"extension-refused",reason:"presentation-owner-mismatch"});
  expect(s.counts().presentationCalls).toBe(0);
  const result=resolveRegisteredRenderer(registry,s.owner,"fixture.structure.present");
  expect(result.kind).toBe("resolved");
  if(result.kind!=="resolved")throw Error("expected host resolution");
  expect(s.counts().presentationCalls).toBe(0);
  expect(result.present(Object.freeze({text:"owned host projection"}))).toEqual({text:"owned host projection"});
  expect(s.counts().presentationCalls).toBe(1);
});

test("registered command uses exact admitted context and existing checked path once, no fabricated projection", async () => {
  const s=setup(),registry=registered(s);
  const session=await openRegisteredSession(registry,request);
  expect(s.counts().opens).toBe(1);
  expect(await invokeRegisteredCommand(registry,session,"fixture.structure.insert",ctx,"nest"))
    .toEqual({kind:"extension-refused",reason:"not-ready"});
  await captureSessionBaseline(session,c=>c.value.witness==="recording baseline");
  expect(await invokeRegisteredCommand(registry,session,"fixture.structure.insert",{...ctx,revision:"stale"},"nest"))
    .toEqual({kind:"extension-refused",reason:"wrong-revision"});
  expect(await invokeRegisteredCommand(registry,session,"fixture.structure.insert",ctx,"nest",{authorize:()=>false}))
    .toEqual({kind:"extension-refused",reason:"unauthorized"});
  expect(s.counts().proposalCalls).toBe(0);
  expect(s.calls).toHaveLength(0);
  const result=await invokeRegisteredCommand(registry,session,"fixture.structure.insert",ctx,"nest");
  expect(result).toEqual(patch);
  expect(s.calls).toEqual([{context:ctx,command:{context:ctx,...proposal}}]);
  expect(s.counts().proposalCalls).toBe(1);
  expect(session.state).toBe("open-needs-snapshot");
  expect(session.lastAdmittedContext).toEqual(ctx);
  await session.dispose();
  expect(s.counts().closes).toBe(1);
});

test("foreign facade and forged registry cannot gain registered command authority", async () => {
  const s=setup(),registry=registered(s),other=setup(),foreign=await openSession(other.factory,request);
  await captureSessionBaseline(foreign,c=>c.value.witness==="recording baseline");
  expect(await invokeRegisteredCommand(registry,foreign,"fixture.structure.insert",ctx,"nest"))
    .toEqual({kind:"extension-refused",reason:"foreign-session"});
  expect(s.counts().proposalCalls).toBe(0);
  await foreign.dispose();
  await expect(openRegisteredSession({...registry},request)).rejects.toMatchObject({code:"invalid-registry"});
  expect(s.counts().opens).toBe(0);
});

test("a proposal cannot supply another context or perform an undeclared operation; no engine call", async () => {
  const s=setup();
  const malformed: ExtensionManifest={...s.first,commands:[
    { ...s.first.commands[0]!,propose:()=>({ ...proposal,context:{...ctx,revision:"evil"} }) as ExtensionProposal },
    { id:"fixture.structure.replace",operations:["insert"],propose:()=>({ ...proposal,
      operations:[{kind:"replace-text",id:"P1",startByte:0,endByte:0,text:"x"}] }) },
  ]};
  const got=registerExtensions(s.factory,s.caps,[malformed,s.second]);
  if(got.kind!=="registered")throw Error("expected registered");
  const session=await openRegisteredSession(got.registry,request);
  await captureSessionBaseline(session,c=>c.value.witness==="recording baseline");
  expect(await invokeRegisteredCommand(got.registry,session,"fixture.structure.insert",ctx,null))
    .toEqual({kind:"extension-refused",reason:"invalid-proposal"});
  expect(await invokeRegisteredCommand(got.registry,session,"fixture.structure.replace",ctx,null))
    .toEqual({kind:"extension-refused",reason:"undeclared-operation"});
  expect(s.calls).toHaveLength(0);
  expect(session.state).toBe("ready");
  await session.dispose();
});

test("reserved first-party claims and overlapping extension namespaces are refused before any open", () => {
  const s=setup();
  const reserved: ExtensionManifest={...s.first,id:"solace.unreviewed",origin:{...s.first.origin,kind:"first-party"},
    blocks:[],commands:[],renderers:[],codecs:[]};
  const child: ExtensionManifest={...s.second,id:"fixture.structure.child",blocks:[],commands:[],renderers:[],codecs:[]};
  expect(registerExtensions(s.factory,s.caps,[reserved])).toEqual({kind:"refused",reason:"reserved-namespace"});
  expect(registerExtensions(s.factory,s.caps,[s.first,child])).toEqual({kind:"refused",reason:"overlapping-extension-namespace"});
  expect(registerExtensions(s.factory,s.caps,[child,s.first])).toEqual({kind:"refused",reason:"overlapping-extension-namespace"});
  expect(s.counts().opens).toBe(0);
});

test("an ordinary host configuration change during opening cancellation check cannot substitute another factory method", async () => {
  const s=setup();
  const original=s.factory.open;
  let substituteCalls=0;
  const reg=registered(s);
  await expect(openRegisteredSession(reg,request,()=>{
    Object.defineProperty(s.factory,"open",{value:(req:typeof request)=>{
      substituteCalls++;return original(req);
    },configurable:true,writable:true,enumerable:true});
    return false;
  })).rejects.toMatchObject({code:"factory-changed"});
  expect(substituteCalls).toBe(0);
  expect(s.counts().opens).toBe(0);
});

test("factory drift while genuine async open resolves does not attach the session and releases its one handed-over port", async () => {
  const s=setup();
  const delayed={...s.factory,async open(req:typeof request){
    const port=await s.factory.open(req);
    Object.defineProperty(delayed,"profile",{value:"another-profile",configurable:true,writable:true,enumerable:true});
    return port;
  }};
  const got=registerExtensions(delayed,s.caps,[s.first,s.second]);
  if(got.kind!=="registered")throw Error("expected registered");
  await expect(openRegisteredSession(got.registry,request)).rejects.toMatchObject({code:"factory-changed"});
  expect(s.counts()).toEqual({opens:1,closes:1,proposalCalls:0,presentationCalls:0,invokes:0});
});

test("registry captures original own metadata and callback references, not caller-owned mutable manifests", () => {
  const s=setup();
  const mutableOps:["insert"]=["insert"];
  const command={...s.first.commands[0]!,operations:mutableOps};
  const modified={...s.first,commands:[command]};
  const got=registerExtensions(s.factory,s.caps,[modified,s.second]);
  if(got.kind!=="registered")throw Error("expected registered");
  mutableOps.pop();
  Object.defineProperty(command,"propose",{value:()=>{throw Error("replaced");}});
  expect(got.registry.extensions[0]!.commands[0]!.operations).toEqual(["insert"]);
  expect(s.counts().proposalCalls).toBe(0);
});

test("a controlled proposal config drift does not enter the original authority", async () => {
  const s=setup();
  const modified:ExtensionManifest={...s.first,commands:[{...s.first.commands[0]!,
    propose:()=>{Object.defineProperty(s.factory,"profile",{value:"new-profile",configurable:true});return proposal;}}]};
  const got=registerExtensions(s.factory,s.caps,[modified,s.second]);
  if(got.kind!=="registered")throw Error("expected registered");
  const session=await openRegisteredSession(got.registry,request);
  await captureSessionBaseline(session,c=>c.value.witness==="recording baseline");
  expect(await invokeRegisteredCommand(got.registry,session,"fixture.structure.insert",ctx,"nest"))
    .toEqual({kind:"extension-refused",reason:"factory-changed"});
  expect(s.calls).toHaveLength(0);
  await session.dispose();
});

test("registration validates own fields without executing an accessor on a caller's descriptor", () => {
  const s=setup(), manifest={...s.first};let reads=0;
  Object.defineProperty(manifest,"commands",{get(){reads++;return s.first.commands;},enumerable:true});
  expect(registerExtensions(s.factory,s.caps,[manifest])).toEqual({kind:"refused",reason:"invalid-manifest"});
  expect(reads).toBe(0);expect(s.counts().opens).toBe(0);
});

test("a later checked submission authorization callback cannot change the selected factory and still invoke authority", async () => {
  const s=setup(),registry=registered(s),session=await openRegisteredSession(registry,request);
  await captureSessionBaseline(session,c=>c.value.witness==="recording baseline");
  let approvals=0;
  const result=await invokeRegisteredCommand(registry,session,"fixture.structure.insert",ctx,"nest",{
    authorize:()=>{
      approvals++;
      if(approvals===2)Object.defineProperty(s.factory,"profile",{value:"changed-at-entry",configurable:true});
      return true;
    },
  });
  expect(result).toEqual({kind:"extension-refused",reason:"factory-changed"});
  expect(approvals).toBe(2);
  expect(s.calls).toHaveLength(0);
  expect(s.counts().proposalCalls).toBe(1);
  await session.dispose();
});
