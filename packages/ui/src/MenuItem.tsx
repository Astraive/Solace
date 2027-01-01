import { MenuItem as SdkMenuItem } from "@ui-sdk/react/menu";

export type MenuCommandDescriptor = Readonly<{ id: string; label: string; disabled?: boolean }>;

/** Internal row composition. The pinned SDK intentionally keeps disabled
 * MenuItem rows in its roving collection. A nonregistered native role row
 * stays discoverable but cannot become that collection's active item. */
export function CommandMenuItem({ item, admit }: { item: MenuCommandDescriptor;
  admit: (id:string,event:Event,source:string)=>boolean }) {
  const contents = <>
    <span className="solace-menu-active-cue" aria-hidden="true">›</span>
    <span>{item.label}</span>
    {item.disabled && <span className="solace-menu-disabled-cue" aria-hidden="true">Unavailable</span>}
  </>;
  if (item.disabled) return <div role="menuitem" aria-disabled="true" className="solace-menu-item"
    data-solace-menu-id={item.id} data-solace-menu-disabled=""
    onPointerDown={event=>event.preventDefault()} onClick={event=>event.preventDefault()}>{contents}</div>;
  return <SdkMenuItem value={item.id} label={item.label} className="solace-menu-item"
    onSelect={(event, details) => {
      // The vendor checks defaultPrevented before running the root action
      // and closing. A synthetic/agent press is not a dismissal either.
      if (!admit(item.id,event,details.source)) event.preventDefault();
    }}
    data-solace-menu-id={item.id}>{contents}</SdkMenuItem>;
}
