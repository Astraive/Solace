// Actual WASM-005 bounded revisioned dispatch control profile only.
// No compact patch or complete snapshot ABI. Generated keys stay private.
declare const liveHandleBrand: unique symbol;
export interface DocumentHandle {readonly [liveHandleBrand]:never}
declare const liveLineageBrand: unique symbol;
export interface LineageToken {readonly [liveLineageBrand]:never}
export type HandleLocalCode =
  | "unsupported-bootstrap-family" | "expected-record-shape" | "expected-record-mismatch"
  | "manifest-shape" | "manifest-scope-or-version" | "manifest-integrity-mismatch"
  | "metadata-limit" | "metadata-shape" | "metadata-number" | "metadata-token" | "malformed-metadata"
  | "build-input-shape" | "source-revision" | "lock-identity" | "toolchain-or-target-mismatch"
  | "build-flags" | "build-pair-mismatch" | "artifact-inventory" | "artifact-shape" | "artifact-path-or-kind"
  | "artifact-extent-or-digest" | "artifact-aggregate-limit" | "resource-location"
  | "artifact-missing" | "artifact-mismatch" | "module-metadata-mismatch" | "initialization-failed"
  | "invalid-transfer" | "transfer-limit" | "portable-rejected" | "inspection-only"
  | "internal-bootstrap" | "invalid-identity" | "missing-block" | "invalid-index"
  | "wrong-kind" | "bootstrap-not-configured" | "handle-generation-exhausted" | "handle-registry-fault";
export type HandleDiagnostic =
  | {readonly code:"invalid-handle";readonly class:"invalid-target";readonly reason:"invalid-handle";readonly profile:"wasm-bridge-v1"}
  | {readonly code:"live-handle-limit";readonly class:"quota-rejected";readonly reason:"limit-exceeded";readonly profile:"wasm-bridge-v1";readonly limit:{readonly id:"bridge-live-handles";readonly maximum:16}}
  | {readonly code:HandleLocalCode;readonly class?:string;readonly reason?:string;readonly profile?:string;readonly limit?:{readonly id:string;readonly maximum:number}};
export interface DispatchDiagnostic {
  readonly code:"dispatch-rejected";
  readonly phase:"wire"|"core"|"projection";
  readonly class:string; readonly reason:string; readonly profile:string;
  readonly operationIndex?:number;
  readonly limit?:{readonly id:string;readonly maximum:number};
}
export type DispatchRefused={readonly kind:"refused";readonly diagnostic:HandleDiagnostic|DispatchDiagnostic};
export type NotCommitted={readonly kind:"not-committed";readonly diagnostic:{readonly code:"internal-dispatch";readonly operationIndex?:number}};
export type OutcomeUncertain={readonly kind:"outcome-uncertain";readonly diagnostic:{readonly code:"dispatch-outcome-uncertain"}};
export type DispatchRead<T>={readonly kind:"ok";readonly value:T}|DispatchRefused|NotCommitted;
export type DispatchClosed={readonly kind:"closed"}|DispatchRefused;
export interface DispatchContext {
  readonly lineage:LineageToken;
  readonly stamp:string; readonly baseRevision:string; readonly revision:string;
  readonly documentId:string; readonly schemaId:string; readonly schemaVersion:number;
  readonly validationProfile:string; readonly segmentationProfile:string;
}
export type DispatchResult=
  | {readonly kind:"accepted";readonly projection:"snapshot-required";readonly context:DispatchContext}
  | {readonly kind:"no-change";readonly context:DispatchContext}
  | DispatchRefused | NotCommitted | OutcomeUncertain;
export interface DispatchBinding {
  liveDocumentCount():DispatchRead<number>;
  openKnownPortable(input:Uint8Array):{readonly kind:"opened";readonly handle:DocumentHandle}|DispatchRefused|NotCommitted;
  readMetadata(handle:DocumentHandle):DispatchRead<{readonly documentId:string;readonly initialRevision:boolean;readonly rootCount:number}>;
  readContext(handle:DocumentHandle):DispatchRead<DispatchContext>;
  dispatch(handle:DocumentHandle,lineage:LineageToken,input:Uint8Array):DispatchResult;
  readRootId(handle:DocumentHandle,index:number):DispatchRead<string>;
  readBlockType(handle:DocumentHandle,id:string):DispatchRead<"group"|"paragraph"|"heading">;
  readChildCount(handle:DocumentHandle,id:string):DispatchRead<number>;
  readChildId(handle:DocumentHandle,id:string,index:number):DispatchRead<string>;
  readText(handle:DocumentHandle,id:string):DispatchRead<string>;
  readHeadingLevel(handle:DocumentHandle,id:string):DispatchRead<number>;
  readMarkRunCount(handle:DocumentHandle,id:string):DispatchRead<number>;
  readMarkRun(handle:DocumentHandle,id:string,index:number):DispatchRead<{readonly startByte:number;readonly endByte:number;readonly marks:readonly ("bold"|"emphasis")[]}>;
  close(handle:DocumentHandle):DispatchClosed;
  teardown():DispatchClosed;
}
export interface DispatchInitializationOptions {
  readonly artifactBaseUrl:string;
  readonly approvedRecord:unknown;
  readonly requestedFamilies:readonly string[];
}
export type DispatchInitialization={readonly kind:"ready";readonly binding:DispatchBinding}|DispatchRefused;
export function initializeDispatch(options:DispatchInitializationOptions):Promise<DispatchInitialization>;
// Not a full dispatch, compact patch, snapshot, portable export or recovery host.
