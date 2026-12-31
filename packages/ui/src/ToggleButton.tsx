import { Toggle as SdkToggle } from "@ui-sdk/react/toggle";
import { selectionCue, type SelectionControlProps } from "./selection-control";

export type ToggleButtonProps = SelectionControlProps;

/** Standalone pressed button; the host owns the state and command handling. */
export function ToggleButton({ label, state, disabled = false, onChange }: ToggleButtonProps) {
  const cue = selectionCue(label, state);
  return (
    <SdkToggle
      className="solace-selection-control"
      data-solace-selection-kind="toggle"
      data-solace-selection={cue.toLowerCase()}
      pressed={state}
      disabled={disabled}
      onPressedChange={next => {
        if (!disabled) onChange(next);
      }}
    >
      <span data-solace-selection-cue="" aria-hidden="true">{cue}</span>
      <span>{label}</span>
    </SdkToggle>
  );
}
