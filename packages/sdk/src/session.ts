import type { LocalHistoryCapability, LocalHistoryRequest, BindingLocalHistoryReply } from "./history.js";

export const SDK_SESSION_CONTRACT = "sdk-session-v1" as const;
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
type Runtime<Command, Reply, View, Event> = {
  port: ScopedSessionBinding<Command, Reply, View, Event>;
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
function declaredLocalHistory(port: object): Runtime<unknown, unknown, unknown, unknown>["localHistory"] {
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
    if (!version || !("value" in version) || version.value !== "sdk-local-history-v1"
      || !control || !("value" in control) || typeof control.value !== "function") fail("invalid-binding");
    const method = control.value as LocalHistoryCapability["control"];
    // Capture the actual receiver and method, not a later property lookup.
    return request => Reflect.apply(method, receiver, [request]);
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
function disposeRuntime<C, R, V, E>(runtime: Runtime<C, R, V, E>): Promise<void> {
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
    try { await runtime.port.release(); }
    catch { releaseFailed = true; }
    // A failed release has unknown ownership outcome. Keep its lineage
    // reserved within this factory; independent factory recovery is needed.
    // No second close or guessed allocation under that lineage.
    if (!releaseFailed) runtime.unregister?.();
    runtime.unregister = null;
    runtime.state = "disposed";
    if (detachFailed || releaseFailed) reject(new SessionLifecycleError("cleanup-failed"));
    else resolve();
  })();
  return runtime.cleanup;
}

export async function openSession<Input, C, R, V, E>(
  factory: BindingFactory<Input, C, R, V, E>,
  request: SessionOpenRequest<Input>,
  cancelled: () => boolean = () => false,
): Promise<EditingSession<C, R, V, E>> {
  if (!factory || factory.contract !== SDK_SESSION_CONTRACT || !validIdentity(factory.profile))
    fail("unsupported-contract");
  if (!request || !validIdentity(request.documentId)
      || (request.kind !== "create" && request.kind !== "open")) fail("invalid-open");
  if (cancelled()) fail("cancelled");
  const requested = Object.freeze({ kind: request.kind, documentId: request.documentId, input: request.input });
  const profile = factory.profile;
  // A factory that rejects before handing over a port owns its failed-open
  // cleanup. The SDK cannot guess a handle or close an unidentified resource.
  const port = await factory.open(requested);
  if (!port || typeof port !== "object" || typeof port.release !== "function") fail("invalid-binding");
  if (claimedPorts.has(port)) fail("binding-in-use");
  claimedPorts.add(port);
  let context: BindingContext;
  let localHistory: Runtime<C, R, V, E>["localHistory"] = null;
  let unregister: (() => void) | null = null;
  let mayRelease = true;
  try {
    context = checkedContext(port.identity);
    let lineages = liveLineages.get(factory);
    if (!lineages) { lineages = new Set(); liveLineages.set(factory, lineages); }
    if (lineages.has(context.lineageId)) {
      // A different port object with an already-live lineage is ambiguous:
      // closing it might close the first session. Factory owns recovery.
      mayRelease = false;
      fail("binding-in-use");
    }
    lineages.add(context.lineageId);
    unregister = () => { lineages.delete(context.lineageId); };
    if (context.documentId !== requested.documentId) fail("scope-mismatch");
    if (typeof port.capture !== "function" || typeof port.invoke !== "function"
        || typeof port.subscribe !== "function") fail("invalid-binding");
    localHistory = declaredLocalHistory(port);
    if (cancelled()) fail("cancelled");
  } catch (error) {
    if (mayRelease) {
      try { await port.release(); }
      catch { fail("cleanup-failed"); }
      unregister?.();
    }
    throw error;
  }
  const runtime: Runtime<C, R, V, E> = {
    port, localHistory, context, baseline: null, state: "open-needs-snapshot", active: null,
    activeKind: null, captureInterrupted: false, cleanup: null, detach: null, unregister,
    subscribers: new Set(), pending: [], projection: null, projectedPending: [], projectedPendingCharge: 0, projectionGapPending: false, delivering: false,
  };
  try {
    const detach = port.subscribe(event => receive(runtime, event));
    if (typeof detach !== "function") fail("invalid-binding");
    runtime.detach = detach;
    if (cancelled()) fail("cancelled");
  } catch (error) {
    await disposeRuntime(runtime);
    throw error;
  }
  const session: EditingSession<C, R, V, E> = Object.freeze({
    openContext: context,
    profile,
    get lastAdmittedContext() { return runtime.baseline; },
    get state() { return runtime.state; },
    dispose: () => disposeRuntime(runtime),
  });
  runtimes.set(session, runtime);
  let owner = factoryOwners.get(factory);
  if (!owner) { owner = Object.freeze({}); factoryOwners.set(factory, owner); }
  sessionOwners.set(session, owner);
  return session;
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
    const captured = await r.port.capture();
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
    return await r.port.invoke(Object.freeze({ context: r.baseline, command }));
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
    try { captured = await r.port.capture(); }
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
    let result: ReturnType<typeof evaluate>;
    try {
      r.activeKind = "operation";
      const reply = await r.port.invoke(Object.freeze({ context: r.baseline, command }));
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
