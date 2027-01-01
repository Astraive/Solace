import type { ExtensionOptionDefinition, ExtensionOptionRuntime, ExtensionOptionEffect,
  ExtensionOptionsSnapshot, ExtensionOptionsPlanResult, ProjectionSnapshot, CompactDeliveryV1 } from "solace-sdk";
const bool: ExtensionOptionDefinition={key:"bool",effect:"presentation",runtime:"local",kind:"boolean",defaultValue:"wrong"};
const integer: ExtensionOptionDefinition={key:"int",effect:"presentation",runtime:"local",kind:"integer",defaultValue:true,minimum:0,maximum:4};
const enumeration: ExtensionOptionDefinition={key:"enum",effect:"presentation",runtime:"fixed",kind:"enum",defaultValue:3,allowedValues:["a"]};
const runtime: ExtensionOptionRuntime="always";
const effect: ExtensionOptionEffect="history";
declare const snapshot: ExtensionOptionsSnapshot;
snapshot.options=[];
declare const result: ExtensionOptionsPlanResult<null,ProjectionSnapshot,CompactDeliveryV1>;
if(result.kind==="refused")void result.plan;
void bool;void integer;void enumeration;void runtime;void effect;
