import {
  Popover as SdkPopover, PopoverTrigger, PopoverContent,
  PopoverTitle, PopoverDescription, PopoverClose,
} from "@ui-sdk/react/popover";
import { useLayoutEffect, useRef, useState, type ReactNode } from "react";

export type PopoverProps = Readonly<{
  label: string;
  title: string;
  description?: string;
  closeLabel?: string;
  children?: ReactNode;
  disabled?: boolean;
  /** Removing this owned trigger closes its popover; a replacement does not reopen it. */
  anchorAvailable?: boolean;
  /** An alternate connected host in the exact same Solace theme scope. */
  portalHost?: HTMLElement | null;
}>;

type OwnedOpen = Readonly<{
  trigger: HTMLButtonElement;
  host: HTMLElement;
  theme: Element;
}>;
type Restore = Readonly<{ owner: OwnedOpen; panel: HTMLElement | null }>;

// Inspect the nearest owner itself; never skip an intervening malformed
// theme scope to borrow a more distant admitted ancestor.
const themeSelector = "[data-solace-theme]";
function admittedTheme(theme: Element): boolean {
  const value = theme.getAttribute("data-solace-theme");
  return value === "light" || value === "dark";
}
const excludedSelector = '[hidden], [inert], [aria-hidden="true"]';
function meaningful(value: string, name: string): string {
  if (typeof value !== "string" || !value.trim()) throw new TypeError("Solace popover requires a nonblank " + name);
  return value;
}
function validTrigger(element: HTMLButtonElement): boolean {
  return element.isConnected && !element.disabled && element.getAttribute("aria-disabled") !== "true"
    && element.tabIndex >= 0 && !element.closest(excludedSelector)
    && element.getClientRects().length > 0
    && element.ownerDocument.defaultView?.getComputedStyle(element).visibility === "visible";
}
function scopedHost(trigger: HTMLButtonElement, host: HTMLElement, theme: Element): boolean {
  return trigger.ownerDocument === host.ownerDocument && theme.isConnected && admittedTheme(theme)
    && trigger.closest(themeSelector) === theme && host.closest(themeSelector) === theme
    && host.isConnected && !trigger.contains(host) && !host.closest(excludedSelector);
}
function stillOwned(owner: OwnedOpen, trigger: HTMLButtonElement | null, host: HTMLElement | null): boolean {
  return trigger === owner.trigger && host === owner.host && validTrigger(owner.trigger)
    && scopedHost(owner.trigger, owner.host, owner.theme);
}

/** A scoped non-modal surface. No editor/agent action, arbitrary anchor,
 * vendor controller or modal escape hatch is exposed. The host owns children. */
export function Popover({ label, title, description, closeLabel = "Close", children,
  disabled = false, anchorAvailable = true, portalHost = null }: PopoverProps) {
  meaningful(label, "trigger label"); meaningful(title, "panel title"); meaningful(closeLabel, "close label");
  if (description !== undefined) meaningful(description, "description");
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const localHost = useRef<HTMLDivElement>(null);
  const opened = useRef<OwnedOpen | null>(null);
  const generation = useRef<OwnedOpen | null>(null);
  const pendingRestore = useRef<Restore | null>(null);
  // Keep the same host through close completion, never retarget an open or
  // exiting panel when a caller changes/removes its anchor or portal host.
  const [state, setState] = useState<Readonly<{ open: boolean; owner: OwnedOpen | null }>>({ open: false, owner: null });
  function closeWithoutRestore(owner: OwnedOpen) {
    if (opened.current !== owner) return;
    opened.current = null;
    pendingRestore.current = null;
    setState({ open: false, owner });
  }
  useLayoutEffect(() => {
    const owner = opened.current;
    if (!owner) return;
    if (!anchorAvailable || disabled || !stillOwned(owner, trigger.current, portalHost ?? localHost.current)) {
      closeWithoutRestore(owner); return;
    }
    // No document-wide focus lookup. One bounded observer pair while this
    // owner is open invalidates detached/reparented scope/host/trigger, or
    // an observed disabled/hidden ancestor. SDK still owns positioning.
    const doc = owner.trigger.ownerDocument;
    const Observer = doc.defaultView?.MutationObserver;
    if (!Observer) return;
    const check = () => {
      if (!stillOwned(owner, trigger.current, portalHost ?? localHost.current)) closeWithoutRestore(owner);
    };
    const tree = new Observer(check);
    tree.observe(doc.documentElement, { childList: true, subtree: true });
    const attrs = new Observer(check);
    const observed = new Set<Element>();
    for (const element of [owner.trigger, owner.host]) {
      for (let current: Element | null = element; current; current = current.parentElement) observed.add(current);
    }
    for (const element of observed) attrs.observe(element, { attributes: true,
      attributeFilter: ["hidden", "inert", "disabled", "aria-disabled", "aria-hidden", "data-solace-theme", "class", "style"] });
    return () => { tree.disconnect(); attrs.disconnect(); };
  }, [state.open, state.owner, anchorAvailable, disabled, portalHost]);
  useLayoutEffect(() => () => {
    // Unmount (including strict lifecycle checks) revokes a pending restore.
    opened.current = null; generation.current = null; pendingRestore.current = null;
  }, []);

  function restoreAfterClose() {
    const request = pendingRestore.current;
    pendingRestore.current = null;
    if (!request) return;
    // SDK has completed its own close. The only restoration we allow is
    // to the same captured, still-valid native button, with no nearest
    // fallback or document/selection manipulation. A later focus target wins.
    queueMicrotask(() => {
      const { owner, panel: priorPanel } = request;
      if (opened.current || generation.current !== owner || trigger.current !== owner.trigger
          || !validTrigger(owner.trigger) || !scopedHost(owner.trigger, owner.host, owner.theme)) return;
      const doc = owner.trigger.ownerDocument;
      const active = doc.activeElement;
      if (active === owner.trigger) return;
      if (active && active !== doc.body && !priorPanel?.contains(active)) return;
      owner.trigger.focus({ preventScroll: true });
    });
  }

  const shouldOpen = state.open && anchorAvailable && !disabled && state.owner !== null
    && state.owner.host === (portalHost ?? localHost.current);
  return <div className="solace-popover-owner" data-solace-popover-owner="">
    <SdkPopover open={shouldOpen} modal={false} presentation="popover" dismissible={true}
      onOpenChange={(next, details) => {
        if (next) {
          const button = trigger.current;
          const target = portalHost ?? localHost.current;
          const theme = button?.closest(themeSelector);
          if (opened.current || !anchorAvailable || disabled || !button || !target || !theme
              || !validTrigger(button) || !scopedHost(button, target, theme)) {
            details.cancel(); return;
          }
          const owner = Object.freeze({ trigger: button, host: target, theme });
          opened.current = owner; generation.current = owner; pendingRestore.current = null;
          setState({ open: true, owner });
        } else {
          const owner = opened.current;
          if (!owner) return;
          opened.current = null;
          const active = owner.trigger.ownerDocument.activeElement;
          const priorPanel = panel.current;
          pendingRestore.current = (details.reason === "escape-key" || details.reason === "close-press")
            && (!active || active === owner.trigger.ownerDocument.body || priorPanel?.contains(active))
            ? { owner, panel: priorPanel } : null;
          setState({ open: false, owner });
        }
      }}
      onOpenChangeComplete={next => {
        if (!next && !opened.current) {
          restoreAfterClose();
          setState(previous => previous.open || !previous.owner ? previous : { open: false, owner: null });
        }
      }}>
      {anchorAvailable && <PopoverTrigger ref={trigger} type="button" disabled={disabled}
        className="solace-popover-trigger">{label}</PopoverTrigger>}
      {/* Always supply one concrete local/approved host. An undefined SDK
          container could inherit a surrounding vendor popup's container. */}
      <div className="solace-popover-local-host" ref={localHost} data-solace-popover-local-host="" />
      {state.owner && <PopoverContent ref={panel} container={state.owner.host} side="bottom" align="start"
        sideOffset={8} collisionPadding={8} initialFocus="auto" finalFocus="none"
        className="solace-popover-panel">
        <PopoverTitle className="solace-popover-title">{title}</PopoverTitle>
        {description !== undefined && <PopoverDescription className="solace-popover-description">{description}</PopoverDescription>}
        <div className="solace-popover-body">{children}</div>
        <PopoverClose type="button" className="solace-popover-close">{closeLabel}</PopoverClose>
      </PopoverContent>}
    </SdkPopover>
  </div>;
}
