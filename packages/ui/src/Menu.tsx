import { Menu as SdkMenu, MenuTrigger, MenuContent, MenuGroup, MenuGroupLabel, MenuSeparator } from "@ui-sdk/react/menu";
import { Fragment, useLayoutEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type FocusEvent as ReactFocusEvent } from "react";
import { CommandMenuItem, type MenuCommandDescriptor } from "./MenuItem";
export type { MenuCommandDescriptor } from "./MenuItem";

export type MenuGroupDescriptor = Readonly<{ id: string; label: string; items: readonly MenuCommandDescriptor[] }>;
export type MenuProps = Readonly<{
  label: string;
  groups: readonly MenuGroupDescriptor[];
  /** A removed trigger revokes this local open occurrence. */
  anchorAvailable?: boolean;
  /** Consumer-owned local action proposal, never an editor command. */
  onAction: (id: string) => void;
}>;
type Owner = Readonly<{ trigger: HTMLButtonElement; host: HTMLDivElement; theme: Element }>;
type Restore = Readonly<{ owner: Owner; panel: HTMLElement | null }>;
type KeyWitness = Readonly<{ owner:Owner; row:Element; id:string; event:KeyboardEvent }>;
type SelectionWitness = Readonly<{ owner:Owner; id:string; event:Event; source:string }>;
const themeSelector = "[data-solace-theme]";
function text(value: unknown): value is string {
  return typeof value==="string" && !!value.trim() && value.length<=128;
}
function id(value: unknown): value is string {
  return typeof value==="string" && /^[A-Za-z][A-Za-z0-9_-]{0,127}$/.test(value);
}
function validate(props: MenuProps): Map<string,MenuCommandDescriptor> {
  if (!text(props.label) || typeof props.onAction!=="function" ||
      (props.anchorAvailable!==undefined && typeof props.anchorAvailable!=="boolean") ||
      !Array.isArray(props.groups) || props.groups.length<1 || props.groups.length>16) {
    throw new TypeError("Solace menu requires a named finite action collection");
  }
  const groups=new Set<string>(),items=new Map<string,MenuCommandDescriptor>();
  for (const group of props.groups) {
    if (!group || !id(group.id) || groups.has(group.id) || !text(group.label) ||
        !Array.isArray(group.items) || group.items.length<1) throw new TypeError("Solace menu requires distinct named groups");
    groups.add(group.id);
    for (const item of group.items) {
      if (!item || !id(item.id) || items.has(item.id) || !text(item.label) ||
          (item.disabled!==undefined && typeof item.disabled!=="boolean") || items.size>=64) {
        throw new TypeError("Solace menu requires distinct named actions");
      }
      items.set(item.id,item);
    }
  }
  return items;
}
function validTrigger(button: HTMLButtonElement) {
  return button.isConnected && !button.disabled && button.ownerDocument.defaultView?.getComputedStyle(button).visibility==="visible"
    && button.getClientRects().length>0 && !button.closest('[hidden],[inert],[aria-hidden="true"]');
}
function stillOwned(owner: Owner, trigger: HTMLButtonElement|null, host: HTMLDivElement|null) {
  const theme=owner.theme.getAttribute("data-solace-theme");
  return trigger===owner.trigger && host===owner.host && (theme==="light"||theme==="dark") &&
    validTrigger(owner.trigger) && owner.host.isConnected && owner.host.ownerDocument===owner.trigger.ownerDocument
    && owner.trigger.closest(themeSelector)===owner.theme && owner.host.closest(themeSelector)===owner.theme
    && !owner.host.closest('[hidden],[inert],[aria-hidden="true"]');
}

/** One finite local non-modal command menu. No document, agent, shortcut,
 * arbitrary controller/anchor or nested interactive content is exposed. */
export function Menu({ label, groups, onAction, anchorAvailable=true }: MenuProps) {
  const items=validate({label,groups,onAction,anchorAvailable});
  const trigger=useRef<HTMLButtonElement>(null), localHost=useRef<HTMLDivElement>(null), panel=useRef<HTMLDivElement>(null);
  const opened=useRef<Owner|null>(null), generation=useRef<Owner|null>(null);
  const activated=useRef<Owner|null>(null), pending=useRef<Restore|null>(null);
  const keyboard=useRef<KeyWitness|null>(null), selection=useRef<SelectionWitness|null>(null);
  const pointerInitial=useRef<Owner|null>(null);
  const [state,setState]=useState<Readonly<{open:boolean;owner:Owner|null}>>({open:false,owner:null});
  function revoke(owner:Owner) {
    if(opened.current!==owner)return;
    opened.current=null;pending.current=null;keyboard.current=null;selection.current=null;pointerInitial.current=null;setState({open:false,owner});
  }
  useLayoutEffect(()=>{
    const owner=opened.current;
    if (!owner) return;
    if(!anchorAvailable || !stillOwned(owner,trigger.current,localHost.current)){revoke(owner);return;}
    const doc=owner.trigger.ownerDocument, Observer=doc.defaultView?.MutationObserver;
    if(!Observer)return;
    const check=()=>{if(!stillOwned(owner,trigger.current,localHost.current))revoke(owner);};
    const tree=new Observer(check);tree.observe(doc.documentElement,{childList:true,subtree:true});
    const attrs=new Observer(check), seen=new Set<Element>();
    for(const e of [owner.trigger,owner.host]){
      for(let x:Element|null=e;x;x=x.parentElement)seen.add(x);
    }
    for(const e of seen)attrs.observe(e,{attributes:true,attributeFilter:["hidden","inert","disabled","aria-hidden","data-solace-theme","class","style"]});
    return()=>{tree.disconnect();attrs.disconnect();};
  },[state.open,state.owner,anchorAvailable]);
  useLayoutEffect(()=>()=>{opened.current=null;generation.current=null;activated.current=null;pending.current=null;keyboard.current=null;selection.current=null;pointerInitial.current=null;},[]);
  function pointerPanelFocus(event:ReactFocusEvent<HTMLDivElement>) {
    const owner=pointerInitial.current,popup=panel.current;
    if(!owner||opened.current!==owner||!popup||!(event.target instanceof Element)||!popup.contains(event.target))return;
    // The pinned mouse-press route focuses the menu content rather than an
    // item. Consume the same opening occurrence only on this actual native
    // focus entry; never schedule a later focus or set the vendor's marker.
    pointerInitial.current=null;
    if(!event.nativeEvent.isTrusted||event.target!==popup||owner.trigger.ownerDocument.activeElement!==popup||
        !owner.host.contains(popup)||!stillOwned(owner,trigger.current,localHost.current))return;
    const first=[...popup.querySelectorAll<HTMLElement>('[role="menuitem"][data-solace-menu-id]')].find(row=>{
      const id=row.getAttribute("data-solace-menu-id"),item=id?items.get(id):undefined;
      return !!item&&!item.disabled&&row.isConnected&&row.ownerDocument===owner.trigger.ownerDocument&&
        !row.hasAttribute("data-solace-menu-disabled")&&row.getAttribute("aria-disabled")!=="true"&&
        row.getClientRects().length>0&&row.ownerDocument.defaultView?.getComputedStyle(row).visibility==="visible"&&
        !row.closest('[hidden],[inert],[aria-hidden="true"]');
    });
    // A fully unavailable list leaves the real menu content focused.
    first?.focus({preventScroll:true});
  }
  function captureKey(event:ReactKeyboardEvent<HTMLDivElement>) {
    keyboard.current=null;
    const native=event.nativeEvent,owner=opened.current,target=native.target;
    if(!owner||activated.current===owner||!native.isTrusted||native.defaultPrevented||native.repeat||native.isComposing||
        (native.key!=="Enter"&&native.key!==" ")||native.altKey||native.ctrlKey||native.metaKey||native.shiftKey||
        !(target instanceof Element)||!panel.current?.contains(target)||!stillOwned(owner,trigger.current,localHost.current))return;
    const row=target.closest("[data-solace-menu-id][data-highlighted]"), key=row?.getAttribute("data-solace-menu-id");
    if(!row||!key||!items.has(key)||items.get(key)?.disabled||row!==owner.trigger.ownerDocument.activeElement)return;
    const witness={owner,row,id:key,event:native};keyboard.current=witness;
    // The pinned vendor synchronously invokes withSource(keyboard, () =>
    // activeItem.click()) in the native portal host's bubble handler. Actual
    // browser microtasks run between propagation listeners, before that
    // handler. Retain for cleanup at the next task, but admit ONLY during
    // this same original native key's ongoing exact owner-host bubble.
    owner.trigger.ownerDocument.defaultView!.setTimeout(()=>{
      if(keyboard.current===witness)keyboard.current=null;
    },0);
  }
  function admitSelection(id:string,event:Event,source:string) {
    const owner=opened.current,target=event.target,row=target instanceof Element?target.closest("[data-solace-menu-id]"):null;
    if(!owner||activated.current===owner||selection.current||!row||row.getAttribute("data-solace-menu-id")!==id||
        !panel.current?.contains(row)||!items.has(id)||items.get(id)?.disabled||source==="agent"||source==="programmatic"||
        !stillOwned(owner,trigger.current,localHost.current))return false;
    if(!event.isTrusted){
      const witness=keyboard.current;keyboard.current=null;
      if(!witness||!witness.event.isTrusted||witness.event.eventPhase!==Event.BUBBLING_PHASE||
          witness.event.currentTarget!==owner.host||source!=="keyboard"||event.type!=="click"||
          !(event instanceof MouseEvent)||event.detail!==0||witness.owner!==owner||witness.id!==id||witness.row!==row||
          !row.hasAttribute("data-highlighted")||row!==owner.trigger.ownerDocument.activeElement)return false;
    }else keyboard.current=null;
    const admitted={owner,id,event,source};
    selection.current=admitted;
    queueMicrotask(()=>{if(selection.current===admitted)selection.current=null;});
    return true;
  }
  function restore() {
    const request=pending.current;pending.current=null;
    if(!request)return;
    queueMicrotask(()=>{
      const {owner,panel:prior}=request;
      if(opened.current||generation.current!==owner||!stillOwned(owner,trigger.current,localHost.current))return;
      const active=owner.trigger.ownerDocument.activeElement;
      if(active===owner.trigger)return;
      if(active&&active!==owner.trigger.ownerDocument.body&&!prior?.contains(active))return;
      owner.trigger.focus({preventScroll:true});
    });
  }
  return <div className="solace-menu-owner">
    <SdkMenu open={state.open&&anchorAvailable} modal={false} presentation="popover" loop={true} itemShortcuts={false}
      onAction={(value,details)=>{
        const owner=opened.current, item=items.get(value), event=details.event, admitted=selection.current;
        selection.current=null;
        if(!owner||activated.current===owner||!item||item.disabled||!event||!admitted||
            admitted.owner!==owner||admitted.id!==value||admitted.event!==event||admitted.source!==details.source||
            !stillOwned(owner,trigger.current,localHost.current))return;
        activated.current=owner;
        onAction(value);
      }}
      onOpenChange={(next,details)=>{
        if(next){
          const button=trigger.current,host=localHost.current,theme=button?.closest(themeSelector);
          if(opened.current||!anchorAvailable||!button||!host||!theme||details.reason!=="trigger-press"||!details.event?.isTrusted){
            details.cancel();return;
          }
          const owner={trigger:button,host,theme};
          if(!stillOwned(owner,button,host)){details.cancel();return;}
          opened.current=owner;generation.current=owner;activated.current=null;pending.current=null;keyboard.current=null;selection.current=null;
          const event=details.event;
          pointerInitial.current=event instanceof PointerEvent&&event.isTrusted&&event.type==="pointerdown"&&
            event.isPrimary&&event.pointerType==="mouse"&&event.button===0&&details.source==="mouse"&&
            event.target instanceof Node&&button.contains(event.target)?owner:null;
          setState({open:true,owner});
        }else{
          const owner=opened.current;if(!owner)return;
          opened.current=null;keyboard.current=null;selection.current=null;pointerInitial.current=null;
          const active=owner.trigger.ownerDocument.activeElement, prior=panel.current;
          pending.current=(details.reason==="escape-key"||(details.reason==="item-press"&&activated.current===owner))
            &&(!active||active===owner.trigger.ownerDocument.body||prior?.contains(active))?{owner,panel:prior}:null;
          setState({open:false,owner});
        }
      }}
      onOpenChangeComplete={next=>{if(!next&&!opened.current){restore();setState(s=>s.open||!s.owner?s:{open:false,owner:null});}}}>
      {anchorAvailable&&<MenuTrigger type="button" ref={trigger} className="solace-menu-trigger">{label}</MenuTrigger>}
      <div ref={localHost} className="solace-menu-local-host"/>
      {state.owner&&<MenuContent ref={panel} container={state.owner.host} finalFocus="none"
        side="bottom" align="start" sideOffset={8} collisionPadding={8} className="solace-menu-content" onKeyDownCapture={captureKey} onFocusCapture={pointerPanelFocus}>
        {groups.map((group,index)=><Fragment key={group.id}>
          {index>0&&<MenuSeparator className="solace-menu-separator"/>}
          <MenuGroup className="solace-menu-group"><MenuGroupLabel className="solace-menu-group-label">{group.label}</MenuGroupLabel>
            {group.items.map(item=><CommandMenuItem key={item.id} item={item} admit={admitSelection}/>)}
          </MenuGroup>
        </Fragment>)}
      </MenuContent>}
    </SdkMenu>
  </div>;
}
