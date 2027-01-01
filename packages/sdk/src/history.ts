import { SessionLifecycleError, runCheckedHistoryOperation,
  type BindingContext, type EditingSession } from "./session.js";
import { readHistoryDiagnostic, readHistorySelection,
  type CommandDiagnostic, type CommandOptions, type CompactSelection } from "./commands.js";

import { SDK_LOCAL_HISTORY_VERSION } from "./binding-capabilities.js";

export { SDK_LOCAL_HISTORY_VERSION };
export type SdkLocalHistoryVersion = typeof SDK_LOCAL_HISTORY_VERSION;
export type LocalHistoryDirection = "undo" | "redo";
export type LocalHistoryAction = "read" | LocalHistoryDirection | "end-typing-run";
export type LocalHistoryRequest = Readonly<{ context: BindingContext; action: LocalHistoryAction }>;
export type LocalHistoryGroup = Readonly<{
  firstRevision: string; lastRevision: string; transactions: number; logicalBytes: number;
}>;
export type LocalHistorySummary = Readonly<{
  undoGroups: number; redoGroups: number; logicalBytes: number;
  barrier: Readonly<{ reason: "over-budget" | "external-change"; revision: string }> | null;
  evictedThrough: string | null; typingActive: boolean;
  undoTop: LocalHistoryGroup | null; redoTop: LocalHistoryGroup | null;
}>;
export type LocalHistoryReplay = Readonly<{ transactionCount: number; recordCount: number; rootTouched: boolean }>;
type RevisionReceipt = Readonly<{ context: BindingContext; baseRevision: string }>;
type RestoredMetadata =
  | Readonly<{ summary: LocalHistorySummary; replay: LocalHistoryReplay; selection: CompactSelection }>
  | Readonly<{ summary: null; replay: null; selection: null }>;
export type BindingLocalHistoryReply =
  | (RevisionReceipt & Readonly<{ kind: "history-state"; summary: LocalHistorySummary }>)
  | (RevisionReceipt & Readonly<{ kind: "typing-run-ended"; summary: LocalHistorySummary }>)
  | (RevisionReceipt & Readonly<{ kind: "empty-history"; direction: LocalHistoryDirection; summary: LocalHistorySummary }>)
  | (RevisionReceipt & RestoredMetadata & Readonly<{ kind: "restored"; direction: LocalHistoryDirection; projection: "snapshot-required" }>)
  | Readonly<{ kind: "rejected"; context: BindingContext | null; baseRevision: string; diagnostic: CommandDiagnostic }>
  | Readonly<{ kind: "not-committed"; diagnostic: CommandDiagnostic }>
  | Readonly<{ kind: "outcome-uncertain"; diagnostic: CommandDiagnostic }>;
export interface LocalHistoryCapability {
  readonly version: SdkLocalHistoryVersion;
  control(request: LocalHistoryRequest): BindingLocalHistoryReply | Promise<BindingLocalHistoryReply>;
}
export type LocalHistoryRefusalReason = "invalid-envelope" | "history-unavailable" | "not-current"
  | "wrong-revision" | "scope-mismatch" | "not-ready" | "busy" | "disposed" | "cancelled" | "unauthorized" | "foreign-session";
export type LocalHistoryOutcome =
  | (Extract<BindingLocalHistoryReply, { kind: "history-state" }> & Readonly<{ projection: "current" }>)
  | (Exclude<BindingLocalHistoryReply, { kind: "history-state" | "restored" | "outcome-uncertain" }> & Readonly<{ projection: "current" | "snapshot-required" }>)
  | Extract<BindingLocalHistoryReply, { kind: "restored" }>
  | (Extract<BindingLocalHistoryReply, { kind: "outcome-uncertain" }> & Readonly<{ projection: "snapshot-required" }>)
  | Readonly<{ kind: "host-refused"; reason: LocalHistoryRefusalReason }>;

type Row = Record<string, unknown>;
type Evaluation = Readonly<{ value: BindingLocalHistoryReply; disposition: "keep" | "fence" }>;
class HistoryShapeError extends Error {}
function bad(): never { throw new HistoryShapeError(); }
const row = (value: unknown, keys: readonly string[], optional: readonly string[] = []): Row => {
  if (!value || typeof value !== "object" || Array.isArray(value)
      || ![Object.prototype, null].includes(Object.getPrototypeOf(value))) return bad();
  const names = Reflect.ownKeys(value);
  if (names.some(k => typeof k !== "string" || !keys.includes(k) && !optional.includes(k))
      || keys.some(k => !names.includes(k))) return bad();
  const result: Row = Object.create(null);
  for (const key of names as string[]) {
    const descriptor = Object.getOwnPropertyDescriptor(value,key);
    if (!descriptor || !("value" in descriptor) || !descriptor.enumerable) return bad();
    result[key] = descriptor.value;
  }
  return result;
};
const token = (value: unknown): string =>
  typeof value === "string" && value.length > 0 && value.length <= 1024 ? value : bad();
const one = <T extends string>(value:unknown, allowed:readonly T[]):T =>
  typeof value === "string" && (allowed as readonly string[]).includes(value) ? value as T : bad();
const count = (value: unknown, maximum: number, minimum = 0):number =>
  typeof value === "number" && Number.isSafeInteger(value) && value >= minimum && value <= maximum ? value : bad();
const bool = (value: unknown):boolean => typeof value === "boolean" ? value : bad();
const readKind = (value: unknown) => {
  const item = value && typeof value === "object" ? Object.getOwnPropertyDescriptor(value,"kind") : undefined;
  return item && "value" in item ? token(item.value) : bad();
};
function context(value:unknown):BindingContext {
  const v = row(value,["documentId","lineageId","revision"]);
  return Object.freeze({documentId:token(v.documentId),lineageId:token(v.lineageId),revision:token(v.revision)});
}
const sameScope = (a:BindingContext,b:BindingContext):boolean => a.documentId===b.documentId&&a.lineageId===b.lineageId;
const MAX_GROUPS=100,MAX_HISTORY_CHARGE=8388608,MAX_COUNT=0xffffffff;
function group(value:unknown, present:boolean):LocalHistoryGroup|null {
  if(!present)return value===null?null:bad();
  const v=row(value,["firstRevision","lastRevision","transactions","logicalBytes"]);
  return Object.freeze({firstRevision:token(v.firstRevision),lastRevision:token(v.lastRevision),
    transactions:count(v.transactions,MAX_COUNT,1),logicalBytes:count(v.logicalBytes,MAX_HISTORY_CHARGE,1)});
}
function summary(value:unknown):LocalHistorySummary {
  const v=row(value,["undoGroups","redoGroups","logicalBytes","barrier","evictedThrough","typingActive","undoTop","redoTop"]);
  const undoGroups=count(v.undoGroups,MAX_GROUPS),redoGroups=count(v.redoGroups,MAX_GROUPS);
  const logicalBytes=count(v.logicalBytes,MAX_HISTORY_CHARGE),typingActive=bool(v.typingActive);
  if(undoGroups+redoGroups>MAX_GROUPS||(undoGroups+redoGroups===0)!==(logicalBytes===0)||typingActive&&!undoGroups)return bad();
  const undoTop=group(v.undoTop,undoGroups>0),redoTop=group(v.redoTop,redoGroups>0);
  if((undoTop?.logicalBytes??0)+(redoTop?.logicalBytes??0)>logicalBytes)return bad();
  let barrier:null|NonNullable<LocalHistorySummary["barrier"]>=null;
  if(v.barrier!==null){
    const b=row(v.barrier,["reason","revision"]);
    barrier=Object.freeze({reason:one(b.reason,["over-budget","external-change"]),revision:token(b.revision)});
  }
  return Object.freeze({undoGroups,redoGroups,logicalBytes,typingActive,undoTop,redoTop,barrier,
    evictedThrough:v.evictedThrough===null?null:token(v.evictedThrough)});
}
function replay(value:unknown):LocalHistoryReplay {
  const v=row(value,["transactionCount","recordCount","rootTouched"]);
  return Object.freeze({transactionCount:count(v.transactionCount,MAX_COUNT,1),
    recordCount:count(v.recordCount,MAX_COUNT,1),rootTouched:bool(v.rootTouched)});
}
const uncertain=(code:string):Extract<BindingLocalHistoryReply,{kind:"outcome-uncertain"}> =>
  Object.freeze({kind:"outcome-uncertain",diagnostic:Object.freeze({code})});
function evaluate(value:BindingLocalHistoryReply, request:LocalHistoryRequest):Evaluation {
  try {
    const kind=readKind(value), expected=request.context;
    if(kind==="not-committed"||kind==="outcome-uncertain"){
      const v=row(value,["kind","diagnostic"]);
      const diagnostic=readHistoryDiagnostic(v.diagnostic);
      return {value:Object.freeze({kind,diagnostic}),disposition:kind==="not-committed"?"keep":"fence"};
    }
    if(kind==="rejected"){
      const v=row(value,["kind","context","baseRevision","diagnostic"]),baseRevision=token(v.baseRevision);
      const c=v.context===null?null:context(v.context),diagnostic=readHistoryDiagnostic(v.diagnostic);
      if(baseRevision!==expected.revision||c!==null&&!sameScope(c,expected))return bad();
      const stale=diagnostic.class==="stale-revision"||diagnostic.reason==="base-revision-mismatch";
      const foreign=diagnostic.class==="invalid-target";
      if(c!==null&&c.revision!==baseRevision&&!stale)return bad();
      return {value:Object.freeze({kind,context:c,baseRevision,diagnostic}),
        disposition:c!==null&&c.revision===baseRevision&&!stale&&!foreign?"keep":"fence"};
    }
    if(kind==="restored"){
      const v=row(value,["kind","direction","projection","context","baseRevision","summary","replay","selection"]);
      const c=context(v.context),baseRevision=token(v.baseRevision),direction=one(v.direction,["undo","redo"]);
      if(request.action!==direction||v.projection!=="snapshot-required"||!sameScope(c,expected)
          ||baseRevision!==expected.revision||c.revision===baseRevision)return bad();
      const common={kind:"restored",projection:"snapshot-required",direction,context:c,baseRevision} as const;
      if(v.summary===null||v.replay===null||v.selection===null){
        if(v.summary!==null||v.replay!==null||v.selection!==null)return bad();
        return {value:Object.freeze({...common,summary:null,replay:null,selection:null}),disposition:"fence"};
      }
      const s=summary(v.summary);
      if(s.typingActive||(direction==="undo"?s.redoGroups===0:s.undoGroups===0))return bad();
      return {value:Object.freeze({...common,summary:s,replay:replay(v.replay),selection:readHistorySelection(v.selection)}),disposition:"fence"};
    }
    if(kind==="history-state"||kind==="typing-run-ended"||kind==="empty-history"){
      const keys=kind==="empty-history"?["kind","context","baseRevision","summary","direction"]:["kind","context","baseRevision","summary"];
      const v=row(value,keys),c=context(v.context),baseRevision=token(v.baseRevision),s=summary(v.summary);
      if(!sameScope(c,expected)||baseRevision!==expected.revision||c.revision!==baseRevision)return bad();
      if(kind==="empty-history"){
        const direction=one(v.direction,["undo","redo"]);
        if(request.action!==direction||(direction==="undo"?s.undoGroups!==0:s.redoGroups!==0))return bad();
        return {value:Object.freeze({kind,context:c,baseRevision,summary:s,direction}),disposition:"keep"};
      }
      if(kind==="history-state"?request.action!=="read":request.action!=="end-typing-run"||s.typingActive)return bad();
      return {value:Object.freeze({kind,context:c,baseRevision,summary:s}),disposition:"keep"};
    }
    return bad();
  }catch{return {value:uncertain("invalid-history-result"),disposition:"fence"};}
}
function host(reason:LocalHistoryRefusalReason):LocalHistoryOutcome{return Object.freeze({kind:"host-refused",reason});}
function controls(value:CommandOptions):()=>void {
  const v=row(value,[],["authorize","cancelled"]);
  if("authorize" in v&&typeof v.authorize!=="function"||"cancelled" in v&&typeof v.cancelled!=="function")return bad();
  const authorize=typeof v.authorize==="function"?v.authorize:undefined;
  const cancelled=typeof v.cancelled==="function"?v.cancelled:undefined;
  return () => {
    try{if(cancelled?.())throw new SessionLifecycleError("cancelled");}
    catch{throw new SessionLifecycleError("cancelled");}
    try{if(authorize&&!authorize())throw new SessionLifecycleError("unauthorized");}
    catch{throw new SessionLifecycleError("unauthorized");}
  };
}
const refusalReasons:readonly LocalHistoryRefusalReason[]=["history-unavailable","wrong-revision","scope-mismatch",
  "not-ready","busy","disposed","cancelled","unauthorized","foreign-session"];
async function perform<C,R,V,E>(session:EditingSession<C,R,V,E>, expected:BindingContext, action:LocalHistoryAction, options:CommandOptions):Promise<LocalHistoryOutcome>{
  try{
    // The genuine session/capability gate precedes envelope inspection.
    const settled=await runCheckedHistoryOperation(session,()=>{
      // All structural parsing here is pre-entry. A throwing caller proxy
      // is malformed input, not evidence of a call or a committed change.
      try {
        const request=Object.freeze({context:context(expected),action:one(action,["read","undo","redo","end-typing-run"])});
        return {request,beforeEntry:controls(options)};
      } catch { return bad(); }
    },evaluate);
    const current=settled.current&&session.state==="ready"&&session.lastAdmittedContext===settled.baseline;
    const result=settled.value;
    if(result.kind==="history-state"){
      if(!current)return host("not-current");
      return Object.freeze({...result,projection:"current"});
    }
    if(result.kind==="restored")return result;
    if(result.kind==="outcome-uncertain")return Object.freeze({...result,projection:"snapshot-required"});
    return Object.freeze({...result,projection:current?"current":"snapshot-required"});
  }catch(error){
    if(error instanceof HistoryShapeError)return host("invalid-envelope");
    if(error instanceof SessionLifecycleError&&refusalReasons.includes(error.code as LocalHistoryRefusalReason))
      return host(error.code as LocalHistoryRefusalReason);
    return Object.freeze({...uncertain("history-outcome-uncertain"),projection:"snapshot-required"});
  }
}
export function readLocalHistory<C,R,V,E>(session:EditingSession<C,R,V,E>,current:BindingContext,options:CommandOptions={}):Promise<LocalHistoryOutcome>{
  return perform(session,current,"read",options);
}
export function replayLocalHistory<C,R,V,E>(session:EditingSession<C,R,V,E>,current:BindingContext,direction:LocalHistoryDirection,options:CommandOptions={}):Promise<LocalHistoryOutcome>{
  // Invalid direction is a finite host envelope refusal, never an implicit read.
  const action=direction==="undo"||direction==="redo"?direction:null as unknown as LocalHistoryAction;
  return perform(session,current,action,options);
}
export function endLocalTypingRun<C,R,V,E>(session:EditingSession<C,R,V,E>,current:BindingContext,options:CommandOptions={}):Promise<LocalHistoryOutcome>{
  return perform(session,current,"end-typing-run",options);
}
