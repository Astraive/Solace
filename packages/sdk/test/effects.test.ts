import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import {
  SDK_SESSION_CONTRACT, attachChanges, openSession, submitBatch,
  type BindingContext, type BindingDelivery, type BindingFactory, type BindingOperation,
  type BindingCommandReply, type CommandBatch, type CompactChangeSet, type CompactDeliveryV1,
  type ProjectionSnapshot, type ScopedSessionBinding,
} from "../src/index.ts";
import {
  attachHostEffects, type EffectToken, type EffectLane, type EffectSettlement, type HostEffectOptions,
} from "../src/effects.ts";

const raw = readFileSync(new URL("../../../tests/fixtures/sdk/effects-v1/recording-effects-v1.json", import.meta.url));
const bank = JSON.parse(raw.toString("utf8")) as {
  documentId: string; blockId: string; lineages: string[];
  states: { revision: string; text: string }[];
  edits: { base: string; next: string; startByte: number; insertedText: string }[];
  expectedVisible: string[]; expectedLanes: Record<EffectLane, string[]>; expectedSettled: string[];
};
const empty = { rootListChanged: false, affectedIds: [], records: [], selection: { kind: "unrequested" } } as const;
const context = (lineageId: string, revision: string): BindingContext => ({ documentId: bank.documentId, lineageId, revision });
const stateAt = (revision: string) => bank.states.find(row => row.revision === revision)!;
const editAt = (revision: string) => bank.edits.find(row => row.base === revision)!;
const projection = (revision: string): ProjectionSnapshot => ({
  rootChildIds: [bank.blockId], blocks: [{ id: bank.blockId, type: "paragraph", headingLevel: 0,
    text: stateAt(revision).text, markRuns: [], properties: [], childIds: [] }],
});
const change = (base: string): CompactChangeSet => {
  const edit = editAt(base);
  return { ...empty, affectedIds: [bank.blockId], records: [{ kind: "TextSplice", id: bank.blockId,
    startByte: edit.startByte, endByte: edit.startByte, insertedText: edit.insertedText, markAdjustments: [] }] };
};
const batch = (lineage: string, base: string): CommandBatch => {
  const edit = editAt(base);
  return { context: context(lineage, base), operations: [{ kind: "replace-text", id: bank.blockId,
    startByte: edit.startByte, endByte: edit.startByte, text: edit.insertedText }],
    selection: { kind: "unrequested" }, history: { kind: "command" } };
};

// Independent literal recording: only declared operations and snapshots.
// It does not implement Rust edits, persistence or a telemetry service.
class Recording implements ScopedSessionBinding<CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1> {
  readonly identity: BindingContext;
  revision = "v0";
  calls = 0; captures = 0; detached = 0; released = 0;
  listener?: (event: BindingDelivery<CompactDeliveryV1>) => void;
  constructor(readonly lineage: string, readonly order: string[]) { this.identity = context(lineage, "v0"); }
  capture() { this.captures++; return { context: context(this.lineage, this.revision), value: projection(this.revision) }; }
  invoke(request: BindingOperation<CommandBatch>): BindingCommandReply {
    const base = this.revision, edit = editAt(base);
    expect(request.context).toEqual(context(this.lineage, base));
    expect(request.command).toEqual(batch(this.lineage, base));
    this.calls++; this.order.push("invoke:" + edit.next);
    this.revision = edit.next;
    this.order.push("authority-replied:" + edit.next);
    return { kind: "changed", context: context(this.lineage, edit.next), baseRevision: base, changes: change(base) };
  }
  subscribe(listener: (event: BindingDelivery<CompactDeliveryV1>) => void) {
    this.listener = listener;
    return () => { this.detached++; this.listener = undefined; };
  }
  release() { this.released++; }
  missThenDeliver(base: string) {
    const next = editAt(base).next;
    this.revision = next;
    this.listener?.({ context: context(this.lineage, next), value: { version: "sdk-compact-v1",
      baseRevision: base, changes: change(base) } });
  }
}
async function setup(lineage = bank.lineages[0]!) {
  const order: string[] = [];
  const port = new Recording(lineage, order);
  const factory: BindingFactory<null, CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1> = {
    contract: SDK_SESSION_CONTRACT, profile: "sdk008-controlled-recording-v1", open: () => port,
  };
  const session = await openSession(factory, { kind: "open", documentId: bank.documentId, input: null });
  const stream = await attachChanges(session);
  const visible: string[] = [];
  stream.subscribe(e => {
    const row = e.kind === "resnapshot-required" ? "gap" : e.kind + ":" + e.context.revision;
    visible.push(row); order.push("visible:" + row);
  });
  async function edit() {
    const base = port.revision;
    const reply = await submitBatch(session, batch(lineage, base));
    expect(reply.kind).toBe("changed");
    const next = editAt(base).next;
    expect(stream.context).toEqual(context(lineage, next));
    expect(stream.view).toEqual(projection(next));
    order.push("checked-confirmed:" + next);
  }
  return { order, port, session, stream, visible, edit };
}
function deferred() {
  let resolve!: () => void, reject!: () => void;
  const promise = new Promise<void>((yes, no) => { resolve = yes; reject = () => no(Error("synthetic host rejection")); });
  return { promise, resolve, reject };
}
// Drain only known Promise turns; no fake clock or elapsed-time assertion.
async function turns() { for (let i = 0; i < 16; i++) await Promise.resolve(); }
function scheduler() {
  const tasks: (() => void)[] = [];
  return { tasks, schedule(task: () => void) { tasks.push(task); },
    async drain() { await turns(); tasks.splice(0).forEach(task => task()); await turns(); } };
}
const settledRow = (item: EffectSettlement) => item.lane + ":" + item.context.revision + ":" + item.status;

test("stalled persistence cannot reorder checked edit delivery; three independent bounded latest-only lanes", async () => {
  expect(createHash("sha256").update(raw).digest("hex")).toBe("80bfe0b19cce53b19f00dc17422e82f0d66b134f2107015cf991393ee4f956c1");
  const a = await setup(), gate = deferred(), host = scheduler();
  const rows: Record<EffectLane, string[]> = { persistence: [], index: [], telemetry: [] };
  const settlements: string[] = [];
  let first: EffectToken | undefined;
  const start = (lane: EffectLane, token: EffectToken) => {
    rows[lane].push(token.context.revision);
    a.order.push(lane + "-start:" + token.context.revision);
    expect(token.cancelled).toBe(false);
    expect(token.latestAcceptedContext).toEqual(token.context);
    expect(a.order).toContain("checked-confirmed:" + token.context.revision);
  };
  const effects = attachHostEffects(a.stream, {
    schedule: host.schedule,
    persistence: input => { start("persistence", input.token);
      expect(a.stream.view).toBe(input.projection);
      expect(input.projection.blocks[0]?.text).toBe(stateAt(input.token.context.revision).text);
      if (input.token.context.revision === "v1") { first = input.token; return gate.promise; }
    },
    index: input => { start("index", input.token); expect(a.stream.view).toBe(input.projection); },
    telemetry: input => { start("telemetry", input.token); expect(Object.keys(input)).toEqual(["token"]);
      expect("projection" in input).toBe(false); },
    onSettled: item => { settlements.push(settledRow(item)); },
  });
  await host.drain(); expect(rows).toEqual({ persistence: [], index: [], telemetry: [] });
  await a.edit(); expect(rows.persistence).toEqual([]); await host.drain();
  expect(rows.persistence).toEqual(["v1"]); expect(first?.cancelled).toBe(false);
  await a.edit(); await a.edit(); // actual accepted checked v2/v3 while old promise remains unresolved
  expect(a.visible).toEqual(bank.expectedVisible);
  expect(first?.cancelled).toBe(true); expect(first?.latestAcceptedContext).toEqual(context(a.port.lineage, "v3"));
  expect(effects.latestAcceptedContext).toEqual(context(a.port.lineage, "v3"));
  await host.drain();
  expect(rows).toEqual({ persistence: ["v1"], index: ["v1", "v3"], telemetry: ["v1", "v3"] });
  expect(settlements).not.toContain("persistence:v1:fulfilled");
  gate.resolve(); await host.drain();
  expect(rows).toEqual(bank.expectedLanes);
  expect(settlements).toEqual(bank.expectedSettled);
  expect(a.port.captures).toBe(1); expect(a.port.calls).toBe(3);
  console.log("SDK008_RECONSTRUCTED_ORDER " + JSON.stringify({ visible: a.visible, order: a.order, rows, settlements,
    revisions: [a.port.revision, effects.latestAcceptedContext?.revision], captures: a.port.captures, calls: a.port.calls }));
  effects.dispose(); await a.session.dispose();
  expect(effects.latestAcceptedContext).toBeNull(); expect(a.port.detached).toBe(1); expect(a.port.released).toBe(1);
});

test("actual close without detach cancels active work and queued tasks; fresh same lexical document is independent", async () => {
  const a = await setup(bank.lineages[0]!), h = scheduler(), gate = deferred();
  const started: string[] = [], settled: string[] = [];
  let old: EffectToken | undefined;
  const oldEffects = attachHostEffects(a.stream, { schedule: h.schedule,
    persistence: input => { old = input.token; started.push("old-persistence"); return gate.promise; },
    index: () => { started.push("unexpected-old-index"); },
    onSettled: x => { settled.push(settledRow(x)); },
  });
  await a.edit(); await turns(); const oldTask = h.tasks.shift()!; const queued = h.tasks.shift()!;
  oldTask(); await turns(); expect(started).toEqual(["old-persistence"]);
  await a.session.dispose(); expect(old?.cancelled).toBe(true); expect(old?.latestAcceptedContext).toBeNull();
  expect(oldEffects.latestAcceptedContext).toBeNull();
  const b = await setup(bank.lineages[1]!), freshHost = scheduler();
  const fresh = attachHostEffects(b.stream, { schedule: freshHost.schedule,
    persistence: x => { started.push("new:" + x.token.context.lineageId); expect(b.stream.view).toBe(x.projection); },
    onSettled: x => { settled.push("new:" + settledRow(x)); },
  });
  expect(a.port.identity.documentId).toBe(b.port.identity.documentId);
  expect(a.port.identity.lineageId).not.toBe(b.port.identity.lineageId);
  const before = b.stream.view; queued(); gate.resolve(); await turns();
  expect(started).toEqual(["old-persistence"]); expect(settled).toEqual([]);
  expect(b.stream.view).toBe(before); expect(b.stream.context).toEqual(context(b.port.lineage, "v0"));
  await b.edit(); await freshHost.drain();
  expect(started).toEqual(["old-persistence", "new:" + b.port.lineage]);
  expect(settled).toEqual(["new:persistence:v1:fulfilled"]);
  expect(fresh.latestAcceptedContext).toEqual(context(b.port.lineage, "v1"));
  expect(b.stream.view).toEqual(projection("v1")); expect(a.port.released).toBe(1); expect(a.port.detached).toBe(1);
  oldEffects.dispose(); fresh.dispose(); await b.session.dispose();
});

test("same-revision recovery cancels active token even before its own observer gets the fresh snapshot", async () => {
  const a = await setup(bank.lineages[2]!), h = scheduler(), gate = deferred();
  let token: EffectToken | undefined, early: boolean | undefined, starts = 0;
  const seen: string[] = [];
  a.stream.subscribe(e => { if (e.kind === "snapshot" && token) early = token.cancelled; });
  const effects = attachHostEffects(a.stream, { schedule: h.schedule,
    persistence: x => { token = x.token; starts++; if (starts === 1) return gate.promise; },
    onSettled: x => { seen.push(settledRow(x)); },
  });
  await a.edit(); await h.drain();
  const previous = a.stream.view; expect(token?.cancelled).toBe(false);
  await a.stream.recover();
  expect(a.stream.context).toEqual(context(a.port.lineage, "v1")); expect(a.stream.view).not.toBe(previous);
  expect(early).toBe(true); expect(token?.cancelled).toBe(true);
  gate.resolve(); await h.drain(); expect(starts).toBe(1); expect(seen).toEqual([]);
  await a.edit(); await h.drain(); expect(starts).toBe(2); expect(seen).toEqual(["persistence:v2:fulfilled"]);
  expect(a.port.captures).toBe(2); effects.dispose(); await a.session.dispose();
});

test("gap invalidates queued/active work; recovery itself does not send effects, fresh accepted delta does", async () => {
  const a = await setup(bank.lineages[2]!), h = scheduler(), gate = deferred();
  const seen: string[] = [], started: string[] = [];
  let token: EffectToken | undefined;
  const effects = attachHostEffects(a.stream, { schedule: h.schedule,
    persistence: x => { started.push("persistence:" + x.token.context.revision);
      if (x.token.context.revision === "v1") { token = x.token; return gate.promise; } },
    index: x => { started.push("index:" + x.token.context.revision); },
    onSettled: x => { seen.push(settledRow(x)); },
  });
  await a.edit(); await turns(); h.tasks.shift()!(); await turns(); // only persistence starts
  expect(started).toEqual(["persistence:v1"]);
  const oldQueued = h.tasks.shift()!;
  a.port.missThenDeliver("v2");
  expect(a.stream.state).toBe("needs-snapshot"); expect(token?.cancelled).toBe(true);
  expect(effects.latestAcceptedContext).toBeNull();
  oldQueued(); await turns(); expect(started).toEqual(["persistence:v1"]);
  await a.stream.recover(); expect(effects.latestAcceptedContext).toEqual(context(a.port.lineage, "v3"));
  gate.resolve(); await h.drain(); expect(started).toEqual(["persistence:v1"]); expect(seen).toEqual([]);
  await a.edit(); await h.drain();
  expect(started).toEqual(["persistence:v1", "persistence:v4", "index:v4"]);
  expect(seen).toEqual(["persistence:v4:fulfilled", "index:v4:fulfilled"]);
  expect(a.port.captures).toBe(2); expect(a.port.calls).toBe(2);
  effects.dispose(); await a.session.dispose();
});

test("inline, throwing and thenable scheduler refuses without host effect, retry or authority interference", async () => {
  const methods: HostEffectOptions["schedule"][] = [
    task => { task(); }, () => { throw Error("scheduler refused"); },
    (task => { void task; return Promise.reject(Error("async scheduler refused")); }) as HostEffectOptions["schedule"],
  ];
  for (const schedule of methods) {
    const a = await setup(bank.lineages[3]!); let starts = 0; const seen: string[] = [];
    const effects = attachHostEffects(a.stream, { schedule, persistence: () => { starts++; }, onSettled: x => { seen.push(settledRow(x)); } });
    await a.edit(); await turns();
    expect(starts).toBe(0); expect(seen).toEqual(["persistence:v1:schedule-refused"]);
    expect(a.stream.state).toBe("ready"); expect(a.port.calls).toBe(1); expect(a.visible).toEqual(["snapshot:v0", "delta:v1"]);
    expect(effects.latestAcceptedContext).toEqual(context(a.port.lineage, "v1"));
    effects.dispose(); await a.session.dispose();
  }
});

test("duplicate offered task is one invocation; rejected host Promise settles once without retry", async () => {
  const a = await setup(bank.lineages[3]!), h = scheduler(), gate = deferred();
  const seen: string[] = []; let starts = 0;
  let held: EffectToken | undefined;
  const effects = attachHostEffects(a.stream, { schedule: h.schedule,
    telemetry: x => { starts++; held = x.token; return gate.promise; },
    onSettled: x => { seen.push(settledRow(x)); },
  });
  await a.edit(); await turns();
  expect(h.tasks).toHaveLength(1);
  const offered = h.tasks.shift()!; offered(); offered(); await turns();
  expect(starts).toBe(1); expect(seen).toEqual([]);
  gate.reject(); await h.drain(); offered(); await turns();
  expect(starts).toBe(1); expect(seen).toEqual(["telemetry:v1:rejected"]); expect(h.tasks).toHaveLength(0);
  effects.dispose(); effects.dispose(); expect(held?.cancelled).toBe(true); expect(held?.latestAcceptedContext).toBeNull();
  await a.edit(); await h.drain(); expect(starts).toBe(1); expect(a.port.calls).toBe(2);
  await a.session.dispose();
});
