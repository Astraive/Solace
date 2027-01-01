import {
  BindingCapabilityError, negotiateBindingCapabilities, matchNegotiatedFactory, openNegotiatedSession, readBindingCapabilities,
  type DeclaredBindingMethod, type DeclaredTransportLimit, type BindingTransportLimits, type DeclaredLocalHistory,
  type BindingCapabilityOffer, type BindingCapabilityRequirements, type BindingCapabilityDeclaration,
  type DeclaredBindingPlan, type BindingCapabilityDiagnostic, type BindingNegotiation, type BindingFactoryMatch,
  type BindingCapabilityPhase, type BindingCapabilityOpenDiagnostic, type BindingCapabilityRead,
  type BindingFactory, type CommandBatch, type BindingCommandReply, type ProjectionSnapshot, type CompactDeliveryV1,
} from "solace-sdk";

declare const factory: BindingFactory<null, CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
declare const offer: BindingCapabilityOffer;
const method: DeclaredBindingMethod="capture";
const limit: DeclaredTransportLimit="snapshotBytes";
const minimumTransport: BindingTransportLimits={commandBytes:1024,compactDeltaBytes:1024,snapshotBytes:4096,portableTransferBytes:4096,identityUtf8Bytes:64};
const deliberatelyAbsent: DeclaredLocalHistory={state:"unavailable",reason:"not-exposed"};
const needs: BindingCapabilityRequirements={handshake:{major:1,minimumMinor:0,maximumMinor:0},sessionContract:"sdk-session-v1",requiredOptional:[],minimumTransport};
const result: BindingNegotiation=negotiateBindingCapabilities(factory,offer,needs);
async function checked():Promise<void>{
  if(result.kind==="negotiated"){
    const plan: DeclaredBindingPlan=result.plan;
    const declaration: BindingCapabilityDeclaration=plan;
    const match: BindingFactoryMatch=matchNegotiatedFactory(plan,factory);
    if(match.kind==="matched"){
      const session=await openNegotiatedSession(factory,{kind:"open",documentId:"fixture-cap",input:null},plan);
      const read: BindingCapabilityRead=readBindingCapabilities(session);
      if(read.kind==="negotiated"){
        const admitted: BindingCapabilityDeclaration=read.declaration;
        const availability:"available"|"unavailable"=read.observed.localHistory;
        void admitted;void availability;
      }
      await session.dispose();
    }
    const methodVersion:1=declaration.methods[method];void methodVersion;
    const bound:number=declaration.transportLimits[limit];void bound;
  }else{
    const diagnostic: BindingCapabilityDiagnostic=result.diagnostic;void diagnostic;
  }
}
const phase: BindingCapabilityPhase="before-publication";
const refusal: BindingCapabilityOpenDiagnostic={code:"missing-returned-method",method:"invoke"};
const error=new BindingCapabilityError(phase,refusal);void error;void deliberatelyAbsent;void checked;
