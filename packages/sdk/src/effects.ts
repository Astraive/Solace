import type { ChangeStream, ProjectionSnapshot } from "./changes.js";
import type { BindingContext } from "./session.js";

export type EffectLane = "persistence" | "index" | "telemetry";
export interface EffectToken {
  readonly context: BindingContext;
  /** Opaque capture/lifetime generation; compare identity, never order. */
  readonly generation: object;
  /** Latest admitted ready view context, or null while fenced, closed or detached. */
  readonly latestAcceptedContext: BindingContext | null;
  /** Advisory cancellation; already performed host side effects cannot be rolled back. */
  readonly cancelled: boolean;
}
export interface TelemetryEffect {
  readonly token: EffectToken;
}
export interface DocumentEffect extends TelemetryEffect {
  readonly projection: ProjectionSnapshot;
}
export interface EffectSettlement {
  readonly lane: EffectLane;
  readonly context: BindingContext;
  readonly status: "fulfilled" | "rejected" | "schedule-refused";
}
export interface HostEffectOptions {
  /** Offer a task for a later turn; must not invoke inline or return a thenable. */
  readonly schedule: (task: () => void) => void;
  readonly persistence?: (input: DocumentEffect) => void | PromiseLike<void>;
  readonly index?: (input: DocumentEffect) => void | PromiseLike<void>;
  readonly telemetry?: (input: TelemetryEffect) => void | PromiseLike<void>;
  /** Current-only finite disposition; effect values and raw errors are not delivered. */
  readonly onSettled?: (result: EffectSettlement) => void;
}
export interface HostEffects {
  readonly latestAcceptedContext: BindingContext | null;
  /** Cancels eligibility and removes only this observer; does not close the session. */
  dispose(): void;
}

type Notice = Readonly<{ context: BindingContext; generation: object; viewIdentity: object }>;
type Offer = { invoked: boolean; returned: boolean; inline: boolean };
type Lane = {
  name: EffectLane;
  invoke: (token: EffectToken, view: ProjectionSnapshot) => void | PromiseLike<void>;
  pending: Notice | null;
  offered: Offer | null;
  active: boolean;
};
const sameContext = (a: BindingContext, b: BindingContext): boolean =>
  a.documentId === b.documentId && a.lineageId === b.lineageId && a.revision === b.revision;

const thenable = (value: unknown): boolean => value !== null
  && (typeof value === "object" || typeof value === "function")
  && typeof (value as { then?: unknown }).then === "function";

/**
 * Opt-in latest-only host effects. One active Promise plus one latest pending
 * notice per lane. A stalled lane does not gate checked commits, compact
 * delivery or other lanes. This is not a reliable per-revision audit or retry
 * queue. No effect is started for baselines/recovery or duplicate delivery.
 *
 * Host callback completion never changes the SDK. Hosts must check token
 * cancellation before applying their own result; in-flight I/O can outlive
 * disposal. A stalled Promise may keep its host-owned input and that lane
 * active, even after a gap, until it settles.
 */
export function attachHostEffects(stream: ChangeStream, options: HostEffectOptions): HostEffects {
  const schedule = options.schedule, onSettled = options.onSettled;
  const lanes: Lane[] = [];
  const add = (name: EffectLane, invoke: Lane["invoke"]) =>
    lanes.push({ name, invoke, pending: null, offered: null, active: false });
  const persistence = options.persistence, index = options.index, telemetry = options.telemetry;
  if (persistence) add("persistence", (token, projection) => persistence(Object.freeze({ token, projection })));
  if (index) add("index", (token, projection) => index(Object.freeze({ token, projection })));
  if (telemetry) add("telemetry", token => telemetry(Object.freeze({ token })));

  let disposed = false, generation: object = Object.freeze({});
  // A capture may replace the admitted view without changing its opaque
  // revision. Notice/token retains only this identity, not the old projection.
  const identities = new WeakMap<ProjectionSnapshot, object>();
  const identityFor = (view: ProjectionSnapshot): object => {
    let identity = identities.get(view);
    if (!identity) { identity = Object.freeze({}); identities.set(view, identity); }
    return identity;
  };
  const ready = (): { context: BindingContext; view: ProjectionSnapshot } | null => {
    if (disposed || stream.state !== "ready") return null;
    const context = stream.context, view = stream.view;
    return context && view ? { context, view } : null;
  };
  function current(notice: Notice): ReturnType<typeof ready> {
    const now = ready();
    return now && notice.generation === generation && sameContext(now.context, notice.context)
      && notice.viewIdentity === identityFor(now.view) ? now : null;
  }
  const tokenFor = (notice: Notice): EffectToken => Object.freeze({
    context: notice.context, generation: notice.generation,
    get latestAcceptedContext() { return ready()?.context ?? null; },
    get cancelled() { return current(notice) === null; },
  });
  function invalidate(): void {
    generation = Object.freeze({});
    for (const lane of lanes) { lane.pending = null; lane.offered = null; }
  }
  function report(lane: Lane, notice: Notice, status: EffectSettlement["status"]): void {
    if (!onSettled || !current(notice)) return;
    try {
      const result: unknown = onSettled(Object.freeze({ lane: lane.name, context: notice.context, status }));
      if (thenable(result)) void Promise.resolve(result).catch(() => {});
    } catch { /* Host observer failure cannot reenter or fence the stream. */ }
  }
  function finish(lane: Lane, notice: Notice, status: "fulfilled" | "rejected"): void {
    lane.active = false;
    report(lane, notice, status);
    offer(lane);
  }
  function start(lane: Lane, slot: Offer): void {
    if (lane.offered !== slot || lane.active) return;
    lane.offered = null;
    const notice = lane.pending;
    lane.pending = null;
    if (!notice) return;
    const now = current(notice);
    if (!now) return;
    lane.active = true;
    const token = tokenFor(notice);
    try {
      const result = lane.invoke(token, now.view);
      void Promise.resolve(result).then(
        () => finish(lane, notice, "fulfilled"), () => finish(lane, notice, "rejected"));
    } catch {
      finish(lane, notice, "rejected");
    }
  }
  function refuseOffer(lane: Lane, slot: Offer): void {
    if (lane.offered !== slot) return;
    lane.offered = null;
    const notice = lane.pending;
    lane.pending = null;
    if (notice) report(lane, notice, "schedule-refused");
  }
  function offer(lane: Lane): void {
    if (lane.active || lane.offered || !lane.pending || disposed) return;
    const slot: Offer = { invoked: false, returned: false, inline: false };
    lane.offered = slot;
    // The actual ChangeStream subscriber only enqueues and returns void.
    // Even an injected inline scheduler cannot run host work in that callback.
    void Promise.resolve().then(() => {
      if (lane.offered !== slot) return;
      if (!lane.pending || !current(lane.pending)) {
        lane.offered = null; lane.pending = null; return;
      }
      const task = () => {
        if (lane.offered !== slot || slot.invoked) return;
        slot.invoked = true;
        if (!slot.returned) { slot.inline = true; return; }
        // A host may deliver an offered callback during another synchronous
        // observer. Defer actual invocation again and recheck the real view.
        void Promise.resolve().then(() => start(lane, slot));
      };
      try {
        const result: unknown = schedule(task);
        slot.returned = true;
        if (thenable(result)) {
          void Promise.resolve(result).catch(() => {});
          refuseOffer(lane, slot);
        } else if (slot.inline) refuseOffer(lane, slot);
      } catch {
        slot.returned = true;
        refuseOffer(lane, slot);
      }
    });
  }
  const detach = stream.subscribe(event => {
    if (disposed) return;
    if (event.kind !== "delta") { invalidate(); return; }
    const now = ready();
    if (!now || !sameContext(now.context, event.context)) { invalidate(); return; }
    const notice: Notice = Object.freeze({
      context: now.context, generation, viewIdentity: identityFor(now.view),
    });
    for (const lane of lanes) { lane.pending = notice; offer(lane); }
  });
  return Object.freeze({
    get latestAcceptedContext() { return ready()?.context ?? null; },
    dispose() {
      if (disposed) return;
      disposed = true; invalidate(); detach();
    },
  });
}
