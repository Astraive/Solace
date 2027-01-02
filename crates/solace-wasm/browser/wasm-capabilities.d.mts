/** Data-only declaration for exact admitted explicit Wasm artifact profiles.
 * The common actual binding is the existing ExchangeBinding, not another
 * owner. Explicit ABI6 history methods retain their emitted declaration. */
import type { BridgeDiagnostic, ExchangeBinding } from "./exchange.mjs";
export type WasmCapabilityFamily=
  | "open-projected-known-portable-v1"|"read-known-handle-state-v1"|"read-dispatch-context-v1"
  | "dispatch-compact-v1"|"read-compact-result-v1"|"check-patch-continuity-v1"|"carry-held-context-v1"
  | "close-handle-v1"|"teardown-handles-v1"|"begin-snapshot-v1"|"begin-portable-export-v1"
  | "read-exchange-chunk-v1"|"complete-exchange-transfer-v1"|"adopt-completed-snapshot-v1"
  | "begin-portable-import-v1"|"write-import-chunk-v1"|"preview-import-v1"|"accept-known-import-v1"
  | "cancel-exchange-transfer-v1";
export type WasmHistoryFamily="read-history-state-v1"|"replay-local-history-v1"|"end-typing-run-v1";
export interface WasmCapabilitySchema {
  readonly id:"solace.review-core";readonly version:1;
  readonly validationProfile:"core-validation-v1";readonly segmentationProfile:"uax29-17.0.0-default-egc";
}
export interface WasmCapabilityPortable {readonly format:"solace.document";readonly formatVersion:1;readonly encoding:"utf8-json"}
export interface WasmCapabilityRequirements {
  readonly contract:"wasm-capabilities-v1";readonly handshake:{readonly major:1;readonly minor:0};
  readonly bridgeDesign:"wasm-bridge-v1";readonly schema:WasmCapabilitySchema;readonly portable:WasmCapabilityPortable;
  readonly requiredFamilies:readonly WasmCapabilityFamily[];
  readonly optional:{readonly localHistory:"optional"|"required"};
}
export interface WasmCapabilityOptions {
  readonly artifactBaseUrl:string;readonly approvedRecord:unknown;readonly requirements:WasmCapabilityRequirements;
}
export type WasmArtifactRole="wasm-module"|"generated-glue"|"generated-js-types"|"generated-wasm-types"|"js-wrapper"|"js-wrapper-types";
export interface WasmArtifactIdentity {
  readonly buildPairId:string;readonly sourceRevision:string;readonly sourceTree:string;
  readonly manifestSha256:string;readonly manifestSizeBytes:number;
  readonly roles:readonly {readonly kind:WasmArtifactRole;readonly path:string;readonly sha256:string;readonly sizeBytes:number}[];
}
export interface WasmCapabilityLimits {
  readonly metadataBytes:16384;readonly artifactEntries:32;readonly identityUtf8Bytes:256;
  readonly initializationAggregateBinaryBytes:134217728;readonly singleChunkPortableOpenBytes:1048576;
  readonly singleReadBodyBytes:1048576;readonly controlBytes:4096;readonly typedDiagnosticBytes:1024;
  readonly bridgeLiveHandles:16;readonly bridgeCommandBytes:67108864;readonly bridgeBulkProjectionBytes:134217728;
  readonly bridgeDeltaBytes:16777216;readonly bridgeBulkTransferBytes:134217728;readonly bridgeChunkBytes:1048576;
  readonly activeBulkTransfers:1;
}
export type WasmCapabilityDeclaration={
  readonly contract:"wasm-capabilities-v1";readonly handshake:{readonly major:1;readonly minor:0};
  readonly bridgeDesign:"wasm-bridge-v1";readonly schema:WasmCapabilitySchema;readonly portable:WasmCapabilityPortable;
  readonly wireRevision:1;readonly requiredFamilies:readonly WasmCapabilityFamily[];
  readonly unavailableFullFamilies:readonly ["dispatch"];readonly artifact:WasmArtifactIdentity;
}&(
  |{readonly scope:"wasm007-explicit-exchange-v1";readonly abiRevision:5;
    readonly wireKind:"wasm007-bounded-snapshot-exchange-v1";readonly actualFamilies:readonly WasmCapabilityFamily[];
    readonly limits:WasmCapabilityLimits;
    readonly optionalLocalHistory:{readonly state:"unavailable";readonly reason:"not-emitted"}}
  |{readonly scope:"wasm015-history-replay-v1";readonly abiRevision:6;
    readonly wireKind:"wasm015-bounded-history-control-v1";readonly actualFamilies:readonly (WasmCapabilityFamily|WasmHistoryFamily)[];
    readonly limits:WasmCapabilityLimits&{readonly historyControlBytes:4096};
    readonly optionalLocalHistory:{readonly state:"available";readonly families:readonly WasmHistoryFamily[];readonly historyControlBytes:4096}}
);
export type WasmCapabilityInitialization=
  |{readonly kind:"ready";readonly capabilities:WasmCapabilityDeclaration;readonly binding:ExchangeBinding}
  |{readonly kind:"refused";readonly phase:"preflight"|"wrapper-load"|"verified-initialization";readonly diagnostic:BridgeDiagnostic};
/** Inputs are checked as bounded own data at runtime before approved bytes
 * are loaded. No probing, general provider attestation or document open. */
export function initializeWasmCapabilities(options:unknown):Promise<WasmCapabilityInitialization>;
