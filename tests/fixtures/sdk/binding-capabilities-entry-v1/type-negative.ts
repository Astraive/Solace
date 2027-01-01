import type { BindingCapabilityOffer, DeclaredBindingMethod, DeclaredLocalHistory,
  BindingCapabilityDeclaration, BindingNegotiation } from "solace-sdk";
declare const offer: BindingCapabilityOffer;
const invalidHandshake: BindingCapabilityOffer={...offer,handshake:{major:"1",minor:0}};
const invalidMethod: DeclaredBindingMethod="undo";
const invalidState: DeclaredLocalHistory={state:"unknown",reason:"not-exposed"};
const invalidVersion: DeclaredLocalHistory={state:"available",version:"sdk-local-history-v2"};
declare const declaration: BindingCapabilityDeclaration;
declaration.declaredOnly=true;
declare const negotiation: BindingNegotiation;
if(negotiation.kind==="refused")void negotiation.plan;
void invalidHandshake;void invalidMethod;void invalidState;void invalidVersion;
