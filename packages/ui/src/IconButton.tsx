import type { ReactNode } from "react";
import { ActionButton, type CommonActionProps } from "./Button.js";

/** Host supplies the accessible action name and a decorative, inert slot. */
export type IconButtonProps = CommonActionProps & Readonly<{
  name: string;
  icon: ReactNode;
}>;

export function IconButton(props: IconButtonProps) {
  return <ActionButton {...props} iconOnly />;
}
