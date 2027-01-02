// Test-only host gate for the explicit bulk research. It never installs output,
// owns a native handle, creates lineage, or dispatches a command.
export type BulkContext = Readonly<{
  stamp: string; baseRevision: string; revision: string; documentId: string;
  schemaId: string; schemaVersion: number; validationProfile: string; segmentationProfile: string;
}>;
export type Pin = Readonly<{ bytes: number; sha256: string }>;
export type BulkOrigin = Readonly<{ owner: object; lineage: object; context: BulkContext }>;
export type BulkExpected = Readonly<{ context: BulkContext; portable: Pin; snapshot: Pin }>;
export type BulkTicket = Readonly<{ jobId: number; generation: number; originRevision: string }>;
type Reason = "busy" | "invalid-result" | "stale-origin" | "result-mismatch" | "canceled" | "terminated";
type Refusal = Readonly<{ kind: "refused"; reason: Reason; admittedResult: false }>;
type Accepted = Readonly<{ kind: "accepted"; admittedResult: true; context: BulkContext; portable: Pin; snapshot: Pin }>;
type Active = { ticket: BulkTicket; origin: BulkOrigin; expected: BulkExpected; checking: boolean };
const reject = (reason: Reason): Refusal => Object.freeze({ kind: "refused", reason, admittedResult: false });
const keys = ["stamp", "baseRevision", "revision", "documentId", "schemaId", "schemaVersion", "validationProfile", "segmentationProfile"] as const;
const text = (v: unknown): v is string => typeof v === "string" && /^[A-Za-z0-9._-]{1,256}$/.test(v);
const revision = (v: unknown): v is string => typeof v === "string" && /^(0|[1-9][0-9]{0,19})$/.test(v);
const positive = (v: unknown): v is number => typeof v === "number" && Number.isSafeInteger(v) && v > 0;
const ordinary = (v: unknown, fields: readonly string[]): v is Record<string, unknown> => {
  if (typeof v !== "object" || v === null || Object.getPrototypeOf(v) !== Object.prototype) return false;
  const own = Reflect.ownKeys(v);
  return own.length === fields.length && fields.every(k => {
    const d = Object.getOwnPropertyDescriptor(v, k);
    return d?.enumerable === true && "value" in d;
  });
};
export function validContext(v: unknown): v is BulkContext {
  return ordinary(v, keys) && revision(v.stamp) && revision(v.baseRevision) && revision(v.revision) &&
    text(v.documentId) && text(v.schemaId) && positive(v.schemaVersion) &&
    text(v.validationProfile) && text(v.segmentationProfile);
}
export function sameContext(a: BulkContext, b: BulkContext): boolean { return keys.every(k => a[k] === b[k]); }
function goodPin(v: unknown, limit: number): v is Pin {
  return ordinary(v, ["bytes", "sha256"]) && positive(v.bytes) && v.bytes <= limit &&
    typeof v.sha256 === "string" && /^[0-9a-f]{64}$/.test(v.sha256);
}
export function validTicket(v: unknown): v is BulkTicket {
  return ordinary(v, ["jobId", "generation", "originRevision"]) &&
    positive(v.jobId) && positive(v.generation) && revision(v.originRevision);
}
const sameTicket = (a: BulkTicket, b: BulkTicket) =>
  a.jobId === b.jobId && a.generation === b.generation && a.originRevision === b.originRevision;
export async function pin(buffer: ArrayBuffer): Promise<Pin> {
  const digest = await crypto.subtle.digest("SHA-256", buffer);
  return Object.freeze({ bytes: buffer.byteLength,
    sha256: Array.from(new Uint8Array(digest), x => x.toString(16).padStart(2, "0")).join("") });
}
export const samePin = (a: Pin, b: Pin) => a.bytes === b.bytes && a.sha256 === b.sha256;

export class BulkWorkerGate {
  #readOrigin: () => BulkOrigin | null;
  #active: Active | null = null;
  #terminal: { ticket: BulkTicket; reason: Reason } | null = null;
  #sequence = 0;
  #closed = false;
  constructor(readOrigin: () => BulkOrigin | null) { this.#readOrigin = readOrigin; }
  #isCurrent(a: Active): boolean {
    const now = this.#readOrigin();
    return now !== null && now.owner === a.origin.owner && now.lineage === a.origin.lineage &&
      validContext(now.context) && sameContext(now.context, a.origin.context);
  }
  issue(expected: BulkExpected): Readonly<{ kind: "started"; ticket: BulkTicket }> | Refusal {
    if (this.#closed) return reject("terminated");
    if (this.#active) return reject("busy");
    if (!ordinary(expected, ["context", "portable", "snapshot"]) || !validContext(expected.context) ||
        !goodPin(expected.portable, 2 * 1024 * 1024) || !goodPin(expected.snapshot, 1024 * 1024)) return reject("invalid-result");
    const now = this.#readOrigin();
    if (!now || !now.owner || !now.lineage || !validContext(now.context) ||
        !sameContext(now.context, expected.context)) return reject("stale-origin");
    if (this.#sequence >= Number.MAX_SAFE_INTEGER) return reject("terminated");
    this.#sequence++;
    const ticket = Object.freeze({ jobId: this.#sequence, generation: this.#sequence, originRevision: now.context.revision });
    const context = Object.freeze({ ...now.context });
    this.#active = { ticket, origin: { owner: now.owner, lineage: now.lineage, context },
      expected: Object.freeze({ context, portable: Object.freeze({ ...expected.portable }), snapshot: Object.freeze({ ...expected.snapshot }) }),
      checking: false };
    this.#terminal = null;
    return Object.freeze({ kind: "started", ticket });
  }
  #finish(a: Active, reason: Reason): Refusal {
    if (this.#active === a) { this.#active = null; this.#terminal = { ticket: a.ticket, reason }; }
    return reject(reason);
  }
  #stop(ticket: BulkTicket, reason: "canceled" | "terminated"): Refusal {
    const a = this.#active;
    if (!a || !validTicket(ticket) || !sameTicket(ticket, a.ticket)) return reject("invalid-result");
    if (reason === "terminated") this.#closed = true;
    return this.#finish(a, reason);
  }
  cancel(ticket: BulkTicket): Refusal { return this.#stop(ticket, "canceled"); }
  terminate(ticket: BulkTicket): Refusal { return this.#stop(ticket, "terminated"); }
  async admit(candidate: unknown): Promise<Accepted | Refusal> {
    if (!ordinary(candidate, ["ticket", "context", "portable", "snapshot"]) || !validTicket(candidate.ticket)) return reject("invalid-result");
    const a = this.#active;
    if (!a || !sameTicket(candidate.ticket, a.ticket)) {
      return reject(this.#terminal && sameTicket(candidate.ticket, this.#terminal.ticket) ? this.#terminal.reason : "invalid-result");
    }
    if (a.checking) return reject("busy");
    if (!this.#isCurrent(a)) return this.#finish(a, "stale-origin");
    if (!validContext(candidate.context) || !sameContext(candidate.context, a.expected.context))
      return this.#finish(a, "result-mismatch");
    if (!(candidate.portable instanceof ArrayBuffer) || !(candidate.snapshot instanceof ArrayBuffer) ||
        candidate.portable.byteLength !== a.expected.portable.bytes ||
        candidate.snapshot.byteLength !== a.expected.snapshot.bytes) return this.#finish(a, "result-mismatch");
    // Exact, bounded copies before yielding; no untrusted accessor invocation is
    // promised for hostile Proxy objects or overridden intrinsic methods.
    a.checking = true;
    let p: Pin, s: Pin;
    try {
      [p, s] = await Promise.all([pin(candidate.portable.slice(0)), pin(candidate.snapshot.slice(0))]);
    } catch {
      return this.#finish(a, "result-mismatch");
    }
    if (this.#active !== a) return reject(this.#terminal && sameTicket(a.ticket, this.#terminal.ticket) ? this.#terminal.reason : "stale-origin");
    if (!this.#isCurrent(a)) return this.#finish(a, "stale-origin");
    if (!samePin(p, a.expected.portable) || !samePin(s, a.expected.snapshot)) return this.#finish(a, "result-mismatch");
    this.#active = null;
    return Object.freeze({ kind: "accepted", admittedResult: true, context: a.expected.context, portable: p, snapshot: s });
  }
}
