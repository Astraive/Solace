import {
  SDK_EXTENSION_OPTIONS_VERSION, ExtensionOptionsError, resolveExtensionOptions, openConfiguredSession,
  type ExtensionOptionValue, type ExtensionOptionEffect, type ExtensionOptionRuntime, type ExtensionOptionDefinition,
  type ExtensionOptionDescriptor, type ExtensionOptionOverride, type ResolvedExtensionOption, type ResolvedExtensionOptions,
  type ExtensionOptionsSnapshot, type ExtensionOptionsReason, type ExtensionOptionsRefusal, type ExtensionOptionsUpdate,
  type ConfiguredExtensionPlan, type ExtensionOptionsPlanResult, type ExtensionOptionsConfiguration, type ConfiguredExtensionSession,
  type BindingFactory, type CommandBatch, type BindingCommandReply, type ProjectionSnapshot, type CompactDeliveryV1,
  type ExtensionBindingCapabilities, type ExtensionPlanEntry,
} from "solace-sdk";

declare const factory: BindingFactory<null, CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
declare const capabilities: ExtensionBindingCapabilities;
declare const entry: ExtensionPlanEntry;
const contract: "sdk-extension-options-v1" = SDK_EXTENSION_OPTIONS_VERSION;
const value: ExtensionOptionValue = true;
const effect: ExtensionOptionEffect = "presentation";
const runtime: ExtensionOptionRuntime = "local";
const definition: ExtensionOptionDefinition = {kind:"boolean",key:"visible",defaultValue:value,effect,runtime};
const descriptor: ExtensionOptionDescriptor = {extensionId:"example.options",revision:1,options:[definition]};
const override: ExtensionOptionOverride = {extensionId:descriptor.extensionId,key:definition.key,value:false};
const result: ExtensionOptionsPlanResult<null,ProjectionSnapshot,CompactDeliveryV1> =
  resolveExtensionOptions(factory,capabilities,[entry],[descriptor],[override]);
async function checked(): Promise<void> {
  if (result.kind==="resolved") {
    const plan: ConfiguredExtensionPlan<null,ProjectionSnapshot,CompactDeliveryV1> = result.plan;
    const configured: ConfiguredExtensionSession<ProjectionSnapshot,CompactDeliveryV1> =
      await openConfiguredSession(plan,{kind:"open",documentId:"packed-options",input:null});
    const configuration: ExtensionOptionsConfiguration = configured.configuration;
    const initial: ExtensionOptionsSnapshot = plan.initial;
    const row: ResolvedExtensionOptions|undefined = initial.options[0];
    const option: ResolvedExtensionOption|undefined = row?.values[0];
    void option;
    if(configuration.snapshot){
      const update: ExtensionOptionsUpdate = configuration.reconfigure(configuration.snapshot,[override]);
      if(update.kind==="refused"){const reason: ExtensionOptionsReason = update.reason;void reason;}
    }
    configuration.dispose();await configured.session.dispose();
  } else { const refusal: ExtensionOptionsRefusal = result;void refusal; }
}
void checked;void contract;void new ExtensionOptionsError("invalid-plan");
