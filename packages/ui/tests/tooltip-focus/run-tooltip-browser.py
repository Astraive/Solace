#!/usr/bin/env python3
"""Original isolated UI-013 actual description/positioning fixture."""
from pathlib import Path
from argparse import ArgumentParser
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
from urllib.parse import urlsplit
import hashlib,importlib.metadata,json,math,subprocess,threading

HERE=Path(__file__).resolve().parent; ROOT=HERE.parents[3]; UI=ROOT/"packages/ui"
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BANK_SHA="7a6225a5e9097f345a2816cfcef3c08480f0630f9a497a21c86b7565c32ef399"
def require(ok,reason):
    if not ok:raise RuntimeError(reason)
def pin(data):return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
def file(path):
    require(path.is_file() and not path.is_symlink(),"file-role")
    return path.read_bytes()
def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT,timeout=30)
def source(bank):
    b=bank["source"];base=b["revision"];tree=b["tree"]
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    require(git("rev-parse",base+"^{tree}").decode().strip()==tree and subprocess.run(
        ["git","merge-base","--is-ancestor",base,"HEAD"],cwd=ROOT).returncode==0,"accepted-source")
    names=git("diff","--name-only",base,"HEAD").decode().splitlines()
    require(names and all(n in ("packages/ui/src/Tooltip.tsx","packages/ui/src/tooltip.css","packages/ui/tests/tooltip.test.tsx") or
                          n.startswith("packages/ui/tests/tooltip-focus/") for n in names),"non-owned-change")
    pins={}
    for name,value in b["sourcePins"].items():
        raw=file(ROOT/name);require(pin(raw)==value and git("show",base+":"+name)==raw,"accepted-pin:"+name);pins[name]=value
    for name in names:pins[name]=pin(file(ROOT/name))
    return {"revision":git("rev-parse","HEAD").decode().strip(),"tree":git("rev-parse","HEAD^{tree}").decode().strip(),
            "acceptedRevision":base,"acceptedTree":tree,"pins":pins}
def dependencies(bank):
    vendor=bank["source"]["installedVendor"]["pins"];out={}
    for name,p in vendor.items():
        path=(ROOT/"node_modules/@ui-sdk"/name).resolve(strict=True)
        require(path.is_relative_to(ROOT) and pin(file(path))==p,"vendor-pin:"+name);out[name]=p
    for name,version in (("@ui-sdk/core","0.1.0-beta.26"),("@ui-sdk/react","0.1.0-beta.26"),("react","19.3.1"),("react-dom","19.3.1")):
        raw=file((ROOT/"node_modules"/name/"package.json").resolve(strict=True));meta=json.loads(raw)
        require(meta["name"]==name and meta["version"]==version and f"{name}@{version}" in file(ROOT/"bun.lock").decode(),"installed-package")
        out[name]={"version":version,"identity":pin(raw)}
    return out
def run(argv,out,name):
    p=subprocess.run([str(x) for x in argv],cwd=ROOT,capture_output=True,timeout=120)
    (out/(name+".stdout")).write_bytes(p.stdout);(out/(name+".stderr")).write_bytes(p.stderr)
    return {"id":name,"exit":p.returncode,"stdout":pin(p.stdout),"stderr":pin(p.stderr)}
def graph(meta):
    names=meta["inputs"];out=meta["outputs"]
    require(any("packages/ui/src/Tooltip.tsx" in n for n in names) and
            any("node_modules/@ui-sdk/react/dist/tooltip.js" in n for n in names) and
            any("node_modules/@ui-sdk/core/dist/components/tooltip/tooltip.js" in n for n in names),"actual-wrapper-vendor-graph")
    require(len(out)==1 and not next(iter(out.values()))["imports"],"emitted-external-imports")
    require(all(n.startswith(("packages/ui/","node_modules/react/","node_modules/react-dom/","node_modules/scheduler/","node_modules/@ui-sdk/")) for n in names),"unexpected-graph")
    return {"inputCount":len(names),"inputs":sorted(names),"outputImports":0}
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
 const note=document.getElementById('authored'), system=document.getElementById('system-probe');
 return {id,ref,refCount:document.querySelectorAll('#'+CSS.escape(ref)).length,anchorText:anchor.textContent,anchorType:anchor.type,
 labelledby:anchor.getAttribute('aria-labelledby'),hint:tip.textContent,role:tip.getAttribute('role'),side:tip.getAttribute('data-side'),
 local:tip.closest('.solace-tooltip-owner')===anchor.closest('.solace-tooltip-owner'),
 theme:anchor.closest('[data-solace-theme]')?.getAttribute('data-solace-theme'),
 tipTheme:tip.closest('[data-solace-theme]')?.getAttribute('data-solace-theme'),
 visible,focus:focusHost?.id??focus?.id??null,tabIndex:tip.tabIndex,tabAttr:tip.getAttribute('tabindex'),
 interactive:tip.querySelectorAll('button,a[href],input,textarea,select,[contenteditable=true],[tabindex]').length,
 anchorBox:a,tipBox:t,viewport:{width:innerWidth,height:innerHeight},center,centerHit:anchor===hit||anchor.contains(hit),
 anchorCss:css(anchor),tipCss:css(tip),authored:{text:note.textContent,inline:note.getAttribute('style'),color:getComputedStyle(note).color},
 system:css(system),forced:matchMedia('(forced-colors:active)').matches,reduced:matchMedia('(prefers-reduced-motion:reduce)').matches};
}"""
def browser_run(browser,assets,bank,out,receipt):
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
            specific=step["expected"]
            require([id for id,x in data.items() if x["visible"]]==specific["opened"] and ledger["actions"]==specific["actions"],"actual-open-or-action:"+tag)
            if "focus" in specific:require(all(x["focus"]==specific["focus"] for x in data.values()),"actual-focus:"+tag)
            if tag=="imperative-agent-open-refused":
                require(rows[-2]["actual"]["review-draft"]["focus"]==data["review-draft"]["focus"] and ledger["decisions"][-1]["allowed"] is True,"actual-scoped-agent")
            if tag in ("pointer-review-reveal","tab-save-open"):page.screenshot(path=str(out/(tag+".png")))
        clicks=[x for x in rows[-1]["ledger"]["actorEvents"] if x["type"]=="click"]
        require([(x["id"],x["trusted"],x["detail"]) for x in clicks]==
                [("review-draft",True,0),("save-note",True,0),("review-draft",True,1),("review-draft",False,0)],"exact-native-action-events")
        for step in entries[14:18]:
            _,page,cdp=new_page(edges=True);ids=list(expected)[2:];id=step["id"].removeprefix("edge-")+"-hint";original={}
            anchor(page,id).hover();shown(page,id)
            data=observe(page,cdp,ids,original);ledger=page.evaluate("tooltipFixture.ledger()")
            row={"id":step["id"],"actual":data,"ledger":ledger};rows.append(row)
            require(data[id]["side"]==step["expected"]["side"] and ledger["actions"]==[] and data[id]["visible"],"actual-edge-flip:"+id)
            page.screenshot(path=str(out/(step["id"]+".png")))
        _,page,cdp=new_page(forced=True);original={};ids=list(expected)[:2]
        page.locator("#before-hints").focus();page.keyboard.press("Tab");shown(page,"review-draft")
        data=observe(page,cdp,ids,original,True);x=data["review-draft"]
        require(x["forced"] and x["reduced"] and x["tipCss"]["color"]==x["system"]["color"] and x["tipCss"]["background"]==x["system"]["background"] and
                x["focus"]=="review-draft" and x["anchorCss"]["outlineStyle"]=="solid" and x["anchorCss"]["outlineWidth"]=="2px" and
                x["tipCss"]["animation"]=="0s" and x["tipCss"]["transition"]=="0s" and x["anchorCss"]["animation"]=="0s" and x["anchorCss"]["transition"]=="0s","actual-forced-reduced")
        page.screenshot(path=str(out/"forced-reduced.png"));page.keyboard.press("Escape");hidden(page,"review-draft")
        dismissed=observe(page,cdp,ids,original,True);ledger=page.evaluate("tooltipFixture.ledger()")
        rows.append({"id":"forced-reduced","actual":data,"dismissed":dismissed,"ledger":ledger})
        require(dismissed["review-draft"]["focus"]=="review-draft" and not dismissed["review-draft"]["visible"] and not ledger["actions"],"forced-escape-no-action")
        receipt["screenshots"]={p.name:pin(file(p)) for p in sorted(out.glob("*.png"))}
        require(not errors and not console and all(u.startswith(origin+"/") for u in requests),"actual-local-routine-clean")
    finally:
        receipt.update(requestPaths=[u[len(origin):] if u.startswith(origin+"/") else "unexpected" for u in requests],
                       served=served,pageErrors=errors,console=console)
        for c in contexts:c.close()
        server.shutdown();server.server_close();worker.join(timeout=5)

def main():
    p=ArgumentParser()
    for n in ("bun-executable","browser-executable","receipt-dir"):p.add_argument("--"+n,type=Path,required=True)
    a=p.parse_args();out=a.receipt_dir.resolve();require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-output");out.mkdir()
    receipt={"schema":"solace.ui013-private-tooltip-browser.v1","actualStatus":"Not run","browserExecuted":False,
             "scope":"Original local actual React/Chromium named supplemental tooltip, trusted native anchor and passive hint; source-only, no product/desktop/physical speech/touch claim.","steps":[]}
    rc=4
    try:
        require(__debug__,"optimized-python-refused");bun=a.bun_executable.resolve(strict=True);binary=a.browser_executable.resolve(strict=True)
        require(pin(file(bun))["sha256"]==BUN_SHA and pin(file(binary))["sha256"]==BROWSER_SHA and importlib.metadata.version("playwright")=="1.62.0","wrong-tool")
        raw=file(HERE/"independent-expectation-v1.json");require(pin(raw)["sha256"]==BANK_SHA,"independent-bank-drift");bank=json.loads(raw)
        src=source(bank);deps=dependencies(bank);receipt.update(source=src,dependencies=deps,bank=pin(raw),bun=pin(file(bun)),browser=pin(file(binary)))
        rc=1
        for cmd,name in (([bun,"--revision"],"bun-version"),([bun,"check","--no-script","-p","packages/ui/tests/tooltip-focus/tsconfig.json"],"strict"),
            ([bun,"test","packages/ui/tests/tooltip.test.tsx"],"unit"),([bun,"build","packages/ui/tests/tooltip-focus/fixture.tsx","--target=browser","--format=esm",
            '--define=process.env.NODE_ENV:"production"',"--outfile="+str(out/"fixture.js"),"--metafile="+str(out/"metafile.json")],"build")):
            step=run(cmd,out,name);receipt["steps"].append(step);require(step["exit"]==0,"actual-"+name+"-failed")
        require(file(out/"bun-version.stdout").decode().strip()=="1.5.0+9749a871a","wrong-bun-version")
        js=file(out/"fixture.js");meta=file(out/"metafile.json")
        receipt["artifact"]={"js":pin(js),"metafile":pin(meta),"graph":graph(json.loads(meta))}
        assets={"/fixture.html":(file(HERE/"fixture.html"),"text/html"),"/fixture.js":(js,"text/javascript"),
                "/theme.css":(file(UI/"src/theme.css"),"text/css"),"/tooltip.css":(file(UI/"src/tooltip.css"),"text/css")}
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            browser=pw.chromium.launch(headless=True,executable_path=str(binary),chromium_sandbox=True,args=["--enable-automation"])
            try:
                argv=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in z or "--disable-setuid-sandbox" in z for z in argv),"actual-sandbox")
                receipt.update(browserExecuted=True,browserVersion=browser.version,sandboxActualArgsVerified=True)
                browser_run(browser,assets,bank,out,receipt)
            finally:browser.close()
        require(source(bank)==src and dependencies(bank)==deps,"source-dependency-drift")
        receipt.update(actualStatus="Pass",sourceUnchanged=True);rc=0
    except Exception as e:receipt.update(actualStatus="Not run" if rc==4 else "Fail",failureType=type(e).__name__,failure=str(e)[:500])
    (out/"receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print(receipt["actualStatus"],receipt.get("failure","actual-source-only-tooltip"));return rc
if __name__=="__main__":raise SystemExit(main())
