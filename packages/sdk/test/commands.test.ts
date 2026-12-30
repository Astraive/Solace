import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  SDK_SESSION_CONTRACT, openSession, submitBatch, submitCommand,
  type BindingContext, type BindingDelivery, type BindingFactory, type BindingOperation,
  type BindingSnapshot, type ScopedSessionBinding, type CommandBatch, type CommandOperation,
  type BindingCommandReply, type CommandDiagnostic, type CommandOptions,
} from "../src/index.ts";
import { captureSessionBaseline, subscribeSessionBinding } from "../src/session.ts";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const read = (name: string) => readFileSync(join(root, name), "utf8");
const seed = read("examples/portable-exchange/example.solace.json");
const edited = read("examples/portable-exchange/expected-edited.solace.json");
const docId = JSON.parse(seed).documentId as string;
const fixture = JSON.parse(read("tests/fixtures/sdk/commands-v1/fixture-v1.json"));
const context = (revision: string): BindingContext =>
  Object.freeze({ documentId: docId, lineageId: "recording-lineage", revision });
const caret = { kind: "caret", endpoint: { blockId: "P1", offset: { unit: "utf8-byte", position: 5 }, affinity: "after" } } as const;
const history = { kind: "command" } as const;
const nested: readonly CommandOperation[] = [
  { kind: "insert", parent: { kind: "block", id: "G1" }, index: 1, id: "G3", block: { type: "group" } },
  { kind: "insert", parent: { kind: "block", id: "G3" }, index: 0, id: "P3", block: { type: "paragraph", text: "solar ink", markRuns: [] } },
];
const invalid: readonly CommandOperation[] = [
  { kind: "replace-text", id: "P3", startByte: 0, endByte: 5, text: "lunar" },
  { kind: "insert", parent: { kind: "block", id: "G1" }, index: 1, id: "P2", block: { type: "paragraph", text: "keep", markRuns: [] } },
];
const batch = (revision: string, operations: readonly CommandOperation[] = nested): CommandBatch =>
  ({ context: context(revision), operations, selection: caret, history });
const coreDiagnostic: CommandDiagnostic = fixture.expected.lateDuplicate.browserCoreDiagnostic;
const actualPatch = Object.freeze({
  rootListChanged: false,
  affectedIds: Object.freeze(["G3", "G1", "P3"]),
  records: Object.freeze([
    Object.freeze({ kind: "Insert" as const, id: "G3", parent: "G1", index: 1,
      block: Object.freeze({ type: "group" as const, headingLevel: 0, text: "", markRuns: Object.freeze([]) }) }),
    Object.freeze({ kind: "Insert" as const, id: "P3", parent: "G3", index: 0,
      block: Object.freeze({ type: "paragraph" as const, headingLevel: 0, text: "solar ink", markRuns: Object.freeze([]) }) }),
  ]),
  selection: Object.freeze({ kind: "mapped-caret" as const, endpoint: Object.freeze(fixture.expected.positive.mappedSelection) }),
});

type Snapshot = Readonly<{ bytes: string; history: readonly string[]; selected: string }>;
type Event = Readonly<{ marker: string }>;
class RecordingBinding implements ScopedSessionBinding<CommandBatch, BindingCommandReply, Snapshot, Event> {
  readonly identity = context("0");
  revision = "0";
  bytes = seed;
  history: string[] = [];
  selected = "P1:5";
  calls: BindingOperation<CommandBatch>[] = [];
  releases = 0;
  listener?: (event: BindingDelivery<Event>) => void;
  mode: "trace" | "unchanged" | "recover" | "uncertain" | "bad-reply" | "reject-with-delivery" | "throw" = "trace";
  capture(): BindingSnapshot<Snapshot> {
    return { context: context(this.revision), value: Object.freeze({ bytes: this.bytes,
      history: Object.freeze([...this.history]), selected: this.selected }) };
  }
  invoke(request: BindingOperation<CommandBatch>): BindingCommandReply {
    this.calls.push(request);
    expect(request.context).toEqual(context(this.revision));
    expect(request.command.context).toEqual(request.context);
    if (this.mode === "throw") throw new Error("transport interrupted");
    if (this.mode === "uncertain") return { kind: "outcome-uncertain", diagnostic: { code: "dispatch-outcome-uncertain" } };
    if (this.mode === "bad-reply") return { kind: "changed", context: context("0"), baseRevision: "0", changes: actualPatch };
    if (this.mode === "recover") {
      this.revision = "1"; this.bytes = edited; this.history.push("0");
      return { kind: "snapshot-required", context: context("1"), baseRevision: "0", reason: "delta-limit" };
    }
    if (this.mode === "unchanged") {
      return { kind: "no-change", context: context(this.revision), baseRevision: this.revision,
        changes: { rootListChanged: false, affectedIds: [], records: [], selection: { kind: "unrequested" } } };
    }
    if (this.mode === "reject-with-delivery") {
      this.listener?.({ context: context(this.revision), value: { marker: "unexpected" } });
      return { kind: "rejected", context: context(this.revision), baseRevision: this.revision, diagnostic: coreDiagnostic };
    }
    // This recording fixture deliberately recognizes only independent literal
    // trace commands. It is not a JavaScript implementation of core edits.
    if (this.revision === "0" && JSON.stringify(request.command.operations) === JSON.stringify(nested)) {
      expect(request.command.selection).toEqual(caret);
      expect(request.command.history).toEqual(history);
      this.revision = "1"; this.bytes = edited; this.history.push("0");
      this.listener?.({ context: context("1"), value: { marker: "binding-only" } });
      return { kind: "changed", context: context("1"), baseRevision: "0", changes: actualPatch };
    }
    if (this.revision === "1" && JSON.stringify(request.command.operations) === JSON.stringify(invalid)) {
      return { kind: "rejected", context: context("1"), baseRevision: "1", diagnostic: coreDiagnostic };
    }
    throw new Error("unrecognized recording fixture");
  }
  subscribe(listener: (event: BindingDelivery<Event>) => void): () => void {
    this.listener = listener;
    return () => { this.listener = undefined; };
  }
  release(): void { this.releases++; }
}

async function setup() {
  const port = new RecordingBinding();
  const factory: BindingFactory<null, CommandBatch, BindingCommandReply, Snapshot, Event> = {
    contract: SDK_SESSION_CONTRACT, profile: "recording-sdk004-v1", open: () => port,
  };
  const session = await openSession(factory, { kind: "open", documentId: docId, input: null });
  await captureSessionBaseline(session, snapshot => snapshot.value.bytes === seed);
  const events: Event[] = [];
  subscribeSessionBinding(session, event => events.push(event.value));
  return { port, session, events };
}

test("actual nested batch recording passes exact context once and returns authority compact result", async () => {
  const { port, session, events } = await setup();
  const result = await submitBatch(session, batch("0"));
  expect(result).toEqual({ kind: "changed", context: context("1"), baseRevision: "0", changes: actualPatch });
  expect(port.calls).toHaveLength(1);
  expect(port.bytes).toBe(edited);
  expect(port.history).toEqual(["0"]);
  expect(events).toEqual([]); // projection not installed by SDK-004
  expect(session.state).toBe("open-needs-snapshot");
  expect(session.lastAdmittedContext).toEqual(context("0"));
  expect(await submitBatch(session, batch("1"))).toEqual({ kind: "host-refused", reason: "not-ready" });
  expect(port.calls).toHaveLength(1);
  await session.dispose();
});

test("actual stale host base and late typed rejection leave held state/history/observations unchanged", async () => {
  const { port, session, events } = await setup();
  await submitBatch(session, batch("0"));
  await captureSessionBaseline(session, s => s.value.bytes === edited);
  const prior = port.capture();
  expect(await submitBatch(session, batch("0"))).toEqual({ kind: "host-refused", reason: "wrong-revision" });
  expect(port.calls).toHaveLength(1);
  expect(session.state).toBe("ready");
  const result = await submitBatch(session, batch("1", invalid));
  expect(result).toEqual({ kind: "rejected", context: context("1"), baseRevision: "1", diagnostic: coreDiagnostic });
  expect(port.calls).toHaveLength(2);
  expect(port.capture()).toEqual(prior);
  expect(session.lastAdmittedContext).toEqual(context("1"));
  expect(session.state).toBe("ready");
  expect(events).toEqual([]);
  await session.dispose();
});

test("envelope and revision/authorization refusal is pre-authority, preserving ready state", async () => {
  const { port, session } = await setup();
  const wrongScope = { ...batch("0"), context: { ...context("0"), lineageId: "foreign" } };
  expect(await submitBatch(session, wrongScope)).toEqual({ kind: "host-refused", reason: "scope-mismatch" });
  expect(await submitBatch(session, { ...batch("0"), operations: [{ kind: "insert", index: -1 }] } as unknown as CommandBatch))
    .toEqual({ kind: "host-refused", reason: "invalid-envelope" });
  expect(await submitBatch(session, batch("0"), { authorize: () => false })).toEqual({ kind: "host-refused", reason: "unauthorized" });
  let cancelled = false;
  const options: CommandOptions = { cancelled: () => cancelled };
  const queued = submitBatch(session, batch("0"), options);
  cancelled = true;
  expect(await queued).toEqual({ kind: "host-refused", reason: "cancelled" });
  expect(port.calls).toEqual([]);
  expect(session.state).toBe("ready");
  await session.dispose();
});

test("single command routes one batch; legal no-change does not evict admitted context", async () => {
  const { port, session, events } = await setup();
  port.mode = "unchanged";
  const result = await submitCommand(session, { context: context("0"), operation: { kind: "replace-text", id: "P1", startByte: 0, endByte: 0, text: "" },
    selection: { kind: "unrequested" }, history });
  expect(result.kind).toBe("no-change");
  expect(port.calls).toHaveLength(1);
  expect(port.calls[0]?.command.operations).toHaveLength(1);
  expect(session.state).toBe("ready");
  expect(port.history).toEqual([]);
  expect(events).toEqual([]);
  await session.dispose();
});

test.each(["recover", "uncertain", "bad-reply", "throw"] as const)("accepted recovery or uncertain handoff fences %s, never retries", async mode => {
  const { port, session, events } = await setup();
  port.mode = mode;
  const result = await submitBatch(session, batch("0"));
  expect(result.kind).toBe(mode === "recover" ? "snapshot-required" : "outcome-uncertain");
  expect(port.calls).toHaveLength(1);
  expect(session.state).toBe("fenced-needs-snapshot");
  expect(session.lastAdmittedContext).toEqual(context("0"));
  expect(events).toEqual([]);
  expect(await submitBatch(session, batch("0"))).toEqual({ kind: "host-refused", reason: "not-ready" });
  expect(port.calls).toHaveLength(1);
  await session.dispose();
});

test("unexpected binding notification during a rejection is not published or treated as a ready cursor", async () => {
  const { port, session, events } = await setup();
  port.mode = "reject-with-delivery";
  expect((await submitBatch(session, batch("0"))).kind).toBe("rejected");
  expect(events).toEqual([]);
  expect(session.state).toBe("fenced-needs-snapshot");
  expect(port.capture().value.history).toEqual([]);
  await session.dispose();
});

test("mutable caller command is copied before queued actual entry", async () => {
  const { port, session } = await setup();
  const operations = structuredClone(nested) as CommandOperation[];
  const draft = batch("0", operations);
  const submitted = submitBatch(session, draft);
  operations.length = 0;
  expect((await submitted).kind).toBe("changed");
  expect(port.calls[0]?.command.operations).toEqual(nested);
  expect(Object.isFrozen(port.calls[0]?.command.operations)).toBe(true);
  await session.dispose();
});

test("authorization callback notification before actual authority entry fences without dispatch", async () => {
  const { port, session, events } = await setup();
  let entryChecks = 0;
  const result = await submitBatch(session, batch("0"), { authorize: () => {
    entryChecks++;
    if (entryChecks === 2) port.listener?.({ context: context("0"), value: { marker: "unsolicited" } });
    return true;
  } });
  expect(result).toEqual({ kind: "host-refused", reason: "not-ready" });
  expect(port.calls).toEqual([]);
  expect(session.state).toBe("fenced-needs-snapshot");
  expect(events).toEqual([]);
  await session.dispose();
});

test("malformed options and unrecognizable authority envelope cannot throw caller errors or echo private text", async () => {
  const { port, session } = await setup();
  expect(await submitBatch(session, batch("0"), { unexpected: true } as unknown as CommandOptions))
    .toEqual({ kind: "host-refused", reason: "invalid-envelope" });
  expect(port.calls).toEqual([]);
  port.invoke = () => ({ kind: "rejected", context: context("0"), baseRevision: "0",
    diagnostic: { code: "raw input / private", reason: "raw user content" } });
  expect(await submitBatch(session, batch("0"))).toEqual({
    kind: "outcome-uncertain", diagnostic: { code: "invalid-binding-result" },
  });
  expect(session.state).toBe("fenced-needs-snapshot");
  await session.dispose();
});

test("a non-stale definite rejection with advanced revision is an uncertain handoff", async () => {
  const { port, session, events } = await setup();
  port.invoke = () => ({ kind: "rejected", baseRevision: "0", context: context("1"), diagnostic: coreDiagnostic });
  expect(await submitBatch(session, batch("0"))).toEqual({
    kind: "outcome-uncertain", diagnostic: { code: "invalid-binding-result" },
  });
  expect(session.state).toBe("fenced-needs-snapshot");
  expect(events).toEqual([]);
  await session.dispose();
});

test("authority stale revision preserves actual typed diagnostic while fencing", async () => {
  const { port, session } = await setup();
  const diagnostic = { code: "dispatch-rejected", phase: "core", class: "stale-revision",
    reason: "base-revision-mismatch", profile: "core-validation-v1" } as const;
  port.invoke = () => ({ kind: "rejected", context: context("1"), baseRevision: "0", diagnostic });
  expect(await submitBatch(session, batch("0"))).toEqual({
    kind: "rejected", context: context("1"), baseRevision: "0", diagnostic,
  });
  expect(session.state).toBe("fenced-needs-snapshot");
  await session.dispose();
});
