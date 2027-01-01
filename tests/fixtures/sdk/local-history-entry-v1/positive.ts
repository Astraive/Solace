import { SDK_LOCAL_HISTORY_VERSION, readLocalHistory, replayLocalHistory, endLocalTypingRun,
  type SdkLocalHistoryVersion, type LocalHistoryDirection, type LocalHistoryAction,
  type LocalHistoryRequest, type LocalHistoryGroup, type LocalHistorySummary, type LocalHistoryReplay,
  type BindingLocalHistoryReply, type LocalHistoryCapability, type LocalHistoryRefusalReason, type LocalHistoryOutcome,
  type BindingContext, type EditingSession, type ScopedSessionBinding, type CommandBatch,
  type BindingCommandReply, type ProjectionSnapshot, type CompactDeliveryV1 } from "solace-sdk";

declare const context: BindingContext;
declare const session: EditingSession<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
declare const port: ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
const version: SdkLocalHistoryVersion = SDK_LOCAL_HISTORY_VERSION;
const direction: LocalHistoryDirection = "undo";
const action: LocalHistoryAction = direction;
const request: LocalHistoryRequest = {context,action};
const capability: LocalHistoryCapability = {
  version, control(call): BindingLocalHistoryReply {
    const summary: LocalHistorySummary = {undoGroups:0,redoGroups:0,logicalBytes:0,
      barrier:null,evictedThrough:null,typingActive:false,undoTop:null,redoTop:null};
    return {kind:"history-state",context:call.context,baseRevision:call.context.revision,summary};
  },
};
const optional: LocalHistoryCapability|undefined = port.localHistory;
const claimed: ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> = {...port,localHistory:capability};
const state: LocalHistoryOutcome = await readLocalHistory(session,context);
const restored: LocalHistoryOutcome = await replayLocalHistory(session,context,direction);
const boundary: LocalHistoryOutcome = await endLocalTypingRun(session,context);
if (state.kind==="history-state") {
  const current:"current"=state.projection;
  const group:LocalHistoryGroup|null=state.summary.undoTop;
  void current;void group;
}
if (restored.kind==="restored") {
  const recovery:"snapshot-required"=restored.projection;
  const replay:LocalHistoryReplay|null=restored.replay;
  void recovery;void replay;
}
if (boundary.kind==="host-refused") {
  const reason:LocalHistoryRefusalReason=boundary.reason;
  void reason;
}
void request;void optional;void claimed;
