import {
  resolveExtensionPlan, openRegisteredSession,
  type ExtensionPeer, type ExtensionPlanEntry, type ResolvedExtensionPeer,
  type ResolvedExtension, type ExtensionPlan, type ExtensionPlanDiagnostic,
  type ExtensionPlanRefusal, type ExtensionPlanResult,
  type ExtensionManifest, type ExtensionBindingCapabilities, type BindingFactory,
  type CommandBatch, type BindingCommandReply, type ProjectionSnapshot,
  type CompactDeliveryV1,
} from "solace-sdk";

declare const manifest: ExtensionManifest;
declare const factory: BindingFactory<null, CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
declare const declaration: ExtensionBindingCapabilities;
const peer: ExtensionPeer = {id:"example.foundation",kind:"required",minRevision:1,maxRevision:3};
const candidate: ExtensionPlanEntry = {manifest,priority:10,peers:[peer]};
const result: ExtensionPlanResult<null,ProjectionSnapshot,CompactDeliveryV1> = resolveExtensionPlan(factory,declaration,[candidate]);
if (result.kind === "resolved") {
  const plan: ExtensionPlan = result.plan;
  const row: ResolvedExtension | undefined = plan.order[0];
  const resolvedPeer: ResolvedExtensionPeer | undefined = row?.peers[0];
  void resolvedPeer;
  void openRegisteredSession(result.registry,{kind:"create",documentId:"packed-resolver",input:null});
} else {
  const refusal: ExtensionPlanRefusal = result;
  const diagnostic: ExtensionPlanDiagnostic = refusal.diagnostic;
  void diagnostic;
}
