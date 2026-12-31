// Explicit, read-only selection mapping for the current known keyed owner.
// The checked SDK reader owns grapheme semantics. This is not an alternative
// browser text index, editing authority, or process-wide selection listener.
import { observeSelection, type BindingContext, type CommandEndpoint, type CommandSelection,
  type CompactSelection, type MappedEndpoint, type ProjectionSnapshot, type SelectionObserver,
  type SelectionReadDiagnostic, type SelectionReadReason, type SelectionStateReader } from "../../sdk/src/index.js";
import { claimKeyedSelectionOwner, type DomAttachment, type KeyedSelectionAccess } from "./mount.js";
import type { KeyedSelectionLeaf } from "./reconcile.js";

type Affinity = "before" | "after";
export type DomPoint = Readonly<{ node: Node; utf16Offset: number; affinity: Affinity }>;
export type PortablePoint = Readonly<{ blockId: string; utf8Byte: number; affinity: Affinity }>;
type Endpoints<T> = Readonly<{ kind: "caret"; endpoint: T }> | Readonly<{ kind: "range"; anchor: T; focus: T }>;
export type DomSelectionInput = Endpoints<DomPoint>;
export type PortableSelection = Endpoints<PortablePoint>;
export type NativeAffinities = Readonly<{ kind: "caret"; affinity: Affinity }>
  | Readonly<{ kind: "range"; anchorAffinity: Affinity; focusAffinity: Affinity }>;
type Mapped = Extract<CompactSelection, { kind: "mapped-caret" | "mapped-range" }>;
/** Readable portable accepted coordinates; only this mapper's genuine current
 * object identity authorizes native restoration. A structural copy is not a token. */
export type DomMappingToken = Readonly<{ context: BindingContext; selection: Mapped }>;
type LocalReason = "disposed" | "not-ready" | "invalid-input" | "not-owned-text" | "not-scalar-boundary"
  | "stale-revision-or-view" | "unowned-token" | "native-restore-refused";
type LocalRefused = Readonly<{ kind: "local-refused"; reason: LocalReason }>;
type ReplyRefused = Readonly<{ kind: "reply-refused"; reason: "unexpected-selection" | "unexpected-adjustment" | "mechanical-coordinate-mismatch" | "direction-mismatch" }>;
type StaleRefused = Readonly<{ kind: "stale-read-refused"; reason: "stale-revision-or-view" | "stale-native-position" }>;
export type DomMapResult = Readonly<{ kind: "mapped"; token: DomMappingToken }> | LocalRefused | ReplyRefused | StaleRefused
  | Readonly<{ kind: "authority-refused"; diagnostic: SelectionReadDiagnostic }>
  | Readonly<{ kind: "host-refused"; reason: SelectionReadReason }>;
export type DomRestoreResult = Readonly<{ kind: "restored"; context: BindingContext; selection: Mapped }> | LocalRefused;
export interface DomSelectionMapper {
  /** Map an exact explicit registered native Text position (no Selection guessing). */
  mapDom(selection: DomSelectionInput): Promise<DomMapResult>;
  /** Capture actual owner-document Selection with explicit logical affinities. */
  captureNative(affinities: NativeAffinities): Promise<DomMapResult>;
  /** Validate a current portable byte anchor through the same checked reader. */
  resolvePortable(context: BindingContext, selection: PortableSelection): Promise<DomMapResult>;
  /** Restore only a genuinely admitted, still-current mapping token. */
  restore(token: DomMappingToken): DomRestoreResult;
  dispose(): void;
}
export class DomSelectionMappingError extends Error {
  constructor(readonly code: "unsupported-mount" | "not-ready" | "already-attached" | "reader-attachment-refused") {
    super(code); this.name = "DomSelectionMappingError";
  }
}
const local = (reason: LocalReason): LocalRefused => Object.freeze({kind:"local-refused",reason});
const invalidReply = (reason: ReplyRefused["reason"]): ReplyRefused => Object.freeze({kind:"reply-refused",reason});
const stale = (reason: StaleRefused["reason"]): StaleRefused => Object.freeze({kind:"stale-read-refused",reason});
const same = (a: BindingContext,b: BindingContext) => a.documentId===b.documentId&&a.lineageId===b.lineageId&&a.revision===b.revision;
const affinity = (v: unknown): v is Affinity => v === "before" || v === "after";
const integer = (v: unknown): v is number => typeof v === "number" && Number.isSafeInteger(v) && v >= 0;
type Fields = Record<string,unknown>;
function fields(value:unknown, keys:readonly string[]):Fields|null {
  if(!value||typeof value!=="object"||Array.isArray(value)||![Object.prototype,null].includes(Object.getPrototypeOf(value)))return null;
  const own=Reflect.ownKeys(value);if(own.length!==keys.length||keys.some(k=>!own.includes(k)))return null;
  const out:Fields=Object.create(null);
  for(const key of keys){const d=Object.getOwnPropertyDescriptor(value,key);if(!d||!("value" in d)||!d.enumerable)return null;out[key]=d.value;}
  return out;
}
function kind(value:unknown):unknown {return value&&typeof value==="object"?Object.getOwnPropertyDescriptor(value,"kind")?.value:undefined;}
function readContext(value:unknown):BindingContext|null {
  const v=fields(value,["documentId","lineageId","revision"]);
  return v&&typeof v.documentId==="string"&&typeof v.lineageId==="string"&&typeof v.revision==="string"
    ? {documentId:v.documentId,lineageId:v.lineageId,revision:v.revision}:null;
}
type Unit = "utf16-code-unit" | "utf8-byte";
type Coordinates = Readonly<{ utf8Byte: number; utf16CodeUnit: number }>;
// Mechanical scalar conversion only, against the exact registered Text.
// No Intl/Unicode normalization or independent grapheme decision.
function mechanical(text:string,unit:Unit,position:number):Coordinates|null {
  if(!integer(position))return null;
  let bytes=0,units=0,found:Coordinates|null=position===0?{utf8Byte:0,utf16CodeUnit:0}:null;
  for(const scalar of text){
    const cp=scalar.codePointAt(0)!;if(cp>=0xd800&&cp<=0xdfff)return null;
    bytes+=cp<0x80?1:cp<0x800?2:cp<0x10000?3:4;units+=scalar.length;
    if((unit==="utf8-byte"?bytes:units)===position)found={utf8Byte:bytes,utf16CodeUnit:units};
  }
  return found;
}
type PreparedPoint = Readonly<{ leaf:KeyedSelectionLeaf; coordinates:Coordinates; affinity:Affinity; unit:Unit }>;
type Prepared = Endpoints<PreparedPoint>;
type Current = KeyedSelectionAccess & { readonly epoch:object };
type Native = Readonly<{ anchor:Node;focus:Node;anchorOffset:number;focusOffset:number;collapsed:boolean }>;
function native(element:HTMLElement):Native|null {
  const s=element.ownerDocument.getSelection();if(!s?.anchorNode||!s.focusNode)return null;
  return {anchor:s.anchorNode,focus:s.focusNode,anchorOffset:s.anchorOffset,focusOffset:s.focusOffset,collapsed:s.isCollapsed};
}
function sameNative(a:Native|null,b:Native|null){return !!a&&!!b&&a.anchor===b.anchor&&a.focus===b.focus&&a.anchorOffset===b.anchorOffset&&a.focusOffset===b.focusOffset&&a.collapsed===b.collapsed;}
function parse<T>(value:unknown,point:(p:unknown)=>T|LocalRefused):Endpoints<T>|LocalRefused {
  const tag=kind(value);
  if(tag==="caret"){
    const v=fields(value,["kind","endpoint"]);if(!v)return local("invalid-input");const e=point(v.endpoint);
    return isLocal(e)?e:{kind:"caret",endpoint:e};
  }
  if(tag==="range"){
    const v=fields(value,["kind","anchor","focus"]);if(!v)return local("invalid-input");const a=point(v.anchor);if(isLocal(a))return a;
    const f=point(v.focus);return isLocal(f)?f:{kind:"range",anchor:a,focus:f};
  }
  return local("invalid-input");
}
function isLocal(v:unknown):v is LocalRefused {return kind(v)==="local-refused";}
function direction(value:Extract<Prepared,{kind:"range"}>):"forward"|"backward"|"collapsed" {
  const a=value.anchor,f=value.focus;
  const order=a.leaf.index!==f.leaf.index?a.leaf.index-f.leaf.index:a.coordinates.utf16CodeUnit-f.coordinates.utf16CodeUnit;
  return order<0?"forward":order>0?"backward":"collapsed";
}
function endpoint(value:PreparedPoint):CommandEndpoint {
  return {blockId:value.leaf.blockId,offset:{unit:value.unit,position:value.unit==="utf8-byte"?value.coordinates.utf8Byte:value.coordinates.utf16CodeUnit},affinity:value.affinity};
}
function request(value:Prepared):CommandSelection {
  return value.kind==="caret"?{kind:"caret",endpoint:endpoint(value.endpoint)}:{kind:"range",anchor:endpoint(value.anchor),focus:endpoint(value.focus)};
}
function comparePoint(expected:PreparedPoint,actual:MappedEndpoint):ReplyRefused|null {
  if(actual.adjusted)return invalidReply("unexpected-adjustment");
  if(actual.blockId!==expected.leaf.blockId||actual.affinity!==expected.affinity||actual.utf8Byte!==expected.coordinates.utf8Byte
      ||actual.utf16CodeUnit!==expected.coordinates.utf16CodeUnit||actual.lastMechanicalByte!==expected.coordinates.utf8Byte)
    return invalidReply("mechanical-coordinate-mismatch");
  // The accepted Reader alone supplies grapheme validity and ordinal.
  return null;
}
function checkedMapped(expected:Prepared,actual:CompactSelection):Mapped|ReplyRefused {
  if(expected.kind==="caret"){
    if(actual.kind!=="mapped-caret")return invalidReply("unexpected-selection");
    return comparePoint(expected.endpoint,actual.endpoint)??actual;
  }
  if(actual.kind!=="mapped-range")return invalidReply("unexpected-selection");
  return comparePoint(expected.anchor,actual.anchor)??comparePoint(expected.focus,actual.focus)
    ??(actual.direction!==direction(expected)?invalidReply("direction-mismatch"):actual);
}
function sameLeaf(c:Current,p:PreparedPoint):boolean {
  const v=c.leafById(p.leaf.blockId);return !!v&&v.node===p.leaf.node&&v.text===p.leaf.text&&v.index===p.leaf.index;
}
function samePrepared(c:Current,p:Prepared){return p.kind==="caret"?sameLeaf(c,p.endpoint):sameLeaf(c,p.anchor)&&sameLeaf(c,p.focus);}

/** Open an explicit mapper on a ready, genuine keyed-unmarked mount. Its
 * only subscription is the accepted SDK selection reader's checked observer.
 * Retirement of that mount also disposes this observer. */
export function attachDomSelection(attachment:DomAttachment,reader:SelectionStateReader):DomSelectionMapper {
  let closed=false,observer:SelectionObserver|null=null,view:ProjectionSnapshot|null=null,epoch:object=Object.freeze({});
  const attempted=claimKeyedSelectionOwner(attachment,()=>dispose());
  if(attempted.kind!=="claimed")throw new DomSelectionMappingError(attempted.reason);
  const claim=attempted;
  const initial=claim.current();
  if(!initial){claim.release();throw new DomSelectionMappingError("not-ready");}
  try{observer=observeSelection(initial.stream,reader);}catch{claim.release();throw new DomSelectionMappingError("reader-attachment-refused");}
  const admitted=new WeakMap<DomMappingToken,object>();
  function current():Current|null {
    const access=closed?null:claim.current();
    if(access?.view!==view){view=access?.view??null;epoch=Object.freeze({});}
    return access?{...access,epoch}:null;
  }
  function unavailable():LocalRefused{return local(closed?"disposed":"not-ready");}
  function domPoint(c:Current,value:unknown):PreparedPoint|LocalRefused {
    const v=fields(value,["node","utf16Offset","affinity"]);if(!v||!integer(v.utf16Offset)||!affinity(v.affinity))return local("invalid-input");
    const win=c.element.ownerDocument.defaultView;
    if(!win||!(v.node instanceof win.Text)||v.node.ownerDocument!==c.element.ownerDocument)return local("not-owned-text");
    const leaf=c.leafByNode(v.node);if(!leaf)return local("not-owned-text");
    const coordinates=mechanical(leaf.text,"utf16-code-unit",v.utf16Offset);if(!coordinates)return local("not-scalar-boundary");
    return {leaf,coordinates,unit:"utf16-code-unit",affinity:v.affinity};
  }
  function portablePoint(c:Current,value:unknown):PreparedPoint|LocalRefused {
    const v=fields(value,["blockId","utf8Byte","affinity"]);if(!v||typeof v.blockId!=="string"||!integer(v.utf8Byte)||!affinity(v.affinity))return local("invalid-input");
    const leaf=c.leafById(v.blockId);if(!leaf)return local("not-owned-text");
    const coordinates=mechanical(leaf.text,"utf8-byte",v.utf8Byte);if(!coordinates)return local("not-scalar-boundary");
    return {leaf,coordinates,unit:"utf8-byte",affinity:v.affinity};
  }
  async function resolve(c:Current,prepared:Prepared,captured:Native|null):Promise<DomMapResult> {
    // No asynchronous host callback is installed in the stream. Each explicit
    // checked read can settle only against the same current admitted view.
    const start=current();if(!start||start.epoch!==c.epoch||!same(start.context,c.context)||!samePrepared(start,prepared))return stale("stale-revision-or-view");
    if(captured&&!sameNative(captured,native(c.element)))return stale("stale-native-position");
    const o=observer;if(!o)return unavailable();
    const result=await o.read({context:c.context,selection:request(prepared)});
    if(closed)return unavailable();
    const after=current();
    if(!after||after.epoch!==c.epoch||!same(after.context,c.context)||!samePrepared(after,prepared))return stale("stale-revision-or-view");
    if(captured&&!sameNative(captured,native(after.element)))return stale("stale-native-position");
    if(result.kind==="host-refused")return result.reason==="stale-read"?stale("stale-revision-or-view"):result;
    if(result.kind==="refused")return Object.freeze({kind:"authority-refused",diagnostic:result.diagnostic});
    const mapped=checkedMapped(prepared,result.selection);if(mapped.kind==="reply-refused")return mapped;
    const token:DomMappingToken=Object.freeze({context:result.context,selection:mapped});admitted.set(token,c.epoch);
    return Object.freeze({kind:"mapped",token});
  }
  function mappedPoint(c:Current,value:MappedEndpoint):PreparedPoint|null {
    const leaf=c.leafById(value.blockId);if(!leaf)return null;
    const coordinates=mechanical(leaf.text,"utf16-code-unit",value.utf16CodeUnit);if(!coordinates)return null;
    const p:PreparedPoint={leaf,coordinates,unit:"utf16-code-unit",affinity:value.affinity};
    return comparePoint(p,value)===null?p:null;
  }
  function dispose():void {if(closed)return;closed=true;view=null;epoch=Object.freeze({});observer?.dispose();observer=null;claim.release();}
  return Object.freeze({
    async mapDom(value:DomSelectionInput):Promise<DomMapResult>{
      const c=current();if(!c)return unavailable();
      let p:Prepared|LocalRefused;try{p=parse(value,v=>domPoint(c,v));}catch{return local("invalid-input");}
      return isLocal(p)?p:resolve(c,p,null);
    },
    async captureNative(affinities:NativeAffinities):Promise<DomMapResult>{
      const c=current();if(!c)return unavailable();const s=native(c.element);if(!s)return local("invalid-input");
      let p:Prepared|LocalRefused;
      try{
        const tag=kind(affinities);
        if(tag==="caret"&&s.collapsed){const a=fields(affinities,["kind","affinity"]);if(!a)return local("invalid-input");
          p=parse({kind:"caret",endpoint:{node:s.anchor,utf16Offset:s.anchorOffset,affinity:a.affinity}},v=>domPoint(c,v));}
        else if(tag==="range"&&!s.collapsed){const a=fields(affinities,["kind","anchorAffinity","focusAffinity"]);if(!a)return local("invalid-input");
          p=parse({kind:"range",anchor:{node:s.anchor,utf16Offset:s.anchorOffset,affinity:a.anchorAffinity},focus:{node:s.focus,utf16Offset:s.focusOffset,affinity:a.focusAffinity}},v=>domPoint(c,v));}
        else return local("invalid-input");
      }catch{return local("invalid-input");}
      return isLocal(p)?p:resolve(c,p,s);
    },
    async resolvePortable(context:BindingContext,value:PortableSelection):Promise<DomMapResult>{
      const c=current();if(!c)return unavailable();let p:Prepared|LocalRefused;
      try{const got=readContext(context);if(!got)return local("invalid-input");if(!same(got,c.context))return local("stale-revision-or-view");
        p=parse(value,v=>portablePoint(c,v));}catch{return local("invalid-input");}
      return isLocal(p)?p:resolve(c,p,null);
    },
    restore(token:DomMappingToken):DomRestoreResult{
      const c=current();if(!c)return unavailable();const e=admitted.get(token);
      if(!e)return local("unowned-token");if(e!==c.epoch||!same(token.context,c.context))return local("stale-revision-or-view");
      const value=token.selection;
      const anchor=mappedPoint(c,value.kind==="mapped-caret"?value.endpoint:value.anchor);
      const focus=value.kind==="mapped-caret"?anchor:mappedPoint(c,value.focus);
      if(!anchor||!focus)return local("stale-revision-or-view");
      const next=current();if(!next||next.epoch!==e||!sameLeaf(next,anchor)||!sameLeaf(next,focus))return local("stale-revision-or-view");
      const selection=c.element.ownerDocument.getSelection();if(!selection)return local("native-restore-refused");
      try{
        const a=anchor.coordinates.utf16CodeUnit,f=focus.coordinates.utf16CodeUnit;
        if(value.kind==="mapped-caret")selection.collapse(anchor.leaf.node,a);
        else selection.setBaseAndExtent(anchor.leaf.node,a,focus.leaf.node,f);
        const expected:Native={anchor:anchor.leaf.node,focus:focus.leaf.node,anchorOffset:a,focusOffset:f,collapsed:anchor.leaf.node===focus.leaf.node&&a===f};
        if(!sameNative(expected,native(c.element)))return local("native-restore-refused");
      }catch{return local("native-restore-refused");}
      return Object.freeze({kind:"restored",context:token.context,selection:value});
    },
    dispose,
  });
}
