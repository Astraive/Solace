// Actual WASM-004 known-only handle lifecycle profile, not the complete
// wasm-bridge-v1 dispatch/snapshot ABI. Generated key classes stay private.
declare const liveHandleBrand: unique symbol;
export interface DocumentHandle {readonly [liveHandleBrand]:never}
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
export type HandleRefused={readonly kind:"refused";readonly diagnostic:HandleDiagnostic};
export type HandleRead<T>={readonly kind:"ok";readonly value:T}|HandleRefused;
export type HandleClosed={readonly kind:"closed"}|HandleRefused;
export interface HandleBinding {
  liveDocumentCount():HandleRead<number>;
  openKnownPortable(input:Uint8Array):{readonly kind:"opened";readonly handle:DocumentHandle}|HandleRefused;
  readMetadata(handle:DocumentHandle):HandleRead<{readonly documentId:string;readonly initialRevision:boolean;readonly rootCount:number}>;
  readRootId(handle:DocumentHandle,index:number):HandleRead<string>;
  readBlockType(handle:DocumentHandle,id:string):HandleRead<"group"|"paragraph"|"heading">;
  readChildCount(handle:DocumentHandle,id:string):HandleRead<number>;
  readChildId(handle:DocumentHandle,id:string,index:number):HandleRead<string>;
  readText(handle:DocumentHandle,id:string):HandleRead<string>;
  readHeadingLevel(handle:DocumentHandle,id:string):HandleRead<number>;
  readMarkRunCount(handle:DocumentHandle,id:string):HandleRead<number>;
  readMarkRun(handle:DocumentHandle,id:string,index:number):HandleRead<{readonly startByte:number;readonly endByte:number;readonly marks:readonly ("bold"|"emphasis")[]}>;
  close(handle:DocumentHandle):HandleClosed;
  teardown():HandleClosed;
}
export interface HandleInitializationOptions {
  readonly artifactBaseUrl:string;
  readonly approvedRecord:unknown;
  readonly requestedFamilies:readonly string[];
}
export type HandleInitialization={readonly kind:"ready";readonly binding:HandleBinding}|HandleRefused;
export function initializeHandles(options:HandleInitializationOptions):Promise<HandleInitialization>;
// No bootstrap or full ABI fallback from this profile.
