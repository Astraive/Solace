// The only engine import is the installed local package's public root.
import { initializeExchange } from "solace-wasm-local-fixture";

const CHUNK = 1048576;
const TARGET = { format: "solace.document", formatVersion: 1, encoding: "utf8-json" };
const check = (condition, code) => { if (!condition) throw Error(code); };
const canonical = value => JSON.stringify(value, (_, x) =>
  x && typeof x === "object" && !Array.isArray(x) ? Object.fromEntries(Object.keys(x).sort().map(k => [k, x[k]])) : x);
const equal = (a, b, code) => check(canonical(a) === canonical(b), code);
const hex = raw => Array.from(raw, x => x.toString(16).padStart(2, "0")).join("");
const sha = async raw => hex(new Uint8Array(await crypto.subtle.digest("SHA-256", raw)));
const witness = async raw => ({ bytes: raw.byteLength, sha256: await sha(raw) });
const ok = (result, code) => { check(result.kind === "ok", code); return result.value; };
const plainContext = c => Object.fromEntries(Object.entries(c).filter(([k]) => k !== "lineage"));

async function exact(raw, pin, code) {
  check(raw instanceof Uint8Array && raw.byteLength === pin.bytes, code + "-extent");
  equal(await witness(raw), { bytes: pin.bytes, sha256: pin.sha256 }, code + "-digest");
}
async function loadInput(path, pin) {
  const response = await fetch(path, { cache: "no-store", redirect: "error" });
  check(response.ok && response.body, "fixture-fetch");
  const reader = response.body.getReader(), chunks = [];
  let length = 0;
  try {
    while (true) {
      const part = await reader.read();
      if (part.done) break;
      length += part.value.byteLength;
      if (length > pin.bytes) { await reader.cancel(); throw Error("fixture-extent"); }
      chunks.push(part.value);
    }
  } finally { reader.releaseLock(); }
  check(length === pin.bytes, "fixture-extent");
  const raw = new Uint8Array(length);
  let at = 0;
  for (const chunk of chunks) { raw.set(chunk, at); at += chunk.length; }
  await exact(raw, pin, "fixture");
  return raw;
}
function context(c, pin, rev, lineage) {
  check(c && typeof c.lineage === "object" && c.lineage !== null &&
    (lineage === undefined || lineage === c.lineage) &&
    c.stamp === String(pin.stamp) && c.revision === String(rev) && c.baseRevision === String(rev) &&
    c.documentId === pin.documentId && c.schemaId === "solace.review-core" && c.schemaVersion === 1 &&
    c.validationProfile === "core-validation-v1" && c.segmentationProfile === "uax29-17.0.0-default-egc", "context");
  return c;
}
async function capture(binding, handle, current, kind, expected, pin, rev) {
  const start = kind === "snapshot" ? binding.beginSnapshot(handle) : binding.beginExport(handle, TARGET);
  check(start.kind === "started" && start.total === expected.bytes, "transfer-start");
  context(start.context, pin, rev, current.lineage);
  const raw = new Uint8Array(start.total), chunks = [];
  let offset = 0;
  for (let index = 0; offset < start.total; index++) {
    const part = binding.readChunk(start.transfer, index), oracle = expected.chunks[index];
    check(part.kind === "chunk" && part.index === index && part.total === start.total &&
      oracle && oracle.offset === offset && part.bytes instanceof Uint8Array &&
      part.bytes.byteLength === Math.min(CHUNK, start.total - offset), "chunk-order");
    await exact(part.bytes, oracle, "chunk");
    raw.set(part.bytes, offset);
    chunks.push({ offset, ...await witness(part.bytes) });
    offset += part.bytes.byteLength;
    check(part.end === (offset === start.total), "chunk-end");
  }
  const complete = binding.completeTransfer(start.transfer);
  check(complete.kind === "complete" && complete.total === start.total, "transfer-complete");
  context(complete.context, pin, rev, current.lineage);
  equal(chunks, expected.chunks, "transfer-chunks");
  await exact(raw, expected, "transfer-body");
  let adoption = null;
  if (kind === "snapshot") {
    check(complete.completion !== null, "missing-completion");
    // Explicit caller acknowledgement only after complete verified bytes.
    adoption = plainContext(context(ok(binding.adoptSnapshot(handle, complete.completion), "snapshot-adopt"),
      pin, rev, current.lineage));
  } else check(complete.completion === null, "export-adoption");
  return { ...await witness(raw), chunks, context: plainContext(complete.context), adoption };
}

window.runPackagedConsumer = async ({ approved, reference, mode }) => {
  const pin = reference.fixture;
  const base = new URL("/installed/dist/", location.origin).href;
  // The approval comes separately from the reviewed actual producer; never
  // infer approval from the package manifest or from a failed alternative.
  const initial = await initializeExchange({ artifactBaseUrl: base, approvedRecord: approved,
    requestedFamilies: approved.manifest.actualFamilies.slice() });
  if (mode !== "positive") {
    const expected = reference.expectedNegative[mode];
    check(expected && initial.kind === "refused" && !("binding" in initial), "negative-ready");
    equal(initial, expected.outcome, "negative-code");
    return { outcome: initial, liveBinding: false, initializerCalls: 1 };
  }
  check(initial.kind === "ready" && initial.binding, "installed-initialization");
  const b = initial.binding;
  let h = null, tornDown = false;
  try {
    const liveBeforeOpen = ok(b.liveDocumentCount(), "initial-count");
    check(liveBeforeOpen === 0, "initial-count");
    const source = await loadInput("/fixture/portable", pin.initialPortable);
    const command = await loadInput("/fixture/command", pin.command);
    equal(hex(command), pin.command.hex, "command-literal");
    const opened = b.openKnownPortable(source);
    check(opened.kind === "opened", "installed-open");
    h = opened.handle;
    const liveAfterOpen = ok(b.liveDocumentCount(), "open-count");
    check(liveAfterOpen === 1, "open-count");
    const c = context(ok(b.readContext(h), "initial-context"), pin, 0);
    check(ok(b.readText(h, pin.edit.blockId), "initial-text") === pin.edit.expectedText.slice(0, -1), "initial-text");
    const beforeSnapshot = await capture(b, h, c, "snapshot", pin.initialSnapshot, pin, 0);
    const beforeExport = await capture(b, h, c, "export", pin.initialPortable, pin, 0);
    const changed = b.dispatch(h, c.lineage, command);
    check(changed.kind === "accepted" && changed.projection === "compact" && changed.context.lineage === c.lineage &&
      changed.context.stamp === String(pin.stamp) && changed.context.baseRevision === "0" &&
      changed.context.revision === "1", "installed-edit");
    const body = ok(b.readPatchBytes(changed), "patch-bytes");
    await exact(body, pin.response, "patch-response");
    equal(hex(body), pin.response.hex, "patch-literal");
    const patch = ok(b.readPatch(changed), "patch-read");
    check(patch.kind === "changed" && patch.context === changed.context && patch.rootListChanged === false &&
      patch.records.length === 1 && patch.selection.kind === "mapped-caret", "patch-shape");
    equal(patch.affectedIds, [pin.edit.blockId], "patch-affected");
    equal(patch.selection.endpoint, { blockId: pin.edit.blockId, ...pin.edit.selection }, "patch-selection");
    equal(patch.records[0], { kind: "TextSplice", id: pin.edit.blockId, startByte: pin.edit.sourceByteOffset,
      endByte: pin.edit.sourceByteOffset, insertedText: pin.edit.insertText, markAdjustments: [] }, "patch-record");
    const current = context(ok(b.readContext(h), "current-context"), pin, 1, c.lineage);
    check(ok(b.readText(h, pin.edit.blockId), "edited-text") === pin.edit.expectedText, "edited-text");
    const afterSnapshot = await capture(b, h, current, "snapshot", pin.editedSnapshot, pin, 1);
    const afterExport = await capture(b, h, current, "export", pin.editedPortable, pin, 1);
    check(b.close(h).kind === "closed", "handle-close"); h = null;
    const liveAfterClose = ok(b.liveDocumentCount(), "close-count");
    check(liveAfterClose === 0 && b.teardown().kind === "closed", "binding-teardown");
    tornDown = true;
    const liveAfterTeardown = ok(b.liveDocumentCount(), "teardown-count");
    check(liveAfterTeardown === 0, "teardown-count");
    return { initializerCalls: 1, liveBeforeOpen, liveAfterOpen, liveAfterClose, liveAfterTeardown,
      portableInput: await witness(source), command: await witness(command),
      beforeSnapshot, beforeExport, afterSnapshot, afterExport, initialContext: plainContext(c),
      currentContext: plainContext(current), patch: { raw: { ...await witness(body), hex: hex(body) },
        records: patch.records, selection: patch.selection, affectedIds: patch.affectedIds, rootListChanged: false } };
  } finally {
    if (h) b.close(h);
    if (!tornDown) b.teardown();
  }
};
