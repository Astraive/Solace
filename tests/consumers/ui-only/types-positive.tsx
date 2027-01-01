import { Tooltip, type TooltipProps, type TooltipSide } from "solace-ui/tooltip";
import "solace-ui/tooltip.css";
import { Dialog, type DialogProps, type DialogRequest } from "solace-ui/dialog";
import { Popover, type PopoverProps } from "solace-ui/popover";
import { Toolbar, type ToolbarProps, type ToolbarGroupDescriptor, type ToolbarTool } from "solace-ui/toolbar";
import "solace-ui/dialog.css";
import "solace-ui/popover.css";
import "solace-ui/toolbar.css";
import { Button, IconButton, type ButtonProps, type IconButtonProps } from "solace-ui/buttons";
import { ThemeProvider, type ThemePreference } from "solace-ui/theme";
import { ToggleButton, Checkbox, type SelectionState } from "solace-ui/selection-controls";
import { StatusMessage, NotificationRegion, createNotificationQueue, type NotificationQueueState } from "solace-ui/status";
import { SEMANTIC_THEMES, validateSemanticTokens, type SemanticThemeTokens } from "solace-ui/tokens";
import "solace-ui/theme.css";
import "solace-ui/buttons.css";
import "solace-ui/selection-controls.css";
import "solace-ui/status.css";

import { Menu, type MenuProps, type MenuGroupDescriptor, type MenuCommandDescriptor } from "solace-ui/menu";
import "solace-ui/menu.css";
const action = () => {};
const menuItem: MenuCommandDescriptor = {id:"review",label:"Review"};
const menuGroup: MenuGroupDescriptor = {id:"group",label:"Local",items:[menuItem]};
const menu: MenuProps = {label:"Document actions",groups:[menuGroup],onAction:action};
const buttonProps: ButtonProps = {label:"Synthetic draft",onAction:action};
const iconProps: IconButtonProps = {name:"Synthetic named icon",icon:<span>+</span>,onAction:action};
const theme: ThemePreference = "dark";
const selected: SelectionState = false;
const queue: NotificationQueueState = createNotificationQueue();
const tokens: SemanticThemeTokens = SEMANTIC_THEMES.dark;
const dialog: DialogProps = {open:false,intent:"neutral",triggerLabel:"Review draft",title:"Review draft",
  description:"Synthetic local review",cancelLabel:"Cancel",confirmLabel:"Confirm",cancellable:true,
  fallbackFocus:()=>null,onRequest:(_:DialogRequest)=>{}};
const popover: PopoverProps = {label:"Open notes",title:"Notes",description:"Synthetic notes"};
const tool: ToolbarTool = {id:"review",label:"Review",kind:"action",onAction:action};
const group: ToolbarGroupDescriptor = {id:"tools",label:"Local tools",tools:[tool]};
const toolbar: ToolbarProps = {label:"Local toolbar",groups:[group]};
const side:TooltipSide="right";
const tooltip:TooltipProps={label:"Inspect draft",hint:"Read the local summary",side,onAction:action};
export const admitted = {valid:validateSemanticTokens(tokens), nodes:
  <ThemeProvider preference={theme}>
    <Button {...buttonProps}/>
    <IconButton {...iconProps}/>
    <ToggleButton label="Selected" state={selected} onChange={action}/>
    <Checkbox label="Checked" state="mixed" onChange={action}/>
    <NotificationRegion state={queue} onDismiss={action}/>
    <StatusMessage text="Local status" tone="success"/>
    <Dialog {...dialog}/>
    <Popover {...popover}/>
    <Toolbar {...toolbar}/>
    <Tooltip {...tooltip}/>
    <Menu {...menu}/>
  </ThemeProvider>
};
