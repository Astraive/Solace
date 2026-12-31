#!/usr/bin/env python3
"""Original real UI-010 toolbar fixture; independent expected rows are not observations."""
from argparse import ArgumentParser
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit
import hashlib, importlib.metadata, json, math, os, re, subprocess, threading, sys

HERE=Path(__file__).resolve().parent; UI=HERE.parents[1]; ROOT=HERE.parents[3]
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
CHROMIUM_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BANK_SHA="ca03c4ae87fdb769e81394277ebe3d0224dc5843d07101f90ff85e459c3784d3"
JOINED_ADMISSION_PIN={"bytes":5635,"sha256":"b5d0a6269be5f1da754631c6ddf9530ef312b7c5737dad4e6dbde4d6c6d7aa51"}

def require(condition, reason):
    if not condition: raise RuntimeError(reason)

def pin(path):
    data=path.read_bytes();return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}

def identity(bank):
    def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT,text=True).strip()
    def source_bytes(revision,name):return subprocess.check_output(["git","show",revision+":"+name],cwd=ROOT)
    def bytes_pin(data):return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
    def checked_local(name,expected):
        local=ROOT/name
        require(local.resolve().is_relative_to(ROOT) and local.is_file() and not local.is_symlink() and pin(local)==expected,"joined-source-pin")
        return expected
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    historic_path=HERE/"provenance.json";historic=json.loads(historic_path.read_bytes());old=bank["source"]
    admission_path=HERE/"joined-admission-v1.json";admission_pin=pin(admission_path)
    require(admission_pin==JOINED_ADMISSION_PIN,"independent-joined-admission")
    admission=json.loads(admission_path.read_bytes());base=admission["acceptedSource"]
    require(admission["schema"]=="solace.ui010-joined-admission.v1" and admission["issue"]==222 and admission["status"]=="Not run","joined-admission-scope")
    require(historic["issue"]==222 and historic["target"]=="original-local-react-toolbar-browser-v1" and
      pin(historic_path)==admission["historical"]["provenance"],"exact-historical-provenance")
    # The original desk oracle and isolated receipt identities stay exact,
    # and only the original *accepted* Git basis is required in public replay.
    # The private historical topic head is metadata, not a new live claim.
    require(historic["acceptedSource"]["revision"]==old["sourceRevision"] and historic["acceptedSource"]["tree"]==old["sourceTree"],"original-accepted-basis")
    for revision,tree in ((old["sourceRevision"],old["sourceTree"]),(base["revision"],base["tree"])):
        require(git("rev-parse",revision+"^{tree}")==tree and subprocess.run(["git","merge-base","--is-ancestor",revision,"HEAD"],cwd=ROOT).returncode==0,"exact-accepted-tree")
    prior=old["sourcePins"];current=admission["acceptedSourcePins"]
    require(set(prior)==set(current)=={"bun.lock","package.json","packages/ui/package.json","packages/ui/src/buttons.tsx","packages/ui/src/selection-controls.tsx","packages/ui/src/theme.css","packages/ui/src/ThemeProvider.tsx","docs/standards/design-system.md","docs/architecture/monorepo-layout.md","packages/ui/src/selection-control.tsx","packages/ui/src/selection-controls.css","packages/ui/src/ToggleButton.tsx","packages/ui/src/Button.tsx","packages/ui/src/buttons.css"},"exact-accepted-inventory")
    require(prior["bun.lock"]==historic["acceptedSource"]["rootLock"] and current["bun.lock"]["sha256"]==base["bunLockSha256"],"distinct-lock-identities")
    pins={}
    for name,expected in prior.items():
        require(bytes_pin(source_bytes(old["sourceRevision"],name))==expected,"historical-accepted-input")
        require(bytes_pin(source_bytes(base["revision"],name))==current[name],"joined-accepted-input")
        if name not in {"bun.lock","packages/ui/package.json"}:require(current[name]==expected,"preserved-historical-input")
        if name!="packages/ui/package.json":pins[name]=checked_local(name,current[name])
    # Strictly admit the three independently pinned additive registration
    # changes; no historical source or current accepted byte pin is ignored.
    registration=admission["registrationPins"]
    additions={"packages/ui/tsconfig.web.json":["src/Toolbar.tsx"],"packages/ui/tsconfig.web-test.json":["src/Toolbar.tsx","tests/toolbar-focus.test.tsx","tests/toolbar-focus/fixture.tsx"]}
    require(set(registration)=={"packages/ui/package.json",*additions},"exact-registration-inventory")
    for name,item in registration.items():
        raw=source_bytes(base["revision"],name)
        require(bytes_pin(raw)==item["before"],"registration-before-pin")
        if name=="packages/ui/package.json":require(item["before"]==current[name],"package-before-pin")
        pins[name]=checked_local(name,item["after"]);expected=json.loads(raw)
        if name=="packages/ui/package.json":
            require("./toolbar" not in expected["exports"] and "./toolbar.css" not in expected["exports"],"registration-duplicate")
            expected["exports"].update({"./toolbar":"./src/Toolbar.tsx","./toolbar.css":"./src/toolbar.css"})
            require("tests/toolbar-focus.test.tsx" not in expected["scripts"]["test"].split(),"registration-test-duplicate")
            expected["scripts"]["test"]+=" tests/toolbar-focus.test.tsx"
        else:
            require(not set(additions[name])&set(expected["include"]),"registration-config-duplicate")
            expected["include"].extend(additions[name])
        require(json.loads((ROOT/name).read_bytes())==expected,"exact-additive-registration")
    immutable=admission["fixturePins"]
    unchanged={"packages/ui/src/Toolbar.tsx","packages/ui/src/toolbar.css","packages/ui/tests/toolbar-focus/independent-expectation-v1.json","packages/ui/tests/toolbar-focus/fixture.html","packages/ui/tests/toolbar-focus/tsconfig.json"}
    adapted={"packages/ui/tests/toolbar-focus.test.tsx","packages/ui/tests/toolbar-focus/fixture.tsx"}
    require(set(immutable)==unchanged|adapted,"exact-current-fixture-inventory")
    for name,expected in immutable.items():
        if name in unchanged:require(historic["sourcePins"][name]==expected,"unchanged-original-fixture")
        pins[name]=checked_local(name,expected)
    require(pin(HERE/"independent-expectation-v1.json")==admission["historical"]["expectations"],"exact-original-expectations")
    proc_path=HERE/"joined-procedure-v1.json";procedure=json.loads(proc_path.read_bytes())
    require(procedure["schema"]=="solace.ui010-joined-procedure.v1" and procedure["issue"]==222 and procedure["admission"]==admission_pin,"joined-procedure-scope")
    runner_name=str(Path(__file__).resolve().relative_to(ROOT));pins[runner_name]=checked_local(runner_name,procedure["runner"])
    for path in (historic_path,admission_path,proc_path):pins[str(path.relative_to(ROOT))]=pin(path)
    return {"revision":git("rev-parse","HEAD"),"tree":git("rev-parse","HEAD^{tree}"),"rootLock":pins["bun.lock"],"pins":pins,"acceptedSource":base,
      "historicalSource":admission["historical"],"registrationSource":admission["registrationSource"],"joinedAdmission":admission_pin}

def public_styles(bun,out,pins):
    # Actual named self-reference resolution inside this exact source
    # package. Return only relative paths, and serve those verified bytes.
    script="""import {relative} from 'node:path';const entries=['solace-ui/theme.css','solace-ui/toolbar.css'];console.log(JSON.stringify(Object.fromEntries(entries.map(entry=>[entry,relative(process.cwd(),Bun.resolveSync(entry,process.cwd()))]))));"""
    p=subprocess.run([str(bun),"--eval",script],cwd=UI,capture_output=True,timeout=30);log=out/"public-style-resolution.log";log.write_bytes(p.stdout+p.stderr)
    require(p.returncode==0 and not p.stderr,"public-style-resolver")
    observed=json.loads(p.stdout);expected={"solace-ui/theme.css":"src/theme.css","solace-ui/toolbar.css":"src/toolbar.css"}
    require(observed==expected,"public-style-role")
    result={}
    for entry,relative in observed.items():
        path=UI/relative;repo_path=str(path.relative_to(ROOT));require(path.is_file() and not path.is_symlink() and pin(path)==pins[repo_path],"public-style-pin")
        result[entry]={"path":repo_path,"identity":pin(path)}
    return result,{"id":"public-style-resolution","exitCode":p.returncode,"log":pin(log)}

def dependencies(bank):
    result={}
    for name,expected in bank["source"]["vendorPins"].items():
        path=(UI/"node_modules/@ui-sdk"/name).resolve(strict=True)
        require(path.is_relative_to(ROOT) and pin(path)==expected,"installed-vendor-pin")
        result[name]=expected
    for name,version in (("@ui-sdk/core","0.1.0-beta.26"),("@ui-sdk/react","0.1.0-beta.26"),("react","19.3.1"),("react-dom","19.3.1")):
        path=(UI/"node_modules"/name/"package.json").resolve(strict=True);value=json.loads(path.read_text())
        require(path.is_relative_to(ROOT) and value["name"]==name and value["version"]==version and f"{name}@{version}" in (ROOT/"bun.lock").read_text(),"installed-dependency-identity")
        result[name]={"version":version,"manifest":pin(path)}
    return result

OBSERVE="""() => {
 const root=document.querySelector('[data-solace-toolbar-mode]'), active=document.activeElement;
 const tools=[...root.querySelectorAll('button[data-solace-toolbar-tool]')].map(el=>({id:el.dataset.solaceToolbarTool,
   disabled:el.disabled,tabIndex:el.tabIndex,pressed:el.getAttribute('aria-pressed'),cue:el.querySelector('[data-solace-toolbar-cue]')?.textContent||null,
   cueHidden:el.querySelector('[data-solace-toolbar-cue]')?.getAttribute('aria-hidden')||null,type:el.type}));
 return {active:active?.dataset?.solaceToolbarTool||active?.id||null,role:root.getAttribute('role'),name:root.getAttribute('aria-label'),orientation:root.getAttribute('aria-orientation'),
 direction:root.dir,mode:root.dataset.solaceToolbarMode,groups:[...root.querySelectorAll('[role=group]')].map(el=>({role:el.getAttribute('role'),name:el.getAttribute('aria-label')})),
 separators:[...root.querySelectorAll('[role=separator]')].map(el=>el.getAttribute('aria-orientation')),tools,tabStops:tools.filter(x=>!x.disabled&&x.tabIndex===0).map(x=>x.id),
 ledger:window.toolbarFixture.ledger(),focusEvents:window.toolbarFixture.focusEvents(),note:{text:document.querySelector('#original-note').textContent,color:getComputedStyle(document.querySelector('#original-note')).color},
 rootTheme:[document.documentElement.getAttribute('data-solace-theme'),document.body.getAttribute('data-solace-theme')]};
}"""
KEY_RECORDER="""() => {
 const keys=[]; document.addEventListener('keydown',e=>{if(keys.length<128)keys.push({key:e.key,code:e.code,isTrusted:e.isTrusted,isComposing:e.isComposing,keyCode:e.keyCode,defaultPrevented:e.defaultPrevented,shift:e.shiftKey,ctrl:e.ctrlKey,alt:e.altKey,meta:e.metaKey});},true);
 window.toolbarKeyObservation={clear:()=>keys.splice(0),read:()=>[...keys]};
}"""

def settle(page):page.evaluate("() => new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))")
def observe(page):return page.evaluate(OBSERVE)
def key(page,name):
    page.evaluate("window.toolbarKeyObservation.clear()");page.keyboard.press(name);settle(page);values=page.evaluate("window.toolbarKeyObservation.read()");require(len(values)>0 and all(row['isTrusted'] for row in values),"actual-trusted-key");return values

def apply(page,change):page.evaluate("step=>window.toolbarFixture.apply(step)",change);settle(page)
def clearfocus(page):page.evaluate("window.toolbarFixture.clearFocus()")
def tool(page,id):return page.locator(f'[data-solace-toolbar-tool="{id}"]')

def check_row(actual,expectedActive,expectedStops,expectedLedger):
    require(actual["active"]==expectedActive,"actual-active-element")
    require(actual["tabStops"]==expectedStops,"exact-eligible-tab-stops")
    require(all(row["type"]=="button" and (not row["disabled"] or row["id"] not in actual["tabStops"]) for row in actual["tools"]),"native-disabled-tools")
    require(actual["ledger"]==expectedLedger,"no-unrequested-host-action")
    require(actual["note"]=={"text":"Original sample note","color":"rgb(43, 110, 145)"} and actual["rootTheme"]==[None,None],"authored-sibling-unchanged")

def forced_readability(page, screenshot, expected):
    # Fixed original labels, actual computed native system-button reference,
    # and real rendered text-span pixels, not a CSS-only contrast inference.
    from PIL import Image
    observed=page.evaluate("""ids=>{
      const read=id=>document.querySelector('[data-solace-toolbar-tool="'+id+'"]');
      const button=read('read-note'), style=getComputedStyle(button);
      return {reference:{color:style.color,background:style.backgroundColor},ledger:window.toolbarFixture.ledger(),
        rows:ids.map(id=>{const el=read(id),s=getComputedStyle(el);return {id,pressed:el.getAttribute('aria-pressed'),color:s.color,background:s.backgroundColor,
          spans:[...el.children].map(span=>{const r=span.getBoundingClientRect();return {text:span.textContent,color:getComputedStyle(span).color,
            rect:{left:r.left,top:r.top,right:r.right,bottom:r.bottom}};})};})};
    }""",list(expected))
    page.screenshot(path=str(screenshot))
    observed["screenshot"]=pin(screenshot)
    observed["pixelReader"]={"name":"Pillow","version":importlib.metadata.version("pillow")}
    def rgb(value):
        match=re.fullmatch(r"rgb\((\d+), (\d+), (\d+)\)",value)
        require(match is not None,"actual-opaque-system-color")
        return tuple(int(x) for x in match.groups())
    foreground=rgb(observed["reference"]["color"]);background=rgb(observed["reference"]["background"])
    require(foreground!=background,"distinct-forced-system-colors")
    valid=observed["ledger"]==[] and len(observed["rows"])==len(expected)
    with Image.open(screenshot) as image:
        im=image.convert("RGB")
        require(im.size==(900,650),"forced-actual-raster-extent")
        for row in observed["rows"]:
            wanted=expected[row["id"]]
            valid &= row["pressed"]==wanted[0] and [v["text"] for v in row["spans"]]==wanted[1]
            valid &= row["color"]==observed["reference"]["color"] and row["background"]==observed["reference"]["background"]
            for span in row["spans"]:
                r=span["rect"];box=(math.floor(r["left"]),math.floor(r["top"]),math.ceil(r["right"]),math.ceil(r["bottom"]))
                require(0<=box[0]<box[2]<=im.width and 0<=box[1]<box[3]<=im.height,"actual-text-crop-in-viewport")
                pixels=im.crop(box).getcolors(maxcolors=(box[2]-box[0])*(box[3]-box[1]))
                require(pixels is not None,"actual-text-crop-colors")
                counts={color:count for count,color in pixels}
                span["cropPixels"]={"bounds":list(box),"total":(box[2]-box[0])*(box[3]-box[1]),"systemTextInk":counts.get(foreground,0),"systemFace":counts.get(background,0)}
                # Minimum actual full system-text and face pixels inside
                # every small text-span crop; not OCR or broad AT coverage.
                valid &= span["color"]==observed["reference"]["color"] and span["cropPixels"]["systemTextInk"]>=8 and span["cropPixels"]["systemFace"]>=8
    observed["readable"]=bool(valid)
    return observed

def main():
    parser=ArgumentParser();parser.add_argument("--browser-executable",type=Path,required=True);parser.add_argument("--bun-executable",type=Path,required=True);parser.add_argument("--receipt-dir",type=Path,required=True);parser.add_argument("--forced-only",action="store_true",help="Focused actual forced color correction; default still executes the whole bank.");args=parser.parse_args();out=args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-receipt-dir");out.mkdir();receipt={"schema":"solace.ui010-toolbar-browser.v1","actualStatus":"Not run","browserExecuted":False,"scope":"Original local pinned React/Chromium toolbar focus/native trusted keyboard and controlled proposals, scripted composition contrasts (not real IME), no engine supplied, no physical screen-reader speech, agent, desktop or performance qualification.","runSelection":"forced-only" if args.forced_only else "whole-bank","observations":[],"steps":[]};stage="optimized-python-refused";server=None
    try:
        require(__debug__,stage);stage="independent-oracle";bankpath=HERE/"independent-expectation-v1.json";require(pin(bankpath)["sha256"]==BANK_SHA,"exact-qa-bank");bank=json.loads(bankpath.read_text());require(bank["disposition"]=="Not run" and len(bank["trace"])==8,"expected-only-bank");receipt["independentBank"]=pin(bankpath)
        stage="source-identity";receipt["source"]=identity(bank);receipt["dependencies"]=dependencies(bank)
        stage="tool-prerequisite";bun=args.bun_executable.resolve(strict=True);binary=args.browser_executable.resolve(strict=True)
        require(pin(bun)["sha256"]==BUN_SHA and subprocess.check_output([str(bun),"--revision"],text=True).strip()=="1.5.0+9749a871a","bun-identity")
        require(pin(binary)["sha256"]==CHROMIUM_SHA and importlib.metadata.version("playwright")=="1.62.0","browser-identity")
        require(importlib.metadata.version("pillow")=="13.0.0","raster-reader-identity")
        receipt.update({"bunArtifact":pin(bun),"browserArtifact":pin(binary),"bunRevision":"1.5.0+9749a871a","playwright":"1.62.0"})
        stage="actual-fixture-build";proc=subprocess.run([str(bun),"build",str(HERE/"fixture.tsx"),"--target=browser","--format=esm","--production","--outfile",str(out/"fixture.js"),"--metafile="+str(out/"metafile.json")],cwd=UI,env=dict(os.environ,NODE_ENV="production"),capture_output=True,timeout=60)
        (out/"build.log").write_bytes(proc.stdout+proc.stderr);receipt["steps"].append({"id":stage,"exitCode":proc.returncode,"log":pin(out/"build.log")});require(proc.returncode==0,stage)
        meta=json.loads((out/"metafile.json").read_text());inputs=set(meta["inputs"])
        require({"tests/toolbar-focus/fixture.tsx","src/Toolbar.tsx","src/ThemeProvider.tsx","src/selection-control.tsx"}<=inputs and any("@ui-sdk/react" in p and "/toolbar.js" in p for p in inputs) and any("@ui-sdk/core" in p and "/toolbar/toolbar.js" in p for p in inputs),"actual-toolbar-bundle")
        require(not any("packages/sdk/" in p or "packages/icons/" in p or "solace-wasm" in p for p in inputs) and len(meta["outputs"])==1 and not next(iter(meta["outputs"].values()))["imports"],"closed-editor-free-bundle")
        receipt["artifact"]={"js":pin(out/"fixture.js"),"metafile":pin(out/"metafile.json"),"inputCount":len(inputs),"outputImports":0,"sdkCoreAndReact":True}
        stage="public-style-resolution";styles,step=public_styles(bun,out,receipt["source"]["pins"]);receipt["publicStyles"]=styles;receipt["steps"].append(step)
        served={"/":((HERE/"fixture.html").read_bytes(),"text/html; charset=utf-8"),"/fixture.js":((out/"fixture.js").read_bytes(),"text/javascript; charset=utf-8"),"/theme.css":((ROOT/styles["solace-ui/theme.css"]["path"]).read_bytes(),"text/css; charset=utf-8"),"/toolbar.css":((ROOT/styles["solace-ui/toolbar.css"]["path"]).read_bytes(),"text/css; charset=utf-8")};actual_requests=[]
        receipt["served"]={name:{"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest(),"mime":mime} for name,(data,mime) in served.items()}
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_):pass
            def do_GET(self):
                if self.path=="/favicon.ico":self.send_response(204);self.end_headers();return
                if self.path not in served:self.send_error(404);return
                data,mime=served[self.path];actual_requests.append(self.path);self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(data)));self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(data)
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler);threading.Thread(target=server.serve_forever,daemon=True).start();origin=f"http://127.0.0.1:{server.server_address[1]}";allowed={origin+path for path in served}|{origin+"/favicon.ico"};errors=[];console=[];requests=[]
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            stage="actual-browser-launch";browser=pw.chromium.launch(executable_path=str(binary),headless=True,chromium_sandbox=True,args=["--enable-automation"],timeout=60000)
            try:
                argv=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"];require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),"actual-sandbox")
                receipt.update({"actualStatus":"Fail","browserExecuted":True,"browserVersion":browser.version,"sandboxActualArgsVerified":True,"viewport":{"width":900,"height":650},"engineSupplied":False})
                def context(config,forced=False):
                    ctx=browser.new_context(viewport=receipt["viewport"],device_scale_factor=1,forced_colors="active" if forced else "none",reduced_motion="reduce" if forced else "no-preference",color_scheme="light")
                    ctx.route("**/*",lambda route:route.continue_() if route.request.url in allowed else route.abort());page=ctx.new_page();page.on("request",lambda request:requests.append(request.url));page.on("pageerror",lambda error:errors.append(str(error)));page.on("console",lambda m:console.append({"type":m.type,"text":m.text}) if m.type in ("error","warning") else None)
                    page.goto(origin,wait_until="load");page.wait_for_function("!!window.toolbarFixture");page.evaluate("cfg=>window.toolbarFixture.reset(cfg)",config);page.evaluate(KEY_RECORDER);settle(page);return ctx,page
                def record_failure(page):
                    if sys.exc_info()[0] is None:return
                    try:receipt["failureObservation"]=observe(page);page.screenshot(path=str(out/"failure.png"));receipt["failureScreenshot"]=pin(out/"failure.png")
                    except Exception:pass
                for scenario in ([] if args.forced_only else bank["trace"]):
                    stage=scenario["id"];config={"mode":scenario["mode"],"orientation":scenario.get("orientation","horizontal"),"direction":scenario.get("direction","ltr"),"loop":scenario.get("loop",True)}
                    ctx,page=context(config);row={"id":stage,"config":config,"rows":[]};receipt["observations"].append(row)
                    try:
                        first=observe(page);row["initial"]=first;rootrole="toolbar" if config["mode"]=="roving" else "group"
                        require(first["role"]==rootrole and first["name"]=="Review tools" and first["mode"]==config["mode"] and first["direction"]==config["direction"] and first["groups"]==[{"role":"group","name":"Inspect"},{"role":"group","name":"Display"}],"named-groups-root")
                        require(first["separators"]==["horizontal" if config["orientation"]=="vertical" else "vertical"],"separator-orientation")
                        require(first["orientation"]==(config["orientation"] if config["mode"]=="roving" else None),"root-orientation")
                        require([x["id"] for x in first["tools"]]==bank["literalFixture"]["logicalOrder"] and [x["id"] for x in first["tools"] if x["disabled"]]==bank["literalFixture"]["initialDisabled"],"independent-literal-tool-order")
                        row["ax"]=page.get_by_role(rootrole,name="Review tools",exact=True).aria_snapshot();require("Inspect" in row["ax"] and "Display" in row["ax"] and "Pin note" in row["ax"] and "Show guide" in row["ax"],"actual-ax-labels")
                        page.locator("#before-tools").focus();settle(page)
                        if stage in ("horizontal-ltr-loop","horizontal-rtl-loop","vertical","horizontal-no-wrap","ordinary-native-tab-mode"):
                            for expected in scenario["rows"]:
                                action,active=expected[:2];keys=[]
                                if action=="Focus outside before":page.locator("#before-tools").focus();settle(page)
                                else:keys=key(page,"Tab" if action=="Tab from before" else action)
                                actual=observe(page);row["rows"].append({"action":action,"keys":keys,"actual":actual})
                                stops=scenario["expectedToolTabStops"] if config["mode"]=="tab" else [expected[2]]
                                check_row(actual,active,stops,[])
                        elif stage=="controlled-proposals":
                            callbacks=[]
                            actions=[lambda:[key(page,"Tab"),key(page,"ArrowRight")],lambda:key(page,"Space"),lambda:[key(page,"ArrowRight"),key(page,"Enter")],lambda:[key(page,"ArrowRight"),key(page,"Space")],lambda:apply(page,"adopt-grid"),lambda:[key(page,"Home"),key(page,"ArrowRight"),key(page,"Enter")]]
                            for n,expected in enumerate(scenario["rows"]):
                                if n==len(actions):
                                    rectangle=tool(page,"pin-note").bounding_box();require(rectangle is not None,"disabled-target-rendered");page.mouse.click(rectangle["x"]+rectangle["width"]/2,rectangle["y"]+rectangle["height"]/2);settle(page);keys=[]
                                else:keys=actions[n]()
                                if expected.get("append") is not None:callbacks.append(expected["append"])
                                actual=observe(page);row["rows"].append({"step":expected["step"],"keyObservations":keys,"actual":actual})
                                if "active" in expected:check_row(actual,expected["active"],[expected["active"]],callbacks)
                                else:require(actual["active"]!="pin-note" and actual["ledger"]==callbacks,"disabled-real-pointer-refused")
                                states={x["id"]:x for x in actual["tools"]};require(states["show-grid"]["pressed"]==str(expected["grid"]).lower() and states["show-guide"]["pressed"]==expected["guide"] and states["show-guide"]["cue"]=="Mixed" and states["show-guide"]["cueHidden"]=="true","controlled-tri-state-held")
                            require(callbacks==scenario["expectedLedger"],"exact-controlled-ledger")
                            page.screenshot(path=str(out/"controlled.png"));row["screenshot"]=pin(out/"controlled.png")
                        elif stage=="dynamic-stable-focus":
                            actions=[lambda:[key(page,"Tab"),key(page,"ArrowRight")],lambda:apply(page,"adopt-grid"),lambda:apply(page,"remove-pin"),lambda:apply(page,"reorder-inspect"),lambda:[key(page,"ArrowRight"),key(page,"ArrowRight")],lambda:apply(page,"remove-details"),lambda:apply(page,"disable-guide"),lambda:[key(page,"Tab"),apply(page,"remove-read")],lambda:key(page,"Shift+Tab"),lambda:apply(page,"disable-grid"),lambda:apply(page,"enable-grid")]
                            for n,(action,expected) in enumerate(zip(actions,scenario["rows"],strict=True)):
                                clearfocus(page);acted=action();actual=observe(page)
                                if n==0:page.evaluate("window.toolbarFixture.capture('show-grid')")
                                captured=page.evaluate("window.toolbarFixture.captured()");row["rows"].append({"step":expected["step"],"keyObservations":acted,"actual":actual,"captured":captured})
                                check_row(actual,expected["active"],[] if expected["tabStop"] is None else [expected["tabStop"]],[])
                                if expected.get("sameFocusedNode"):require(captured=={"connected":True,"sameActive":True},"stable-focused-node")
                                if "logicalOrder" in expected:require([x["id"] for x in actual["tools"]]==expected["logicalOrder"],"actual-order-after-reorder")
                                if "focusRestorationCount" in expected:require(sum(x["id"]==expected["active"] for x in actual["focusEvents"])==1,"dynamic-focus-once")
                                if expected.get("externalFocusStolen") is False:require(not any(x["id"] in [t["id"] for t in actual["tools"]] for x in actual["focusEvents"]),"external-focus-not-stolen")
                        else:
                            require(stage=="composition-and-key-ownership","exact-bank-trace");key(page,"Tab");key(page,"ArrowRight")
                            tests=[("ArrowRight",True,0,False),("Enter",True,0,False),("ArrowLeft",False,229,False),("ArrowRight",False,0,True)]
                            for n,(name,composing,legacy,prevented) in enumerate(tests):
                                expected=scenario["rows"][n];page.evaluate("window.toolbarKeyObservation.clear()");observed=page.evaluate("""p=>{let e=new KeyboardEvent('keydown',{key:p.name,isComposing:p.composing,keyCode:p.legacy,bubbles:true,cancelable:true});if(p.legacy&&e.keyCode!==p.legacy)Object.defineProperty(e,'keyCode',{value:p.legacy});if(p.prevented)e.preventDefault();document.activeElement.dispatchEvent(e);return {key:e.key,isComposing:e.isComposing,keyCode:e.keyCode,defaultPrevented:e.defaultPrevented,isTrusted:e.isTrusted};}""",{"name":name,"composing":composing,"legacy":legacy,"prevented":prevented});settle(page)
                                actual=observe(page);row["rows"].append({"step":expected["step"],"scriptedEvent":observed,"keyEvents":page.evaluate("window.toolbarKeyObservation.read()"),"actual":actual});require(observed["isTrusted"] is False and observed["isComposing"]==composing and observed["keyCode"]==legacy,"scripted-contrast-event-fields");check_row(actual,expected["active"],[expected["tabStop"]],[])
                            for name,expected in zip(("Shift+ArrowRight","ArrowRight"),scenario["rows"][4:],strict=True):
                                keys=key(page,name);actual=observe(page);row["rows"].append({"step":expected["step"],"trustedKeys":keys,"actual":actual});check_row(actual,expected["active"],[expected["tabStop"]],[])
                    finally:record_failure(page);ctx.close()
                stage="forced-reduced-color";ctx,page=context({"mode":"roving","orientation":"horizontal","direction":"ltr","loop":True},True)
                try:
                    page.locator("#before-tools").focus();key(page,"Tab");key(page,"End");observed=page.evaluate("""()=>{const el=document.activeElement,s=getComputedStyle(el);return {active:el.dataset.solaceToolbarTool,forced:matchMedia('(forced-colors: active)').matches,reduced:matchMedia('(prefers-reduced-motion: reduce)').matches,outline:s.outlineStyle,width:s.outlineWidth,color:s.outlineColor,transition:s.transitionDuration,animation:s.animationDuration,pressed:el.getAttribute('aria-pressed'),cue:el.querySelector('[data-solace-toolbar-cue]').textContent};}""")
                    require(observed["active"]=="show-guide" and observed["forced"] and observed["reduced"] and observed["outline"]!="none" and observed["width"]=="2px" and observed["transition"]=="0s" and observed["animation"]=="0s" and observed["cue"]=="Mixed" and observed["pressed"]=="mixed","forced-reduced-cue-focus")
                    stage="forced-readable-labels"
                    off_mixed=forced_readability(page,out/"forced.png",{"show-grid":("false",["Off","Show grid"]),"show-guide":("mixed",["Mixed","Show guide"])})
                    receipt["forcedReduced"]={**observed,"screenshot":off_mixed["screenshot"]}
                    apply(page,"adopt-grid")
                    on_mixed=forced_readability(page,out/"forced-on.png",{"show-grid":("true",["On","Show grid"]),"show-guide":("mixed",["Mixed","Show guide"])})
                    receipt["forcedReadability"]={"offMixed":off_mixed,"onMixed":on_mixed}
                    require(off_mixed["readable"] and on_mixed["readable"],"forced-text-raster-ink")
                finally:record_failure(page);ctx.close()
                stage="local-clean-browser";receipt.update({"allRequestsLocal":all(r in allowed for r in requests),"requestPaths":[urlsplit(r).path for r in requests],"servedPaths":actual_requests,"console":console,"pageErrors":errors});require(receipt["allRequestsLocal"] and not errors and not console and set(actual_requests)==set(served),stage)
            finally:browser.close()
        stage="source-recheck";require(identity(bank)==receipt["source"],stage);receipt["sourceUnchanged"]=True;receipt["actualStatus"]="Pass"
    except Exception as exc:
        receipt["failureStage"]=stage;receipt["failureCode"]=str(exc) if isinstance(exc,RuntimeError) and len(str(exc))<100 and "\n" not in str(exc) else type(exc).__name__
        if "errors" in locals():receipt.update({"pageErrors":errors,"console":console,"requestPaths":[urlsplit(r).path for r in requests],"servedPaths":actual_requests})
        print(f'{stage}: {exc}')
    finally:
        if server:server.shutdown();server.server_close()
        (out/"receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print("UI-010 actual browser: "+receipt["actualStatus"])
    if receipt["actualStatus"]!="Pass":raise SystemExit(1)
if __name__=="__main__":main()
