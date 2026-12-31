"""Current installed named Tooltip browser proof; original 19-row bank unchanged."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit
from pathlib import Path
import math, threading
from package_stage import require, pin
from pack_roles import read as file

def rgb(x):
    require(x.startswith("rgb("),"computed-color")
    return [int(v.strip()) for v in x[4:-1].split(",")]
def hexrgb(x):return [int(x[i:i+2],16) for i in (1,3,5)]
def lum(v):
    def ch(x):return x/12.92 if x<=0.04045 else ((x+0.055)/1.055)**2.4
    return sum(k*ch(i/255) for k,i in zip((.2126,.7152,.0722),v))
def ratio(a,b):
    m,n=sorted((lum(a),lum(b)));return (n+.05)/(m+.05)

OBSERVE="""id => {
 const host=document.getElementById(id), anchor=host.querySelector('button'), ref=anchor.getAttribute('aria-describedby');
 const tip=ref?document.getElementById(ref):null;
 if(!tip) return {id,missing:true,ref};
 const css=e=>{const s=getComputedStyle(e);return {color:s.color,background:s.backgroundColor,border:s.borderColor,outline:s.outlineColor,outlineWidth:s.outlineWidth,outlineStyle:s.outlineStyle,outlineOffset:s.outlineOffset,
 transition:s.transitionDuration,animation:s.animationDuration,visibility:s.visibility,display:s.display,overflow:s.overflow,scrollHeight:e.scrollHeight,clientHeight:e.clientHeight}};
 const box=e=>{const r=e.getBoundingClientRect();return {left:r.left,top:r.top,right:r.right,bottom:r.bottom,width:r.width,height:r.height}};
 const a=box(anchor), t=box(tip),center={x:(a.left+a.right)/2,y:(a.top+a.bottom)/2};
 const hit=document.elementFromPoint(center.x,center.y);
 const visible=tip.getClientRects().length>0&&getComputedStyle(tip).display!=='none'&&getComputedStyle(tip).visibility==='visible'&&t.width>0&&t.height>0;
 const focus=document.activeElement,focusHost=focus?.closest('.fixture-anchor');
 const note=document.getElementById('authored'), system=document.getElementById('system-probe'), highlight=document.getElementById('highlight-probe');
 return {id,ref,refCount:document.querySelectorAll('#'+CSS.escape(ref)).length,anchorText:anchor.textContent,anchorType:anchor.type,
 labelledby:anchor.getAttribute('aria-labelledby'),hint:tip.textContent,role:tip.getAttribute('role'),side:tip.getAttribute('data-side'),
 local:tip.closest('.solace-tooltip-owner')===anchor.closest('.solace-tooltip-owner'),
 theme:anchor.closest('[data-solace-theme]')?.getAttribute('data-solace-theme'),
 tipTheme:tip.closest('[data-solace-theme]')?.getAttribute('data-solace-theme'),
 visible,focus:focusHost?.id??focus?.id??null,tabIndex:tip.tabIndex,tabAttr:tip.getAttribute('tabindex'),
 interactive:tip.querySelectorAll('button,a[href],input,textarea,select,[contenteditable=true],[tabindex]').length,
 anchorBox:a,tipBox:t,viewport:{width:innerWidth,height:innerHeight},center,centerHit:anchor===hit||anchor.contains(hit),
 anchorCss:css(anchor),tipCss:css(tip),authored:{text:note.textContent,inline:note.getAttribute('style'),color:getComputedStyle(note).color},
 system:css(system),highlight:css(highlight),forced:matchMedia('(forced-colors:active)').matches,reduced:matchMedia('(prefers-reduced-motion:reduce)').matches};
}"""
def run_tooltip_browser(browser,assets,bank,out,receipt):
    out.mkdir()
    expected={a["id"]:a for a in bank["fixture"]["anchors"]}
    requests=[];served=[];errors=[];console=[]
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            parsed=urlsplit(self.path)
            if parsed.path not in assets or (parsed.query and (parsed.path,parsed.query)!=("/fixture.html","mode=edges")):
                self.send_response(404);self.end_headers();return
            data,mime=assets[parsed.path];served.append({"path":self.path,"identity":pin(data)})
            self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(data)))
            self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(data)
        def log_message(self,*args):pass
    server=ThreadingHTTPServer(("127.0.0.1",0),Handler);worker=threading.Thread(target=server.serve_forever,daemon=True);worker.start()
    origin="http://127.0.0.1:"+str(server.server_port);contexts=[];rows=[];receipt["observations"]=rows
    def new_page(edges=False,forced=False):
        c=browser.new_context(viewport={"width":320,"height":240} if edges else {"width":900,"height":550},
            service_workers="block",forced_colors="active" if forced else "none",reduced_motion="reduce" if forced else "no-preference")
        contexts.append(c);page=c.new_page()
        page.on("request",lambda e:requests.append(e.url))
        page.on("pageerror",lambda e:errors.append(str(e)[:350]))
        page.on("console",lambda e:console.append({"type":e.type,"text":e.text[:500]}))
        allowed={origin+p for p in assets}|{origin+"/fixture.html?mode=edges"}
        page.route("**/*",lambda r:r.continue_() if r.request.url in allowed else r.abort())
        page.goto(origin+"/fixture.html"+("?mode=edges" if edges else ""))
        page.wait_for_function("typeof window.tooltipFixture==='object'")
        page.wait_for_function("all=>all.every(id=>{const b=document.querySelector('#'+id+' button');return b&&document.getElementById(b.getAttribute('aria-describedby'));})",arg=list(expected)[2:] if edges else list(expected)[:2])
        cdp=page.context.new_cdp_session(page);cdp.send("DOM.enable")
        return c,page,cdp
    def anchor(page,id):return page.locator("#"+id+" button")
    def tip(page,id):return page.locator("#"+id+" [role=tooltip]")
    def shown(page,id):tip(page,id).wait_for(state="visible",timeout=5000)
    def hidden(page,id):tip(page,id).wait_for(state="hidden",timeout=5000)
    def ax(cdp,selector):
        root=cdp.send("DOM.getDocument")["root"]["nodeId"]
        node=cdp.send("DOM.querySelector",{"nodeId":root,"selector":selector})["nodeId"]
        require(node!=0,"actual-ax-node")
        values=cdp.send("Accessibility.getPartialAXTree",{"nodeId":node,"fetchRelatives":False})["nodes"]
        require(values,"missing-ax")
        return values[0]
    def observe(page,cdp,ids,orig,forced=False):
        result={}
        for id in ids:
            x=page.evaluate(OBSERVE,id);need=expected[id]
            require(not x.get("missing") and x["anchorText"]==need["name"] and x["hint"]==need["hint"] and
                    x["anchorType"]=="button" and x["labelledby"] is None and x["refCount"]==1 and x["role"]=="tooltip" and
                    x["tabAttr"] is None and x["tabIndex"]==-1 and x["interactive"]==0 and x["local"] and x["theme"]==x["tipTheme"],"description-or-theme:"+id)
            if id in orig:require(x["ref"]==orig[id],"changed-aria-reference:"+id)
            else:orig[id]=x["ref"]
            a=ax(cdp,"#"+id+" button");t=ax(cdp,"#"+id+" [role=tooltip]")
            require(a.get("role",{}).get("value")=="button" and a.get("name",{}).get("value")==need["name"] and
                    a.get("description",{}).get("value")==need["hint"],"actual-ax-name-description:"+id)
            require(page.get_by_role("button",name=need["name"],exact=True).count()==1,"actual-named-role")
            if x["visible"]:
                require(t.get("role",{}).get("value")=="tooltip" and not t.get("ignored"),"actual-visible-tooltip-role")
                b=x["tipBox"];v=x["viewport"];a_box=x["anchorBox"];center=x["center"]
                require(b["left"]>=-0.5 and b["top"]>=-0.5 and b["right"]<=v["width"]+0.5 and b["bottom"]<=v["height"]+0.5 and
                        not(b["left"]<=center["x"]<=b["right"] and b["top"]<=center["y"]<=b["bottom"]) and x["centerHit"],"viewport-or-anchor-occluded:"+id)
                require(x["tipCss"]["scrollHeight"]<=x["tipCss"]["clientHeight"]+1,"hint-clipped:"+id)
                gap={"top":a_box["top"]-b["bottom"],"bottom":b["top"]-a_box["bottom"],
                     "left":a_box["left"]-b["right"],"right":b["left"]-a_box["right"]}[x["side"]]
                padding=min(b["left"],b["top"],v["width"]-b["right"],v["height"]-b["bottom"])
                x["ownGapCssPx"]=gap;x["viewportPaddingCssPx"]=padding
                require(gap>=7.5 and padding>=7.5,"own-nominal-clearance:"+id)
                x["actualContrast"]=ratio(rgb(x["tipCss"]["color"]),rgb(x["tipCss"]["background"]))
                require(x["actualContrast"]>=4.5,"hint-contrast:"+id)
                if not forced:
                    colors=bank["normalColorPolicy"]["expectedRolePairs"]["content"][x["theme"]]
                    require(rgb(x["tipCss"]["color"])==hexrgb(colors["text"]) and rgb(x["tipCss"]["background"])==hexrgb(colors["surface"]),"literal-theme-palette:"+id)
            else:require(t.get("ignored") is True,"closed-tooltip-not-ignored:"+id)
            require(x["authored"]["text"]=="Original sample note" and "43, 110, 145" in x["authored"]["inline"],"authored-fixture-mutated")
            if not forced:require(rgb(x["authored"]["color"])==[43,110,145],"authored-normal-color-mutated")
            result[id]={**x,"axAnchor":a,"axTip":t}
        require(len(set(orig.values()))==len(orig),"duplicate-tooltip-id")
        return result
    entries=bank["trace"];normal=entries[:14]
    try:
        _,page,cdp=new_page();ids=list(expected)[:2];original={}
        for step in normal:
            tag=step["id"];detail=None
            if tag=="initial-closed":page.locator("#before-hints").focus()
            elif tag=="pointer-review-reveal":anchor(page,"review-draft").hover();shown(page,"review-draft")
            elif tag=="pointer-into-tooltip":
                b=tip(page,"review-draft").bounding_box();require(b,"no-tooltip-bounds");page.mouse.move(b["x"]+b["width"]/2,b["y"]+b["height"]/2,steps=4);page.wait_for_timeout(160);shown(page,"review-draft")
            elif tag=="pointer-away-close":page.mouse.move(850,500);hidden(page,"review-draft")
            elif tag=="tab-review-open":page.keyboard.press("Tab");shown(page,"review-draft")
            elif tag=="escape-review-dismiss":page.keyboard.press("Escape");hidden(page,"review-draft")
            elif tag=="tab-save-open":page.keyboard.press("Tab");shown(page,"save-note")
            elif tag=="escape-save-dismiss":page.keyboard.press("Escape");hidden(page,"save-note")
            elif tag=="tab-leave":page.keyboard.press("Tab")
            elif tag=="keyboard-enter-action":
                page.keyboard.press("Shift+Tab");page.keyboard.press("Shift+Tab");shown(page,"review-draft");page.keyboard.press("Enter");hidden(page,"review-draft")
            elif tag=="keyboard-space-action":
                page.keyboard.press("Tab");shown(page,"save-note");page.keyboard.press("Space");hidden(page,"save-note")
            elif tag=="pointer-action":anchor(page,"review-draft").click();hidden(page,"review-draft");hidden(page,"save-note")
            elif tag=="script-click-refused":anchor(page,"review-draft").evaluate("b=>b.click()")
            elif tag=="imperative-agent-open-refused":detail=page.evaluate("tooltipFixture.agentOpen()")
            else:raise RuntimeError("unknown-stage:"+tag)
            data=observe(page,cdp,ids,original);ledger=page.evaluate("tooltipFixture.ledger()");row={"id":tag,"actual":data,"ledger":ledger,"agentResult":detail};rows.append(row)
            previous=rows[-2]["ledger"]["actorEvents"] if len(rows)>1 else []
            new_events=ledger["actorEvents"][len(previous):];row["newActorEvents"]=new_events
            pointer_target={"pointer-review-reveal":("review-draft","anchor"),"pointer-into-tooltip":("review-draft","hint"),
                            "pointer-away-close":("outside","outside")}
            if tag in pointer_target:
                expected_id,kind=pointer_target[tag]
                require(any(e["type"]=="pointermove" and e["trusted"] and e.get("pointerType")=="mouse"
                            and e["target"]==kind and (expected_id=="outside" or e["id"]==expected_id)
                            for e in new_events),"actual-pointer-route:"+tag)
            specific=step["expected"]
            require([id for id,x in data.items() if x["visible"]]==specific["opened"] and ledger["actions"]==specific["actions"],"actual-open-or-action:"+tag)
            if "focus" in specific:require(all(x["focus"]==specific["focus"] for x in data.values()),"actual-focus:"+tag)
            if tag=="imperative-agent-open-refused":
                require(rows[-2]["actual"]["review-draft"]["focus"]==data["review-draft"]["focus"] and ledger["decisions"][-1]["allowed"] is True,"actual-scoped-agent")
            if tag in ("pointer-review-reveal","tab-save-open"):page.screenshot(path=str(out/(tag+".png")))
        clicks=[x for x in rows[-1]["ledger"]["actorEvents"] if x["type"]=="click"]
        require([(x["id"],x["trusted"],x["detail"]) for x in clicks]==
                [("review-draft",True,0),("save-note",True,0),("review-draft",True,1),("review-draft",False,0)],"exact-native-action-events")
        actors=rows[-1]["ledger"]["actorEvents"]
        actual_keys=[(e["id"],e.get("key"),e["trusted"]) for e in actors if e["type"]=="keydown"]
        require(actual_keys==[("before-hints","Tab",True),("review-draft","Escape",True),("review-draft","Tab",True),
            ("save-note","Escape",True),("save-note","Tab",True),("after-hints","Shift",True),("after-hints","Tab",True),
            ("save-note","Shift",True),("save-note","Tab",True),("review-draft","Enter",True),("review-draft","Tab",True),
            ("save-note"," ",True)],"exact-trusted-key-route")
        require(all(e["target"]=="anchor" for e in clicks) and
                [(e["id"],e["target"],e["trusted"],e.get("pointerType")) for e in actors if e["type"]=="pointerdown"]==
                [("review-draft","anchor",True,"mouse")],"exact-trusted-pointer-action")

        for step in entries[14:18]:
            _,page,cdp=new_page(edges=True);ids=list(expected)[2:];id=step["id"].removeprefix("edge-")+"-hint";original={}
            anchor(page,id).hover();shown(page,id)
            data=observe(page,cdp,ids,original);ledger=page.evaluate("tooltipFixture.ledger()")
            row={"id":step["id"],"actual":data,"ledger":ledger};rows.append(row)
            require(data[id]["side"]==step["expected"]["side"] and ledger["actions"]==[] and data[id]["visible"] and
                    any(e["id"]==id and e["target"]=="anchor" and e["type"]=="pointermove" and e["trusted"] and e.get("pointerType")=="mouse"
                        for e in ledger["actorEvents"]),"actual-edge-flip-or-pointer:"+id)
            page.screenshot(path=str(out/(step["id"]+".png")))
        _,page,cdp=new_page(forced=True);original={};ids=list(expected)[:2]
        page.locator("#before-hints").focus();page.keyboard.press("Tab");shown(page,"review-draft")
        data=observe(page,cdp,ids,original,True);x=data["review-draft"]
        require(x["forced"] and x["reduced"] and x["tipCss"]["color"]==x["system"]["color"] and x["tipCss"]["background"]==x["system"]["background"] and
                x["focus"]=="review-draft" and x["anchorCss"]["outlineStyle"]=="solid" and x["anchorCss"]["outlineWidth"]=="2px" and x["anchorCss"]["outline"]==x["highlight"]["outline"] and
                x["tipCss"]["animation"]=="0s" and x["tipCss"]["transition"]=="0s" and x["anchorCss"]["animation"]=="0s" and x["anchorCss"]["transition"]=="0s","actual-forced-reduced")
        page.screenshot(path=str(out/"forced-reduced.png"));page.keyboard.press("Escape");hidden(page,"review-draft")
        dismissed=observe(page,cdp,ids,original,True);ledger=page.evaluate("tooltipFixture.ledger()")
        rows.append({"id":"forced-reduced","actual":data,"dismissed":dismissed,"ledger":ledger})
        require(dismissed["review-draft"]["focus"]=="review-draft" and not dismissed["review-draft"]["visible"] and not ledger["actions"] and
                [(e["id"],e.get("key"),e["trusted"]) for e in ledger["actorEvents"] if e["type"]=="keydown"]==[("before-hints","Tab",True),("review-draft","Escape",True)],"forced-escape-no-action")
        receipt["screenshots"]={p.name:pin(file(p)) for p in sorted(out.glob("*.png"))}
        require(not errors and not console and all(u.startswith(origin+"/") for u in requests),"actual-local-routine-clean")
    finally:
        receipt.update(requestPaths=[u[len(origin):] if u.startswith(origin+"/") else "unexpected" for u in requests],
                       served=served,pageErrors=errors,console=console)
        for c in contexts:c.close()
        server.shutdown();server.server_close();worker.join(timeout=5)
