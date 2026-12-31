/** Explicit trusted host-selected decoration for a known admitted paragraph.
 * The slot is outside the DOM adapter's editing/selection tree. This is a
 * lifecycle and contribution boundary, not a JavaScript/security sandbox.
 * The host associates its caller-owned session, surface, slot and registry. */
import { attachChanges, resolveRegisteredRenderer,
  type BindingContext, type BindingCommandReply, type CommandBatch, type CompactDeliveryV1,
  type ProjectionSnapshot, type EditingSession, type ExtensionRegistry, type ChangeStream,
  type ChangeNotification, type ProjectionBlock } from "../../sdk/src/index.js";
import type { DomAttachment } from "./mount.js";

type Session = EditingSession<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1>;
type Registry<I> = ExtensionRegistry<I,ProjectionSnapshot,CompactDeliveryV1>;
export type ParagraphDecorationProjection = Readonly<{
  context: BindingContext;
  block: Readonly<ProjectionBlock & { type:"paragraph"; headingLevel:0 }>;
}>;
/** The only deferred operation is the registered presentation producing this
 * plain controller (or a same-realm Promise of it). Once acquired, callbacks
 * are synchronous and dispose is claimed once, even if mounting never occurs. */
export type ParagraphDecorationController = Readonly<{
  mount(container:HTMLElement):void;
  update(projection:ParagraphDecorationProjection):void;
  dispose():void;
}>;
export type DecorationDiagnostic = "unsupported-block"|"projection-stale"|"present-failed"|
  "invalid-controller"|"mount-failed"|"update-failed"|"dispose-failed"|"detached-scope";
type Refusal = "invalid-slot"|"slot-in-use"|"invalid-registry"|"unknown-renderer"|
  "presentation-owner-mismatch"|"unsupported-renderer"|"scope-mismatch";
export interface DecorationAttachment {
  readonly state:"pending"|"ready"|"unavailable"|"disposed";
  readonly diagnostic:DecorationDiagnostic|null;
  readonly cleanupFailed:boolean;
  /** Resolves when ready, unavailable or revoked; not a guarantee that an
   * uncooperative deferred controller has already settled or released. */
  readonly settled:Promise<void>;
  dispose():void;
}
export type DecorationResult = Readonly<{kind:"attached";attachment:DecorationAttachment}>|
  Readonly<{kind:"refused";reason:Refusal}>;

const slots=new WeakMap<HTMLElement,object>();
const ROOT="[data-solace-dom-root]", OWN="[data-solace-dom-decoration]";
const MAX_DEPTH=64,MAX_ID=256,MAX_TEXT=64*1024;
const same=(a:BindingContext|null,b:BindingContext|null):boolean=>!!a&&!!b&&a.documentId===b.documentId
  &&a.lineageId===b.lineageId&&a.revision===b.revision;
const scopeSame=(a:BindingContext,b:BindingContext)=>a.documentId===b.documentId&&a.lineageId===b.lineageId;
const refuse=(reason:Refusal):DecorationResult=>Object.freeze({kind:"refused",reason});
function boundedString(value:string,maximum:number,nonempty=true):boolean{
  if(typeof value!=="string"||value.length>maximum||(nonempty&&!value.length))return false;
  for(const scalar of value){const cp=scalar.codePointAt(0)!;if(cp>=0xd800&&cp<=0xdfff)return false;}
  return true;
}
function projection(context:BindingContext,view:ProjectionSnapshot,id:string):ParagraphDecorationProjection|null{
  if(![context.documentId,context.lineageId,context.revision,id].every(x=>boundedString(x,MAX_ID)))return null;
  const row=view.blocks.find(block=>block.id===id);
  // This first profile is a known unmarked paragraph, not custom block
  // schema, styled text, properties, or arbitrary document/model traversal.
  if(!row||row.type!=="paragraph"||row.headingLevel!==0||row.markRuns.length||row.properties.length||row.childIds.length
    ||!boundedString(row.text,MAX_TEXT,false))return null;
  return Object.freeze({context:Object.freeze({...context}),block:Object.freeze({id:row.id,type:"paragraph",headingLevel:0,
    text:row.text,markRuns:Object.freeze([]),properties:Object.freeze([]),childIds:Object.freeze([])})});
}
function controller(value:unknown):ParagraphDecorationController|null {
  if(!value||typeof value!=="object"||![Object.prototype,null].includes(Object.getPrototypeOf(value)))return null;
  const fields=["mount","update","dispose"] as const;
  if(Reflect.ownKeys(value).length!==fields.length)return null;
  const entries=fields.map(key=>Object.getOwnPropertyDescriptor(value,key));
  if(entries.some(v=>!v||!("value" in v)||!v.enumerable||typeof v.value!=="function"))return null;
  return Object.freeze({mount:entries[0]!.value,update:entries[1]!.value,dispose:entries[2]!.value});
}
function syncResult(result:unknown):boolean {
  // Refuse an accidental async controller method; consume a genuine rejected
  // Promise without retry. Trusted extensions still own any work they start.
  if(result instanceof Promise)void result.catch(()=>{});
  return result===undefined;
}

/** Only the caller supplies this host slot, genuine registry presentation
 * owner and actual already-ready session/surface. No renderer gets the
 * session, stream, editing root, selection, command sink or network API.
 * Host association is deliberate; it isn't a new SDK registry/session
 * identity predicate or a plugin security guarantee. */
export function attachRegisteredParagraphDecoration<I>(slot:HTMLElement,registry:Registry<I>,presentationOwner:object,
  rendererId:string,session:Session,surface:DomAttachment,blockId:string):DecorationResult{
  const resolved=resolveRegisteredRenderer(registry,presentationOwner,rendererId);
  if(resolved.kind!=="resolved"){
    const reason=resolved.reason;
    return refuse(reason==="unknown-renderer"||reason==="presentation-owner-mismatch"?reason:"invalid-registry");
  }
  if(resolved.descriptor.blockType!=="paragraph")return refuse("unsupported-renderer");
  const present=resolved.present;
  const doc=slot?.ownerDocument,win=doc?.defaultView,element=surface?.element;
  if(!doc||!win||!(slot instanceof win.HTMLElement)||!(element instanceof win.HTMLElement)
    ||slot===doc.body||slot===doc.documentElement||!slot.isConnected||!element.isConnected
    ||slot.getRootNode()!==doc||element.getRootNode()!==doc||!element.matches(ROOT)
    ||slot.closest(ROOT)||slot.querySelector(ROOT)||slot.closest("[contenteditable]")||slot.isContentEditable)
    return refuse("invalid-slot");
  if(slots.has(slot)||slot.closest(OWN)||slot.querySelector(OWN))return refuse("slot-in-use");
  const slotParent=slot.parentNode,surfaceParent=element.parentNode;
  const scopeNodes=new Set<Node>();
  // Observe direct ownership edges only, without watching/editing the
  // editor subtree or installing a broad document-subtree observer.
  for(const start of [slot,element]){
    let depth=0;for(let n:Node|null=start;n;n=n.parentNode){
      if(++depth>MAX_DEPTH)return refuse("invalid-slot");scopeNodes.add(n);
    }
  }
  if(!boundedString(blockId,MAX_ID)||session.state!=="ready"||surface.state!=="ready"
    ||session.profile!==registry.compatibility.bindingProfile||!same(session.lastAdmittedContext,surface.context))return refuse("scope-mismatch");

  const owner=Object.freeze({});slots.set(slot,owner);
  const child=doc.createElement("div");child.setAttribute("data-solace-dom-decoration","");child.contentEditable="false";
  slot.append(child);
  let state:DecorationAttachment["state"]="pending",diagnostic:DecorationDiagnostic|null=null,cleanupFailed=false;
  let stream:ChangeStream|null=null,detach:(()=>void)|null=null,held:ParagraphDecorationProjection|null=null,heldView:ProjectionSnapshot|null=null;
  let acquired:ParagraphDecorationController|null=null,cleanupStarted=false;
  let resolveSettled!:()=>void;const settled=new Promise<void>(r=>{resolveSettled=r;});
  const observer=new win.MutationObserver(records=>{
    if(records.some(record=>[...record.removedNodes].some(node=>scopeNodes.has(node)||node===child))||!connected())
      retire("detached-scope");
    else checkpoint();
  });
  for(const n of scopeNodes)observer.observe(n,n instanceof win.HTMLElement
    ?{childList:true,attributes:true,attributeFilter:["contenteditable","data-solace-dom-root"]}
    :{childList:true});
  // The exact host-created wrapper remains noneditable and ownership
  // marked. Watch only its two owner attributes, not renderer content.
  observer.observe(child,{attributes:true,attributeFilter:["contenteditable","data-solace-dom-decoration"]});
  function connected():boolean{
    return slots.get(slot)===owner&&slot.isConnected&&element.isConnected&&slot.parentNode===slotParent&&element.parentNode===surfaceParent
      &&slot.getRootNode()===doc&&element.getRootNode()===doc&&element.matches(ROOT)
      &&!slot.closest(ROOT)&&!slot.querySelector(ROOT)&&!slot.closest("[contenteditable]")&&!slot.isContentEditable&&child.parentNode===slot
      &&child.getAttribute("data-solace-dom-decoration")===""&&child.contentEditable==="false"&&!child.isContentEditable
      &&surface.state!=="disposed"&&surface.state!=="detached"&&session.state!=="disposed"&&session.state!=="disposing";
  }
  function terminalForStream():boolean{return state==="disposed"||state==="unavailable";}
  function stopStream():void{const release=detach;detach=null;release?.();}
  function releaseController():void{
    if(!acquired||cleanupStarted)return;
    cleanupStarted=true;const release=acquired.dispose;acquired=null;
    try{if(!syncResult(release()))throw Error("non-synchronous dispose");}
    catch{cleanupFailed=true;diagnostic??="dispose-failed";}
  }
  function retire(reason:DecorationDiagnostic|null=null):void{
    if(state==="disposed")return;
    state="disposed";diagnostic??=reason;stopStream();observer.disconnect();releaseController();
    if(slots.get(slot)===owner)slots.delete(slot);
    child.remove();held=null;heldView=null;resolveSettled();
  }
  function ensureConnected():boolean{
    if(state==="disposed")return false;
    // Drain actual removals before a deferred or caller checkpoint can
    // reuse a temporarily removed/reinserted owner without its callback.
    if(observer.takeRecords().some(r=>[...r.removedNodes].some(n=>scopeNodes.has(n)||n===child))||!connected()){
      retire("detached-scope");return false;
    }
    return true;
  }
  function unavailable(reason:DecorationDiagnostic):void{
    if(state==="disposed"||state==="unavailable")return;
    if(!ensureConnected())return;
    state="unavailable";diagnostic=reason;stopStream();releaseController();held=null;heldView=null;
    if(!ensureConnected())return;
    child.replaceChildren();child.setAttribute("role","status");child.setAttribute("data-solace-renderer-diagnostic",reason);
    child.textContent="Renderer unavailable";resolveSettled();
  }
  function current():{context:BindingContext;view:ProjectionSnapshot}|null{
    if(!stream||stream.state!=="ready"||!stream.context||!stream.view||surface.state!=="ready"||session.state!=="ready"
      ||!same(stream.context,surface.context)||!same(stream.context,session.lastAdmittedContext))return null;
    return {context:stream.context,view:stream.view};
  }
  function liveProjection():boolean{
    const now=current();
    return !!held&&!!now&&same(held.context,now.context)&&heldView===now.view;
  }
  // An explicit attachment read or observed ownership edge rechecks the
  // held actual stream and DOM owner. A dirty host-owned native Text can
  // fence the DOM independently of an SDK notice. Do not observe the
  // editing subtree or claim detection of an unobserved intermediate change.
  function checkpoint():void{
    if(ensureConnected()&&held&&(state==="ready"||state==="pending")&&!liveProjection())
      unavailable("projection-stale");
  }
  function acceptController(value:unknown):void{
    let parsed:ParagraphDecorationController|null;
    try{parsed=controller(value);}catch{parsed=null;}
    if(!parsed){unavailable("invalid-controller");return;}
    acquired=parsed;
    // A delayed controller may hold resources even before mount; claim its
    // cleanup once, but do not mount if the originating owner/revision died.
    if(state!=="pending"||!ensureConnected()||!liveProjection()){
      if(state==="pending")unavailable("projection-stale");
      releaseController();return;
    }
    try{if(!syncResult(parsed.mount(child)))throw Error("non-synchronous mount");}
    catch{unavailable("mount-failed");return;}
    if(state!=="pending"||!ensureConnected())return;
    if(!liveProjection()){unavailable("projection-stale");return;}
    state="ready";resolveSettled();
  }
  function receive(event:ChangeNotification):void {
    if(!ensureConnected()||state==="unavailable")return;
    const now=current();
    if(event.kind==="resnapshot-required"||!now||!same(event.context,now.context)){
      unavailable("projection-stale");return;
    }
    const fresh=projection(now.context,now.view,blockId);
    if(!fresh){unavailable("unsupported-block");return;}
    if(!held){
      if(event.kind!=="snapshot"){unavailable("projection-stale");return;}
      held=fresh;heldView=now.view;
      let result:unknown;try{result=present(fresh);}catch{unavailable("present-failed");return;}
      if(result instanceof Promise)void result.then(acceptController,()=>unavailable("present-failed"));
      else acceptController(result);
      return;
    }
    if(event.kind==="snapshot"&&heldView===now.view&&same(held.context,now.context))return;
    if(state!=="ready"||event.kind!=="delta"||event.baseRevision!==held.context.revision
      ||!scopeSame(held.context,now.context)||same(held.context,now.context)){
      unavailable("projection-stale");return;
    }
    held=fresh;heldView=now.view;const active=acquired;
    if(!active){unavailable("projection-stale");return;}
    try{if(!syncResult(active.update(fresh)))throw Error("non-synchronous update");}
    catch{unavailable("update-failed");return;}
    if(ensureConnected()&&state==="ready"&&!liveProjection())unavailable("projection-stale");
  }
  void attachChanges(session).then(value=>{
    if(!ensureConnected()||state!=="pending")return;
    stream=value;
    try{
      const release=value.subscribe(receive); // genuine initial snapshot delivered synchronously
      if(terminalForStream())release();else detach=release;
    } catch {unavailable("projection-stale");}
  },()=>unavailable("projection-stale"));
  const attachment:DecorationAttachment=Object.freeze({
    get state(){checkpoint();return state;},
    get diagnostic(){return diagnostic;},get cleanupFailed(){return cleanupFailed;},settled,
    dispose(){retire();}
  });
  return Object.freeze({kind:"attached",attachment});
}
