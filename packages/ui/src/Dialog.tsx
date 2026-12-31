import { useRef, useState, type ReactNode } from "react";
import {
  Dialog as SdkDialog, DialogTrigger, DialogBackdrop, DialogContent,
  DialogTitle, DialogDescription, DialogClose, type DialogOpenChangeDetails,
} from "@ui-sdk/react/dialog";
import {
  AlertDialog as SdkAlertDialog, AlertDialogTrigger, AlertDialogBackdrop,
  AlertDialogContent, AlertDialogTitle, AlertDialogDescription, AlertDialogClose,
} from "@ui-sdk/react/alert-dialog";

export type DialogRequest =
  | Readonly<{ kind: "open" }>
  | Readonly<{ kind: "cancel"; via: "explicit" | "escape" }>
  | Readonly<{ kind: "confirm" }>
  | Readonly<{ kind: "dismiss"; via: "parent-close" }>;

export type DialogProps = Readonly<{
  open: boolean;
  intent: "neutral" | "destructive";
  /** Null removes the invocation without removing the controlled dialog. */
  triggerLabel: string | null;
  title: string;
  description: string;
  cancelLabel: string;
  confirmLabel: string;
  /** Escape is optional; the explicit cancel action always remains available. */
  cancellable: boolean;
  /** Host-owned connected fallback for an invocation that no longer exists. */
  fallbackFocus: () => HTMLElement | null;
  onRequest: (request: DialogRequest) => void;
  /** Optional nested host controls (for example, a second confirmation). */
  children?: ReactNode;
}>;

function validate(props: DialogProps): void {
  const valid = (s: unknown) => typeof s === "string" && s.trim().length > 0;
  if (props.intent !== "neutral" && props.intent !== "destructive") {
    throw new TypeError("Solace dialog requires a supported intent");
  }
  if (props.triggerLabel !== null && !valid(props.triggerLabel)) {
    throw new TypeError("Solace dialog requires a meaningful trigger");
  }
  if (![props.title, props.description, props.cancelLabel, props.confirmLabel].every(valid)
      || props.cancelLabel.trim() === props.confirmLabel.trim()) {
    throw new TypeError("Solace dialog requires distinct labeled choices and description");
  }
  if (typeof props.open !== "boolean" || typeof props.cancellable !== "boolean"
      || typeof props.fallbackFocus !== "function" || typeof props.onRequest !== "function") {
    throw new TypeError("Solace dialog requires controlled host state and fallback focus");
  }
}

function available(element: HTMLElement | null): element is HTMLElement {
  if (!element || !element.isConnected
      || element.matches(":disabled,[aria-disabled='true']")
      || element.closest("[hidden]") || element.getClientRects().length === 0) return false;
  // A rendered rectangle is not proof that a host focus target is visible.
  // Do not reject SDK-owned temporary modal inert during its close sequence.
  return element.ownerDocument.defaultView?.getComputedStyle(element).visibility === "visible";
}

function fromButton(event: Event | undefined, button: HTMLButtonElement | null): boolean {
  // Only the actual named control proposes a human choice. This is a UI
  // interaction rule, not an authorization boundary for hostile host code.
  return !!event?.isTrusted && !!button && button.isConnected
    && event.target instanceof Node && button.contains(event.target);
}

/** Explicit confirmation requests, never workspace or editor operations. SDK
 * owns native modal modality, dismissal, nested stack and focus restoration. */
export function Dialog(props: DialogProps) {
  validate(props);
  const { open, intent, triggerLabel, title, description, cancelLabel, confirmLabel,
    cancellable, fallbackFocus, onRequest, children } = props;
  const [portal, setPortal] = useState<HTMLDivElement | null>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  const confirm = useRef<HTMLButtonElement>(null);

  const onOpenChange = (next: boolean, details: DialogOpenChangeDetails) => {
    if (next && details.reason === "trigger-press" && fromButton(details.event, trigger.current)) {
      onRequest({ kind: "open" });
    } else if (!next && details.reason === "close-press" && details.returnValue === "cancel"
               && fromButton(details.event, cancel.current)) {
      onRequest({ kind: "cancel", via: "explicit" });
    } else if (!next && details.reason === "close-press" && details.returnValue === "confirm"
               && fromButton(details.event, confirm.current)) {
      onRequest({ kind: "confirm" });
    } else if (!next && details.reason === "escape-key" && cancellable
               && details.event?.isTrusted && details.event.key === "Escape") {
      onRequest({ kind: "cancel", via: "escape" });
    } else if (!next && details.reason === "parent-close") {
      onRequest({ kind: "dismiss", via: "parent-close" });
    } else {
      // No imperative agent, outside press, arbitrary synthetic click or
      // unknown dialog return value is converted into a host choice.
      details.cancel();
    }
  };
  const initialFocus = () => cancel.current;
  const finalFocus = () => {
    if (available(trigger.current)) return trigger.current;
    const fallback = fallbackFocus();
    return available(fallback) ? fallback : null;
  };
  // Wait for our own theme-scoped portal before opening. A closed server
  // render and first hydrated render never create a body-level popup.
  const common = { open: open && portal !== null, dismissible: cancellable,
    onOpenChange, container: portal ?? undefined, presentation: "dialog" as const };
  const destructive = intent === "destructive";
  const Trigger = destructive ? AlertDialogTrigger : DialogTrigger;
  const Backdrop = destructive ? AlertDialogBackdrop : DialogBackdrop;
  const Content = destructive ? AlertDialogContent : DialogContent;
  const Title = destructive ? AlertDialogTitle : DialogTitle;
  const Description = destructive ? AlertDialogDescription : DialogDescription;
  const Close = destructive ? AlertDialogClose : DialogClose;
  const parts = <>
    {triggerLabel !== null && <Trigger ref={trigger} className="solace-dialog-action">{triggerLabel}</Trigger>}
    {portal !== null && <>
      <Backdrop className="solace-dialog-backdrop" />
      <Content initialFocus={initialFocus} finalFocus={finalFocus} className="solace-dialog-content">
        <Title>{title}</Title>
        <Description>{description}</Description>
        {children}
        <div className="solace-dialog-choices">
          <Close ref={cancel} value="cancel" className="solace-dialog-action"> {cancelLabel}</Close>
          <Close ref={confirm} value="confirm" className="solace-dialog-action" data-solace-confirm={intent}>
            {destructive && <span data-solace-dialog-cue="" aria-hidden="true">!</span>}
            {confirmLabel}
          </Close>
        </div>
      </Content>
    </>}
  </>;
  return <div data-solace-dialog-intent={intent}>
    <div ref={setPortal} data-solace-dialog-portal="" />
    {destructive
      ? <SdkAlertDialog open={common.open} dismissible={common.dismissible}
          onOpenChange={common.onOpenChange} container={common.container}>{parts}</SdkAlertDialog>
      : <SdkDialog {...common} modal={true} closeOnOutsidePress={false}>{parts}</SdkDialog>}
  </div>;
}
