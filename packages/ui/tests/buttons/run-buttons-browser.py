"""Actual bounded local UI-005 web keyboard, focus and accessibility verification."""
from argparse import ArgumentParser
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import json
import os
from pathlib import Path
import re
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
UI = HERE.parents[1]
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
LOCK_SHA = "2096a41173fc20fb06d95ad0f93bd9395f64083cf924c82ac18977f74adb8f57"
EXPECTED = json.loads((HERE / "expectations-v1.json").read_text())


def require(value, reason):
    if not value:
        raise ValueError(reason)


def pin(path):
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def source():
    require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-source")
    paths = ["bun.lock", "package.json", "packages/ui/package.json", "packages/ui/tsconfig.web.json",
             "packages/ui/tsconfig.web-test.json", *("packages/ui/src/" + n for n in [
                 "Button.tsx", "IconButton.tsx", "buttons.tsx", "buttons.css", "ThemeProvider.tsx",
                 "theme.css", "tokens.ts", "token-data.ts"]),
             "packages/ui/tests/buttons.test.tsx", "packages/ui/tests/standalone-consumer.ts",
             *[str(f.relative_to(ROOT)) for f in sorted(HERE.iterdir()) if f.is_file()]]
    require(pin(ROOT / "bun.lock")["sha256"] == LOCK_SHA, "unexpected-lock")
    return {"revision": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
            "pins": {name: pin(ROOT / name) for name in paths}}


def installed():
    rows = {}
    manifests = {
        "@ui-sdk/core": "059d00c4cb3d031dd931bae3165d056a1f46f1d2f47a7cec7dbc45c5aad6905c",
        "@ui-sdk/react": "547b8f1654bd2946dd8923b2d184a91e32106e0aafd251fa4009afb64f4b44d4",
    }
    for name, version in [("@ui-sdk/core","0.1.0-beta.26"),("@ui-sdk/react","0.1.0-beta.26"),
                          ("react","19.3.1"),("react-dom","19.3.1"),
                          ("@types/react","19.3.4"),("@types/react-dom","19.3.0")]:
        path = (UI / "node_modules" / name / "package.json").resolve()
        require(path.is_file() and path.is_relative_to(ROOT / "node_modules"), "installed-path")
        manifest = json.loads(path.read_bytes())
        require(manifest["name"] == name and manifest["version"] == version, "installed-version")
        if name in manifests:
            require(pin(path)["sha256"] == manifests[name], "installed-sdk-manifest")
        rows[name] = {"version": version, "manifest": pin(path)}
    sdk = UI / "node_modules/@ui-sdk/react"
    for name, sha in {"docs/components/button.md":"f4f76edd68d677689b2cd42237709b72dfc32315462fbe78f10981e234f775bd",
                      "dist/button.d.ts":"b02bdceea9c328fc7c33c51930d3f42eae99c75893a841f7147f4da47dd18df7"}.items():
        require(pin(sdk / name)["sha256"] == sha, "installed-button-doc")
        rows["@ui-sdk/react"][name] = pin(sdk/name)
    return rows


def contrast(a,b):
    def luminance(value):
        items = list(map(int,re.findall(r"\d+",value)))
        require(len(items)==3 and all(0<=x<=255 for x in items), "rgb-shape")
        channels = [x/255 for x in items]
        c = [x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in channels]
        return .2126*c[0]+.7152*c[1]+.0722*c[2]
    x,y=sorted([luminance(a),luminance(b)])
    return (y+.05)/(x+.05)


def selector(theme, name):
    parent=f'[data-fixture-theme="{theme}"]'
    return parent+f' button[data-control="{name}"]' if name in ("before","after") else parent+f' [data-control="{name}"] button'


def focused(page):
    return page.evaluate("document.activeElement?.closest('[data-control]')?.getAttribute('data-control')")


def action_state(page,theme,name):
    loc=page.locator(selector(theme,name))
    return loc.evaluate("""b=>{
      const cs=getComputedStyle(b), scope=b.closest('[data-fixture-theme]'), cue=b.querySelector('[data-solace-pending-cue]');
      return {tag:b.tagName,type:b.type,focus:document.activeElement===b,disabled:b.disabled,
       ariaBusy:b.getAttribute('aria-busy'),ariaDisabled:b.getAttribute('aria-disabled'),
       pending:b.hasAttribute('data-pending'),externalBusy:b.hasAttribute('data-solace-external-busy'),
       cue:cue&&getComputedStyle(cue).display!=='none'?cue.textContent:null,
       color:cs.color,bg:cs.backgroundColor,outline:cs.outlineStyle,outlineWidth:cs.outlineWidth,
       outlineColor:cs.outlineColor,outlineOffset:cs.outlineOffset,forcedColorAdjust:cs.forcedColorAdjust,
       canvas:getComputedStyle(scope).backgroundColor,describedBy:b.getAttribute('aria-describedby'),
       text:b.innerText,roleSnapshot:null};
    }""")


def pointer(page,locator):
    box=locator.bounding_box()
    require(box and box["width"]>0 and box["height"]>0,"button-box")
    page.mouse.click(box["x"]+box["width"]/2,box["y"]+box["height"]/2)


def count(page,theme,name):
    return page.evaluate("([t,n])=>buttonFixture.read()[t].calls[n]",[theme,name])


def wait_pending(page,theme,flag):
    page.wait_for_function("""([t,want])=>{
      const b=document.querySelector('[data-fixture-theme="'+t+'"] [data-control="save"] button');
      return b.hasAttribute('data-pending')===want&&buttonFixture.pending(t)===want;
    }""",arg=[theme,flag],timeout=6000)


def verify_theme(page,theme,out,record):
    loc=lambda n:page.locator(selector(theme,n))
    scope=page.locator(f'[data-fixture-theme="{theme}"]')
    record["initial"]={}
    for name,title in EXPECTED["names"].items():
        state=action_state(page,theme,name)
        require(state["tag"]=="BUTTON" and state["type"]=="button", "native-button")
        require(scope.get_by_role("button",name=title,exact=True).count()==1,"accessible-name:"+name)
        state["roleSnapshot"]=loc(name).aria_snapshot()
        state["textContrast"]=contrast(state["color"],state["bg"])
        require(state["textContrast"]>=EXPECTED["normalTextMinimumContrast"],"text-contrast:"+name)
        record["initial"][name]=state
    require("Decorative fixture plus" not in record["initial"]["insert"]["roleSnapshot"],"decorative-icon")
    require(loc("insert").locator("[data-solace-icon]").evaluate(
        "n=>n.inert&&n.getAttribute('aria-hidden')==='true'"),"inert-slot")
    desc=record["initial"]["unavailable"]["describedBy"]
    require(desc==theme+"-disabled-description" and page.locator("#"+desc).inner_text()==EXPECTED["disabledDescription"],"disabled-description")
    require(record["initial"]["unavailable"]["disabled"] and record["initial"]["disabled-busy"]["disabled"],"native-disabled")
    require(record["initial"]["refresh"]["ariaBusy"]=="true" and record["initial"]["refresh"]["ariaDisabled"]=="true"
            and not record["initial"]["refresh"]["disabled"] and record["initial"]["refresh"]["cue"]==EXPECTED["externalBusyLabel"],"external-busy")
    require(loc("trash").locator("[data-solace-destructive-cue]").is_visible(),"destructive-cue")
    loc("before").focus()
    order=[focused(page)]
    focus_rows=[]
    for _ in range(len(EXPECTED["tabOrder"])-1):
        page.keyboard.press("Tab")
        name=focused(page);order.append(name)
        if name in EXPECTED["names"]:
            state=action_state(page,theme,name)
            state["outlineContrast"]=contrast(state["outlineColor"],state["canvas"])
            require(state["focus"] and state["outline"]=="solid" and float(state["outlineWidth"][:-2])>=2
                    and state["outlineContrast"]>=EXPECTED["normalFocusMinimumContrast"],"focus-visible:"+str(name))
            focus_rows.append({"control":name,**state})
    require(order==EXPECTED["tabOrder"],"native-tab-order")
    record["tabOrder"]=order;record["focusRows"]=focus_rows
    loc("before").focus();page.keyboard.press("Tab")
    require(focused(page)=="rename" and count(page,theme,"rename")==0,"initial-rename")
    page.keyboard.press("Enter");require(count(page,theme,"rename")==1,"native-enter")
    page.keyboard.down("Space");require(count(page,theme,"rename")==1,"space-down")
    page.keyboard.up("Space");require(count(page,theme,"rename")==2,"space-up")
    pointer(page,loc("rename"));require(count(page,theme,"rename")==3,"pointer-rename")
    record["rename"]= {"calls":count(page,theme,"rename"),"focus":focused(page)}
    loc("insert").focus();page.keyboard.press("Enter");page.keyboard.press("Space")
    require(count(page,theme,"insert")==2,"named-icon-activation")
    loc("save").focus();page.keyboard.press("Enter");wait_pending(page,theme,True)
    during=action_state(page,theme,"save")
    require(count(page,theme,"save")==1 and during["ariaBusy"]=="true" and during["ariaDisabled"]=="true"
            and during["focus"] and not during["disabled"] and during["cue"]==EXPECTED["pendingLabel"],"internal-pending")
    page.keyboard.press("Space");page.keyboard.press("Enter");pointer(page,loc("save"))
    require(count(page,theme,"save")==1 and page.evaluate("t=>buttonFixture.pending(t)",theme),"pending-repeat")
    page.wait_for_function("""label=>Array.from(document.querySelectorAll('[aria-live="polite"],[role="status"]'))
      .some(n=>n.textContent.trim()===label)""",arg=EXPECTED["pendingLabel"],timeout=6000)
    during["liveRegionText"]=page.evaluate("""label=>Array.from(document.querySelectorAll('[aria-live="polite"],[role="status"]'))
      .filter(n=>n.textContent.trim()===label).map(n=>({role:n.getAttribute('role'),live:n.getAttribute('aria-live'),text:n.textContent.trim()}))""",EXPECTED["pendingLabel"])
    record["pending"]=during
    page.screenshot(path=str(out/(theme+"-pending.png")))
    page.evaluate("t=>buttonFixture.resolve(t)",theme);wait_pending(page,theme,False)
    require(count(page,theme,"save")==1 and action_state(page,theme,"save")["cue"] is None,"resolved-idle")
    pointer(page,loc("save"));wait_pending(page,theme,True)
    require(count(page,theme,"save")==2,"next-allowed-action")
    page.evaluate("t=>buttonFixture.resolve(t)",theme);wait_pending(page,theme,False)
    loc("refresh").focus();require(focused(page)=="refresh","external-busy-focus")
    page.keyboard.press("Space");page.keyboard.press("Enter");pointer(page,loc("refresh"))
    require(count(page,theme,"refresh")==0,"external-busy-repeat")
    record["hostBusy"]=action_state(page,theme,"refresh")
    page.evaluate("t=>buttonFixture.setBusy(t,false)",theme)
    page.wait_for_function("""t=>!document.querySelector('[data-fixture-theme="'+t+'"] [data-control="refresh"] button').hasAttribute('data-solace-external-busy')""",arg=theme,timeout=5000)
    pointer(page,loc("refresh"));require(count(page,theme,"refresh")==1,"external-released")
    for name in ("unavailable","disabled-busy"):
        loc(name).focus()
        require(focused(page)!=name,"native-disabled-focus")
        pointer(page,loc(name));require(count(page,theme,name)==0,"native-disabled-pointer")
    pointer(page,loc("trash"))
    require(count(page,theme,"trash")==1,"destructive-fixture-action")
    ledger=page.evaluate("t=>buttonFixture.read()[t]",theme)
    require(ledger=={"calls":EXPECTED["expectedCalls"],"order":EXPECTED["expectedOrder"],"submits":0},"actual-action-ledger")
    record["finalLedger"]=ledger
    record["nativeEvents"]=page.evaluate("t=>buttonFixture.events().filter(x=>x.theme===t)",theme)
    # Every attempted actual physical input is trusted. Disabled buttons may
    # have no click event at all; the action ledger is the scoped contract.
    require(record["nativeEvents"] and all(x["trusted"] for x in record["nativeEvents"]),"trusted-events")
    loc("before").focus();page.keyboard.press("Tab")
    page.screenshot(path=str(out/(theme+"-focus.png")))


def verify_forced(page,theme,out,record):
    require(page.evaluate("matchMedia('(forced-colors: active)').matches"),"forced-colors-inactive")
    loc=lambda n:page.locator(selector(theme,n))
    loc("before").focus();page.keyboard.press("Tab")
    state=action_state(page,theme,"rename")
    system=page.evaluate("""()=>{const span=document.createElement('span');span.style.color='Highlight';
      document.body.append(span);const color=getComputedStyle(span).color;span.remove();return color}""")
    require(state["focus"] and state["outline"]=="solid" and float(state["outlineWidth"][:-2])>=2
            and state["outlineColor"]==system and state["forcedColorAdjust"]=="auto","forced-focus")
    record["focus"]={**state,"systemHighlight":system}
    require(loc("trash").locator("[data-solace-destructive-cue]").is_visible()
            and loc("refresh").locator("[data-solace-pending-cue]").is_visible(),"forced-nonhue-cues")
    require(loc("insert").aria_snapshot().startswith('- button "Insert block"'),"forced-icon-name")
    record["namedIcon"]=loc("insert").aria_snapshot()
    record["hostBusy"]=action_state(page,theme,"refresh")
    page.screenshot(path=str(out/(theme+"-forced.png")))


def main():
    p=ArgumentParser();p.add_argument("--browser-executable",type=Path,required=True)
    p.add_argument("--bun-executable",type=Path,required=True);p.add_argument("--receipt-dir",type=Path,required=True)
    a=p.parse_args();out=a.receipt_dir.resolve()
    if out.exists() or out.is_relative_to(ROOT):raise SystemExit("fresh external receipt directory required")
    out.mkdir()
    result={"schema":"solace.ui005-buttons-browser.v1","actualStatus":"Not run","browserExecuted":False,
            "scope":"Original synthetic web Button/IconButton fixture; no actual assistive technology, desktop, editor or agent action",
            "steps":[],"observations":{}}
    stage="optimized-python-refused";server=None;thread=None
    try:
        require(__debug__,stage)
        stage="source-identity";result["source"]=source();result["installed"]=installed()
        stage="tool-prerequisite";bun=a.bun_executable.resolve();binary=a.browser_executable.resolve()
        require(bun.is_file() and pin(bun)["sha256"]==BUN_SHA,"bun-pin")
        require(binary.is_file() and pin(binary)["sha256"]==BROWSER_SHA,"browser-pin")
        require(subprocess.check_output([str(bun),"--revision"],text=True).strip()=="1.5.0+9749a871a","bun-version")
        require(importlib.metadata.version("playwright")=="1.62.0","playwright-version")
        result.update({"bun":pin(bun),"browser":pin(binary),"playwright":"1.62.0"})
        for kind,inputfile,output in [("button-fixture",HERE/"fixture.tsx","fixture.js"),
                                     ("native-token-control",UI/"tests/standalone-consumer.ts","tokens.js")]:
            stage="build-"+kind
            log=out/(kind+"-build.log");mf=out/(kind+"-metafile.json")
            proc=subprocess.run([str(bun),"build",str(inputfile),"--target=browser","--format=esm","--production",
                 "--outfile",str(out/output),"--metafile="+str(mf)],cwd=UI,env=dict(os.environ,NODE_ENV="production"),
                 capture_output=True,timeout=60)
            log.write_bytes(proc.stdout+proc.stderr)
            row={"id":stage,"exitCode":proc.returncode,"log":pin(log)}
            result["steps"].append(row);require(proc.returncode==0 and mf.is_file(),stage)
            row.update({"artifact":pin(out/output),"metafile":pin(mf)})
            paths=list(json.loads(mf.read_text())["inputs"])
            row["inputPaths"]=paths
            if kind=="button-fixture":
                require(any("@ui-sdk/react" in name and "button" in name for name in paths) and any("@ui-sdk/core" in name for name in paths),"actual-sdk-graph")
                require(not any("packages/icons/" in name or "packages/sdk/" in name or "solace-wasm" in name for name in paths),"forbidden-editor-graph")
            else:
                require(not any("node_modules" in name or ".tsx" in name or ".css" in name or "ui-sdk" in name for name in paths),"native-token-graph")
        served={"/":((HERE/"fixture.html").read_bytes(),"text/html; charset=utf-8"),
                "/fixture.js":((out/"fixture.js").read_bytes(),"text/javascript; charset=utf-8"),
                "/theme.css":((UI/"src/theme.css").read_bytes(),"text/css; charset=utf-8"),
                "/buttons.css":((UI/"src/buttons.css").read_bytes(),"text/css; charset=utf-8")}
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_):pass
            def do_GET(self):
                if self.path=="/favicon.ico":
                    self.send_response(204);self.end_headers();return
                if self.path not in served:self.send_error(404);return
                data,mime=served[self.path];self.send_response(200);self.send_header("Content-Type",mime)
                self.send_header("Content-Length",str(len(data)));self.send_header("Cache-Control","no-store")
                self.end_headers();self.wfile.write(data)
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler);thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        origin=f"http://127.0.0.1:{server.server_address[1]}"
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            stage="browser-launch"
            browser=pw.chromium.launch(executable_path=str(binary),headless=True,chromium_sandbox=True,
                                       args=["--enable-automation"],timeout=60000)
            try:
                args=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args),"sandbox")
                result.update({"actualStatus":"Fail","browserExecuted":True,"browserVersion":browser.version,
                               "sandboxActualArgsVerified":True,"viewport":{"width":1000,"height":760}})
                for forced in (False,True):
                    ctx=browser.new_context(viewport=result["viewport"],device_scale_factor=1,
                         forced_colors="active" if forced else "none",color_scheme="light")
                    mode="forced" if forced else "normal";observed={"themes":{}}
                    result["observations"][mode]=observed
                    requests=[];errors=[];console=[]
                    allowed={origin+x for x in [*served,"/favicon.ico"]}
                    ctx.route("**/*",lambda route:route.continue_() if route.request.url in allowed else route.abort())
                    page=ctx.new_page();page.on("request",lambda e:requests.append(e.url))
                    page.on("pageerror",lambda _:errors.append("pageerror"));page.on("console",lambda e:console.append(e.type))
                    try:
                        stage=mode+"-load"
                        page.goto(origin+"/",wait_until="load",timeout=60000)
                        page.wait_for_function("window.buttonFixture?.ready()",timeout=10000)
                        for theme in EXPECTED["themes"]:
                            stage=mode+"-"+theme;rec={};observed["themes"][theme]=rec
                            (verify_forced if forced else verify_theme)(page,theme,out,rec)
                    finally:
                        observed.update({"requestPaths":[x[len(origin):] for x in requests if x in allowed],
                                         "allRequestsLocal":all(x in allowed for x in requests),
                                         "pageErrorCount":len(errors),"consoleCount":len(console),"consoleTypes":console})
                        ctx.close()
                    require(observed["allRequestsLocal"] and not errors and not console,"local-clean-browser")
            finally:browser.close()
        stage="source-readback";require(source()==result["source"] and installed()==result["installed"],"changed-source-or-sdk")
        result["screenshots"]={f.name:pin(f) for f in sorted(out.glob("*.png"))}
        result["actualStatus"]="Pass"
        print("UI005 actual local native button, typed name, async/host busy, explicit destructive, theme focus and forced-colors: Pass")
        return 0
    except Exception as ex:
        result.update({"failureStage":stage,"failureType":type(ex).__name__,"failure":str(ex)[:300]})
        print(f"UI005 {result['actualStatus']} at {stage}: {type(ex).__name__}: {str(ex)[:200]}")
        return 1
    finally:
        if server:server.shutdown();server.server_close()
        if thread:thread.join(timeout=5)
        (out/"button-browser-receipt.json").write_text(json.dumps(result,indent=2,sort_keys=True,ensure_ascii=False)+"\n")


if __name__=="__main__":
    raise SystemExit(main())
