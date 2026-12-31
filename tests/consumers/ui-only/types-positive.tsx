import { Button, IconButton, type ButtonProps, type IconButtonProps } from "solace-ui/buttons";
import { ThemeProvider, type ThemePreference } from "solace-ui/theme";
import { ToggleButton, Checkbox, type SelectionState } from "solace-ui/selection-controls";
import { StatusMessage, NotificationRegion, createNotificationQueue, type NotificationQueueState } from "solace-ui/status";
import { SEMANTIC_THEMES, validateSemanticTokens, type SemanticThemeTokens } from "solace-ui/tokens";
import "solace-ui/theme.css";
import "solace-ui/buttons.css";
import "solace-ui/selection-controls.css";
import "solace-ui/status.css";

const action = () => {};
const buttonProps: ButtonProps = {label:"Synthetic draft",onAction:action};
const iconProps: IconButtonProps = {name:"Synthetic named icon",icon:<span>+</span>,onAction:action};
const theme: ThemePreference = "dark";
const selected: SelectionState = false;
const queue: NotificationQueueState = createNotificationQueue();
const tokens: SemanticThemeTokens = SEMANTIC_THEMES.dark;
export const admitted = {valid:validateSemanticTokens(tokens), nodes:
  <ThemeProvider preference={theme}>
    <Button {...buttonProps}/>
    <IconButton {...iconProps}/>
    <ToggleButton label="Selected" state={selected} onChange={action}/>
    <Checkbox label="Checked" state="mixed" onChange={action}/>
    <NotificationRegion state={queue} onDismiss={action}/>
    <StatusMessage text="Local status" tone="success"/>
  </ThemeProvider>
};
