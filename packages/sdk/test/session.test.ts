import { expect, test } from "bun:test";
import {
  openSession, SDK_SESSION_CONTRACT, SessionLifecycleError,
  type BindingContext, type BindingDelivery, type BindingFactory,
  type BindingOperation, type BindingSnapshot, type ScopedSessionBinding,
  type SessionOpenRequest, type SessionLifecycleCode,
} from "../src/index.ts";
import { captureSessionBaseline, runSessionOperation, subscribeSessionBinding } from "../src/session.ts";

type Input = { text: string };
type Edit = Readonly<{ blockId: "P1"; append: string }>;
type Snapshot = Readonly<{ blockId: "P1"; text: string; history: readonly string[] }>;
type Reply = Readonly<{ context: BindingContext; text: string }>;
type Event = Readonly<{ text: string }>;
type Delivery = BindingDelivery<Event>;
type Request = SessionOpenRequest<Input>;

class RecordingPort implements ScopedSessionBinding<Edit, Reply, Snapshot, Event> {
  readonly identity: BindingContext;
  revision = 0;
  text: string;
  history: string[] = [];
  calls: BindingOperation<Edit>[] = [];
  released = 0;
  detached = 0;
  listener?: (event: Delivery) => void;
  savedListener?: (event: Delivery) => void;
  blocker?: Promise<void>;
  releaseFailure = false;
  emitWrongScope = false;
  duringDispatch = false;
  constructor(request: Request, lineage: string) {
    this.text = request.input.text;
    this.identity = Object.freeze({ documentId: request.documentId, lineageId: lineage, revision: "0" });
  }
  context(): BindingContext {
    return Object.freeze({ ...this.identity, revision: String(this.revision) });
  }
  capture(): BindingSnapshot<Snapshot> {
    if (this.released) throw new Error("released");
    return Object.freeze({ context: this.context(),
      value: Object.freeze({ blockId: "P1", text: this.text, history: Object.freeze([...this.history]) }) });
  }
  async invoke(request: BindingOperation<Edit>): Promise<Reply> {
    if (this.released) throw new Error("released");
    if (request.context.documentId !== this.identity.documentId
        || request.context.lineageId !== this.identity.lineageId
        || request.context.revision !== String(this.revision)) throw new Error("wrong-context");
    this.calls.push(request);
    if (this.blocker) await this.blocker;
    this.duringDispatch = true;
    this.history.push(this.text);
    this.text += request.command.append;
    this.revision++;
    const context = this.context();
    this.listener?.(Object.freeze({ context: this.emitWrongScope
      ? Object.freeze({ ...context, documentId: "foreign" }) : context,
      value: Object.freeze({ text: this.text }) }));
    this.duringDispatch = false;
    return Object.freeze({ context, text: this.text });
  }
  subscribe(listener: (event: Delivery) => void): () => void {
    this.listener = listener;
    this.savedListener = listener;
    return () => { this.detached++; this.listener = undefined; };
  }
  release(): void {
    this.released++;
    if (this.releaseFailure) throw new Error("binding close failed");
  }
  late(): void {
    this.savedListener?.(Object.freeze({ context: this.context(), value: Object.freeze({ text: "late" }) }));
  }
}

class RecordingFactory implements BindingFactory<Input, Edit, Reply, Snapshot, Event> {
  readonly contract = SDK_SESSION_CONTRACT;
  readonly profile = "recording-lifecycle-v1";
  ports: RecordingPort[] = [];
  requests: Request[] = [];
  async open(request: Request): Promise<RecordingPort> {
    this.requests.push(request);
    const port = new RecordingPort(request, `lineage-${this.ports.length + 1}`);
    this.ports.push(port);
    return port;
  }
}

const A: Request = { kind: "create", documentId: "doc-A", input: { text: "A" } };
const B: Request = { kind: "open", documentId: "doc-B", input: { text: "B" } };
const edit = (append: string): Edit => Object.freeze({ blockId: "P1", append });
const tick = async () => { await Promise.resolve(); await Promise.resolve(); };
const code = (value: unknown, expected: SessionLifecycleCode) => {
  expect(value).toBeInstanceOf(SessionLifecycleError);
  expect((value as SessionLifecycleError).code).toBe(expected);
};
async function refuses(work: Promise<unknown>, expected: SessionLifecycleCode) {
  try { await work; throw new Error("expected lifecycle refusal"); }
  catch (error) { code(error, expected); }
}

test("actual recording operations isolate equal block IDs, revision, history and events", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const b = await openSession(factory, B);
  const pa = factory.ports[0]!;
  const pb = factory.ports[1]!;
  expect(factory.requests.map(r => r.kind)).toEqual(["create", "open"]);
  expect(a.openContext.documentId).toBe("doc-A");
  expect(b.openContext.documentId).toBe("doc-B");
  expect(a.openContext.lineageId).not.toBe(b.openContext.lineageId);
  expect(a.state).toBe("open-needs-snapshot");
  await refuses(runSessionOperation(a, edit("!")), "not-ready");
  expect(pa.calls).toHaveLength(0);
  const baselines: Snapshot[] = [];
  await captureSessionBaseline(a, row => { baselines.push(row.value); return row.value.blockId === "P1"; });
  await captureSessionBaseline(b, row => { baselines.push(row.value); return row.value.blockId === "P1"; });
  expect(baselines.map(r => r.blockId)).toEqual(["P1", "P1"]);
  const eventsA: string[] = [];
  const eventsB: string[] = [];
  subscribeSessionBinding(a, value => {
    expect(pa.duringDispatch).toBe(false);
    eventsA.push(value.value.text);
  });
  subscribeSessionBinding(b, value => eventsB.push(value.value.text));
  const beforeB = pb.capture();
  const result = await runSessionOperation(a, edit("!"));
  expect(result.text).toBe("A!");
  expect(result.context.revision).toBe("1");
  expect(pa.history).toEqual(["A"]);
  expect(pa.calls).toHaveLength(1);
  expect(eventsA).toEqual(["A!"]);
  expect(pb.capture()).toEqual(beforeB);
  expect(pb.calls).toHaveLength(0);
  expect(eventsB).toEqual([]);
  expect(a.lastAdmittedContext?.revision).toBe("0");
  expect(a.state).toBe("open-needs-snapshot");
  expect(b.state).toBe("ready");
  const dispose = a.dispose();
  expect(a.dispose()).toBe(dispose);
  await dispose;
  expect(a.state).toBe("disposed");
  expect(pa.released).toBe(1);
  expect(pa.detached).toBe(1);
  pa.late(); await tick();
  expect(eventsA).toEqual(["A!"]);
  await refuses(runSessionOperation(a, edit("?")), "disposed");
  expect(pa.calls).toHaveLength(1);
  const bResult = await runSessionOperation(b, edit("?"));
  expect(bResult.text).toBe("B?");
  expect(pb.history).toEqual(["B"]);
  expect(eventsB).toEqual(["B?"]);
  expect(pb.released).toBe(0);
  await b.dispose();
});

test("disposal closes immediately, settles an admitted operation and releases once", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  await captureSessionBaseline(a, row => row.value.text === "A");
  const events: string[] = [];
  subscribeSessionBinding(a, row => events.push(row.value.text));
  let resume!: () => void;
  pa.blocker = new Promise<void>(resolve => { resume = resolve; });
  const operation = runSessionOperation(a, edit("!"));
  await tick();
  expect(pa.calls).toHaveLength(1);
  await refuses(runSessionOperation(a, edit("?")), "busy");
  const done = a.dispose();
  expect(a.state).toBe("disposing");
  expect(pa.detached).toBe(1);
  expect(pa.released).toBe(0);
  await refuses(runSessionOperation(a, edit("?")), "disposed");
  pa.late(); await tick();
  resume();
  expect((await operation).text).toBe("A!");
  await done;
  expect(pa.released).toBe(1);
  expect(events).toEqual([]);
  expect(a.dispose()).toBe(done);
});

test("closing before queued binding entry does not invoke it", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  await captureSessionBaseline(a, () => true);
  const operation = runSessionOperation(a, edit("!"));
  const done = a.dispose();
  await refuses(operation, "disposed");
  await done;
  expect(pa.calls).toEqual([]);
  expect(pa.released).toBe(1);
});

test("a refused baseline or wrong-scope delivery never silently enables more operations", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  await refuses(captureSessionBaseline(a, () => false), "baseline-refused");
  expect(a.state).toBe("fenced-needs-snapshot");
  await refuses(runSessionOperation(a, edit("!")), "not-ready");
  await captureSessionBaseline(a, row => row.value.text === "A");
  const events: string[] = [];
  subscribeSessionBinding(a, row => events.push(row.value.text));
  pa.emitWrongScope = true;
  expect((await runSessionOperation(a, edit("!"))).text).toBe("A!");
  expect(events).toEqual([]);
  expect(a.state).toBe("fenced-needs-snapshot");
  await refuses(runSessionOperation(a, edit("?")), "not-ready");
  await a.dispose();
});

test("duplicate live port is refused without releasing the existing session", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  const duplicateFactory: typeof factory = factory;
  duplicateFactory.open = async () => pa;
  await refuses(openSession(duplicateFactory, B), "binding-in-use");
  expect(pa.released).toBe(0);
  await a.dispose();
  expect(pa.released).toBe(1);
  await refuses(openSession(duplicateFactory, A), "binding-in-use");
  expect(pa.released).toBe(1);
});

test("wrong open scope and cancelled admission release unique undelivered port", async () => {
  const factory = new RecordingFactory();
  factory.open = async () => {
    const wrong = new RecordingPort(B, "foreign-lineage");
    factory.ports.push(wrong);
    return wrong;
  };
  await refuses(openSession(factory, A), "scope-mismatch");
  expect(factory.ports[0]?.released).toBe(1);
  const second = new RecordingFactory();
  const realOpen = second.open.bind(second);
  let cancelled = false;
  second.open = async req => { const port = await realOpen(req); cancelled = true; return port; };
  await refuses(openSession(second, A, () => cancelled), "cancelled");
  expect(second.ports[0]?.released).toBe(1);
  const third = new RecordingFactory();
  await refuses(openSession(third, A, () => true), "cancelled");
  expect(third.ports).toEqual([]);
});

test("cleanup failure is distinct and never retries release", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  pa.releaseFailure = true;
  const done = a.dispose();
  await refuses(done, "cleanup-failed");
  expect(a.state).toBe("disposed");
  expect(a.dispose()).toBe(done);
  expect(pa.released).toBe(1);
  await refuses(runSessionOperation(a, edit("!")), "disposed");
});

test("opening the same lexical document again yields a separate facade and lineage", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  await a.dispose();
  const reopened = await openSession(factory, { ...A, kind: "open" });
  expect(reopened).not.toBe(a);
  expect(reopened.openContext.documentId).toBe(a.openContext.documentId);
  expect(reopened.openContext.lineageId).not.toBe(a.openContext.lineageId);
  expect(reopened.state).toBe("open-needs-snapshot");
  await reopened.dispose();
});

test("capture cancelled by disposal never installs a baseline or releases early", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  const original = pa.capture.bind(pa);
  let resume!: () => void;
  const blocker = new Promise<void>(resolve => { resume = resolve; });
  const delayed = async () => { await blocker; return original(); };
  const port = pa as ScopedSessionBinding<Edit, Reply, Snapshot, Event>;
  port.capture = delayed;
  let installed = 0;
  const capture = captureSessionBaseline(a, () => { installed++; return true; });
  await tick();
  const done = a.dispose();
  expect(pa.released).toBe(0);
  resume();
  await refuses(capture, "disposed");
  await done;
  expect(installed).toBe(0);
  expect(pa.released).toBe(1);
});

test("detached subscriptions and throwing listeners cannot alter engine progress", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  await captureSessionBaseline(a, () => true);
  let bad = 0;
  const disposeListener = subscribeSessionBinding(a, () => { bad++; });
  disposeListener(); disposeListener();
  subscribeSessionBinding(a, () => { throw new Error("listener"); });
  const events: string[] = [];
  subscribeSessionBinding(a, row => events.push(row.value.text));
  expect((await runSessionOperation(a, edit("!"))).text).toBe("A!");
  expect(bad).toBe(0);
  expect(events).toEqual(["A!"]);
  expect(pa.revision).toBe(1);
  await a.dispose();
});

test("unknown contract and missing safe open context refuse before binding entry", async () => {
  const factory = new RecordingFactory();
  const incompatible = { ...factory, contract: "wrong" as typeof SDK_SESSION_CONTRACT,
    open: factory.open.bind(factory) };
  await refuses(openSession(incompatible, A), "unsupported-contract");
  await refuses(openSession(factory, { ...A, documentId: "" }), "invalid-open");
  expect(factory.ports).toEqual([]);
});

test("an admission-window notification cannot be mistaken for an operation delivery", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  await captureSessionBaseline(a, () => true);
  const events: string[] = [];
  subscribeSessionBinding(a, value => events.push(value.value.text));
  const command = runSessionOperation(a, edit("!"));
  pa.late();
  await refuses(command, "not-ready");
  expect(pa.calls).toEqual([]);
  expect(events).toEqual([]);
  expect(a.state).toBe("fenced-needs-snapshot");
  await a.dispose();
});

test("a notification crossing capture cannot be silently admitted as a fresh baseline", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  const original = pa.capture.bind(pa);
  let resume!: () => void;
  const blocker = new Promise<void>(resolve => { resume = resolve; });
  const port = pa as ScopedSessionBinding<Edit, Reply, Snapshot, Event>;
  port.capture = async () => { await blocker; return original(); };
  let installed = 0;
  const capture = captureSessionBaseline(a, () => { installed++; return true; });
  await tick();
  pa.late();
  resume();
  await refuses(capture, "baseline-refused");
  expect(installed).toBe(0);
  expect(a.state).toBe("fenced-needs-snapshot");
  await a.dispose();
});

test("ambiguous live-lineage alias never releases another session's underlying port", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const pa = factory.ports[0]!;
  const alias = new RecordingPort(A, pa.identity.lineageId);
  alias.release = () => pa.release();
  factory.open = async () => alias;
  await refuses(openSession(factory, B), "binding-in-use");
  expect(pa.released).toBe(0);
  await captureSessionBaseline(a, () => true);
  expect((await runSessionOperation(a, edit("!"))).text).toBe("A!");
  await a.dispose();
  expect(pa.released).toBe(1);
});

test("failed release reserves its ambiguous lineage while another session remains usable", async () => {
  const factory = new RecordingFactory();
  const a = await openSession(factory, A);
  const b = await openSession(factory, B);
  const pa = factory.ports[0]!;
  const pb = factory.ports[1]!;
  pa.releaseFailure = true;
  await refuses(a.dispose(), "cleanup-failed");
  expect(a.state).toBe("disposed");
  const alias = new RecordingPort(A, pa.identity.lineageId);
  alias.release = () => pa.release();
  factory.open = async () => alias;
  await refuses(openSession(factory, A), "binding-in-use");
  expect(pa.released).toBe(1);
  await captureSessionBaseline(b, () => true);
  expect((await runSessionOperation(b, edit("!"))).text).toBe("B!");
  expect(pb.released).toBe(0);
  await b.dispose();
});

test("cleanup failure on undelivered opening also reserves the known ambiguous lineage", async () => {
  const factory = new RecordingFactory();
  let cancelled = false;
  const original = factory.open.bind(factory);
  factory.open = async req => {
    const port = await original(req);
    port.releaseFailure = true;
    cancelled = true;
    return port;
  };
  await refuses(openSession(factory, A, () => cancelled), "cleanup-failed");
  const originalPort = factory.ports[0]!;
  expect(originalPort.released).toBe(1);
  const alias = new RecordingPort(A, originalPort.identity.lineageId);
  alias.release = () => originalPort.release();
  factory.open = async () => alias;
  await refuses(openSession(factory, A), "binding-in-use");
  expect(originalPort.released).toBe(1);
});
