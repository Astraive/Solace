import { Button, IconButton } from "solace-ui/buttons";
const action = () => {};
const icon = <svg viewBox="0 0 8 8"/>;
export const missingName = <IconButton icon={icon} onAction={action}/>;
export const missingIcon = <IconButton name="Insert block" onAction={action}/>;
export const renderEscape = <Button label="Save" render={<a/>} onAction={action}/>;
export const typeEscape = <Button label="Save" type="submit" onAction={action}/>;
export const clickEscape = <Button label="Save" onClick={action} onAction={action}/>;
