import { resolveExtensionPlan, type ExtensionPlan, type ExtensionPlanEntry, type ExtensionPlanDiagnostic } from "./extension-resolution.js";
import { openRegisteredSession, type ExtensionRegistry, type ExtensionBindingCapabilities } from "./extensions.js";
import type { BindingFactory, EditingSession, SessionOpenRequest } from "./session.js";
import type { CommandBatch, BindingCommandReply } from "./commands.js";

/** Host-owned finite option metadata. It cannot install schema meanings,
 * change authority, run a callback or execute engine operations. */
export const SDK_EXTENSION_OPTIONS_VERSION = "sdk-extension-options-v1" as const;
export type ExtensionOptionValue = boolean | number | string;
export type ExtensionOptionEffect = "schema" | "presentation";
export type ExtensionOptionRuntime = "fixed" | "local";
type OptionBase = Readonly<{key:string;effect:ExtensionOptionEffect;runtime:ExtensionOptionRuntime}>;
export type ExtensionOptionDefinition = OptionBase & (
  | Readonly<{kind:"boolean";defaultValue:boolean}>
  | Readonly<{kind:"integer";defaultValue:number;minimum:number;maximum:number}>
  | Readonly<{kind:"enum";defaultValue:string;allowedValues:readonly string[]}>
);
export type ExtensionOptionDescriptor = Readonly<{extensionId:string;revision:number;options:readonly ExtensionOptionDefinition[]}>;
export type ExtensionOptionOverride = Readonly<{extensionId:string;key:string;value:ExtensionOptionValue}>;
export type ResolvedExtensionOption = Readonly<{key:string;value:ExtensionOptionValue;effect:ExtensionOptionEffect;runtime:ExtensionOptionRuntime}>;
export type ResolvedExtensionOptions = Readonly<{extensionId:string;revision:number;values:readonly ResolvedExtensionOption[]}>;
export type ExtensionOptionsSnapshot = Readonly<{options:readonly ResolvedExtensionOptions[]}>;
export type ExtensionOptionsReason = "invalid-options"|"option-limit"|"duplicate-descriptor"|"duplicate-key"|
  "duplicate-override"|"unknown-extension"|"revision-mismatch"|"unknown-option"|"incompatible-option"|
  "schema-change"|"runtime-disabled"|"registration-refused"|"stale-options"|"disposed"|"busy";
export type ExtensionOptionsRefusal = Readonly<{
  kind:"refused";reason:ExtensionOptionsReason;extensionId:string|null;key:string|null;
  disposition:"unchanged"|"migration-or-reopen-required";registrationDiagnostic:ExtensionPlanDiagnostic|null;
}>;
export type ExtensionOptionsUpdate = ExtensionOptionsRefusal |
  Readonly<{kind:"updated"|"no-change";snapshot:ExtensionOptionsSnapshot}>;
declare const planTypes:unique symbol;
export interface ConfiguredExtensionPlan<I,V,E>{
  readonly [planTypes]?: (types:[I,V,E])=>[I,V,E];
  readonly contract:typeof SDK_EXTENSION_OPTIONS_VERSION;
  readonly registration:ExtensionPlan;
  readonly initial:ExtensionOptionsSnapshot;
}
export type ExtensionOptionsPlanResult<I,V,E> = ExtensionOptionsRefusal |
  Readonly<{kind:"resolved";plan:ConfiguredExtensionPlan<I,V,E>}>;
export interface ExtensionOptionsConfiguration{
  readonly state:"active"|"disposed";
  readonly snapshot:ExtensionOptionsSnapshot|null;
  reconfigure(expectedSnapshot:ExtensionOptionsSnapshot,patch:readonly ExtensionOptionOverride[]):ExtensionOptionsUpdate;
  dispose():void;
}
export type ConfiguredExtensionSession<V,E> = Readonly<{
  session:EditingSession<CommandBatch,BindingCommandReply,V,E>;
  configuration:ExtensionOptionsConfiguration;
}>;
export class ExtensionOptionsError extends Error{
  constructor(readonly code:"invalid-plan"){super(code);this.name="ExtensionOptionsError";}
}

const MAX_EXTENSIONS=32,MAX_PER_EXTENSION=32,MAX_OPTIONS=256,MAX_PATCH=256,MAX_INTEGER=1000000,MAX_ENUM=32,MAX_TEXT=128;
const EXTENSION_ID=/^[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?:\.[a-z][a-z0-9]*(?:-[a-z0-9]+)*)+$/;
const OPTION_KEY=/^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const ascii=(a:string,b:string)=>a<b?-1:a>b?1:0;
const freeze=<T>(items:T[]):readonly T[]=>Object.freeze(items);
const refuse=(reason:ExtensionOptionsReason,extensionId:string|null=null,key:string|null=null,
  disposition:ExtensionOptionsRefusal["disposition"]="unchanged",registrationDiagnostic:ExtensionPlanDiagnostic|null=null):ExtensionOptionsRefusal=>
  Object.freeze({kind:"refused",reason,extensionId,key,disposition,registrationDiagnostic});
// Only privately issued faults carry diagnostic provenance. A caller's
// thrown value is not inspected for properties or interpreted as a refusal.
const faults=new WeakMap<object,ExtensionOptionsRefusal>();
function fail(reason:ExtensionOptionsReason="invalid-options",extensionId:string|null=null,key:string|null=null,
  disposition:ExtensionOptionsRefusal["disposition"]="unchanged"):never{
  const error=new Error(reason);faults.set(error,refuse(reason,extensionId,key,disposition));throw error;
}
const catchRefusal=(error:unknown):ExtensionOptionsRefusal=>
  (typeof error==="object"&&error!==null?faults.get(error):undefined)??refuse("invalid-options");
type Row=Record<string,unknown>;
function plain(value:unknown):object{
  if(!value||typeof value!=="object"||Array.isArray(value)||![Object.prototype,null].includes(Object.getPrototypeOf(value)))return fail();
  return value;
}
function field(source:object,key:string):unknown{
  const descriptor=Object.getOwnPropertyDescriptor(source,key);
  if(!descriptor||!("value" in descriptor)||!descriptor.enumerable)return fail();
  return descriptor.value;
}
function row(value:unknown,keys:readonly string[]):Row{
  const source=plain(value),names=Reflect.ownKeys(source);
  if(names.length!==keys.length||names.some(key=>typeof key!=="string"||!keys.includes(key)))return fail();
  const result:Row=Object.create(null);
  for(const key of keys)result[key]=field(source,key);
  return result;
}
function list(value:unknown,cap:number,ext:string|null=null,key:string|null=null):unknown[]{
  if(!Array.isArray(value)||Object.getPrototypeOf(value)!==Array.prototype)return fail();
  const length=Object.getOwnPropertyDescriptor(value,"length");
  if(!length||!("value" in length)||length.enumerable)return fail();
  const extent=length.value;
  if(typeof extent!=="number"||!Number.isSafeInteger(extent)||extent<0)return fail();
  if(extent>cap)return fail("option-limit",ext,key);
  if(Reflect.ownKeys(value).length!==extent+1)return fail();
  const result:unknown[]=[];
  for(let i=0;i<extent;i++)result.push(field(value,String(i)));
  return result;
}
function id(value:unknown,pattern:RegExp):string{
  if(typeof value!=="string"||value.length>MAX_TEXT||!pattern.test(value))return fail();
  return value;
}
function positiveRevision(value:unknown):number{
  if(typeof value!=="number"||!Number.isSafeInteger(value)||value<1)return fail();
  return value;
}
function checkedInteger(value:unknown,ext:string,key:string):number{
  if(typeof value!=="number"||!Number.isSafeInteger(value)||Math.abs(value)>MAX_INTEGER)return fail("invalid-options",ext,key);
  return value===0?0:value;
}
function admittedValue(def:ExtensionOptionDefinition,value:unknown,ext:string):ExtensionOptionValue{
  const bad=()=>fail("incompatible-option",ext,def.key,"migration-or-reopen-required");
  switch(def.kind){
    case "boolean":return typeof value==="boolean"?value:bad();
    case "integer":return typeof value==="number"&&Number.isSafeInteger(value)&&value>=def.minimum&&value<=def.maximum?(value===0?0:value):bad();
    case "enum":return typeof value==="string"&&def.allowedValues.includes(value)?value:bad();
  }
}
function definition(value:unknown,ext:string):ExtensionOptionDefinition{
  const object=plain(value),names=Reflect.ownKeys(object);
  const common=["key","effect","runtime","kind","defaultValue"];
  const possible=[...common,"minimum","maximum","allowedValues"];
  if(names.length<common.length||names.length>common.length+2||
      names.some(name=>typeof name!=="string"||!possible.includes(name)))return fail();
  const r:Row=Object.create(null);
  for(const name of names as string[])r[name]=field(object,name);
  const kind=r.kind,keys=kind==="integer"?[...common,"minimum","maximum"]:kind==="enum"?[...common,"allowedValues"]:common;
  if(names.length!==keys.length||keys.some(key=>!names.includes(key)))return fail();
  const key=id(r.key,OPTION_KEY),effect=r.effect,runtime=r.runtime;
  if((effect!=="schema"&&effect!=="presentation")||(runtime!=="fixed"&&runtime!=="local")||
      (effect==="schema"&&runtime!=="fixed"))return fail("invalid-options",ext,key);
  const shared={key,effect,runtime} as const;
  switch(kind){
    case "boolean":{
      if(typeof r.defaultValue!=="boolean")return fail("incompatible-option",ext,key,"migration-or-reopen-required");
      return Object.freeze({...shared,kind,defaultValue:r.defaultValue});
    }
    case "integer":{
      const minimum=checkedInteger(r.minimum,ext,key),maximum=checkedInteger(r.maximum,ext,key);
      if(minimum>maximum)return fail("invalid-options",ext,key);
      if(typeof r.defaultValue!=="number"||!Number.isSafeInteger(r.defaultValue)||r.defaultValue<minimum||r.defaultValue>maximum)
        return fail("incompatible-option",ext,key,"migration-or-reopen-required");
      return Object.freeze({...shared,kind,minimum,maximum,defaultValue:r.defaultValue===0?0:r.defaultValue});
    }
    case "enum":{
      const allowed=list(r.allowedValues,MAX_ENUM,ext,key);
      const values:string[]=[];
      for(const candidate of allowed){
        if(typeof candidate!=="string"||candidate.length===0||candidate.length>MAX_TEXT||values.includes(candidate))
          return fail("invalid-options",ext,key);
        values.push(candidate);
      }
      if(!values.length)return fail("invalid-options",ext,key);
      if(typeof r.defaultValue!=="string"||!values.includes(r.defaultValue))
        return fail("incompatible-option",ext,key,"migration-or-reopen-required");
      return Object.freeze({...shared,kind,allowedValues:freeze(values),defaultValue:r.defaultValue});
    }
    default:return fail("invalid-options",ext,key);
  }
}
type Definitions=Map<string,Readonly<{revision:number;options:readonly ExtensionOptionDefinition[]}>>;
type Override=Readonly<{extensionId:string;key:string;value:unknown}>;
function captureDefinitions(value:unknown):Definitions{
  const result:Definitions=new Map();let total=0;
  for(const input of list(value,MAX_EXTENSIONS)){
    const r=row(input,["extensionId","revision","options"]),extensionId=id(r.extensionId,EXTENSION_ID),revision=positiveRevision(r.revision);
    if(result.has(extensionId))return fail("duplicate-descriptor",extensionId);
    const supplied=list(r.options,MAX_PER_EXTENSION,extensionId);
    total+=supplied.length;if(total>MAX_OPTIONS)return fail("option-limit");
    const options:ExtensionOptionDefinition[]=[],keys=new Set<string>();
    for(const item of supplied){
      const def=definition(item,extensionId);
      if(keys.has(def.key))return fail("duplicate-key",extensionId,def.key);
      keys.add(def.key);options.push(def);
    }
    result.set(extensionId,Object.freeze({revision,options:freeze(options.sort((a,b)=>ascii(a.key,b.key)))}));
  }
  return result;
}
function captureOverrides(value:unknown):readonly Override[]{
  const result:Override[]=[],keys=new Set<string>();
  for(const input of list(value,MAX_PATCH)){
    const r=row(input,["extensionId","key","value"]),extensionId=id(r.extensionId,EXTENSION_ID),key=id(r.key,OPTION_KEY);
    const combined=extensionId+"/"+key;
    if(keys.has(combined))return fail("duplicate-override",extensionId,key);
    keys.add(combined);result.push(Object.freeze({extensionId,key,value:r.value}));
  }
  return freeze(result.sort((a,b)=>ascii(a.extensionId,b.extensionId)||ascii(a.key,b.key)));
}
function baseSnapshot<I,V,E>(registry:ExtensionRegistry<I,V,E>,definitions:Definitions):ExtensionOptionsSnapshot{
  const actual=new Map(registry.extensions.map(ext=>[ext.id,ext.revision]));
  for(const [id,declared] of definitions){
    const revision=actual.get(id);
    if(revision===undefined)return fail("unknown-extension",id);
    if(revision!==declared.revision)return fail("revision-mismatch",id);
  }
  return Object.freeze({options:freeze(registry.extensions.map(ext=>Object.freeze({extensionId:ext.id,revision:ext.revision,
    values:freeze((definitions.get(ext.id)?.options??[]).map(def=>Object.freeze({
      key:def.key,value:def.defaultValue,effect:def.effect,runtime:def.runtime}))) })))});
}
function applyOverrides(current:ExtensionOptionsSnapshot,definitions:Definitions,overrides:readonly Override[],runtime:boolean):ExtensionOptionsSnapshot{
  const changes=new Map<string,Map<string,ExtensionOptionValue>>();
  for(const override of overrides){
    const {extensionId,key}=override;
    const ext=current.options.find(row=>row.extensionId===extensionId);
    if(!ext)return fail("unknown-extension",extensionId,key);
    const def=definitions.get(extensionId)?.options.find(option=>option.key===key);
    const prior=ext.values.find(option=>option.key===key);
    if(!def||!prior)return fail("unknown-option",extensionId,key);
    const value=admittedValue(def,override.value,extensionId);
    if(value===prior.value)continue;
    if(def.effect==="schema")return fail("schema-change",extensionId,key,"migration-or-reopen-required");
    if(runtime&&def.runtime!=="local")return fail("runtime-disabled",extensionId,key,"migration-or-reopen-required");
    let extChanges=changes.get(extensionId);if(!extChanges){extChanges=new Map();changes.set(extensionId,extChanges);}
    extChanges.set(key,value);
  }
  if(!changes.size)return current;
  return Object.freeze({options:freeze(current.options.map(row=>{
    const extChanges=changes.get(row.extensionId);if(!extChanges)return row;
    return Object.freeze({...row,values:freeze(row.values.map(value=>{
      const next=extChanges.get(value.key);
      return next===undefined?value:Object.freeze({...value,value:next});
    }))});
  }))});
}
function copySnapshot(current:ExtensionOptionsSnapshot):ExtensionOptionsSnapshot{
  return Object.freeze({options:freeze(current.options.map(row=>Object.freeze({...row,
    values:freeze(row.values.map(value=>Object.freeze({...value})))})))});
}
type PlanOwner<I,V,E> = {registry:ExtensionRegistry<I,V,E>;definitions:Definitions;initial:ExtensionOptionsSnapshot};
const owners=new WeakMap<object,unknown>();

/** The existing genuine finite graph and registry own registration. Option
 * values are separately checked host metadata: changing a schema-significant
 * default requires migration/reopen, not new schema authority here. */
export function resolveExtensionOptions<I,V,E>(
  factory:BindingFactory<I,CommandBatch,BindingCommandReply,V,E>,capabilities:ExtensionBindingCapabilities,
  entries:readonly ExtensionPlanEntry[],descriptors:readonly ExtensionOptionDescriptor[],hostOverrides:readonly ExtensionOptionOverride[],
):ExtensionOptionsPlanResult<I,V,E>{
  try{
    const definitions=captureDefinitions(descriptors),overrides=captureOverrides(hostOverrides);
    const registered=resolveExtensionPlan(factory,capabilities,entries);
    if(registered.kind==="refused")return refuse("registration-refused",null,null,"unchanged",registered.diagnostic);
    const initial=applyOverrides(baseSnapshot(registered.registry,definitions),definitions,overrides,false);
    const plan:ConfiguredExtensionPlan<I,V,E>=Object.freeze({contract:SDK_EXTENSION_OPTIONS_VERSION,registration:registered.plan,initial});
    const owner:PlanOwner<I,V,E>={registry:registered.registry,definitions,initial};owners.set(plan,owner);
    return Object.freeze({kind:"resolved",plan});
  }catch(error){return catchRefusal(error);}
}

/** Genuine plan membership precedes user input access. Existing lifecycle
 * owns opening, cancellation and cleanup; each success creates a fresh
 * isolated local snapshot. Configuration disposal never releases the
 * actual session. */
export async function openConfiguredSession<I,V,E>(plan:ConfiguredExtensionPlan<I,V,E>,
  request:SessionOpenRequest<I>,cancelled?:()=>boolean):Promise<ConfiguredExtensionSession<V,E>>{
  const data=owners.get(plan) as PlanOwner<I,V,E>|undefined;
  if(!data)throw new ExtensionOptionsError("invalid-plan");
  const initial=copySnapshot(data.initial);
  const session=await openRegisteredSession(data.registry,request,cancelled);
  let liveSession:EditingSession<CommandBatch,BindingCommandReply,V,E>|null=session;
  let current:ExtensionOptionsSnapshot|null=initial,definitions:Definitions|null=data.definitions,active=false;
  const dispose=()=>{liveSession=null;current=null;definitions=null;};
  const live=()=>{
    if(!liveSession||liveSession.state==="disposed"||liveSession.state==="disposing"){dispose();return null;}
    return current;
  };
  const configuration:ExtensionOptionsConfiguration=Object.freeze({
    get state(){return live()?"active":"disposed";},
    get snapshot(){return live();},
    reconfigure(expectedSnapshot:ExtensionOptionsSnapshot,patch:readonly ExtensionOptionOverride[]):ExtensionOptionsUpdate{
      if(active)return refuse("busy");
      const held=live(),selected=definitions;
      if(!held||!selected)return refuse("disposed");
      if(expectedSnapshot!==held)return refuse("stale-options");
      active=true;
      try{
        const staged=applyOverrides(held,selected,captureOverrides(patch),true);
        const still=live();if(!still)return refuse("disposed");
        if(still!==held)return refuse("stale-options");
        if(staged===held)return Object.freeze({kind:"no-change",snapshot:held});
        current=staged;return Object.freeze({kind:"updated",snapshot:staged});
      }catch(error){return live()?catchRefusal(error):refuse("disposed");}
      finally{active=false;}
    },
    dispose,
  });
  return Object.freeze({session,configuration});
}
