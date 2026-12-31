import { useLayoutEffect, useRef } from "react";
import { DomMountError, mountDom, type DomAttachment, type DomMountOptions } from "../../dom/src/mount.js";

type SurfaceSession = Parameters<typeof mountDom>[1];
export type SurfaceErrorCode = DomMountError["code"] | "mount-failed";
export type EditorSurfaceProps = Readonly<Pick<DomMountOptions, "editable" | "label"> & {
  /** The host owns this session and explicitly disposes it. */
  session: SurfaceSession;
  /** Only a current, successfully ready attachment may notify. */
  onReady?: () => void;
  /** A finite current attachment failure, never a stale completion. */
  onMountError?: (code: SurfaceErrorCode) => void;
}>;

type Attempt = { attachment: DomAttachment; settled: boolean; disposed: boolean };
type Retired = { waiters: Set<() => void> };
// This is not another session owner, editor state, capture or retry queue.
// Only the readiness settlement of a previously owned, disposed attachment
// is retained weakly by its exact supplied session. A cancelled effect
// removes its waiter even if the caller's capture never settles.
const retired = new WeakMap<SurfaceSession, Retired>();

function afterRetired(session: SurfaceSession, resume: () => void): () => void {
  const pending = retired.get(session);
  if (!pending) { resume(); return () => {}; }
  pending.waiters.add(resume);
  return () => { pending.waiters.delete(resume); };
}
function retirePending(session: SurfaceSession, ready: Promise<void>): void {
  // A new attachment for this session can start only after the previous
  // record settles. Never replace an existing retired record.
  if (retired.has(session)) return;
  const record: Retired = { waiters: new Set() };
  retired.set(session, record);
  const settle = () => {
    if (retired.get(session) !== record) return;
    retired.delete(session);
    const resume = [...record.waiters];
    record.waiters.clear();
    // Each resume checks its own committed ref and generation.
    for (const next of resume) next();
  };
  // The already-entered caller-owned capture may finish; this observes its
  // actual settlement but does not cancel or reissue it.
  void ready.then(settle, settle);
}

function notify<T extends unknown[]>(callback: ((...args: T) => void) | undefined, ...args: T): void {
  try { callback?.(...args); }
  catch { /* Host callback errors cannot revive or invalidate DOM ownership. */ }
}

/**
 * Browser-only React lifecycle wrapper. No JSX document text, renderer,
 * hidden provider, SDK factory, session close, or speculative editor state.
 * The DOM adapter alone owns its attached child and native input listeners.
 */
export function EditorSurface({ session, editable = false, label, onReady, onMountError }: EditorSurfaceProps) {
  const root = useRef<HTMLDivElement>(null);
  const owned = useRef<Attempt | null>(null);
  const allowed = useRef(editable);
  const readyCallback = useRef(onReady);
  const errorCallback = useRef(onMountError);

  useLayoutEffect(() => {
    readyCallback.current = onReady;
    errorCallback.current = onMountError;
  }, [onReady, onMountError]);

  useLayoutEffect(() => {
    allowed.current = editable;
    owned.current?.attachment.setEditable(editable);
  }, [editable]);

  useLayoutEffect(() => {
    // A ref is read only after this host commit, never during render.
    const container = root.current;
    if (!container) return;
    let alive = true;
    let attempt: Attempt | null = null;
    const currentRef = () => alive && root.current === container && container.isConnected;
    const currentAttempt = (value: Attempt) => currentRef() && !value.disposed && owned.current === value;
    const fail = (error: unknown) => {
      if (currentRef()) notify(errorCallback.current, error instanceof DomMountError ? error.code : "mount-failed");
    };
    function dispose(value: Attempt) {
      if (value.disposed) return;
      value.disposed = true;
      if (owned.current === value) owned.current = null;
      try { value.attachment.dispose(); }
      finally {
        if (!value.settled) retirePending(session, value.attachment.ready);
      }
    }
    const begin = () => {
      // A stale waiter has no authority over a new or removed host.
      if (!currentRef()) return;
      let attachment: DomAttachment;
      try {
        attachment = mountDom(container, session, { editable: allowed.current, label });
      } catch (error) { fail(error); return; }
      const value: Attempt = { attachment, settled: false, disposed: false };
      attempt = value; owned.current = value;
      void attachment.ready.then(() => {
        value.settled = true;
        if (currentAttempt(value) && attachment.state === "ready") notify(readyCallback.current);
      }, error => {
        value.settled = true;
        if (!currentAttempt(value)) return;
        dispose(value);
        fail(error);
      });
    };
    const cancelWait = afterRetired(session, begin);
    return () => {
      alive = false;
      cancelWait();
      if (attempt) dispose(attempt);
    };
  }, [session, label]);

  return <div ref={root} data-solace-react-surface="" />;
}
