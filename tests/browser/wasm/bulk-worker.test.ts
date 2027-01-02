// WASM-017: pure test-only host admission gate. Synthetic opaque owner/lineage
// references and small literal byte witnesses are not native engine output.
// Real ABI5 direct/worker lifecycle is separately measured by the browser harness.
import { expect, test } from "bun:test";
import {
  BulkWorkerGate,
  type BulkContext,
  type BulkExpected,
  type BulkOrigin,
  type BulkTicket,
} from "./bulk-worker-gate";

const context: BulkContext = {
  stamp: "1",
  baseRevision: "0",
  revision: "0",
  documentId: "doc-bench-rich-1000",
  schemaId: "solace.review-core",
  schemaVersion: 1,
  validationProfile: "core-validation-v1",
  segmentationProfile: "uax29-17.0.0-default-egc",
};
// Independent standard SHA-256 literals for ASCII "abc" / "hello". These
// deliberately tiny pure gate inputs make no portable/SPS1 model claim.
const expected: BulkExpected = {
  context,
  portable: {
    bytes: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  },
  snapshot: {
    bytes: 5,
    sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
  },
};
const encoded = (text: string): ArrayBuffer => Uint8Array.from(
  new TextEncoder().encode(text),
).buffer;
function result(ticket: BulkTicket) {
  return {
    ticket: { ...ticket },
    context: { ...context },
    portable: encoded("abc"),
    snapshot: encoded("hello"),
  };
}
function setup() {
  let origin: BulkOrigin = { owner: {}, lineage: {}, context: { ...context } };
  const gate = new BulkWorkerGate(() => origin);
  const issue = gate.issue(expected);
  if (issue.kind !== "started") throw new Error("expected one active job");
  return {
    gate,
    ticket: issue.ticket,
    current: () => origin,
    replace: (next: BulkOrigin) => { origin = next; },
  };
}
type RefusalReason = Extract<Awaited<ReturnType<BulkWorkerGate["admit"]>>, { kind: "refused" }>["reason"];
const refused = (reason: RefusalReason) => ({ kind: "refused", reason, admittedResult: false } as const);
function acceptedWitness() {
  return {
    kind: "accepted",
    admittedResult: true,
    context,
    portable: expected.portable,
    snapshot: expected.snapshot,
  } as const;
}

test("an exact finite result yields only its verified read-only pin witness", async () => {
  const { gate, ticket, current } = setup();
  const before = current();
  expect(await gate.admit(result(ticket))).toEqual(acceptedWitness());
  expect(current()).toBe(before);
});

test("wrong-job-id is refused, preserving the genuine current ticket", async () => {
  const { gate, ticket } = setup();
  const wrong = { ...ticket, jobId: ticket.jobId + 1 };
  expect(await gate.admit(result(wrong))).toEqual(refused("invalid-result"));
  expect(await gate.admit(result(ticket))).toEqual(acceptedWitness());
});

test("wrong-generation is refused, preserving the genuine current ticket", async () => {
  const { gate, ticket } = setup();
  const wrong = { ...ticket, generation: ticket.generation + 1 };
  expect(await gate.admit(result(wrong))).toEqual(refused("invalid-result"));
  expect(await gate.admit(result(ticket))).toEqual(acceptedWitness());
});

test("foreign-origin-owner with identical lexical context is stale", async () => {
  const { gate, ticket, replace } = setup();
  // Pure synthetic distinct references. In the actual browser fixture the
  // owner and lineage are supplied by the real ABI5 binding.
  replace({ owner: {}, lineage: {}, context: { ...context } });
  expect(await gate.admit(result(ticket))).toEqual(refused("stale-origin"));
});

test("scope-mismatch in document, schema or profile is stale", async () => {
  for (const change of [
    { documentId: "foreign-document" },
    { schemaId: "foreign.schema" },
    { validationProfile: "foreign-profile" },
  ]) {
    const { gate, ticket, current, replace } = setup();
    const origin = current();
    replace({ ...origin, context: { ...origin.context, ...change } });
    expect(await gate.admit(result(ticket))).toEqual(refused("stale-origin"));
  }
});

test("second-in-flight cannot replace the genuine pending ticket", async () => {
  const { gate, ticket } = setup();
  expect(gate.issue(expected)).toEqual(refused("busy"));
  expect(await gate.admit(result(ticket))).toEqual(acceptedWitness());
});

test("post-awaited-hash-drift is refused after actual asynchronous digest", async () => {
  const { gate, ticket, current, replace } = setup();
  const pending = gate.admit(result(ticket));
  const origin = current();
  // Change the independently supplied current revision while the real async
  // digest continuation is pending. This is a pure gate state transition,
  // not a claim of a real native edit (the browser stale control does that).
  replace({ ...origin, context: { ...origin.context, baseRevision: "1", revision: "1" } });
  expect(await pending).toEqual(refused("stale-origin"));
});
