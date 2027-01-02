// Explicit, local browser research host. Never forwards native handles,
// lineage or transfer tokens. All controls are single-use fresh owners.
import { BulkWorkerGate, type BulkTicket, type BulkOrigin, pin } from "./bulk-worker-gate";
import { check, eq, context, row, contract, expectedJob, inputFile, initialize, upload, accept, receive,
  retire, directJob, verifyBytes, live, type Size } from "./bulk-worker-common";
type Request = { kind: "primary"; size: Size; mode: "direct" | "worker" } |
  { kind: "echo"; size: Size; role: "portable" | "SPS1" } |
  { kind: "control"; id: string };
type Bank = Awaited<ReturnType<typeof contract>> & { independentControls: Record<string, any>[] };
type Message = {kind: string; [key: string]: any};
class Client {
  readonly worker: Worker;
  readonly born = performance.now();
  #queue: Message[] = [];
  #wait: { resolve: (m: Message) => void; reject: (e: Error) => void; timer: number } | null = null;
  #failure: Error | null = null;
  #ended = false;
  constructor() {
    this.worker = new Worker(new URL("/worker.js", location.origin), { type: "module", name: "solace-bulk-research" });
    this.worker.onmessage = e => {
      const m: Message = e.data;
      if (!m || typeof m.kind !== "string" || m.kind === "failure") {
        this.#fail(Error("worker-failure:" + (m?.reason ?? "malformed"))); return;
      }
      if (this.#wait) { const w = this.#wait; this.#wait = null; clearTimeout(w.timer); w.resolve(m); }
      else if (this.#queue.length < 8) this.#queue.push(m);
      else this.#fail(Error("worker-queue-bound"));
    };
    this.worker.onerror = e => { e.preventDefault(); this.#fail(Error("actual-worker-error-event")); };
    this.worker.onmessageerror = () => this.#fail(Error("actual-worker-message-error"));
  }
  #fail(e: Error) {
    this.#failure = e;
    if (this.#wait) { const w = this.#wait; this.#wait = null; clearTimeout(w.timer); w.reject(e); }
  }
  send(value: unknown, transfers?: ArrayBuffer[]) {
    check(!this.#ended && !this.#failure, "worker-client-current");
    this.worker.postMessage(value, transfers ?? []);
  }
  async next(kind: string): Promise<Message> {
    check(!this.#ended && !this.#wait, "worker-client-next");
    if (this.#failure) throw this.#failure;
    const m = this.#queue.shift() ?? await new Promise<Message>((resolve, reject) => {
      const timer = window.setTimeout(() => {
        this.#wait = null; reject(Error("worker-event-deadline"));
      }, 60000);
      this.#wait = { resolve, reject, timer };
    });
    eq(m.kind, kind, "worker-event-order");
    return m;
  }
  async ready() {
    this.send({ kind: "init" });
    const m = await this.next("ready");
    eq([m.origin, m.dedicated], [location.origin, true], "worker-realm");
    return { ...m, constructorToReadyMs: performance.now() - this.born };
  }
  end() {
    if (this.#ended) return;
    this.#ended = true; this.worker.terminate();
    if (this.#wait) this.#fail(Error("worker-terminated"));
    this.#queue.length = 0;
  }
}
const primaryExpected = (b: Bank, s: Size) => expectedJob(b, s);
function verifiedSummary(result: Awaited<ReturnType<typeof directJob>>) {
  const { portable: _p, snapshot: _s, ...witness } = result;
  return witness;
}
type WorkerMode = "normal" | "hold-result" | "hold-preview";
function sendJob(c: Client, input: ArrayBuffer, size: Size, mode: WorkerMode, ticket: BulkTicket) {
  const copy = input.slice(0), t = performance.now();
  c.send({ kind: "job", size, mode, ticket, bytes: copy }, [copy]);
  eq(copy.byteLength, 0, "host-input-detached");
  return { start: t, hostInputSenderByteLength: copy.byteLength, inputTransferSendMs: performance.now() - t };
}
async function readResult(c: Client, bank: Bank, size: Size, ticket: BulkTicket) {
  const result = await c.next("result"), returnedAt = performance.now(), detached = await c.next("detached");
  eq(Object.keys(result).sort(), ["kind", "ticket", "context", "witness", "timings", "portable", "snapshot"].sort(), "result-keys");
  eq(result.ticket, ticket, "returned-ticket");
  check(result.portable instanceof ArrayBuffer && result.snapshot instanceof ArrayBuffer, "result-buffers");
  eq([detached.portableByteLength, detached.snapshotByteLength], [0, 0], "worker-output-detached");
  const p = row(bank, size);
  await verifyBytes(result.portable, p.initialPortable, "worker-received-portable");
  await verifyBytes(result.snapshot, p.initialSnapshot, "worker-received-snapshot");
  const { captureRecordAuthority: _note, ...literal } = primaryExpected(bank, size);
  eq(result.witness, literal, "worker-received-witness");
  eq(result.context, literal.initialContext, "worker-returned-context");
  return { result, detached, returnedAt };
}
function workerSummary(received: Awaited<ReturnType<typeof readResult>>, ready: unknown, sent: ReturnType<typeof sendJob>) {
  const { portable: _p, snapshot: _s, ...witness } = received.result;
  return { ...witness, ready, inputTransferSendMs: sent.inputTransferSendMs, hostInputSenderByteLength: sent.hostInputSenderByteLength,
    workerOutputSender: received.detached, hostRoundTripMs: received.returnedAt - sent.start, noResultInstallation: true };
}
async function primary(bank: Bank, size: Size, mode: "direct" | "worker") {
  const p = row(bank, size), source = await inputFile("portable-rich-" + size + ".json", p.initialPortable);
  if (mode === "direct") return { mode, size, observed: verifiedSummary(await directJob(bank, size, source)) };
  check(mode === "worker", "primary-mode");
  const ticket = { jobId: 1, generation: 1, originRevision: "0" }, c = new Client();
  try {
    const ready = await c.ready(), sent = sendJob(c, source, size, "normal", ticket);
    const received = await readResult(c, bank, size, ticket);
    return { mode, size, observed: workerSummary(received, ready, sent) };
  } finally { c.end(); }
}
async function echo(bank: Bank, size: Size, role: "portable" | "SPS1") {
  const p = row(bank, size), expected = role === "portable" ? p.initialPortable : p.initialSnapshot;
  check(role === "portable" || role === "SPS1", "echo-role");
  const raw = await inputFile(role === "portable" ? "portable-rich-" + size + ".json" : "snapshot-initial-rich-" + size + ".bin", expected);
  const c = new Client();
  try {
    const start = performance.now();
    c.send({ kind: "echo", bytes: raw }, [raw]); eq(raw.byteLength, 0, "echo-origin-detached");
    const reply = await c.next("echo"), stop = performance.now();
    const detached = await c.next("echo-detached");
    check(reply.bytes instanceof ArrayBuffer, "echo-received-array");
    await verifyBytes(reply.bytes, expected, "echo-received");
    eq([detached.byteLength, detached.initializedBinding], [0, false], "echo-worker-detached-no-abi");
    return { size, role, roundTripMs: stop - start, senderByteLength: raw.byteLength, echoSender: detached, received: await pin(reply.bytes) };
  } finally { c.end(); }
}
async function control(bank: Bank, id: string) {
  const e = bank.independentControls.find(x => x.id === id); check(e, "control-id");
  const p = row(bank, 1000), source = await inputFile("portable-rich-1000.json", p.initialPortable);
  if (id === "actual-CSP-worker-policy-unavailable") {
    let actualEvent: string;
    let c: Client | null = null;
    try {
      c = new Client();
      await c.ready();
      throw Error("CSP unexpectedly admitted a worker");
    } catch (err) {
      if (err instanceof DOMException && err.name === "SecurityError") actualEvent = "synchronous SecurityError";
      else if (err instanceof Error && err.message === "actual-worker-error-event") actualEvent = "asynchronous Worker error event";
      else throw err;
    } finally { c?.end(); }
    return { id, actualEvent, workerAttempt: { kind: "refused", reason: "unsupported-worker" },
      admittedWorkerResult: false, explicitDirectFallback: verifiedSummary(await directJob(bank, 1000, source)) };
  }
  const { binding: b, startup } = await initialize(), phases = {};
  let owner: ReturnType<typeof accept> | null = null;
  let c: Client | null = null;
  try {
    const uploaded = await upload(b, source, p, phases);
    owner = accept(b, uploaded.pending, phases);
    const h = owner.handle, actual = owner.actual, initialLive = live(b).value;
    eq(context(actual), primaryExpected(bank, 1000).initialContext, "control-origin-context");
    const originRead = (): BulkOrigin | null => {
      const read = b.readContext(h); return read.kind === "ok" ?
        { owner: h, lineage: read.value.lineage, context: context(read.value) } : null;
    };
    const initialSnapshot = await receive(b, h, "snapshot", p.initialSnapshot, phases);
    const initialPortable = await receive(b, h, "export", p.initialPortable, phases);
    const current = originRead(); check(current && initialSnapshot.completion, "actual-control-origin");
    const gate = new BulkWorkerGate(originRead);
    const issue = gate.issue({ context: current.context, portable: initialPortable.witness.assembled, snapshot: initialSnapshot.witness.assembled });
    check(issue.kind === "started", "actual-gate-start");
    const ticket = issue.ticket;
    c = new Client(); const ready = await c.ready();
    if (id === "native-worker-preview-cancel" || id === "terminate-real-worker-held-preview") {
      const sent = sendJob(c, source, 1000, "hold-preview", ticket);
      const preview = await c.next("preview-ready");
      eq(preview.preview, primaryExpected(bank, 1000).preview, "actual-control-preview");
      eq(preview.live, {kind: "ok", value:0}, "actual-control-preview-live");
      let workflow: unknown, gateResult;
      if (id === "native-worker-preview-cancel") {
        gateResult = gate.cancel(ticket); c.send({ kind: "cancel" });
        workflow = await c.next("canceled");
        eq(gateResult, {kind: "refused", reason: "canceled", admittedResult: false}, "cancel-gate");
      } else {
        gateResult = gate.terminate(ticket);
        c.end(); workflow = { actualTerminationRequested: true, noPostTerminationNativeCountClaim: true };
        eq(gateResult, {kind: "refused", reason: "terminated", admittedResult: false}, "terminate-gate");
      }
      eq(originRead()?.context, current.context, "origin-unchanged");
      const finalPortable = await receive(b, h, "export", p.initialPortable, phases);
      const final = retire(b, h, phases); owner = null;
      return { id, startup, ready, hostInputSenderByteLength: sent.hostInputSenderByteLength, preview, workflow,
        gate: gateResult, finalOriginPortable: finalPortable.witness.assembled, finalOrigin: final };
    }
    const sent = sendJob(c, source, 1000, "hold-result", ticket);
    const held = await c.next("result-ready");
    eq(held.context, current.context, "held-context");
    if (id === "actual-stale-origin-worker-result") {
      const adopted = b.adoptSnapshot(h, initialSnapshot.completion);
      check(adopted.kind === "ok", "actual-snapshot-adopt"); eq(context(adopted.value), current.context, "adopt-current");
      const cmd = await inputFile("edit-rich-1000.bin", p.command);
      const result = b.dispatch(h, adopted.value.lineage, new Uint8Array(cmd));
      check(result.kind === "accepted" && result.projection === "compact", "actual-origin-edit");
      eq(context(result.context), e.interveningOriginActual.transitionContext, "actual-transition-context");
      const patchBytes = b.readPatchBytes(result); check(patchBytes.kind === "ok", "actual-patch-bytes");
      const rawPatch = Uint8Array.from(patchBytes.value).buffer;
      await verifyBytes(rawPatch, p.response, "actual-response-pin");
      const patchHex = Array.from(new Uint8Array(rawPatch), x => x.toString(16).padStart(2, "0")).join("");
      eq(patchHex, p.response.hex, "actual-response-hex");
      const decoded = b.readPatch(result);
      check(decoded.kind === "ok" && decoded.value.kind === "changed" && decoded.value.selection.kind === "mapped-caret", "actual-caret");
      const { blockId, ...caret } = decoded.value.selection.endpoint;
      eq(blockId, e.interveningOriginActual.editedBlockId, "actual-edited-block");
      eq(caret, e.interveningOriginActual.selection, "actual-caret-fields");
      const text = b.readText(h, blockId); eq(text, {kind:"ok", value:e.interveningOriginActual.editedText}, "actual-edited-text");
      const editedOrigin = originRead(); check(editedOrigin, "edited-owner");
      eq(editedOrigin.context, e.interveningOriginActual.currentReadContext, "actual-origin-current");
      check(editedOrigin.owner === current.owner && editedOrigin.lineage === current.lineage, "same-actual-origin");
      const before = await receive(b, h, "export", p.editedPortable, phases);
      const editedSnapshot = await receive(b, h, "snapshot", p.editedSnapshot, phases);
      c.send({kind:"release"});
      const received = await readResult(c, bank, 1000, ticket);
      const v = received.result;
      const refused = await gate.admit({ ticket: v.ticket, context: v.context, portable: v.portable, snapshot: v.snapshot });
      eq(refused, {kind:"refused", reason:"stale-origin", admittedResult:false}, "actual-stale-gate");
      const finalRead = originRead(); check(finalRead && finalRead.owner === current.owner && finalRead.lineage === current.lineage, "origin-handle-unchanged");
      eq(finalRead.context, editedOrigin.context, "origin-revision-still");
      const after = await receive(b, h, "export", p.editedPortable, phases);
      eq(before.witness.assembled, after.witness.assembled, "origin-portable-unchanged");
      const final = retire(b, h, phases); owner = null;
      return { id, startup, ready, held, initial: {context: current.context, snapshot: initialSnapshot.witness, portable: initialPortable.witness,
          live: initialLive, adopted: context(adopted.value) },
        transition: {kind: result.kind, projection: result.projection, context: context(result.context), response: await pin(rawPatch),
          responseHex: patchHex, caret, blockId, text, editedContext: editedOrigin.context, portable: before.witness, snapshot: editedSnapshot.witness},
        worker: workerSummary(received, ready, sent), gate: refused, finalOriginContext: finalRead.context,
        finalOriginPortable: after.witness, finalOrigin: final, originIdentityUnchanged: true };
    }
    check(id === "fixture-only-copied-real-output-tamper", "control-tamper-id");
    c.send({kind:"release"}); const received = await readResult(c, bank, 1000, ticket), v = received.result;
    const copy = v.portable.slice(0), view = new Uint8Array(copy), oldByte = view[0]; eq(oldByte, 123, "actual-tamper-old");
    view[0] = 122;
    const refused = await gate.admit({ticket: v.ticket, context: v.context, portable: copy, snapshot: v.snapshot});
    eq(refused, {kind:"refused", reason:"result-mismatch", admittedResult:false}, "tamper-gate");
    const originalPortable = await pin(v.portable), originalSnapshot = await pin(v.snapshot);
    await verifyBytes(v.portable, p.initialPortable, "tamper-real-original");
    await verifyBytes(v.snapshot, p.initialSnapshot, "tamper-real-snapshot");
    eq(originRead()?.context, current.context, "tamper-origin-current");
    const finalOriginPortable = await receive(b, h, "export", p.initialPortable, phases);
    const final = retire(b, h, phases); owner = null;
    return { id, worker: workerSummary(received, ready, sent), held, gate: refused,
      originalPortable, originalSnapshot, mutatedCopy: {offset:0, oldByte, newByte:view[0], byteLength:copy.byteLength, pin:await pin(copy)},
      finalOriginPortable: finalOriginPortable.witness, finalOrigin: final };
  } finally {
    c?.end(); if (owner) { b.close(owner.handle); b.teardown(); }
  }
}
async function run(request: Request) {
  const bank = await contract() as Bank;
  if (request.kind === "primary") return primary(bank, request.size, request.mode);
  if (request.kind === "echo") return echo(bank, request.size, request.role);
  if (request.kind === "control") return control(bank, request.id);
  throw Error("bulk-request");
}
(window as unknown as { runBulkWorkerResearch: typeof run }).runBulkWorkerResearch = run;
