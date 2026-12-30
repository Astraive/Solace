import { SDK_SESSION_CONTRACT, openSession, SessionLifecycleError,
  type BindingContext, type BindingFactory, type EditingSession, type SessionOpenRequest } from "./session.js";
import { submitBatch, type BindingCommandReply, type CommandBatch, type CommandOperation,
  type CommandOptions, type CommandOutcome } from "./commands.js";

/** Host-selected extension metadata for the reviewed known-only v1 scope.
 * Registration is not a new core schema, renderer runtime or security sandbox. */
export const SDK_EXTENSION_CONTRACT = "sdk-extension-v1" as const;
export type ExtensionOperation = CommandOperation["kind"];
export type ExtensionProposal = Readonly<Omit<CommandBatch, "context">>;
export type ExtensionCompatibility = Readonly<{
  bindingProfile: string;
  schema: Readonly<{ id: string; version: number; validationProfile: string; segmentationProfile: string }>;
  portable: Readonly<{ format: string; formatVersion: number; encoding: string }>;
  requiredFeatures: readonly string[];
  optionalFeatures: readonly string[];
}>;
export type ExtensionBindingCapabilities = Readonly<{
  /** An explicit declaration by the host of its reviewed injected binding.
   * It cannot install custom meanings in the authority. */
  scope: ExtensionCompatibility;
  blocks: readonly string[];
  operations: readonly ExtensionOperation[];
  codecDirections: readonly ("read" | "write")[];
  presentation: readonly Readonly<{ target: string; owner: object }>[];
}>;
export type ExtensionApiRange = Readonly<{ major: number; minimumMinor: number; maximumMinor: number }>;
export type ExtensionOrigin = Readonly<{
  kind: "first-party" | "custom"; maintainer: string; sourceSha256: string;
}>;
export type ExtensionBlock = Readonly<{ id: string; blockType: string }>;
export type ExtensionCommand = Readonly<{
  id: string; operations: readonly ExtensionOperation[];
  /** Trusted host-selected proposal callback. It gets no session or binding
   * reference here, and cannot choose another live context. */
  propose: (context: BindingContext, intent: unknown) => ExtensionProposal;
}>;
export type ExtensionRenderer = Readonly<{
  id: string; blockType: string; target: string;
  /** Host-selected presentation function, never automatically invoked. */
  present: (projection: unknown) => unknown;
}>;
export type ExtensionCodec = Readonly<{
  id: string; direction: "read" | "write"; format: string; formatVersion: number; encoding: string;
}>;
export type ExtensionManifest = Readonly<{
  id: string; revision: number; api: ExtensionApiRange; origin: ExtensionOrigin;
  compatibility: ExtensionCompatibility;
  blocks: readonly ExtensionBlock[];
  commands: readonly ExtensionCommand[];
  renderers: readonly ExtensionRenderer[];
  codecs: readonly ExtensionCodec[];
}>;
export type RegisteredExtension = Readonly<{
  id: string; revision: number; api: ExtensionApiRange; origin: ExtensionOrigin;
  compatibility: ExtensionCompatibility;
  blocks: readonly ExtensionBlock[];
  commands: readonly Readonly<Omit<ExtensionCommand, "propose">>[];
  renderers: readonly Readonly<Omit<ExtensionRenderer, "present">>[];
  codecs: readonly ExtensionCodec[];
}>;
declare const registryTypes: unique symbol;
export interface ExtensionRegistry<Input, View, Event> {
  readonly [registryTypes]?: (types: [Input, View, Event]) => [Input, View, Event];
  readonly contract: typeof SDK_EXTENSION_CONTRACT;
  readonly selectedApi: Readonly<{ major: 1; minor: 0 }>;
  readonly compatibility: ExtensionCompatibility;
  /** The exact finite host registration order, with no executable callbacks. */
  readonly extensions: readonly RegisteredExtension[];
}
export type RegistrationRefusalReason = "invalid-factory" | "invalid-capabilities" | "invalid-manifest"
  | "incompatible-api-version" | "incompatible-scope" | "reserved-namespace" | "unsupported-capability"
  | "descriptor-owner-mismatch" | "descriptor-limit" | "duplicate-extension-id" | "overlapping-extension-namespace" | "duplicate-descriptor-id"
  | "duplicate-block-mapping" | "duplicate-renderer-mapping" | "duplicate-codec-mapping";
export type RegistrationResult<Input, View, Event> =
  | { readonly kind: "registered"; readonly registry: ExtensionRegistry<Input, View, Event> }
  | { readonly kind: "refused"; readonly reason: RegistrationRefusalReason };
export type ExtensionRefusalReason = "invalid-registry" | "factory-changed" | "foreign-session"
  | "unknown-command" | "unknown-renderer" | "presentation-owner-mismatch" | "wrong-revision" | "scope-mismatch"
  | "not-ready" | "busy" | "disposed" | "invalid-context" | "invalid-proposal" | "undeclared-operation"
  | "invalid-controls" | "unauthorized" | "cancelled" | "proposal-failed";
export type ExtensionRefusal = Readonly<{ kind: "extension-refused"; reason: ExtensionRefusalReason }>;
export type ExtensionCommandOutcome = CommandOutcome | ExtensionRefusal;
export type RendererResolution = ExtensionRefusal | Readonly<{
  kind: "resolved"; descriptor: Readonly<Omit<ExtensionRenderer, "present">>;
  /** Explicit host-only invocation; no session reference is supplied. */
  present: (projection: unknown) => unknown;
}>;
export class ExtensionLifecycleError extends Error {
  constructor(readonly code: "invalid-registry" | "factory-changed") {
    super(code); this.name = "ExtensionLifecycleError";
  }
}

const KNOWN_BLOCKS = ["group", "paragraph", "heading"] as const;
const KNOWN_OPERATIONS = ["insert", "delete", "move", "replace-text", "mark-edit", "property-patch", "split", "join"] as const;
const MAX_EXTENSIONS = 32;
const MAX_DESCRIPTORS = 256;
const MAX_ROLE_DESCRIPTORS = 64;
const MAX_PROPOSAL_OPERATIONS = 1024;
const ID = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?:\.[a-z][a-z0-9]*(?:-[a-z0-9]+)*)+$/;
class Refusal extends Error { constructor(readonly reason: RegistrationRefusalReason) { super(reason); } }
type ObjectRow = Record<string, unknown>;
const fail = (reason: RegistrationRefusalReason): never => { throw new Refusal(reason); };

function row(value: unknown, keys: readonly string[], reason: RegistrationRefusalReason, optional: readonly string[] = []): ObjectRow {
  if (!value || typeof value !== "object" || Array.isArray(value)
      || ![Object.prototype, null].includes(Object.getPrototypeOf(value))) return fail(reason);
  const names = Reflect.ownKeys(value);
  if (names.length > keys.length + optional.length
      || names.some(key => typeof key !== "string" || (!keys.includes(key) && !optional.includes(key)))
      || keys.some(key => !names.includes(key))) return fail(reason);
  const out: ObjectRow = Object.create(null);
  for (const name of names as string[]) {
    const descriptor = Object.getOwnPropertyDescriptor(value, name);
    if (!descriptor || !("value" in descriptor) || !descriptor.enumerable) return fail(reason);
    out[name] = descriptor.value;
  }
  return out;
}
function list(value: unknown, cap: number, reason: RegistrationRefusalReason): unknown[] {
  if (!Array.isArray(value) || Object.getPrototypeOf(value) !== Array.prototype || value.length > cap
      || Reflect.ownKeys(value).length !== value.length + 1) return fail(reason);
  const out: unknown[] = [];
  for (let i=0; i<value.length; i++) {
    const item = Object.getOwnPropertyDescriptor(value, String(i));
    if (!item || !("value" in item) || !item.enumerable) return fail(reason);
    out.push(item.value);
  }
  return out;
}
function text(value: unknown, reason: RegistrationRefusalReason, maximum=256): string {
  if (typeof value !== "string" || !value.trim().length || value.length > maximum) return fail(reason);
  return value;
}
function identifier(value: unknown, reason: RegistrationRefusalReason): string {
  const name=text(value,reason,128);
  if (!ID.test(name)) return fail(reason);
  return name;
}
function integer(value: unknown, reason: RegistrationRefusalReason, minimum=0): number {
  if (typeof value!=="number" || !Number.isSafeInteger(value) || value<minimum) return fail(reason);
  return value;
}
function enumValue<T extends string>(value: unknown, allowed: readonly T[], reason: RegistrationRefusalReason): T {
  return typeof value==="string" && (allowed as readonly string[]).includes(value) ? value as T : fail(reason);
}
function uniqueEnums<T extends string>(value: unknown, allowed: readonly T[], reason: RegistrationRefusalReason): readonly T[] {
  const out=list(value,allowed.length,reason).map(item=>enumValue(item,allowed,reason));
  if (new Set(out).size!==out.length) return fail(reason);
  return Object.freeze(out);
}
function callback<T extends (...args: never[])=>unknown>(value:unknown, reason:RegistrationRefusalReason): T {
  return typeof value==="function" ? value as T : fail(reason);
}
function frozenScope(value:unknown, reason:RegistrationRefusalReason): ExtensionCompatibility {
  const r=row(value,["bindingProfile","schema","portable","requiredFeatures","optionalFeatures"],reason);
  const schema=row(r.schema,["id","version","validationProfile","segmentationProfile"],reason);
  const portable=row(r.portable,["format","formatVersion","encoding"],reason);
  const result = Object.freeze({
    bindingProfile:text(r.bindingProfile,reason),
    schema:Object.freeze({id:text(schema.id,reason),version:integer(schema.version,reason,1),
      validationProfile:text(schema.validationProfile,reason),segmentationProfile:text(schema.segmentationProfile,reason)}),
    portable:Object.freeze({format:text(portable.format,reason),formatVersion:integer(portable.formatVersion,reason,1),
      encoding:text(portable.encoding,reason)}),
    requiredFeatures:Object.freeze(list(r.requiredFeatures,0,reason) as string[]),
    optionalFeatures:Object.freeze(list(r.optionalFeatures,0,reason) as string[]),
  });
  // This scoped implementation cannot install JS-only schema semantics or
  // reinterpret unqualified feature values/codec migration.
  if (result.schema.id!=="solace.review-core" || result.schema.version!==1 ||
      result.schema.validationProfile!=="core-validation-v1" ||
      result.schema.segmentationProfile!=="uax29-17.0.0-default-egc" ||
      result.portable.format!=="solace.document" || result.portable.formatVersion!==1 ||
      result.portable.encoding!=="utf8-json") return fail(reason);
  return result;
}
function api(value:unknown): ExtensionApiRange {
  const r=row(value,["major","minimumMinor","maximumMinor"],"invalid-manifest");
  const major=integer(r.major,"invalid-manifest",1), minimumMinor=integer(r.minimumMinor,"invalid-manifest"),
    maximumMinor=integer(r.maximumMinor,"invalid-manifest");
  if (major!==1 || minimumMinor>maximumMinor || minimumMinor>0) return fail("incompatible-api-version");
  return Object.freeze({major,minimumMinor,maximumMinor});
}
function origin(value:unknown, extensionId:string): ExtensionOrigin {
  const r=row(value,["kind","maintainer","sourceSha256"],"invalid-manifest");
  const kind=enumValue(r.kind,["first-party","custom"],"invalid-manifest");
  // This initial scoped registry has no trusted first-party descriptor
  // allowlist. Self-asserted origin metadata must not grant the namespace.
  if (extensionId.startsWith("solace.")) return fail("reserved-namespace");
  const sourceSha256=text(r.sourceSha256,"invalid-manifest",64);
  if (!/^[0-9a-f]{64}$/.test(sourceSha256)) return fail("invalid-manifest");
  return Object.freeze({kind,maintainer:text(r.maintainer,"invalid-manifest"),sourceSha256});
}
type Factory<I,V,E> = BindingFactory<I, CommandBatch, BindingCommandReply, V, E>;
type Runtime<I,V,E> = {
  factory: Factory<I,V,E>;
  factoryOpen: Factory<I,V,E>["open"];
  scope: ExtensionCompatibility;
  commands: Map<string, ExtensionCommand>;
  renderers: Map<string, ExtensionRenderer>;
  owners: Map<string, object>;
};
const registries = new WeakMap<object, unknown>();
const registeredSessions = new WeakMap<object, object>();
const activeCommands = new WeakSet<object>();
function runtime<I,V,E>(registry:ExtensionRegistry<I,V,E>): Runtime<I,V,E> {
  const data=registries.get(registry);
  if (!data) throw new ExtensionLifecycleError("invalid-registry");
  return data as Runtime<I,V,E>;
}
function factoryFields<I,V,E>(factory:Factory<I,V,E>) {
  if (!factory || typeof factory!=="object") return fail("invalid-factory");
  // Use ordinary own data fields so the guarded open cannot invoke a
  // substituted getter after checking the originally selected method.
  const fields=["contract","profile","open"].map(key=>Object.getOwnPropertyDescriptor(factory,key));
  if(fields.some(field=>!field||!("value" in field))) return fail("invalid-factory");
  const contract=fields[0]!.value, profile=fields[1]!.value, open=fields[2]!.value;
  if(contract!==SDK_SESSION_CONTRACT||typeof profile!=="string"||typeof open!=="function") return fail("invalid-factory");
  return {profile:profile as string,open:open as Factory<I,V,E>["open"]};
}
function factoryMatches<I,V,E>(r:Runtime<I,V,E>): boolean {
  try { const selected=factoryFields(r.factory); return selected.profile===r.scope.bindingProfile&&selected.open===r.factoryOpen; }
  catch { return false; }
}
const refusal = (reason:ExtensionRefusalReason): ExtensionRefusal => Object.freeze({kind:"extension-refused",reason});

export function registerExtensions<I,V,E>(
  factory:Factory<I,V,E>, declaration:ExtensionBindingCapabilities, manifests:readonly ExtensionManifest[],
):RegistrationResult<I,V,E> {
  try {
    const selected=factoryFields(factory),factoryOpen=selected.open;
    const cap=row(declaration,["scope","blocks","operations","codecDirections","presentation"],"invalid-capabilities");
    const scope=frozenScope(cap.scope,"invalid-capabilities");
    if (scope.bindingProfile!==selected.profile) return fail("invalid-factory");
    const blocks=uniqueEnums(cap.blocks,KNOWN_BLOCKS,"invalid-capabilities");
    const operations=uniqueEnums(cap.operations,KNOWN_OPERATIONS,"invalid-capabilities");
    const codecDirections=uniqueEnums(cap.codecDirections,["read","write"],"invalid-capabilities");
    const owners=new Map<string,object>();
    for (const item of list(cap.presentation,MAX_ROLE_DESCRIPTORS,"invalid-capabilities")) {
      const p=row(item,["target","owner"],"invalid-capabilities"),target=identifier(p.target,"invalid-capabilities");
      if (!p.owner || typeof p.owner!=="object" || owners.has(target)) return fail("invalid-capabilities");
      owners.set(target,p.owner);
    }
    const extensionIds=new Set<string>(), descriptorIds=new Set<string>(), mappedBlocks=new Set<string>();
    const mappedRenderers=new Set<string>(), mappedCodecs=new Set<string>();
    const commands=new Map<string,ExtensionCommand>(), renderers=new Map<string,ExtensionRenderer>();
    const accepted:RegisteredExtension[]=[];
    let descriptorCount=0;
    const rows=list(manifests,MAX_EXTENSIONS,"descriptor-limit");
    for (const entry of rows) {
      const r=row(entry,["id","revision","api","origin","compatibility","blocks","commands","renderers","codecs"],"invalid-manifest");
      const id=identifier(r.id,"invalid-manifest");
      if (extensionIds.has(id)) return fail("duplicate-extension-id");
      for(const prior of extensionIds) if(prior.startsWith(id+".")||id.startsWith(prior+"."))
        return fail("overlapping-extension-namespace");
      extensionIds.add(id);
      const revision=integer(r.revision,"invalid-manifest",1), version=api(r.api), source=origin(r.origin,id);
      const compatible=frozenScope(r.compatibility,"incompatible-scope");
      if (JSON.stringify(compatible)!==JSON.stringify(scope)) return fail("incompatible-scope");
      function descriptorId(value:unknown): string {
        const descriptor=identifier(value,"invalid-manifest");
        if (!descriptor.startsWith(id+".")) return fail("descriptor-owner-mismatch");
        if (descriptorIds.has(descriptor)) return fail("duplicate-descriptor-id");
        if (++descriptorCount>MAX_DESCRIPTORS) return fail("descriptor-limit");
        descriptorIds.add(descriptor); return descriptor;
      }
      const blockRows:ExtensionBlock[]=[];
      for (const value of list(r.blocks,MAX_ROLE_DESCRIPTORS,"descriptor-limit")) {
        const b=row(value,["id","blockType"],"invalid-manifest"), descriptor=descriptorId(b.id);
        const blockType=enumValue(b.blockType,blocks,"unsupported-capability");
        if (mappedBlocks.has(blockType)) return fail("duplicate-block-mapping");
        mappedBlocks.add(blockType);blockRows.push(Object.freeze({id:descriptor,blockType}));
      }
      const commandRows:RegisteredExtension["commands"][number][]=[];
      for (const value of list(r.commands,MAX_ROLE_DESCRIPTORS,"descriptor-limit")) {
        const c=row(value,["id","operations","propose"],"invalid-manifest"),descriptor=descriptorId(c.id);
        const families=uniqueEnums(c.operations,operations,"unsupported-capability");
        if (!families.length) return fail("unsupported-capability");
        const propose=callback<ExtensionCommand["propose"]>(c.propose,"invalid-manifest");
        commands.set(descriptor,Object.freeze({id:descriptor,operations:families,propose}));
        commandRows.push(Object.freeze({id:descriptor,operations:families}));
      }
      const rendererRows:RegisteredExtension["renderers"][number][]=[];
      for (const value of list(r.renderers,MAX_ROLE_DESCRIPTORS,"descriptor-limit")) {
        const p=row(value,["id","blockType","target","present"],"invalid-manifest"),descriptor=descriptorId(p.id);
        const blockType=enumValue(p.blockType,blocks,"unsupported-capability"),target=identifier(p.target,"invalid-manifest");
        if(!owners.has(target))return fail("unsupported-capability");
        const key=target+":"+blockType;
        if(mappedRenderers.has(key))return fail("duplicate-renderer-mapping");
        mappedRenderers.add(key);
        const present=callback<ExtensionRenderer["present"]>(p.present,"invalid-manifest");
        renderers.set(descriptor,Object.freeze({id:descriptor,blockType,target,present}));
        rendererRows.push(Object.freeze({id:descriptor,blockType,target}));
      }
      const codecs:ExtensionCodec[]=[];
      for (const value of list(r.codecs,MAX_ROLE_DESCRIPTORS,"descriptor-limit")) {
        const c=row(value,["id","direction","format","formatVersion","encoding"],"invalid-manifest"),descriptor=descriptorId(c.id);
        const direction=enumValue(c.direction,codecDirections,"unsupported-capability");
        if(c.format!==scope.portable.format || c.formatVersion!==scope.portable.formatVersion || c.encoding!==scope.portable.encoding)
          return fail("unsupported-capability");
        if(mappedCodecs.has(direction))return fail("duplicate-codec-mapping");
        mappedCodecs.add(direction);
        codecs.push(Object.freeze({id:descriptor,direction,...scope.portable}));
      }
      accepted.push(Object.freeze({id,revision,api:version,origin:source,compatibility:compatible,
        blocks:Object.freeze(blockRows),commands:Object.freeze(commandRows),renderers:Object.freeze(rendererRows),codecs:Object.freeze(codecs)}));
    }
    // No registry identity or executable callback is published until the
    // whole finite descriptor set and bound factory are checked.
    const internal:Runtime<I,V,E>={factory,factoryOpen,scope,commands,renderers,owners};
    if(!factoryMatches(internal))return fail("invalid-factory");
    const registry:ExtensionRegistry<I,V,E>=Object.freeze({contract:SDK_EXTENSION_CONTRACT,
      selectedApi:Object.freeze({major:1,minor:0} as const),compatibility:scope,extensions:Object.freeze(accepted)});
    registries.set(registry,internal);
    return Object.freeze({kind:"registered",registry});
  } catch(error) {
    return Object.freeze({kind:"refused",reason:error instanceof Refusal ? error.reason : "invalid-manifest"});
  }
}

/** Only a genuine registry minted by successful complete registration can
 * open an extension-associated session; the original lifecycle still owns
 * opening/cancellation/cleanup. Nothing in registration invokes it. */
export async function openRegisteredSession<I,V,E>(registry:ExtensionRegistry<I,V,E>,
  request:SessionOpenRequest<I>, cancelled?:()=>boolean):Promise<EditingSession<CommandBatch,BindingCommandReply,V,E>> {
  const r=runtime(registry);
  if(!factoryMatches(r))throw new ExtensionLifecycleError("factory-changed");
  let owned:SessionOpenRequest<I>;
  try {
    const input=row(request,["kind","documentId","input"],"invalid-manifest");
    if(input.kind!=="create"&&input.kind!=="open")throw Error("invalid-open");
    owned=Object.freeze({kind:input.kind,documentId:text(input.documentId,"invalid-manifest"),input:input.input as I});
  } catch {throw new SessionLifecycleError("invalid-open");}
  const guardedCancel=()=>{
    const result=cancelled?.()??false;
    if(!factoryMatches(r))throw new ExtensionLifecycleError("factory-changed");
    return result;
  };
  // openSession checks cancellation before the open and after handed-over
  // resources. Its existing cleanup owns a refused partial open.
  const session=await openSession(r.factory,owned,guardedCancel);
  if(!factoryMatches(r)){
    await session.dispose();
    throw new ExtensionLifecycleError("factory-changed");
  }
  registeredSessions.set(session,registry);
  return session;
}

/** Resolution is explicit host capability identity, not a privilege or a
 * code sandbox. SDK never invokes presentation merely on registration. */
export function resolveRegisteredRenderer<I,V,E>(registry:ExtensionRegistry<I,V,E>,owner:object,id:string):RendererResolution {
  let r:Runtime<I,V,E>;
  try {r=runtime(registry);} catch {return refusal("invalid-registry");}
  const descriptor=r.renderers.get(id);
  if(!descriptor)return refusal("unknown-renderer");
  if(r.owners.get(descriptor.target)!==owner)return refusal("presentation-owner-mismatch");
  const present=descriptor.present;
  return Object.freeze({kind:"resolved",descriptor:Object.freeze({id:descriptor.id,blockType:descriptor.blockType,target:descriptor.target}),
    present:(projection:unknown)=>present(projection)});
}

function commandContext(value:unknown):BindingContext {
  const c=row(value,["documentId","lineageId","revision"],"invalid-manifest");
  return Object.freeze({documentId:text(c.documentId,"invalid-manifest"),
    lineageId:text(c.lineageId,"invalid-manifest"),revision:text(c.revision,"invalid-manifest")});
}

/** Resolve explicit host intent against the exact caller-supplied ready
 * context; propose only, then use the existing checked command API. */
export async function invokeRegisteredCommand<I,V,E>(
  registry:ExtensionRegistry<I,V,E>,session:EditingSession<CommandBatch,BindingCommandReply,V,E>,
  id:string,expected:BindingContext,intent:unknown,options:CommandOptions={},
):Promise<ExtensionCommandOutcome> {
  let r:Runtime<I,V,E>;
  try{r=runtime(registry);}catch{return refusal("invalid-registry");}
  if(registeredSessions.get(session)!==registry)return refusal("foreign-session");
  if(!factoryMatches(r))return refusal("factory-changed");
  const command=r.commands.get(id);
  if(!command)return refusal("unknown-command");
  if(session.state==="disposing"||session.state==="disposed")return refusal("disposed");
  if(session.state!=="ready"||!session.lastAdmittedContext)return refusal("not-ready");
  if(activeCommands.has(session))return refusal("busy");
  let context:BindingContext;
  try{context=commandContext(expected);}catch{return refusal("invalid-context");}
  const held=session.lastAdmittedContext;
  if(context.documentId!==held.documentId||context.lineageId!==held.lineageId)return refusal("scope-mismatch");
  if(context.revision!==held.revision)return refusal("wrong-revision");
  let controls:CommandOptions;
  try{
    const v=row(options,[],"invalid-manifest",["authorize","cancelled"]);
    if(("authorize" in v && typeof v.authorize!=="function")||("cancelled" in v&&typeof v.cancelled!=="function"))
      return refusal("invalid-controls");
    controls=Object.freeze({...(v.authorize===undefined?{}:{authorize:v.authorize as ()=>boolean}),
      ...(v.cancelled===undefined?{}:{cancelled:v.cancelled as ()=>boolean})});
  }catch{return refusal("invalid-controls");}
  activeCommands.add(session);
  try{
    try{if(controls.cancelled?.())return refusal("cancelled");}catch{return refusal("cancelled");}
    try{if(controls.authorize&&!controls.authorize())return refusal("unauthorized");}catch{return refusal("unauthorized");}
    // Recheck state/scope after trusted host controls and prior to invoking
    // an explicit host-selected callback. No retarget or implicit execution.
    if(!factoryMatches(r))return refusal("factory-changed");
    const now=session.lastAdmittedContext;
    if(session.state!=="ready"||!now||now.documentId!==context.documentId||now.lineageId!==context.lineageId||now.revision!==context.revision)
      return refusal("not-ready");
    const propose=command.propose;
    let proposed:unknown;
    try{proposed=propose(context,intent);}catch{return refusal("proposal-failed");}
    if(!factoryMatches(r))return refusal("factory-changed");
    let candidate:CommandBatch;
    try{
      const p=row(proposed,["operations","selection","history"],"invalid-manifest");
      const ops=list(p.operations,MAX_PROPOSAL_OPERATIONS,"invalid-manifest");
      const captured: ObjectRow[]=[];
      for(const op of ops) {
        if(!op||typeof op!=="object"||Array.isArray(op)||![Object.prototype,null].includes(Object.getPrototypeOf(op)))
          return refusal("invalid-proposal");
        // Capture each operation's own finite top-level fields once and
        // check the same stable kind that the checked command path receives.
        // The existing submitBatch still owns nested data shape validation.
        const keys=Reflect.ownKeys(op);
        if(keys.length>16||keys.some(key=>typeof key!=="string"))return refusal("invalid-proposal");
        const copy=Object.create(null) as ObjectRow;
        for(const key of keys as string[]){
          const field=Object.getOwnPropertyDescriptor(op,key);
          if(!field||!("value" in field)||!field.enumerable)return refusal("invalid-proposal");
          copy[key]=field.value;
        }
        if(typeof copy.kind!=="string")return refusal("invalid-proposal");
        if(!command.operations.some(allowed=>allowed===copy.kind))return refusal("undeclared-operation");
        captured.push(Object.freeze(copy));
      }
      // No caller-proposed context survives; submitBatch takes the exact
      // verified caller context, performs its own full shape/capability and
      // authorization entry checks, and owns the sole authority invocation.
      candidate={context,operations:captured as unknown as CommandOperation[],
        selection:p.selection as CommandBatch["selection"],history:p.history as CommandBatch["history"]};
    }catch{return refusal("invalid-proposal");}
    // The existing command path rechecks cancellation/authorization at
    // actual entry. Preserve the original factory ownership through those
    // host controls without adding an alternative binding operation.
    let drift=false;
    const stillOwned=()=>{
      if(!factoryMatches(r)){drift=true;return false;}
      return true;
    };
    const guardedControls:CommandOptions={
      cancelled:()=>{const cancelled=controls.cancelled?.()??false;return !stillOwned()||cancelled;},
      authorize:()=>{const allowed=controls.authorize?.()??true;return stillOwned()&&allowed;},
    };
    const outcome=await submitBatch(session,candidate,guardedControls);
    // Only a pre-entry host refusal may be normalized; never relabel an
    // actual accepted or uncertain engine outcome after execution.
    return drift&&outcome.kind==="host-refused" ? refusal("factory-changed") : outcome;
  }finally{activeCommands.delete(session);}
}
