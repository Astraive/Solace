import { Button, IconButton, type ButtonProps, type IconButtonProps } from "solace-ui/buttons";
const onAction = () => Promise.resolve();
const text: ButtonProps = { label:"Save draft", variant:"solid", onAction, pendingLabel:"Saving draft" };
const icon: IconButtonProps = {
  name:"Insert block",
  icon:<svg viewBox="0 0 8 8"><path d="M4 1V7M1 4H7" stroke="currentColor" /></svg>,
  onAction,
};
export const examples = <><Button {...text}/><IconButton {...icon}/></>;
