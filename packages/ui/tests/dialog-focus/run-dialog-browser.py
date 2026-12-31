"""Exact local original UI-011 modal witness; no workspace or destructive actions."""
from argparse import ArgumentParser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path
import subprocess
import threading

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[3]
UI=HERE.parents[1]
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
LOCK_SHA="cb1ddba46aaff304d3dbb3745d46a9c77dce05c45f6169c374927a7935912934"


def require(condition, code):
    if not condition: raise ValueError(code)


def pin(path):
    b=path.read_bytes()
    return {"bytes":len(b),"sha256":hashlib.sha256(b).hexdigest()}


def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT,text=True).strip()


def source_identity():
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    prov=json.loads((HERE/"provenance.json").read_text())
    require(prov["issue"]==224 and prov["scope"]=="original-synthetic-ui011-v1","provenance-scope")
    base=prov["base"]
    require(git("rev-parse",base["revision"]+"^{tree}")==base["tree"],"accepted-tree")
    require(subprocess.run(["git","merge-base","--is-ancestor",base["revision"],"HEAD"],cwd=ROOT).returncode==0,"accepted-ancestor")
    require(pin(ROOT/"bun.lock")["sha256"]==LOCK_SHA,"lock")
    pins={}
    for row in prov["inputs"]:
        path=ROOT/row["path"]
        require(path.resolve().is_relative_to(ROOT) and not path.is_symlink() and row["path"] not in pins,"admitted-path")
        require(pin(path)==row["identity"],"admitted-source")
        pins[row["path"]]=pin(path)
    pins[(HERE/"provenance.json").relative_to(ROOT).as_posix()]=pin(HERE/"provenance.json")
    return {"revision":git("rev-parse","HEAD"),"tree":git("rev-parse","HEAD^{tree}"),"pins":pins}


def installed():
    packages={"@ui-sdk/core":("0.1.0-beta.26","059d00c4cb3d031dd931bae3165d056a1f46f1d2f47a7cec7dbc45c5aad6905c"),
              "@ui-sdk/react":("0.1.0-beta.26","547b8f1654bd2946dd8923b2d184a91e32106e0aafd251fa4009afb64f4b44d4"),
              "react":("19.3.1",None),"react-dom":("19.3.1",None)}
    result={}
    for name,(version,sha) in packages.items():
        p=(UI/"node_modules"/name/"package.json").resolve(strict=True)
        value=json.loads(p.read_text()); identity=pin(p)
        require(p.is_relative_to(ROOT) and value["name"]==name and value["version"]==version
                and (sha is None or identity["sha256"]==sha),"installed-identity")
        result[name]={"version":version,"manifest":identity}
    react=(UI/"node_modules/@ui-sdk/react").resolve(strict=True)
    docs={"docs/components/dialog.md":"250216158735e163779cb78bef4eaa538519372046514e162e0916254c466a74",
          "dist/dialog.d.ts":"295136010a3c59bc864057dd72066e6533fa47015186d1de12b997104c8e3af7",
          "docs/components/alert-dialog.md":"db60214cfab1ab3d9f039073eb44ca7ab24a2a1bf24e9f3aa50f00b07e43b9f0",
          "dist/alert-dialog.d.ts":"8bfd6c3c6dbf1ea7fd844fa147b84fa3642ba9bda030e2e4935c5700bf72b7d4",
          "docs/popups.md":"1bc4bfae7e1e1373dfdcd041bf317f975c375ba95b9a387ab5754cf81d2ded94"}
    reviewed={name:pin(react/name) for name in docs}
    require(all(reviewed[name]["sha256"]==sha for name,sha in docs.items()),"installed-focus-docs")
    return {"packages":result,"reviewed":reviewed}


PROBE="""() => {
 const focusEvents=[], inputs=[];
 const name=node=>{
   if(!node)return null;
   const copy=node.cloneNode(true);
   copy.querySelectorAll?.('[aria-hidden=true]').forEach(n=>n.remove());
   return copy.textContent?.trim();
 };
 const rec=e=>({tag:e?.tagName??null,id:e?.id??null,name:name(e),connected:e?.isConnected??false});
 document.addEventListener('focusin',e=>{focusEvents.push({...rec(e.target),trusted:e.isTrusted});},true);
 for(const type of ['pointerdown','pointerup','click','keydown','keyup']){
   document.addEventListener(type,e=>inputs.push({...rec(e.target),type:e.type,trusted:e.isTrusted,key:typeof e.key==='string'?e.key:null}),true);
 }
 const paint=e=>{const s=getComputedStyle(e);return {color:s.color,background:s.backgroundColor};};
 const original=id=>{const e=document.getElementById(id);return {...paint(e),style:e.getAttribute('style'),text:e.textContent};};
 window.modalProbe={
   snap(){
     const dialogs=[...document.querySelectorAll('.solace-dialog-content')].map(e=>{
       const title=document.getElementById(e.getAttribute('aria-labelledby'));
       const description=document.getElementById(e.getAttribute('aria-describedby'));
       const focus=document.activeElement;
       const s=getComputedStyle(e);
       return {role:e.getAttribute('role'),modal:e.getAttribute('aria-modal'),title:title?.textContent??null,
         description:description?.textContent??null,labels:[e.getAttribute('aria-labelledby'),e.getAttribute('aria-describedby')],
         connected:e.isConnected,theme:e.closest('[data-solace-theme]')?.dataset.solaceTheme??null,
         ownPortal:e.parentElement.hasAttribute('data-solace-dialog-portal'),
         focusInside:e.contains(focus),paint:paint(e),animation:s.animationName,transition:s.transitionDuration,forcedAdjust:s.forcedColorAdjust,
         choices:[...e.querySelectorAll(':scope > .solace-dialog-choices > button')].map(b=>{
           const cue=b.querySelector('[data-solace-dialog-cue]'), st=getComputedStyle(b);
           return {name:name(b),kind:b.getAttribute('data-solace-confirm'),cue:cue?.textContent??null,
             cueHidden:cue?.getAttribute('aria-hidden')??null,paint:paint(b),
             focus:focus===b,visible:b.matches(':focus-visible'),outline:st.outlineWidth,outlineColor:st.outlineColor};
         })};
     });
     return {dialogs,active:rec(document.activeElement),focusedIn:focusEvents.splice(0),actorInputs:inputs.splice(0),
       ledger:window.dialogFixture.ledger(),theme:document.querySelector('[data-solace-theme]').dataset.solaceTheme,
       globalTheme:[document.documentElement.getAttribute('data-solace-theme'),document.body.getAttribute('data-solace-theme')],
       forced:matchMedia('(forced-colors:active)').matches,reduced:matchMedia('(prefers-reduced-motion:reduce)').matches,
       authored:original('authored'),outside:original('outside')};
   }
 };
}"""


def settle(page):
    page.evaluate("()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(ok)))")


def contrast(a,b):
    def luminance(value):
        x=[int(c)/255 for c in value.removeprefix("rgb(").removesuffix(")").split(", ")]
        require(len(x)==3,"rgb")
        return sum((v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4)*w for v,w in zip(x,(.2126,.7152,.0722),strict=True))
    h,l=sorted((luminance(a),luminance(b)),reverse=True)
    return (h+.05)/(l+.05)


def run(args):
    out=args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-output")
    out.mkdir()
    receipt={"schema":"solace.ui011-dialog-browser.v1","actualStatus":"Not run","browserExecuted":False,
             "scope":"Exact original local synthetic modal fixture; no workspace operation, product accessibility, native device or physical assistive speech",
             "observations":[]}
    stage="optimized-python"
    try:
        require(__debug__,"optimized-python-refused")
        stage="source"; source=source_identity();receipt["source"]=source
        expected=json.loads((HERE/"expected-v1.json").read_text())
        stage="tools";bun,binary=args.bun_executable.resolve(),args.browser_executable.resolve()
        require(bun.is_file() and pin(bun)["sha256"]==BUN_SHA,"bun-identity")
        require(binary.is_file() and pin(binary)["sha256"]==BROWSER_SHA,"browser-identity")
        require(subprocess.check_output([str(bun),"--revision"],text=True).strip()=="1.5.0+9749a871a","bun-revision")
        require(importlib.metadata.version("playwright")=="1.62.0","playwright-version")
        receipt.update({"bunArtifact":pin(bun),"browserArtifact":pin(binary),"installed":installed(),
                        "expected":pin(HERE/"expected-v1.json"),"playwrightVersion":"1.62.0"})
        stage="build"
        proc=subprocess.run([str(bun),"build",str(HERE/"fixture.tsx"),"--target=browser","--format=esm","--production",
                             "--outfile",str(out/"fixture.js"),"--metafile="+str(out/"metafile.json")],
                            cwd=UI,env=dict(os.environ,NODE_ENV="production"),capture_output=True,timeout=60)
        (out/"build.log").write_bytes(proc.stdout+proc.stderr)
        receipt.update({"buildExit":proc.returncode,"buildLog":pin(out/"build.log")})
        require(proc.returncode==0,"build")
        receipt.update({"artifact":pin(out/"fixture.js"),"metafile":pin(out/"metafile.json")})
        roles={"/":(HERE/"fixture.html","text/html"),"/theme.css":(UI/"src/theme.css","text/css"),
               "/dialog.css":(UI/"src/dialog.css","text/css"),"/fixture.js":(out/"fixture.js","text/javascript")}
        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                if self.path not in roles:self.send_error(404);return
                file,mime=roles[self.path];raw=file.read_bytes()
                self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(raw)))
                self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(raw)
            def log_message(self,*_):pass
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        origin="http://127.0.0.1:"+str(server.server_port)
        def local(url):return url==origin or url.startswith(origin+"/")
        requests=[];errors=[];console=[]
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                stage="launch"
                browser=pw.chromium.launch(executable_path=str(binary),headless=True,chromium_sandbox=True,args=["--enable-automation"],timeout=60000)
                try:
                    cmd=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in cmd),"sandbox")
                    receipt.update({"actualStatus":"Fail","browserExecuted":True,"browserVersion":browser.version,"sandboxActualArgsVerified":True})
                    context=browser.new_context(viewport={"width":900,"height":700},device_scale_factor=1)
                    try:
                        context.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort())
                        page=context.new_page()
                        page.on("request",lambda item:requests.append(item.url))
                        page.on("pageerror",lambda _:errors.append("pageerror"))
                        page.on("console",lambda item:console.append(item.type) if item.type in ("error","warning") else None)
                        page.goto(origin,wait_until="networkidle");page.wait_for_function("()=>!!window.dialogFixture")
                        page.evaluate(PROBE)
                        initial=None; count=0
                        def step(name, stack, focus, delta=0):
                            nonlocal stage,initial,count
                            stage=name;settle(page);actual=page.evaluate("()=>modalProbe.snap()")
                            receipt["observations"].append({"id":name,"actual":actual})
                            if initial is None:initial=actual
                            count+=delta
                            require(actual["ledger"]["requests"]==expected["requests"][:count] and actual["ledger"]["backgroundActivations"]==0,"exact-host-ledger")
                            events=actual["actorInputs"]
                            pointer_targets={"outer-open":"Review local draft","outer-cancel":"Cancel review",
                                "protected-open":"Discard local draft","protected-cancel":"Keep draft",
                                "confirm-open":"Discard local draft","explicit-confirm":"Discard draft",
                                "removed-open":"Discard local draft","fallback-restore":"Keep draft","dark-open":"Review local draft",
                                "parent-outer-open":"Review local draft","parent-reopen":"Review local draft",
                                "keyboard-confirm-open":"Discard local draft","hidden-open":"Discard local draft","hidden-restore":"Keep draft"}
                            if name=="untrusted-confirm-refused":
                                require(len(events)==1 and events[0]["type"]=="click"
                                        and events[0]["name"]=="Discard draft" and not events[0]["trusted"],"actual-untrusted-refusal")
                            else:
                                require(all(e["trusted"] for e in events),"actual-trusted-input")
                                if name in pointer_targets:
                                    require([e["type"] for e in events]==["pointerdown","pointerup","click"]
                                            and all(e["name"]==pointer_targets[name] for e in events),"actual-pointer-target")
                                elif name in ("nested-backdrop","protected-backdrop","protected-background"):
                                    require([e["type"] for e in events]==["pointerdown","pointerup"]
                                            and all(not e["name"] for e in events),"actual-backdrop-pointer")
                                elif name in ("nested-open","parent-nested-open"):
                                    require([e["type"] for e in events]==["keydown","click","keyup"]
                                            and events[0]["key"]==events[-1]["key"]=="Enter"
                                            and events[0]["name"]==events[1]["name"]=="Discard nested preview","actual-nested-enter")
                                elif name in ("keyboard-cancel","keyboard-confirm"):
                                    target="Cancel review" if name=="keyboard-cancel" else "Discard draft"
                                    require([e["type"] for e in events]==["keydown","click","keyup"]
                                            and events[0]["key"]==events[-1]["key"]=="Enter"
                                            and events[0]["name"]==events[1]["name"]==target,"actual-explicit-enter")
                                elif "shift-tab" in name:
                                    require([e["key"] for e in events]==["Shift","Tab","Tab","Shift"],"actual-backward-tab")
                                elif "tab-" in name or name in ("dark-keyboard","keyboard-confirm-tab"):
                                    require([e["type"] for e in events]==["keydown","keyup"]
                                            and [e["key"] for e in events]==["Tab","Tab"],"actual-tab")
                                elif name in ("nested-escape","protected-escape","dark-escape"):
                                    require([e["type"] for e in events]==["keydown","keyup"]
                                            and [e["key"] for e in events]==["Escape","Escape"],"actual-escape")
                                else:
                                    require(not events,"no-implicit-actor-input")
                            require(actual["globalTheme"]==[None,None],"global-theme")
                            require([d["title"] for d in actual["dialogs"]]==[expected["dialogs"][key]["title"] for key in stack],"dialog-stack")
                            for (key,d) in zip(stack,actual["dialogs"],strict=True):
                                want=expected["dialogs"][key]
                                require(d["role"]==want["role"] and d["modal"]=="true" and d["description"]==want["description"]
                                        and d["connected"] and d["ownPortal"] and d["theme"]==actual["theme"],"dialog-scope-and-names")
                                require(all(d["labels"]) and d["labels"][0]!=d["labels"][1],"dialog-naming-ids")
                                require(d["forcedAdjust"]=="auto" and d["animation"]=="none" and d["transition"]=="0s","preferences")
                                require([c["name"] for c in d["choices"]]==[want["cancel"],want["confirm"]],"dialog-choices")
                                require(d["choices"][1]["cue"]==("!" if key!="outer" else None)
                                        and d["choices"][1]["cueHidden"]==("true" if key!="outer" else None),"destructive-cue")
                                if not actual["forced"]:
                                    require(contrast(d["paint"]["color"],d["paint"]["background"])>=4.5,"dialog-contrast")
                                    require(all(contrast(c["paint"]["color"],c["paint"]["background"])>=4.5 for c in d["choices"]),"choice-contrast")
                            if stack:
                                top=expected["dialogs"][stack[-1]]; loc=page.get_by_role(top["role"],name=top["title"],exact=True)
                                require(loc.count()==1,"actual-ax-dialog")
                                ax=loc.aria_snapshot();actual["topAX"]=ax
                                require(top["title"] in ax and top["description"] in ax and actual["dialogs"][-1]["focusInside"],"top-ax-focus")
                            if focus:require(actual["active"]["name"]==focus,"actual-focus")
                            for key in ("outside","authored"):
                                require(actual[key]["style"]==initial[key]["style"] and actual[key]["text"]==initial[key]["text"],"authored-data")
                                if not actual["forced"]:require(actual[key]==initial[key],"unrelated-color")
                            return actual
                        def button(name):return page.get_by_role("button",name=name,exact=True)
                        def click(name):button(name).click()
                        def tab():page.keyboard.press("Tab")
                        step("initial",[],None)
                        click("Review local draft");step("outer-open",["outer"],"Cancel review",1)
                        page.screenshot(path=str(out/"light.png"))
                        for i,name in enumerate(expected["outerTabCycle"][1:]):
                            tab();step("outer-tab-"+str(i+1),["outer"],name)
                        page.keyboard.press("Shift+Tab");step("outer-shift-tab",["outer"],"Discard nested preview")
                        page.keyboard.press("Enter");step("nested-open",["outer","nested"],"Keep preview",1)
                        page.screenshot(path=str(out/"nested-light.png"))
                        for i,name in enumerate(expected["nestedTabCycle"][1:]):
                            tab();step("nested-tab-"+str(i+1),["outer","nested"],name)
                        page.keyboard.press("Shift+Tab");step("nested-shift-tab",["outer","nested"],"Discard preview")
                        page.mouse.click(8,8);step("nested-backdrop",["outer","nested"],None)
                        page.keyboard.press("Escape");a=step("nested-escape",["outer"],"Discard nested preview",1)
                        require(sum(f["name"]=="Discard nested preview" for f in a["focusedIn"])==1,"nested-restore-once")
                        click("Cancel review");a=step("outer-cancel",[],"Review local draft",1)
                        require(sum(f["name"]=="Review local draft" for f in a["focusedIn"])==1,"outer-restore-once")
                        stage="agent-refusal";receipt["agent"]=page.evaluate("()=>dialogFixture.agentRefusal()")
                        require(not receipt["agent"]["result"]["ok"] and receipt["agent"]["prior"]==receipt["agent"]["after"],"agent-no-authority")
                        step("agent-refused",[],None)
                        click("Discard local draft");step("protected-open",["remove"],"Keep draft",1)
                        page.keyboard.press("Escape");step("protected-escape",["remove"],"Keep draft")
                        page.mouse.click(8,8);step("protected-backdrop",["remove"],None)
                        box=page.locator("#before").bounding_box();require(box is not None,"background-box")
                        page.mouse.click(box["x"]+box["width"]/2,box["y"]+box["height"]/2);step("protected-background",["remove"],None)
                        click("Keep draft");step("protected-cancel",[],"Discard local draft",1)
                        click("Discard local draft");step("confirm-open",["remove"],"Keep draft",1)
                        button("Discard draft").evaluate("el=>el.click()")
                        step("untrusted-confirm-refused",["remove"],None)
                        click("Discard draft");step("explicit-confirm",[],"Discard local draft",1)
                        click("Discard local draft");step("removed-open",["remove"],"Keep draft",1)
                        page.evaluate("()=>dialogFixture.removeInvoker()");step("invoker-removed",["remove"],"Keep draft")
                        click("Keep draft");a=step("fallback-restore",[],"Return to outline",1)
                        require(sum(f["name"]=="Return to outline" for f in a["focusedIn"])==1 and button("Discard local draft").count()==0,"declared-fallback-once")
                        page.evaluate("()=>dialogFixture.restoreInvoker()")
                        page.evaluate("()=>dialogFixture.setTheme('dark')");settle(page)
                        click("Review local draft");a=step("dark-open",["outer"],"Cancel review",1)
                        require(a["theme"]=="dark","dark-theme")
                        tab();a=step("dark-keyboard",["outer"],"Accept review")
                        focused=a["dialogs"][0]["choices"][1]
                        require(focused["visible"] and focused["outline"]=="2px"
                                and contrast(focused["outlineColor"],a["dialogs"][0]["paint"]["background"])>=3,"dark-focus")
                        page.screenshot(path=str(out/"dark.png"))
                        page.emulate_media(forced_colors="active",reduced_motion="reduce")
                        a=step("forced-motion",["outer"],"Accept review")
                        require(a["forced"] and a["reduced"] and a["dialogs"][0]["choices"][1]["outline"]=="2px","forced-focus")
                        page.screenshot(path=str(out/"forced.png"))
                        page.keyboard.press("Escape");step("dark-escape",[],"Review local draft",1)
                        page.emulate_media(forced_colors="none",reduced_motion="no-preference")
                        click("Review local draft");step("parent-outer-open",["outer"],"Cancel review",1)
                        # Enter opens the child through the actual SDK trigger, then the
                        # host closes only the parent controlled prop: the child must
                        # receive the genuine nested cascade, not a fabricated request.
                        button("Discard nested preview").focus()
                        page.keyboard.press("Enter");step("parent-nested-open",["outer","nested"],"Keep preview",1)
                        page.evaluate("()=>dialogFixture.closeOuterFromHost()")
                        a=step("parent-host-close",[],"Review local draft",1)
                        require(sum(f["name"]=="Review local draft" for f in a["focusedIn"])==1
                                and all(f["connected"] for f in a["focusedIn"]),"parent-restore-live-once")
                        click("Review local draft");step("parent-reopen",["outer"],"Cancel review",1)
                        page.keyboard.press("Enter");a=step("keyboard-cancel",[],"Review local draft",1)
                        require(sum(f["name"]=="Review local draft" for f in a["focusedIn"])==1,"keyboard-cancel-restore")
                        click("Discard local draft");step("keyboard-confirm-open",["remove"],"Keep draft",1)
                        tab();step("keyboard-confirm-tab",["remove"],"Discard draft")
                        page.keyboard.press("Enter");a=step("keyboard-confirm",[],"Discard local draft",1)
                        require(sum(f["name"]=="Discard local draft" for f in a["focusedIn"])==1,"keyboard-confirm-restore")
                        click("Discard local draft");step("hidden-open",["remove"],"Keep draft",1)
                        invoker=page.locator("#remove > [data-solace-dialog-intent] > button.solace-dialog-action")
                        actual_hidden=invoker.evaluate("el=>{el.style.visibility='hidden';return {connected:el.isConnected,visibility:getComputedStyle(el).visibility,rects:el.getClientRects().length};}")
                        receipt["hiddenInvoker"]=actual_hidden
                        require(actual_hidden["connected"] and actual_hidden["visibility"]=="hidden" and actual_hidden["rects"]>0,"connected-css-hidden-invoker")
                        step("invoker-css-hidden",["remove"],"Keep draft")
                        click("Keep draft");a=step("hidden-restore",[],"Return to outline",1)
                        require(sum(f["name"]=="Return to outline" for f in a["focusedIn"])==1
                                and not invoker.evaluate("el=>document.activeElement===el"),"hidden-fallback-once")
                        invoker.evaluate("el=>el.style.removeProperty('visibility')")
                        require(count==len(expected["requests"]),"all-exact-requests")
                        receipt.update({"allRequestsLocal":all(map(local,requests)),
                                        "requestPaths":[v[len(origin):] for v in requests if local(v)],
                                        "consoleCount":len(console),"consoleTypes":console,"pageErrorCount":len(errors)})
                        require(receipt["allRequestsLocal"] and set(receipt["requestPaths"])==set(roles) and len(requests)==len(roles)
                                and not errors and not console,"local-clean")
                        receipt["screenshots"]={n:pin(out/n) for n in ("light.png","nested-light.png","dark.png","forced.png")}
                    finally:context.close()
                finally:browser.close()
        finally:server.shutdown();server.server_close();thread.join(timeout=5)
        require(source_identity()==source,"source-unchanged")
        receipt.update({"actualStatus":"Pass","sourceUnchanged":True})
    except Exception as error:
        receipt.update({"failureStage":stage,"failureClass":type(error).__name__})
        if isinstance(error,ValueError):receipt["failureCheck"]=str(error)
    (out/"browser-receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print(receipt["actualStatus"],len(receipt["observations"]),receipt.get("failureStage",""))
    return 0 if receipt["actualStatus"]=="Pass" else 1 if receipt["browserExecuted"] else 4


if __name__=="__main__":
    parser=ArgumentParser()
    parser.add_argument("--browser-executable",type=Path,required=True)
    parser.add_argument("--bun-executable",type=Path,required=True)
    parser.add_argument("--receipt-dir",type=Path,required=True)
    raise SystemExit(run(parser.parse_args()))
