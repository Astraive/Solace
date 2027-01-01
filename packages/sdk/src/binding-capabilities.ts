/**
 * SDK-030 finite declared preflight. A plan is not provider attestation
 * or editing authority. This module does not allocate or probe a port.
 */
export const SDK_SESSION_CONTRACT = "sdk-session-v1" as const;
export const SDK_LOCAL_HISTORY_VERSION = "sdk-local-history-v1" as const;

const METHOD_NAMES=["open","capture","invoke","subscribe","release"] as const;
const TRANSPORT_NAMES=["commandBytes","compactDeltaBytes","snapshotBytes","portableTransferBytes","identityUtf8Bytes"] as const;
export type DeclaredBindingMethod=typeof METHOD_NAMES[number];
export type DeclaredTransportLimit=typeof TRANSPORT_NAMES[number];
const CORE_LIMITS=Object.freeze({
  "tree-depth":128,
  "block-count":100000,
  "block-text-bytes":1048576,
  "document-text-bytes":67108864,
  "block-property-bytes":65536,
  "document-property-bytes":16777216,
  "property-depth":32,
  "batch-operations":1024,
  "batch-payload-bytes":8388608,
  "diagnostic-bytes":1024,
} as const);
const KNOWN_SCHEMA=Object.freeze({id:"solace.review-core",version:1,validationProfile:"core-validation-v1",
  segmentationProfile:"uax29-17.0.0-default-egc",limits:CORE_LIMITS} as const);
const EMPTY=Object.freeze([] as const);
const KNOWN_PORTABLE=Object.freeze({format:"solace.document",formatVersion:1,encoding:"utf8-json",requiredFeatures:EMPTY,optionalFeatures:EMPTY} as const);
const DECLARED_METHODS=Object.freeze({open:1,capture:1,invoke:1,subscribe:1,release:1} as const);
const HANDSHAKE=Object.freeze({major:1,minor:0} as const);
export type BindingTransportLimits=Readonly<Record<DeclaredTransportLimit,number>>;
export type DeclaredLocalHistory=Readonly<{state:"available";version:typeof SDK_LOCAL_HISTORY_VERSION}>|
  Readonly<{state:"unavailable";reason:"not-exposed"}>;
export type BindingCapabilityOffer=Readonly<{
  handshake:Readonly<{major:number;minor:number}>;
  sessionContract:string;
  profile:string;
  schema:typeof KNOWN_SCHEMA;
  portable:typeof KNOWN_PORTABLE;
  methods:Readonly<Record<DeclaredBindingMethod,number>>;
  transportLimits:BindingTransportLimits;
  optional:Readonly<{localHistory:DeclaredLocalHistory}>;
}>;
export type BindingCapabilityRequirements=Readonly<{
  handshake:Readonly<{major:number;minimumMinor:number;maximumMinor:number}>;
  sessionContract:string;
  requiredOptional:readonly "localHistory"[];
  minimumTransport:BindingTransportLimits;
}>;
declare const genuinePlan:unique symbol;
/** Detached immutable declaration, not a runtime capability query. Exact
 * current factory match requires the private plan identity below. */
export type BindingCapabilityDeclaration=Readonly<{
  declaredOnly:true;
  contract:typeof SDK_SESSION_CONTRACT;
  handshake:typeof HANDSHAKE;
  profile:string;
  schema:typeof KNOWN_SCHEMA;
  portable:typeof KNOWN_PORTABLE;
  methods:typeof DECLARED_METHODS;
  transportLimits:BindingTransportLimits;
  optional:Readonly<{localHistory:DeclaredLocalHistory}>;
}>;
export type DeclaredBindingPlan=BindingCapabilityDeclaration&Readonly<{readonly [genuinePlan]:never}>;
type SimpleCode="invalid-offer"|"invalid-requirements"|"incompatible-handshake"|"incompatible-session-contract"|
  "invalid-factory"|"profile-mismatch"|"incompatible-schema"|"incompatible-portable"|"invalid-plan"|"foreign-factory"|"factory-drift";
export type BindingCapabilityDiagnostic=Readonly<{code:SimpleCode}>|
  Readonly<{code:"missing-mandatory-method"|"incompatible-method-version";method:DeclaredBindingMethod}>|
  Readonly<{code:"unsupported-optional"|"incompatible-optional-version";optional:"localHistory"}>|
  Readonly<{code:"insufficient-transport-limit";limit:DeclaredTransportLimit}>;
type Refusal=Readonly<{kind:"refused";diagnostic:BindingCapabilityDiagnostic}>;
export type BindingNegotiation=Refusal|Readonly<{kind:"negotiated";plan:DeclaredBindingPlan}>;
export type BindingFactoryMatch=Refusal|Readonly<{kind:"matched"}>;
export type BindingCapabilityPhase="before-allocation"|"before-publication";
export type BindingCapabilityOpenDiagnostic=
  | Readonly<{code:"invalid-plan"|"foreign-factory"|"factory-drift"|"returned-port-drift"|"returned-ownership-uncertain"}>
  | Readonly<{code:"missing-returned-method";method:Exclude<DeclaredBindingMethod,"open">}>
  | Readonly<{code:"returned-optional-invalid";optional:"localHistory"}>
  | Readonly<{code:"returned-optional-mismatch";optional:"localHistory";declared:"available"|"unavailable";actual:"available"|"unavailable"}>;
export class BindingCapabilityError extends Error {
  readonly code:BindingCapabilityOpenDiagnostic["code"];
  readonly diagnostic:BindingCapabilityOpenDiagnostic;
  constructor(readonly phase:BindingCapabilityPhase,diagnostic:BindingCapabilityOpenDiagnostic){
    super(diagnostic.code);this.name="BindingCapabilityError";this.code=diagnostic.code;
    this.diagnostic=Object.freeze({...diagnostic});
  }
}
type CapturedOpen=(this:unknown,...args:unknown[])=>unknown;
type FactoryFields=Readonly<{contract:string;profile:string;open:CapturedOpen}>;
type Captured=Readonly<{factory:object;fields:FactoryFields}>;
const plans=new WeakMap<object,Captured>();
class Invalid extends Error {constructor(readonly diagnostic:BindingCapabilityDiagnostic){super(diagnostic.code);}}
function fail(diagnostic:BindingCapabilityDiagnostic):never {throw new Invalid(diagnostic);}
function simple(code:SimpleCode):never {return fail({code});}
const refusal=(diagnostic:BindingCapabilityDiagnostic):Refusal=>Object.freeze({kind:"refused",diagnostic:Object.freeze({...diagnostic})});
function result(error:unknown,fallback:SimpleCode):Refusal {
  return refusal(error instanceof Invalid?error.diagnostic:{code:fallback});
}
type Row=Record<string,unknown>;
function plain(value:unknown,code:SimpleCode):object {
  if(!value||typeof value!=="object"||Array.isArray(value)||![Object.prototype,null].includes(Object.getPrototypeOf(value)))return simple(code);
  return value;
}
function descriptor(value:object,key:string,code:SimpleCode):unknown {
  const d=Object.getOwnPropertyDescriptor(value,key);
  return d&&"value" in d&&d.enumerable?d.value:simple(code);
}
function row(value:unknown,required:readonly string[],code:SimpleCode):Row {
  const object=plain(value,code),keys=Reflect.ownKeys(object);
  if(keys.length!==required.length||keys.some(key=>typeof key!=="string"||!required.includes(key)))return simple(code);
  const out:Row=Object.create(null);
  for(const key of required)out[key]=descriptor(object,key,code);
  return out;
}
function nonnegative(value:unknown,code:SimpleCode):number {
  return typeof value==="number"&&Number.isSafeInteger(value)&&value>=0?value:simple(code);
}
function positive(value:unknown,code:SimpleCode):number {
  const n=nonnegative(value,code);return n>0?n:simple(code);
}
function profile(value:unknown,code:SimpleCode):string {
  return typeof value==="string"&&value.length<=128&&/^[a-z][a-z0-9]*(?:[.-][a-z0-9]+)*$/.test(value)?value:simple(code);
}
function exactEmpty(value:unknown,code:SimpleCode):void {
  if(!Array.isArray(value)||Object.getPrototypeOf(value)!==Array.prototype||value.length!==0||Reflect.ownKeys(value).length!==1)return simple(code);
}
function factoryFields(value:unknown):FactoryFields{
  const x=plain(value,"invalid-factory"),contract=descriptor(x,"contract","invalid-factory");
  const name=profile(descriptor(x,"profile","invalid-factory"),"invalid-factory");
  const open=descriptor(x,"open","invalid-factory");
  if(typeof contract!=="string"||typeof open!=="function")return simple("invalid-factory");
  return Object.freeze({contract,profile:name,open:open as CapturedOpen});
}
function methods(value:unknown):void {
  const x=plain(value,"invalid-offer"),keys=Reflect.ownKeys(x);
  if(keys.some(k=>typeof k!=="string"||!(METHOD_NAMES as readonly string[]).includes(k)))return simple("invalid-offer");
  for(const method of METHOD_NAMES){
    if(!keys.includes(method))return fail({code:"missing-mandatory-method",method});
    if(descriptor(x,method,"invalid-offer")!==1)return fail({code:"incompatible-method-version",method});
  }
}
function schema(value:unknown):void {
  const x=row(value,["id","version","validationProfile","segmentationProfile","limits"],"incompatible-schema");
  if(x.id!==KNOWN_SCHEMA.id||x.version!==KNOWN_SCHEMA.version||x.validationProfile!==KNOWN_SCHEMA.validationProfile||
    x.segmentationProfile!==KNOWN_SCHEMA.segmentationProfile)return simple("incompatible-schema");
  const keys=Object.keys(CORE_LIMITS) as (keyof typeof CORE_LIMITS)[];
  const limits=row(x.limits,keys,"incompatible-schema");
  for(const key of keys)if(limits[key]!==CORE_LIMITS[key])return simple("incompatible-schema");
}
function portable(value:unknown):void {
  const x=row(value,["format","formatVersion","encoding","requiredFeatures","optionalFeatures"],"incompatible-portable");
  if(x.format!==KNOWN_PORTABLE.format||x.formatVersion!==KNOWN_PORTABLE.formatVersion||x.encoding!==KNOWN_PORTABLE.encoding)return simple("incompatible-portable");
  exactEmpty(x.requiredFeatures,"incompatible-portable");exactEmpty(x.optionalFeatures,"incompatible-portable");
}
function transport(value:unknown,code:SimpleCode):BindingTransportLimits {
  const x=row(value,TRANSPORT_NAMES,code);
  const limits={} as Record<DeclaredTransportLimit,number>;
  for(const name of TRANSPORT_NAMES)limits[name]=positive(x[name],code);
  return Object.freeze(limits);
}
function requiredHistory(value:unknown):boolean {
  const code="invalid-requirements";
  if(!Array.isArray(value)||Object.getPrototypeOf(value)!==Array.prototype||value.length>1||
    Reflect.ownKeys(value).length!==value.length+1)return simple(code);
  if(value.length===0)return false;
  if(descriptor(value,"0",code)!=="localHistory")return simple(code);
  return true;
}
function localHistory(value:unknown):DeclaredLocalHistory {
  const code="invalid-offer",x=row(value,["localHistory"],code),h=plain(x.localHistory,code);
  const state=descriptor(h,"state",code);
  if(state==="available"){
    const declared=row(h,["state","version"],code);
    if(declared.version!==SDK_LOCAL_HISTORY_VERSION)return fail({code:"incompatible-optional-version",optional:"localHistory"});
    return Object.freeze({state,version:SDK_LOCAL_HISTORY_VERSION});
  }
  if(state==="unavailable"){
    const declared=row(h,["state","reason"],code);
    if(declared.reason!=="not-exposed")return simple(code);
    return Object.freeze({state,reason:"not-exposed"});
  }
  return simple(code);
}

/** Reject known structural contradictions before any factory call. Methods
 * on a port not yet allocated remain declarations. No arbitrary provider
 * probe, callbacks, engine loading, session opening or resource claim. */
export function negotiateBindingCapabilities(factory:unknown,offer:unknown,needs:unknown):BindingNegotiation {
  try{
    const o=row(offer,["handshake","sessionContract","profile","schema","portable","methods","transportLimits","optional"],"invalid-offer");
    const n=row(needs,["handshake","sessionContract","requiredOptional","minimumTransport"],"invalid-requirements");
    const oh=row(o.handshake,["major","minor"],"invalid-offer");
    const nh=row(n.handshake,["major","minimumMinor","maximumMinor"],"invalid-requirements");
    const major=nonnegative(oh.major,"invalid-offer"),minor=nonnegative(oh.minor,"invalid-offer");
    const wantedMajor=nonnegative(nh.major,"invalid-requirements");
    const min=nonnegative(nh.minimumMinor,"invalid-requirements"),max=nonnegative(nh.maximumMinor,"invalid-requirements");
    if(min>max)return simple("invalid-requirements");
    const requireLocalHistory=requiredHistory(n.requiredOptional);
    if(major!==1||minor!==0||wantedMajor!==1||min>0||max<0)return simple("incompatible-handshake");
    const fields=factoryFields(factory);
    if(o.sessionContract!==SDK_SESSION_CONTRACT||n.sessionContract!==SDK_SESSION_CONTRACT||fields.contract!==SDK_SESSION_CONTRACT)return simple("incompatible-session-contract");
    const name=profile(o.profile,"invalid-offer");
    if(name!==fields.profile)return simple("profile-mismatch");
    schema(o.schema);portable(o.portable);methods(o.methods);
    const history=localHistory(o.optional);
    if(requireLocalHistory&&history.state!=="available")return fail({code:"unsupported-optional",optional:"localHistory"});
    const offeredTransport=transport(o.transportLimits,"invalid-offer"),minimum=transport(n.minimumTransport,"invalid-requirements");
    for(const name of TRANSPORT_NAMES)if(offeredTransport[name]<minimum[name])return fail({code:"insufficient-transport-limit",limit:name});
    const plan=Object.freeze({declaredOnly:true,contract:SDK_SESSION_CONTRACT,handshake:HANDSHAKE,profile:fields.profile,
      schema:KNOWN_SCHEMA,portable:KNOWN_PORTABLE,methods:DECLARED_METHODS,transportLimits:offeredTransport,
      optional:Object.freeze({localHistory:history})}) as DeclaredBindingPlan;
    plans.set(plan,Object.freeze({factory:factory as object,fields}));
    return Object.freeze({kind:"negotiated",plan});
  }catch(error){return result(error,"invalid-offer");}
}

/** A pure current structural check. Does not call open, produce a wrapped
 * factory, check a not-yet-returned port or detect unobserved drift. The
 * original factory owns its existing scope; the caller still must choose
 * the accepted lifecycle/authorization path. */
export function matchNegotiatedFactory(plan:unknown,factory:unknown):BindingFactoryMatch {
  const entry=plan&&typeof plan==="object"?plans.get(plan):undefined;
  if(!entry)return refusal({code:"invalid-plan"});
  if(factory!==entry.factory)return refusal({code:"foreign-factory"});
  try{
    const fields=factoryFields(factory),old=entry.fields;
    if(fields.contract!==old.contract||fields.profile!==old.profile||fields.open!==old.open)return refusal({code:"factory-drift"});
    return Object.freeze({kind:"matched"});
  }catch{return refusal({code:"factory-drift"});}
}

/** Private owning lifecycle helper. The exact originally captured callable
 * is selected only after a fresh structural owner match. Never a new factory.
 */
export function matchedFactoryOpen(plan:unknown,factory:unknown):Refusal|Readonly<{kind:"matched";open:CapturedOpen}> {
  const matched=matchNegotiatedFactory(plan,factory);
  if(matched.kind==="refused")return matched;
  const entry=plans.get(plan as object);
  if(!entry)return refusal({code:"invalid-plan"});
  return Object.freeze({kind:"matched",open:entry.fields.open});
}
