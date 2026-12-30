// Test-only host adapter over the genuine ordinary ABI5. The production SDK
// never imports this adapter or the concrete binding.
import {
  openSession, SDK_SESSION_CONTRACT, submitBatch,
  type BindingContext, type CommandBatch, type BindingCommandReply,
  type BindingDelivery, type BindingOperation, type ScopedSessionBinding,
} from "../../../packages/sdk/src/index.ts";
import { captureSessionBaseline, subscribeSessionBinding } from "../../../packages/sdk/src/session.ts";
import type {
  ExchangeBinding, ExchangeInitializationOptions, ExchangeInitialization,
  DispatchContext, DocumentHandle, PortableTarget, SnapshotCompletion, TransferStarted, DecodedCompact,
} from "../../../crates/solace-wasm/browser/exchange.d.mts";

const TARGET: PortableTarget = { format: "solace.document", formatVersion: 1, encoding: "utf8-json" };
const MAX_FIXTURE = 1048576;
const dec = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const enc = new TextEncoder();
type Pin = { bytes: number; sha256: string };
type Inputs = { seed: Pin; command: Pin; expected: Pin; compact: Pin; lateDuplicate: Pin };
type Approval = { manifest: { scope: string; abiRevision: number; actualFamilies: string[];
  artifacts: { kind: string; path: string; sizeBytes: number; sha256: string }[] } };
type SourceModel = {
  documentId: string; schema: { id: string; version: number };
  validationProfile: string; segmentationProfile: string;
  rootChildIds: string[]; blocks: unknown[];
};

function check(condition: unknown, label: string): asserts condition {
  if (!condition) throw Error(label);
}
function normalized(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(normalized);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).sort(([a], [b]) =>
    a < b ? -1 : a > b ? 1 : 0).map(([k, x]) => [k, normalized(x)]));
  return value;
}
function same(a: unknown, b: unknown, label: string): void {
  check(JSON.stringify(normalized(a)) === JSON.stringify(normalized(b)), label);
}
function ok<T>(result: { kind: string; value?: T }, label: string): T {
  check(result.kind === "ok" && "value" in result, label);
  return result.value as T;
}
const hex = (raw: Uint8Array) => [...raw].map(x => x.toString(16).padStart(2, "0")).join("");
const sha = async (raw: Uint8Array<ArrayBuffer>) => hex(new Uint8Array(await crypto.subtle.digest("SHA-256", raw)));
const sameBytes = (a: Uint8Array, b: Uint8Array) => a.length === b.length && a.every((v, i) => v === b[i]);

async function fetched(path: string, pin: Pin): Promise<Uint8Array<ArrayBuffer>> {
  check(pin.bytes > 0 && pin.bytes <= MAX_FIXTURE, "fixture-input-bound");
  const response = await fetch(path, { cache: "no-store", credentials: "omit", redirect: "error" });
  check(response.ok && response.body, "fixture-input-fetch");
  const bytes = new Uint8Array(pin.bytes);
  const reader = response.body.getReader();
  let total = 0;
  try {
    for (;;) {
      const part = await reader.read();
      if (part.done) break;
      check(total + part.value.length <= bytes.length, "fixture-input-size");
      bytes.set(part.value, total); total += part.value.length;
    }
  } finally { reader.releaseLock(); }
  check(total === bytes.length && await sha(bytes) === pin.sha256, "fixture-input-digest");
  return bytes;
}
async function initialize(approved: Approval): Promise<ExchangeBinding> {
  const manifest = approved.manifest;
  check(manifest.scope === "wasm007-explicit-exchange-v1" && manifest.abiRevision === 5, "actual-ordinary-profile");
  const row = manifest.artifacts.find(r => r.kind === "js-wrapper");
  check(row && row.path === "solace-bootstrap.mjs", "wrapper-role");
  const code = await fetched("/dist/" + row.path, { bytes: row.sizeBytes, sha256: row.sha256 });
  const blob = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
  try {
    const module = await import(blob) as { initializeExchange(options: ExchangeInitializationOptions): Promise<ExchangeInitialization> };
    check(typeof module.initializeExchange === "function" && !("runSealedParityFixture" in module), "ordinary-families");
    const ready = await module.initializeExchange({ artifactBaseUrl: new URL("/dist/", location.origin).href,
      approvedRecord: approved, requestedFamilies: manifest.actualFamilies.slice() });
    check(ready.kind === "ready", "actual-initialize");
    return ready.binding;
  } finally { URL.revokeObjectURL(blob); }
}
function plainContext(c: DispatchContext) {
  return { stamp: c.stamp, documentId: c.documentId, schemaId: c.schemaId, schemaVersion: c.schemaVersion,
    validationProfile: c.validationProfile, segmentationProfile: c.segmentationProfile,
    baseRevision: c.baseRevision, revision: c.revision };
}
function sameContext(a: DispatchContext, b: DispatchContext, label: string) {
  check(a.lineage === b.lineage, label + "-lineage"); same(plainContext(a), plainContext(b), label);
}

// A test-only bounded writer covers precisely the two authored trace frames.
// It consumes the actual SDK command values, not precomputed command bytes.
class Writer {
  private parts: number[] = [];
  u8(n: number) { check(Number.isInteger(n) && n >= 0 && n <= 255, "wire-u8"); this.parts.push(n); }
  num(n: number, bytes: number) {
    check(Number.isSafeInteger(n) && n >= 0 && BigInt(n) < (1n << BigInt(bytes * 8)), "wire-unsigned");
    this.big(BigInt(n), bytes);
  }
  big(n: bigint, bytes: number) {
    for (let i = 0; i < bytes; i++) { this.u8(Number(n & 255n)); n >>= 8n; }
  }
  i64(n: number) { check(Number.isSafeInteger(n), "wire-i64"); this.big(BigInt.asUintN(64, BigInt(n)), 8); }
  raw(raw: Uint8Array) { for (const byte of raw) this.u8(byte); }
  string(s: string, lengthBytes: number) {
    const bytes = enc.encode(s);
    if (lengthBytes === 2) check(bytes.length > 0 && bytes.length <= 256, "wire-identity-bound");
    this.num(bytes.length, lengthBytes); this.raw(bytes);
  }
  result() { return new Uint8Array(this.parts); }
}
function u64String(w: Writer, value: string) {
  check(/^(?:0|[1-9][0-9]*)$/.test(value) && BigInt(value) < 1n << 64n, "actual-stamp-revision");
  w.big(BigInt(value), 8);
}
function encodeTrace(command: CommandBatch, actual: DispatchContext): Uint8Array<ArrayBuffer> {
  const body = new Writer();
  u64String(body, actual.stamp);
  body.string(command.context.documentId, 2);
  body.string(actual.schemaId, 2); body.num(actual.schemaVersion, 4);
  body.string(actual.validationProfile, 2); body.string(actual.segmentationProfile, 2);
  u64String(body, command.context.revision);
  check(command.history.kind === "command", "trace-history-scope"); body.u8(0);
  check(command.selection.kind === "caret", "trace-selection-scope"); body.u8(1);
  const ep = command.selection.endpoint;
  body.string(ep.blockId, 2);
  body.u8({ "utf8-byte": 0, "utf16-code-unit": 1, "grapheme-ordinal": 2 }[ep.offset.unit]);
  body.i64(ep.offset.position); body.u8(ep.affinity === "after" ? 1 : 0);
  body.num(command.operations.length, 2);
  for (const op of command.operations) {
    const w = new Writer();
    let opcode: number;
    if (op.kind === "insert") {
      opcode = 1;
      w.u8(op.parent.kind === "root" ? 0 : 1);
      if (op.parent.kind === "block") w.string(op.parent.id, 2);
      w.num(op.index, 4); w.string(op.id, 2);
      w.u8(op.block.type === "group" ? 0 : op.block.type === "paragraph" ? 1 : 2);
      w.u8(op.block.type === "heading" ? op.block.level : 0);
      w.string(op.block.type === "group" ? "" : op.block.text, 4);
      const runs = op.block.type === "group" ? [] : op.block.markRuns;
      check(runs.length === 0, "trace-empty-insert-marks");
      w.num(runs.length, 4);
    } else {
      check(op.kind === "replace-text", "trace-operation-scope");
      opcode = 4;
      w.string(op.id, 2); w.i64(op.startByte); w.i64(op.endByte); w.string(op.text, 4);
    }
    const bytes = w.result(); body.u8(opcode); body.num(bytes.length, 4); body.raw(bytes);
  }
  const data = body.result(), frame = new Writer();
  frame.raw(enc.encode("SDP1")); frame.num(1, 2); frame.num(0, 2); frame.num(data.length + 12, 4); frame.raw(data);
  return frame.result();
}

// Literal independent SPS1 fixture reader adapted from the accepted
// ordinary exchange-fixture test. This is a test-only full known-model
// comparison, not a production SDK projection decoder or renderer.
function inspectProjection(raw: Uint8Array<ArrayBuffer>) {
  const v = new DataView(raw.buffer, raw.byteOffset, raw.byteLength); let p = 0;
  const take = (n: number) => { check(n >= 0 && p + n <= raw.length, "sps-extent"); const at = p; p += n; return at; };
  const u8 = () => v.getUint8(take(1)), u16 = () => v.getUint16(take(2), true),
    u32 = () => v.getUint32(take(4), true), u64 = () => v.getBigUint64(take(8), true).toString();
  const str = (n: number) => dec.decode(raw.subarray(take(n), p));
  const id = () => { const n = u16(); check(n > 0 && n <= 256, "sps-id"); return str(n); };
  same([str(4), u16(), u16(), u32()], ["SPS1", 1, 0, raw.length], "sps-frame");
  const stamp = u64(), documentId = id(), schemaId = id(), schemaVersion = u32(),
    validationProfile = id(), segmentationProfile = id(), revision = u64();
  const rootCount = u32(); check(rootCount <= 100000, "sps-roots");
  const rootChildIds = Array.from({ length: rootCount }, id);
  const blockCount = u32(); check(blockCount <= 100000, "sps-block-count");
  const blocks: unknown[] = [];
  for (let i = 0; i < blockCount; i++) {
    const blockId = id(), typeTag = u8(), level = u8(), count = u32();
    check(typeTag <= 2 && count <= 100000, "sps-type-and-child-count");
    const childIds = Array.from({ length: count }, id);
    const row = { blockId, childIds, properties: typeTag === 2 ? { level } : {},
      type: ["group", "paragraph", "heading"][typeTag] };
    const textLength = u32(); check(textLength <= 1048576, "sps-text");
    const text = str(textLength), runCount = u32(); check(runCount <= textLength, "sps-runs");
    const markRuns = [];
    for (let j = 0; j < runCount; j++) {
      const startByte = u32(), endByte = u32(), bits = u8(); check(bits > 0 && bits <= 3, "sps-mark");
      markRuns.push({ startByte, endByte, marks: [...(bits & 1 ? ["bold"] : []), ...(bits & 2 ? ["emphasis"] : [])] });
    }
    if (typeTag === 0) { check(textLength === 0 && runCount === 0 && level === 0, "sps-group"); blocks.push(row); }
    else blocks.push({ ...row, text, markRuns });
  }
  check(p === raw.length, "sps-complete");
  return { stamp, documentId, schemaId, schemaVersion, validationProfile, segmentationProfile, revision, rootChildIds, blocks };
}
function validateProjection(raw: Uint8Array<ArrayBuffer>, expectedBytes: Uint8Array, actual: DispatchContext) {
  const p = inspectProjection(raw), expected = JSON.parse(dec.decode(expectedBytes)) as SourceModel;
  same([p.stamp, p.revision, p.documentId, p.schemaId, p.schemaVersion, p.validationProfile, p.segmentationProfile],
    [actual.stamp, actual.revision, expected.documentId, expected.schema.id, expected.schema.version, expected.validationProfile, expected.segmentationProfile], "snapshot-full-context");
  same(p.rootChildIds, expected.rootChildIds, "snapshot-root-order");
  same(p.blocks, expected.blocks, "snapshot-exact-model");
  return p;
}
function receive(binding: ExchangeBinding, start: TransferStarted, actual: DispatchContext) {
  check(start.kind === "started" && start.context && start.total > 0 && start.total <= MAX_FIXTURE, "actual-transfer");
  sameContext(start.context, actual, "actual-transfer-scope");
  const owned = new Uint8Array(start.total);
  let offset = 0, index = 0;
  while (offset < start.total) {
    const chunk = binding.readChunk(start.transfer, index);
    check(chunk.kind === "chunk" && chunk.index === index && chunk.total === start.total, "actual-chunk");
    const length = Math.min(1048576, start.total - offset);
    check(chunk.bytes.length === length && chunk.end === (offset + length === start.total), "actual-chunk-extent");
    owned.set(chunk.bytes, offset); offset += length; index++;
  }
  const finish = binding.completeTransfer(start.transfer);
  check(finish.kind === "complete" && finish.total === start.total, "actual-transfer-complete");
  sameContext(finish.context, actual, "actual-transfer-complete-context");
  return { owned, completion: finish.completion, chunks: index };
}

const caret = { kind: "caret", endpoint: { blockId: "P1", offset: { unit: "utf8-byte", position: 5 }, affinity: "after" } } as const;
const history = { kind: "command" } as const;
type View = Readonly<{ raw: Uint8Array<ArrayBuffer>; witness: ReturnType<typeof inspectProjection>; completion: SnapshotCompletion; chunks: number; sha256: string }>;
type Event = { marker: string };
export async function runSdkCommands({ approvedRecord, inputs }: { approvedRecord: Approval; inputs: Inputs }) {
  const seed = await fetched("/input/seed", inputs.seed), expected = await fetched("/input/expected", inputs.expected);
  const positiveWire = await fetched("/input/command", inputs.command), negativeWire = await fetched("/input/lateDuplicate", inputs.lateDuplicate);
  const expectedCompact = await fetched("/input/compact", inputs.compact);
  const source = (JSON.parse(dec.decode(seed)) as SourceModel).documentId;
  const binding = await initialize(approvedRecord);
  let handle: DocumentHandle | null = null, current: DispatchContext | null = null;
  let originalLineage: DispatchContext["lineage"] | null = null;
  let sdkLineage = "";
  let invokes = 0, releases = 0, detached = 0, hostNotifications = 0;
  let listener: ((event: BindingDelivery<Event>) => void) | undefined;
  const wireObservations: { bytes: number; sha256: string }[] = [];
  const baselineObservations: { revision: string; bytes: number; sha256: string; chunks: number }[] = [];
  let patchRaw: Uint8Array<ArrayBuffer> | null = null;
  let acceptedTransition: ReturnType<typeof plainContext> | null = null;
  let portFailure = "none", authorityKind = "none";
  const context = (c: DispatchContext): BindingContext => {
    check(c.lineage === originalLineage, "actual-issued-lineage");
    return Object.freeze({ documentId: c.documentId, lineageId: sdkLineage, revision: c.revision });
  };
  const readCurrent = () => {
    check(handle, "handle-required");
    return ok<DispatchContext>(binding.readContext(handle), "actual-read-context");
  };
  const requireCurrent = () => { check(current && handle, "scoped-port-required"); return { current, handle }; };
  const canonical = (c: DispatchContext, want: Uint8Array) => {
    check(handle, "actual-export-handle");
    const result = receive(binding, binding.beginExport(handle, TARGET), c);
    check(result.completion === null && sameBytes(result.owned, want), "canonical-actual-export");
    return result.owned;
  };
  let tornDown = false;
  try {
    same(ok<number>(binding.liveDocumentCount(), "initial-live"), 0, "fresh-instance");
    const factory = {
      contract: SDK_SESSION_CONTRACT, profile: "sdk004-recorded-ordinary-abi5",
      open(request: { documentId: string; kind: string; input: Uint8Array }): ScopedSessionBinding<CommandBatch, BindingCommandReply, View, Event> {
        check(request.kind === "open" && request.documentId === source && sameBytes(request.input, seed), "actual-open-request");
        const opened = binding.openKnownPortable(request.input);
        check(opened.kind === "opened", "real-open");
        handle = opened.handle;
        current = readCurrent(); originalLineage = current.lineage;
        sdkLineage = "actual-issued-stamp:" + current.stamp;
        check(current.stamp === "1" && current.revision === "0", "actual-open-context");
        return {
          identity: context(current),
          async capture() {
            const scoped = requireCurrent();
            const actual = readCurrent(); sameContext(actual, scoped.current, "scope-before-capture");
            const result = receive(binding, binding.beginSnapshot(scoped.handle), actual);
            check(result.completion, "actual-snapshot-completion");
            const witness = validateProjection(result.owned, actual.revision === "0" ? seed : expected, actual);
            return Object.freeze({ context: context(actual),
              value: Object.freeze({ raw: result.owned, witness, completion: result.completion, chunks: result.chunks, sha256: await sha(result.owned) }) });
          },
          async invoke(request: BindingOperation<CommandBatch>): Promise<BindingCommandReply> {
            try {
            const scoped = requireCurrent();
            same(request.context, context(scoped.current), "sdk-held-scope");
            same(request.command.context, request.context, "sdk-command-context");
            const wire = encodeTrace(request.command, scoped.current);
            const want = request.context.revision === "0" ? positiveWire : negativeWire;
            check(sameBytes(wire, want), "typed-encoding-independent-exact-frame");
            wireObservations.push({ bytes: wire.length, sha256: await sha(wire) });
            invokes++;
            const raw = binding.dispatch(scoped.handle, scoped.current.lineage, wire);
            authorityKind = raw.kind;
            const before = scoped.current;
            current = readCurrent();
            if (raw.kind === "refused") {
              sameContext(current, before, "actual-rejected-context");
              return { kind: "rejected", context: context(current), baseRevision: request.context.revision,
                diagnostic: raw.diagnostic };
            }
            check(raw.kind === "accepted" && raw.projection === "compact", "real-accepted-compact");
            check(raw.context.lineage === before.lineage && raw.context.baseRevision === request.context.revision, "actual-accepted-base");
            const patch = ok<DecodedCompact<DispatchContext>>(binding.readPatch(raw), "actual-compact-read");
            check(patch.kind === "changed" && patch.context === raw.context, "actual-issued-compact");
            patchRaw = new Uint8Array(ok<Uint8Array>(binding.readPatchBytes(raw), "actual-owned-compact-bytes"));
            check(sameBytes(patchRaw, expectedCompact), "actual-independent-compact-digest");
            // A genuine transition has the old base; an independent
            // current-context read has current-as-base. Compare the exact
            // stable scope and successor without conflating those roles.
            const currentFields = plainContext(current);
            const transitionFields = plainContext(raw.context);
            check(current.lineage === raw.context.lineage && currentFields.baseRevision === currentFields.revision,
              "actual-current-context-scope");
            same(currentFields, { ...transitionFields, baseRevision: transitionFields.revision }, "actual-committed-context");
            acceptedTransition = transitionFields;
            const result: BindingCommandReply = { kind: "changed", context: context(raw.context), baseRevision: raw.context.baseRevision,
              changes: { records: patch.records, affectedIds: patch.affectedIds, rootListChanged: patch.rootListChanged, selection: patch.selection } };
            // Test-only result notification, not a native browser observer.
            hostNotifications++;
            listener?.({ context: result.context, value: { marker: "actual-binding-result" } });
            return result;
            } catch (error) {
              portFailure = error instanceof Error && /^[a-z0-9-]+$/.test(error.message) ? error.message : "port-error";
              throw error;
            }
          },
          subscribe(deliver) { listener = deliver; return () => { detached++; listener = undefined; }; },
          release() {
            const scoped = requireCurrent(); releases++;
            same(binding.close(scoped.handle), { kind: "closed" }, "actual-sdk-close");
          },
        };
      },
    };
    const session = await openSession(factory, { kind: "open", documentId: source, input: seed });
    const install = (capture: { context: BindingContext; value: View }) => {
      const scoped = requireCurrent();
      // Exact known fixture already independently matched by the actual full
      // snapshot reader. Adopt only now, on successful explicit staging.
      same(capture.context, context(scoped.current), "capture-held-context");
      const adopted = ok<DispatchContext>(binding.adoptSnapshot(scoped.handle, capture.value.completion), "actual-explicit-baseline-adopt");
      sameContext(adopted, scoped.current, "actual-adopted-scope");
      current = adopted;
      baselineObservations.push({ revision: capture.context.revision, bytes: capture.value.raw.length,
        sha256: capture.value.sha256, chunks: capture.value.chunks });
      return true;
    };
    const initial = await captureSessionBaseline(session, install);
    const initialContext = readCurrent(); same(initial.revision, "0", "initial-sdk-baseline");
    canonical(initialContext, seed);
    const sdkNotifications: Event[] = [];
    subscribeSessionBinding(session, row => sdkNotifications.push(row.value));
    const positive: CommandBatch = { context: initial, history, selection: caret, operations: [
      { kind: "insert", parent: { kind: "block", id: "G1" }, index: 1, id: "G3", block: { type: "group" } },
      { kind: "insert", parent: { kind: "block", id: "G3" }, index: 0, id: "P3", block: { type: "paragraph", text: "solar ink", markRuns: [] } },
    ] };
    const result = await submitBatch(session, positive);
    check(result.kind === "changed", "sdk-real-changed:" + result.kind + ":" + authorityKind + ":" + portFailure + ":" + invokes);
    same([result.context.revision, invokes, session.state, session.lastAdmittedContext?.revision, sdkNotifications.length],
      ["1", 1, "open-needs-snapshot", "0", 0], "sdk-authoritative-result-not-projection");
    const afterPositive = readCurrent();
    const afterBytes = canonical(afterPositive, expected);
    const next = await captureSessionBaseline(session, install);
    same(next.revision, "1", "sdk-explicit-b-baseline");
    const stale = await submitBatch(session, positive);
    same(stale, { kind: "host-refused", reason: "wrong-revision" }, "actual-sdk-stale-refusal");
    const afterStaleCalls = invokes;
    same(afterStaleCalls, 1, "stale-zero-binding-call");
    sameContext(readCurrent(), afterPositive, "stale-actual-context");
    const staleBytes = canonical(readCurrent(), expected);
    const invalid: CommandBatch = { context: next, history, selection: caret, operations: [
      { kind: "replace-text", id: "P3", startByte: 0, endByte: 5, text: "lunar" },
      { kind: "insert", parent: { kind: "block", id: "G1" }, index: 1, id: "P2", block: { type: "paragraph", text: "keep", markRuns: [] } },
    ] };
    const rejected = await submitBatch(session, invalid);
    check(rejected.kind === "rejected", "actual-core-rejected");
    same(rejected.diagnostic, { code: "dispatch-rejected", phase: "core", class: "invalid-target",
      reason: "duplicate-block-id", profile: "core-validation-v1", operationIndex: 1 }, "actual-structured-refusal");
    same([invokes, session.state, session.lastAdmittedContext?.revision, sdkNotifications.length], [2, "ready", "1", 0],
      "sdk-rejection-no-projection-notification");
    const afterReject = readCurrent();
    sameContext(afterReject, afterPositive, "rejection-actual-context");
    const rejectBytes = canonical(afterReject, expected);
    check(patchRaw, "actual-compact-required");
    const closed = session.dispose();
    check(session.dispose() === closed, "sdk-double-dispose");
    await closed;
    same([releases, detached, ok<number>(binding.liveDocumentCount(), "actual-live-after-close")], [1, 1, 0], "actual-close-once");
    check(binding.teardown().kind === "closed", "actual-teardown"); tornDown = true;
    return {
      initial: plainContext(initialContext), acceptedTransition, afterPositive: plainContext(afterPositive), afterReject: plainContext(afterReject),
      baselineObservations, wireObservations, compact: result.changes, patchHex: hex(patchRaw),
      resultKind: result.kind, stale, rejected, afterStaleCalls, invokes, releases, detached,
      hostNotifications, sdkNotificationCount: sdkNotifications.length, editedHex: hex(afterBytes),
      staleHex: hex(staleBytes), rejectedHex: hex(rejectBytes), liveAfterClose: 0,
      browserAuthoritativeHistory: "Not exposed", projectionInstalledBySdk: false,
    };
  } finally {
    if (!tornDown) binding.teardown();
  }
}
