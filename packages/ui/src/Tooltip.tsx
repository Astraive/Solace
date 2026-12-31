import { Tooltip as SdkTooltip, TooltipTrigger, TooltipContent } from "@ui-sdk/react/tooltip";
import { useState } from "react";

export type TooltipSide = "top" | "right" | "bottom" | "left";
export type TooltipProps = Readonly<{
  /** Independently meaningful visible native action label. */
  label: string;
  /** Supplemental noninteractive text, never a replacement name. */
  hint: string;
  side?: TooltipSide;
  /** Intentional native click/keyboard activation only; host owns the action. */
  onAction: () => void;
}>;

function meaningful(value: string, maximum: number, name: string): string {
  if (typeof value !== "string" || !value.trim() || value.length > maximum) {
    throw new TypeError("Solace tooltip requires bounded nonblank " + name);
  }
  return value;
}

/** A scoped passive hint over one named native button. No raw SDK controller,
 * interactive hint content, shortcut binding, alternate anchor or touch mode. */
export function Tooltip({ label, hint, side = "top", onAction }: TooltipProps) {
  meaningful(label, 128, "label");
  meaningful(hint, 160, "supplemental hint");
  if (label.trim() === hint.trim() || (side !== "top" && side !== "right" && side !== "bottom" && side !== "left")
      || typeof onAction !== "function") {
    throw new TypeError("Solace tooltip requires a distinct hint, supported side and host action");
  }
  const [portal, setPortal] = useState<HTMLDivElement | null>(null);
  // Always use the explicitly local host within this wrapper's theme
  // ancestry. Until committed, there is no opened or body-level tooltip.
  return <div className="solace-tooltip-owner">
    <div ref={setPortal} className="solace-tooltip-local-host" />
    <SdkTooltip type="description" open={portal === null ? false : undefined}
      disabled={portal === null} toggleable={false} closeOnPress={true} delay={350} closeDelay={80}
      container={portal ?? undefined}
      onOpenChange={(next, details) => {
        // Vendor open actions are passive and receive no document/command
        // authority. Only the actual hover/focus paths may show the hint.
        if (next && (portal === null || (details.reason !== "trigger-hover" && details.reason !== "trigger-focus"))) {
          details.cancel();
        }
      }}>
      <TooltipTrigger type="button" className="solace-tooltip-trigger" onClick={event => {
        if (event.nativeEvent.isTrusted) onAction();
      }}>{label}</TooltipTrigger>
      {portal !== null && <TooltipContent side={side} sideOffset={8} collisionPadding={8}
        className="solace-tooltip-content">{hint}</TooltipContent>}
    </SdkTooltip>
  </div>;
}
