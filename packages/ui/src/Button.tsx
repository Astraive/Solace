import { Button as SdkButton } from "@ui-sdk/react/button";
import type { ReactNode } from "react";

export type ButtonVariant = "plain" | "solid" | "destructive";
export type CommonActionProps = Readonly<{
  variant?: ButtonVariant;
  disabled?: boolean;
  busy?: boolean;
  pendingLabel?: string;
  descriptionId?: string;
  onAction: () => void | Promise<void>;
}>;

/** A visible action label is required. The optional glyph is decorative only. */
export type ButtonProps = CommonActionProps & Readonly<{
  label: string;
  icon?: ReactNode;
}>;

function nonblank(value: string, name: string): string {
  if (typeof value !== "string" || !value.trim()) {
    throw new TypeError("Solace button requires a nonblank " + name);
  }
  return value;
}

// Source-internal shared primitive; no raw SDK props, render escape or event
// adapter is exposed through the web-only public entry.
type ActionButtonProps = CommonActionProps & Readonly<{
  name: string;
  icon?: ReactNode;
  iconOnly: boolean;
}>;

export function ActionButton({
  name, icon, iconOnly, variant = "plain", disabled = false, busy = false,
  pendingLabel = "Working…", descriptionId, onAction,
}: ActionButtonProps) {
  nonblank(name, iconOnly ? "name" : "label");
  nonblank(pendingLabel, "pending label");
  if (descriptionId !== undefined) nonblank(descriptionId, "description ID");
  if (iconOnly && (icon == null || typeof icon === "boolean" || icon === "")) {
    throw new TypeError("Solace icon button requires a decorative slot");
  }
  // The SDK owns Promise-driven pending, native activation and delayed
  // announcement. Host-controlled busy is a distinct disabled-but-focusable
  // state, unless native disabled takes precedence.
  const hostBusy = busy && !disabled;
  return (
    <span className="solace-action-shell">
      <SdkButton
        type="button"
        className="solace-action"
        data-solace-variant={variant}
        data-solace-icon-only={iconOnly || undefined}
        data-solace-external-busy={hostBusy || undefined}
        disabled={disabled || busy}
        focusableWhenDisabled={hostBusy}
        aria-label={iconOnly ? name : undefined}
        aria-describedby={descriptionId}
        {...(hostBusy ? { "aria-busy": true } : {})}
        pendingAnnouncement={hostBusy ? "" : pendingLabel}
        onClick={() => {
          if (disabled || busy) return;
          return onAction();
        }}
      >
        {variant === "destructive" &&
          <span data-solace-destructive-cue aria-hidden="true">!</span>}
        {icon != null &&
          <span data-solace-icon inert aria-hidden="true">{icon}</span>}
        {!iconOnly && <span data-solace-label>{name}</span>}
        <span data-solace-pending-cue aria-hidden="true">{pendingLabel}</span>
      </SdkButton>
      {/* A separate stable region is used only for externally controlled
          busy. Internal Promise pending uses the SDK's own status region. */}
      <span className="solace-action-status" role="status">
        {hostBusy ? pendingLabel : ""}
      </span>
    </span>
  );
}

export function Button({ label, ...props }: ButtonProps) {
  return <ActionButton {...props} name={label} iconOnly={false} />;
}
