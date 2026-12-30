// Explicit known-only ABI5 exchange scope; not the complete bridge.
declare const liveHandleBrand: unique symbol;
declare const liveLineageBrand: unique symbol;
declare const issuedResultBrand: unique symbol;
declare const issuedContextBrand: unique symbol;
export interface DocumentHandle {readonly [liveHandleBrand]:never}
export interface LineageToken {readonly [liveLineageBrand]:never}
export interface CompactContext {
  readonly stamp:string; readonly baseRevision:string; readonly revision:string;
  readonly documentId:string; readonly schemaId:string; readonly schemaVersion:number;
  readonly validationProfile:string; readonly segmentationProfile:string;
}
export interface DispatchContext extends CompactContext {readonly lineage:LineageToken;readonly [issuedContextBrand]:never}
export interface BridgeDiagnostic {
  readonly code:string; readonly phase?:"wire"|"core"|"projection";
  readonly class?:string; readonly reason?:string; readonly profile?:string;
  readonly operationIndex?:number; readonly limit?:{readonly id:string;readonly maximum:number};
}
export type DispatchRefused={readonly kind:"refused";readonly diagnostic:BridgeDiagnostic};
export type NotCommitted={readonly kind:"not-committed";readonly diagnostic:{readonly code:"internal-dispatch";readonly operationIndex?:number}};
export type OutcomeUncertain={readonly kind:"outcome-uncertain";readonly diagnostic:{readonly code:"dispatch-outcome-uncertain"}};
export type Read<T>={readonly kind:"ok";readonly value:T}|DispatchRefused|NotCommitted;
export type Closed={readonly kind:"closed"}|DispatchRefused;
export type Mark="bold"|"emphasis";
export interface MarkRun {readonly startByte:number;readonly endByte:number;readonly marks:readonly Mark[]}
export interface MarkAdjustment {readonly startByte:number;readonly endByte:number;readonly runs:readonly MarkRun[]}
export interface BlockPayload {
  readonly type:"group"|"paragraph"|"heading"; readonly headingLevel:number;
  readonly text:string; readonly markRuns:readonly MarkRun[];
}
export type PropertyValue=null|boolean|number|string|readonly PropertyValue[]|{readonly record:readonly (readonly [string,PropertyValue])[]};
export type PatchRecord=
  | {readonly kind:"Insert";readonly id:string;readonly parent:string|null;readonly index:number;readonly block:BlockPayload}
  | {readonly kind:"Move";readonly id:string;readonly oldParent:string|null;readonly oldIndex:number;readonly newParent:string|null;readonly newIndex:number}
  | {readonly kind:"Delete";readonly rootId:string;readonly parent:string|null;readonly index:number;readonly removedPreorder:readonly string[]}
  | {readonly kind:"TextSplice";readonly id:string;readonly startByte:number;readonly endByte:number;readonly insertedText:string;readonly markAdjustments:readonly MarkAdjustment[]}
  | {readonly kind:"MarkRuns";readonly id:string;readonly adjustment:MarkAdjustment}
  | {readonly kind:"Properties";readonly id:string;readonly entries:readonly (readonly [string,PropertyValue])[]}
  | {readonly kind:"Split";readonly firstId:string;readonly secondId:string;readonly parent:string|null;readonly secondIndex:number;readonly splitByte:number;readonly trimEndByte:number;readonly firstAdjustments:readonly MarkAdjustment[];readonly second:BlockPayload}
  | {readonly kind:"Join";readonly left:string;readonly right:string;readonly survivor:string;readonly parent:string|null;readonly survivorIndex:number;readonly oldLeftByteExtent:number;readonly removed:string;readonly removedIndex:number;readonly startByte:number;readonly endByte:number;readonly insertedText:string;readonly markAdjustments:readonly MarkAdjustment[]};
export interface Endpoint {
  readonly blockId:string; readonly utf8Byte:number; readonly utf16CodeUnit:number;
  readonly graphemeOrdinal:number; readonly affinity:"before"|"after";
  readonly adjusted:boolean; readonly lastMechanicalByte:number;
}
export type SelectionRole="caret"|"anchor"|"focus";
export type UnresolvedReason="deleted-block"|"deleted-ancestor"|"specialized-mapping-unavailable"|"history-restore-unavailable";
export type PatchSelection=
  | {readonly kind:"unrequested"}
  | {readonly kind:"mapped-caret";readonly endpoint:Endpoint}
  | {readonly kind:"mapped-range";readonly anchor:Endpoint;readonly focus:Endpoint;readonly direction:"forward"|"backward"|"collapsed"}
  | {readonly kind:"unresolved";readonly affected:readonly {readonly role:SelectionRole;readonly reason:UnresolvedReason}[];readonly surviving:{readonly role:"anchor"|"focus";readonly endpoint:Endpoint}|null};
export type RecoveryReason="delta-limit"|"compact-mapping-unavailable"|"compact-output-unavailable"|"compact-projection-inconsistent";
export type DecodedCompact<C=CompactContext>=
  | {readonly kind:"changed"|"no-change";readonly context:C;readonly rootListChanged:boolean;readonly affectedIds:readonly string[];readonly selection:PatchSelection;readonly records:readonly PatchRecord[]}
  | {readonly kind:"snapshot-required";readonly context:C;readonly reason:RecoveryReason};
export type IssuedPatchResult=(
  | {readonly kind:"accepted";readonly projection:"compact";readonly context:DispatchContext;readonly byteLength:number}
  | {readonly kind:"accepted";readonly projection:"snapshot-required";readonly reason:RecoveryReason;readonly context:DispatchContext;readonly byteLength:number}
  | {readonly kind:"no-change";readonly context:DispatchContext;readonly byteLength:number}
)&{readonly [issuedResultBrand]:never};
export type DispatchResult=IssuedPatchResult|DispatchRefused|NotCommitted|OutcomeUncertain;
export type Continuity=
  | {readonly kind:"contiguous-to-stage"|"no-change"|"snapshot-required"}
  | {readonly kind:"gap";readonly reason:"wrong-base"|"wrong-scope"}|DispatchRefused;
declare const transferBrand:unique symbol;
declare const completionBrand:unique symbol;
export interface ExchangeTransfer {readonly [transferBrand]:never}
export interface SnapshotCompletion {readonly [completionBrand]:never}
export interface PortableTarget {readonly format:string;readonly formatVersion:number;readonly encoding:string}
export interface PreviewAssessment {
  readonly outcome:"validated-compatible"|"inspection-only-preserved"|"rejected-unsupported"|"rejected-invalid"|"rejected-report-limit"|"unavailable";
  readonly coverage:"complete"|"partial";readonly sourceByteLength:number;readonly digestStatus:"not-computed";
  readonly findingCount:number;readonly diagnostic:BridgeDiagnostic|null;
  readonly identity:{readonly format:string;readonly formatVersion:number;readonly encoding:string;readonly schemaId:string;readonly schemaVersion:number;readonly validationProfile:string;readonly segmentationProfile:string;readonly requiredFeatures:number;readonly optionalFeatures:number}|null;
  readonly reportLimit:{readonly kind:"records"|"bytes";readonly maximum:number}|null;
  readonly hostAdmission:"known-pending"|"preservation-required"|"not-admitted";
}
export type TransferStarted={readonly kind:"started";readonly transfer:ExchangeTransfer;readonly total:number;readonly context:DispatchContext|null}|DispatchRefused|NotCommitted;
export interface ExchangeBinding {
  beginSnapshot(handle:DocumentHandle):TransferStarted;
  beginExport(handle:DocumentHandle,target:PortableTarget):TransferStarted;
  readChunk(transfer:ExchangeTransfer,index:number):{readonly kind:"chunk";readonly index:number;readonly bytes:Uint8Array;readonly total:number;readonly end:boolean}|DispatchRefused;
  completeTransfer(transfer:ExchangeTransfer):{readonly kind:"complete";readonly context:DispatchContext;readonly total:number;readonly completion:SnapshotCompletion|null}|DispatchRefused;
  /** Explicit caller acknowledgement after complete validated SPS1 staging/install. No automatic adoption or native state mutation. */
  adoptSnapshot(handle:DocumentHandle,completion:SnapshotCompletion):Read<DispatchContext>;
  beginImport(target:PortableTarget,total:number):TransferStarted;
  pushImportChunk(transfer:ExchangeTransfer,index:number,bytes:Uint8Array):Read<{readonly received:number;readonly total:number;readonly end:boolean}>;
  previewImport(transfer:ExchangeTransfer):{readonly kind:"previewed";readonly summary:PreviewAssessment;readonly pending:ExchangeTransfer|null}|DispatchRefused;
  acceptImport(pending:ExchangeTransfer):{readonly kind:"opened";readonly handle:DocumentHandle}|DispatchRefused|NotCommitted;
  cancelTransfer(transfer:ExchangeTransfer):{readonly kind:"canceled"}|DispatchRefused;

  liveDocumentCount():Read<number>;
  openKnownPortable(input:Uint8Array):{readonly kind:"opened";readonly handle:DocumentHandle}|DispatchRefused|NotCommitted;
  readMetadata(handle:DocumentHandle):Read<{readonly documentId:string;readonly initialRevision:boolean;readonly rootCount:number}>;
  readContext(handle:DocumentHandle):Read<DispatchContext>;
  dispatch(handle:DocumentHandle,lineage:LineageToken,input:Uint8Array):DispatchResult;
  /** Each successful call returns a fresh, owned host copy, including after close. */
  readPatchBytes(result:IssuedPatchResult):Read<Uint8Array>;
  /** Decode an actual privately issued result, without changing native or consumer state. */
  readPatch(result:IssuedPatchResult):Read<DecodedCompact<DispatchContext>>;
  /** Pure check of authentic result and stated held context; not an adoption or current-state acknowledgement. */
  checkPatchContinuity(held:DispatchContext,result:IssuedPatchResult):Continuity;
  /** Explicit caller acknowledgement after complete contiguous staging/install; no native or synchronized-state proof. Returns the same held context on NoChange. */
  carryPatchContext(held:DispatchContext,result:IssuedPatchResult):{readonly kind:"ok";readonly value:DispatchContext}|{readonly kind:"gap";readonly reason:"wrong-base"|"wrong-scope"}|{readonly kind:"snapshot-required"}|DispatchRefused;
  readRootId(handle:DocumentHandle,index:number):Read<string>;
  readBlockType(handle:DocumentHandle,id:string):Read<"group"|"paragraph"|"heading">;
  readChildCount(handle:DocumentHandle,id:string):Read<number>;
  readChildId(handle:DocumentHandle,id:string,index:number):Read<string>;
  readText(handle:DocumentHandle,id:string):Read<string>;
  readHeadingLevel(handle:DocumentHandle,id:string):Read<number>;
  readMarkRunCount(handle:DocumentHandle,id:string):Read<number>;
  readMarkRun(handle:DocumentHandle,id:string,index:number):Read<MarkRun>;
  close(handle:DocumentHandle):Closed;
  teardown():Closed;
}
export interface ExchangeInitializationOptions {
  readonly artifactBaseUrl:string;
  readonly approvedRecord:unknown;
  readonly requestedFamilies:readonly string[];
}
export type ExchangeInitialization={readonly kind:"ready";readonly binding:ExchangeBinding}|DispatchRefused;
export function initializeExchange(options:ExchangeInitializationOptions):Promise<ExchangeInitialization>;
/** Display-only structural decoding of arbitrary bytes; returns no lineage capability or genuine receipt. */
export function decodeCompactPatch(bytes:Uint8Array):{readonly kind:"ok";readonly value:DecodedCompact}|DispatchRefused;
