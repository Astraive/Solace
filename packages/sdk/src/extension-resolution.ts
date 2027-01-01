/** Optional, explicit dependency planning over the existing finite SDK
 * registration boundary. It cannot install packages, introduce schema
 * capabilities, call an extension or open a session. */
import { registerExtensions, type ExtensionBindingCapabilities, type ExtensionManifest,
  type ExtensionRegistry, type RegistrationRefusalReason } from "./extensions.js";
import type { BindingFactory } from "./session.js";
import type { BindingCommandReply, CommandBatch } from "./commands.js";

export type ExtensionPeer = Readonly<{ id:string;kind:"required"|"optional";minRevision:number;maxRevision:number }>;
export type ExtensionPlanEntry = Readonly<{manifest:ExtensionManifest;priority:number;peers:readonly ExtensionPeer[]}>;
export type ResolvedExtensionPeer = Readonly<ExtensionPeer & {
  status:"present"|"absent";selectedRevision:number|null;
}>;
export type ResolvedExtension = Readonly<{id:string;revision:number;priority:number;peers:readonly ResolvedExtensionPeer[]}>;
export type ExtensionPlan = Readonly<{order:readonly ResolvedExtension[]}>;
type Participants=Readonly<{participants:readonly string[]}>;
type PeerDiagnostic=Readonly<{owner:string;peer:string}>&Participants;
export type ExtensionPlanDiagnostic =
  | (Readonly<{code:"invalid-plan"|"graph-limit"|"registration-mismatch"}>&Participants)
  | (Readonly<{code:"duplicate-extension-id";revisions:readonly number[]}>&Participants)
  | (Readonly<{code:"duplicate-peer-id"}>&PeerDiagnostic)
  | (Readonly<{code:"missing-required-peer"|"incompatible-peer-revision";
      required:Readonly<{minRevision:number;maxRevision:number}>;selectedRevision:number|null}>&PeerDiagnostic)
  | (Readonly<{code:"cycle";cycles:readonly (readonly string[])[]}>&Participants)
  | (Readonly<{code:"registration-refused";registrationReason:RegistrationRefusalReason}>&Participants);
export type ExtensionPlanRefusal = Readonly<{kind:"refused";diagnostic:ExtensionPlanDiagnostic}>;
export type ExtensionPlanResult<I,V,E> = ExtensionPlanRefusal|
  Readonly<{kind:"resolved";plan:ExtensionPlan;registry:ExtensionRegistry<I,V,E>}>;

const MAX_EXTENSIONS=32,MAX_PEERS=32,MAX_EDGES=256,MAX_PRIORITY=1000000,MAX_ID=128;
// Same finite ID grammar as the current SDK registration contract. That
// registry, not this graph, still validates full manifests and ownership.
const ID=/^[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?:\.[a-z][a-z0-9]*(?:-[a-z0-9]+)*)+$/;
const ascii=(a:string,b:string):number=>a<b?-1:a>b?1:0;
const freeze=<T>(v:T[]):readonly T[]=>Object.freeze(v);
const participants=(...ids:string[]):readonly string[]=>freeze([...new Set(ids)].sort(ascii));
class InvalidGraph extends Error{constructor(readonly code:"invalid-plan"|"graph-limit"){super(code);}}
const invalid=():never=>{throw new InvalidGraph("invalid-plan");};
const limit=():never=>{throw new InvalidGraph("graph-limit");};
const refuse=(diagnostic:ExtensionPlanDiagnostic):ExtensionPlanRefusal=>
  Object.freeze({kind:"refused",diagnostic:Object.freeze(diagnostic)});
function plain(value:unknown):object{
  if(!value||typeof value!=="object"||Array.isArray(value)||![Object.prototype,null].includes(Object.getPrototypeOf(value)))return invalid();
  return value;
}
function field(row:object,name:string):unknown{
  const d=Object.getOwnPropertyDescriptor(row,name);
  if(!d||!("value"in d)||!d.enumerable)return invalid();
  return d.value;
}
function row(value:unknown,names:readonly string[]):Record<string,unknown>{
  const source=plain(value),keys=Reflect.ownKeys(source);
  if(keys.length!==names.length||keys.some(key=>typeof key!=="string"||!names.includes(key)))return invalid();
  const out:Record<string,unknown>=Object.create(null);
  for(const name of names)out[name]=field(source,name);
  return out;
}
function list(value:unknown,maximum:number):unknown[]{
  if(!Array.isArray(value)||Object.getPrototypeOf(value)!==Array.prototype)return invalid();
  if(value.length>maximum)return limit();
  if(Reflect.ownKeys(value).length!==value.length+1)return invalid();
  const values:unknown[]=[];
  for(let i=0;i<value.length;i++)values.push(field(value,String(i)));
  return values;
}
function identifier(value:unknown):string{
  if(typeof value!=="string"||value.length>MAX_ID||!ID.test(value))return invalid();
  return value;
}
function positiveRevision(value:unknown):number{
  if(typeof value!=="number"||!Number.isSafeInteger(value)||value<1)return invalid();
  return value;
}
function priority(value:unknown):number{
  if(typeof value!=="number"||!Number.isSafeInteger(value)||Math.abs(value)>MAX_PRIORITY)return invalid();
  return value===0?0:value;
}
function peer(value:unknown):ExtensionPeer{
  const fields=row(value,["id","kind","minRevision","maxRevision"]),id=identifier(fields.id),kind=fields.kind;
  if(kind!=="required"&&kind!=="optional")return invalid();
  const minRevision=positiveRevision(fields.minRevision),maxRevision=positiveRevision(fields.maxRevision);
  if(minRevision>maxRevision)return invalid();
  return Object.freeze({id,kind,minRevision,maxRevision});
}
type Candidate={id:string;revision:number;priority:number;manifest:ExtensionManifest;peers:readonly ExtensionPeer[]};
function capture(input:unknown):Candidate[]{
  const candidates:Candidate[]=[];let total=0;
  for(const value of list(input,MAX_EXTENSIONS)){
    const e=row(value,["manifest","priority","peers"]),m=plain(e.manifest);
    // Only the identity this graph plans against is read. The existing
    // registerExtensions checks every other own descriptor and callback
    // itself, with no callback invocation.
    const id=identifier(field(m,"id")),revision=positiveRevision(field(m,"revision"));
    const peers=list(e.peers,MAX_PEERS).map(peer).sort((a,b)=>ascii(a.id,b.id));
    total+=peers.length;if(total>MAX_EDGES)return limit();
    candidates.push({id,revision,manifest:m as ExtensionManifest,priority:priority(e.priority),peers:freeze(peers)});
  }
  return candidates.sort((a,b)=>ascii(a.id,b.id));
}
function resolveCycles(remaining:readonly string[],dependencies:Map<string,Set<string>>):readonly (readonly string[])[]{
  // At most 32 nodes and 256 peer rows: finite reachability in the
  // residual graph avoids mistaking downstream blocked nodes for actual
  // cycle participants. Mutual reachability is the exact SCC relation.
  const residual=new Set(remaining),reached=new Map<string,Set<string>>();
  for(const id of remaining){
    const visited=new Set<string>(),stack=[...(dependencies.get(id)??[])];
    while(stack.length){
      const next=stack.pop()!;
      if(!residual.has(next)||visited.has(next))continue;
      visited.add(next);for(const target of dependencies.get(next)??[])stack.push(target);
    }
    reached.set(id,visited);
  }
  const groups:(readonly string[])[]=[],emitted=new Set<string>();
  for(const id of remaining){
    const live=reached.get(id)!;
    if(emitted.has(id)||!live.has(id))continue;
    const group=remaining.filter(other=>live.has(other)&&reached.get(other)!.has(id));
    for(const member of group)emitted.add(member);
    groups.push(freeze(group));
  }
  return freeze(groups);
}

/** Finite explicitly supplied graph only. Required peer missing refuses;
 * optional peer missing is recorded absent, but present incompatible
 * optional versions refuse. A selected peer always precedes its dependent.
 * Among currently ready nodes, higher priority wins, then ASCII lexical
 * ID. These integer revisions are manifest revisions, not npm versions.
 * A complete read-only metadata plan is returned only with a genuine
 * existing registry from exactly that order. No previous session is taken
 * as an input or touched. Trusted external JS is not a security sandbox. */
export function resolveExtensionPlan<I,V,E>(
  factory:BindingFactory<I,CommandBatch,BindingCommandReply,V,E>,
  declaration:ExtensionBindingCapabilities,input:readonly ExtensionPlanEntry[],
):ExtensionPlanResult<I,V,E>{
  try{
    const candidates=capture(input),byId=new Map<string,Candidate>(),duplicates=new Map<string,number[]>();
    for(const c of candidates){
      const existing=byId.get(c.id);
      if(existing){
        const revisions=duplicates.get(c.id)??[existing.revision];revisions.push(c.revision);duplicates.set(c.id,revisions);
      }else byId.set(c.id,c);
    }
    if(duplicates.size){
      const id=[...duplicates.keys()].sort(ascii)[0]!;
      return refuse({code:"duplicate-extension-id",participants:participants(id),revisions:freeze(duplicates.get(id)!.sort((a,b)=>a-b))});
    }
    for(const c of candidates)for(let i=1;i<c.peers.length;i++){
      const p=c.peers[i]!;
      if(c.peers[i-1]!.id===p.id)return refuse({code:"duplicate-peer-id",participants:participants(c.id,p.id),owner:c.id,peer:p.id});
    }
    const dependency=new Map<string,Set<string>>(),dependents=new Map<string,string[]>();
    const remaining=new Map<string,number>(),resolved=new Map<string,ResolvedExtension>();
    for(const c of candidates){
      const edges=new Set<string>(),peers:ResolvedExtensionPeer[]=[];
      for(const p of c.peers){
        const selected=byId.get(p.id),revision=selected?.revision??null;
        if((revision===null&&p.kind==="required")||(revision!==null&&(revision<p.minRevision||revision>p.maxRevision)))
          return refuse({code:revision===null?"missing-required-peer":"incompatible-peer-revision",
            participants:participants(c.id,p.id),owner:c.id,peer:p.id,
            required:Object.freeze({minRevision:p.minRevision,maxRevision:p.maxRevision}),selectedRevision:revision});
        if(selected){
          edges.add(selected.id);const listeners=dependents.get(selected.id)??[];
          listeners.push(c.id);dependents.set(selected.id,listeners);
        }
        peers.push(Object.freeze({...p,status:selected?"present":"absent",selectedRevision:revision}));
      }
      dependency.set(c.id,edges);remaining.set(c.id,edges.size);
      resolved.set(c.id,Object.freeze({id:c.id,revision:c.revision,priority:c.priority,peers:freeze(peers)}));
    }
    const compareReady=(a:string,b:string)=>byId.get(b)!.priority-byId.get(a)!.priority||ascii(a,b);
    const ready=candidates.filter(c=>remaining.get(c.id)===0).map(c=>c.id),order:string[]=[];
    while(ready.length){
      ready.sort(compareReady);const id=ready.shift()!;order.push(id);
      for(const listener of dependents.get(id)??[]){
        const left=remaining.get(listener)!-1;remaining.set(listener,left);
        if(left===0)ready.push(listener);
      }
    }
    if(order.length!==candidates.length){
      const residual=candidates.filter(c=>remaining.get(c.id)!>0).map(c=>c.id);
      const cycles=resolveCycles(residual,dependency);
      return refuse({code:"cycle",cycles,participants:participants(...cycles.flat())});
    }
    const plan:ExtensionPlan=Object.freeze({order:freeze(order.map(id=>resolved.get(id)!))});
    const registration=registerExtensions(factory,declaration,order.map(id=>byId.get(id)!.manifest));
    // The existing registry remains the sole actual registration authority.
    // No graph/priority choice can bypass its compatibility/descriptor checks.
    if(registration.kind!=="registered")return refuse({code:"registration-refused",participants:participants(...order),registrationReason:registration.reason});
    const issued=registration.registry.extensions;
    if(issued.length!==plan.order.length||issued.some((ext,i)=>ext.id!==plan.order[i]!.id||ext.revision!==plan.order[i]!.revision))
      return refuse({code:"registration-mismatch",participants:participants(...order)});
    return Object.freeze({kind:"resolved",plan,registry:registration.registry});
  }catch(error){return refuse({code:error instanceof InvalidGraph?error.code:"invalid-plan",participants:participants()});}
}
