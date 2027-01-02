// Deliberately one dedicated module Worker per finite job/echo. All actual
// registry, transfer, completion and handle tokens stay in this realm.
import { type BulkTicket, validTicket } from "./bulk-worker-gate";
import { check, eq, contract, row, expectedJob, initialize, upload, finishJob, live, type Size } from "./bulk-worker-common";

type Mode = "normal" | "hold-result" | "hold-preview";
type Request =
  | { kind: "init" }
  | { kind: "echo"; bytes: ArrayBuffer }
  | { kind: "job"; size: Size; mode: Mode; ticket: BulkTicket; bytes: ArrayBuffer }
  | { kind: "release" } | { kind: "cancel" };
const realm = globalThis as unknown as {
  postMessage(value: unknown, transfers?: ArrayBuffer[]): void;
  onmessage: ((event: MessageEvent<Request>) => void) | null;
};
const send = (kind: string, body: object = {}, transfers?: ArrayBuffer[]) => realm.postMessage({ kind, ...body }, transfers);
let phase: "fresh" | "initializing" | "ready" | "processing" | "hold-preview" | "hold-result" | "done" = "fresh";
let owner: Awaited<ReturnType<typeof initialize>> | null = null;
let bank: Awaited<ReturnType<typeof contract>> | null = null;
let pending: Awaited<ReturnType<typeof upload>> | null = null;
let held: { result: Awaited<ReturnType<typeof finishJob>>; ticket: BulkTicket } | null = null;
function transferResult() {
  check(held && phase === "hold-result", "held-result");
  const { result, ticket } = held;
  const { portable, snapshot, context, witness, timings } = result;
  held = null; phase = "done";
  const t = performance.now();
  send("result", { ticket, context, witness, timings, portable, snapshot }, [portable, snapshot]);
  send("detached", { portableByteLength: portable.byteLength, snapshotByteLength: snapshot.byteLength,
    sendMs: performance.now() - t });
}
async function onRequest(m: Request) {
  check(m && typeof m === "object", "worker-message");
  if (m.kind === "echo") {
    check(phase === "fresh" && m.bytes instanceof ArrayBuffer && m.bytes.byteLength > 0 && m.bytes.byteLength <= 2097152, "echo");
    phase = "done";
    const bytes = m.bytes;
    send("echo", { bytes }, [bytes]);
    send("echo-detached", { byteLength: bytes.byteLength, initializedBinding: owner !== null });
    return;
  }
  if (m.kind === "init") {
    check(phase === "fresh", "worker-init-phase"); phase = "initializing";
    bank = await contract(); owner = await initialize(); phase = "ready";
    send("ready", { startup: owner.startup, origin: location.origin, dedicated: typeof document === "undefined" });
    return;
  }
  if (m.kind === "job") {
    check(phase === "ready" && owner && bank && validTicket(m.ticket) &&
      (m.mode === "normal" || m.mode === "hold-result" || m.mode === "hold-preview") &&
      m.bytes instanceof ArrayBuffer, "worker-job-phase");
    phase = "processing";
    const p = row(bank, m.size), phases = {}, start = performance.now();
    pending = await upload(owner.binding, m.bytes, p, phases);
    if (m.mode === "hold-preview") {
      phase = "hold-preview";
      eq(pending.preview, expectedJob(bank, m.size).preview, "held-preview-expected");
      send("preview-ready", { preview: pending.preview, beginImport: pending.beginImport, uploadChunks: pending.uploadChunks,
        live: live(owner.binding) });
      return;
    }
    const result = await finishJob(owner.binding, pending, p, expectedJob(bank, m.size), owner.startup, phases, start);
    pending = null; owner = null;
    held = { result, ticket: m.ticket }; phase = "hold-result";
    if (m.mode === "hold-result") {
      send("result-ready", { context: result.context, witness: result.witness,
        outputExtents: [result.portable.byteLength, result.snapshot.byteLength] });
    } else transferResult();
    return;
  }
  if (m.kind === "release") { transferResult(); return; }
  if (m.kind === "cancel") {
    check(phase === "hold-preview" && pending && owner, "worker-cancel-phase");
    const b = owner.binding;
    const before = live(b), cancel = b.cancelTransfer(pending.pending), attemptAccept = b.acceptImport(pending.pending);
    check(attemptAccept.kind === "refused" && attemptAccept.diagnostic.code === "invalid-transfer", "cancel-invalid-transfer");
    const after = live(b), teardown = b.teardown(), afterTeardown = live(b);
    eq(before, { kind: "ok", value: 0 }, "cancel-before"); eq(after, before, "cancel-after");
    eq(cancel, { kind: "canceled" }, "cancel"); eq(teardown, { kind: "closed" }, "cancel-teardown");
    eq(afterTeardown, before, "cancel-teardown-live");
    owner = null; pending = null; phase = "done";
    send("canceled", { before, cancel, attemptAccept, after, teardown, afterTeardown });
    return;
  }
  throw Error("bulk-worker-unknown-message");
}
realm.onmessage = event => {
  void onRequest(event.data).catch(error => {
    phase = "done";
    if (owner) owner.binding.teardown();
    owner = null; pending = null; held = null;
    send("failure", { reason: error instanceof Error ? error.message : "unknown-worker-error" });
  });
};
