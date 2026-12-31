import { useLayoutEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { Popover as VendorPopover, PopoverTrigger as VendorTrigger, PopoverContent as VendorContent, PopoverTitle as VendorTitle, PopoverClose as VendorClose } from "@ui-sdk/react/popover";
import { ThemeProvider } from "../../src/ThemeProvider.tsx";
import { Popover } from "../../src/Popover.tsx";

// Original synthetic browser fixture. Test-only controls model host changes
// without dispatching an editor operation or exposing SDK controller authority.
const edges = ["north-west", "north-east", "south-west", "south-east"] as const;
type Step = "remove-anchor" | "return-anchor" | "disable-anchor" | "enable-anchor" | "remove-host" | "return-host" | "remove-wrapper" | "return-wrapper";
declare global { interface Window { popoverFixture?: { apply: (step: Step) => void; events: () => readonly string[]; clear: () => void; captureTrigger: (label: string) => void; captured: () => { connected: boolean; currentSame: boolean } }; } }
function Content({ id, tall = false }: { id: string; tall?: boolean }) {
  return <><button type="button" id={id+"-first"}>First {id}</button>
    {tall && <div className="fixture-tall" aria-hidden="true">Original overflow spacer</div>}
    <button type="button" id={id+"-last"}>Last {id}</button></>;
}
function Fixture() {
  const [anchor, setAnchor] = useState(true), [disabled, setDisabled] = useState(false), [wrapper, setWrapper] = useState(true);
  const [showHost, setShowHost] = useState(true);
  const [sameHost, setSameHost] = useState<HTMLDivElement | null>(null), [foreignHost, setForeignHost] = useState<HTMLDivElement | null>(null);
  const [malformedHost, setMalformedHost] = useState<HTMLDivElement | null>(null);
  const [outsideCount, setOutsideCount] = useState(0);
  const trace = useRef<string[]>([]), captured = useRef<HTMLButtonElement | null>(null), capturedLabel = useRef("");
  useLayoutEffect(() => {
    const focus = (event: FocusEvent) => {
      const el = event.target;
      if (el instanceof HTMLElement && trace.current.length < 256) trace.current.push(el.id || el.dataset.slot || el.textContent?.trim().slice(0,80) || el.tagName);
    };
    const findTrigger = (label: string) => [...document.querySelectorAll<HTMLButtonElement>(".solace-popover-trigger")].find(el => el.textContent?.trim() === label) ?? null;
    document.addEventListener("focusin", focus);
    window.popoverFixture = {
      apply(step) { flushSync(() => {
        switch(step) {
          case "remove-anchor": setAnchor(false); break; case "return-anchor": setAnchor(true); break;
          case "disable-anchor": setDisabled(true); break; case "enable-anchor": setDisabled(false); break;
          case "remove-host": setShowHost(false); break; case "return-host": setShowHost(true); break;
          case "remove-wrapper": setWrapper(false); break; case "return-wrapper": setWrapper(true); break;
        }
      }); },
      events: () => [...trace.current], clear: () => { trace.current = []; },
      captureTrigger(label) { captured.current = findTrigger(label); capturedLabel.current = label; },
      captured: () => ({ connected: captured.current?.isConnected === true, currentSame: captured.current !== null && captured.current === findTrigger(capturedLabel.current) }),
    };
    return () => { document.removeEventListener("focusin", focus); delete window.popoverFixture; };
  }, []);
  return <>
    <ThemeProvider preference="light">
      <main id="light-scope" className="fixture-clip">
        <h1 className="fixture-headline">Original popover fixture</h1>
        <section aria-label="Viewport edges" className="fixture-edges">
          {edges.map(edge => <div className={"edge "+edge} key={edge}>
            <Popover label={edge+" trigger"} title={edge+" panel"} description="Original anchored details">
              <Content id={edge} tall />
            </Popover>
          </div>)}
        </section>
        <section className="fixture-center" aria-label="Lifecycle and portal controls">
          {wrapper && <Popover label="Owner trigger" title="Owner panel" anchorAvailable={anchor} disabled={disabled}>
            <Content id="owner" />
          </Popover>}
          <button type="button" id="editor-neighbor">Adjacent editor block</button>
          {showHost && <div id="same-scope-host" ref={setSameHost} />}
          <Popover label="Portal trigger" title="Portal panel" portalHost={sameHost}>
            <Content id="portal" />
          </Popover>
          <ThemeProvider preference="dark"><div id="foreign-host" ref={setForeignHost} />
            <Popover label="Dark local trigger" title="Dark local panel"><Content id="dark-local" /></Popover>
          </ThemeProvider>
          <Popover label="Foreign trigger" title="Foreign panel" portalHost={foreignHost}><Content id="foreign" /></Popover>
          <div data-solace-theme="unsupported"><div id="malformed-host" ref={setMalformedHost} />
            <Popover label="Malformed anchor trigger" title="Malformed anchor panel"><Content id="malformed-anchor" /></Popover>
          </div>
          <Popover label="Malformed host trigger" title="Malformed host panel" portalHost={malformedHost}><Content id="malformed-host" /></Popover>
          {sameHost && <VendorPopover container={sameHost} modal={false} presentation="popover">
            <VendorTrigger>Outer vendor trigger</VendorTrigger>
            <VendorContent className="fixture-vendor-panel"><VendorTitle>Outer vendor panel</VendorTitle>
              <ThemeProvider preference="dark"><div id="nested-dark-owner">
                <Popover label="Nested local trigger" title="Nested local panel"><Content id="nested" /></Popover>
              </div></ThemeProvider>
              <VendorClose>Outer close</VendorClose>
            </VendorContent>
          </VendorPopover>}
          <label htmlFor="editor-text">Original editor</label><textarea id="editor-text" defaultValue="Original draft" />
        </section>
      </main>
    </ThemeProvider>
    <aside className="fixture-outside"><button id="outside" type="button" onClick={() => setOutsideCount(v => v+1)}>Outside action</button>
      <output id="outside-count">{outsideCount}</output><span id="outside-color" style={{color:"#a8258f",backgroundColor:"#2ab75d"}}>Original color</span></aside>
  </>;
}
const root = document.getElementById("app");
if (!root) throw new Error("missing original fixture root");
createRoot(root).render(<Fixture />);
