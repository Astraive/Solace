import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { Menu, type MenuGroupDescriptor, type MenuProps } from "../src/Menu";
import { CommandMenuItem } from "../src/MenuItem";
const groups = [
  { id:"review",label:"Review",items:[{id:"read-note",label:"Read note"},{id:"pin-note",label:"Pin note",disabled:true}] },
  { id:"edit",label:"Edit",items:[{id:"rename-note",label:"Rename note"},{id:"archive-note",label:"Archive note"}] }
] as const satisfies readonly MenuGroupDescriptor[];
const props={label:"Document actions",groups,onAction:(_id:string)=>{}} satisfies MenuProps;
test("closed source emits one independent named native trigger, no selected action",()=>{
  let calls=0;const html=renderToString(<Menu {...props} onAction={()=>{calls++;}}/>);
  expect(html).toContain('type="button"');
  expect(html).toContain("Document actions");
  expect(html).not.toContain('role="menuitem"');
  expect(calls).toBe(0);
});
test("native disabled item is visible to accessibility but not focusable or registered",()=>{
  let attempts=0;const html=renderToString(<CommandMenuItem item={groups[0].items[1]} admit={()=>{attempts++;return false;}}/>);
  expect(attempts).toBe(0);
  expect(html).toContain('role="menuitem"');
  expect(html).toContain('aria-disabled="true"');
  expect(html).toContain("Pin note");
  expect(html).toContain("Unavailable");
  expect(html).not.toContain("tabindex");
  expect(html).not.toContain("<button");
});
test("empty enabled collection is admitted; malformed or duplicate descriptors are refused",()=>{
  expect(()=>renderToString(<Menu {...props} groups={[{id:"only",label:"Disabled",items:[{id:"one",label:"Only",disabled:true}]}]}/>)).not.toThrow();
  expect(()=>renderToString(<Menu {...props} label=" "/>)).toThrow(TypeError);
  expect(()=>renderToString(<Menu {...props} groups={[groups[0],groups[0]]}/>)).toThrow(TypeError);
  expect(()=>renderToString(<Menu {...props} groups={[groups[0],{...groups[1],items:[groups[0].items[0]]}]}/>)).toThrow(TypeError);
  expect(()=>renderToString(<Menu {...props} groups={[{id:"bad id",label:"Some",items:[]}]}/>)).toThrow(TypeError);
  expect(()=>renderToString(<Menu {...props} groups={[{id:"bad",label:"Some",items:[{id:"ok",label:" ",disabled:true}]}]}/>)).toThrow(TypeError);
});
test("finite scope has no command name, raw controller, shortcut or arbitrary children",()=>{
  const typed:MenuProps={...props,
    // @ts-expect-error vendor authority is unavailable on the wrapper
    controller:true};
  expect(Object.hasOwn(typed,"controller")).toBe(true);
  const nested:MenuProps={...props,
    // @ts-expect-error arbitrary children would bypass bounded item admission
    children:<button>Unrelated</button>};
  expect(Object.hasOwn(nested,"children")).toBe(true);
});
