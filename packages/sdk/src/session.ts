import type { LocalHistoryCapability, LocalHistoryRequest, BindingLocalHistoryReply } from "./history.js";

import { SDK_SESSION_CONTRACT, SDK_LOCAL_HISTORY_VERSION, BindingCapabilityError, matchedFactoryOpen,
  type DeclaredBindingPlan, type BindingCapabilityDeclaration, type BindingCapabilityPhase,
  type BindingCapabilityOpenDiagnostic } from "./binding-capabilities.js";

export { SDK_SESSION_CONTRACT };
export type SdkSessionContract = typeof SDK_SESSION_CONTRACT;

// Exact identities stay strings; the lifecycle does not interpret revision
// order, select an engine, or own editing operations.
export type BindingContext = Readonly<{
  documentId: string;
  lineageId: string;
  revision: string;
}>;
export type SessionOpenRequest<Input> = Readonly<{
  kind: "create" | "open";
  documentId: string;
  input: Input;
}>;
export type BindingSnapshot<View> = Readonly<{ context: BindingContext; value: View }>;
export type BindingDelivery<Event> = Readonly<{ context: BindingContext; value: Event }>;
export type BindingOperation<Command> = Readonly<{ context: BindingContext; command: Command }>;
type MaybePromise<T> = T | Promise<T>;

// A factory allocates a distinct port. The caller owns the factory, whereas
// each successfully opened SDK facade exclusively owns its returned port.
export interface ScopedSessionBinding<Command, Reply, View, Event> {
  readonly identity: BindingContext;
  readonly localHistory?: LocalHistoryCapability;
  capture(): MaybePromise<BindingSnapshot<View>>;
  invoke(request: BindingOperation<Command>): MaybePromise<Reply>;
  subscribe(deliver: (event: BindingDelivery<Event>) => void): () => void;
  release(): MaybePromise<void>;
}
export interface BindingFactory<Input, Command, Reply, View, Event> {
  readonly contract: SdkSessionContract;
  readonly profile: string;
  open(request: SessionOpenRequest<Input>): MaybePromise<ScopedSessionBinding<Command, Reply, View, Event>>;
}

export type SessionLifecycleState = "open-needs-snapshot" | "ready" | "fenced-needs-snapshot" | "disposing" | "disposed";
export type SessionLifecycleCode = "invalid-open" | "unsupported-contract" | "cancelled" | "invalid-binding"
  | "binding-in-use" | "scope-mismatch" | "not-ready" | "busy" | "disposed"
  | "baseline-refused" | "listener-limit" | "cleanup-failed" | "foreign-session"
  | "wrong-revision" | "unauthorized" | "binding-outcome-uncertain" | "history-unavailable";

export class SessionLifecycleError extends Error {
  constructor(readonly code: SessionLifecycleCode) {
    super(code);
    this.name = "SessionLifecycleError";
  }
}

declare const sessionTypes: unique symbol;
export interface EditingSession<Command, Reply, View, Event> {
  readonly [sessionTypes]?: (types: [Command, Reply, View, Event]) => [Command, Reply, View, Event];
  readonly openContext: BindingContext;
  readonly lastAdmittedContext: BindingContext | null;
  readonly profile: string;
  readonly state: SessionLifecycleState;
  dispose(): Promise<void>;
}

// Private opt-in reconciliation hook. Preparation is side-effect free;
// the session installs the exact cursor before publishing staged values.
type ProjectionCommit = Readonly<{ context: BindingContext; publish: () => void }>;
type ProjectionHooks<View> = {
  prepareCapture(snapshot: BindingSnapshot<View>): ProjectionCommit;
  checkDelivery(delivery: BindingDelivery<unknown>): Readonly<{ value: unknown; charge: number }>;
  prepareDelivery(value: unknown, baseline: BindingContext): ProjectionCommit | null;
  prepareResult(value: unknown, pending: readonly unknown[], baseline: BindingContext,
    disposition: "keep" | "snapshot"): ProjectionCommit | null;
  gap(): void;
  stop(): void;
};
type Subscription<Event> = { listener: (event: BindingDelivery<Event>) => void };
type PortCalls<C,R,V,E> = Pick<ScopedSessionBinding<C,R,V,E>,"capture"|"invoke"|"subscribe"|"release">;
type LocalHistoryAdmission = Readonly<{receiver:object;method:LocalHistoryCapability["control"];
  call:(request:LocalHistoryRequest)=>MaybePromise<BindingLocalHistoryReply>}>;
type Runtime<Command, Reply, View, Event> = {
  port: ScopedSessionBinding<Command, Reply, View, Event>;
  admittedCalls: PortCalls<Command,Reply,View,Event>|null;
  capabilityDeclaration: BindingCapabilityDeclaration|null;
  ownerUncertain: boolean;
  localHistory: ((request: LocalHistoryRequest) => BindingLocalHistoryReply | Promise<BindingLocalHistoryReply>) | null;
  context: BindingContext;
  baseline: BindingContext | null;
  state: SessionLifecycleState;
  active: Promise<unknown> | null;
  activeKind: "capture" | "operation" | "projection-settled" | null;
  captureInterrupted: boolean;
  cleanup: Promise<void> | null;
  detach: (() => void) | null;
  unregister: (() => void) | null;
  subscribers: Set<Subscription<Event>>;
  pending: BindingDelivery<Event>[];
  projection: ProjectionHooks<View> | null;
  projectedPending: unknown[];
  projectedPendingCharge: number;
  projectionGapPending: boolean;
  delivering: boolean;
};

const runtimes = new WeakMap<object, unknown>();
const claimedPorts = new WeakSet<object>();
const liveLineages = new WeakMap<object, Set<string>>();
const factoryOwners = new WeakMap<object, object>();
const sessionOwners = new WeakMap<object, object>();

// Lexical lineages belong to an exact factory. An internal membership
// predicate never hands out its opaque owner identity.
export function sessionHasFactory(session: object, factory: object): boolean {
  const owner = sessionOwners.get(session);
  return owner !== undefined && owner === factoryOwners.get(factory);
}
// Count bounds for internal recording and opt-in observation delivery.
// Projected callbacks are synchronous; only the in-flight binding queue
// retains undelivered values.
const MAX_LISTENERS = 16;
const MAX_PENDING = 16;
// Local retained-observation logical units, not encoded transport bytes.
const MAX_PROJECTED_PENDING_CHARGE = 16 * 1024 * 1024;

function fail(code: SessionLifecycleCode): never {
  throw new SessionLifecycleError(code);
}
function validIdentity(value: unknown): value is string {
  return typeof value === "string" && value.length !== 0;
}
function checkedContext(value: BindingContext): BindingContext {
  if (!value || !validIdentity(value.documentId) || !validIdentity(value.lineageId)
      || !validIdentity(value.revision)) fail("invalid-binding");
  return Object.freeze({
    documentId: value.documentId, lineageId: value.lineageId, revision: value.revision,
  });
}
function sameScope(a: BindingContext, b: BindingContext): boolean {
  return a.documentId === b.documentId && a.lineageId === b.lineageId;
}
// The genuine returned port selects the optional capability once. Plain
// lexical context values never identify or select another live owner.
function declaredLocalHistory(port: object): LocalHistoryAdmission|null {
  try {
    const declared = Object.getOwnPropertyDescriptor(port, "localHistory");
    if (!declared) {
      if ("localHistory" in port) fail("invalid-binding");
      return null;
    }
    if (!("value" in declared)) fail("invalid-binding");
    if (declared.value === undefined) return null;
    const receiver = declared.value;
    if (!receiver || typeof receiver !== "object" || Array.isArray(receiver)
      || ![Object.prototype, null].includes(Object.getPrototypeOf(receiver))) fail("invalid-binding");
    const keys = Reflect.ownKeys(receiver);
    if (keys.length !== 2 || !keys.includes("version") || !keys.includes("control")) fail("invalid-binding");
    const version = Object.getOwnPropertyDescriptor(receiver, "version");
    const control = Object.getOwnPropertyDescriptor(receiver, "control");
    if (!version || !("value" in version) || version.value !== SDK_LOCAL_HISTORY_VERSION
      || !control || !("value" in control) || typeof control.value !== "function") fail("invalid-binding");
    const method = control.value as LocalHistoryCapability["control"];
    // Capture the actual receiver and method, not a later property lookup.
    return Object.freeze({receiver,method,call:(request:LocalHistoryRequest)=>Reflect.apply(method,receiver,[request])});
  } catch { return fail("invalid-binding"); }
}
function runtimeFor<C, R, V, E>(session: EditingSession<C, R, V, E>): Runtime<C, R, V, E> {
  const result = runtimes.get(session);
  if (!result) return fail("foreign-session");
  // The facade carries the port's invariant generic types.
  return result as Runtime<C, R, V, E>;
}
function closed(runtime: { state: SessionLifecycleState }): boolean {
  return runtime.state === "disposing" || runtime.state === "disposed";
}
function fence<C, R, V, E>(runtime: Runtime<C, R, V, E>): void {
  if (!closed(runtime)) runtime.state = "fenced-needs-snapshot";
  runtime.pending.length = 0;
  runtime.projectedPending.length = 0;
  runtime.projectedPendingCharge = 0;
  if (!closed(runtime) && runtime.projection) {
    // A binding may synchronously report a notice before invoke/capture
    // has returned. Fence immediately, but never call observers on that stack.
    if (runtime.active && !runtime.delivering) runtime.projectionGapPending = true;
    else notifyProjectionGap(runtime);
  }
}
function notifyProjectionGap<C, R, V, E>(runtime: Runtime<C, R, V, E>): void {
  runtime.projectionGapPending = false;
  if (closed(runtime) || !runtime.projection) return;
  const prior = runtime.delivering;
  runtime.delivering = true;
  try { runtime.projection.gap(); }
  finally { runtime.delivering = prior; }
}
function receive<C, R, V, E>(runtime: Runtime<C, R, V, E>, delivery: BindingDelivery<E>): void {
  if (closed(runtime)) return;
  if (runtime.activeKind === "capture") {
    runtime.captureInterrupted = true;
    fence(runtime);
    return;
  }
  // Before the explicit baseline, no session event authority is admitted.
  if (runtime.state === "open-needs-snapshot" && runtime.activeKind !== "operation") return;
  if (runtime.state === "fenced-needs-snapshot") return;
  if (runtime.projection) {
    try {
      if (runtime.delivering || (runtime.active && runtime.activeKind !== "operation"
          && runtime.activeKind !== "projection-settled")) {
        fence(runtime);
        return;
      }
      const parsed = runtime.projection.checkDelivery(delivery);
      if (runtime.activeKind === "operation") {
        if (runtime.projectedPending.length >= MAX_PENDING
            || parsed.charge > MAX_PROJECTED_PENDING_CHARGE - runtime.projectedPendingCharge) fail("baseline-refused");
        runtime.projectedPending.push(parsed.value);
        runtime.projectedPendingCharge += parsed.charge;
        return;
      }
      if (!runtime.baseline || runtime.state !== "ready") fail("baseline-refused");
      const staged = runtime.projection.prepareDelivery(parsed.value, runtime.baseline);
      if (!closed(runtime) && runtime.state === "ready" && staged) publishProjection(runtime, staged);
    } catch {
      fence(runtime);
    }
    return;
  }
  try {
    const context = checkedContext(delivery.context);
    if (!sameScope(runtime.context, context) || runtime.activeKind !== "operation"
        || runtime.pending.length >= MAX_PENDING) {
      fence(runtime);
      return;
    }
    // The binding owns the payload's immutable snapshot lifetime. Copy the
    // small envelope and never deliver while its operation is active.
    runtime.pending.push(Object.freeze({ context, value: delivery.value }));
  } catch {
    fence(runtime);
  }
}
function publishProjection<C, R, V, E>(runtime: Runtime<C, R, V, E>, staged: ProjectionCommit): void {
  runtime.baseline = staged.context;
  runtime.state = "ready";
  runtime.delivering = true;
  try { staged.publish(); }
  finally { runtime.delivering = false; }
}
function deliveryStopped(runtime: { state: SessionLifecycleState }): boolean {
  return closed(runtime) || runtime.state === "fenced-needs-snapshot";
}
function flush<C, R, V, E>(runtime: Runtime<C, R, V, E>): void {
  const pending = runtime.pending.splice(0);
  for (const delivery of pending) {
    if (deliveryStopped(runtime)) return;
    for (const subscription of [...runtime.subscribers]) {
      if (deliveryStopped(runtime)) return;
      if (!runtime.subscribers.has(subscription)) continue;
      try {
        const result = subscription.listener(delivery);
        void Promise.resolve(result).catch(() => runtime.subscribers.delete(subscription));
      } catch { runtime.subscribers.delete(subscription); }
    }
  }
}
function disposeRuntime<C, R, V, E>(runtime: Runtime<C, R, V, E>, unpublishedUncertainty=false): Promise<void> {
  if (runtime.cleanup) return runtime.cleanup;
  runtime.state = "disposing";
  runtime.subscribers.clear();
  runtime.pending.length = 0;
  runtime.projectedPending.length = 0;
  runtime.projectedPendingCharge = 0;
  runtime.projectionGapPending = false;
  runtime.projection?.stop();
  // Install the unique cleanup promise before any host-supplied callback.
  const active = runtime.active;
  let resolve!: () => void;
  let reject!: (error: SessionLifecycleError) => void;
  runtime.cleanup = new Promise<void>((ok, no) => { resolve = ok; reject = no; });
  if(runtime.admittedCalls&&(unpublishedUncertainty||!currentNegotiatedScope(runtime.port,runtime.context)))runtime.ownerUncertain=true;
  let detachFailed = false;
  const detach = runtime.detach;
  runtime.detach = null;
  try { detach?.(); }
  catch { detachFailed = true; }
  void (async () => {
    if (active) {
      try { await active; }
      catch { /* The original operation still owns its result. */ }
    }
    let releaseFailed = false;
    // Actual detach/active work can expose drift before release. Never
    // regain uncertain ownership using subsequently restored lexical data.
    if(runtime.admittedCalls&&!currentNegotiatedScope(runtime.port,runtime.context))runtime.ownerUncertain=true;
    try {
      if(runtime.admittedCalls){
        if(!runtime.ownerUncertain)await Reflect.apply(runtime.admittedCalls.release,runtime.port,[]);
      }else await runtime.port.release();
    }
    catch { releaseFailed = true; }
    // Failed or deliberately withheld release leaves the original lineage
    // reserved within this factory. No second close or guessed allocation.
    if (!releaseFailed&&!runtime.ownerUncertain) runtime.unregister?.();
    runtime.unregister = null;
    runtime.state = "disposed";
    // An unpublished owner-uncertainty refusal is returned by its caller;
    // an ordinary disposal cannot report success without a known release.
    if (detachFailed || releaseFailed || (runtime.ownerUncertain&&!unpublishedUncertainty)) reject(new SessionLifecycleError("cleanup-failed"));
    else resolve();
  })();
  return runtime.cleanup;
}

type NegotiatedOpen=Readonly<{plan:DeclaredBindingPlan}>;
function capabilityFail(phase:BindingCapabilityPhase,diagnostic:BindingCapabilityOpenDiagnostic):never {
  throw new BindingCapabilityError(phase,diagnostic);
}
function exactFactoryOpen(factory:unknown,plan:DeclaredBindingPlan,phase:BindingCapabilityPhase){
  const result=matchedFactoryOpen(plan,factory);
  if(result.kind==="matched")return result.open;
  const code=result.diagnostic.code;
  return capabilityFail(phase,{code:code==="foreign-factory"||code==="factory-drift"?code:"invalid-plan"});
}
function ownData(target:object,key:string):unknown {
  const d=Object.getOwnPropertyDescriptor(target,key);
  return d&&"value" in d?d.value:undefined;
}
// Own lexical scope is observed explicitly at negotiated call boundaries.
// Revision may advance within that owner and is still checked by the
// existing authority result/capture path, not inferred here.
function currentNegotiatedScope(port:object,context:BindingContext):boolean{
  try{
    const identity=ownData(port,"identity");
    return !!identity&&typeof identity==="object"&&ownData(identity,"documentId")===context.documentId
      &&ownData(identity,"lineageId")===context.lineageId;
  }catch{return false;}
}
function negotiatedContext(port:object):BindingContext {
  try{
    const identity=ownData(port,"identity");
    if(identity&&typeof identity==="object"){
      const documentId=ownData(identity,"documentId"),lineageId=ownData(identity,"lineageId"),revision=ownData(identity,"revision");
      if(validIdentity(documentId)&&validIdentity(lineageId)&&validIdentity(revision))
        return Object.freeze({documentId,lineageId,revision});
    }
  }catch{/* Unknown owner; the original factory owns diagnosis. */}
  return capabilityFail("before-publication",{code:"returned-ownership-uncertain"});
}
function ownPortMethod<C,R,V,E,K extends keyof PortCalls<C,R,V,E>>(port:ScopedSessionBinding<C,R,V,E>,key:K):PortCalls<C,R,V,E>[K]{
  let method:unknown;
  try{method=ownData(port,key);}catch{/* A returned accessor/unknown shape is not a callable data field. */}
  if(typeof method!=="function")return capabilityFail("before-publication",{code:"missing-returned-method",method:key});
  return method as PortCalls<C,R,V,E>[K];
}
function checkedNegotiatedHistory(port:object,plan:DeclaredBindingPlan):LocalHistoryAdmission|null {
  let selected:LocalHistoryAdmission|null;
  try{selected=declaredLocalHistory(port);}catch{
    return capabilityFail("before-publication",{code:"returned-optional-invalid",optional:"localHistory"});
  }
  const declared=plan.optional.localHistory.state,actual=selected?"available":"unavailable";
  if(declared!==actual)return capabilityFail("before-publication",{code:"returned-optional-mismatch",optional:"localHistory",declared,actual});
  return selected;
}
// Recheck after the explicit caller callbacks. Compare only the admitted
// structural capabilities, not imagined provider behavior or later methods.
function requireCurrentNegotiatedPort<C,R,V,E>(port:ScopedSessionBinding<C,R,V,E>,context:BindingContext,calls:PortCalls<C,R,V,E>,history:LocalHistoryAdmission|null):void{
  if(!currentNegotiatedScope(port,context))capabilityFail("before-publication",{code:"returned-ownership-uncertain"});
  let valid=false;
  try{
    const current=declaredLocalHistory(port);
    valid=ownData(port,"capture")===calls.capture&&ownData(port,"invoke")===calls.invoke
      &&ownData(port,"subscribe")===calls.subscribe&&ownData(port,"release")===calls.release
      &&(history===null?current===null:current!==null&&current.receiver===history.receiver&&current.method===history.method);
  }catch{/* Missing or changed callable. */}
  if(!valid)capabilityFail("before-publication",{code:"returned-port-drift"});
}
// Both entries share exactly the same claimed ports, live lineages and
// facade publication. The opt-in entry never wraps or changes the factory.
export function openSession<Input,C,R,V,E>(
  factory:BindingFactory<Input,C,R,V,E>,request:SessionOpenRequest<Input>,cancelled:()=>boolean=()=>false,
):Promise<EditingSession<C,R,V,E>>{
  return openOwnedSession(factory,request,cancelled,null);
}
export function openNegotiatedSession<Input,C,R,V,E>(
  factory:BindingFactory<Input,C,R,V,E>,request:SessionOpenRequest<Input>,plan:DeclaredBindingPlan,cancelled:()=>boolean=()=>false,
):Promise<EditingSession<C,R,V,E>>{
  return openOwnedSession(factory,request,cancelled,{plan});
}
async function openOwnedSession<Input,C,R,V,E>(
  factory:BindingFactory<Input,C,R,V,E>,request:SessionOpenRequest<Input>,cancelled:()=>boolean,negotiated:NegotiatedOpen|null,
):Promise<EditingSession<C,R,V,E>>{
  if(negotiated){
    exactFactoryOpen(factory,negotiated.plan,"before-allocation");
    if(cancelled())fail("cancelled");
    exactFactoryOpen(factory,negotiated.plan,"before-allocation");
  }else if(!factory||factory.contract!==SDK_SESSION_CONTRACT||!validIdentity(factory.profile))fail("unsupported-contract");
  if(!request||!validIdentity(request.documentId)||(request.kind!=="create"&&request.kind!=="open"))fail("invalid-open");
  if(!negotiated&&cancelled())fail("cancelled");
  const requested=Object.freeze({kind:request.kind,documentId:request.documentId,input:request.input});
  const profile=negotiated?negotiated.plan.profile:factory.profile;
  // A factory that rejects before handing over a port owns failed-open
  // cleanup. Revalidate after caller-owned request reads, then use the
  // captured original callable with the exact original owner receiver.
  const port=negotiated
    ? await Reflect.apply(exactFactoryOpen(factory,negotiated.plan,"before-allocation"),factory,[requested]) as ScopedSessionBinding<C,R,V,E>
    : await factory.open(requested);
  if(!port||typeof port!=="object"){
    if(negotiated)capabilityFail("before-publication",{code:"returned-ownership-uncertain"});
    fail("invalid-binding");
  }
  if(!negotiated&&typeof port.release!=="function")fail("invalid-binding");
  if(claimedPorts.has(port))fail("binding-in-use");
  const capturedRelease=negotiated?ownPortMethod(port,"release"):null;
  claimedPorts.add(port);
  let context:BindingContext;
  let history:LocalHistoryAdmission|null=null;
  let unregister:(()=>void)|null=null;
  let admittedCalls:PortCalls<C,R,V,E>|null=null;
  let claimedContext:BindingContext|null=null;
  // For negotiated owners, no guessed release until a distinct valid
  // lineage has actually been observed. Legacy semantics remain unchanged.
  let mayRelease=!negotiated;
  try{
    context=negotiated?negotiatedContext(port):checkedContext(port.identity);
    let lineages=liveLineages.get(factory);
    if(!lineages){lineages=new Set();liveLineages.set(factory,lineages);}
    if(lineages.has(context.lineageId)){
      mayRelease=false;
      fail("binding-in-use");
    }
    lineages.add(context.lineageId);
    unregister=()=>{lineages.delete(context.lineageId);};
    claimedContext=context;
    mayRelease=true;
    if(context.documentId!==requested.documentId)fail("scope-mismatch");
    if(negotiated){
      exactFactoryOpen(factory,negotiated.plan,"before-publication");
      admittedCalls=Object.freeze({capture:ownPortMethod(port,"capture"),invoke:ownPortMethod(port,"invoke"),
        subscribe:ownPortMethod(port,"subscribe"),release:capturedRelease!});
      history=checkedNegotiatedHistory(port,negotiated.plan);
    }else{
      if(typeof port.capture!=="function"||typeof port.invoke!=="function"||typeof port.subscribe!=="function")fail("invalid-binding");
      history=declaredLocalHistory(port);
    }
    if(cancelled())fail("cancelled");
    if(negotiated&&admittedCalls){
      exactFactoryOpen(factory,negotiated.plan,"before-publication");
      requireCurrentNegotiatedPort(port,context,admittedCalls,history);
    }
  }catch(error){
    if(mayRelease){
      if(negotiated&&(!claimedContext||!currentNegotiatedScope(port,claimedContext)
          ||(error instanceof BindingCapabilityError&&error.code==="returned-ownership-uncertain")))
        capabilityFail("before-publication",{code:"returned-ownership-uncertain"});
      try{
        if(capturedRelease)await Reflect.apply(capturedRelease,port,[]);
        else await port.release();
      }catch{fail("cleanup-failed");}
      unregister?.();
    }
    throw error;
  }
  const runtime:Runtime<C,R,V,E>={
    port,admittedCalls,capabilityDeclaration:negotiated?Object.freeze({...negotiated.plan}):null,ownerUncertain:false,
    localHistory:history?.call??null,context,baseline:null,state:"open-needs-snapshot",active:null,
    activeKind:null,captureInterrupted:false,cleanup:null,detach:null,unregister,
    subscribers:new Set(),pending:[],projection:null,projectedPending:[],projectedPendingCharge:0,projectionGapPending:false,delivering:false,
  };
  try{
    const delivery=(event:BindingDelivery<E>)=>receive(runtime,event);
    const detach=admittedCalls?Reflect.apply(admittedCalls.subscribe,port,[delivery]):port.subscribe(delivery);
    if(typeof detach!=="function")fail("invalid-binding");
    runtime.detach=detach;
    if(cancelled())fail("cancelled");
    if(negotiated&&admittedCalls){
      exactFactoryOpen(factory,negotiated.plan,"before-publication");
      requireCurrentNegotiatedPort(port,context,admittedCalls,history);
    }
  }catch(error){
    if(negotiated&&(!currentNegotiatedScope(port,context)
        ||(error instanceof BindingCapabilityError&&error.code==="returned-ownership-uncertain"))){
      runtime.ownerUncertain=true;
      await disposeRuntime(runtime,true);
      capabilityFail("before-publication",{code:"returned-ownership-uncertain"});
    }
    await disposeRuntime(runtime);
    throw error;
  }
  const session:EditingSession<C,R,V,E>=Object.freeze({
    openContext:context,profile,
    get lastAdmittedContext(){return runtime.baseline;},
    get state(){return runtime.state;},
    dispose:()=>disposeRuntime(runtime),
  });
  runtimes.set(session,runtime);
  let owner=factoryOwners.get(factory);
  if(!owner){owner=Object.freeze({});factoryOwners.set(factory,owner);}
  sessionOwners.set(session,owner);
  return session;
}

export type BindingCapabilityRead=Readonly<{kind:"refused";reason:"foreign-session"|"disposed"}>
  |Readonly<{kind:"unnegotiated";sessionState:SessionLifecycleState}>
  |Readonly<{kind:"negotiated";declaration:BindingCapabilityDeclaration;
    observed:Readonly<{mandatoryPortMethods:"callable-on-open";localHistory:"available"|"unavailable"}>;
    sessionState:SessionLifecycleState}>;
/** Read structurally admitted data only. No callback, port, factory or plan
 * token escapes. The actual checked operation still owns every mutation.
 */
export function readBindingCapabilities(session:unknown):BindingCapabilityRead{
  const runtime=session&&typeof session==="object"?runtimes.get(session) as Runtime<unknown,unknown,unknown,unknown>|undefined:undefined;
  if(!runtime)return Object.freeze({kind:"refused",reason:"foreign-session"});
  if(closed(runtime))return Object.freeze({kind:"refused",reason:"disposed"});
  if(!runtime.capabilityDeclaration)return Object.freeze({kind:"unnegotiated",sessionState:runtime.state});
  return Object.freeze({kind:"negotiated",declaration:runtime.capabilityDeclaration,
    observed:Object.freeze({mandatoryPortMethods:"callable-on-open",localHistory:runtime.localHistory?"available":"unavailable"}),
    sessionState:runtime.state});
}
// An observed owner mismatch is sticky for this runtime. Only the genuine
// existing owner's explicit recovery/cleanup can resolve uncertainty; public
// lexical replacement is not a new verified owner. Legacy is unchanged.
function requireRuntimeOwnerScope<C,R,V,E>(runtime:Runtime<C,R,V,E>,requireReady=false):void{
  if(!runtime.admittedCalls)return;
  if(runtime.ownerUncertain||!currentNegotiatedScope(runtime.port,runtime.context)){
    runtime.ownerUncertain=true;
    fence(runtime);
    fail("scope-mismatch");
  }
  // The explicit descriptor observation can reenter the trusted lifecycle.
  // Preserve the already-existing no-entry-after-disposal/readiness gates.
  if(closed(runtime))fail("disposed");
  if(requireReady&&runtime.state!=="ready")fail("not-ready");
}
function capturePort<C,R,V,E>(runtime:Runtime<C,R,V,E>):MaybePromise<BindingSnapshot<V>>{
  requireRuntimeOwnerScope(runtime);
  if(runtime.admittedCalls&&runtime.captureInterrupted)fail("baseline-refused");
  return runtime.admittedCalls?Reflect.apply(runtime.admittedCalls.capture,runtime.port,[]):runtime.port.capture();
}
function invokePort<C,R,V,E>(runtime:Runtime<C,R,V,E>,operation:BindingOperation<C>):MaybePromise<R>{
  return runtime.admittedCalls?Reflect.apply(runtime.admittedCalls.invoke,runtime.port,[operation]):runtime.port.invoke(operation);
}

function start<C, R, V, E, T>(runtime: Runtime<C, R, V, E>,
  kind: "capture" | "operation", action: () => Promise<T>,
  mode: "recording" | "checked" = "recording",
): Promise<T> {
  if (closed(runtime)) return Promise.reject(new SessionLifecycleError("disposed"));
  if (runtime.active || runtime.delivering) return Promise.reject(new SessionLifecycleError("busy"));
  if (kind === "operation" && runtime.state !== "ready")
    return Promise.reject(new SessionLifecycleError("not-ready"));
  const work = Promise.resolve().then(async () => {
    try {
      if (closed(runtime)) fail("disposed");
      runtime.activeKind = mode === "checked" ? null : kind;
      runtime.captureInterrupted = false;
      const value = await action();
      if (kind === "operation" && mode === "recording" && !closed(runtime) && runtime.state === "ready")
        runtime.state = "open-needs-snapshot";
      return value;
    } catch (error) {
      // Only checked pre-entry refusals may preserve an otherwise admitted
      // baseline. The checked authority call wraps uncertain failures.
      if (!(mode === "checked" && error instanceof SessionLifecycleError
          && ["wrong-revision", "scope-mismatch", "not-ready", "cancelled", "unauthorized", "disposed"].includes(error.code))) fence(runtime);
      throw error;
    } finally {
      runtime.activeKind = null;
      // The active gate remains set during callback delivery; no reentry.
      if (kind === "operation" && mode === "recording") flush(runtime);
      else if (kind === "operation") {
        runtime.pending.length = 0;
        runtime.projectedPending.length = 0;
        runtime.projectedPendingCharge = 0;
      }
      if (runtime.projectionGapPending) notifyProjectionGap(runtime);
      runtime.active = null;
    }
  });
  runtime.active = work;
  return work;
}

// Source-internal recording seams, not public arbitrary authority access.
// Opt-in reconciliation uses a separate checked capture path.
export function captureSessionBaseline<C, R, V, E>(session: EditingSession<C, R, V, E>,
  validateAndInstall: (snapshot: BindingSnapshot<V>) => boolean,
): Promise<BindingContext> {
  const r = runtimeFor(session);
  if (r.projection) return Promise.reject(new SessionLifecycleError("not-ready"));
  return start(r, "capture", async () => {
    const captured = await capturePort(r);
    if (closed(r)) fail("disposed");
    if (r.captureInterrupted) fail("baseline-refused");
    const context = checkedContext(captured.context);
    if (!sameScope(r.context, context)) fail("scope-mismatch");
    if (!validateAndInstall(Object.freeze({ context, value: captured.value }))) fail("baseline-refused");
    if (closed(r)) fail("disposed");
    if (r.captureInterrupted) fail("baseline-refused");
    r.baseline = context;
    r.state = "ready";
    return context;
  });
}

export function runSessionOperation<C, R, V, E>(
  session: EditingSession<C, R, V, E>, command: C,
): Promise<R> {
  const r = runtimeFor(session);
  if (r.projection) return Promise.reject(new SessionLifecycleError("not-ready"));
  return start(r, "operation", async () => {
    if (r.state !== "ready" || !r.baseline) fail("not-ready");
    requireRuntimeOwnerScope(r,true);
    return await invokePort(r,Object.freeze({ context: r.baseline, command }));
  });
}

export function subscribeSessionBinding<C, R, V, E>(
  session: EditingSession<C, R, V, E>, listener: (event: BindingDelivery<E>) => void,
): () => void {
  const r = runtimeFor(session);
  if (closed(r)) fail("disposed");
  if (r.state !== "ready" || r.projection) fail("not-ready");
  if (r.subscribers.size >= MAX_LISTENERS) fail("listener-limit");
  const subscription = { listener };
  r.subscribers.add(subscription);
  return () => { r.subscribers.delete(subscription); };
}

// A single opt-in reconciler uses the already-installed binding subscription.
// Capture and preparation happen inside the same gate; any crossing delivery
// interrupts and prevents publication of the candidate baseline.
export function registerSessionProjection<C, R, V, E>(
  session: EditingSession<C, R, V, E>, projection: ProjectionHooks<V>,
): void {
  const r = runtimeFor(session);
  if (closed(r)) fail("disposed");
  if (r.active || r.delivering) fail("busy");
  if (r.projection) fail("invalid-binding");
  r.subscribers.clear();
  r.pending.length = 0;
  r.projection = projection;
  r.state = "open-needs-snapshot";
}

// Synchronous initial subscription delivery shares the same reentry guard.
export function deliverProjectionNotice<C, R, V, E>(session: EditingSession<C, R, V, E>, action: () => void): void {
  const r = runtimeFor(session);
  if (closed(r)) fail("disposed");
  if (!r.projection) fail("not-ready");
  if (r.active && !r.delivering) fail("busy");
  const prior = r.delivering;
  r.delivering = true;
  try { action(); }
  finally { r.delivering = prior; }
}

export function captureProjectedBaseline<C, R, V, E>(session: EditingSession<C, R, V, E>): Promise<BindingContext> {
  const r = runtimeFor(session);
  return start(r, "capture", async () => {
    let captured: BindingSnapshot<V>;
    try { captured = await capturePort(r); }
    catch { return fail("baseline-refused"); }
    if (closed(r)) fail("disposed");
    if (r.captureInterrupted) fail("baseline-refused");
    const context = checkedContext(captured.context);
    if (!sameScope(r.context, context)) fail("scope-mismatch");
    if (!r.projection) fail("not-ready");
    let staged: ProjectionCommit;
    try { staged = r.projection.prepareCapture(Object.freeze({ context, value: captured.value })); }
    catch { return fail("baseline-refused"); }
    if (closed(r)) fail("disposed");
    if (r.captureInterrupted) fail("baseline-refused");
    if (!sameScope(context, staged.context) || context.revision !== staged.context.revision) fail("baseline-refused");
    publishProjection(r, staged);
    // The admitted baseline is now public. A later microtask is an ordinary
    // versioned notice, not an event crossing the actual capture.
    r.activeKind = "projection-settled";
    return context;
  });
}

// Checked command facade's private authority bridge. Classification belongs
// to the checked envelope, not the binding notification or lifecycle cursor.
export function runCheckedSessionOperation<C, R, V, E, Result>(
  session: EditingSession<C, R, V, E>,
  expected: BindingContext,
  command: C,
  beforeEntry: () => void,
  evaluate: (reply: R) => { readonly value: Result; readonly disposition: "keep" | "snapshot" | "fence" },
): Promise<Result> {
  const r = runtimeFor(session);
  return start(r, "operation", async () => {
    if (r.state !== "ready" || !r.baseline) fail("not-ready");
    if (!sameScope(r.baseline, expected)) fail("scope-mismatch");
    if (r.baseline.revision !== expected.revision) fail("wrong-revision");
    beforeEntry();
    if (closed(r)) fail("disposed");
    if (r.state !== "ready") fail("not-ready");
    requireRuntimeOwnerScope(r,true);
    let result: ReturnType<typeof evaluate>;
    try {
      r.activeKind = "operation";
      const reply = await invokePort(r,Object.freeze({ context: r.baseline, command }));
      result = evaluate(reply);
    } catch {
      fence(r);
      fail("binding-outcome-uncertain");
    }
    if (!closed(r) && !deliveryStopped(r)) {
      if (result.disposition === "fence") fence(r);
      else if (r.projection) {
        try {
          const staged = r.projection.prepareResult(result.value, r.projectedPending, r.baseline, result.disposition);
          if (staged && !deliveryStopped(r)) publishProjection(r, staged);
          else if (result.disposition === "snapshot") fence(r);
        } catch { fence(r); }
      } else if (result.disposition === "keep" && r.pending.length !== 0) fence(r);
      else if (result.disposition === "snapshot") r.state = "open-needs-snapshot";
    }
    // An admitted projection may advance only on a complete staged successor.
    // The authority result is preserved even when projection needs recovery.
    r.pending.length = 0;
    if (r.projection) {
      r.projectedPending.length = 0;
      r.projectedPendingCharge = 0;
      // No more authority reply exists to reconcile with queued notices.
      // A microtask before outer promise cleanup must be treated as a new
      // versioned delivery (or explicit gap), never silently discarded.
      r.activeKind = "projection-settled";
    }
    return result.value;
  }, "checked");
}

// Private separate authority gate for genuine versioned local history.
// It deliberately never feeds a specialized replay into compact staging.
export function runCheckedHistoryOperation<C, R, V, E, Result>(
  session: EditingSession<C, R, V, E>,
  prepare: () => { readonly request: LocalHistoryRequest; readonly beforeEntry: () => void },
  evaluate: (reply: BindingLocalHistoryReply, request: LocalHistoryRequest) =>
    { readonly value: Result; readonly disposition: "keep" | "fence" },
): Promise<{ readonly value: Result; readonly current: boolean; readonly baseline: BindingContext }> {
  const r = runtimeFor(session);
  if (closed(r)) fail("disposed");
  const control = r.localHistory;
  if (!control) fail("history-unavailable");
  if (r.active || r.delivering) fail("busy");
  if (r.state !== "ready" || !r.baseline) fail("not-ready");
  const input = prepare();
  const expected = input.request.context;
  const admitted = r.baseline;
  if (!sameScope(admitted, expected)) fail("scope-mismatch");
  if (admitted.revision !== expected.revision) fail("wrong-revision");
  input.beforeEntry();
  return start(r, "operation", async () => {
    if (r.state !== "ready" || !r.baseline) fail("not-ready");
    if (!sameScope(r.baseline, expected)) fail("scope-mismatch");
    if (r.baseline.revision !== expected.revision || r.baseline !== admitted) fail("wrong-revision");
    input.beforeEntry();
    if (closed(r)) fail("disposed");
    if (r.state !== "ready" || r.baseline !== admitted) fail("not-ready");
    requireRuntimeOwnerScope(r,true);
    let result: ReturnType<typeof evaluate>;
    try {
      r.activeKind = "operation";
      const actualRequest = Object.freeze({ context: admitted, action: input.request.action });
      result = evaluate(await control(actualRequest), actualRequest);
    } catch {
      fence(r);
      fail("binding-outcome-uncertain");
    }
    // An unexpected in-flight observation is not an actual history reply
    // or a matching ordinary compact. Conservatively fence rather than
    // silently dropping it or publishing stale availability.
    const current = !deliveryStopped(r) && r.state === "ready" && r.baseline === admitted
      && result.disposition === "keep" && r.pending.length === 0 && r.projectedPending.length === 0;
    if (!current && !closed(r)) fence(r);
    r.pending.length = 0;
    if (r.projection) {
      r.projectedPending.length = 0;
      r.projectedPendingCharge = 0;
      r.activeKind = "projection-settled";
    }
    return { value: result.value, current, baseline: admitted };
  }, "checked");
}
