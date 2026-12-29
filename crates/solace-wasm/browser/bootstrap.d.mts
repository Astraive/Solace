// Intentional narrow bootstrap declarations; generated glue/types remain
// implementation artifacts and this is not the full stable editor ABI.
export type BootstrapCode =
  | "unsupported-bootstrap-family" | "expected-record-shape" | "expected-record-mismatch"
  | "manifest-shape" | "manifest-scope-or-version" | "manifest-integrity-mismatch"
  | "metadata-limit" | "metadata-shape" | "metadata-number" | "metadata-token" | "malformed-metadata"
  | "build-input-shape" | "source-revision" | "lock-identity" | "toolchain-or-target-mismatch" | "build-flags"
  | "build-pair-mismatch" | "artifact-inventory" | "artifact-shape" | "artifact-path-or-kind"
  | "artifact-extent-or-digest" | "artifact-aggregate-limit" | "resource-location"
  | "artifact-missing" | "artifact-mismatch" | "module-metadata-mismatch" | "initialization-failed"
  | "invalid-transfer" | "transfer-limit" | "portable-rejected" | "inspection-only"
  | "internal-bootstrap" | "invalid-identity" | "missing-block" | "invalid-index"
  | "wrong-kind" | "bootstrap-not-configured" | "bootstrap-live-limit" | "disposed-bootstrap";

export interface BootstrapDiagnostic {
  readonly code: BootstrapCode;
  // Actual finite decoder projection only for portable-rejected.
  readonly class?: string;
  readonly reason?: string;
  readonly profile?: string;
  readonly limit?: {readonly id:string;readonly maximum:number};
}
export type BootstrapRefused = {readonly kind:"refused";readonly diagnostic:BootstrapDiagnostic};
export type BootstrapRead<T> = {readonly kind:"ok";readonly value:T}|BootstrapRefused;
export interface BootstrapDocument {
  readMetadata():BootstrapRead<{readonly documentId:string;readonly initialRevision:boolean;readonly rootCount:number}>;
  readRootId(index:number):BootstrapRead<string>;
  readBlockType(id:string):BootstrapRead<"group"|"paragraph"|"heading">;
  readChildCount(id:string):BootstrapRead<number>;
  readChildId(id:string,index:number):BootstrapRead<string>;
  readText(id:string):BootstrapRead<string>;
  readHeadingLevel(id:string):BootstrapRead<number>;
  readMarkRunCount(id:string):BootstrapRead<number>;
  readMarkRun(id:string,index:number):BootstrapRead<{
    readonly startByte:number;readonly endByte:number;readonly marks:readonly ("bold"|"emphasis")[];
  }>;
  cleanupBootstrap():{readonly kind:"closed"}|BootstrapRefused;
}
export interface BootstrapBinding {
  liveDocumentCount():0|1;
  openKnownPortable(input:Uint8Array):{readonly kind:"opened";readonly document:BootstrapDocument}|BootstrapRefused;
}
export interface BootstrapInitializationOptions {
  readonly artifactBaseUrl:string;
  readonly approvedRecord:unknown;
  readonly requestedFamilies:readonly string[];
}
export type BootstrapInitialization={readonly kind:"ready";readonly binding:BootstrapBinding}|BootstrapRefused;
export function initializeBootstrap(options:BootstrapInitializationOptions):Promise<BootstrapInitialization>;
