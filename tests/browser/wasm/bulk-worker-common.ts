// Shared test-only procedure. Both realms call the same real, admitted ABI5
// wrapper. Only scalar witnesses and owned byte buffers may cross realms.
import type {
  CompactContext, DispatchContext, DocumentHandle, ExchangeBinding, ExchangeInitialization,
  ExchangeInitializationOptions, ExchangeTransfer, PreviewAssessment, SnapshotCompletion, TransferStarted,
} from "../../../crates/solace-wasm/browser/exchange.d.mts";
import { type BulkContext, type Pin, pin, samePin } from "./bulk-worker-gate";

export type Size = 1000 | 10000;
type ChunkPin = Pin & { offset: number };
export type BodyPin = Pin & { chunks: ChunkPin[] };
export type CorpusRow = {
  size: Size; initialPortable: BodyPin; initialSnapshot: BodyPin; editedPortable: BodyPin; editedSnapshot: BodyPin;
  command: Pin & { hex: string }; response: Pin & { hex: string };
};
type Approved = { manifest: { actualFamilies: string[]; artifacts: { kind: string; path: string; sizeBytes: number; sha256: string }[] } };
export type Contract = {
  historicalCorpus: { fixtures: CorpusRow[] };
  expectedPrimary: { size: Size; perJob: Record<string, unknown> }[];
};
const MAX_CHUNK = 1048576;
const MAX_BODY = 2 * MAX_CHUNK;
export const target = { format: "solace.document", formatVersion: 1, encoding: "utf8-json" } as const;
export function check(condition: unknown, label: string): asserts condition { if (!condition) throw Error("bulk-" + label); }
const normal = (v: unknown): unknown => Array.isArray(v) ? v.map(normal) : v !== null && typeof v === "object" ?
  Object.fromEntries(Object.entries(v).sort(([a], [b]) => a.localeCompare(b)).map(([k, x]) => [k, normal(x)])) : v;
export function eq(a: unknown, b: unknown, label: string) { check(JSON.stringify(normal(a)) === JSON.stringify(normal(b)), label); }
export function context(c: CompactContext): BulkContext {
  return { stamp: c.stamp, baseRevision: c.baseRevision, revision: c.revision, documentId: c.documentId,
    schemaId: c.schemaId, schemaVersion: c.schemaVersion, validationProfile: c.validationProfile, segmentationProfile: c.segmentationProfile };
}
export function previewSummary(s: PreviewAssessment) {
  return { outcome: s.outcome, coverage: s.coverage, sourceByteLength: s.sourceByteLength, digestStatus: s.digestStatus,
    findingCount: s.findingCount, hostAdmission: s.hostAdmission, diagnostic: s.diagnostic, reportLimit: s.reportLimit };
}
export function row(bank: Contract, size: Size) {
  check(size === 1000 || size === 10000, "size");
  const r = bank.historicalCorpus.fixtures.find(x => x.size === size);
  check(r, "corpus-row"); return r;
}
export function expectedJob(bank: Contract, size: Size) {
  const r = bank.expectedPrimary.find(x => x.size === size);
  check(r, "expected-row"); return r.perJob;
}
export function ok<T>(v: {kind: "ok"; value: T} | {kind: string}, label: string): T {
  check(v.kind === "ok" && "value" in v, label); return v.value;
}
export const live = (b: ExchangeBinding) => {
  const v = b.liveDocumentCount(); check(v.kind === "ok", "live"); return v;
};
export function started(v: TransferStarted, label: string) { check(v.kind === "started", label); return v; }
export function measure<T>(timings: Record<string, number>, name: string, fn: () => T): T {
  const t = performance.now(), result = fn();
  timings[name] = (timings[name] ?? 0) + performance.now() - t; return result;
}
export async function timed<T>(timings: Record<string, number>, name: string, fn: () => Promise<T>): Promise<T> {
  const t = performance.now(), result = await fn();
  timings[name] = (timings[name] ?? 0) + performance.now() - t; return result;
}
export async function boundedFetch(path: string, max: number): Promise<ArrayBuffer> {
  const u = new URL(path, location.origin);
  check(u.origin === location.origin && Number.isSafeInteger(max) && max > 0 && max <= 134217728, "local-fetch");
  const response = await fetch(u, { cache: "no-store", redirect: "error" });
  check(response.ok && response.body, "fetch");
  const reader = response.body.getReader(), pieces: Uint8Array[] = [];
  let n = 0;
  try {
    for (;;) {
      const next = await reader.read(); if (next.done) break;
      n += next.value.byteLength; check(n <= max, "fetch-extent");
      pieces.push(next.value);
    }
  } finally { reader.releaseLock(); }
  const all = new Uint8Array(n); let i = 0;
  for (const p of pieces) { all.set(p, i); i += p.byteLength; }
  return all.buffer;
}
const decode = (b: ArrayBuffer) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(b));
export async function contract(): Promise<Contract> { return decode(await boundedFetch("/contract.json", 43270)); }
export async function verifyBytes(raw: ArrayBuffer, expected: Pin, label: string) {
  check(raw.byteLength === expected.bytes && samePin(await pin(raw), expected), label);
}
export async function inputFile(name: string, expected: Pin) {
  check(/^(?:portable-rich-(?:1000|10000)\.json|snapshot-initial-rich-(?:1000|10000)\.bin|edit-rich-1000\.bin)$/.test(name), "corpus-role");
  const raw = await boundedFetch("/corpus/" + name, expected.bytes);
  await verifyBytes(raw, expected, "corpus-bytes"); return raw;
}

export async function initialize() {
  const timings: Record<string, number> = {};
  const allStart = performance.now();
  const approved: Approved = decode(await boundedFetch("/approved.json", 524288));
  const items = approved.manifest.artifacts.filter(v => v.kind === "js-wrapper");
  const item = items[0];
  check(items.length === 1 && item !== undefined && item.path === "solace-bootstrap.mjs", "wrapper-role");
  const base = new URL("/dist/", location.origin).href;
  const wrapper = await timed(timings, "wrapperFetchVerifyMs", async () => {
    const bytes = await boundedFetch("/dist/" + item.path, item.sizeBytes);
    await verifyBytes(bytes, {bytes: item.sizeBytes, sha256: item.sha256}, "wrapper-bytes"); return bytes;
  });
  const mod = await timed(timings, "wrapperImportMs", async () => {
    const url = URL.createObjectURL(new Blob([wrapper], { type: "text/javascript" }));
    try {
      return await import(url) as { initializeExchange(options: ExchangeInitializationOptions): Promise<ExchangeInitialization> };
    } finally { URL.revokeObjectURL(url); }
  });
  const init = await timed(timings, "initializeExchangeMs", () => mod.initializeExchange({
    artifactBaseUrl: base, approvedRecord: approved, requestedFamilies: approved.manifest.actualFamilies.slice(),
  }));
  check(init.kind === "ready", "initialize-exchange");
  const initialLive = live(init.binding);
  eq(initialLive, { kind: "ok", value: 0 }, "fresh-live");
  return { binding: init.binding, startup: { ...timings, totalMs: performance.now() - allStart, initialLive } };
}
export async function upload(binding: ExchangeBinding, source: ArrayBuffer, p: CorpusRow, timings: Record<string, number>) {
  check(source.byteLength > 0 && source.byteLength <= MAX_BODY, "input-extent");
  await timed(timings, "verifyInputMs", () => verifyBytes(source, p.initialPortable, "input-pin"));
  const start = measure(timings, "beginImportMs", () => started(binding.beginImport(target, source.byteLength), "begin-import"));
  eq(start.total, source.byteLength, "import-total"); eq(start.context, null, "import-context");
  const uploadChunks = [];
  for (let at = 0, i = 0; at < source.byteLength; i++) {
    const bytes = source.slice(at, at + MAX_CHUNK);
    const h = await timed(timings, "verifyInputMs", () => pin(bytes));
    eq({ offset: at, ...h }, p.initialPortable.chunks[i], "input-chunk-pin");
    const value = measure(timings, "uploadNativeMs", () => binding.pushImportChunk(start.transfer, i, new Uint8Array(bytes)));
    uploadChunks.push({ index: i, offset: at, ...h, expectedReply: value });
    at += bytes.byteLength;
    eq(value, { kind: "ok", value: {received: at, total: source.byteLength, end: at === source.byteLength} }, "import-chunk");
  }
  const preview = measure(timings, "previewMs", () => binding.previewImport(start.transfer));
  check(preview.kind === "previewed" && preview.pending !== null && preview.pending === start.transfer, "preview-pending");
  const liveHandleCount = live(binding).value; eq(liveHandleCount, 0, "preview-live");
  return { pending: preview.pending, beginImport: { kind: start.kind, total: start.total, context: start.context }, uploadChunks,
    preview: { kind: preview.kind, summary: previewSummary(preview.summary), pending: "opaque-known-pending-token", liveHandleCount } };
}
export function accept(binding: ExchangeBinding, pending: ExchangeTransfer, timings: Record<string, number>) {
  const opened = measure(timings, "acceptMs", () => binding.acceptImport(pending));
  check(opened.kind === "opened", "accept");
  const read = binding.readContext(opened.handle);
  check(read.kind === "ok" && typeof read.value.lineage === "object" && read.value.lineage !== null, "accept-context");
  const liveHandleCount = live(binding).value; eq(liveHandleCount, 1, "accept-live");
  return { handle: opened.handle, actual: read.value,
    witness: { kind: opened.kind, handle: "opaque-local-only", liveHandleCount, context: context(read.value) } };
}
export async function receive(binding: ExchangeBinding, handle: DocumentHandle, mode: "export" | "snapshot", expected: BodyPin, timings: Record<string, number>) {
  const s = measure(timings, mode + "BeginMs", () => started(mode === "export" ? binding.beginExport(handle, target) : binding.beginSnapshot(handle), mode + "-begin"));
  check(s.context !== null && s.total === expected.bytes && s.total > 0 && s.total <= MAX_BODY, mode + "-extent");
  const begin = { kind: s.kind, total: s.total, context: context(s.context) }, out = new Uint8Array(s.total);
  const chunks = [];
  for (let at = 0, i = 0; at < s.total; i++) {
    const c = measure(timings, mode + "ReadMs", () => binding.readChunk(s.transfer, i));
    check(c.kind === "chunk" && c.index === i && c.total === s.total, mode + "-chunk");
    const n = Math.min(MAX_CHUNK, s.total - at);
    check(c.bytes.byteLength === n && c.end === (at + n === s.total), mode + "-chunk-shape");
    const owned = Uint8Array.from(c.bytes); out.set(owned, at);
    const h = await timed(timings, "verifyOutputMs", () => pin(owned.buffer));
    eq({ offset: at, ...h }, expected.chunks[i], mode + "-chunk-pin");
    chunks.push({ kind: c.kind, index: c.index, total: c.total, end: c.end, offset: at, byteLength: n, sha256: h.sha256 });
    at += n;
  }
  const complete = measure(timings, mode + "CompleteMs", () => binding.completeTransfer(s.transfer));
  check(complete.kind === "complete" && complete.total === s.total, mode + "-complete");
  eq(context(complete.context), begin.context, mode + "-same-context");
  check(mode === "export" ? complete.completion === null : complete.completion !== null, mode + "-completion");
  const actual = await timed(timings, "verifyOutputMs", () => pin(out.buffer));
  check(samePin(actual, expected), mode + "-pin");
  return { bytes: out.buffer, completion: complete.completion as SnapshotCompletion | null,
    witness: { begin, chunks, complete: { kind: complete.kind, total: complete.total, context: context(complete.context),
      completion: complete.completion === null ? null : "opaque-fresh-completion-token" }, assembled: actual } };
}
export function retire(binding: ExchangeBinding, handle: DocumentHandle, timings: Record<string, number>) {
  const close = measure(timings, "closeMs", () => binding.close(handle)); eq(close, { kind: "closed" }, "close");
  const liveAfterClose = live(binding); eq(liveAfterClose, {kind: "ok", value: 0}, "close-live");
  const teardown = measure(timings, "teardownMs", () => binding.teardown()); eq(teardown, {kind: "closed"}, "teardown");
  const liveAfterTeardown = live(binding); eq(liveAfterTeardown, {kind: "ok", value: 0}, "teardown-live");
  return { close, liveAfterClose, teardown, liveAfterTeardown };
}
export async function finishJob(binding: ExchangeBinding, uploaded: Awaited<ReturnType<typeof upload>>, p: CorpusRow,
    expected: Record<string, unknown>, startup: unknown, timings: Record<string, number>, processingStart: number) {
  const opened = accept(binding, uploaded.pending, timings);
  try {
    const exported = await receive(binding, opened.handle, "export", p.initialPortable, timings);
    const snapshot = await receive(binding, opened.handle, "snapshot", p.initialSnapshot, timings);
    const retired = retire(binding, opened.handle, timings);
    const witness = { freshBindingInitialLive0: true, initialContext: context(opened.actual), portableTarget: target,
      beginImport: uploaded.beginImport, uploadChunks: uploaded.uploadChunks, preview: uploaded.preview, accept: opened.witness,
      export: exported.witness, snapshot: snapshot.witness, ...retired };
    // The bank also contains one explanatory authority note; not an observed field.
    const { captureRecordAuthority: _note, ...literal } = expected;
    eq(witness, literal, "primary-expected");
    return { portable: exported.bytes, snapshot: snapshot.bytes, context: context(opened.actual), witness,
      timings: { startup, phases: timings, processingTotalMs: performance.now() - processingStart } };
  } finally {
    // Genuine owner errors abort the attempt; retire if the normal close path
    // was not reached. The outer browser context also always closes.
    if (binding.liveDocumentCount().kind === "ok" && live(binding).value !== 0) {
      binding.close(opened.handle); binding.teardown();
    }
  }
}
export async function directJob(bank: Contract, size: Size, source: ArrayBuffer) {
  const { binding, startup } = await initialize();
  const phases = {}, start = performance.now();
  try {
    return await finishJob(binding, await upload(binding, source, row(bank, size), phases), row(bank, size),
      expectedJob(bank, size), startup, phases, start);
  } catch (error) { binding.teardown(); throw error; }
}
