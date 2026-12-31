import { Checkbox as SdkCheckbox } from "@ui-sdk/react/checkbox";
import { selectionCue, type SelectionControlProps } from "./selection-control";

export type CheckboxProps = SelectionControlProps;

/** Standalone checkbox; mixed is controlled only, never a user proposal. */
export function Checkbox({ label, state, disabled = false, onChange }: CheckboxProps) {
  const cue = selectionCue(label, state);
  return (
    <SdkCheckbox
      className="solace-selection-control"
      data-solace-selection-kind="checkbox"
      data-solace-selection={cue.toLowerCase()}
      checked={state === "mixed" ? "indeterminate" : state}
      disabled={disabled}
      onCheckedChange={next => {
        if (!disabled && typeof next === "boolean") onChange(next);
      }}
    >
      <span data-solace-selection-cue="" aria-hidden="true">{cue}</span>
      <span>{label}</span>
    </SdkCheckbox>
  );
}
