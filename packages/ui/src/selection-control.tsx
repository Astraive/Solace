/** Solace's controlled state, independent of SDK group/controller state. */
export type SelectionState = boolean | "mixed";
export type SelectionControlProps = Readonly<{
  label: string;
  state: SelectionState;
  disabled?: boolean;
  /** A user activation proposes one next state; only the host may adopt it. */
  onChange: (next: boolean) => void;
}>;

export function selectionCue(label: string, state: SelectionState) {
  if (typeof label !== "string" || !label.trim()) {
    throw new TypeError("Solace selection control requires a nonblank label");
  }
  if (state !== false && state !== true && state !== "mixed") {
    throw new TypeError("Solace selection control requires a controlled state");
  }
  return state === "mixed" ? "Mixed" : state ? "On" : "Off";
}
