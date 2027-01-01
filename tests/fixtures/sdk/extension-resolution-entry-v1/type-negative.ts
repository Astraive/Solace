import type { ExtensionPeer, ExtensionPlan, ExtensionPlanRefusal } from "solace-sdk";
declare const plan: ExtensionPlan;
declare const refusal: ExtensionPlanRefusal;
const wrongPeer: ExtensionPeer = {id:"example.foundation",kind:"peer",minRevision:1,maxRevision:2};
void refusal.registry;
void refusal.plan;
plan.order = [];
void wrongPeer;
