import { SDK_SESSION_CONTRACT, registerExtensions, openRegisteredSession, attachChanges, submitBatch,
  type BindingContext, type BindingFactory, type BindingOperation, type BindingDelivery, type BindingCommandReply,
  type CommandBatch, type CompactDeliveryV1, type ProjectionBlock, type ProjectionSnapshot,
  type ScopedSessionBinding, type ExtensionBindingCapabilities, type ExtensionManifest } from "../../sdk/src/index.js";
import { mountDom } from "../src/mount.js";
import { attachRegisteredParagraphDecoration, type DecorationAttachment, type ParagraphDecorationProjection } from "../src/renderers.js";

const required = <T>(value: T | null | undefined): T => { if (value == null) throw Error("fixture missing value"); return value; };
const same = (a: unknown, b: unknown) => { if (JSON.stringify(a) !== JSON.stringify(b)) throw Error("recording literal mismatch"); };
const scope = { bindingProfile: "recording-dom-decoration-v1", schema: { id: "solace.review-core", version: 1,
  validationProfile: "core-validation-v1", segmentationProfile: "uax29-17.0.0-default-egc" },
  portable: { format: "solace.document", formatVersion: 1, encoding: "utf8-json" }, requiredFeatures: [], optionalFeatures: [] } as const;
const base: BindingContext = { documentId:"doc-renderer", lineageId:"lineage-renderer", revision:"r0" };
const next: BindingContext = {...base,revision:"r1"};
const batch: CommandBatch = {context:base,operations:[{kind:"replace-text",id:"P",startByte:3,endByte:3,text:"!"}],
  selection:{kind:"unrequested"},history:{kind:"command"}};
const changed: BindingCommandReply & {kind:"changed"} = {kind:"changed",baseRevision:"r0",context:next,changes:{
  rootListChanged:false,affectedIds:["P"],records:[{kind:"TextSplice",id:"P",startByte:3,endByte:3,insertedText:"!",markAdjustments:[]}],
  selection:{kind:"unrequested"}}};
const paragraph = (id:string,text:string):ProjectionBlock => ({id,type:"paragraph",headingLevel:0,text,markRuns:[],properties:[],childIds:[]});
class Recording implements ScopedSessionBinding<CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> {
  readonly identity=base; revision="r0"; captures=0; calls:BindingOperation<CommandBatch>[]=[]; releases=0; detaches=0; subscribes=0;
  listener?: (event:BindingDelivery<CompactDeliveryV1>)=>void;
  capture(){ this.captures++; return {context:{...base,revision:this.revision},value:{rootChildIds:["P","Q"],
    blocks:[paragraph("P",this.revision==="r0"?"ink":"ink!"),paragraph("Q","sky")]}}; }
  invoke(request:BindingOperation<CommandBatch>){ same(this.revision,"r0");same(request,{context:base,command:batch});
    this.calls.push(request);this.revision="r1";return changed; }
  subscribe(listener:(event:BindingDelivery<CompactDeliveryV1>)=>void){this.subscribes++;this.listener=listener;
    return ()=>{this.detaches++;this.listener=undefined;};}
  duplicate(){same(this.revision,"r1");required(this.listener)({context:next,value:{version:"sdk-compact-v1",baseRevision:"r0",changes:changed.changes}});}
  release(){this.releases++;}
}
function defer<T>(){let resolve!: (value:T)=>void;const promise=new Promise<T>(r=>{resolve=r;});return {promise,resolve};}
const turn=()=>new Promise<void>(r=>setTimeout(r,0));
const frozen = (value:unknown):boolean => !value || typeof value!=="object" || (Object.isFrozen(value)&&Object.values(value).every(frozen));

async function run(scenario:string,descriptorSourceSha256:string){
  const root=required(document.querySelector<HTMLElement>("#editing-host"));
  const slot=required(document.querySelector<HTMLElement>("#decoration-slot"));
  const sentinel=required(document.querySelector<HTMLElement>("#slot-sentinel"));
  const control=required(document.querySelector<HTMLButtonElement>("#control"));
  const port=new Recording();let opens=0;
  const factory:BindingFactory<null,CommandBatch,BindingCommandReply,ProjectionSnapshot,CompactDeliveryV1> = {
    contract:SDK_SESSION_CONTRACT,profile:scope.bindingProfile,open:()=>{opens++;return port;}};
  const owner=Object.freeze({}),otherOwner=Object.freeze({});
  const capabilities:ExtensionBindingCapabilities={scope,blocks:["paragraph","heading"],operations:["replace-text"],codecDirections:[],
    presentation:[{target:"example.dom-decoration",owner}]};
  const callbacks:unknown[]=[];const projections:ParagraphDecorationProjection[]=[];
  let stream:Awaited<ReturnType<typeof attachChanges>>;let badge:HTMLSpanElement|null=null;
  let container:HTMLElement|null=null;let containerIdentity=true;let copied=true;let projectionFrozen=true;
  function note(value:ParagraphDecorationProjection){
    projections.push(value);
    projectionFrozen&&=frozen(value);
    const original=required(stream.view?.blocks.find(b=>b.id==="P"));
    copied&&=value.context!==stream.context&&value.block!==original&&value.block.markRuns!==original.markRuns
      &&value.block.properties!==original.properties&&value.block.childIds!==original.childIds;
  }
  const controller={
    mount(child:HTMLElement){callbacks.push("mount");container=child;badge=document.createElement("span");badge.textContent="Note: "+required(projections.at(-1)).block.text;
      child.append(badge);
      if(scenario==="container-mutated"){child.contentEditable="true";child.removeAttribute("data-solace-dom-decoration");}
      if(scenario==="mount-throw")throw Error("private mount detail");},
    update(value:ParagraphDecorationProjection){callbacks.push("update");note(value);containerIdentity&&=required(badge).parentNode===container;
      required(badge).textContent="Note: "+value.block.text;if(scenario==="update-throw")throw Error("private update detail");},
    dispose(){callbacks.push("dispose");badge?.remove();if(scenario==="dispose-throw")throw Error("private dispose detail");},
  };
  const delayed=defer<typeof controller>();
  const present=(value:unknown):unknown=>{
    callbacks.push("present");const data=value as ParagraphDecorationProjection;note(data);
    if(scenario==="present-throw")throw Error("private presentation detail");
    if(scenario==="invalid-controller")return {mount(){callbacks.push("forbidden-invalid-mount");}};
    if(scenario.startsWith("deferred-"))return delayed.promise;
    return controller;
  };
  const descriptor:ExtensionManifest={id:"example.annotation",revision:1,api:{major:1,minimumMinor:0,maximumMinor:0},
    origin:{kind:"custom",maintainer:"original synthetic fixture",sourceSha256:descriptorSourceSha256},compatibility:scope,blocks:[],commands:[],
    renderers:[{id:"example.annotation.note",blockType:"paragraph",target:"example.dom-decoration",present},
      {id:"example.annotation.heading",blockType:"heading",target:"example.dom-decoration",present}],codecs:[]};
  const registered=registerExtensions(factory,capabilities,[descriptor]);
  if(registered.kind!=="registered")throw Error("actual registration refused");
  const session=await openRegisteredSession(registered.registry,{kind:"open",documentId:base.documentId,input:null});
  const surface=mountDom(root,session,{projection:"keyed-unmarked"});await surface.ready;
  stream=await attachChanges(session);same(surface.state,"ready");same(stream.context,base);
  const p=required(surface.element.querySelector<HTMLElement>('[data-solace-block-id="P"]'));
  const q=required(surface.element.querySelector<HTMLElement>('[data-solace-block-id="Q"]'));
  const pText=required(p.firstChild) as Text,qText=required(q.firstChild) as Text;
  control.focus();const selection=required(document.getSelection());selection.setBaseAndExtent(qText,2,qText,1);
  let preflightInspects=0;let attached:DecorationAttachment|null=null;let refusal:string|null=null;let secondRefusal:string|null=null;let result:unknown=null;
  const stages:unknown[]=[];
  function observe(id:string){
    // An explicit reader checkpoint is intentionally before collecting
    // the actual decoration DOM. It does not claim immediate detection of
    // unobserved mutations in unrelated editor descendants.
    const state=attached?.state??null;
    const own=slot.querySelector("[data-solace-dom-decoration]");
    const sel=document.getSelection();
    stages.push({id,state,diagnostic:attached?.diagnostic??null,cleanupFailed:attached?.cleanupFailed??false,
      refusal,secondRefusal,callbacks:[...callbacks],projections:structuredClone(projections),projectionFrozen,copied,containerIdentity,
      ownChildren:slot.querySelectorAll("[data-solace-dom-decoration]").length,decorationText:own?.textContent??null,
      fallbackRole:own?.querySelector("[role=status]")?.getAttribute("role")??(own?.getAttribute("role")??null),
      ownChildIdentity:own===null?null:own===container,acquiredContainerConnected:container?.isConnected??false,
      acquiredContainerParentIsSlot:container?.parentNode===slot,ownedContainerStillInSlot:container?.parentNode===slot,slotChildElementCount:slot.childElementCount,slotConnected:slot.isConnected,surfaceConnected:surface.element.isConnected,
      sentinelSame:slot.querySelector("#slot-sentinel")===sentinel,sentinelText:sentinel.textContent,siblingControlSame:document.querySelector("#control")===control,
      focusedControl:document.activeElement===control,pSame:p.firstChild===pText,qSame:q.firstChild===qText,pText:pText.data,qText:qText.data,
      selection:{anchorQ:sel?.anchorNode===qText,focusQ:sel?.focusNode===qText,anchorOffset:sel?.anchorOffset??null,focusOffset:sel?.focusOffset??null},
      surfaceState:surface.state,surfaceContext:surface.context,surfaceEditable:surface.editable,actualContentEditable:surface.element.isContentEditable,streamState:stream.state,streamContext:stream.context,streamView:structuredClone(stream.view),
      authorityRevision:port.revision,opens,captures:port.captures,subscribes:port.subscribes,preflightInspects,invokes:structuredClone(port.calls),detaches:port.detaches,releases:port.releases,
      commandResult:result});
  }
  observe("before");
  // A wrong owner or descriptor must refuse before inspecting even a
  // caller-supplied surface getter. Genuine surface observations stay separate.
  const candidateSurface=["foreign-owner","unknown-renderer","wrong-descriptor"].includes(scenario)
    ?new Proxy(surface,{get(){preflightInspects++;throw Error("unauthorized surface inspection");}}):surface;
  const disposition=attachRegisteredParagraphDecoration(scenario==="inside-surface"?p:slot,registered.registry,
    scenario==="foreign-owner"?otherOwner:owner,
    scenario==="unknown-renderer"?"example.annotation.unknown":scenario==="wrong-descriptor"?"example.annotation.heading":"example.annotation.note",
    session,candidateSurface,scenario==="missing-block"?"missing":"P");
  if(disposition.kind==="refused"){refusal=disposition.reason;observe("refused");}
  else {
    attached=disposition.attachment;
    if(scenario.startsWith("deferred-")){
      for(let i=0;i<16&&!callbacks.includes("present");i++)await turn();
      observe("pending");
      if(scenario==="deferred-root-removed"){root.remove();await turn();observe("revoked");}
      if(scenario==="deferred-slot-removed"){slot.remove();await turn();observe("revoked");}
      if(scenario==="deferred-stale"){result=await submitBatch(session,batch);await turn();observe("revoked");}
      delayed.resolve(controller);await turn();await attached.settled;await turn();observe("settled");
    } else {
      await attached.settled;await turn();observe("settled");
      if(scenario==="dirty-native-text"){
        // Actual unowned browser Text mutation, no SDK operation; the
        // genuine DOM adapter fences itself. Explicit decoration checkpoint
        // must retire its stale presentation without touching this Text.
        pText.data="foreign ink";await turn();observe("dirty-state-check");
      }
      if(scenario==="duplicate-slot"){
        const second=attachRegisteredParagraphDecoration(slot,registered.registry,owner,"example.annotation.note",session,surface,"P");
        if(second.kind==="refused")secondRefusal=second.reason;else second.attachment.dispose();
        observe("duplicate-slot");
      }
      if(scenario==="success"||scenario==="update-throw"){
        result=await submitBatch(session,batch);await turn();observe("updated");
        if(scenario==="success"){port.duplicate();await turn();observe("duplicate");}
      }
    }
    attached.dispose();attached.dispose();await turn();observe("disposed");
  }
  surface.dispose();await session.dispose();
  return {scenario,registry:{contract:registered.registry.contract,compatibility:registered.registry.compatibility,extensions:registered.registry.extensions},stages,closed:{opens,subscribes:port.subscribes,captures:port.captures,invokes:port.calls.length,detaches:port.detaches,releases:port.releases,
    sessionState:session.state,ownedDecoration:slot.querySelectorAll("[data-solace-dom-decoration]").length}};
}
declare global { interface Window { rendererFixture:{run:typeof run} } }
window.rendererFixture={run};
