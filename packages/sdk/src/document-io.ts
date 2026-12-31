import { openSession, SDK_SESSION_CONTRACT, SessionLifecycleError,
  type BindingContext, type BindingFactory, type EditingSession } from "./session.js";
import { changeStreamHasFactory, type ChangeStream, type CompactDeliveryV1, type ProjectionSnapshot } from "./changes.js";
import { type BindingCommandReply, type CommandBatch } from "./commands.js";

export const SDK_DOCUMENT_IO_VERSION = "sdk-document-io-v1" as const;
const PORTABLE_FORMAT = "solace.document" as const;
export type PortableTarget = Readonly<{ format: typeof PORTABLE_FORMAT; formatVersion: 1; encoding: "utf8-json" }>;
export type PortableExportRequest = Readonly<{ context: BindingContext; target: PortableTarget }>;
export type PortableImportRequest = Readonly<{ documentId: string; target: PortableTarget; bytes: Uint8Array }>;
export type PortableDiagnostic = Readonly<{
  code: string; phase?: "wire" | "core" | "projection";
  class?: string; reason?: string; profile?: string; operationIndex?: number;
  limit?: Readonly<{ id: string; maximum: number }>;
}>;
export type PortableIdentity = Readonly<{
  format: string; formatVersion: number; encoding: string;
  schemaId: string; schemaVersion: number; validationProfile: string; segmentationProfile: string;
  requiredFeatures: number; optionalFeatures: number;
}>;
/** Retain the actual codec assessment; count is retained findings, not total loss. */
export type PortableAssessment = Readonly<{
  outcome: "validated-compatible" | "inspection-only-preserved" | "rejected-unsupported" |
    "rejected-invalid" | "rejected-report-limit" | "unavailable";
  coverage: "complete" | "partial"; sourceByteLength: number; digestStatus: "not-computed";
  findingCount: number; diagnostic: PortableDiagnostic | null; identity: PortableIdentity | null;
  reportLimit: Readonly<{ kind: "records" | "bytes"; maximum: number }> | null;
  hostAdmission: "known-pending" | "preservation-required" | "not-admitted";
}>;
export type PortableReport = Readonly<{
  assessment: PortableAssessment;
  lossDisposition: "none" | "opaque-preserved-inspection-only" | "not-assessed";
}>;
type Refused = Readonly<{ kind: "refused"; diagnostic: PortableDiagnostic }>;
export type PortableExportBindingReply =
  | Readonly<{ kind: "exported"; context: BindingContext; target: PortableTarget; bytes: Uint8Array }>
  | Refused;
export type PortablePreviewBindingReply =
  | Readonly<{ kind: "previewed"; assessment: PortableAssessment; candidate: object | null }>
  | Refused;
export type PortableCancelBindingReply = Readonly<{ kind: "canceled" }> | Refused;
type MaybePromise<T> = T | Promise<T>;
type PortableSession = EditingSession<CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;

/** The host supplies a trusted adapter to the existing codec/transfer authority.
 * Its factory consumes that exact staged candidate on entry, owns failures
 * before port handoff, and creates a fresh session. No byte decoding here. */
export interface DocumentIOAuthority {
  readonly version: typeof SDK_DOCUMENT_IO_VERSION;
  readonly factory: BindingFactory<object, CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
  exportPortable(request: PortableExportRequest): MaybePromise<PortableExportBindingReply>;
  previewImport(request: PortableImportRequest): MaybePromise<PortablePreviewBindingReply>;
  cancelImport(candidate: object): MaybePromise<PortableCancelBindingReply>;
}
/** Only a definite refusal after the adapter has consumed/discarded its
 * candidate. Throwing anything else leaves handoff uncertainty. */
export class PortableImportRefusal extends Error {
  constructor(readonly diagnostic: PortableDiagnostic) {
    super("portable-import-refused");
    this.name = "PortableImportRefusal";
  }
}
export type DocumentIOReason = "invalid-envelope" | "input-too-large" | "scope-mismatch" | "wrong-revision" |
  "disposed" | "not-ready" | "busy" | "foreign-pending" | "stale-result" | "capture-failed" |
  "binding-outcome-uncertain";
type HostRefused = Readonly<{ kind: "host-refused"; reason: DocumentIOReason }>;
export class DocumentIOError extends Error {
  constructor(readonly code: "unsupported-authority") { super(code); this.name = "DocumentIOError"; }
}
declare const pendingBrand: unique symbol;
export interface PendingPortableImport { readonly [pendingBrand]: never }
export type CaptureSnapshotResult =
  | Readonly<{ kind: "captured"; context: BindingContext; view: ProjectionSnapshot }>
  | HostRefused;
export type ExportPortableResult = PortableExportBindingReply | HostRefused;
export type PreviewPortableResult =
  | Readonly<{ kind: "pending"; pending: PendingPortableImport; report: PortableReport }>
  | Readonly<{ kind: "not-admitted"; report: PortableReport }>
  | Refused | HostRefused;
export type AcceptPortableResult =
  | Readonly<{ kind: "opened"; session: PortableSession; report: PortableReport }>
  | Refused | HostRefused;
export type CancelPortableResult = PortableCancelBindingReply | HostRefused;
export interface DocumentIO {
  readonly version: typeof SDK_DOCUMENT_IO_VERSION;
  captureSnapshot(stream: ChangeStream, held: BindingContext): Promise<CaptureSnapshotResult>;
  exportPortable(stream: ChangeStream, request: PortableExportRequest): Promise<ExportPortableResult>;
  previewImport(request: PortableImportRequest): Promise<PreviewPortableResult>;
  acceptImport(pending: PendingPortableImport): Promise<AcceptPortableResult>;
  cancelImport(pending: PendingPortableImport): Promise<CancelPortableResult>;
}

// Known explicit transfer profile upper bound, not a portable codec quota or
// physical memory/device claim. The binding checks its own narrower bounds.
const MAX_BYTES = 128 * 1024 * 1024;
const MAX_ID = 4096;
const MAX_FINDINGS = 10_000;
const TARGET: PortableTarget = Object.freeze({format:PORTABLE_FORMAT,formatVersion:1,encoding:"utf8-json"});
type Row = Record<string,unknown>;
const invalid = (): never => { throw Error("invalid-io-shape"); };
const host = (reason: DocumentIOReason): HostRefused => Object.freeze({kind:"host-refused",reason});
function row(value: unknown, required: readonly string[], optional: readonly string[] = []): Row {
  if (!value || typeof value !== "object" || Array.isArray(value)
      || ![Object.prototype,null].includes(Object.getPrototypeOf(value))) return invalid();
  const keys = Reflect.ownKeys(value);
  if (keys.some(k => typeof k !== "string" || (!required.includes(k) && !optional.includes(k)))
      || required.some(k => !keys.includes(k))) return invalid();
  const result: Row = Object.create(null);
  for (const key of keys as string[]) {
    const d = Object.getOwnPropertyDescriptor(value,key);
    if (!d || !("value" in d) || !d.enumerable) return invalid();
    result[key] = d.value;
  }
  return result;
}
function tag(value: unknown): unknown {
  if (!value || typeof value !== "object") return invalid();
  const d = Object.getOwnPropertyDescriptor(value,"kind");
  if (!d || !("value" in d)) return invalid();
  return d.value;
}
function string(value: unknown): string {
  return typeof value === "string" && value.length > 0 && value.length <= MAX_ID ? value : invalid();
}
function code(value: unknown): string {
  const s = string(value);
  return s.length <= 128 && /^[a-z0-9][a-z0-9.-]*$/.test(s) ? s : invalid();
}
function integer(value: unknown, maximum = Number.MAX_SAFE_INTEGER): number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0 && value <= maximum ? value : invalid();
}
function one<T extends string>(value: unknown, allowed: readonly T[]): T {
  return typeof value === "string" && (allowed as readonly string[]).includes(value) ? value as T : invalid();
}
function context(value: unknown): BindingContext {
  const r = row(value,["documentId","lineageId","revision"]);
  return Object.freeze({documentId:string(r.documentId),lineageId:string(r.lineageId),revision:string(r.revision)});
}
function scope(a: BindingContext,b: BindingContext): boolean {
  return a.documentId === b.documentId && a.lineageId === b.lineageId;
}
function same(a: BindingContext,b: BindingContext): boolean {
  return scope(a,b) && a.revision === b.revision;
}
function target(value: unknown): PortableTarget {
  const r = row(value,["format","formatVersion","encoding"]);
  return r.format === TARGET.format && r.formatVersion === TARGET.formatVersion && r.encoding === TARGET.encoding
    ? TARGET : invalid();
}
function ordinaryBytes(value: unknown): Uint8Array {
  if (!(value instanceof Uint8Array) || Object.getPrototypeOf(value) !== Uint8Array.prototype
      || ["buffer","byteLength","byteOffset","length","constructor"].some(key => Object.hasOwn(value,key))
      || !(value.buffer instanceof ArrayBuffer) || value.byteLength === 0) return invalid();
  return value;
}
function ownBytes(value: unknown): Uint8Array {
  const actual = ordinaryBytes(value);
  if (actual.byteLength > MAX_BYTES) return invalid();
  const owned = new Uint8Array(actual);
  if (owned.byteLength === 0 || owned.byteLength > MAX_BYTES) return invalid();
  return owned;
}
function diagnostic(value: unknown): PortableDiagnostic {
  const r = row(value,["code"],["phase","class","reason","profile","operationIndex","limit"]);
  return Object.freeze({code:code(r.code),
    ...("phase" in r ? {phase:one(r.phase,["wire","core","projection"] as const)} : {}),
    ...("class" in r ? {class:code(r.class)} : {}),
    ...("reason" in r ? {reason:code(r.reason)} : {}),
    ...("profile" in r ? {profile:code(r.profile)} : {}),
    ...("operationIndex" in r ? {operationIndex:integer(r.operationIndex)} : {}),
    ...("limit" in r ? (() => {
      const x = row(r.limit,["id","maximum"]);
      return {limit:Object.freeze({id:code(x.id),maximum:integer(x.maximum)})};
    })() : {}),
  });
}
function refusal(value: unknown): Refused {
  const r = row(value,["kind","diagnostic"]);
  if (r.kind !== "refused") return invalid();
  return Object.freeze({kind:"refused",diagnostic:diagnostic(r.diagnostic)});
}
function assessment(value: unknown, length: number): PortableAssessment {
  const r = row(value,["outcome","coverage","sourceByteLength","digestStatus","findingCount","diagnostic","identity","reportLimit","hostAdmission"]);
  if (integer(r.sourceByteLength,MAX_BYTES) !== length || r.digestStatus !== "not-computed") return invalid();
  const identity = r.identity === null ? null : (() => {
    const x = row(r.identity,["format","formatVersion","encoding","schemaId","schemaVersion","validationProfile","segmentationProfile","requiredFeatures","optionalFeatures"]);
    return Object.freeze({format:code(x.format),formatVersion:integer(x.formatVersion),encoding:code(x.encoding),
      schemaId:code(x.schemaId),schemaVersion:integer(x.schemaVersion),validationProfile:code(x.validationProfile),
      segmentationProfile:code(x.segmentationProfile),requiredFeatures:integer(x.requiredFeatures),optionalFeatures:integer(x.optionalFeatures)});
  })();
  const reportLimit = r.reportLimit === null ? null : (() => {
    const x = row(r.reportLimit,["kind","maximum"]);
    return Object.freeze({kind:one(x.kind,["records","bytes"] as const),maximum:integer(x.maximum)});
  })();
  return Object.freeze({outcome:one(r.outcome,["validated-compatible","inspection-only-preserved","rejected-unsupported",
    "rejected-invalid","rejected-report-limit","unavailable"] as const),
    coverage:one(r.coverage,["complete","partial"] as const),sourceByteLength:length,digestStatus:"not-computed",
    findingCount:integer(r.findingCount,MAX_FINDINGS),diagnostic:r.diagnostic === null ? null : diagnostic(r.diagnostic),
    identity,reportLimit,hostAdmission:one(r.hostAdmission,["known-pending","preservation-required","not-admitted"] as const)});
}
function knownIdentity(i: PortableIdentity | null): i is PortableIdentity {
  return i !== null && i.format === TARGET.format && i.formatVersion === TARGET.formatVersion && i.encoding === TARGET.encoding
    && i.schemaId === "solace.review-core" && i.schemaVersion === 1 && i.validationProfile === "core-validation-v1"
    && i.segmentationProfile === "uax29-17.0.0-default-egc" && i.requiredFeatures === 0;
}
function knownEligible(a: PortableAssessment): boolean {
  return a.outcome === "validated-compatible" && a.coverage === "complete" && a.hostAdmission === "known-pending"
    && a.findingCount === 0 && a.diagnostic === null && a.reportLimit === null
    && knownIdentity(a.identity) && a.identity.optionalFeatures === 0;
}
function report(a: PortableAssessment): PortableReport {
  // Preserve the adapter's exact finite assessment, but never turn a
  // contradictory failure or incomplete identity into affirmative preservation.
  const opaque = a.outcome === "inspection-only-preserved" && a.coverage === "complete"
    && a.hostAdmission === "preservation-required" && a.reportLimit === null && a.diagnostic === null
    && knownIdentity(a.identity) && a.identity.optionalFeatures > 0 && a.findingCount > 0;
  return Object.freeze({assessment:a,lossDisposition:knownEligible(a) ? "none"
    : opaque ? "opaque-preserved-inspection-only" : "not-assessed"});
}
function checkHeld(stream: ChangeStream, held: BindingContext, capture: boolean, factory: object): DocumentIOReason | null {
  if (!changeStreamHasFactory(stream, factory)) return "scope-mismatch";
  if (stream.state === "disposed") return "disposed";
  const actual = stream.context;
  if (!actual || (!capture && (stream.state !== "ready" || !stream.view))) return "not-ready";
  if (!scope(actual,held)) return "scope-mismatch";
  return actual.revision === held.revision ? null : "wrong-revision";
}
type Staged = { token: PendingPortableImport; candidate: object; report: PortableReport; documentId: string };
const controllers = new WeakMap<DocumentIOAuthority,DocumentIO>();

/** Explicit known-only codec exchange and independent full capture. No
 * dispatch, portable parsing, optimistic edit, or automatic replacement.
 * A candidate or uncertain transfer reserves this particular controller;
 * the adapter owns actual source/handle resource lifetime and busy checks. */
export function createDocumentIO(authority: DocumentIOAuthority): DocumentIO {
  const existing = controllers.get(authority);
  if (existing) return existing;
  if (!authority || authority.version !== SDK_DOCUMENT_IO_VERSION || !authority.factory ||
      authority.factory.contract !== SDK_SESSION_CONTRACT || typeof authority.factory.profile !== "string" ||
      !authority.factory.profile.length || typeof authority.factory.open !== "function" ||
      typeof authority.exportPortable !== "function" || typeof authority.previewImport !== "function" ||
      typeof authority.cancelImport !== "function") throw new DocumentIOError("unsupported-authority");
  const {factory,exportPortable,previewImport,cancelImport} = authority;
  const profile = factory.profile, open = factory.open;
  let active = false, fenced = false, staged: Staged | null = null;
  const uncertain = (): HostRefused => { fenced = true; staged = null; return host("binding-outcome-uncertain"); };
  function ownerCurrent(): boolean {
    try {
      return !fenced && authority.version === SDK_DOCUMENT_IO_VERSION && authority.factory === factory
        && factory.contract === SDK_SESSION_CONTRACT && factory.profile === profile && factory.open === open
        && authority.exportPortable === exportPortable && authority.previewImport === previewImport
        && authority.cancelImport === cancelImport;
    } catch { return false; }
  }
  function available(needsPending = false): HostRefused | null {
    if (fenced) return host("binding-outcome-uncertain");
    if (active) return host("busy");
    if (!ownerCurrent()) return uncertain();
    if (!needsPending && staged) return host("busy");
    return null;
  }
  const io: DocumentIO = Object.freeze({
    version: SDK_DOCUMENT_IO_VERSION,
    async captureSnapshot(stream: ChangeStream, held: BindingContext): Promise<CaptureSnapshotResult> {
      const unavailable = available();
      if (unavailable) return unavailable;
      let wanted: BindingContext;
      try { wanted = context(held); } catch { return host("invalid-envelope"); }
      const blocked = checkHeld(stream,wanted,true,factory);
      if (blocked) return host(blocked);
      active = true;
      try {
        // The existing session capture gate admits one authoritative full
        // baseline. A caller explicitly requested this reset, even at the same revision.
        await stream.recover();
        if (!ownerCurrent()) return uncertain();
        const c = stream.context, view = stream.view;
        if (stream.state === "disposed") return host("disposed");
        if (stream.state !== "ready" || !c || !view) return host("capture-failed");
        if (!scope(c,wanted)) return host("scope-mismatch");
        return Object.freeze({kind:"captured",context:c,view});
      } catch (error) {
        return host(error instanceof SessionLifecycleError && (error.code === "busy" || error.code === "disposed")
          ? error.code : "capture-failed");
      } finally { active = false; }
    },
    async exportPortable(stream: ChangeStream, input: PortableExportRequest): Promise<ExportPortableResult> {
      const unavailable = available();
      if (unavailable) return unavailable;
      let request: PortableExportRequest;
      try {
        const r = row(input,["context","target"]);
        request = Object.freeze({context:context(r.context),target:target(r.target)});
      } catch { return host("invalid-envelope"); }
      const blocked = checkHeld(stream,request.context,false,factory);
      if (blocked) return host(blocked);
      const view = stream.view;
      const current = () => stream.state === "ready" && stream.context !== null
        && same(stream.context,request.context) && stream.view === view;
      active = true;
      try {
        const raw = await exportPortable.call(authority,request);
        if (!ownerCurrent()) return uncertain();
        if (tag(raw) === "refused") return refusal(raw);
        const r = row(raw,["kind","context","target","bytes"]);
        if (r.kind !== "exported") return uncertain();
        const actual = context(r.context);
        if (!same(actual,request.context)) return uncertain();
        const exactTarget = target(r.target), bytes = ownBytes(r.bytes);
        if (!ownerCurrent()) return uncertain();
        if (!current()) return host("stale-result");
        return Object.freeze({kind:"exported",context:actual,target:exactTarget,bytes});
      } catch { return uncertain(); } finally { active = false; }
    },
    async previewImport(input: PortableImportRequest): Promise<PreviewPortableResult> {
      const unavailable = available();
      if (unavailable) return unavailable;
      let request: PortableImportRequest;
      try {
        const r = row(input,["documentId","target","bytes"]);
        const bytes = ordinaryBytes(r.bytes);
        if (bytes.byteLength > MAX_BYTES) return host("input-too-large");
        request = Object.freeze({documentId:string(r.documentId),target:target(r.target),bytes:ownBytes(bytes)});
      } catch { return host("invalid-envelope"); }
      const length = request.bytes.byteLength;
      active = true;
      try {
        const raw = await previewImport.call(authority,request);
        if (!ownerCurrent()) return uncertain();
        if (tag(raw) === "refused") return refusal(raw);
        const r = row(raw,["kind","assessment","candidate"]);
        if (r.kind !== "previewed") return uncertain();
        const a = assessment(r.assessment,length), reviewed = report(a);
        if (!ownerCurrent()) return uncertain();
        const eligible = knownEligible(a);
        if (eligible) {
          if (!r.candidate || typeof r.candidate !== "object" || Array.isArray(r.candidate)) return uncertain();
          const token = Object.freeze({}) as PendingPortableImport;
          staged = {token,candidate:r.candidate,report:reviewed,documentId:request.documentId};
          return Object.freeze({kind:"pending",pending:token,report:reviewed});
        }
        // A contradictory candidate or known-pending claim cannot be safely
        // cleared by guessing what token the adapter owns.
        if (r.candidate !== null || a.hostAdmission === "known-pending") return uncertain();
        return Object.freeze({kind:"not-admitted",report:reviewed});
      } catch { return uncertain(); } finally { active = false; }
    },
    async acceptImport(token: PendingPortableImport): Promise<AcceptPortableResult> {
      const unavailable = available(true);
      if (unavailable) return unavailable;
      if (!staged || staged.token !== token) return host("foreign-pending");
      const candidate = staged;
      staged = null; active = true;
      try {
        const session = await openSession(factory,{kind:"open",documentId:candidate.documentId,input:candidate.candidate});
        if (!ownerCurrent()) {
          // A genuine newly admitted independent facade has precise cleanup
          // ownership. Never publish it after adapter drift, or close a peer.
          await session.dispose();
          return uncertain();
        }
        return Object.freeze({kind:"opened",session,report:candidate.report});
      } catch (error) {
        // A definite adapter refusal owns its pre-port cleanup. Other
        // failures leave this transfer owner uncertain; never retry or close a guessed handle.
        if (ownerCurrent() && error instanceof PortableImportRefusal) {
          try { return Object.freeze({kind:"refused",diagnostic:diagnostic(error.diagnostic)}); }
          catch { return uncertain(); }
        }
        return uncertain();
      } finally { active = false; }
    },
    async cancelImport(token: PendingPortableImport): Promise<CancelPortableResult> {
      const unavailable = available(true);
      if (unavailable) return unavailable;
      if (!staged || staged.token !== token) return host("foreign-pending");
      const candidate = staged;
      staged = null; active = true;
      try {
        const raw = await cancelImport.call(authority,candidate.candidate);
        if (!ownerCurrent()) return uncertain();
        if (tag(raw) === "refused") {
          const declined = refusal(raw);
          fenced = true; return declined;
        }
        const r = row(raw,["kind"]);
        return r.kind === "canceled" ? Object.freeze({kind:"canceled"}) : uncertain();
      } catch { return uncertain(); } finally { active = false; }
    },
  });
  controllers.set(authority,io);
  return io;
}
